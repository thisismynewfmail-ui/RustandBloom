//! The language model at work: a queue of things to be thought about, a few threads that
//! wait on the server, and what is done with the answers.
//!
//! Nobody in the world ever waits. A question goes out, life carries on, and the answer
//! is acted on whenever it comes; if it never comes, people speak and decide as they
//! would have without it.

use super::prompt;
use super::tools;
use super::wire::{self, Dial, Reply, Tool, Turn, Who};
use crate::life::beast;
use crate::life::item::*;
use crate::life::live::React;
use crate::life::person::{Id, *};
use crate::life::stage::Stage;
use crate::life::talk::Parley;
use crate::world::props::p;
use parking_lot::{Condvar, Mutex, RwLock};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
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
    /// somebody alone with their thoughts
    Think,
    /// what to carry away from a conversation
    Reflect { with: Id },
    Write { key: (u32, u16) },
    /// what goes through a head, for somebody who can hear it
    Muse,
}

#[derive(Clone)]
struct Job {
    id: u64,
    aim: Aim,
    who: Id,
    turns: Vec<Turn>,
    kit: Vec<&'static Tool>,
    round: u8,
    since: Instant,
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
            let r = wire::chat(&d, &fit(&job.turns, &d), &job.kit, secs);
            self.done.lock().push((job, r));
            self.busy.fetch_sub(1, Relaxed);
        }
    }
}

/// Cut a conversation down to what the model can hold: the oldest of it goes first, the
/// person themselves never does.
fn fit(turns: &[Turn], d: &Dial) -> Vec<Turn> {
    let room = (d.context.saturating_sub(d.most + 1400)).max(700) as usize * 7 / 2;
    let mut v = turns.to_vec();
    let size = |v: &[Turn]| v.iter().map(|t| t.content.len() + 40).sum::<usize>();
    while size(&v) > room && v.len() > 2 {
        // an answer without its question would only confuse
        v.remove(1);
        while v.len() > 2 && (v[1].role == Who::Tool || v[1].role == Who::Assistant) {
            v.remove(1);
        }
    }
    if size(&v) > room {
        let c = &mut v[0].content;
        let mut k = room.min(c.len());
        while !c.is_char_boundary(k) {
            k -= 1;
        }
        c.truncate(k);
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

/// Everything the model has been asked to write, kept so that a book says the same thing
/// twice.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Library {
    pub pages: Vec<((u32, u16), String, String)>,
}

#[derive(Default)]
pub struct Brain {
    pool: Option<Arc<Pool>>,
    /// speaks for people
    pub on: bool,
    /// and decides for them
    pub whole: bool,
    next: u64,
    /// answers still to come, and what for
    waiting: FxHashMap<u64, (Aim, Id)>,
    /// people who have something to answer to
    stirred: VecDeque<Id>,
    /// when each last had a thought of their own
    last: FxHashMap<Id, f64>,
    /// conversations wanted by pairs who have just begun one
    pairs: Vec<(Id, Id)>,
    /// what two people are going to say to one another
    pub scripts: FxHashMap<(Id, Id), VecDeque<(Id, String)>>,
    pub library: Library,
    asked: FxHashSet<(u32, u16)>,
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
    /// Switch it on or off, and tell it whom to ask.
    pub fn set(&mut self, on: bool, whole: bool, dial: Dial) {
        (self.on, self.whole) = (on || whole, whole);
        let same = self.pool.as_ref().is_some_and(|p| p.dial.read().abreast == dial.abreast);
        if self.on && !same {
            if let Some(p) = self.pool.take() {
                p.open.store(false, Relaxed);
                p.bell.notify_all();
            }
            self.pool = Some(Pool::start(dial));
            self.waiting.clear();
        } else if let Some(p) = &self.pool {
            if *p.dial.read() != dial {
                (self.quiet, self.fails) = (0.0, 0);
                *p.dial.write() = dial;
            }
        }
        if !self.on {
            if let Some(p) = &self.pool {
                // nobody is going to answer these any more, so nobody is to wait for it
                for j in p.queue.lock().drain(..) {
                    self.waiting.remove(&j.id);
                }
            }
            self.stirred.clear();
            self.pairs.clear();
        }
    }
    /// Is anybody there to ask?
    pub fn up(&self) -> bool {
        self.on && self.pool.is_some() && self.quiet <= 0.0
    }
    /// How many are being thought about now, and how many wait.
    pub fn load(&self) -> (usize, usize) {
        self.pool.as_ref().map_or((0, 0), |p| (p.busy.load(Relaxed), p.queue.lock().len()))
    }
    /// Something has happened to somebody that they ought to think about.
    pub fn stir(&mut self, who: Id) {
        if self.whole && who > PLAYER && !self.stirred.contains(&who) {
            self.stirred.push_back(who);
            if self.stirred.len() > 40 {
                self.stirred.pop_front();
            }
        }
    }
    /// Two people have stopped to talk where the player might hear.
    pub fn overhear(&mut self, a: Id, b: Id) {
        if self.up() && self.pairs.len() < 4 {
            self.pairs.push((a, b));
        }
    }
    pub fn talking(&self) -> bool {
        self.waiting.values().any(|w| w.0 == Aim::Talk)
    }

    fn send(&mut self, aim: Aim, who: Id, turns: Vec<Turn>, kit: Vec<&'static Tool>, round: u8, since: Instant) {
        let Some(p) = &self.pool else { return };
        self.next += 1;
        let j = Job { id: self.next, aim: aim.clone(), who, turns, kit, round, since };
        self.waiting.insert(j.id, (aim.clone(), who));
        let mut q = p.queue.lock();
        // the player is never kept waiting behind somebody's daydream
        if matches!(aim, Aim::Talk | Aim::Muse) { q.push_front(j) } else { q.push_back(j) }
        p.bell.notify_one();
    }

    fn note_down(&mut self, j: &Job, r: &Result<Reply, String>, name: &str) {
        let what = match &j.aim { Aim::Talk => format!("{name}, to you"), Aim::Chat { .. } => format!("{name}, overheard"), Aim::Think => format!("{name}, thinking"), Aim::Reflect { .. } => format!("{name}, looking back"), Aim::Write { .. } => "something written".into(), Aim::Muse => format!("{name}, to themselves") };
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
fn clean(t: &str, name: &str) -> String {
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
        if !self.brain.on {
            return;
        }
        self.brain.quiet = (self.brain.quiet - dt).max(0.0);
        self.brain.t -= dt;
        self.gather_answers();
        if self.brain.t > 0.0 || !self.brain.up() || self.brain.talking() || self.you.in_talk {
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
            let close = |i: Id| self.get(i).is_some_and(|l| (l.pos - self.you.pos).length() < 15.0 && l.chat.is_some());
            if close(a) && close(b) && !self.brain.scripts.contains_key(&(a, b)) {
                let t = self.chat_turns(a, b);
                self.brain.send(Aim::Chat { with: b }, a, t, vec![], 0, Instant::now());
            }
            return;
        }
        if self.brain.whole {
            if let Some(who) = self.next_mind() {
                let now = self.soc.clock.t;
                self.brain.last.insert(who, now);
                let (t, k) = (self.think_turns(who), tools::kit(self, who, false, true));
                self.brain.send(Aim::Think, who, t, k, 0, Instant::now());
            }
        }
    }

    /// Whatever has come back since last time.
    fn gather_answers(&mut self) {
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

    /// Whose turn it is to think: whoever has cause, then whoever is nearest and has gone
    /// longest without, and now and then somebody far away.
    fn next_mind(&mut self) -> Option<Id> {
        let now = self.soc.clock.t;
        let fit = |st: &Stage, i: Id| i > PLAYER && i < beast::BEAST0 && st.soc.p(i).alive() && st.soc.p(i).body.conscious() && st.soc.p(i).age(&st.soc.clock) > 6.0;
        while let Some(i) = self.brain.stirred.pop_front() {
            if fit(self, i) {
                return Some(i);
            }
        }
        let me = self.you.pos;
        let mut best: Option<(f32, Id)> = None;
        for a in self.live.iter().flatten() {
            if !fit(self, a.id) || a.react.urgent() || a.busy_with_you || a.posed || self.soc.errands[a.id as usize].as_ref().is_some_and(|e| e.goal == crate::life::mind::Goal::Sleep) {
                continue;
            }
            let since = self.brain.last.get(&a.id).map_or(600.0, |t| now - t) as f32;
            if since < 40.0 {
                continue;
            }
            let k = since.min(600.0) / 60.0 - (a.pos - me).length() / 14.0 + if self.soc.p(a.id).follows == PLAYER { 3.0 } else { 0.0 };
            if best.is_none_or(|b| k > b.0) {
                best = Some((k, a.id));
            }
        }
        if let Some((_, i)) = best.filter(|_| !self.rng.chance(0.2)) {
            return Some(i);
        }
        // elsewhere: the powerful, the restless and the player's acquaintances first
        let n = self.soc.people.len();
        let some: Vec<Id> = (0..40).map(|_| self.rng.below(n) as Id).collect();
        some.into_iter().filter(|i| fit(self, *i) && !self.at.contains_key(i)).max_by_key(|i| {
            let q = self.soc.p(*i);
            matches!(q.role, Role::Mayor | Role::Ruler | Role::Captain | Role::Explorer | Role::Trader) as u32 * 2 + q.tie(PLAYER).is_some() as u32 * 3 + q.has_tag("adventurous") as u32
        })
    }

    // ------------------------------------------------------------- what is asked

    fn mind(&self, who: Id, about: &[Id], words: &str, n: usize) -> String {
        let s = &self.soc;
        let v = prompt::recall(s, who, about, words, n);
        let mut o = format!("{}\n\n{}", prompt::card(s, who), prompt::scene(self, who));
        if !v.is_empty() {
            o += &format!("\n\nWhat you remember:\n- {}", v.join("\n- "));
        }
        o + "\n\n" + &prompt::rules(s, who)
    }

    fn think_turns(&self, who: Id) -> Vec<Turn> {
        let near: Vec<Id> = self.get(who).map(|a| self.near(a.pos, 12.0).filter(|x| x.id != who && x.id < beast::BEAST0).map(|x| x.id).collect()).unwrap_or_default();
        let sys = format!("{}\n\n{TOOLSMITH}", self.mind(who, &near, &self.soc.p(who).dream, 14));
        let offers = self.soc.notices.iter().filter(|n| n.to == who && n.taker == 0).map(|n| format!(" {} asks you: \"{}\" ({:.0} coins; take_work {} to agree).", self.soc.p(n.by).name(), n.text, n.pay, n.id)).collect::<String>();
        vec![
            Turn::new(Who::System, sys),
            Turn::new(Who::User, format!("You have a moment to yourself.{offers} Think of what you need, whom you owe, what you were promised, what you want out of this life, and decide what to do next. Call the tools that do it: a plan of two or three steps is better than one. When you are done, say in one plain sentence what is on your mind.")),
        ]
    }

    fn talk_turns(&self, t: &Parley, decided: Option<&str>) -> Vec<Turn> {
        let s = &self.soc;
        let who = t.with;
        let last = t.said.iter().rev().find(|x| x.0).map_or("", |x| x.1.as_str());
        let you = prompt::called(s, who, PLAYER);
        let me = s.p(PLAYER);
        let standing: Vec<&str> = crate::life::talk::standing(s, Some(s.p(who).town)).iter().take(3).map(|x| x.0).collect();
        let mut sys = self.mind(who, &[PLAYER], last, 12);
        sys += &format!("\n\nYou are speaking with {you}{}. ", if t.phone { ", by telephone" } else { "" });
        sys += &match s.p(who).tie(PLAYER) { Some(k) => format!("To you they are this: {}. ", prompt::feeling(k)), None => "You have never seen them before. ".into() };
        sys += &format!("They look to be {} or so{}. In this town they are known as {}.", (me.age(&s.clock) / 5.0).round() as i32 * 5, if me.body.plight() > 0.2 { ", and hurt" } else { "" }, if standing.is_empty() { "nobody in particular".into() } else { standing.join(", ") });
        if t.hostile && !t.calmed {
            sys += " You were a breath away from violence. They can still talk you out of it, if what they say deserves it.";
        }
        sys += &format!("\n\nAnswer with only the words you say aloud, one to three sentences. {}", if self.brain.whole { TOOLSMITH } else { "You may also call tools to show a feeling or remember something." });
        let before: Vec<String> = s.p(who).words.iter().rev().skip(t.said.len().min(t.kept)).filter(|w| w.by != Voice::Mind).take(14).map(|w| match w.by { Voice::You => format!("They said: {}", w.text), Voice::Them => format!("You said: {}", w.text), _ => format!("({})", w.text.replace("You ", "They ")) }).collect();
        if !before.is_empty() {
            sys += &format!("\n\nWhat has passed between the two of you before, oldest first:\n{}", before.into_iter().rev().collect::<Vec<_>>().join("\n"));
        }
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

    fn chat_turns(&self, a: Id, b: Id) -> Vec<Turn> {
        let s = &self.soc;
        let brief = |i: Id, o: Id| {
            let q = s.p(i);
            let v = prompt::recall(s, i, &[o], "", 4);
            format!("{}: {}, {} years old. {}. Feeling {}. About {}: {}.{}", q.given, q.role.title(), q.age(&s.clock) as i32, crate::life::folk::traits(&q.tags), q.mood.top().0, s.p(o).given, q.tie(o).map_or("a stranger".into(), |t| format!("{}, {}", prompt::kin(t.kin), prompt::feeling(t))), if v.is_empty() { String::new() } else { format!(" Remembers: {}", v.join("; ")) })
        };
        let (x, y) = (s.p(a).given.clone(), s.p(b).given.clone());
        let minor = !s.p(a).adult(&s.clock) || !s.p(b).adult(&s.clock);
        let sys = format!("You write down what two people say to one another when they stop to talk. {}\n\n{}\n{}\n\nWrite four to eight short lines, each as NAME: words. Real talk: particular, a little sideways, about their own lives, their town, their troubles or each other. No narration. {}Finish with one line, AFTER: warmer, cooler or same.", prompt::scene(self, a), brief(a, b), brief(b, a), if minor { "One of them is a child: nothing unsuitable. " } else { "Nothing explicit. " });
        vec![Turn::new(Who::System, sys), Turn::new(Who::User, format!("{x} and {y} stop to talk. {x} speaks first."))]
    }

    // ------------------------------------------------------------- what comes of it

    fn digest(&mut self, mut j: Job, r: Reply) {
        let now = self.soc.clock.t;
        match j.aim.clone() {
            Aim::Think => {
                if !self.soc.p(j.who).alive() {
                    return;
                }
                let did = self.run_calls(&mut j, &r, None);
                if did && j.round < 4 {
                    j.round += 1;
                    self.brain.send(j.aim, j.who, j.turns, j.kit, j.round, j.since);
                    return;
                }
                let t = clean(&r.text, &self.soc.p(j.who).given.clone());
                if !t.is_empty() {
                    self.soc.p_mut(j.who).note(now, t, 0.25, vec![]);
                }
            }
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
                let t = r.text.trim();
                let (a, b) = t.split_once('\n').unwrap_or(("Untitled", t));
                if b.trim().len() > 20 {
                    let title = a.trim().trim_start_matches('#').trim_start_matches("Title:").trim().trim_matches(['"', '*', ' ']).chars().take(80).collect();
                    self.brain.library.pages.push((key, title, b.trim().replace("**", "")));
                }
                self.brain.asked.remove(&key);
            }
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
        if !self.brain.up() {
            return false;
        }
        let you = prompt::called(&self.soc, who, PLAYER);
        let sys = self.mind(who, &[PLAYER], "", 8);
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
        if !self.brain.up() {
            return false;
        }
        let turns = self.talk_turns(t, decided);
        let kit = tools::kit(self, t.with, true, self.brain.whole && decided.is_none());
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
        let did = self.run_calls(&mut j, &r, Some(t));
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

    // ------------------------------------------------------------- things to read

    /// The words on something, if they have been written. Asks for them if not.
    pub fn page(&mut self, seed: u32, kind: u16) -> Option<(String, String)> {
        let key = (seed, kind);
        if let Some(x) = self.brain.library.pages.iter().find(|x| x.0 == key) {
            return Some((x.1.clone(), x.2.clone()));
        }
        if self.brain.up() && self.brain.asked.insert(key) {
            let (title, facts) = self.text_of(seed, kind);
            let town = self.soc.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map_or(0, |t| t.place);
            let q = &self.soc.land.history.places[town as usize];
            let c = q.culture as usize;
            let lore = self.soc.land.history.lore.peoples.iter().find(|x| x.culture as usize == c).map_or(String::new(), |x| x.brief());
            let ask = match kind {
                p::NEWSPAPER => format!("Write today's edition of a small-town newspaper for {}. First line: its name. Then three or four short items made out of the news below, and one advertisement.", q.name),
                p::LETTER => "Rewrite this as a private letter somebody left lying about: specific, unguarded, a little sad or a little funny. First line: a title for it.".to_string(),
                _ => format!("Write two or three pages of a real book from {}: a history, a manual, a sermon, a cookery book, a memoir or a children's tale, whichever suits. First line: the title. It should lean on the facts below but have a voice of its own.", crate::civ::style::PEOPLES[c.min(8)]),
            };
            let sys = format!("You are the many hands that write what people read in a dark, strange, pastoral world. It is the year {}. Machines come at night and count people. Nobody knows where the nine peoples came from. {lore} Never mention games or models. No markdown.", self.soc.clock.year());
            self.brain.send(Aim::Write { key }, 0, vec![Turn::new(Who::System, sys), Turn::new(Who::User, format!("{ask}\n\nFACTS\n{title}\n{facts}"))], vec![], 0, Instant::now());
        }
        None
    }
    /// Still being written?
    pub fn page_due(&self, seed: u32, kind: u16) -> bool {
        self.brain.up() && self.brain.asked.contains(&(seed, kind))
    }

    /// Somebody who has been wronged, helped or frightened thinks about it at once.
    pub fn stir_witnesses(&mut self) {
        if !self.brain.whole {
            return;
        }
        let v: Vec<Id> = self.live.iter().flatten().filter(|a| matches!(a.react, React::Fight { t, .. } | React::Flee { t, .. } if t < 0.1)).map(|a| a.id).collect();
        for i in v {
            self.brain.stir(i);
        }
    }

    /// Hand a written thing its words, so that it keeps them when it is carried off.
    pub fn bind_text(&mut self, s: &mut Stack, seed: u32) {
        if s.text.is_none() {
            if let Some(k) = prop_of(s.id).filter(|k| matches!(*k, p::BOOK | p::LETTER | p::NEWSPAPER)) {
                let (t, x) = self.page(seed, k).unwrap_or_else(|| self.text_of(seed, k));
                s.text = Some(format!("{t}\n\n{x}"));
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::life::live::Live;
    use crate::life::mind::Goal;
    use crate::life::ropes::tests::floor;
    use crate::life::society::tests::world;
    use crate::llm::wire::tests::serve;
    use glam::Vec3;
    use serde_json::{json, Value};

    pub fn staged(n: usize) -> (Stage, Vec<Id>) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let ids: Vec<Id> = st.soc.people.iter().skip(2).filter(|p| p.age(&c) > 25.0 && p.role != Role::Stock && p.post.is_some() && p.town == 0).map(|p| p.id).take(n).collect();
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
    fn said(text: &str, calls: Vec<(&str, Value)>) -> (u16, Value) {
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
        st.soc.p_mut(who).bag.give(bread, 2);
        let n = std::sync::atomic::AtomicUsize::new(0);
        let (url, heard) = serve(move |_, _| match n.fetch_add(1, Relaxed) {
            // first it only acts; told what came of that, it speaks
            0 => said("", vec![("give", json!({ "person": "the traveller", "item": "bread", "count": "2" })), ("regard", json!({ "person": "", "like": 1, "trust": 0.5, "why": "they asked nicely" })), ("sprout_wings", json!({}))]),
            _ => said("*smiles* \"Eat. Then talk.\"", vec![]),
        });
        st.brain.set(true, true, Dial { url, ..Default::default() });
        let mut t = Parley { with: who, ..Default::default() };
        t.said.push((true, "I have not eaten since the river.".into()));
        assert!(st.ask_mind(&mut t, None));
        wait(&mut st, &mut t);
        assert_eq!(t.said.last(), Some(&(false, "\"Eat. Then talk.\"".trim_matches('"').to_string())));
        assert_eq!((st.soc.p(PLAYER).bag.count(bread), st.soc.p(who).bag.count(bread)), (2, 0), "the bread changed hands");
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

    #[test]
    fn left_alone_they_make_plans() {
        let (mut st, ids) = staged(3);
        let other = st.soc.p(ids[1]).name();
        let (url, _) = serve(move |_, b| {
            let told = b["messages"].as_array().is_some_and(|m| m.iter().any(|x| x["role"] == "tool"));
            if told { return said("I will see it done.", vec![]) }
            said("", vec![("go", json!({ "what": "visit", "person": other, "why": "to clear the air" })), ("go", json!({ "what": "eat", "place": "home", "hour": 19, "why": "supper" })), ("remember", json!({ "text": "Never lend money to a miller.", "weight": 9 }))])
        });
        st.brain.set(true, true, Dial { url, ..Default::default() });
        st.brain.stir(ids[0]);
        let from = Instant::now();
        while st.soc.p(ids[0]).journal.len() < 2 && from.elapsed().as_secs() < 8 {
            st.ponder(0.3);
            std::thread::sleep(Duration::from_millis(5));
        }
        let q = st.soc.p(ids[0]);
        assert!(q.journal.iter().any(|n| n.text.contains("miller") && n.weight > 0.8), "{:?}", q.journal);
        assert!(q.journal.iter().any(|n| n.text == "I will see it done."));
        let e = st.soc.errands[ids[0] as usize].as_ref().expect("busy");
        assert_eq!((e.goal, e.with, e.why.as_str()), (Goal::Visit, ids[1], "to clear the air"), "the first step is under way");
        assert!(q.plan.len() == 1 && q.plan[0].goal == Goal::Eat && q.plan[0].hour == 19.0);
        assert!(st.brain.log.iter().any(|l| l.came.contains("go(")));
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
