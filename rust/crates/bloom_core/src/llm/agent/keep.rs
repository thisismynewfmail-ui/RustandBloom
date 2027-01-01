//! Their folders: `agent_npcs`, beside the worlds.
//!
//! Everybody for whom a model has ever been switched on has a folder of their own in there, made the first time that is done, and never thrown away
//! for being switched off:
//!
//! | file | what is in it |
//! |---|---|
//! | `config.json` | how it is switched for them, and whatever somebody has set there by hand (`Conf`) |
//! | `mind.json` | who they say they are, what they want and owe, what they think of whom, what is before them now, and the gist of what was |
//! | `memories.json` | everything they remember, each with when, who, where and how much it matters |
//! | `dialogue.jsonl` | every word that was said by them, to them and round them, and what passed between them and others besides; a line for each, and it only grows |
//! | `thoughts.jsonl` | every thought they were asked for, what they did about it, and what came of that |
//!
//! A world is put away whole or not at all, and these go with it: they are written with every saving of the world, before the page that says that it is
//! saved (`save::Keeper::write`), each beside the old one and then moved over it. If the lights go out in between, they know of a day that the world has
//! never had. So when a world is opened, whatever is later than its clock is put aside ([`rewind`]), and nobody remembers what has not happened. The
//! two logs are only ever added to; every line has a number, and a line whose number is in there already is not written twice.
//!
//! The folder of one of them is called after the world, the number they go by in it, and their name; but it is found by what stands in its
//! `config.json`, and may be called anything.

use super::{Agent, Conf, Line, Mind, Now, Thought, HELD};
use super::past::Past;
use crate::life::person::Id;
use crate::life::stage::Stage;
use parking_lot::Mutex;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

/// Up to which line each of the two logs stands in its file.
#[derive(Debug, Default)]
pub struct Filed {
    pub talk: AtomicU64,
    pub thoughts: AtomicU64,
}
/// One of them, copied out, so that they can go on living while it is written.
#[derive(Clone, Debug)]
pub struct Folder {
    pub at: PathBuf,
    conf: Conf,
    mind: Mind,
    past: Past,
    talk: Vec<Line>,
    thoughts: Vec<Thought>,
    filed: Arc<Filed>,
}
/// Two hands do not write in one folder.
static HAND: Mutex<()> = Mutex::new(());

const ABOUT: &str = "Everybody in here has, or has had, a language model for a mind (F6 in the game, True LLM Mode).\nOne folder for each of them:\n\n  config.json     how it is switched for them. You may change these while the game is not running:\n                    tempo    how readily they think: 1 is usual, 0.5 half as readily\n                    muses    whether their thoughts wander when nothing presses\n                    judges   whether they think twice about what cannot be taken back\n                    persona  anything they should know about themselves over and above what the world knows\n                    model    another model than the one in Settings, if your server has more than one\n                    temp     and how freely it speaks; -1 is as in Settings\n  mind.json       who they say they are, what they want, owe and have set going, what is before them now\n  memories.json   everything they remember\n  dialogue.jsonl  every word said by them, to them and round them, a line for each\n  thoughts.jsonl  every thought, what they did about it, and what came of that\n\nA world that is thrown away in the game takes its people's folders with it.\n";

fn put(p: &Path, bytes: &[u8]) -> Result<(), String> {
    let t = p.with_extension("part");
    fs::write(&t, bytes).map_err(|e| format!("{}: {e}", t.display()))?;
    fs::rename(&t, p).map_err(|e| format!("{}: {e}", p.display()))
}
fn pretty<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec_pretty(v).map_err(|e| e.to_string())
}
/// A name that any disk will take.
fn tidy(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '_' | '(' | ')' | '&' | ',') { c } else { '_' }).collect();
    t.trim().trim_end_matches('.').chars().take(80).collect::<String>().trim().to_string()
}
/// What a folder is called to begin with.
pub fn folder_name(world: &str, id: Id, name: &str) -> String {
    format!("{} - {id:05} {}", if world.is_empty() { "a world".into() } else { tidy(world) }, tidy(name))
}

/// A log in which every line has a number.
trait Numbered: Serialize + DeserializeOwned {
    fn n(&self) -> u64;
    fn t(&self) -> f64;
}
impl Numbered for Line {
    fn n(&self) -> u64 { self.n }
    fn t(&self) -> f64 { self.t }
}
impl Numbered for Thought {
    fn n(&self) -> u64 { self.n }
    fn t(&self) -> f64 { self.t }
}
/// The number of the last line that stands in a file, and whether it was ever finished.
fn last_in(p: &Path) -> (u64, bool) {
    let Ok(mut f) = fs::File::open(p) else { return (0, true) };
    let len = f.metadata().map_or(0, |m| m.len());
    if len == 0 {
        return (0, true);
    }
    let from = len.saturating_sub(64 << 10);
    let mut b = vec![];
    if f.seek(SeekFrom::Start(from)).is_err() || f.read_to_end(&mut b).is_err() {
        return (0, true);
    }
    let whole = b.last() == Some(&b'\n');
    let t = String::from_utf8_lossy(&b);
    let n = t.lines().rev().find_map(|l| serde_json::from_str::<serde_json::Value>(l).ok()?["n"].as_u64());
    (n.unwrap_or(0), whole)
}
/// Add to a log whatever is not in it yet. The number up to which it goes now.
fn add<T: Numbered>(p: &Path, v: &[T]) -> Result<u64, String> {
    let (last, whole) = last_in(p);
    let mut b = vec![];
    if !whole {
        // (somebody was cut off in the middle of a line)
        b.push(b'\n');
    }
    let mut n = last;
    for x in v.iter().filter(|x| x.n() > last) {
        serde_json::to_writer(&mut b, x).map_err(|e| e.to_string())?;
        b.push(b'\n');
        n = x.n();
    }
    if n > last {
        let mut f = fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?;
        f.write_all(&b).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(n)
}
/// Read a log, as far as that hour. What is later is put aside in a file of its own, and is not in it any more.
fn read_log<T: Numbered>(p: &Path, till: f64) -> Vec<T> {
    let Ok(t) = fs::read_to_string(p).or_else(|_| fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned())) else { return vec![] };
    let all: Vec<T> = t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let was = all.len();
    let v: Vec<T> = all.into_iter().filter(|x| x.t() <= till + 0.5).collect();
    if v.len() < was {
        let _ = fs::rename(p, p.with_extension("later.jsonl"));
        let mut b = vec![];
        for x in &v {
            if serde_json::to_writer(&mut b, x).is_ok() {
                b.push(b'\n');
            }
        }
        let _ = put(p, &b);
    }
    v
}
fn read<T: DeserializeOwned + Default>(p: &Path) -> T {
    let Ok(b) = fs::read(p) else { return T::default() };
    serde_json::from_slice(&b).unwrap_or_else(|_| {
        // (it cannot be read. It is not thrown away: somebody may want to look at what is left of it)
        let _ = fs::rename(p, p.with_extension("broken.json"));
        T::default()
    })
}

impl Folder {
    /// Put it on disk.
    pub fn write(&self) -> Result<(), String> {
        let _one = HAND.lock();
        fs::create_dir_all(&self.at).map_err(|e| format!("{}: {e}", self.at.display()))?;
        if let Some(root) = self.at.parent().map(|r| r.join("about.txt")).filter(|r| !r.exists()) {
            let _ = fs::write(root, ABOUT);
        }
        put(&self.at.join("config.json"), &pretty(&self.conf)?)?;
        put(&self.at.join("memories.json"), &serde_json::to_vec(&self.past).map_err(|e| e.to_string())?)?;
        self.filed.talk.fetch_max(add(&self.at.join("dialogue.jsonl"), &self.talk)?, Relaxed);
        self.filed.thoughts.fetch_max(add(&self.at.join("thoughts.jsonl"), &self.thoughts)?, Relaxed);
        put(&self.at.join("mind.json"), &pretty(&self.mind)?)
    }
}

/// One folder, as it stood at that hour. Nothing, if it belongs to another world, or to nobody.
fn open_one(at: &Path, world: &str, seed: u64, clock: f64) -> Option<Agent> {
    let conf: Conf = serde_json::from_slice(&fs::read(at.join("config.json")).ok()?).ok()?;
    if conf.world != world || conf.seed != seed || conf.id == 0 {
        return None;
    }
    let mut a = Agent { id: conf.id, conf, kept: true, dir: Some(at.to_path_buf()), ..Default::default() };
    a.mind = read(&at.join("mind.json"));
    a.past = read(&at.join("memories.json"));
    a.past.read_through();
    let (mut talk, mut thoughts): (Vec<Line>, Vec<Thought>) = (read_log(&at.join("dialogue.jsonl"), clock), read_log(&at.join("thoughts.jsonl"), clock));
    a.lines = (talk.last().map_or(0, |l| l.n), thoughts.last().map_or(0, |l| l.n));
    a.filed.talk.store(a.lines.0, Relaxed);
    a.filed.thoughts.store(a.lines.1, Relaxed);
    a.talk = talk.split_off(talk.len().saturating_sub(HELD));
    a.thoughts = thoughts.split_off(thoughts.len().saturating_sub(HELD));
    rewind(&mut a, clock);
    Some(a)
}
/// Nothing of what is later than that hour has happened.
pub fn rewind(a: &mut Agent, to: f64) {
    let m = &mut a.mind;
    a.past.rewind(to);
    m.wants.rewind(to);
    m.lately.retain(|b| b.t <= to + 0.5);
    m.views.values_mut().for_each(|v| v.retain(|x| x.0 <= to + 0.5));
    m.views.retain(|_, v| !v.is_empty());
    if m.t > to {
        m.t = to;
    }
    m.mark.note = m.mark.note.min(to);
    m.mark.words = m.mark.words.min(to);
    let day = (to / crate::time::DAY).floor() as i64;
    (m.day, m.night) = (m.day.min(day), m.night.min(day));
    if m.ended.as_ref().is_some_and(|e| e.0 > to + 0.5) {
        m.ended = None;
    }
    let had = a.conf.switched.len();
    a.conf.switched.retain(|s| s.0 <= to + 0.5);
    if a.conf.switched.len() < had {
        // (how they were switched at that hour)
        a.conf.on = a.conf.switched.last().is_some_and(|s| s.1);
    }
    if a.conf.since > to + 0.5 {
        // (and if that was before there ever was anything of the kind, there has not been)
        (a.conf.since, a.conf.on) = (0.0, false);
    }
}

impl Stage {
    /// Where their folders are to be found, all of them, and by what name this world goes. Whoever has one is remembered as they were at this hour; and
    /// whoever was switched on is so still. How many that is.
    pub fn minds_at(&mut self, root: impl Into<PathBuf>, world: &str) -> usize {
        let root = root.into();
        let (seed, now) = (self.soc.seed, self.soc.clock.t);
        self.brain.agents.home = Some((root.clone(), world.to_string()));
        let mut dirs: Vec<PathBuf> = fs::read_dir(&root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        let mut n = 0;
        for d in dirs {
            let Some(a) = open_one(&d, world, seed, now) else { continue };
            // (somebody of that number, and of that name)
            if self.soc.people.get(a.id as usize).is_none_or(|q| a.id < 2 || !a.conf.name.contains(&q.given)) {
                continue;
            }
            let id = a.id;
            if self.brain.agents.all.get(&id).is_some_and(|o| o.past.len() >= a.past.len() && o.kept) {
                continue;
            }
            self.brain.agents.all.insert(id, Box::new(a));
            if self.brain.agents.on(id) {
                // (nothing of what is in their journal is news to them that was there before the world was put away)
                self.lean_on_them(id);
                if let Some(a) = self.brain.agents.get_mut(id) {
                    a.now.rest = 3.0;
                }
            }
            n += 1;
        }
        if self.brain.agents.any() {
            self.brain.rouse();
        }
        n
    }
    /// A world that had no name when it was begun has one now, or goes by another: that is where they belong from now on.
    pub fn minds_are_kept(&mut self, root: impl Into<PathBuf>, world: &str) {
        if self.brain.agents.home.as_ref().is_none_or(|h| h.1 != world) {
            self.brain.agents.home = Some((root.into(), world.to_string()));
        }
    }
    /// All of them, copied out, to go on disk with the world.
    pub fn folders(&self) -> Vec<Folder> {
        self.brain.agents.all.values().filter(|a| a.kept).filter_map(|a| self.folder_of(a)).collect()
    }
    fn folder_of(&self, a: &Agent) -> Option<Folder> {
        let (root, world) = self.brain.agents.home.as_ref()?;
        let at = a.dir.clone().unwrap_or_else(|| root.join(folder_name(world, a.id, &a.conf.name)));
        let (x, y) = (a.filed.talk.load(Relaxed), a.filed.thoughts.load(Relaxed));
        let mut mind = a.mind.clone();
        mind.t = self.soc.clock.t;
        Some(Folder { at, conf: Conf { world: world.clone(), ..a.conf.clone() }, mind, past: a.past.clone(), talk: a.talk.iter().filter(|l| l.n > x).cloned().collect(), thoughts: a.thoughts.iter().filter(|l| l.n > y).cloned().collect(), filed: a.filed.clone() })
    }
    /// One of them is put on disk now, and not only when the world is: they have only just been switched on, or off. Nobody waits for it.
    pub(super) fn file_one(&mut self, id: Id) {
        let Some(f) = self.brain.agents.get(id).filter(|a| a.kept).and_then(|a| self.folder_of(a)) else { return };
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.dir = Some(f.at.clone());
        }
        crate::crew::run("a folder", move || {
            if let Err(e) = f.write() {
                eprintln!("agent_npcs: {e}");
            }
        });
    }
    /// The player has gone to live somebody else's life (`Society::inhabit`): `id` is the player now, and whoever the player was goes by `old`. Whoever is
    /// remembered under one of those numbers is remembered under the other; and nobody thinks for the player but the player.
    pub fn minds_change_places(&mut self, id: Id, old: Id) {
        let re = |i: &mut Id| if *i == id { *i = crate::life::person::PLAYER } else if *i == crate::life::person::PLAYER { *i = old };
        let r = &mut self.brain.agents;
        if r.watched == id {
            r.watched = 0;
        }
        if let Some(mut a) = r.all.remove(&id) {
            // (it stays in its folder, for whoever wants to read what they had been)
            a.conf.on = false;
            a.conf.switched.push((self.soc.clock.t, false));
            a.now = Now::default();
            r.all.insert(crate::life::person::PLAYER, a);
        }
        for a in r.all.values_mut() {
            a.past.rename(re);
            a.mind.wants.rename(re);
            let v = std::mem::take(&mut a.mind.views);
            a.mind.views = v.into_iter().map(|(mut k, x)| { re(&mut k); (k, x) }).collect();
            a.mind.lately.iter_mut().for_each(|b| re(&mut b.who));
            a.now.talk = None;
        }
        // (nobody is called for under the number of the player: it is kept, and is over)
        if let Some(a) = r.all.remove(&crate::life::person::PLAYER) {
            if let Some(f) = self.folder_of(&a) {
                crate::crew::run("a folder", move || { let _ = f.write(); });
            }
        }
    }
}
/// Everything that belongs to a world that has been thrown away.
pub fn forget_world(root: &Path, world: &str) -> usize {
    let _one = HAND.lock();
    let mut n = 0;
    for d in fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
        let mine = fs::read(d.join("config.json")).ok().and_then(|b| serde_json::from_slice::<Conf>(&b).ok()).is_some_and(|c| c.world == world);
        if mine && fs::remove_dir_all(&d).is_ok() {
            n += 1;
        }
    }
    n
}
