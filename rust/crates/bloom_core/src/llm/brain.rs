//! The language model at work: a queue of things to be thought about, a few threads that
//! wait on the server, and what is done with the answers.
//!
//! Nobody in the world ever waits. A question goes out, life carries on, and the answer
//! is acted on whenever it comes; if it never comes, people speak and decide as they
//! would have without it.
//!
//! Three things can be asked of it, and each is switched by itself. It finds words for everybody (`Brain::on`). It is asked before things are decided
//! that concern a whole place (`Brain::counsel`, `counsel.rs`). And it is somebody's mind: one person's at a time, those for whom it has been switched on
//! (`Brain::agents`, `agent/`), and nobody else's.

use super::agent::cycle::Ask;
use super::agent::Roster;
use super::clockwork;
use super::prompt;
use super::quill::Library;
use super::tools;
use super::wire::{self, Dial, Reply, Tool, Turn, Who};
use crate::life::person::{Id, *};
use crate::life::stage::Stage;
use crate::life::talk::Parley;
use parking_lot::{Condvar, Mutex, RwLock};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// What an answer is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Aim {
    /// the player is standing there waiting
    Talk,
    /// two people within earshot
    Chat { with: Id },
    /// something that is asked of somebody whose mind it is (`agent`)
    Agent(Ask),
    /// what to carry away from a conversation
    Reflect { with: Id },
    Write { key: (u32, u16) },
    /// what stands over so many doors
    Sign { of: Vec<super::signs::Door> },
    /// what is to be done, before it is
    Counsel { on: crate::life::advice::Matter },
    /// what goes through a head, for somebody who can hear it
    Muse,
}

/// At what length and how freely something is to be answered, and by which model, if not by the usual one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct How {
    pub most: u32,
    pub temp: f32,
    pub model: String,
}

#[derive(Clone)]
pub struct Job {
    id: u64,
    pub aim: Aim,
    pub who: Id,
    pub turns: Vec<Turn>,
    pub kit: Vec<&'static Tool>,
    pub round: u8,
    pub since: Instant,
    pub how: Option<How>,
}

/// The threads, and what passes between them and the world.
struct Pool {
    queue: Mutex<VecDeque<Job>>,
    bell: Condvar,
    done: Mutex<Vec<(Job, Result<Reply, String>)>>,
    dial: RwLock<Dial>,
    open: AtomicBool,
    busy: AtomicUsize,
}
impl Pool {
    fn start(dial: Dial) -> Arc<Pool> {
        let n = dial.abreast.clamp(1, 8);
        let p = Arc::new(Pool { queue: Mutex::default(), bell: Condvar::new(), done: Mutex::default(), dial: RwLock::new(dial), open: AtomicBool::new(true), busy: AtomicUsize::new(0) });
        for _ in 0..n {
            let q = p.clone();
            crate::crew::run("mind", move || q.serve());
        }
        p
    }
    fn serve(&self) {
        while self.open.load(Relaxed) {
            let job = {
                let mut q = self.queue.lock();
                match q.pop_front() {
                    Some(j) => j,
                    None => {
                        self.bell.wait_for(&mut q, Duration::from_millis(400));
                        continue;
                    }
                }
            };
            self.busy.fetch_add(1, Relaxed);
            let d = self.dial.read().clone();
            let secs = if matches!(job.aim, Aim::Talk | Aim::Muse) { 90 } else { 180 };
            let mut d = d;
            if let Some(h) = &job.how {
                (d.most, d.temp) = (h.most, h.temp);
                if !h.model.trim().is_empty() {
                    d.model = h.model.trim().to_string();
                }
            }
            if matches!(job.aim, Aim::Write { .. }) {
                // (two pages of a book are more than anybody says in one breath)
                d.most = d.most.max(900).min(d.context / 3);
            }
            // (whatever comes back, somebody has to be left to ask the next question)
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| wire::chat(&d, &fit(&job.turns, &d, &job.kit), &job.kit, secs))).unwrap_or_else(|_| Err("The answer made no sense.".into()));
            self.done.lock().push((job, r));
            self.busy.fetch_sub(1, Relaxed);
        }
    }
}

/// How many letters of words a model has room for, after its answer and the tools it is told of.
pub(super) fn room(d: &Dial, kit: &[&Tool]) -> usize {
    let all = d.context.saturating_sub(d.most + 120) as usize * 7 / 2;
    all.saturating_sub(kit.iter().map(|t| t.size()).sum()).max(1600)
}

/// Cut a conversation down to what the model can hold: the oldest of it goes first, the
/// person themselves never does.
fn fit(turns: &[Turn], d: &Dial, kit: &[&Tool]) -> Vec<Turn> {
    let room = room(d, kit);
    let mut v = turns.to_vec();
    let size = |v: &[Turn]| v.iter().map(|t| t.content.len() + 40).sum::<usize>();
    while size(&v) > room && v.len() > 2 {
        // an answer without its question would only confuse
        v.remove(1);
        while v.len() > 2 && (v[1].role == Who::Tool || v[1].role == Who::Assistant) {
            v.remove(1);
        }
    }
    let over = size(&v).saturating_sub(room);
    let c = &mut v[0].content;
    if over > 0 && c.len() > over + 1200 {
        // out of the middle of it: who they are stands at the beginning, and what they must not do at the end
        let at = |k: usize| (0..=k).rev().find(|k| c.is_char_boundary(*k)).unwrap_or(0);
        let end = at(c.len().saturating_sub(1000));
        let from = at(end.saturating_sub(over + 8));
        c.replace_range(from..end, "\n...\n");
    }
    v
}

/// One line of the log under the skin.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub what: String,
    pub came: String,
    pub secs: f32,
    pub used: (u32, u32),
}

#[derive(Default)]
pub struct Brain {
    pool: Option<Arc<Pool>>,
    /// whom to ask, whether anybody is asked just now or not
    asks: Option<Dial>,
    /// finds the words for everybody
    pub on: bool,
    /// is asked before something is decided for a whole place
    pub counsel: bool,
    /// and those whose whole mind it is, each of them by themselves
    pub agents: Roster,
    next: u64,
    /// answers still to come, and what for
    waiting: FxHashMap<u64, (Aim, Id)>,
    /// conversations wanted by pairs who have just begun one
    pairs: Vec<(Id, Id)>,
    /// what two people are going to say to one another
    pub scripts: FxHashMap<(Id, Id), VecDeque<(Id, String)>>,
    pub library: Library,
    pub(super) asked: FxHashSet<(u32, u16)>,
    /// names over doors that are thought of and not yet painted, and how often each has been asked for
    pub(super) signs: Vec<super::signs::Sign>,
    pub(super) tried: FxHashMap<super::signs::Door, u8>,
    /// whose turn it is, of papers and doors
    doors_first: bool,
    /// seconds until somebody looks round for something to be read, and how long a page takes to be written
    reading: f32,
    pub(super) pace: f32,
    pub log: VecDeque<Trace>,
    /// seconds before it is worth trying again
    pub quiet: f32,
    fails: u32,
    /// said once to the player when things go wrong
    pub trouble: Option<String>,
    pub used: (u64, u64),
    t: f32,
    /// the player's conversation: an answer has come and not been read
    ready: Option<(Job, Result<Reply, String>)>,
}
impl Drop for Brain {
    fn drop(&mut self) {
        if let Some(p) = &self.pool {
            p.open.store(false, Relaxed);
            p.bell.notify_all();
        }
    }
}

const TOOLSMITH: &str = "You act by calling tools; saying that you do a thing does not do it. If you hand something over, sell, pay, promise, follow, strike or leave, call the tool for it. You may call several. If something matters, remember it.";

impl Brain {
    /// Switch it on or off, and tell it whom to ask. (Those whose mind it is are switched by themselves: `Stage::awaken`.)
    pub fn set(&mut self, on: bool, counsel: bool, dial: Dial) {
        (self.on, self.counsel) = (on || counsel, counsel);
        self.asks = Some(dial.clone());
        let same = self.pool.as_ref().is_some_and(|p| p.dial.read().abreast == dial.abreast);
        if (self.on || self.agents.any()) && !same {
            if let Some(p) = self.pool.take() {
                p.open.store(false, Relaxed);
                p.bell.notify_all();
            }
            self.pool = Some(Pool::start(dial));
            self.waiting.clear();
            // (whoever was waiting for an answer from those threads will not get one)
            self.agents.all.values_mut().for_each(|a| a.now.asked = None);
        } else if let Some(p) = &self.pool {
            if *p.dial.read() != dial {
                (self.quiet, self.fails) = (0.0, 0);
                *p.dial.write() = dial;
            }
        }
        if !self.on {
            if let Some(p) = &self.pool {
                // (what nobody has heard yet has not been asked: nobody waits for an answer to it, and it can be asked another time.
                // Those whose mind it is go on thinking: that is another matter)
                let mut q = p.queue.lock();
                let (keep, gone): (VecDeque<Job>, VecDeque<Job>) = q.drain(..).partition(|j| matches!(j.aim, Aim::Agent(_)));
                *q = keep;
                drop(q);
                for j in gone {
                    self.waiting.remove(&j.id);
                    match j.aim {
                        Aim::Write { key } => { self.asked.remove(&key); }
                        Aim::Sign { of } => of.iter().for_each(|d| { self.tried.remove(d); }),
                        _ => {}
                    }
                }
            }
            self.pairs.retain(|p| self.agents.on(p.0) || self.agents.on(p.1));
        }
    }
    /// Is anybody there to find words for everybody?
    pub fn up(&self) -> bool {
        self.on && self.awake()
    }
    /// Is anybody there to ask at all?
    pub fn awake(&self) -> bool {
        self.pool.is_some() && self.quiet <= 0.0
    }
    /// Does it speak for this one: because it does for everybody, or because it is their mind?
    pub fn speaks_for(&self, who: Id) -> bool {
        self.awake() && (self.on || self.agents.on(who))
    }
    /// Somebody has it for a mind who had not: then there have to be threads to wait on it.
    pub fn rouse(&mut self) {
        if self.pool.is_none() && self.agents.any() {
            self.pool = Some(Pool::start(self.asks.clone().unwrap_or_default()));
        }
    }
    /// How it is asked, as it stands in Settings.
    pub fn dial(&self) -> Option<Dial> {
        self.pool.as_ref().map(|p| p.dial.read().clone())
    }
    /// Is a thread free for somebody's thoughts? One is kept for whoever the player is speaking with, for as long as there is more than one.
    pub(super) fn room_for_thought(&self) -> bool {
        let (busy, queued) = self.load();
        let all = self.pool.as_ref().map_or(0, |p| p.dial.read().abreast.clamp(1, 8) as usize);
        busy + queued + (self.talking() as usize).min(all.saturating_sub(1)) < all
    }
    fn asked_of(&self, f: impl Fn(&Ask, Id) -> bool) -> bool {
        self.waiting.values().any(|w| matches!(&w.0, Aim::Agent(a) if f(a, w.1)))
    }
    /// Is somebody who has no such mind looking for something to say back?
    pub(super) fn voicing(&self, of: Id) -> bool {
        self.asked_of(|a, _| *a == Ask::Voice(of))
    }
    /// Is this one looking for words of their own?
    pub(super) fn wording(&self, id: Id) -> bool {
        self.asked_of(|a, w| w == id && matches!(a, Ask::Words(..)))
    }
    pub(super) fn folding(&self, id: Id) -> bool {
        self.asked_of(|a, w| w == id && matches!(a, Ask::Fold(_)))
    }
    /// Nobody waits any longer for what this one was asked.
    pub(super) fn forget_asking(&mut self, id: Id) {
        self.waiting.retain(|_, w| !(w.1 == id && matches!(w.0, Aim::Agent(_))));
        if let Some(p) = &self.pool {
            p.queue.lock().retain(|j| !(j.who == id && matches!(j.aim, Aim::Agent(_))));
        }
        if let Some(a) = self.agents.get_mut(id) {
            a.now.asked = None;
        }
    }
    /// How many are being thought about now, and how many wait.
    pub fn load(&self) -> (usize, usize) {
        self.pool.as_ref().map_or((0, 0), |p| (p.busy.load(Relaxed), p.queue.lock().len()))
    }
    /// Something has happened to somebody that they ought to think about: if they have this for a mind.
    pub fn stir(&mut self, who: Id, why: &str) {
        if let Some(a) = self.agents.get_mut(who).filter(|a| a.conf.on) {
            a.stir(0.7, why);
        }
    }
    /// Two people have stopped to talk where the player might hear; or one of them has this for a mind, and then it does not matter who hears.
    pub fn overhear(&mut self, a: Id, b: Id) {
        if self.awake() && (self.on || self.agents.on(a) || self.agents.on(b)) && self.pairs.len() < 4 && !self.pairs.contains(&(a, b)) {
            self.pairs.push((a, b));
        }
    }
    /// Have the two of them stopped to talk, and is somebody finding out what about?
    pub fn is_finding_out(&self, a: Id, b: Id) -> bool {
        self.pairs.contains(&(a, b)) || self.waiting.values().any(|w| w.1 == a && w.0 == Aim::Chat { with: b })
    }
    pub fn talking(&self) -> bool {
        self.waiting.values().any(|w| w.0 == Aim::Talk)
    }

    /// Is that being written now?
    pub(super) fn writing(&self, key: (u32, u16)) -> bool {
        self.waiting.values().any(|w| w.0 == Aim::Write { key })
    }
    /// Is somebody thinking now about what is to stand over that door?
    pub(super) fn naming(&self, d: &super::signs::Door) -> bool {
        self.waiting.values().any(|w| matches!(&w.0, Aim::Sign { of } if of.contains(d)))
    }

    pub(super) fn send(&mut self, aim: Aim, who: Id, turns: Vec<Turn>, kit: Vec<&'static Tool>, round: u8, since: Instant) {
        self.send_as(aim, who, turns, kit, round, since, None);
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn send_as(&mut self, aim: Aim, who: Id, turns: Vec<Turn>, kit: Vec<&'static Tool>, round: u8, since: Instant, how: Option<How>) {
        let Some(p) = &self.pool else { return };
        self.next += 1;
        let j = Job { id: self.next, aim: aim.clone(), who, turns, kit, round, since, how };
        self.waiting.insert(j.id, (aim.clone(), who));
        let mut q = p.queue.lock();
        // the player is never kept waiting behind somebody's daydream
        // (and whoever stands before somebody and waits for a word goes before whoever is only thinking)
        if matches!(aim, Aim::Talk | Aim::Muse) { q.push_front(j) } else if matches!(aim, Aim::Agent(Ask::Answer(_) | Ask::Voice(_) | Ask::Words(..))) {
            let k = q.iter().position(|o| !matches!(o.aim, Aim::Talk | Aim::Muse | Aim::Agent(Ask::Answer(_) | Ask::Voice(_) | Ask::Words(..)))).unwrap_or(q.len());
            q.insert(k, j);
        } else { q.push_back(j) }
        p.bell.notify_one();
    }

    fn note_down(&mut self, j: &Job, r: &Result<Reply, String>, name: &str) {
        let what = match &j.aim { Aim::Talk => format!("{name}, to you"), Aim::Chat { .. } => format!("{name}, overheard"), Aim::Agent(a) => format!("{name} {}", a.name()), Aim::Reflect { .. } => format!("{name}, looking back"), Aim::Write { .. } => if j.who > PLAYER { format!("{name}, writing") } else { "something written".into() }, Aim::Sign { of } => format!("what stands over {}", if of.len() == 1 { "a door".to_string() } else { format!("{} doors", of.len()) }), Aim::Counsel { .. } => format!("{name}, asked what to do"), Aim::Muse => format!("{name}, to themselves") };
        let (came, used) = match r {
            Ok(r) => {
                let mut v: Vec<String> = r.calls.iter().map(|c| format!("{}({})", c.name, c.args.as_object().map_or(String::new(), |m| m.values().map(|v| v.as_str().map_or(v.to_string(), str::to_string)).collect::<Vec<_>>().join(", ")))).collect();
                if !r.text.is_empty() {
                    v.push(r.text.replace('\n', " "));
                }
                (v.join(" · "), r.used)
            }
            Err(e) => (e.clone(), (0, 0)),
        };
        self.used.0 += used.0 as u64;
        self.used.1 += used.1 as u64;
        self.log.push_front(Trace { what, came: came.chars().take(220).collect(), secs: j.since.elapsed().as_secs_f32(), used });
        self.log.truncate(40);
    }
}

/// Strip what a model puts round the words it was asked for.
pub(super) fn clean(t: &str, name: &str) -> String {
    let mut s = t.trim().to_string();
    for pre in [format!("{name}:"), format!("**{name}:**"), format!("**{name}**:")] {
        if let Some(r) = s.strip_prefix(&pre) {
            s = r.trim().to_string();
        }
    }
    // *stage directions* are not speech
    let mut out = String::new();
    let mut inside = false;
    for c in s.chars() {
        if c == '*' { inside = !inside } else if !inside { out.push(c) }
    }
    let s = if out.trim().is_empty() { s.replace('*', "") } else { out };
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.strip_prefix('"').and_then(|x| x.strip_suffix('"')).map(str::to_string).unwrap_or(s);
    s.chars().take(700).collect()
}

/// Lines of a scene, as `NAME: words`, and how it left them.
fn parse_chat(t: &str, a: (Id, &str), b: (Id, &str)) -> (VecDeque<(Id, String)>, f32) {
    let mut v = VecDeque::new();
    let mut warm = 0.0;
    for l in t.lines() {
        let l = l.trim().trim_matches('*');
        let Some((who, words)) = l.split_once(':') else { continue };
        let who = who.trim().trim_matches('*').to_lowercase();
        if who == "after" {
            let w = words.to_lowercase();
            warm = if w.contains("warm") || w.contains("closer") { 0.06 } else if w.contains("cool") || w.contains("worse") || w.contains("angr") { -0.07 } else { 0.01 };
            continue;
        }
        let id = if who.starts_with(&a.1.to_lowercase()) { a.0 } else if who.starts_with(&b.1.to_lowercase()) { b.0 } else { continue };
        let w = clean(words, "");
        if !w.is_empty() && v.len() < 10 {
            v.push_back((id, w));
        }
    }
    (v, warm)
}

impl Stage {
    /// Called every step: take in answers, send out questions.
    pub fn ponder(&mut self, dt: f32) {
        // whoever has something to decide only waits if there is somebody to wait for
        self.soc.ear.open = self.brain.counsel && self.brain.up();
        let any = self.brain.on || self.brain.agents.any();
        if any {
            self.brain.quiet = (self.brain.quiet - dt).max(0.0);
            self.brain.t -= dt;
            self.brain.reading -= dt;
            self.gather_answers();
        }
        // ---- those whose mind it is; and they go on whether anybody answers or not
        self.think_along(dt);
        if !any || self.brain.t > 0.0 {
            return;
        }
        if self.brain.on && !self.brain.signs.is_empty() {
            self.hang_out();
        }
        if !self.brain.awake() || self.brain.talking() || self.you.in_talk {
            return;
        }
        self.brain.t = 0.25;
        let most = self.brain.pool.as_ref().map_or(1, |p| p.dial.read().abreast.max(1)) as usize;
        let (busy, queued) = self.brain.load();
        if busy + queued > most {
            return;
        }
        // ---- people talking within earshot
        if let Some((a, b)) = self.brain.pairs.pop() {
            let own = self.brain.agents.on(a) || self.brain.agents.on(b);
            let close = |i: Id| self.get(i).is_some_and(|l| (own || (l.pos - self.you.pos).length() < 15.0) && l.chat.is_some());
            if close(a) && close(b) && !self.brain.scripts.contains_key(&(a, b)) {
                let t = self.chat_turns(a, b);
                self.brain.send(Aim::Chat { with: b }, a, t, vec![], 0, Instant::now());
            }
            return;
        }
        if !self.brain.on {
            return;
        }
        // ---- somebody has to decide something tonight
        if self.brain.counsel && self.put_question() {
            return;
        }
        // ---- something lies about that is going to be read
        if self.brain.reading <= 0.0 && queued == 0 {
            // (in turn: in a town there is no end to either)
            self.brain.doors_first = !self.brain.doors_first;
            let asked = if self.brain.doors_first { self.ask_names() || self.look_ahead() } else { self.look_ahead() || self.ask_names() };
            self.brain.reading = if asked { 2.5 } else { 1.0 };
        }
    }

    /// Whatever has come back since last time.
    pub(super) fn gather_answers(&mut self) {
        let Some(pool) = self.brain.pool.clone() else { return };
        for (j, r) in std::mem::take(&mut *pool.done.lock()) {
            if self.brain.waiting.remove(&j.id).is_none() {
                continue;
            }
            let name = self.soc.p(j.who).given.clone();
            self.brain.note_down(&j, &r, &name);
            match &r {
                Ok(_) => self.brain.fails = 0,
                Err(e) => {
                    self.brain.fails += 1;
                    self.brain.quiet = (6.0 * self.brain.fails as f32).min(90.0);
                    if self.brain.fails == 1 {
                        self.brain.trouble = Some(e.clone());
                    }
                    match &j.aim {
                        // it may be asked for again, when somebody answers
                        Aim::Write { key } => { self.brain.asked.remove(key); }
                        Aim::Sign { of } => of.iter().for_each(|d| { self.brain.tried.remove(d); }),
                        Aim::Counsel { on } => self.take_counsel(*on, None),
                        Aim::Agent(a) => self.no_answer(j.who, a),
                        _ => {}
                    }
                }
            }
            if j.aim == Aim::Talk {
                self.brain.ready = Some((j, r));
            } else if j.aim == Aim::Muse {
                let t = r.map_or(String::new(), |r| clean(&r.text, &name));
                if t.is_empty() {
                    self.plain_thought(j.who);
                } else {
                    let now = self.soc.clock.t;
                    self.soc.p_mut(j.who).keep_word(now, Voice::Mind, t);
                }
            } else if let Ok(r) = r {
                self.digest(j, r);
            }
        }
    }

    // ------------------------------------------------------------- what is asked

    fn mind(&self, who: Id, about: &[Id], words: &str, n: usize) -> prompt::Brief {
        let s = &self.soc;
        let mut o = prompt::Brief::default();
        prompt::who(s, who, &mut o);
        prompt::here(self, who, &mut o);
        prompt::known(self, who, &mut o);
        // (the best of it stays longest, and it is told in the order it happened)
        let all = prompt::recall(s, who, about, words, n);
        let best = prompt::recall(s, who, about, words, n.min(5));
        if !best.is_empty() {
            o.say(2, format!("\n\nWhat you remember:\n- {}", best.join("\n- ")));
        }
        let more: Vec<String> = all.into_iter().filter(|x| !best.contains(x)).collect();
        if !more.is_empty() {
            o.say(4, format!("\nAnd besides:\n- {}", more.join("\n- ")));
        }
        o.say(0, format!("\n\n{}", prompt::rules(s, who)));
        o
    }
    /// How much of it they can be told, with those tools in their hands and so much besides.
    fn space(&self, kit: &[&'static Tool], besides: usize) -> usize {
        let d = self.brain.pool.as_ref().map(|p| p.dial.read().clone()).unwrap_or_default();
        room(&d, kit).saturating_sub(besides).max(1200)
    }
    /// The tools there is room for: they may take half of it, and no more.
    pub(super) fn tools_for(&self, who: Id, you: bool, whole: bool) -> Vec<&'static Tool> {
        let d = self.brain.pool.as_ref().map(|p| p.dial.read().clone()).unwrap_or_default();
        tools::handy(tools::kit(self, who, you, whole), d.context.saturating_sub(d.most) as usize * 7 / 4)
    }

    pub(super) fn talk_turns(&mut self, t: &Parley, decided: Option<&str>, kit: &[&'static Tool]) -> Vec<Turn> {
        let who = t.with;
        let last = t.said.iter().rev().find(|x| x.0).map_or("", |x| x.1.as_str());
        let own = self.brain.agents.on(who);
        // (whoever has this for a mind comes to it with all of theirs: `agent::sheet`)
        let whole = if own { self.brain.dial().map(|d| { let talk = t.said.iter().rev().take(8).map(|x| x.1.len() + 40).sum::<usize>() + 1500; self.sheet_for_talk(who, last, &d, kit.iter().map(|t| t.size()).sum(), talk) }) } else { None };
        let s = &self.soc;
        let you = prompt::called(s, who, PLAYER);
        let me = s.p(PLAYER);
        let standing: Vec<&str> = crate::life::talk::standing(s, Some(s.p(who).town)).iter().take(3).map(|x| x.0).collect();
        let mut sys = match whole { Some(t) => prompt::Brief(vec![(0, t)]), None => self.mind(who, &[PLAYER], last, 12) };
        sys.say(0, format!("\n\nYou are speaking with {you}{}. ", if t.phone { ", by telephone" } else { "" }));
        sys.say(1, match s.p(who).tie(PLAYER) { Some(k) => format!("To you they are this: {}. ", prompt::feeling(k)), None => "You have never seen them before. ".into() });
        if s.p(who).made() {
            sys.say(1, clockwork::asked_along(s, who, PLAYER));
        }
        let look = clockwork::looks_to_be(s, PLAYER).unwrap_or_else(|| format!("They look to be {} or so", (me.age(&s.clock) / 5.0).round() as i32 * 5));
        sys.say(2, format!("{}{look}{}.{} In this town they are known as {}.", if s.p(who).made() { " " } else { "" }, if me.body.plight() > 0.2 { ", and hurt" } else { "" }, if t.phone { String::new() } else { prompt::looks(s, PLAYER) }, if standing.is_empty() { "nobody in particular".into() } else { standing.join(", ") }));
        if let Some(l) = clockwork::in_hand(self, who).filter(|_| !t.phone) {
            sys.say(1, l);
        }
        if t.hostile && !t.calmed {
            sys.say(0, " You were a breath away from violence. They can still talk you out of it, if what they say deserves it.");
        }
        let before: Vec<String> = s.p(who).words.iter().rev().skip(t.said.len().min(t.kept)).filter(|w| w.by != Voice::Mind).take(14).map(|w| match w.by { Voice::You => format!("They said: {}", w.text), Voice::Them => format!("You said: {}", w.text), _ => format!("({})", w.text.replace("You ", "They ")) }).collect();
        if !before.is_empty() {
            // the end of it stays longest
            let (near, far) = before.split_at(before.len().min(5));
            let line = |v: &[String]| v.iter().rev().cloned().collect::<Vec<_>>().join("\n");
            if !far.is_empty() {
                sys.say(5, format!("\n\nLonger ago the two of you spoke, oldest first:\n{}", line(far)));
            }
            sys.say(2, format!("\n\nWhat has passed between the two of you before, oldest first:\n{}", line(near)));
        }
        sys.say(0, format!("\n\nAnswer with only the words you say aloud, one to three sentences. {}", if own { TOOLSMITH } else { "You may also call tools to show a feeling or remember something." }));
        // the end of the conversation has to fit as well
        let talk: usize = t.said.iter().rev().take(8).map(|x| x.1.len() + 40).sum::<usize>() + 500;
        let sys = sys.fit(self.space(kit, talk));
        let mut v = vec![Turn::new(Who::System, sys), Turn::new(Who::User, if t.phone { "(Your handset rings. It is them.)" } else { "(They come up to you.)" })];
        for (mine, x) in &t.said {
            let role = if *mine { Who::User } else { Who::Assistant };
            match v.last_mut().filter(|l| l.role == role) {
                Some(l) => { l.content += "\n"; l.content += x; }
                None => v.push(Turn::new(role, x.clone())),
            }
        }
        if v.last().is_some_and(|l| l.role == Who::Assistant) {
            v.push(Turn::new(Who::User, "(They wait for you to go on.)"));
        }
        if let (Some(d), Some(l)) = (decided, v.last_mut()) {
            l.content += &format!("\n\n(You have already made up your mind how to answer. The sense of it is: \"{d}\" Say that, in your own way, and nothing that goes against it.)");
        }
        v
    }

    pub(super) fn chat_turns(&mut self, a: Id, b: Id) -> Vec<Turn> {
        let more = [self.more_of(a, b), self.more_of(b, a)];
        let s = &self.soc;
        let brief = |i: Id, o: Id| {
            let q = s.p(i);
            let v = prompt::recall(s, i, &[o], "", 4);
            let what = clockwork::brief(s, i).unwrap_or_else(|| format!("{}, {} years old", q.role.title(), q.age(&s.clock) as i32));
            format!("{}: {what}. {}. Feeling {}. About {}: {}.{}", q.given, crate::life::folk::traits(&q.tags), q.mood.top().0, s.p(o).given, q.tie(o).map_or("a stranger".into(), |t| format!("{}, {}", prompt::kin(t.kin), prompt::feeling(t))), if v.is_empty() { String::new() } else { format!(" Remembers: {}", v.join("; ")) }) + &clockwork::makes_of(s, i, o)
        };
        let (x, y) = (s.p(a).given.clone(), s.p(b).given.clone());
        let minor = !s.p(a).adult(&s.clock) || !s.p(b).adult(&s.clock);
        let sys = format!("You write down what two people say to one another when they stop to talk. {}\n\n{}{}\n{}{}\n\nWrite four to eight short lines, each as NAME: words. Real talk: particular, a little sideways, about their own lives, their town, their troubles or each other. No narration. {}Finish with one line, AFTER: warmer, cooler or same.", prompt::scene(self, a), brief(a, b), more[0], brief(b, a), more[1], if minor { "One of them is a child: nothing unsuitable. " } else { "Nothing explicit. " });
        vec![Turn::new(Who::System, sys), Turn::new(Who::User, format!("{x} and {y} stop to talk. {x} speaks first."))]
    }

    // ------------------------------------------------------------- what comes of it

    fn digest(&mut self, j: Job, r: Reply) {
        let now = self.soc.clock.t;
        match j.aim.clone() {
            Aim::Agent(ask) => self.answered(j, r, ask),
            Aim::Chat { with } => {
                let (a, b) = (self.soc.p(j.who).given.clone(), self.soc.p(with).given.clone());
                let (v, warm) = parse_chat(&r.text, (j.who, &a), (with, &b));
                if v.is_empty() {
                    return;
                }
                for (i, o, n) in [(j.who, with, &b), (with, j.who, &a)] {
                    let t = self.soc.p_mut(i).tie_mut(o, now);
                    t.like = (t.like + warm).clamp(-1.0, 1.0);
                    t.last = now;
                    let word = v.iter().rev().find(|l| l.0 == o).map_or(String::new(), |l| l.1.clone());
                    self.soc.p_mut(i).note(now, format!("Talked with {n}. They said: \"{word}\""), 0.2, vec![o]);
                }
                self.soc.talked_with(j.who, with, warm);
                if let Some(Some(l)) = self.at.get(&j.who).map(|i| self.live[*i].as_mut()) {
                    if let Some(c) = &mut l.chat {
                        c.left = c.left.max(v.len() as u8 + 1);
                    }
                }
                self.brain.scripts.insert((j.who, with), v);
                if self.brain.scripts.len() > 12 {
                    let gone: Vec<(Id, Id)> = self.brain.scripts.keys().filter(|k| self.get(k.0).is_none_or(|a| a.chat.is_none())).copied().collect();
                    gone.iter().for_each(|k| { self.brain.scripts.remove(k); });
                }
            }
            Aim::Reflect { with } => {
                for l in r.text.lines().take(4) {
                    let l = l.trim().trim_start_matches(['-', '*', ' ']);
                    let k = l.chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
                    let w = k.parse::<f32>().unwrap_or(5.0).clamp(1.0, 10.0) / 10.0;
                    let t = l[k.len()..].trim_start_matches(['.', ':', ')', '-', ' ', '/']).trim();
                    self.soc.p_mut(j.who).note(now, t, w, vec![with]);
                }
            }
            Aim::Write { key } => {
                self.brain.pace = self.brain.pace * 0.7 + j.since.elapsed().as_secs_f32() * 0.3;
                self.put_in_words(key, &r)
            }
            Aim::Sign { of } => self.hear_names(&of, &r),
            Aim::Counsel { on } => self.take_counsel(on, Some(&r)),
            Aim::Talk | Aim::Muse => {}
        }
    }

    /// Carry out whatever was called for, and write down what came of it for the next
    /// round. True if there was anything.
    fn run_calls(&mut self, j: &mut Job, r: &Reply, mut talk: Option<&mut Parley>) -> bool {
        if r.calls.is_empty() {
            return false;
        }
        let mut t = Turn::new(Who::Assistant, r.text.clone());
        t.calls = r.calls.iter().take(8).cloned().collect();
        j.turns.push(t);
        for c in r.calls.iter().take(8) {
            let known = j.kit.iter().any(|k| k.name == c.name);
            let out = if known { self.act_on(j.who, c, talk.as_deref_mut()) } else { format!("You cannot \"{}\" now.", c.name) };
            let mut a = Turn::new(Who::Tool, out);
            a.reply_to = c.id.clone();
            j.turns.push(a);
        }
        true
    }

    // ------------------------------------------------------------- speaking with the player

    /// Have somebody think out loud, once, to whoever can hear it. The words turn up among
    /// everything else that has passed between them (`Person::words`).
    pub fn ask_thought(&mut self, who: Id) -> bool {
        if let Some(t) = self.last_thought(who) {
            // (they have only just thought something, and that is what it is)
            let now = self.soc.clock.t;
            if !self.soc.p(who).words.iter().rev().take(6).any(|w| w.text == t) {
                self.soc.p_mut(who).keep_word(now, Voice::Mind, t);
                return true;
            }
        }
        if !self.brain.speaks_for(who) {
            return false;
        }
        let you = prompt::called(&self.soc, who, PLAYER);
        let sys = self.mind(who, &[PLAYER], "", 8).fit(self.space(&[], 500));
        let ask = format!("{you} is standing in front of you. Nobody can hear what you think. What is going through your head at this moment? One short sentence, in the first person, exactly as you would think it. Do not say it to anybody.");
        self.brain.send(Aim::Muse, who, vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)], vec![], 0, Instant::now());
        true
    }
    /// Take in whatever has been answered while the world stands still. True while there is
    /// a thought still to come.
    pub fn listen(&mut self) -> bool {
        if !self.brain.waiting.values().any(|w| w.0 == Aim::Muse) {
            return false;
        }
        self.gather_answers();
        self.brain.waiting.values().any(|w| w.0 == Aim::Muse)
    }

    /// Put what has been said to whoever is being spoken to. With `decided`, only the
    /// words are theirs to choose.
    pub fn ask_mind(&mut self, t: &mut Parley, decided: Option<&str>) -> bool {
        if !self.brain.speaks_for(t.with) {
            return false;
        }
        let own = self.brain.agents.on(t.with) && decided.is_none();
        let mut kit = if own { self.tools_in_talk(t.with) } else { self.tools_for(t.with, true, false) };
        if decided.is_some() {
            // (whether they come along has been settled)
            kit.retain(|t| !matches!(t.name, "follow" | "be_carried" | "ask_to_be_put" | "stay_behind"));
        }
        let turns = self.talk_turns(t, decided, &kit);
        self.brain.ready = None;
        self.brain.waiting.retain(|_, w| w.0 != Aim::Talk);
        self.brain.send(Aim::Talk, t.with, turns, kit, 0, Instant::now());
        t.waiting = true;
        true
    }

    /// Has the answer come? Takes it into the conversation when it has. Call it freely,
    /// even while the world stands still.
    pub fn hear_mind(&mut self, t: &mut Parley) -> bool {
        if !t.waiting {
            return false;
        }
        self.gather_answers();
        let Some((mut j, r)) = self.brain.ready.take() else {
            if self.brain.talking() {
                return false;
            }
            // switched off in the middle of it: they answer for themselves
            t.waiting = false;
            let back = t.fallback.take().unwrap_or_else(|| "Hm. I was somewhere else. What did you say?".into());
            t.said.push((false, back));
            return true;
        };
        if j.who != t.with {
            return false;
        }
        let name = self.soc.p(j.who).given.clone();
        let r = match r {
            Ok(r) => r,
            Err(_) => {
                // nobody there: they answer for themselves
                t.waiting = false;
                let back = t.fallback.take().unwrap_or_else(|| "Hm. I was somewhere else. What did you say?".into());
                t.said.push((false, back));
                return true;
            }
        };
        let had = t.said.len();
        let did = if self.brain.agents.on(j.who) { self.acts_in_talk(j.who, &r, &j.kit.clone(), &mut j.turns, t) } else { self.run_calls(&mut j, &r, Some(t)) };
        let words = clean(&r.text, &name);
        let spoke = t.said.len() > had;
        // they acted without a word: let them see what came of it, and speak
        if did && words.is_empty() && !spoke && j.round < 4 && !t.over {
            j.round += 1;
            self.brain.send(Aim::Talk, j.who, j.turns, j.kit, j.round, j.since);
            return false;
        }
        t.waiting = false;
        if !words.is_empty() {
            t.said.push((false, words));
        } else if !spoke {
            let back = t.fallback.take().unwrap_or_else(|| "...".into());
            t.said.push((false, back));
        }
        t.fallback = None;
        true
    }

    /// The conversation is over: what do they take away from it?
    pub fn look_back(&mut self, t: &Parley) {
        let mine = t.said.iter().filter(|x| x.0).count();
        if mine == 0 {
            return;
        }
        if self.has_spoken_with_you(t) {
            // (whoever has this for a mind makes of it what they make of it)
            return;
        }
        let now = self.soc.clock.t;
        let you = prompt::called(&self.soc, t.with, PLAYER);
        if self.brain.up() && mine > 1 {
            let words = t.said.iter().rev().take(16).rev().map(|(m, x)| format!("{}: {x}", if *m { "They" } else { "You" })).collect::<Vec<_>>().join("\n");
            let sys = format!("{}\n\nYou have just finished speaking with {you}.", prompt::card(&self.soc, t.with));
            let ask = format!("{words}\n\nWrite down what is worth remembering of that, one to three lines, in your own voice. Begin each line with a number from 1 to 10 for how much it matters.");
            self.brain.send(Aim::Reflect { with: PLAYER }, t.with, vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)], vec![], 0, Instant::now());
        } else if let Some((_, x)) = t.said.iter().rev().find(|x| x.0) {
            let line = format!("Spoke with {you}. They said: \"{}\"", x.chars().take(140).collect::<String>());
            self.soc.p_mut(t.with).note(now, line, 0.3, vec![PLAYER]);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::life::item::*;
    use crate::life::live::Live;
    use crate::life::ropes::tests::floor;
    use crate::life::society::tests::world;
    use crate::llm::wire::tests::serve;
    use glam::Vec3;
    use serde_json::{json, Value};

    pub fn staged(n: usize) -> (Stage, Vec<Id>) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let ids: Vec<Id> = st.soc.people.iter().skip(2).filter(|p| !p.made() && p.age(&c) > 25.0 && p.role != Role::Stock && p.post.is_some() && p.town == 0).map(|p| p.id).take(n).collect();
        st.you = crate::life::stage::You { pos: Vec3::new(2.0, 64.0, 2.0), eye: Vec3::new(2.0, 65.6, 2.0), here: true, ..Default::default() };
        st.soc.p_mut(PLAYER).bag = Bag::sized(36);
        for (k, id) in ids.iter().enumerate() {
            st.at.insert(*id, k);
            let mut l = Live::new(*id, Vec3::new(3.0 + k as f32, 64.0, 3.0), 0.0, 1.7, 3);
            l.busy_with_you = k == 0;
            st.live.push(Some(Box::new(l)));
            st.soc.live.insert(*id);
        }
        st.sit_in(0.05);
        (st, ids)
    }
    /// Go on until something is so, or for eight seconds.
    pub fn until(st: &mut Stage, ok: impl Fn(&Stage) -> bool) -> bool {
        let from = Instant::now();
        while !ok(st) && from.elapsed().as_secs() < 8 {
            st.ponder(0.3);
            std::thread::sleep(Duration::from_millis(4));
        }
        ok(st)
    }
    pub fn said(text: &str, calls: Vec<(&str, Value)>) -> (u16, Value) {
        let c: Vec<Value> = calls.into_iter().enumerate().map(|(i, (n, a))| json!({ "id": format!("c{i}"), "type": "function", "function": { "name": n, "arguments": a.to_string() } })).collect();
        (200, json!({ "choices": [{ "message": { "role": "assistant", "content": text, "tool_calls": c } }], "usage": { "prompt_tokens": 900, "completion_tokens": 30 } }))
    }
    fn wait(st: &mut Stage, t: &mut Parley) {
        let from = Instant::now();
        while t.waiting && from.elapsed().as_secs() < 8 {
            st.hear_mind(t);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!t.waiting, "an answer came");
    }

    #[test]
    fn a_mind_speaks_and_acts() {
        let (mut st, ids) = staged(2);
        let who = ids[0];
        let bread = by_name("loaf of bread").expect("bread");
        // (whoever it is may have some already)
        let had = st.soc.p(who).bag.count(bread);
        st.soc.p_mut(who).bag.give(bread, 2);
        let n = std::sync::atomic::AtomicUsize::new(0);
        let (url, heard) = serve(move |_, _| match n.fetch_add(1, Relaxed) {
            // first it only acts; told what came of that, it speaks
            0 => said("", vec![("give", json!({ "person": "the traveller", "item": "bread", "count": "2" })), ("regard", json!({ "person": "", "like": 1, "trust": 0.5, "why": "they asked nicely" })), ("sprout_wings", json!({}))]),
            _ => said("*smiles* \"Eat. Then talk.\"", vec![]),
        });
        st.brain.set(true, false, Dial { url, ..Default::default() });
        // (it is their mind, and not only their tongue)
        st.awaken(who, true).expect("they are grown");
        let mut t = Parley { with: who, ..Default::default() };
        t.said.push((true, "I have not eaten since the river.".into()));
        assert!(st.ask_mind(&mut t, None));
        wait(&mut st, &mut t);
        assert_eq!(t.said.last(), Some(&(false, "\"Eat. Then talk.\"".trim_matches('"').to_string())));
        assert_eq!((st.soc.p(PLAYER).bag.count(bread), st.soc.p(who).bag.count(bread)), (2, had), "the bread changed hands");
        assert!(st.soc.p(who).tie(PLAYER).expect("a tie").like > 0.25);
        assert!(st.soc.p(who).journal.iter().any(|x| x.text.contains("asked nicely")));
        let h = heard.lock().expect("log");
        let m = h[1].1["messages"].as_array().expect("messages");
        let sys = m[0]["content"].as_str().unwrap_or("");
        assert!(sys.contains(&st.soc.p(who).name()) && sys.contains("Stay in character"), "{} is not in: {sys}", st.soc.p(who).name());
        let last: Vec<&str> = m.iter().rev().take(3).filter_map(|x| x["content"].as_str()).collect();
        assert!(last.iter().any(|x| x.contains("You cannot \"sprout_wings\"")) && last.iter().any(|x| x.contains("hand over two loaves of bread")), "{last:?}");
        assert!(h[0].1["tools"].as_array().is_some_and(|t| t.len() > 12));
    }

    #[test]
    fn silence_is_covered_for() {
        let (mut st, ids) = staged(1);
        st.brain.set(true, false, Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() });
        let mut t = Parley { with: ids[0], fallback: Some("Mornin'.".into()), ..Default::default() };
        t.said.push((true, "Hello.".into()));
        assert!(st.ask_mind(&mut t, Some("Mornin'.")));
        wait(&mut st, &mut t);
        assert_eq!(t.said.last(), Some(&(false, "Mornin'.".to_string())));
        assert!(st.brain.trouble.is_some() && !st.brain.up());
        assert!(!st.ask_mind(&mut t, None), "it is left alone for a while");
    }

    /// Whoever switches the model off while somebody is thinking of an answer still gets one.
    #[test]
    fn switched_off_in_the_middle_of_it() {
        let (mut st, ids) = staged(1);
        let far = Dial { url: "http://127.0.0.1:9/v1".into(), ..Default::default() };
        st.brain.set(true, false, far.clone());
        for early in [true, false] {
            let mut t = Parley { with: ids[0], fallback: Some("Mornin'.".into()), ..Default::default() };
            (st.brain.quiet, st.brain.fails) = (0.0, 0);
            assert!(st.ask_mind(&mut t, Some("Mornin'.")) && t.waiting);
            if early {
                st.brain.set(false, false, far.clone());
            } else {
                // asked elsewhere from now on, by others
                st.brain.set(true, false, Dial { abreast: 5, ..far.clone() });
            }
            wait(&mut st, &mut t);
            assert_eq!(t.said, [(false, "Mornin'.".to_string())]);
            assert!(!t.waiting && !st.brain.talking());
            st.brain.set(true, false, far.clone());
        }
    }

    /// What still waited its turn when it was switched off has not been asked: nobody goes on waiting for the answer, and it can be
    /// asked another time.
    #[test]
    fn what_still_waited_its_turn() {
        let go = Arc::new(AtomicBool::new(false));
        let g = go.clone();
        let (url, _) = serve(move |_, _| {
            while !g.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(5));
            }
            said("Hm.", vec![])
        });
        // (one at a time: whatever comes after the first has to wait for it)
        let dial = Dial { url, abreast: 1, ..Default::default() };
        let mut b = Brain::default();
        b.set(true, false, dial.clone());
        let door = |k: u16| -> crate::llm::signs::Door { (0, k, 7) };
        for k in 0..3u16 {
            b.tried.insert(door(k), 1);
            b.asked.insert((k as u32, 3));
            b.send(Aim::Sign { of: vec![door(k)] }, 7, vec![Turn::new(Who::User, "?")], vec![], 0, Instant::now());
            b.send(Aim::Write { key: (k as u32, 3) }, 0, vec![Turn::new(Who::User, "?")], vec![], 0, Instant::now());
        }
        let doors = |b: &Brain| (0..3u16).filter(|k| b.naming(&door(*k))).count();
        let pages = |b: &Brain| (0..3u32).filter(|k| b.writing((*k, 3))).count();
        assert_eq!((doors(&b), pages(&b)), (3, 3));
        b.set(false, false, dial);
        assert!(doors(&b) + pages(&b) <= 1, "{} doors and {} pages are waited for, and nobody has been asked", doors(&b), pages(&b));
        assert!(b.tried.len() + b.asked.len() <= 1 && b.load().1 == 0, "{:?}, {:?}", b.tried, b.asked);
        go.store(true, Relaxed);
    }

    /// Whatever a model has room for, somebody knows who they are, whom they are speaking to and what is not said; and the more
    /// room there is, the more they know.
    #[test]
    fn as_much_as_there_is_room_for() {
        let (mut st, ids) = staged(2);
        let who = ids[0];
        let now = st.soc.clock.t;
        // (somebody with a family)
        st.soc.p_mut(who).tie_mut(ids[1], now).kin = crate::life::person::Kin::Sibling;
        for i in 0..30 {
            st.soc.p_mut(who).note(now - i as f64 * 9000.0, format!("Something happened on the day that I call number {i}, and it had to do with a goose, a ladder, and the wrong door."), 0.5, vec![]);
            st.soc.p_mut(who).keep_word(now, if i % 2 == 0 { Voice::You } else { Voice::Them }, format!("And this was said, the time before number {i}."));
        }
        let ti = st.soc.p(who).town as usize;
        st.soc.towns[ti].finds.push(crate::life::society::Find { what: "a door in a hill".into(), by: ids[1], t: now, at: [9000, 70, 9000], ..Default::default() });
        let mut t = Parley { with: who, ..Default::default() };
        t.said.push((true, "Do you know the goose?".into()));
        let mut had = 0;
        for context in [2048u32, 4096, 8192, 16384, 65536] {
            st.brain.set(true, true, Dial { url: "http://127.0.0.1:9/v1".into(), context, ..Default::default() });
            let kit = st.tools_for(who, true, true);
            let v = st.talk_turns(&t, None, &kit);
            let size = v.iter().map(|t| t.content.len() + 40).sum::<usize>() + kit.iter().map(|t| t.size()).sum::<usize>();
            let sys = &v[0].content;
            eprintln!("{context}: {} letters of prompt, {} tools, {size} in all of {}", sys.len(), kit.len(), (context - 400) * 7 / 2);
            assert!(size <= (context as usize - 400) * 7 / 2, "{size} is too much for {context}");
            assert!(sys.starts_with("The year is") || sys.starts_with("You are"), "{sys}");
            assert!(sys.contains(&st.soc.p(who).name()) && sys.contains("Stay in character") && sys.contains("You are speaking with") && sys.contains("Answer with only the words"), "{context}: {sys}");
            assert!(v.last().is_some_and(|l| l.content.contains("the goose")));
            assert!(sys.len() >= had && kit.len() >= 8, "{} tools", kit.len());
            had = sys.len();
            // nothing is cut off in the middle
            assert_eq!(fit(&v, &Dial { context, ..Default::default() }, &kit), v);
            if context == 16384 {
                eprintln!("{sys}");
                for x in ["You have on", "People in your life", "Your family", "Prices:", "a door in a hill", "What is told of", "What has passed between", "What you remember"] {
                    assert!(sys.contains(x), "nothing about: {x}");
                }
            }
        }
        // and everybody knows which street their own door is on
        let v: Vec<String> = st.soc.land.towns[ti].lots.iter().filter(|l| l.plot == 0).map(|l| st.soc.address([l.entry[0] as f32, l.entry[1] as f32, l.entry[2] as f32], 14.0)).collect();
        let (all, both) = (v.iter().filter(|a| !a.is_empty()).count(), v.iter().filter(|a| a.contains(", in ")).count());
        eprintln!("of {} doors {all} are somewhere with a name, and {both} on a street that has one: {:?}", v.len(), v.iter().filter(|a| a.contains(", in ")).step_by(both / 3 + 1).collect::<Vec<_>>());
        assert!(all * 10 > v.len() * 9 && both > 10);
        // and in the street they know where they are, and are told it once
        let door = st.soc.land.towns[ti].lots.iter().filter(|l| l.plot == 0).map(|l| [l.entry[0] as f32, l.entry[1] as f32, l.entry[2] as f32]).find(|a| st.soc.address(*a, 14.0).contains(", in ")).expect("a street with a name");
        st.get_mut(who).expect("somebody").pos = door.into();
        let (at, sees) = (st.soc.address(door, 14.0), prompt::scene(&st, who));
        assert!(sees.contains(&format!(", {at}.")) && sees.matches(" one says: ").count() == 1, "{at}: {sees}");
        // something that was never measured is cut where it hurts least
        let long = Turn::new(Who::System, format!("You are Ada. {} Stay in character always.", "And so on. ".repeat(3000)));
        let v = fit(&[long], &Dial { context: 2048, ..Default::default() }, &[]);
        assert!(v[0].content.len() < 6000 && v[0].content.starts_with("You are Ada") && v[0].content.ends_with("Stay in character always."));
    }

    #[test]
    fn a_scene_is_read_from_a_page() {
        let (v, w) = parse_chat("**Wren:** You're late.\nTam: *shrugs* The road was wet.\nNarrator: They sit.\nWren: It's always wet.\nAFTER: warmer, a little", (7, "Wren"), (9, "Tam"));
        assert_eq!(v, [(7, "You're late.".to_string()), (9, "The road was wet.".into()), (7, "It's always wet.".into())]);
        assert!(w > 0.0);
        assert_eq!(clean("Wren: \"Go home.\"", "Wren"), "Go home.");
    }

    #[test]
    fn the_young_are_left_out_of_it() {
        let (mut st, ids) = staged(1);
        let c = st.soc.clock;
        let kid = st.soc.people.iter().skip(2).find(|p| p.alive() && p.age(&c) < 14.0 && p.town == 0).expect("a child").id;
        let names: Vec<&str> = tools::kit(&st, kid, true, true).iter().map(|t| t.name).collect();
        assert!(!names.iter().any(|n| matches!(*n, "court" | "marry" | "attack" | "follow" | "hire")), "{names:?}");
        assert!(prompt::rules(&st.soc, kid).contains("You are a child"));
        let mut call = |who: Id, n: &str, a: Value| st.act_on(who, &wire::Call { id: "x".into(), name: n.into(), args: a }, None);
        assert_eq!(call(kid, "feel", json!({ "emotion": "love", "strength": 1 })), "You are too young for that.");
        let name = call(ids[0], "attack", json!({ "person": "nobody at all", "why": "" }));
        assert!(name.contains("nobody called"));
    }
}
