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
use super::control::Does;
use super::desk::what_is_left;
use super::talk::{pick, times, Known};
use super::taste::Bent;
use super::victims::{is_flat, manner};
use super::wall::Search;
use super::{slips, Cargo, Id, It, Lever, Load, Mill, Place, Ware};
use crate::civ::own::mill::layout;
use crate::droid::{Class, Lump, Seat};
use crate::life::hands::Verb;
use crate::life::made::Draft;
use crate::life::person::{Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::props::{p, Prop};
use bloom_mill::flow::{circuit, End, Graph, Ms, St, Tok, Token, Tr, Where};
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
    /// whether somebody stands at the page of a master desk, and in which house; and what they have asked for there once already (`control.rs`)
    pub(super) up_there: Option<Place>,
    pub(super) twice: Vec<((Place, u8), f64)>,
    pub(super) much: Option<f32>,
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
    /// the little doors by the street, in a great house
    Pickup,
    /// and the desk over the middle of its hall, from which one has hold of all of it
    Control,
}
impl Counter {
    /// The page (`game.gd`).
    pub fn page(self) -> &'static str {
        match self { Counter::Desk(_) => "works_desk", Counter::Intake => "works_intake", Counter::Store(_) => "works_store", Counter::Tally => "works_tally", Counter::Pickup => "works_pickup", Counter::Control => "works_control" }
    }
    /// And what one would say one was doing.
    pub fn verb(self) -> Verb {
        match self { Counter::Desk(_) | Counter::Control => Verb::Levers, Counter::Intake => Verb::Weigh, Counter::Store(_) | Counter::Pickup => Verb::Sift, Counter::Tally => Verb::Study }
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
    /// the red one is in: the whole floor stands, whatever else there is the matter here
    pub struck: bool,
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
            It::Ware(w) => { c.name = match w { Ware::Goods(_) => "somebody's things", Ware::Likeness { .. } => "a likeness", Ware::Reel { .. } => "a reel", Ware::Voice { .. } => "a voice", Ware::Grafted { .. } => "somebody, potted", Ware::Made { no, .. } => self.page(*no).map_or("something", |w| w.ware().name), Ware::Weighed(b) => b.of.name(), _ => "iron" }.into(); }
            It::Frame => c.name = if d.what == What::Table { "an empty table" } else { "an empty frame" }.into(),
            // (at a table for two: whoever looks on, and what it is to be)
            It::Work(w) => {
                let what = super::wishes::a(&d.how);
                c.name = if w.who != 0 { given(w.who) } else { what.clone() };
                c.on = w.who != 0 && self.p(w.who).wakeful();
                c.state = if w.who != 0 { format!("is to be {what}, or a part of {} is", super::desk::pronouns(self.p(w.who))[1]) } else { "half made, and nobody looks on".into() };
                c.lump = w.chair;
            }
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
    /// All that a station could begin just now, whatever whoever has the lever would make of it; and what the house does only now and then as well, for there is a hand on the lever.
    fn could_begin(&self, l: Place, g: &Graph, s: St) -> Vec<Offer> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let mut v = m.works.offers_to(g, s, true);
        self.what_there_is_to_be_said(l, g, s, &mut v);
        v
    }
    /// The levers of a desk; and of each that would do nothing, why. (That is asked once more with one thing different each time: if they were awake, if there were room, if somebody had asked
    /// for it. Whatever makes it so is the reason.)
    fn notches(&self, l: Place, g: &Graph, s: St, choices: &'static [Choice]) -> Vec<Notch> {
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let (raw, can) = (m.works.offers_to(g, s, true), self.could_begin(l, g, s));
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
        let make = g.posts[s as usize].make;
        if make == "furnace" && c.id != "tap" && m.works.offers_to(g, s, true).iter().any(|o| o.option == "tap") { return no("There is as much in it as goes in. It has to be tapped first."); }
        let Some(d) = door else {
            return if c.takes == takes::NOTHING { no("It does that by itself, when it has the time.") } else { no("There is nobody at the gate.") };
        };
        if c.takes != takes::NOTHING && c.takes & d.what.takes() == 0 { return (wants(c.takes).into(), true); }
        if make == "hang" && matches!(c.id, "upright" | "narrow" | "basket") && !m.works.flow.kept(s).any(|k| k.1.c.docket.what == What::Frame) { return no("There is no empty frame on the wheel."); }
        let w = other.get_or_insert_with(|| m.works.clone());
        let Some(t) = m.works.flow.at_door(g, s).first().map(|t| t.1) else { return no("There is nobody at the gate.") };
        let mut would = |change: &dyn Fn(&mut Docket)| {
            use bloom_mill::works::Slip as _;
            let had = w.flow.tok(t).c.docket.clone();
            change(w.flow.tok_mut(t).c.slip_mut());
            let yes = w.offers_to(g, s, true).iter().any(|o| o.option == c.id);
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
        let yes = w.offers_to(g, s, true).iter().any(|o| o.option == c.id);
        *other = None;
        if yes { return no("There is no room for what would come out of it. Something has to go first."); }
        if matches!(c.id, "give" | "pair") { return no("It wants two of them, one behind the other."); }
        if (make, c.id) == ("furnace", "tap") { return no("There is not enough in it yet."); }
        ("Not with this one.".into(), true)
    }

    /// All there is to be seen on the desk of a station.
    pub fn desk_there(&self, l: Place, st: &str) -> Option<Desk> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let s = g.find(st)?;
        let post = &g.posts[s as usize];
        let make = station::by_id(post.make)?;
        let f = &m.works.flow;
        let waits = self.who_comes(m, g, s);
        let run = f.posts[s as usize].run.as_ref();
        let within: Vec<Caller> = run.map_or(vec![], |r| r.toks.iter().filter(|t| **t != 0).filter_map(|t| Some(self.as_on_a_desk(m, f.get(*t)?, 0.0))).collect());
        let struck = f.still.contains(&post.floor);
        let stands = how_it_is(m, g, s, waits.first().is_some_and(|w| w.far < 0.5));
        let task = m.task(s).filter(|_| run.is_some());
        let done = run.map_or([0, 0], |r| [r.done, r.due.len() as u8]);
        let hand = match task { Some(t) if t.hands != 0 => t.hands, _ => self.hand_at(l, g, s) };
        let first = within.first().or(waits.first().filter(|_| run.is_none()));
        let q = layout(m.house).machines.get(s as usize)?;
        Some(Desk {
            st: s, name: make.name, floor: plan::whereabouts(post), bay: post.bay, house: m.house, hand, hands: self.who_has_it(l, m, hand), stands, struck, words: how_it_stands(stands, first, waits.first(), done, run.is_some()),
            option: task.and_then(|t| make.options.get(t.job.option as usize)).map(|c| c.id), notches: self.notches(l, g, s, make.options).into_iter().filter(|n| has_a_lever(g, make.id, n.id)).collect(),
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
/// How a station stands; `gate`: there is somebody at it.
fn how_it_is(m: &Mill, g: &Graph, s: St, gate: bool) -> Stands {
    let (f, post) = (&m.works.flow, &g.posts[s as usize]);
    let p = &f.posts[s as usize];
    if p.stuck { Stands::Stuck } else if f.still.contains(&post.floor) { Stands::Struck } else if post.circuit != circuit::CHUTES && f.power >> post.circuit & 1 == 0 { Stands::Dark } else if p.halt { Stands::Held } else if p.run.is_some() { Stands::Works } else if gate { Stands::Waits } else { Stands::Idle }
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
                match d.make { "weigh" => Some(Counter::Intake), "tally" => Some(Counter::Tally), "pickup" => Some(Counter::Pickup), "control" => Some(Counter::Control), _ => Some(Counter::Desk(s as St)) }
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
    /// Whose desk that is, and how whatever it belongs to stands just now: for whoever only looks at it.
    pub(in crate::life) fn which_desk(&self, q: &Prop) -> Option<(String, String)> {
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32)?;
        let g = self.soc.works.mills.plans.get(&l)?;
        let m = self.soc.works.mills.at(l)?;
        let s = match self.counter_at(l, q, true)? { Counter::Desk(s) => s, Counter::Intake => super::great_house::named(g, "weigh")?, Counter::Tally => g.find("tally")?, Counter::Pickup => g.find("pickup")?, Counter::Control => g.find("control")?, Counter::Store(_) => return None };
        let make = station::by_id(g.posts.get(s as usize)?.make)?;
        let gate = m.works.flow.at_door(g, s).iter().any(|t| m.works.docket(t.1).is_some_and(|d| d.what != What::Frame));
        let how = match how_it_is(m, g, s, gate) { Stands::Idle => "", Stands::Waits => "somebody is at the gate", Stands::Works => "it is at work", Stands::Held => "it is held", Stands::Struck => "it has been stopped", Stands::Stuck => "it has stuck", Stands::Dark => "there is no current" };
        Some((format!("the desk of {}", make.name), how.into()))
    }
    /// Which station that is, and whether one stands near enough to its desk to have a hand on it. Err: why one has not.
    pub(in crate::life) fn at_a_desk(&mut self, l: Place, st: &str) -> Result<St, String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find(st).filter(|s| station::by_id(g.posts[*s as usize].make).is_some()) else { return Err("Nothing stands here that has a desk.".into()) };
        let house = self.soc.works.mills.at(l).map_or(0, |m| m.house);
        let desk = self.soc.room_of(l, s).zip(layout(house).machines.get(s as usize)).map(|(r, q)| Vec3::from((r * q.at.inverse()).transform_point3(q.desk())));
        // (whoever stands at the master desk stands at all of them)
        if !self.creative && desk.is_some_and(|d| (d - self.you.pos).length() > REACH) && !self.is_at_the_master_desk(l) { return Err("One would have to stand at it.".into()); }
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
        m.works.flow.posts[s as usize].not_before = if on { now + HAS_HOLD } else { now };
        // (they have seen who has stepped up to it; and whoever comes while one stands there sees it as well)
        if on { if let Some(who) = self.whoever_is_first(l, s) { self.speaks_at_the_desk(l, s, who, "desk"); } }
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
        if let Some(r) = self.asks_him_instead(l, s, about) { return r; }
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
        // (how much at once, if it has been said at the master desk)
        if let Some(v) = self.soc.works.mills.desks.much { o.much = Some(v); }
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
        self.from_up_there(l, s, Does::Set, &format!("SET GOING, {}", n.name.to_uppercase()));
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
        self.from_up_there(l, s, if on { Does::Hold } else { Does::Go }, if on { "HELD" } else { "GOES ON" });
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
        self.from_up_there(l, s, if down { Does::Hold } else { Does::Go }, if down { "THE WHOLE STOREY STANDS" } else { "THE STOREY GOES ON" });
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
                self.from_up_there(l, s, Does::Go, "TURNED BACK, IT HAD STUCK");
                let iron = how == "bar";
                self.events.push(Event::Sound { name: if iron { "crunch" } else { "servo" }, at: d.eye, loud: 1.0 });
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

/// Is there a lever for it in this house? (What is taken off anybody in the careful bay is gone by the belt at once: there is nothing there to put them together out of. That is done at the bench, two
/// floors down. A likeness is poured into the book, where there is one. And what can happen to a head in any machine that runs on one is done to the copyist's own by hand, and not from her desk.)
pub(super) fn has_a_lever(g: &Graph, make: &str, option: &str) -> bool {
    match (make, option) {
        ("undoer", "remake") => false,
        ("ladle", "likeness") => g.find("book").is_some(),
        ("copyist", o) => !station::throat::SHARED.iter().any(|c| c.id == o),
        _ => true,
    }
}

// ------------------------------------------------------------------------------------------ for whoever goes from desk to desk with a list, and tries every lever there is

/// What could stand at a gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// somebody; who has neither arms nor legs any more; who has one arm less; who is over two metres
    Whole, Bare, OneArm, Big,
    /// only their head; and one that is off
    Head, HeadOff,
    /// an arm, a trunk, somebody who is half a metre each way
    Arm, Trunk, Cube,
    /// iron, by the hundredweight; and the same, white; and an empty frame on the wheel
    Iron, Hot, Frame,
    /// something that was in somebody's pocket
    Thing,
}
/// What there has to be at a station so that a lever of it is good for something: what it is; by which way it has come (`in`: to its gate; `kept`: it is there already); what it has been fetched for,
/// and under which letter.
type Needs = (Sort, &'static str, Errand, Letter);

/// All that has to come together for one of them. Nothing: the house does that when it has the time, and it is about nobody.
fn needs(post: &str, option: &str) -> Vec<Needs> {
    use {Errand as E, Letter as L, Sort::*};
    let (none, up) = ((E::None, L::None), (E::Owner, L::K));
    let one = |w: Sort, way: &'static str, (e, l): (E, L)| vec![(w, way, e, l)];
    let so = |n: usize, w: Sort, way: &'static str, (e, l): (E, L)| vec![(w, way, e, l); n];
    match (post.split('.').next().unwrap_or(post), option) {
        ("weigh", "back") => one(Whole, "receive.weigh", up),
        ("porter", _) => one(Whole, "weigh.porter", none),
        ("magpie", _) => one(Whole, "porter.magpie", none),
        ("rattle", _) => one(Whole, "magpie.rattle", none),
        ("locks", _) => one(Whole, "rattle.locks", none),
        ("broker", _) => so(4, Thing, "row.belt", none),
        ("receive", "back") => one(Whole, "hang.receive", up),
        ("receive", "floor") => one(Big, "weigh.receive", none),
        ("receive", _) => one(Whole, "weigh.receive", none),
        ("hang" | "strip", "down" | "return") => one(Whole, "in", up),
        ("hang", "basket") => vec![(Frame, "kept", E::None, L::None), (Bare, "receive.hang", E::None, L::None)],
        ("hang", _) => vec![(Frame, "kept", E::None, L::None), (Whole, "receive.hang", E::None, L::None)],
        ("gills", "polish") => one(Whole, "in", (E::Store, L::W)),
        ("strip" | "sorter" | "gills" | "interview" | "undoer" | "pull", _) => one(Whole, "in", none),
        ("header", "rejoin") => vec![(Trunk, "in", E::Rejoin, L::A), (Head, "cup.header", E::Rejoin, L::H)],
        ("header", _) => one(Whole, "in", (E::None, L::H)),
        ("drain" | "lamps", "fill") | ("unwind", "rewind") => one(Whole, "in", up),
        ("drain", "give") => so(2, Whole, "in", none),
        ("drain" | "lamps" | "unwind", _) => one(Whole, "in", none),
        ("quiet", "wake" | "tell") => one(HeadOff, "in", none),
        ("vault", "put") => one(Head, "in", none),
        ("vault", "fetch") => one(Head, "in", (E::Store, L::H)),
        ("vault", _) => so(8, Head, "kept", none),
        ("copyist", _) => one(Head, "in", (E::Copy, L::H)),
        ("graft", _) => one(Head, "in", (E::Graft, L::H)),
        ("headline" | "exam" | "wipe" | "quiet", _) => one(Head, "in", none),
        ("scullery", _) => one(Arm, "parts.wash", none),
        ("rebuild", "own" | "odd") => vec![(Head, "cup.rebuild", E::Rebuild, L::H), (Trunk, "pegs.rebuild", E::Rebuild, L::A), (Arm, "pegs.rebuild", E::Rebuild, L::A)],
        ("rebuild", "limb") => vec![(OneArm, "in", E::Rebuild, L::K), (Arm, "pegs.rebuild", E::Rebuild, L::A)],
        ("rebuild", _) => one(Whole, "in", (E::None, L::S)),
        ("hopper", "gulp") => one(Whole, "in", (E::Hopper, L::X)),
        ("hopper", "bolt") => so(6, Iron, "kept", none),
        ("hopper", "pick") => one(Arm, "kept", none),
        ("hopper", "cough") => so(6, Iron, "kept", none),
        ("hopper", "hold") => one(Whole, "kept", (E::Hopper, L::X)),
        ("jaws", "feed") => one(Iron, "hopper.jaws", none),
        ("jaws", "crack") => one(Big, "in", (E::Jaws, L::X)),
        ("jaws", _) => one(Whole, "in", (E::Jaws, L::X)),
        ("shredder", "load") => one(Iron, "hopper.shredder", none),
        ("shredder", _) => one(Whole, "in", (E::Shredder, L::X)),
        ("cuber", "bits") => so(5, Arm, "belt.cuber", none),
        ("cuber", "pair") => so(2, Whole, "in", (E::Cuber, L::C)),
        ("cuber", _) => one(Whole, "in", (E::Cuber, L::C)),
        ("mangle", "sheet") => one(Hot, "cast.mangle", none),
        ("mangle", "limbs") => so(3, Arm, "belt.mangle", none),
        ("mangle", _) => one(Whole, "in", (E::Mangle, L::C)),
        ("book", "bust") => vec![(Bare, "in", E::Book, L::X), (Hot, "ladle.book", E::None, L::None)],
        ("book", "likeness") => vec![(Whole, "in", E::Book, L::X), (Hot, "ladle.book", E::None, L::None)],
        ("book", _) => one(Hot, "ladle.book", none),
        ("stacker", "fetch") => one(Cube, "kept", (E::Store, L::C)),
        ("stacker", "yard") => one(Cube, "kept", (E::Yard, L::C)),
        ("stacker", "fire") => one(Cube, "kept", (E::Furnace, L::C)),
        ("stacker", _) => one(Cube, "cuber.stacker", none),
        ("magnet", "one" | "keep") => one(Cube, "kept", none),
        ("magnet", _) => so(2, Iron, "kept", none),
        ("furnace", "bell") => so(3, Iron, "magnet.furnace", none),
        ("furnace", "tap") => so(4, Hot, "kept", none),
        ("furnace", "door" | "turn") => one(Whole, "in", (E::Furnace, L::D)),
        ("ladle", "likeness") => vec![(Hot, "furnace.ladle", E::None, L::None), (Whole, "in.book", E::Book, L::X)],
        ("ladle", _) => one(Hot, "furnace.ladle", none),
        ("cast", _) => one(Hot, "ladle.cast", none),
        ("forge", "egg") => one(Head, "drop.forge", (E::Forge, L::H)),
        ("forge", "hoop") => one(Cube, "stacker.forge", (E::Forge, L::C)),
        ("forge", "true") => one(Arm, "pegs.forge", (E::Forge, L::A)),
        ("forge", _) => one(Hot, "cast.forge", none),
        _ => vec![],
    }
}

impl Stage {
    /// Somebody, or something, such as a lever is meant for stands at the gate of its station from now on: made for it, with a number, a page and a docket as they would have by the time they came
    /// there, on the way by which they would have come. The house does nothing there by itself for a minute. For whoever tries the levers one after the other (`drill_desks.gd`, `counters.rs`); nobody
    /// comes into a town by it who is not in the works. `option`: the word of the lever. Who it is; nought: it is nobody. Err: why there is nobody.
    pub fn stands_at_the_gate(&mut self, l: Place, st: &str, option: &str) -> Result<Id, String> {
        let Some(g) = self.soc.plan_at(l) else { return Err("There is no works here.".into()) };
        let Some(s) = g.find(st) else { return Err("Nothing stands here that has a desk.".into()) };
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        m.works.flow.posts[s as usize].not_before = m.works.flow.now + 60_000;
        // (and one of them is that something gets between its teeth)
        if option == "stuck" { if m.works.flow.posts[s as usize].run.is_none() { return Err("There is nothing in it.".into()); } m.works.flow.posts[s as usize].stuck = true; return Ok(0); }
        if m.works.flow.posts[s as usize].run.is_some() { m.works.flow.posts[s as usize].stuck = false; m.works.flow.cut_short(s); return Err("It is at something, and lets go of it.".into()); }
        if self.soc.could_begin(l, &g, s).iter().any(|o| o.option == option) { return Ok(self.whoever_is_first(l, s).unwrap_or(0)); }
        let v = needs(st, option);
        if v.is_empty() { return Err("It does that by itself, when it has the time.".into()); }
        // (and what is in the belly already has been tapped)
        if st == "furnace" && option != "tap" {
            let bath: Vec<Tok> = self.soc.works.mills.at(l).map_or(vec![], |m| m.works.flow.kept(s).map(|k| k.1.id).collect());
            for t in bath { self.soc.stands_aside(l, &g, t); }
        }
        let first = self.soc.brings_to_it(l, &g, s, option, &v);
        // (whatever lies where its work would go has to go first)
        if !self.soc.could_begin(l, &g, s).iter().any(|o| o.option == option) {
            let lies: Vec<Tok> = self.soc.works.mills.at(l).map_or(vec![], |m| g.ways_out(s).flat_map(|w| m.works.flow.lanes[w as usize].q.iter().map(|q| q.0)).collect());
            for t in lies { self.soc.stands_aside(l, &g, t); }
        }
        if self.soc.could_begin(l, &g, s).iter().any(|o| o.option == option) { Ok(first) } else { Err(format!("Not even with {}.", v.iter().map(|n| format!("{:?}", n.0).to_lowercase()).collect::<Vec<_>>().join(" and "))) }
    }
}
impl Society {
    /// They are there: whoever stood in their way goes round once more.
    fn brings_to_it(&mut self, l: Place, g: &Graph, s: St, option: &str, v: &[Needs]) -> Id {
        for w in g.ways_in(s).collect::<Vec<_>>() { while let Some(t) = self.works.mills.at(l).and_then(|m| m.works.flow.first(g, w)) { self.stands_aside(l, g, t); } }
        self.works.mills.next_order += 1;
        let (order, now) = (self.works.mills.next_order, self.clock.t);
        let (mut who, mut behind, mut bag) = (0, vec![], 0);
        for (k, (what, way, errand, letter)) in v.iter().enumerate() {
            if *what == Sort::Frame {
                // (there is one there as a rule)
                if let Some(m) = self.works.mills.at_mut(l).filter(|m| !m.works.flow.kept(s).any(|k| k.1.c.docket.what == What::Frame)) {
                    let t = m.works.flow.add(Where::Floor, None, Cargo { docket: Docket { what: What::Frame, ..Docket::default() }, ..Cargo::default() });
                    m.works.keep(s, t, None);
                }
                continue;
            }
            let Some(it) = self.is_made_for_it(l, *what, option, (order as u64) << 8 | k as u64, bloom_mill::works::ROW.contains(&g.posts[s as usize].id)) else { continue };
            let Some(way) = (match *way { "kept" => Some(None), "in" => g.find_way(&format!("in.{}", g.posts[s as usize].id)).map(Some), w => g.find_way(w).map(Some) }) else { continue };
            let soul = Cargo { docket: Docket::default(), it: it.clone() }.who().unwrap_or(0);
            let mut d = Docket { what: if *what == Sort::Cube { What::Cube } else { What::default() }, letter: *letter, errand: *errand, begun: true, ..Docket::default() };
            if matches!(errand, Errand::Rebuild | Errand::Rejoin | Errand::Copy | Errand::Graft) { d.order = order; }
            if matches!(option, "one" | "back" | "works" | "out" | "two") && matches!(g.posts[s as usize].make, "undoer" | "wipe" | "graft") || g.posts[s as usize].id == "copyist" { d.how = option.into(); }
            self.reads_the_scales(&it, &mut d);
            d.framed = way.is_some_and(|w| g.ways[w as usize].kind == bloom_mill::flow::Kind::Rail || g.ways[w as usize].id == "in.furnace") && matches!(d.what, What::Body | What::Trunk);
            d.lot = if soul != 0 { self.opens_a_page(l, soul, 0, "stands there to be tried", 0.0) } else { self.works.mills.next_lot += 1; self.works.mills.next_lot };
            // (and what lies on that belt was all in the same bag)
            if let It::Ware(super::Ware::Goods(v)) = &it {
                if bag == 0 { bag = d.lot; } else { d.lot = bag; }
                (d.goes, d.grams) = (self.is_bound_for(l, d.lot, &d, &v[0]), (v[0].mass() * 1000.0) as u32);
            }
            // (of whoever is to have back what was theirs it is their own)
            if option == "own" && k > 0 { if let Some(m) = self.works.mills.at(l) { d.lot = m.page_of(who).map_or(d.lot, |t| t.no); } }
            let Some(m) = self.works.mills.at_mut(l) else { return who };
            (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
            if d.framed { as_if_sent(m, g.posts[s as usize].id, &mut d); }
            let lot = d.lot;
            let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
            match way {
                Some(w) => {
                    // (one behind the other, as far apart as they hang)
                    let n = behind.iter().filter(|x| **x == w).count() as u32;
                    behind.push(w);
                    let q = &g.ways[w as usize];
                    m.works.flow.put_at(t, w, q.um.saturating_sub(q.pitch * n));
                }
                // (whoever is meant is the first of all who are kept there)
                None => {
                    let at = k as u16;
                    let had = m.works.flow.kept(s).find(|x| x.0 == at).map(|x| x.1.id);
                    if let Some(o) = had { let n = m.works.flow.free_place(s); m.works.flow.tok_mut(o).at = Where::Kept(s, n); }
                    m.works.keep(s, t, Some(at));
                }
            }
            if soul != 0 {
                if let Some(p) = m.lots.iter_mut().rev().find(|p| p.who == soul) { p.no = lot; }
                m.inside_mut(soul, now);
                self.is_there_now(l, t);
                if who == 0 { who = soul; }
            }
            self.works.mills.next_lot = self.works.mills.next_lot.max(lot);
        }
        if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.nudge(s); }
        who
    }
    /// Whoever hangs before a gate goes round once more, a head is put on the wall, and whatever is nobody lies in the yard.
    fn stands_aside(&mut self, l: Place, g: &Graph, t: Tok) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let Some((framed, what)) = m.works.docket(t).map(|d| (d.framed || d.what == What::Frame, d.what)) else { return };
        let f = &m.works.flow;
        let way = framed.then(|| (0..g.ways.len() as Tr).find(|w| { let q = &g.ways[*w as usize]; q.main && q.kind == bloom_mill::flow::Kind::Rail && f.room(g, *w) && f.clear(g, *w) })).flatten();
        match way {
            Some(w) => { m.works.flow.put(t, w); m.works.flow.tok_mut(t).to = None; }
            None => if let Some(s) = super::great_house::named(g, match what { What::Frame => "hang", What::Head | What::Table | What::Work | What::Ware => "vault", _ => "yard" }) { m.works.keep(s, t, None); }
        }
        self.is_there_now(l, t);
    }
    /// One of that sort. Nobody has ever seen them before.
    fn is_made_for_it(&mut self, l: Place, what: Sort, option: &str, no: u64, way_of_the_row: bool) -> Option<It> {
        let iron = |hot: bool, kg: u32| Some(It::Load(Load { of: super::Bulk::Metal, grams: kg * 1000, lots: vec![], hot }));
        match what {
            Sort::Iron => return iron(false, 24),
            Sort::Hot => return iron(true, 100),
            Sort::Thing => { let v = super::belongings::what_people_have(no >> 8); return Some(It::Ware(super::Ware::Goods(vec![v[(no & 0xFF) as usize % v.len()].clone()]))); }
            Sort::Trunk | Sort::Arm => {
                let mut x = (0..12).map(|k| self.a_body_of_nobodys(l, no << 4 | k)).find(|x| x.on[0].is_some() && x.limb.grade >= 2)?;
                if what == Sort::Trunk { x.limb.grade = x.limb.grade.max(4); return Some(It::Part(x)); }
                return Some(It::Part(Lump::from(crate::droid::Limb { grade: if option == "true" { 2 } else { 4 }, ..x.on[0]? })));
            }
            _ => {}
        }
        let (at, culture) = (self.entry(l), self.land.towns.get(l.0 as usize)?.culture);
        let class = if what == Sort::Big { Class::Labor } else { [Class::Nandroid, Class::Basic, Class::Fembot][no as usize % 3] };
        // (the largest there is)
        let model = if what == Sort::Big { (0..crate::droid::book::anywhere(class) as u8).max_by(|a, b| crate::droid::book::model(class, *a).build.tall.total_cmp(&crate::droid::book::model(class, *b).build.tall)) } else { None };
        let id = self.make_android(&Draft { model, ..Draft::new(class, Role::None, l.0, culture) }, at);
        self.leave_post(id);
        let q = self.p_mut(id);
        q.home = Some(crate::life::person::Post { town: l.0, lot: l.1, spot: u16::MAX });
        let d = q.droid.as_deref_mut()?;
        (d.owner, d.firm, d.price) = (0, Some(l), None);
        let gone: &[Seat] = match what { Sort::Head | Sort::HeadOff => &[Seat::Torso], Sort::Bare => &Seat::LIMBS, Sort::OneArm => &[Seat::ArmL], _ => &[] };
        for x in gone { d.take(*x); }
        // (whoever stands before one of those who go through pockets has something in them)
        if way_of_the_row { for s in super::belongings::what_people_have(no) { let _ = self.people[id as usize].bag.add(s); } self.people[id as usize].coins += 11.0; }
        let q = self.p_mut(id);
        let d = q.droid.as_deref_mut()?;
        // (whoever is to be rinsed has been somewhere)
        for x in Seat::ALL { if let Some(x) = d.limb_mut(x) { x.soil = [7; 4]; } }
        q.refitted();
        if what == Sort::HeadOff { self.switch_android(id, false, 0); }
        if what == Sort::Cube { self.is_pressed(id, 0, crate::life::works::Leave::Dark, crate::droid::pressed::How::Cube, Vec3::ZERO, 0.4, no as u32, None); }
        self.drop_errand(id);
        Some(It::Soul(id))
    }
}
/// What would be written on somebody's docket by the time they are called to such a station: no bay takes anybody in who has no business there, and they would only be sent on.
fn as_if_sent(m: &Mill, post: &'static str, d: &mut Docket) {
    let (lot, clips, letter, errand) = (d.lot, d.clips, d.letter, d.errand);
    let before: &[&str] = match post { "strip" => &["weigh", "receive", "hang"], "sorter" => &["weigh", "receive", "hang", "strip"], _ => &["weigh", "receive", "hang", "strip", "sorter"] };
    let letters: &[Letter] = if matches!(post, "strip" | "sorter") { &[Letter::None] } else if letter != Letter::None { &[letter] } else { &[Letter::A, Letter::H, Letter::B, Letter::C] };
    for done in [&[][..], &["interview"], &["interview", "undoer"], &["interview", "header"], &["interview", "header", "undoer", "pull"], &["interview", "header", "drain"], &["interview", "header", "drain", "lamps"], &["interview", "gills", "header", "drain", "lamps", "undoer"]] {
        if done.contains(&post.split('.').next().unwrap_or(post)) { continue; }
        for x in letters {
            for k in 0..24 {
                (d.lot, d.clips, d.letter) = (lot + k, clips, *x);
                for c in before.iter().chain(done) { d.clip(c); }
                if errand != Errand::None || m.works.next_for(d).contains(&post) { return; }
            }
        }
    }
}
