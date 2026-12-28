//! What somebody can do there with their own hands who does not work there: at the desk that stands at every station.
//!
//! One sees on it who is in the thing and who waits, and what can be asked of it. One sets a lever, turns the dial, and pulls; holds it in the middle, or lets it go on; strikes the red one;
//! goes at it with the iron bar when something is between its teeth. It is done by the same functions by which whoever works there does it (`run.rs`, `routes.rs`): a lever is a lever,
//! whoever has it in their hand. What is different is that somebody may have something to say about it. Whoever has the lever there is one of the staff, and one of them will not have it;
//! and whoever is in it has seen who pulled.
//!
//! As long as somebody stands at a desk the house does nothing at that station of its own accord ([`HAS_HOLD`]). It is not that it is polite. It is that there is a hand on the lever.
//!
//! Whatever cannot be done says why not, in one sentence: there is no key on the page (`works_desk.gd`) that does nothing and says nothing.

use super::bargain::Haggled;
use super::desk::what_is_left;
use super::talk::{pick, times, Known};
use super::taste::Bent;
use super::victims::{is_flat, manner};
use super::wall::Search;
use super::{slips, Cargo, Id, It, Lever, Mill, Place, Ware};
use crate::civ::own::mill::layout;
use crate::droid::{Lump, Seat};
use crate::life::hands::Verb;
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::props::{p, Prop};
use bloom_mill::flow::{circuit, End, Graph, Ms, St, Token, Where};
use bloom_mill::plan;
use bloom_mill::score::Voice;
use bloom_mill::station::{self, takes, Choice, Line, Temper};
use bloom_mill::works::{Docket, Errand, Letter, Offer, What, Works};
use glam::Vec3;

/// So long after somebody was last seen to have hold of a desk the house takes no notice of whoever is at the gate, by the works' own clock.
const HAS_HOLD: Ms = 5_000;
/// From so far away one can have hold of it, metres.
const REACH: f32 = 7.0;

/// What there is on the desks there just now, and how far the dial is turned that whoever has come in from the street has had in their hand last. It is in nobody's books.
#[derive(Clone, Debug, Default)]
pub struct Desks {
    /// 0 as fast as it goes .. 1 taking one's time over it
    pub dial: f32,
    pub slips: Vec<Slip>,
    /// to whom something has been said about it at which station, and when: nobody says it twice
    said: Vec<(Place, St, Id, f64)>,
    /// who is being looked for on which wall (`wall.rs`); what has been objected to, and on which day; and how far down which price has come (`bargain.rs`)
    pub(super) searches: Vec<Search>,
    pub(super) objected: Vec<(u32, i64)>,
    pub(super) tipped: Vec<(u32, i64)>,
    pub(super) haggled: Vec<Haggled>,
}
/// What a desk has printed. It hangs out of its side until somebody tears it off, or the next one comes.
#[derive(Clone, Debug, PartialEq)]
pub struct Slip {
    pub lot: Place,
    pub st: St,
    /// the job it is about
    pub turn: u64,
    pub lines: Vec<String>,
    pub taken: bool,
}

/// Somebody, or something, as a desk shows them.
#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
    pub tok: u32,
    /// who it is; nought: nobody
    pub who: Id,
    pub name: String,
    pub no: u32,
    pub letter: Letter,
    pub clips: u64,
    pub kg: f32,
    /// what there is left of them, and whether they are awake
    pub state: String,
    pub on: bool,
    pub what: What,
    /// what it looks like, if it is not somebody
    pub lump: Option<Lump>,
    /// in so many seconds they are at the gate; nought: they are
    pub far: f32,
}
/// One of the things that can be asked of a station.
#[derive(Clone, Debug, PartialEq)]
pub struct Notch {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// why it cannot be had just now; nothing, and it can
    pub why: Option<String>,
    /// not with whoever stands there, whatever happens
    pub never: bool,
}
/// How a desk stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// there is nobody at the gate
    Idle,
    /// there is somebody
    Waits,
    Works,
    /// somebody has stopped it in the middle; the whole floor; it has stuck; there is no current
    Held, Struck, Stuck, Dark,
}
impl Stands {
    pub fn id(self) -> &'static str {
        match self { Stands::Idle => "idle", Stands::Waits => "waits", Stands::Works => "work", Stands::Held => "held", Stands::Struck => "struck", Stands::Stuck => "stuck", Stands::Dark => "dark" }
    }
}
/// Which of the pages about a works it is that a thing there opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counter {
    /// the desk of a station, by its number
    Desk(St),
    /// the scales; the Store, at one of its boards (`shop::BOARDS`); the counting-house
    Intake, Store(&'static str), Tally,
}
impl Counter {
    /// The page (`game.gd`).
    pub fn page(self) -> &'static str {
        match self { Counter::Desk(_) => "works_desk", Counter::Intake => "works_intake", Counter::Store(_) => "works_store", Counter::Tally => "works_tally" }
    }
    /// And what one would say one was doing.
    pub fn verb(self) -> Verb {
        match self { Counter::Desk(_) => Verb::Levers, Counter::Intake => Verb::Weigh, Counter::Store(_) => Verb::Sift, Counter::Tally => Verb::Study }
    }
}
/// All that is to be seen on a desk.
#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub st: St,
    pub name: &'static str,
    pub floor: &'static str,
    pub bay: u8,
    pub house: u8,
    /// who has the lever, and what is written under it
    pub hand: Id,
    pub hands: String,
    pub stands: Stands,
    /// one sentence about that
    pub words: String,
    pub within: Vec<Caller>,
    pub waits: Vec<Caller>,
    pub notches: Vec<Notch>,
    /// what is being done, so many seconds into it, of so many; how many of its things are done, and how many there are
    pub option: Option<&'static str>,
    pub t: f32,
    pub long: f32,
    pub done: [u8; 2],
    pub slip: Option<Slip>,
    /// the middle of the thing, in the world: that is what one looks at; and where one stands to do so
    pub eye: Vec3,
    pub stand: Vec3,
}

/// Three ways to deal with whatever is between its teeth: what each is called, what it is like, and how long one is at it.
pub const JAM: [(&str, &str, &str); 3] = [
    ("bar", "The iron bar", "Quick. It goes through whatever is there, and that costs whoever is in it a grade."),
    ("back", "Turn it back", "It lets go of them as they are, and they are hung on the Line again."),
    ("ring", "Ring for somebody", "They come with a bar of their own, when they come to it."),
];

macro_rules! lines {
    ($($name:ident: $v:ident { $($about:literal { $($t:ident $($l:literal)+;)+ })+ })+) => {
        $(pub static $name: &[Line] = &[$($($(Line { who: Voice::$v, about: $about, temper: Temper::$t, text: $l },)+)+)+];)+
    };
}
lines! {
// ---- whoever has the lever there, to somebody who has put a hand on it
LEVER: Staff {
    "hand" {
        Exact "If you must. It goes down until it stops, and after that it was you." "You'll find it heavier than it looks. Everybody does.";
        Fond "Would you? They do like somebody new. One can see it in their eyes." "Take your time over it. They'll want to know whose hand it was.";
        Sour "Suit yourself. I'm paid the same." "Go on. Saves my arm.";
        Soft "If it has to be you, then the quick one. Please. It's the quick one that's kind." "You don't have to. You do know that you don't have to?";
        Keen "Oh, can I watch? I always have to do it, and then one never gets to watch." "Pull the one on the end! Nobody ever pulls the one on the end!";
    }
    "not yours" {
        Exact "That isn't yours to pull. There's a list of who may, and it's a short one." "Hands off the brass, please. Thank you." "You'd have to be on the sheet for that. You're not on the sheet.";
        Any "You've had one of ours down already. You'll not touch that." "No. You'd let them go, wouldn't you? I know your sort.";
    }
    "held" {
        Exact "It's in the middle of something." "That'll have to go on the sheet. Under 'other'.";
        Fond "Oh, don't. It's the worst of all for them, when it stops.";
        Sour "Lovely. Now we all stand about.";
        Soft "Yes. Yes, leave it like that. Only for a minute.";
        Keen "Is it broken? Did you break it?";
    }
    "struck" {
        Exact "Who was that? One has to give a name for that.";
        Fond "Listen. One can hear them all, now.";
        Sour "Well, that's my dinner, then.";
        Soft "It's so quiet. I'd forgotten that it could be.";
        Keen "The whole floor! You did the whole floor!";
    }
    "bar" {
        Exact "Left of the pin. No. The other left.";
        Fond "Mind their fingers.";
        Sour "Leave it. It wants to be left, and then it wants a kick.";
        Soft "Could you do it without the bar? There's a wheel at the back. It takes longer.";
        Keen "Lean on it! It only listens if you lean on it!";
    }
}
// ---- and whoever is in it, or is next
VICTIM: Victim {
    "desk" {
        Any "You're not from here. You've got a coat on." "Is it you, then? I'd thought that it would be somebody taller.";
        Pleads "If nobody pulls it nothing happens. I've watched. You'd only have to not pull it." "Would you leave it where it is? Only this once.";
        Bargains "The third one along is broken. I'd tell them so. I'd swear to it." "I'd remember you. I'd put in a word for you, wherever it is that one puts in words.";
        Fights "Look me in the face when you pull it, then." "Come round here and say which one. Come round here where I can reach you.";
        Talks "That's a nice hand you've got. I always look at hands. Is it cold, the handle?" "It's all right. One gets talking, doesn't one, and then it's over.";
        Warns "There's one after me, and she's frightened of the noise. Would you let her go round again first?" "Not the one with the worn paint. Everybody takes that one. Look at why.";
        Proud "It says on the label what it does. I can read it from here. I should like you to read it too." "Stand up straight, if it's to be you.";
        Numb "Go on." "Any of them.";
    }
    "pulled" {
        Any "Oh. So it was you.";
        Pleads "Not that one. Not that one. The one beside it." "You said nothing. You might have said something.";
        Bargains "I've a thing or two still to tell you. You'll wish that you'd waited.";
        Fights "I'll know you. I'll know you by the coat.";
        Talks "That's a good loud noise it makes. One would hear that upstairs.";
        Proud "I shall know you again.";
        Numb "There.";
    }
    "held" {
        Any "It's stopped. Has it stopped? Is that it?";
        Pleads "Don't start it. Don't start it. I'll keep ever so still.";
        Bargains "While it's stopped. Listen. While it's stopped, there's something that I can tell you.";
        Fights "Now. Now, while it can't. Get this off me.";
        Talks "One can hear everything, all of a sudden, can't one? That ticking is me.";
        Warns "Tell the one behind me that it's stopped. She'll have shut her eyes.";
        Proud "I am still here, if you were wondering.";
        Numb "Not half. Please. Don't leave me half done.";
    }
    "goes on" {
        Any "Oh. It wasn't for me, then.";
        Pleads "You stopped it. Why did you stop it, if you were going to?";
        Fights "Coward.";
        Proud "I had thought better of you. For about a minute.";
        Numb "Thank you.";
    }
}
}

impl Society {
    /// Whoever stands behind one of the two counters of a works does not hold out a basket: the page that lies there is opened instead.
    pub fn counter_of(&self, id: Id) -> Option<(Place, Counter)> {
        let (l, intake) = self.keeps_a_counter(id)?;
        self.works.mills.at(l)?;
        Some((l, if intake { Counter::Intake } else { Counter::Store("parts") }))
    }
    /// Is it theirs, or do they work there?
    pub(in crate::life) fn is_of_the_house(&self, who: Id, l: Place) -> bool {
        self.lots.get(&l).is_some_and(|f| f.owner == who || f.staff.contains(&who)) || self.p(who).post.is_some_and(|p| (p.town, p.lot) == l)
    }
    /// Somebody or something, as it stands in the books of a desk.
    pub(super) fn as_on_a_desk(&self, m: &Mill, t: &Token<Cargo>, far: f32) -> Caller {
        let d = &t.c.docket;
        let given = |i: Id| self.p(i).given.clone();
        let mut c = Caller { tok: t.id, who: t.c.who().unwrap_or(0), name: String::new(), no: d.lot, letter: d.letter, clips: d.clips, kg: d.grams as f32 / 1000.0, state: String::new(), on: false, what: d.what, lump: None, far };
        let was = || m.page(d.lot).map(|p| p.name.clone()).filter(|n| !n.is_empty());
        match &t.c.it {
            It::Soul(id) | It::Pair(id, _) => {
                c.name = if let It::Pair(_, o) = t.c.it { format!("{} and {}", given(*id), given(o)) } else { given(*id) };
                let q = self.p(*id);
                c.on = q.wakeful();
                if let Some(b) = q.droid.as_deref() { c.state = format!("{}{}", what_is_left(b), if is_flat(b) { ", pressed" } else { "" }); }
            }
            It::Part(x) => {
                c.name = if x.limb.seat == Seat::Torso { "a trunk".into() } else { crate::civ::phrase::an(x.limb.seat.name()) };
                c.state = match was() { Some(n) => format!("{}; it was {n}'s", x.limb.grade_name()), None => format!("{}, and nobody's", x.limb.grade_name()) };
                c.lump = Some(*x);
            }
            It::Block(v) => { c.name = "a cube".into(); c.state = format!("{} of nobody in particular", if v.len() == 1 { "one piece".into() } else { format!("{} pieces", times(v.len() as u32)) }); c.lump = v.first().copied(); }
            It::Load(b) => { c.name = b.of.name().into(); c.state = if b.hot { "running".into() } else { match b.lots.len() { 0 => "nobody in it".into(), 1 => format!("lot {} is in it", b.lots[0]), n => format!("{} lots are in it", times(n as u32)) } }; }
            It::Ware(w) => { c.name = match w { Ware::Goods(_) => "somebody's things", Ware::Likeness { .. } => "a likeness", Ware::Reel { .. } => "a reel", Ware::Voice { .. } => "a voice", Ware::Grafted { .. } => "somebody, potted", _ => "iron" }.into(); }
            It::Frame => c.name = "an empty frame".into(),
        }
        c
    }
    /// Whoever is on the way to a station, or stands before it, whoever is there first first; and in how many seconds each of them is.
    fn who_comes(&self, m: &Mill, g: &Graph, s: St) -> Vec<Caller> {
        let f = &m.works.flow;
        let mut v: Vec<Caller> = f.toks.iter().filter_map(|t| {
            let Where::On(w) = t.at else { return None };
            if t.c.docket.what == What::Frame { return None; }
            let way = &g.ways[w as usize];
            let left = (way.um - f.along(t.id).map_or(0, |a| a.1)) as f32 / 1e6 / (f.mm_s(way) as f32 / 1000.0);
            let far = if way.to == End::At(s) { left } else if t.to == Some(s) { left + g.far(w, s)? as f32 / 1e6 / 0.3 } else { return None };
            Some(self.as_on_a_desk(m, t, far))
        }).collect();
        v.sort_by(|a, b| a.far.total_cmp(&b.far).then(a.tok.cmp(&b.tok)));
        v.truncate(12);
        v
    }
    /// All that a station could begin just now, whatever whoever has the lever would make of it.
    fn could_begin(&self, l: Place, g: &Graph, s: St) -> Vec<Offer> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let mut v = m.works.offers(g, s);
        self.what_there_is_to_be_said(l, g, s, &mut v);
        v
    }
    /// The levers of a desk; and of each that would do nothing, why. (That is asked once more with one thing different each time: if they were awake, if there were room, if somebody had asked
    /// for it. Whatever makes it so is the reason.)
    fn notches(&self, l: Place, g: &Graph, s: St, choices: &'static [Choice]) -> Vec<Notch> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let (raw, can) = (m.works.offers(g, s), self.could_begin(l, g, s));
        let door = m.works.flow.at_door(g, s).first().and_then(|t| m.works.docket(t.1)).filter(|d| d.what != What::Frame).cloned();
        let mut other: Option<Works<Cargo>> = None;
        choices.iter().map(|c| {
            if can.iter().any(|o| o.option == c.id) { return Notch { id: c.id, name: c.name, about: c.about, why: None, never: false }; }
            // (the machine would, and there is something about whoever it is, or about what has been paid for them, that is against it)
            let (why, never) = if raw.iter().any(|o| o.option == c.id) { (against_it(g.posts[s as usize].id, c.id).to_string(), false) } else { self.why_not(m, g, s, c, door.as_ref(), &mut other) };
            Notch { id: c.id, name: c.name, about: c.about, why: Some(why), never }
        }).collect()
    }
    fn why_not(&self, m: &Mill, g: &Graph, s: St, c: &Choice, door: Option<&Docket>, other: &mut Option<Works<Cargo>>) -> (String, bool) {
        let no = |t: &str| (t.to_string(), false);
        let Some(d) = door else {
            return if c.takes == takes::NOTHING { no("It does that by itself, when it has the time.") } else { no("There is nobody at the gate.") };
        };
        if c.takes != takes::NOTHING && c.takes & d.what.takes() == 0 { return (wants(c.takes).into(), true); }
        let w = other.get_or_insert_with(|| m.works.clone());
        let Some(t) = m.works.flow.at_door(g, s).first().map(|t| t.1) else { return no("There is nobody at the gate.") };
        let mut would = |change: &dyn Fn(&mut Docket)| {
            use bloom_mill::works::Slip as _;
            let had = w.flow.tok(t).c.docket.clone();
            change(w.flow.tok_mut(t).c.slip_mut());
            let yes = w.offers(g, s).iter().any(|o| o.option == c.id);
            w.flow.tok_mut(t).c.docket = had;
            yes
        };
        if would(&|d| (d.some, d.on, d.walks) = (true, true, true)) { return if d.some { no("They would have to be awake for that.") } else { ("There would have to be somebody in it.".into(), true) }; }
        if d.on && would(&|d| d.on = false) { return no("They are awake. It is for those who are not."); }
        if d.big() && would(&|d| (d.cm, d.grams) = (165, 45_000)) { return ("They are too large for that.".into(), true); }
        if would(&|d| (d.errand, d.letter) = (Errand::Owner, Letter::K)) { return no("That is for whoever is fetched back. Nobody has come for this one."); }
        if would(&|d| d.letter = Letter::W) { return no("That is for whoever is sold whole."); }
        if would(&|d| d.letter = Letter::S) { return no("That is for whoever is to work here."); }
        if would(&|d| d.once = 0) { return no("That is done to nobody twice."); }
        if would(&|d| d.how = c.id.into()) { return no("It is done when somebody has ordered it."); }
        if would(&|d| d.has = 0b111111) { return no("There is not enough left of them for that."); }
        // (and if every way out were empty)
        for w2 in g.ways_out(s) { w.flow.lanes[w2 as usize].q.clear(); }
        let yes = w.offers(g, s).iter().any(|o| o.option == c.id);
        *other = None;
        if yes { no("There is no room for what would come out of it. Something has to go first.") } else { ("Not with this one.".into(), true) }
    }

    /// All there is to be seen on the desk of a station.
    pub fn desk_there(&self, l: Place, st: &str) -> Option<Desk> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let s = g.find(st)?;
        let post = &g.posts[s as usize];
        let make = station::by_id(post.make)?;
        let f = &m.works.flow;
        let p = &f.posts[s as usize];
        let waits = self.who_comes(m, g, s);
        let run = p.run.as_ref();
        let within: Vec<Caller> = run.map_or(vec![], |r| r.toks.iter().filter(|t| **t != 0).filter_map(|t| Some(self.as_on_a_desk(m, f.get(*t)?, 0.0))).collect());
        let struck = f.still.contains(&post.floor);
        let dark = post.circuit != circuit::CHUTES && f.power >> post.circuit & 1 == 0;
        let gate = waits.first().is_some_and(|w| w.far < 0.5);
        let stands = if p.stuck { Stands::Stuck } else if struck { Stands::Struck } else if dark { Stands::Dark } else if run.is_some() { if p.halt { Stands::Held } else { Stands::Works } } else if p.halt { Stands::Held } else if gate { Stands::Waits } else { Stands::Idle };
        let task = m.task(s).filter(|_| run.is_some());
        let done = run.map_or([0, 0], |r| [r.done, r.due.len() as u8]);
        let hand = match task { Some(t) if t.hands != 0 => t.hands, _ => self.hand_at(l, g, s) };
        let first = within.first().or(waits.first().filter(|_| run.is_none()));
        let q = layout(m.house).machines.get(s as usize)?;
        Some(Desk {
            st: s, name: make.name, floor: plan::floor_name(post.floor), bay: post.bay, house: m.house, hand, hands: self.who_has_it(l, m, hand), stands, words: how_it_stands(stands, first, waits.first(), done, run.is_some()),
            option: task.and_then(|t| make.options.get(t.job.option as usize)).map(|c| c.id), notches: self.notches(l, g, s, make.options),
            t: run.map_or(0.0, |r| r.t as f32 / 1000.0), long: run.map_or(0.0, |r| r.long as f32 / 1000.0), done, within, waits,
            slip: self.works.mills.desks.slips.iter().find(|x| x.lot == l && x.st == s).cloned(),
            stand: self.where_it_stands(l).map_or(Vec3::ZERO, |r| r.transform_point3(q.hand())),
            eye: self.room_of(l, s).map_or(Vec3::ZERO, |r| r.transform_point3(Vec3::new(0.0, 1.9_f32.min(make.room[2] * 0.5), if q.make == "vault" { 1.0 } else { -0.4 }))),
        })
    }
    /// Who has the lever, and how they go about it: as it is painted on the desk, and as everybody knows who works there.
    fn who_has_it(&self, l: Place, m: &Mill, hand: Id) -> String {
        if hand == 0 { return "Nobody has the lever".into(); }
        if hand == PLAYER { return "You have the lever".into(); }
        let name = self.p(hand).name();
        let Some(h) = m.hand(hand) else { return format!("{} runs it, and has no choice", self.p(hand).given) };
        let _ = l;
        format!("{name} has the lever. {}", match h.ways.bent { Bent::Exact => "Never looks twice", Bent::Fond => "Likes them", Bent::Sour => "Would rather be elsewhere", Bent::Soft => "Cannot bear it", Bent::Keen => "Is new to it, and quick" })
    }
    /// It says on the desk what is being done, to whom and by whom: one copy.
    fn prints_a_slip(&mut self, l: Place, s: St) {
        let Some((turn, lines)) = self.slip_of(l, s) else { return };
        let v = &mut self.works.mills.desks.slips;
        v.retain(|x| !(x.lot == l && x.st == s));
        v.push(Slip { lot: l, st: s, turn, lines, taken: false });
        if v.len() > 40 { v.remove(0); }
    }
}
/// What there is to be said against something that a machine would do (`Society::what_there_is_to_be_said`).
fn against_it(post: &str, option: &str) -> &'static str {
    match (post, option) {
        ("wipe", "show") => "It has been paid for that nobody is shown them.",
        ("header", "rejoin") => "There is no head on the way up that would go on it.",
        ("rebuild", _) => "There is nothing on the pegs that would go on it.",
        ("copyist", _) => "There is nobody in there any more of whom one could have another.",
        _ => "Not with this one.",
    }
}
/// What a choice wants to have in it, when what is there is something else.
fn wants(t: u8) -> &'static str {
    use takes::*;
    match t {
        HEAD => "It wants a head by itself.",
        CUBE => "It wants a cube.",
        LOAD => "It wants metal, by the hundredweight.",
        LIMB => "It wants arms and legs, and loose ones.",
        TRUNK => "It wants a trunk with nobody on it.",
        _ if t & BODY != 0 => "It wants somebody with a trunk under them.",
        _ if t & HEAD != 0 => "It wants a head.",
        _ if t & LIMB != 0 => "It wants what is loose.",
        _ => "It wants something else than that.",
    }
}
fn how_it_stands(s: Stands, first: Option<&Caller>, next: Option<&Caller>, done: [u8; 2], run: bool) -> String {
    let who = |c: &Caller| crate::life::handle::capital(&c.name);
    let awake = |c: &Caller| if c.who == 0 { "" } else if c.on { ", and awake" } else { ", and off" };
    match s {
        Stands::Stuck => first.map_or("Something is between its teeth, and it stands.".into(), |c| if c.who == 0 { "Something is between its teeth, and it stands.".into() } else { format!("Something is between its teeth. {} is in it{}.", who(c), awake(c)) }),
        Stands::Struck => "The whole floor stands still. Somebody will come and look, in a while.".into(),
        Stands::Dark => "There is no current here.".into(),
        Stands::Held => first.filter(|_| run).map_or("It is held, and there is nobody in it.".into(), |c| format!("It is held. {} is in it{}.", who(c), awake(c))),
        Stands::Works => match done { [_, 0] => String::new(), [0, n] => format!("None of its {} things are done yet.", times(n as u32)), [a, n] if a >= n => "All of it is done.".into(), [1, n] => format!("One of its {} things is done.", times(n as u32)), [a, n] => format!("{} of its {} things are done.", crate::life::handle::capital(&times(a as u32)), times(n as u32)) },
        Stands::Waits => next.map_or(String::new(), |c| format!("{} is at the gate{}. Nothing happens until somebody pulls.", who(c), if c.who != 0 && c.on { ", looking in" } else { "" })),
        Stands::Idle => match next { Some(c) => format!("{} will be here in {}.", who(c), slips::secs(c.far)), None => "Nobody is on the way here.".into() },
    }
}

impl Stage {
    /// Which page a thing opens that stands there. Racks and bins of a house that makes them stand for its shop as well; a desk is the desk of whatever machine it stands before.
    pub(in crate::life) fn counter_at(&self, l: Place, q: &Prop, unmakes: bool) -> Option<Counter> {
        let store = |b: &'static str| Some(Counter::Store(b));
        // (down there nothing is for sale: what stands on those shelves belongs to a station)
        let below = q.pos[1] < self.soc.entry(l)[1] - 3.0;
        match q.kind {
            p::WORKS_DESK => {
                let m = self.soc.works.mills.at(l)?;
                let at = self.soc.where_it_stands(l)?.inverse().transform_point3(q.pos.into());
                let (s, d) = layout(m.house).machines.iter().enumerate().filter(|m| !m.1.make.is_empty()).min_by(|a, b| (a.1.desk() - at).length().total_cmp(&(b.1.desk() - at).length()))?;
                match d.make { "weigh" => Some(Counter::Intake), "tally" => Some(Counter::Tally), _ => Some(Counter::Desk(s as St)) }
            }
            p::PEG_FRAME => None,
            _ if below => None,
            // (over the scales, where the papers are; and whatever goes down from up here goes over the scales first)
            p::FILES | p::SCREEN_WALL if unmakes => Some(Counter::Tally),
            p::PART_SCALE | p::CRUSHER | p::CONVEYOR | p::CLIMBING_BELT | p::MELTER | p::ROPE_POST if unmakes => Some(Counter::Intake),
            p::ARM_RACK | p::LEG_RACK | p::PART_BIN | p::PARTS_CABINET | p::PART_HEAP | p::PART_BLANKET | p::PART_SCALE => store("parts"),
            p::TRUNK_RAIL => store(if unmakes { "whole" } else { "parts" }),
            p::HEAD_SHELF | p::HEAD_HEAP | p::WAKING_FRAME => store("heads"),
            p::HAND_BOARD | p::FACE_BOARD if unmakes => store("parts"),
            _ => None,
        }
    }
    /// Which station that is, and whether one stands near enough to its desk to have a hand on it. Err: why one has not.
    fn at_a_desk(&mut self, l: Place, st: &str) -> Result<St, String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find(st).filter(|s| station::by_id(g.posts[*s as usize].make).is_some()) else { return Err("Nothing stands here that has a desk.".into()) };
        let house = self.soc.works.mills.at(l).map_or(0, |m| m.house);
        let desk = self.soc.room_of(l, s).zip(layout(house).machines.get(s as usize)).map(|(r, q)| Vec3::from((r * q.at.inverse()).transform_point3(q.desk())));
        if !self.creative && desk.is_some_and(|d| (d - self.you.pos).length() > REACH) { return Err("One would have to stand at it.".into()); }
        Ok(s)
    }
    /// All there is to be seen on a desk, for whoever stands at it. The house keeps its hands off as long as they do.
    pub fn desk_there(&mut self, l: Place, st: &str) -> Option<Desk> {
        self.soc.plan_at(l)?;
        self.soc.desk_there(l, st)
    }
    /// What whoever is in it, or is next, is saying just now; and whether they can be seen from here.
    pub fn says_at_the_desk(&self, who: Id) -> (String, bool) {
        self.get(who).map_or((String::new(), false), |a| (a.say.as_ref().map_or(String::new(), |l| l.text.clone()), (a.pos - self.you.pos).length() < 24.0))
    }
    /// Somebody has hold of a desk, or has let go of it.
    pub fn has_hold_of(&mut self, l: Place, st: &str, on: bool) {
        let Ok(s) = self.at_a_desk(l, st) else { return };
        let Some(m) = self.soc.works.mills.at_mut(l) else { return };
        let now = m.works.flow.now;
        let p = &mut m.works.flow.posts[s as usize];
        let fresh = p.not_before <= now;
        p.not_before = if on { now + HAS_HOLD } else { now };
        // (they have seen who has stepped up to it)
        if on && fresh { if let Some(who) = self.whoever_is_first(l, s) { self.speaks_at_the_desk(l, s, who, "desk"); } }
        if !on { if let Some(m) = self.soc.works.mills.at_mut(l) { m.works.flow.nudge(s); } }
    }
    /// Whoever is in it; and if there is nobody, whoever is at the gate.
    fn whoever_is_first(&self, l: Place, s: St) -> Option<Id> {
        let g = self.soc.works.mills.plans.get(&l)?;
        let m = self.soc.works.mills.at(l)?;
        let (_, who) = self.soc.at_it(l, s);
        if who != 0 { return Some(who); }
        m.works.flow.at_door(g, s).into_iter().filter_map(|t| m.works.flow.get(t.1)?.c.who()).next()
    }
    /// Somebody there says something to whoever stands at the desk: whoever is in it, or whoever has the lever. (Each of them says so much about it, and then it has been said.)
    fn speaks_at_the_desk(&mut self, l: Place, s: St, who: Id, about: &'static str) -> Option<String> {
        if who <= PLAYER || !self.soc.p(who).wakeful() { return None; }
        let now = self.soc.clock.t;
        let said = &mut self.soc.works.mills.desks.said;
        said.retain(|x| now - x.3 < 40.0);
        if about == "desk" { if said.iter().any(|x| (x.0, x.1, x.2) == (l, s, who)) { return None; } said.push((l, s, who, now)); }
        let m = self.soc.works.mills.at(l)?;
        let k = Known::new().with("name", self.soc.p(who).given.clone());
        let mut r = Rng::new(hash(self.soc.seed, &[who as i64, m.works.flow.now as i64, about.len() as i64, 0xDE5C]));
        let ear = &self.soc.works.mills.ear;
        let t = match m.hand(who) {
            Some(h) => pick(&[LEVER], Voice::Staff, about, h.ways.bent.temper(), &k, &|t| ear.had(t), &mut r),
            None => pick(&[VICTIM], Voice::Victim, about, manner(self.soc.p(who), m.inside(who)), &k, &|t| ear.had(t), &mut r),
        }?;
        self.soc.works.mills.ear.keep(&t);
        self.says_there(who, PLAYER, t.clone(), 0.45);
        Some(t)
    }
    /// What whoever has the lever there makes of it that somebody who does not work there puts a hand on it. Err: they will not have it, and say so.
    fn may_have_the_lever(&mut self, l: Place, s: St, about: &'static str) -> Result<(), String> {
        if self.creative || self.soc.is_of_the_house(PLAYER, l) { return Ok(()); }
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Ok(()) };
        let now = self.soc.clock.t;
        let hand = self.soc.hand_at(l, &g, s);
        let Some(m) = self.soc.works.mills.at(l) else { return Ok(()) };
        let guest = m.guest(PLAYER).cloned().unwrap_or_default();
        // (whoever is only a head has the lever as well, and no hand to lay on anybody's)
        let Some(h) = m.hand(hand).cloned() else { return Ok(()) };
        if self.get(hand).is_none_or(|a| (a.pos - self.you.pos).length() > 12.0) { return Ok(()); }
        if guest.out > 0.0 && now - guest.out < DAY { return Err(format!("{} looks at you, and then at the stairs. You have been shown out once today.", self.soc.p(hand).given)); }
        let tie = self.soc.p(hand).tie(PLAYER).map_or(0.0, |t| t.like);
        let sore = h.ways.sore_at == PLAYER || guest.freed > 0 && h.relish > 0.25 && tie < 0.1;
        // (one of them goes by the sheet; and whoever comes every week is on it, in a way)
        let stern = h.ways.bent == Bent::Exact && guest.days < 3 && tie < 0.12;
        if sore || stern {
            let said = self.speaks_at_the_desk(l, s, hand, "not yours").unwrap_or_else(|| "That isn't yours to pull.".into());
            let name = self.soc.p(hand).given.clone();
            return Err(format!("{name} has a hand on it already. \u{201c}{said}\u{201d}"));
        }
        if about != "" { self.speaks_at_the_desk(l, s, hand, about); }
        Ok(())
    }

    /// The lever is down, the dial is where it is, and somebody pulls. Whoever is at the gate goes in, and it begins. Err: why it does not.
    pub fn pulls_there(&mut self, l: Place, st: &str, option: &str, slow: f32) -> Result<(), String> {
        let s = self.at_a_desk(l, st)?;
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        let Some(d) = self.soc.desk_there(l, st) else { return Err("Nothing stands here that has a desk.".into()) };
        match d.stands {
            Stands::Works => return Err("It is at work. One thing after the other.".into()),
            Stands::Held if d.option.is_some() => return Err("It is in the middle of something. Let it go on, or turn it back.".into()),
            Stands::Held => return Err("It is held. Let go of it first.".into()),
            Stands::Struck | Stands::Dark | Stands::Stuck => return Err(d.words),
            _ => {}
        }
        // (somebody may have had an arm off them since the docket was written)
        let door: Vec<u32> = self.soc.works.mills.at(l).map_or(vec![], |m| m.works.flow.at_door(&g, s).into_iter().map(|d| d.1).collect());
        for t in door { self.soc.reads_again(l, t); }
        let Some(n) = d.notches.iter().find(|n| n.id == option) else { return Err("It has no lever for that.".into()) };
        if let Some(why) = &n.why { return Err(why.clone()); }
        let Some(o) = self.soc.could_begin(l, &g, s).into_iter().find(|o| o.option == option) else { return Err("Not with this one.".into()) };
        self.may_have_the_lever(l, s, "hand")?;
        let who = o.toks.first().and_then(|t| self.soc.works.mills.at(l)?.works.flow.get(*t)?.c.who()).unwrap_or(0);
        self.soc.works.mills.desks.dial = slow.clamp(0.0, 1.0);
        let mut o = o;
        if g.posts[s as usize].id == "copyist" {
            // (she is read off before anything else; and it may turn out that it is to be something else after all: `run.rs` has the same)
            let id = o.toks.first().copied().and_then(|t| self.soc.is_in_the_cradle(l, t, o.option, PLAYER)).unwrap_or(o.option);
            if id != o.option {
                let (on, down) = (g.tr("out.copyist"), g.tr("copyist.mouth"));
                (o.option, o.owes) = (id, if id == "moved" { vec![on, down] } else { vec![on, on] });
            }
        }
        self.soc.has_begun(l, &g, s, o, PLAYER);
        self.soc.prints_a_slip(l, s);
        let at = d.eye;
        self.events.push(Event::Sound { name: "metal", at, loud: 0.8 });
        if who != 0 { self.speaks_at_the_desk(l, s, who, "pulled"); }
        Ok(())
    }
    /// It is held where it is, with whoever is in it; or it is let go on.
    pub fn holds_there(&mut self, l: Place, st: &str, on: bool) -> Result<(), String> {
        let s = self.at_a_desk(l, st)?;
        let Some(d) = self.soc.desk_there(l, st) else { return Err("Nothing stands here that has a desk.".into()) };
        if on == (d.stands == Stands::Held) { return Err(if on { "It is held already.".into() } else { "Nobody is holding it.".into() }); }
        if on && d.stands != Stands::Works { return Err(if d.option.is_some() { "It stands already.".into() } else { "There is nothing going on that one could hold.".into() }); }
        self.may_have_the_lever(l, s, if on { "held" } else { "" })?;
        self.soc.has_the_lever_down(l, Lever::Station(s), on, PLAYER);
        self.events.push(Event::Sound { name: if on { "clunk" } else { "servo" }, at: d.eye, loud: 0.8 });
        if let Some(who) = d.within.iter().find(|c| c.on).map(|c| c.who) { self.speaks_at_the_desk(l, s, who, if on { "held" } else { "goes on" }); }
        Ok(())
    }
    /// The red one: everything on that floor stands, whoever is in it; or it is drawn out again. Nobody is asked first, and nobody can take it back out of one's hand.
    pub fn strikes_there(&mut self, l: Place, st: &str, down: bool) -> Result<(), String> {
        let s = self.at_a_desk(l, st)?;
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        let floor = g.posts[s as usize].floor;
        let still = self.soc.works.mills.at(l).is_some_and(|m| m.works.flow.still.contains(&floor));
        if still == down { return Err(if down { "It stands already.".into() } else { "It is going.".into() }); }
        self.soc.has_the_lever_down(l, Lever::Floor(floor), down, PLAYER);
        let at = self.you.pos + Vec3::Y;
        self.events.push(Event::Sound { name: if down { "thud" } else { "servo" }, at, loud: 1.0 });
        let hand = self.soc.hand_at(l, &g, s);
        if down { self.speaks_at_the_desk(l, s, hand, "struck"); }
        Ok(())
    }
    /// Something is between its teeth, and somebody sees to it ([`JAM`]). What came of that, or why nothing did.
    pub fn unjams_there(&mut self, l: Place, st: &str, how: &str) -> Result<String, String> {
        let s = self.at_a_desk(l, st)?;
        let Some(d) = self.soc.desk_there(l, st) else { return Err("Nothing stands here that has a desk.".into()) };
        if d.stands != Stands::Stuck { return Err("There is nothing between its teeth.".into()); }
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        let hand = self.soc.hand_at(l, &g, s);
        let who = d.within.first().map_or(0, |c| c.who);
        let name = d.within.first().map_or("it".to_string(), |c| c.name.clone());
        match how {
            "ring" => {
                self.events.push(Event::Sound { name: "bell", at: d.eye, loud: 0.9 });
                if hand == 0 { return Err("It rings, and nobody comes. There is nobody on this floor who is awake.".into()); }
                Ok(format!("{} has heard it, and is finishing something.", self.soc.p(hand).given))
            }
            "bar" | "back" => {
                self.may_have_the_lever(l, s, "bar")?;
                if let Some(m) = self.soc.works.mills.at_mut(l) {
                    let f = &mut m.works.flow;
                    f.posts[s as usize].stuck = false;
                    if how == "back" { f.cut_short(s); }
                }
                self.events.push(Event::Sound { name: if how == "bar" { "crunch" } else { "servo" }, at: d.eye, loud: 1.0 });
                if how == "back" { return Ok(if who != 0 { format!("It has let go. {name} is as {name} was, near enough.") } else { "It has let go.".into() }); }
                let lost = self.soc.is_barred(l, s);
                Ok(match (who, lost) { (0, _) | (_, None) => "It has let go, with a noise.".into(), (_, Some(p)) => format!("It has let go. It went through {name}'s {}.", p.name()) })
            }
            _ => Err("That would not help.".into()),
        }
    }
    /// The slip is torn off, and it is in one's bag.
    pub fn tears_off_there(&mut self, l: Place, st: &str) -> Result<(), String> {
        let s = self.at_a_desk(l, st)?;
        let Some(k) = self.soc.works.mills.desks.slips.iter().position(|x| x.lot == l && x.st == s && !x.taken) else { return Err("It has not printed anything.".into()) };
        let paper = slips::slip(&self.soc.works.mills.desks.slips[k].lines);
        if self.soc.p_mut(PLAYER).bag.add(paper).is_some() { return Err("There is no room left in the bag.".into()); }
        self.soc.works.mills.desks.slips[k].taken = true;
        Ok(())
    }
}

impl Society {
    /// A bar has gone in between the teeth, and through whatever was in the way: which part of them, if it was one of theirs. It is a grade less good.
    fn is_barred(&mut self, l: Place, s: St) -> Option<Seat> {
        let (_, who) = self.at_it(l, s);
        let m = self.works.mills.at(l)?;
        let t = m.works.flow.posts[s as usize].run.as_ref()?.toks.first().copied().filter(|t| *t != 0)?;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, s as i64, m.works.flow.now as i64, 0xBA2]));
        let had: Vec<Seat> = match &m.works.flow.get(t)?.c.it {
            It::Soul(id) => self.p(*id).droid.as_deref().map_or(vec![], |d| Seat::LIMBS.into_iter().filter(|x| d.has(*x)).collect()),
            It::Part(x) => Seat::LIMBS.into_iter().zip(&x.on).filter(|x| x.1.is_some()).map(|x| x.0).collect(),
            _ => vec![],
        };
        let hit = if had.is_empty() { Seat::Torso } else { had[r.below(had.len())] };
        let mut found = None;
        self.each_limb(l, t, |x| if x.seat == hit && found.is_none() { x.grade = x.grade.saturating_sub(1); found = Some(hit); });
        if who != 0 {
            let q = self.p_mut(who);
            q.mood.add("pain", 0.4);
            q.mood.add("fear", 0.2);
            let now = self.clock.t;
            let t = self.p_mut(who).tie_mut(PLAYER, now);
            (t.trust, t.fear) = ((t.trust - 0.1).max(-1.0), (t.fear + 0.15).min(1.0));
        }
        found
    }
}
