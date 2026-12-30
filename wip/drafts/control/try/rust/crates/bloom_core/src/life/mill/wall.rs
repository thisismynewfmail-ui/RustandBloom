//! The counting-house: somebody is looked for there, and found; or it is found what has become of them.
//!
//! Whoever asks turns the drums by a name, by a number, by what they looked like or by whose they were ([`By`]). The wall is a machine of the works like any other (`bloom_mill::station::tally`):
//! it runs through everybody who has ever come over the scales, which takes as long as it takes, and until it has done so nobody knows anything ([`Search`]); where there is no current it does
//! not turn at all. What it has found is a [`Card`]: where they are, how much there is of them, what comes next and in how many seconds, what has been done already and by whose leave, where
//! the rest of them is, and what it would cost.
//!
//! From here one can object (form nine: on some grounds oftener than on others, and it says nowhere on which), have the shift told that there is more due, or less, pull the hooter, and stop a
//! floor, or the whole of it. The Clerk cannot keep anybody from it. It is a head in a collar. It writes it down.
//!
//! [`Society::the_house_now`] is the drawing on the wall: every rail and every machine of the house as they are laid (`civ/own/mill/course.rs`), and everybody who is in it as a point that
//! moves.

use super::desk::{Found, Still, FORTNIGHT};
use super::own_hands::Desks;
use super::run::{bones, Going};
use super::talk::{pick, Known};
use super::victims::manner;
use super::{slips, Cargo, Dial, It, Lever, Mill, Order, Place, Task, Ticket};
use crate::civ::own::mill::{in_the_world, layout};
use crate::droid::{book, Seat};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::body::Part;
use bloom_mill::flow::{circuit, Graph, Ms, St, Tok, Where, NO};
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::{self, Job};
use bloom_mill::works::{Docket, Errand, Letter, What, CLIPS, ROW};
use glam::{Affine3A, Vec3};
use std::sync::OnceLock;

/// By what the drums are turned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    #[default]
    Name,
    Number, Looks, Whose,
}
impl By {
    pub const ALL: [By; 4] = [By::Name, By::Number, By::Looks, By::Whose];
    pub fn id(self) -> &'static str {
        match self { By::Name => "name", By::Number => "number", By::Looks => "looks", By::Whose => "whose" }
    }
    pub fn text(self) -> &'static str {
        match self { By::Name => "By name", By::Number => "By number", By::Looks => "By what they looked like", By::Whose => "By whose they were" }
    }
    pub fn of(id: &str) -> By {
        By::ALL.into_iter().find(|b| b.id() == id).unwrap_or_default()
    }
}
/// Somebody is being looked for, and the page waits.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Search {
    pub lot: Place,
    pub words: String,
    pub by: By,
    /// the lots that it came to, once the wall has run through them
    pub found: Option<Vec<u32>>,
}
/// How far it has got with that.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turning {
    pub words: String,
    pub by: By,
    /// so many seconds into it, of so many; nought of nought: it has something else to finish first
    pub t: f32,
    pub long: f32,
    pub done: bool,
    pub found: Vec<Found>,
    /// why it stands, if it does
    pub why: Option<String>,
}

/// What comes next for somebody.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    /// the station, and [`NO`] for going round until it is called
    pub st: St,
    pub name: String,
    pub floor: i8,
    /// in so many seconds, as far as anybody can say
    pub secs: f32,
    /// there is nothing after that
    pub last: bool,
}
/// All that the counting-house knows about somebody.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub found: Found,
    /// under which docket they are, if they are anywhere in it
    pub tok: Tok,
    pub letter: Letter,
    pub clips: u64,
    pub kg: f32,
    /// they are awake
    pub on: bool,
    /// on which floor, and where that is in the house's own room
    pub floor: Option<i8>,
    pub at: Option<Vec3>,
    pub next: Vec<Next>,
    /// what has been done, the first thing first: when, and what
    pub steps: Vec<(f64, String)>,
    /// who signed for them, why, when, and for how much; until when they are kept
    pub by: String,
    pub why: String,
    pub when: f64,
    pub paid: f32,
    pub kept: f64,
    /// where the rest of them is, part by part
    pub rest: Vec<(Seat, String)>,
    /// what it would cost to have them back put together again, where that can be done
    pub whole: Option<f32>,
}

/// On what grounds somebody can object to it, and what is written about each on the form.
pub const GROUNDS: [(&str, &str); 5] = [
    ("mistake", "There has been a mistake."),
    ("mind", "I have changed my mind."),
    ("sound", "There is nothing wrong with them."),
    ("dear", "They are somebody to me."),
    ("none", "No grounds."),
];
/// To have somebody put together again: what that costs over and above having them back.
pub const TOGETHER: f32 = 38.0;

/// A point on the drawing: where in the house's own room, and what sort of thing it is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    pub tok: Tok,
    pub at: Vec3,
    pub sort: Sort,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sort {
    /// an empty frame, or an empty cup
    Empty,
    /// somebody who is awake, and somebody who is not
    Awake, Off,
    /// a trunk, or a limb: nobody
    Part,
    Cube, Metal,
}
/// How a station stands, as the drawing has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lamp { Idle, Works, Held, Stuck, Dark }
/// The drawing on the wall, as it is just now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub dots: Vec<Dot>,
    /// a lamp for each station, in the order of the plan, and how many are kept there
    pub lamps: Vec<(Lamp, u16)>,
    pub still: Vec<i8>,
    pub power: u8,
    /// kilograms that are due in the shift, and that have been got through; and how much more somebody has asked for, -2 .. 2
    pub board: [f32; 2],
    pub due: i8,
    /// seconds since the hooter, and the jaws have their dinner
    pub hooter: f32,
    pub dinner: bool,
}

macro_rules! lines {
    ($($name:ident: $v:ident { $($about:literal { $($t:ident $($l:literal)+;)+ })+ })+) => {
        $(pub static $name: &[station::Line] = &[$($($(station::Line { who: Voice::$v, about: $about, temper: station::Temper::$t, text: $l },)+)+)+];)+
    };
}
lines! {
// the head that runs the wall
CLERK: Staff {
    "find" {
        Any "One moment. There are a great many of them." "Is that with an 'e'? It is mostly with an 'e'." "Turning. Please do not touch the drums.";
    }
    "nobody" {
        Any "Nobody. I can look under 'miscellaneous', but one would rather not know." "No. I should have remembered. I remember all of them; it is what I am for.";
    }
    "found" {
        Any "There. One has only to know what to ask for." "Yes. That one. I had that one down for this week.";
    }
    "gone" {
        Any "Yes. I am afraid that it is in the past tense." "It is here. It is all here. It is only that nobody else is.";
    }
    "stop" {
        Any "The floor stands. It has been noted by whom." "Oh. One can hear them talking, when it stops. I had not known that they talked so much.";
    }
    "go" {
        Any "It goes. Thank you. The kilograms had begun to look at me." "It goes.";
    }
    "hooter" {
        Any "That is dinner. It is not dinner; but that is dinner." "Whoever is in the jaws will be so relieved, for twenty minutes.";
    }
    "more" {
        Any "More. Yes. It will mean the quick ones." "It can be done. It can always be done. That is what is the matter with it.";
    }
    "less" {
        Any "Less? I shall have to look up how that is written." "They will take their time over it, then. I do not know that it is kinder.";
    }
    "close" {
        Any "Eleven kilograms short. It is always somebody's arm. One writes 'dust'.";
    }
}
}

impl Desks {
    /// Whoever was looked for last there.
    pub fn sought(&self, l: Place) -> Option<&Search> {
        self.searches.iter().find(|s| s.lot == l)
    }
}

/// The words of a question: each of them has to be the beginning of one of the words of the answer.
fn is_said_in(words: &[String], hay: &str) -> bool {
    let hay = hay.to_lowercase();
    let v: Vec<&str> = hay.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    !words.is_empty() && words.iter().all(|w| v.iter().any(|h| h.starts_with(w.as_str())))
}
fn in_words(t: &str) -> Vec<String> {
    // (one says "a red one with no left arm", and half of that is not about them)
    const NOT: [&str; 12] = ["a", "an", "the", "with", "of", "one", "and", "mr", "mrs", "miss", "lot", "no"];
    let v: Vec<String> = t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let rest: Vec<String> = v.iter().filter(|w| !NOT.contains(&w.as_str())).cloned().collect();
    if rest.is_empty() { v } else { rest }
}

impl Society {
    /// Whoever is written down there and answers to that. Those who are still there first.
    pub(in crate::life) fn looks_through(&self, l: Place, words: &str, by: By) -> Vec<Found> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let w = in_words(words);
        let digits: String = words.chars().filter(|c| c.is_ascii_digit()).collect();
        let is = |t: &Ticket| match by {
            By::Name => is_said_in(&w, &t.name) || is_said_in(&w, &self.p(t.who).name()),
            By::Number => !digits.is_empty() && t.no.to_string().starts_with(&digits),
            By::Whose => if t.by == 0 { is_said_in(&w, "nobody") } else { is_said_in(&w, &self.p(t.by).name()) },
            By::Looks => is_said_in(&w, &self.looks_of(t)),
        };
        let mut had = vec![];
        let mut v: Vec<Found> = m.lots.iter().rev().filter(|t| t.who != 0 && is(t)).filter(|t| { let new = !had.contains(&t.who); had.push(t.who); new }).map(|t| self.stands_so(l, m, t)).collect();
        let exact = |f: &Found| by == By::Number && f.lot.to_string() == digits;
        v.sort_by_key(|f| (!exact(f), matches!(f.still, Still::Ended | Still::Went), std::cmp::Reverse(f.lot)));
        v.truncate(24);
        v
    }
    /// What somebody would say of them who has seen them once: make and sort, their colour, what is missing, what they are called for.
    fn looks_of(&self, t: &Ticket) -> String {
        let q = self.p(t.who);
        let mut s = String::new();
        // (the head they came with, as it was then: whatever has happened to it since)
        if let Some(h) = &t.head { s += &format!("{} {} {} ", h.model().name, h.class.name(), h.grade_name()); }
        if let Some(d) = q.droid.as_deref() {
            s += &d.describe();
            for (_, x) in d.all() { if let Some(c) = book::SPRAYS.get((x.coat as usize).wrapping_sub(1)) { s += &format!(" {}", c.0); } }
            if d.tall() > 2.0 || d.mass() > 160.0 { s += " tall big large"; }
        }
        s
    }

    // ------------------------------------------------------------- where they are

    /// Where the house is: from its own room into the world.
    pub(in crate::life) fn where_it_stands(&self, l: Place) -> Option<Affine3A> {
        Some(in_the_world(&self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?.stand))
    }
    /// The same, for whoever draws a map.
    pub fn the_house_stands(&self, l: Place) -> Option<Affine3A> {
        self.where_it_stands(l)
    }
    /// Where something is, in the house's own room.
    pub(super) fn is_where(&self, m: &Mill, g: &Graph, t: &bloom_mill::flow::Token<Cargo>) -> Option<(Vec3, i8)> {
        let h = layout(m.house);
        match t.at {
            Where::On(w) => {
                let (_, um) = m.works.flow.along(t.id)?;
                let c = h.ways.get(w as usize)?;
                let k = c.track.long() / (g.ways[w as usize].um as f32 / 1e6).max(1e-3);
                let p = c.track.at(um as f32 / 1e6 * k).0;
                Some((p, which_floor(m.house, p.y)))
            }
            Where::In(s) | Where::Kept(s, _) => {
                let q = h.machines.get(s as usize)?;
                let p = match t.at {
                    Where::Kept(_, n) if q.id == "vault" => Vec3::from((q.at * station::vault::place(&q.spec, n)).translation),
                    Where::Kept(_, n) => match station::place(q.make, &q.spec, n) {
                        Some(a) => Vec3::from((q.at * a).translation),
                        // (where a machine has no places of its own for them they lie about in its bay)
                        None => { let r = |k: i64| crate::rng::hash01(m.works.seed, &[t.id as i64, k]) - 0.5; q.spot([5.0 * r(1), 0.4 + 0.02 * (n % 40) as f32, 3.4 * r(2)]) }
                    },
                    _ => q.spot([0.0, 1.4, 0.0]),
                };
                Some((p, q.floor))
            }
            Where::Floor => None,
        }
    }
    /// The floors of a works that the player has been on; and before that, none, not even the first of them. (Whoever can be anywhere has been everywhere.)
    pub fn floors_known(&self, l: Place, all: bool) -> Vec<i8> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let had = m.guest(PLAYER).map_or(0, |g| g.knows);
        plan::floors(m.house).iter().enumerate().filter(|(k, _)| all || had >> k & 1 == 1).map(|f| *f.1).collect()
    }
    /// All that is known about a lot.
    pub fn card_of(&self, l: Place, lot: u32) -> Option<Card> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let t = m.page(lot)?;
        let found = self.stands_so(l, m, t);
        let tok = m.token_of(t.who);
        let k = tok.and_then(|k| m.works.flow.get(k));
        let d = k.map(|k| k.c.docket.clone()).unwrap_or_default();
        let at = k.and_then(|k| self.is_where(m, g, k));
        // (whoever has not been called yet has the letter that whoever signed has had written down)
        let given = || m.gate.iter().find(|a| a.who == t.who).map_or(Letter::None, |a| a.letter);
        let letter = if d.letter != Letter::None { d.letter } else { t.steps.iter().rev().find_map(|s| if let super::Step::Sorted(l) = s.1 { Some(l) } else { None }).unwrap_or_else(given) };
        let q = self.p(t.who);
        let rest = self.rest_of_them(l, m, g, t);
        let head = q.droid.as_deref().is_some_and(|b| b.torso.is_none() && !b.head.broken());
        let on_the_wall = matches!(k.map(|k| k.at), Some(Where::Kept(s, _)) if g.posts[s as usize].id == "vault");
        let trunks = g.find("pegs").is_some_and(|pegs| m.works.flow.kept(pegs).any(|k| k.1.c.docket.errand == Errand::None && matches!(&k.1.c.it, It::Part(x) if x.limb.seat == Seat::Torso && x.limb.grade >= 1 && x.limb.model().gear.legs())));
        Some(Card {
            tok: tok.unwrap_or(0), letter, clips: d.clips, kg: d.grams as f32 / 1000.0, on: q.alive() && q.wakeful(), floor: at.map(|a| a.1), at: at.map(|a| a.0),
            next: k.map_or(vec![], |k| self.what_comes(m, g, k)), steps: t.steps.iter().map(|s| (s.0, slips::step_text(&s.1))).collect(),
            by: if t.by == 0 { String::new() } else { self.p(t.by).name() }, why: t.why.clone(), when: t.when, paid: t.paid, kept: t.kept, rest,
            whole: found.costs.filter(|_| head && on_the_wall && trunks).map(|c| (c + TOGETHER).round()), found,
        })
    }
    /// The limbs that were on them when they came in, and are not on them any more: which of them can be found, and where.
    fn rest_of_them(&self, l: Place, m: &Mill, g: &Graph, t: &Ticket) -> Vec<(Seat, String)> {
        let mut v: Vec<(Seat, String)> = vec![];
        for (seed, _) in m.off.iter().filter(|o| o.1 == t.no) {
            let mut is = None;
            for k in &m.works.flow.toks {
                let whole = matches!(k.c.it, It::Part(_));
                let hit = match &k.c.it {
                    It::Part(x) => x.all().find(|x| x.seed == *seed).map(|x| x.seat),
                    It::Block(b) => b.iter().flat_map(|x| x.all()).find(|x| x.seed == *seed).map(|x| x.seat),
                    It::Soul(i) if *i != t.who => self.p(*i).droid.as_deref().and_then(|d| d.all().find(|x| x.1.seed == *seed).map(|x| x.1.seat)),
                    _ => None,
                };
                if let Some(s) = hit {
                    let place = match k.at {
                        Where::Kept(p, n) if g.posts[p as usize].id == "pegs" => format!("on the pegs, place {}", n + 1),
                        Where::Kept(p, _) if g.posts[p as usize].id == "hopper" => "in the crop".into(),
                        Where::On(w) => format!("on the way, at {}", plan::floor_name(g.ways[w as usize].floor)),
                        Where::In(p) => format!("in {}", station::by_id(g.posts[p as usize].make).map_or("something", |m| m.name)),
                        _ => "in the house".into(),
                    };
                    is = Some((s, if whole { place } else if let It::Soul(i) = k.c.it { format!("{} has it now", self.p(i).given) } else { "in a cube, with others".into() }));
                    break;
                }
            }
            // (or it hangs in the Store, with a price on it)
            if is.is_none() {
                is = self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|s| s.lump.as_deref()).find(|x| x.limb.seed == *seed).map(|x| (x.limb.seat, format!("in the Store: \u{a4}{:.0}", self.asks_for(l, x))));
            }
            if let Some(x) = is { v.push(x); }
        }
        v.sort_by_key(|x| x.0 as u8);
        v.truncate(6);
        v
    }
    /// What comes next, and what after that, as far as it can be said: by the way they hang on, how fast that goes, and how long each of them usually takes.
    fn what_comes(&self, m: &Mill, g: &Graph, t: &bloom_mill::flow::Token<Cargo>) -> Vec<Next> {
        let f = &m.works.flow;
        let mut d: Docket = t.c.docket.clone();
        let mut v: Vec<Next> = vec![];
        let speed = 0.33;
        if g.gears.is_some() { return self.what_comes_in_a_great_one(m, g, t); }
        // ---- how long they are at what they are at just now
        let (mut from, mut secs): (Option<St>, f32) = match t.at {
            Where::In(s) => {
                let r = f.posts[s as usize].run.as_ref();
                // (as they will be when it lets go of them, and not as they went in)
                comes_out(&mut d, g.posts[s as usize].make, m.tasks.iter().find(|x| x.0 == s).filter(|_| r.is_some()).map_or("", |x| x.1.option.as_str()));
                (Some(s), r.map_or(0.0, |r| r.long.saturating_sub(r.t) as f32 / 1000.0))
            }
            Where::On(_) => (None, 0.0),
            // (they have been put away. Nothing comes next until somebody asks for them)
            _ => return v,
        };
        if matches!(d.what, What::Cube | What::Load | What::Ware | What::Frame) { return v; }
        let mut on = if let Where::On(w) = t.at { f.along(t.id).map(|a| (w, g.ways[w as usize].um.saturating_sub(a.1) as f32 / 1e6)) } else { None };
        for k in 0..13 {
            // (until they hang in a frame there is one way for everybody: over the scales, on to the tongue, and to whoever hangs them up)
            // (and whoever stands on their own feet goes past the four first who go through their pockets)
            let carried = match from.map(|s| g.posts[s as usize].make) {
                _ if d.framed => None,
                Some("weigh") if d.goes_through_the_row() => g.find(ROW[0]),
                Some("weigh") => g.find("receive"),
                Some("receive") => g.find("hang"),
                Some(o) => ROW.iter().position(|r| *r == o).and_then(|i| g.find(ROW.get(i + 1).copied().unwrap_or("receive"))),
                None => None,
            };
            let to = (if k == 0 { t.to } else { None }).or(carried).or_else(|| m.works.next_for(&d).into_iter().find_map(|n| g.find(n)));
            let Some(s) = to else {
                // ---- nobody has called them yet: they go round until somebody does
                if d.begun || d.letter == Letter::None || d.what != What::Body { break; }
                let ahead = f.toks.iter().filter(|o| o.id != t.id && !o.c.docket.begun && o.c.docket.some && o.c.docket.what == What::Body && o.c.docket.letter != Letter::None && o.c.docket.since < d.since).count();
                secs += 40.0 + 55.0 * ahead as f32;
                v.push(Next { st: NO, name: "round again, until they are called".into(), floor: 0, secs, last: false });
                d.begun = true;
                continue;
            };
            // (more than that nobody can say)
            if v.last().map(|n| n.st).or(from) == Some(s) { break; }
            let post = &g.posts[s as usize];
            let way = match (on.take(), from) {
                (Some((w, left)), _) => left + if g.ways[w as usize].to == bloom_mill::flow::End::At(s) { 0.0 } else { g.far(w, s).map_or(40.0, |u| u as f32 / 1e6) },
                // (it may be nearly the whole way round: then it says so, and not one thing in there and another as soon as they are out)
                (None, Some(a)) => g.ways_out(a).filter_map(|w| g.far(w, s).map(|u| (u + g.ways[w as usize].um as u64) as f32 / 1e6)).reduce(f32::min).unwrap_or(40.0),
                _ => 20.0,
            };
            secs += way / speed;
            let last = matches!(post.make, "jaws" | "shredder" | "furnace") || post.id == "vault" || post.id == "stacker";
            v.push(Next { st: s, name: station::by_id(post.make).map_or(post.id, |m| m.name).to_string(), floor: post.floor, secs, last });
            if last || v.len() >= 11 { break; }
            comes_out(&mut d, post.make, "");
            match post.make {
                "cuber" | "mangle" => { d.what = What::Cube; secs += usual(m.house, s); if let Some(p) = g.find("stacker") { v.push(Next { st: p, name: "the stack".into(), floor: g.posts[p as usize].floor, secs: secs + 60.0, last: true }); } break; }
                // (what she will say nobody knows)
                "sorter" if d.letter == Letter::None => break,
                "weigh" => break,
                _ => {}
            }
            if d.errand == Errand::Owner && post.make == "hang" {
                if let Some(p) = g.find("weigh") { v.push(Next { st: p, name: "upstairs, over the scales".into(), floor: 0, secs: secs + usual(m.house, s) + 40.0, last: true }); }
                break;
            }
            if d.errand == Errand::Owner && post.make == "strip" { d.once |= bloom_mill::works::once::GIVEN; }
            secs += usual(m.house, s);
            from = Some(s);
        }
        v
    }

    /// The same in a great house. Of whoever is to become something it can be said to the minute: the Knife Edge, the boxes of their road, one after the other, the proving floor and the little door. Of everybody else only what they are at.
    fn what_comes_in_a_great_one(&self, m: &Mill, g: &Graph, t: &bloom_mill::flow::Token<Cargo>) -> Vec<Next> {
        use bloom_mill::plan_great_roads::{Made, ROADS};
        let d = &t.c.docket;
        let Some(made) = Made::by_id(&d.how).filter(|_| d.letter == Letter::M && d.errand == Errand::None && d.what != What::Ware) else { return vec![] };
        let soon = m.works.ready_in(g, t.id);
        let Some(ready) = soon.first().map(|s| s.1 as f32 / 1000.0) else { return vec![] };
        let mut v = vec![];
        let mut next = |id: &str, name: String, secs: f32, last: bool| if let Some(s) = g.find(id) { v.push(Next { st: s, name, floor: g.posts[s as usize].floor, secs, last }); };
        let road = &ROADS[(made.road - 1) as usize];
        let boxes = road.boxes.len();
        // (backwards from the door: so long it is from there, and so long from each box to the next)
        let from = |k: usize| (ready - 240.0 - 120.0 * (boxes - k) as f32).max(5.0);
        if d.what != What::Work { next("usher.a", "the Knife Edge".into(), (from(0) - 20.0).max(5.0), false); }
        for (k, b) in road.boxes.iter().enumerate().skip(d.at as usize) { next(b.station, station::by_id(g.find(b.station).map_or("", |s| g.posts[s as usize].make)).map_or(b.station, |m| m.name).to_string(), from(k), false); }
        next("pickup", format!("Pickup, as {}", super::wishes::a(&d.how)), ready, soon.len() == 1);
        for (k, ms) in soon.iter().skip(1) { next("pickup", format!("and once more, as {}", super::wishes::a(k)), *ms as f32 / 1000.0, Some(k) == soon.last().map(|s| &s.0)); }
        v
    }

    /// The drawing, as it is now: for whoever stands before the wall.
    pub fn the_house_now(&self, l: Place) -> Option<Now> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let f = &m.works.flow;
        let dots = f.toks.iter().filter_map(|t| {
            let (at, _) = self.is_where(m, g, t)?;
            let d = &t.c.docket;
            let sort = match d.what { What::Frame | What::Table => Sort::Empty, What::Cube => Sort::Cube, What::Load | What::Ware => Sort::Metal, _ if !d.some => Sort::Part, _ if d.on => Sort::Awake, _ => Sort::Off };
            Some(Dot { tok: t.id, at, sort })
        }).collect();
        let lamps = g.posts.iter().zip(&f.posts).enumerate().map(|(s, (p, q))| {
            let dark = p.circuit != circuit::CHUTES && f.power >> p.circuit & 1 == 0;
            (if q.stuck { Lamp::Stuck } else if dark { Lamp::Dark } else if q.halt || f.still.contains(&p.floor) { Lamp::Held } else if q.run.is_some() { Lamp::Works } else { Lamp::Idle }, if p.keeps > 0 { f.kept(s as St).count() as u16 } else { 0 })
        }).collect();
        Some(Now { dots, lamps, still: f.still.clone(), power: f.power, board: [m.quota() as f32 / 1000.0, m.shift.1 as f32 / 1000.0], due: m.due, hooter: f.now.saturating_sub(m.hooter) as f32 / 1000.0, dinner: m.dinner })
    }
}
/// On which floor something is that is so high up.
pub fn which_floor(house: u8, y: f32) -> i8 {
    // (whoever hangs from a rail hangs over the floor that they hang over)
    plan::floors(house).iter().copied().filter(|f| *f as f32 <= y + 0.3).max().unwrap_or(-47)
}
/// How they come out of a station again, as far as it matters for where they go from there.
fn comes_out(d: &mut Docket, make: &str, option: &str) {
    if let Some(i) = CLIPS.iter().position(|c| *c == make) { d.clips |= 1 << i; }
    match (make, option) {
        ("hang", _) => d.framed = true,
        (_, "one" | "remake" | "rejoin") => {}
        ("undoer" | "pull", _) => for p in Part::LIMBS { d.has &= !p.bit(); },
        // (the head comes off next door. From there on they are only that, and what hangs there is nobody)
        ("header", _) => { d.what = What::Head; (d.errand, d.begun) = (Errand::None, false); }
        _ => {}
    }
}
/// How long a station has somebody, as a rule: seconds.
fn usual(house: u8, s: St) -> f32 {
    static ALL: [[OnceLock<f32>; 256]; plan::HOUSES as usize] = [const { [const { OnceLock::new() }; 256] }; plan::HOUSES as usize];
    *ALL[house.min(plan::HOUSES - 1) as usize][s as usize].get_or_init(|| bones(house, s).map_or(20.0, |b| Going::of(b, &Task { job: Job { seed: 11, awake: true, ..Job::default() }, slow: 1.0, ..Task::default() }).long as f32 / 1000.0))
}

impl Stage {
    /// Is the player where one can ask that: in the house, or as they like, who can be anywhere?
    fn is_in_the_house(&self, l: Place) -> Result<(), String> {
        if self.creative || self.soc.land.lot_at(self.you.pos.x.floor() as i32, self.you.pos.z.floor() as i32) == Some(l) { return Ok(()); }
        Err("One would have to go there.".into())
    }
    /// The wall is set going. Err: why it does not turn.
    pub fn asks_the_wall(&mut self, l: Place, words: &str, by: By) -> Result<(), String> {
        self.is_in_the_house(l)?;
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let words = words.trim().to_string();
        if words.is_empty() { return Err(match by { By::Name => "A name. Any of it will do.", By::Number => "It wants a number.", By::Looks => "What did they look like?", By::Whose => "Whose were they?" }.into()); }
        if by == By::Number && !words.chars().any(|c| c.is_ascii_digit()) { return Err("It wants a number.".into()); }
        let s = g.st("tally");
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        if !m.works.flow.runs(&g, s as usize) { return Err(self.why_it_stands(l, &g, s)); }
        if self.soc.works.mills.desks.sought(l).is_some_and(|q| q.found.is_none()) { return Err("It is turning. One question after the other.".into()); }
        let v = &mut self.soc.works.mills.desks.searches;
        v.retain(|q| q.lot != l);
        v.push(Search { lot: l, words, by, found: None });
        self.soc.asks_the_clerk(l, "find", 0);
        if let Some(m) = self.soc.works.mills.at_mut(l) { m.works.flow.nudge(s); }
        self.the_clerk_says(l, "find");
        Ok(())
    }
    fn why_it_stands(&self, l: Place, g: &Graph, s: St) -> String {
        let Some(m) = self.soc.works.mills.at(l) else { return String::new() };
        let (f, p) = (&m.works.flow, &g.posts[s as usize]);
        if f.power >> p.circuit & 1 == 0 { return "The drums do not turn. There is no current here.".into(); }
        if f.still.contains(&p.floor) { return "The drums do not turn. This floor has been stopped.".into(); }
        "The drums do not turn. Somebody is holding them.".into()
    }
    /// How far it is with that; and when it has run through them all, who it has come to. None: nobody has asked for anybody.
    pub fn the_wall_says(&mut self, l: Place) -> Option<Turning> {
        let g = self.soc.plan_at(l)?;
        let s = g.st("tally");
        let q = self.soc.works.mills.desks.sought(l)?.clone();
        let m = self.soc.works.mills.at(l)?;
        // (the house asks it things as well, and those are nobody's business)
        let run = m.works.flow.posts[s as usize].run.as_ref().filter(|_| m.works.did_last(s) == "find" && m.task(s).is_some_and(|t| t.order == 0));
        let waits = m.asks.iter().any(|a| a.0 == "find" && a.1 == 0);
        let mut w = Turning { words: q.words.clone(), by: q.by, t: run.map_or(0.0, |r| r.t as f32 / 1000.0), long: run.map_or(0.0, |r| r.long as f32 / 1000.0), done: q.found.is_some(), found: vec![], why: None };
        if q.found.is_none() {
            // (it has not come to an end yet; and if somebody has cut off the current, it does not)
            if !m.works.flow.runs(&g, s as usize) { w.why = Some(self.why_it_stands(l, &g, s)); return Some(w); }
            // (the last quarter of it is only the slip, which is printed and falls)
            if waits || run.is_some_and(|r| !r.over && r.t < r.long * 3 / 4) { return Some(w); }
            let found = self.soc.looks_through(l, &q.words, q.by);
            let about = match found.first() { None => "nobody", Some(f) if matches!(f.still, Still::Ended | Still::Went) => "gone", _ => "found" };
            if let Some(x) = self.soc.works.mills.desks.searches.iter_mut().find(|x| x.lot == l) { x.found = Some(found.iter().map(|f| f.lot).collect()); }
            self.the_clerk_says(l, about);
            (w.done, w.found) = (true, found);
            return Some(w);
        }
        let m = self.soc.works.mills.at(l)?;
        w.found = q.found.iter().flatten().filter_map(|n| m.page(*n)).map(|t| self.soc.stands_so(l, m, t)).collect();
        Some(w)
    }
    /// Somebody has shown a ticket, and that is the shortest way of asking: the drums need not look for it, they have only to turn to it. Which lot; or what is the matter with the paper.
    pub fn shows_a_ticket(&mut self, l: Place, slot: usize) -> Result<u32, String> {
        let Some(s) = self.soc.p(PLAYER).bag.slots.get(slot).and_then(|s| s.as_ref()) else { return Err("There is nothing in your hand.".into()) };
        let Some(lot) = slips::lot_on(s) else { return Err("That is not one of theirs.".into()) };
        if self.soc.works.mills.at(l).is_some_and(|m| m.page(lot).is_some()) { return Ok(lot); }
        match self.soc.works.mills.all.iter().find(|m| m.1.page(lot).is_some()).map(|m| m.0) {
            Some(o) => Err(format!("That is not one of ours. It is one of {}.", self.soc.lots.get(&o).map_or("another house's".into(), |f| f.name.clone()))),
            None => Err("There is no page any more that has that number on it.".into()),
        }
    }
    /// The head that runs the wall says something, if it is there and one can hear it.
    fn the_clerk_says(&mut self, l: Place, about: &'static str) {
        let Some(g) = self.soc.works.mills.plans.get(&l) else { return };
        let Some(s) = g.find("tally") else { return };
        let Some(m) = self.soc.works.mills.at(l) else { return };
        let Some(who) = m.built.iter().find(|b| b.0 == s).map(|b| b.2) else { return };
        let mut r = Rng::new(hash(self.soc.seed, &[who as i64, m.works.flow.now as i64, about.len() as i64, 0xC1E]));
        let ear = &self.soc.works.mills.ear;
        let Some(t) = pick(&[CLERK], Voice::Staff, about, station::Temper::Any, &Known::new(), &|t| ear.had(t), &mut r) else { return };
        self.soc.works.mills.ear.keep(&t);
        self.says_there(who, PLAYER, t, 0.5);
    }

    // ------------------------------------------------------------- and what one can do about it

    /// Somebody is had back, for what is on the card: as they are, or put together again. Err: why not. What is said is what happens then.
    pub fn has_back(&mut self, l: Place, lot: u32, whole: bool) -> Result<String, String> {
        self.is_in_the_house(l)?;
        let Some(c) = self.soc.card_of(l, lot) else { return Err("There is no page any more that has that number on it.".into()) };
        let who = c.found.who;
        let name = c.found.name.clone();
        let Some(costs) = (if whole { c.whole } else { c.found.costs }) else {
            return Err(match c.found.still {
                Still::Ended => format!("There is nobody left to be had back. {name} went {}.", super::desk::ago((self.soc.clock.t - c.found.when) / DAY, self.soc.clock.hour())),
                Still::Went => format!("{name} is not here any more. Somebody else has come for {}.", super::desk::pronouns(self.soc.p(who))[1]),
                Still::Built => format!("{name} is part of the house now. One would have to have the house."),
                _ => "They cannot be put together again: there is nothing on the pegs to put them on.".into(),
            });
        };
        if self.soc.works.mills.at(l).is_some_and(|m| m.orders.iter().any(|o| o.by == PLAYER && o.lot == lot && matches!(o.what, Errand::Owner | Errand::Rebuild))) { return Err("It has been paid for. They are being called up.".into()); }
        if self.soc.p(PLAYER).coins < costs { return Err(format!("It is \u{a4}{costs:.2}, and you have not got that.")); }
        self.events.push(Event::Sound { name: "coin", at: self.you.pos + Vec3::Y, loud: 0.5 });
        if whole {
            self.soc.p_mut(PLAYER).coins -= costs;
            self.soc.into_the_till(l, costs);
            self.soc.orders_there(l, Order { what: Errand::Rebuild, lot, by: PLAYER, paid: costs, ..Order::default() });
            self.hands_in_the_half(lot);
            let now = self.soc.clock.t;
            if let Some(m) = self.soc.works.mills.at_mut(l) { if let Some(t) = m.page_mut(lot) { t.kept = now + FORTNIGHT; } let i = m.inside_mut(who, now); i.hope = 1.0; }
            return Ok(format!("{name} is taken down off the wall and put on the bench. It takes as long as it takes."));
        }
        let shelf = self.soc.works.mills.at(l).is_some_and(|m| m.token_of(who).is_none());
        self.soc.fetches_back(PLAYER, l, who).map_err(|f| format!("{}: {}.", f.name, f.state))?;
        self.hands_in_the_half(lot);
        // (whoever stands on a shelf upstairs, or in the hall yet, is handed over there and then: if one is up there as well)
        let them = super::desk::pronouns(self.soc.p(who))[1];
        if !shelf { return Ok(format!("A bell rings, a long way down. {name} comes up over the scales when the Line has brought {them} round.")); }
        if (self.you.pos.y - self.soc.entry(l)[1]).abs() < 3.0 { self.comes_along(who); return Ok(format!("{name} is handed to you over the counter.")); }
        self.soc.p_mut(who).follows = PLAYER;
        Ok(format!("{name} is upstairs yet, before the scales, and has been told to wait there for you."))
    }
    /// Whoever has paid for somebody has no more use for their half of the ticket: it is kept there, on a nail, with the other one.
    fn hands_in_the_half(&mut self, lot: u32) {
        for s in &mut self.soc.p_mut(PLAYER).bag.slots {
            if s.as_ref().is_some_and(|s| s.id == crate::life::item::goods(crate::world::props::p::WORKS_TICKET) && slips::lot_on(s) == Some(lot)) { *s = None; }
        }
    }
    /// Form nine. True: it is stopped, for three days. The third copy is in one's bag; and what whoever it is about had to say to it stands on it.
    pub fn objects_to(&mut self, l: Place, lot: u32, grounds: &str) -> Result<bool, String> {
        self.is_in_the_house(l)?;
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(ground) = GROUNDS.iter().find(|x| x.0 == grounds) else { return Err("It wants grounds. 'None' is allowed.".into()) };
        let Some(c) = self.soc.card_of(l, lot) else { return Err("There is no page any more that has that number on it.".into()) };
        let who = c.found.who;
        if c.tok == 0 || c.found.still == Still::Ended { return Err(format!("There is nothing to object to any more. {}.", crate::life::handle::capital(&c.found.state))); }
        let s = g.st("tally");
        if self.soc.works.mills.at(l).is_some_and(|m| !m.works.flow.runs(&g, s as usize)) { return Err(self.why_it_stands(l, &g, s)); }
        let room = self.soc.p(PLAYER).bag.slots.iter().any(|s| s.is_none());
        if !room { return Err("There is no room left in the bag for the third copy, and it is not done without.".into()); }
        let day = (self.soc.clock.t / DAY).floor() as i64;
        if self.soc.works.mills.desks.objected.iter().any(|x| *x == (lot, day)) { return Err("It has been objected to today. The second copy has not come back.".into()); }
        let lean = self.soc.what_speaks_for_it(l, &c, ground.0);
        let heard = self.soc.appeals_on(PLAYER, l, who, lean);
        self.soc.works.mills.desks.objected.push((lot, day));
        self.soc.works.mills.desks.objected.retain(|x| x.1 >= day - 1);
        self.soc.asks_the_clerk(l, "appeal", lot);
        // ---- they are asked by wire, and say something
        let said = if c.on {
            let m = self.soc.works.mills.at(l);
            let k = Known::new().with("name", c.found.name.clone());
            let mut r = Rng::new(hash(self.soc.seed, &[who as i64, day, 0xF0F9]));
            pick(&[super::words::HANGING], Voice::Victim, if heard { "fetched" } else { "begs" }, manner(self.soc.p(who), m.and_then(|m| m.inside(who))), &k, &|_| false, &mut r)
        } else { None };
        let paper = self.soc.works.mills.at(l).and_then(|m| m.page(lot)).map(|t| self.soc.third_copy(l, t, ground.1, heard, said.as_deref()));
        if let Some(p) = paper { self.soc.p_mut(PLAYER).bag.add(p); }
        if let Some(t) = said { self.says_there(who, PLAYER, t, 0.4); }
        Ok(heard)
    }
    /// Somebody turns the wheel under the board: more is due in a shift, or less. -2 .. 2.
    pub fn sets_what_is_due(&mut self, l: Place, n: i32) -> Result<(), String> {
        self.is_in_the_house(l)?;
        self.the_wall_works(l)?;
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        let was = m.due;
        let n = n.clamp(-2, 2) as i8;
        if n == was { return Err(if n > 0 { "It cannot be more than that. There are not enough of them.".into() } else { "It cannot be less than that. They would think that something had happened.".into() }); }
        m.due = n;
        self.soc.asks_the_clerk(l, "quota", 0);
        self.the_clerk_says(l, if n > was { "more" } else { "less" });
        Ok(())
    }
    /// The hooter: whoever chews has their dinner, and whoever is in the jaws waits until they have had it.
    pub fn pulls_the_hooter(&mut self, l: Place) -> Result<(), String> {
        self.is_in_the_house(l)?;
        self.the_wall_works(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        // (nobody has their dinner twice in ten minutes)
        if m.hooter > 0 && m.works.flow.now < m.hooter + 600_000 as Ms { return Err("It has only just gone. Nobody would believe it.".into()); }
        self.soc.asks_the_clerk(l, "hooter", 0);
        self.the_clerk_says(l, "hooter");
        Ok(())
    }
    /// The books of the shift are closed, and one has them on a sheet of paper.
    pub fn closes_the_books(&mut self, l: Place) -> Result<(), String> {
        self.is_in_the_house(l)?;
        self.the_wall_works(l)?;
        let Some(p) = self.soc.the_books(l) else { return Err("There is no works here.".into()) };
        if self.soc.p_mut(PLAYER).bag.add(p).is_some() { return Err("There is no room left in the bag.".into()); }
        self.soc.asks_the_clerk(l, "close", 0);
        self.the_clerk_says(l, "close");
        Ok(())
    }
    /// One floor stands still, or all of it (`floor`: none), whoever is in anything there; or goes on.
    pub fn stops_a_floor(&mut self, l: Place, floor: Option<i8>, stop: bool) -> Result<(), String> {
        self.is_in_the_house(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let what = match floor { Some(f) if plan::floors(m.house).contains(&f) => Lever::Floor(f), Some(_) => return Err("There is no such floor.".into()), None => Lever::All };
        let still = match what { Lever::Floor(f) => m.works.flow.still.contains(&f), _ => m.works.flow.power != u8::MAX };
        if still == stop { return Err(if stop { "It stands already.".into() } else { "It is going.".into() }); }
        self.soc.has_the_lever_down(l, what, stop, PLAYER);
        if stop { self.soc.asks_the_clerk(l, "stop", 0); }
        let at = self.you.pos + Vec3::Y;
        self.events.push(Event::Sound { name: if stop { "thud" } else { "servo" }, at, loud: 0.9 });
        self.the_clerk_says(l, if stop { "stop" } else { "go" });
        Ok(())
    }
    /// One of the mains is thrown (`flow::circuit`), or put back.
    pub fn throws_a_main(&mut self, l: Place, n: u8, off: bool) -> Result<(), String> {
        self.is_in_the_house(l)?;
        let Some(m) = self.soc.works.mills.at(l) else { return Err("There is no works here.".into()) };
        if n == circuit::CHUTES { return Err("What falls, falls. There is no switch for that.".into()); }
        if n as usize >= circuit::NAMES.len() { return Err("There is no such switch.".into()); }
        if (m.works.flow.power >> n & 1 == 0) == off { return Err(if off { "It is off.".into() } else { "It is on.".into() }); }
        self.soc.has_the_lever_down(l, Lever::Mains(n), off, PLAYER);
        self.events.push(Event::Sound { name: "clunk", at: self.you.pos + Vec3::Y, loud: 0.8 });
        Ok(())
    }
    /// The three dials behind the glass, which are for whoever has the say in that house: how much mercy there is in it, how much of a hurry, and what it gives. None: it goes by itself again.
    pub fn turns_a_dial(&mut self, l: Place, d: Dial, to: Option<f32>) -> Result<(), String> {
        if !self.creative && !self.soc.lots.get(&l).is_some_and(|f| f.owner == PLAYER) { return Err("The glass is locked. That is for whoever has the say here.".into()); }
        if self.soc.works.mills.at(l).is_none() { return Err("There is no works here.".into()); }
        self.soc.turns_the_dial(l, d, to);
        Ok(())
    }
    /// Something in an envelope, for whoever sees to them, so that they are off before it begins. Mostly it is done. Nobody says so.
    pub fn leaves_an_envelope(&mut self, l: Place, lot: u32, coins: f32) -> Result<(), String> {
        self.is_in_the_house(l)?;
        let Some(c) = self.soc.card_of(l, lot) else { return Err("There is no page any more that has that number on it.".into()) };
        if c.tok == 0 || !c.on { return Err("There is nobody awake there whom one would have to do that for.".into()); }
        if coins < 1.0 { return Err("An empty envelope is an insult. It is also evidence.".into()); }
        if self.soc.p(PLAYER).coins < coins { return Err("You have not got that.".into()); }
        let day = (self.soc.clock.t / DAY).floor() as i64;
        if self.soc.works.mills.desks.tipped.iter().any(|x| *x == (lot, day)) { return Err("There is one on that desk from you already.".into()); }
        self.soc.works.mills.desks.tipped.retain(|x| x.1 >= day - 1);
        self.soc.works.mills.desks.tipped.push((lot, day));
        // (whoever has found it goes and turns a key at the back of somebody's neck; if they are not in anything's hands just now)
        if self.soc.tips(PLAYER, l, c.found.who, coins) && !matches!(self.soc.works.mills.at(l).and_then(|m| m.works.flow.get(c.tok)).map(|t| t.at), None | Some(Where::In(_))) {
            let hand = self.soc.works.mills.at(l).and_then(|m| m.crew.first()).map_or(0, |h| h.id);
            self.soc.goes_off(l, c.tok, c.found.who, false, hand);
        }
        Ok(())
    }
    /// Err: the wall does not turn, and why.
    fn the_wall_works(&mut self, l: Place) -> Result<(), String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let s = g.st("tally");
        if self.soc.works.mills.at(l).is_some_and(|m| m.works.flow.runs(&g, s as usize)) { Ok(()) } else { Err(self.why_it_stands(l, &g, s)) }
    }
}
impl Society {
    /// How much there is to be said for an objection on such grounds, on top of what there always is: nought .. a half. It stands nowhere; and it can all be read off the card.
    fn what_speaks_for_it(&self, l: Place, c: &Card, grounds: &str) -> f32 {
        let _ = l;
        let q = self.p(c.found.who);
        match grounds {
            // (nobody has signed for them at all, and that is a mistake)
            "mistake" => if c.by.is_empty() { 0.55 } else { -0.05 },
            "mind" => if self.works.mills.at(l).and_then(|m| m.page(c.found.lot)).is_some_and(|t| t.by == PLAYER) { if self.clock.t - c.when < DAY { 0.50 } else { 0.15 } } else { -0.10 },
            "sound" => q.droid.as_deref().map_or(0.0, |d| (d.health() - 0.55) * 0.7),
            "dear" => q.tie(PLAYER).map_or(0.0, |t| 0.25 * t.like.max(0.0)),
            _ => 0.0,
        }
    }
}
