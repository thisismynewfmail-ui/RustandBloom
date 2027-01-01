//! What a thing that runs on a head is about.
//!
//! Whoever has become a head has been given one limb back, the one that the work wants: the till has a hand, the lamp a neck, the post on the corner a
//! finger. This is the one door by which any of them is asked to do something with it (`Stage::asks`), and it is the same for everybody: for the
//! player, for a customer with a coin, for somebody who has lost their way, and for whoever is in there and has thought of it by themselves.
//!
//! What it costs, who remembers it and what it was to them to be of use is settled there and then. But a sentence is said, a lamp is lit and a card
//! comes out at the second at which the limb has done it, and there is nothing for whoever has walked off meanwhile. (`After`)
//!
//! The stage and whoever draws it write the same score out of the same numbers ([`Doing`]); the stage only listens to it for what it does to people.
//! Nothing here is ever written down. Where somebody is, is settled at once (`berth.rs`), and a world that is opened again finds its tills and
//! lamps at rest.

use super::berth::Bear;
use super::item::{self, Stack, COIN};
use super::live::*;
use super::person::{Deed, Id, Memory, Role, PLAYER};
use super::plaint::Cue;
use super::society::Society;
use super::stage::*;
use super::tidings::Tone;
use super::tumble::Fall;
use crate::anim::clip::Act;
use crate::anim::laid;
use crate::civ::arch::{Cat, ARCHES};
use crate::droid::Berth;
use crate::rng::{hash, hash01, Rng};
use crate::world::berths::{self, Trade};
use crate::world::props::{p, Prop};
use bloom_mill::body::{Body, Part, J, NJ};
use bloom_mill::rig::Rig;
use bloom_mill::score::{self, Score, Voice as Mouth, What};
use bloom_mill::station::{self, head_bell, Job, Make, Mind, Now, Spec};
use glam::{Affine3A, Quat, Vec3};
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock};

type Place = (u16, u16);

/// How far off somebody may have gone, and still be there for what they have asked for, metres.
const EARSHOT: f32 = 6.0;
/// And how far whoever is taking a head out may step back without tearing it off.
const ARM: f32 = 1.6;
/// For how many seconds somebody who has come forward on a rack stands there, when nobody comes back for them.
const LEFT: f32 = 90.0;

// ---------------------------------------------------------------------------------------- what is told to whoever draws it

/// One of them at work.
#[derive(Clone, Copy, Debug)]
pub struct Doing {
    /// the piece of furniture, by the number it goes by; and what sort it is
    pub prop: u32,
    pub kind: u16,
    /// which machine has been grown on to it, and which one of that make
    pub make: &'static str,
    pub spec: Spec,
    /// what it does (`Choice::id`), and in which of its places
    pub what: &'static str,
    pub place: u8,
    /// whose head that is; 0: nobody is in it
    pub head: Id,
    /// who has asked for it; 0: nobody
    pub by: Id,
    /// seconds into it, how fast it goes, and how long it takes
    pub t: f32,
    pub rate: f32,
    pub long: f32,
    /// how many things it has done before this one since the world was opened
    pub turn: u32,
    /// all else that a score is written from
    pub job: Job,
}
impl Doing {
    /// The same score as anybody else would write.
    pub fn score(&self, make: &Make, rig: &Rig) -> Option<Score> {
        let option = make.option(self.what)?;
        Some((make.score)(rig, &self.spec, &Job { option, ..self.job }))
    }
}
/// Somebody who is in one of the places of such a thing, and how they feel.
#[derive(Clone, Copy, Debug)]
pub struct Seated {
    pub prop: u32,
    pub place: u8,
    pub id: Id,
    pub mind: Mind,
}

/// How whoever that is feels, as the thing they are in is told it: as much as anybody could see in their face, and how far they have given up talking.
pub fn mind_of(q: &Puppet, mute: f32, size: Vec3) -> Mind {
    let m = &q.mood;
    let glad = m.joy + 0.6 * m.love + 0.35 * m.pride - 0.7 * m.sadness - 0.8 * m.grief - 0.4 * m.shame - 0.35 * m.fear;
    Mind {
        there: !q.signs.dead,
        on: !q.signs.dead && q.make.is_none_or(|k| k.on && k.boot <= 0.0),
        glad: glad.clamp(-1.0, 1.0),
        fear: m.fear.max(q.signs.dread).min(1.0),
        cross: (m.anger + 0.3 * m.disgust).min(1.0),
        mute,
        pain: m.pain.max(q.shock).min(1.0),
        talk: q.talk,
        size,
        class: q.make.map_or(0, |k| k.class as u8),
        gaze: None,
        ..Default::default()
    }
}

/// A make as the stage has it: what it can do, and where its joints are. It is put together once, and never changes.
struct Known {
    make: &'static Make,
    spec: Spec,
    rig: Rig,
}
fn known(make: &str, spec: Spec) -> Option<Arc<Known>> {
    type All = FxHashMap<(&'static str, u8, u8), Arc<Known>>;
    static ALL: OnceLock<Mutex<All>> = OnceLock::new();
    let make = station::by_id(make)?;
    let mut v = ALL.get_or_init(Default::default).lock();
    Some(v.entry((make.id, spec.variant, spec.house)).or_insert_with(|| Arc::new(Known { make, spec, rig: make.bones(&spec) })).clone())
}

/// How long each of these takes as a rule, and at which second it has done what it is there for. (Every score is a little longer or shorter than that,
/// and says so itself. This is for one that does not, and for what is still to be built.)
#[rustfmt::skip]
pub(super) const TIMES: &[(&str, &[(&str, f32, f32)])] = &[
    ("", &[("in", 4.4, 3.8), ("out", 5.2, 4.4), ("torn", 0.8, 0.1), ("dark", 1.8, 0.3), ("wake", 2.6, 2.2), ("mend", 9.0, 7.0), ("wiped", 7.0, 5.0)]),
    ("rack", &[("in", 3.6, 3.0), ("out", 4.6, 3.8), ("read", 4.4, 2.4), ("chosen", 3.4, 1.6), ("passed", 2.8, 1.0), ("price", 3.2, 2.0), ("sold", 3.6, 2.0), ("look", 2.6, 1.0)]),
    ("frame", &[("in", 4.4, 3.8), ("out", 5.0, 4.2), ("wake", 8.4, 5.2), ("again", 6.0, 4.4), ("test", 9.5, 7.0), ("study", 3.4, 1.8)]),
    ("terminal", &[("in", 5.2, 4.4), ("out", 6.0, 5.0), ("sum", 3.0, 2.1), ("way", 3.2, 2.3), ("staff", 3.4, 2.4), ("find", 4.6, 3.4), ("none", 3.4, 2.6), ("print", 4.0, 3.2), ("file", 14.0, 9.0), ("empty", 1.8, 0.9)]),
    ("lamp", &[("in", 5.4, 4.6), ("out", 6.2, 5.2), ("lit", 2.8, 1.7), (DAWN, 2.6, 0.9), ("pull", 1.4, 0.5), ("after", 7.0, 1.6), ("keys", 4.5, 1.8), ("warn", 1.6, 0.3), ("thief", 7.5, 6.6)]),
    ("post", &[("in", 4.2, 3.6), ("out", 4.8, 4.0), ("way", 5.8, 3.4), ("hour", 2.8, 1.2), ("map", 3.6, 1.0), ("lost", 3.6, 2.4), ("twice", 2.4, 0.8), ("always", 2.6, 1.4), ("empty", 1.8, 0.8)]),
    ("signal", &[("in", 5.6, 4.8), ("out", 6.2, 5.2), ("stop", 2.4, 0.5), ("go", 2.6, 0.6), ("hold", 4.5, 0.5), ("slow", 6.0, 0.8), ("hit", 20.0, 0.1), ("pull", 1.6, 0.6), ("empty", 1.8, 0.8)]),
    ("bell", &[("in", 4.8, 4.2), ("out", 5.6, 4.8), ("look", 3.2, 1.4), ("close", 5.0, 2.0), ("tap", 1.6, 0.1), ("dust", 6.5, 4.6), ("guest", 8.0, 3.0), ("witness", 3.0, 1.4), ("wind", 4.0, 3.4), ("empty", 2.0, 0.9)]),
    ("till", &[("in", 4.4, 3.8), ("out", 5.6, 4.8), ("price", 2.6, 1.5), ("naught", 2.2, 1.0), ("sale", 4.8, 2.6), ("short", 4.2, 2.4), ("refuse", 3.4, 1.2), ("thief", 3.2, 0.3), ("count", 8.5, 7.0), ("empty", 1.8, 0.9)]),
    ("niche", &[("in", 3.8, 3.2), ("out", 4.6, 3.8), ("answer", 3.4, 2.0), ("nobody", 3.8, 2.8), ("refuse", 3.0, 1.4), ("lie", 4.0, 2.6), ("friend", 2.4, 0.9), ("night", 3.0, 1.6), ("empty", 2.0, 0.8)]),
    ("fortune", &[("in", 4.4, 3.8), ("out", 5.0, 4.2), ("tell", 6.6, 4.4), ("ninth", 9.0, 7.0), ("broke", 2.4, 1.0), ("stuck", 3.4, 2.6), ("small", 4.6, 3.0), ("empty", 2.0, 0.9)]),
    ("heap", &[("in", 2.6, 2.0), ("out", 4.2, 3.2), ("thrown", 2.6, 2.0), ("look", 4.4, 2.0), ("settle", 1.6, 0.5)]),
];
fn nominal(make: &str, what: &str) -> (f32, f32) {
    let of = |m: &str| TIMES.iter().find(|t| t.0 == m).and_then(|t| t.1.iter().find(|o| o.0 == what)).map(|o| (o.1, o.2));
    of(make).or_else(|| of("")).unwrap_or((2.0, 1.0))
}
/// What a lamp does in the morning. (`out` is what happens to whoever is taken out.)
pub(super) const DAWN: &str = "dawn";
/// These do not wait until it has done with whatever it is about.
const AT_ONCE: [&str; 13] = ["in", "out", "torn", "dark", "wake", "thief", "hit", "warn", "stop", "go", "hold", "tap", "thrown"];
/// And these are all that there is for somebody who is not grown: nothing in them touches anybody, and nobody is hurt by them.
const HARMLESS: [(&str, &str); 11] = [("rack", "look"), ("post", "hour"), ("post", "map"), ("post", "always"), ("post", "way"), ("post", "twice"), ("bell", "look"), ("bell", "tap"), ("fortune", "broke"), ("fortune", "small"), ("niche", "answer")];

/// What is on the buttons when one speaks to somebody who is in such a thing: which of all that it can do one can have it do. (The rest comes about by itself: one pays when one has bought
/// something, a lamp is lit when it gets dark, and nobody has to ask to be stolen from.)
const BUTTONS: [(&str, &[&str]); 11] = [
    ("rack", &["chosen", "passed", "look", "price", "read"]),
    ("frame", &["study", "test", "again"]),
    ("terminal", &["sum", "way", "staff", "find", "print", "file"]),
    ("lamp", &["pull", "keys", "after"]),
    ("post", &["way", "hour", "always"]),
    ("signal", &["slow", "pull"]),
    ("bell", &["look", "close", "tap", "wind", "guest", "dust"]),
    ("till", &["price", "count"]),
    ("niche", &["answer"]),
    ("fortune", &["tell"]),
    ("heap", &["look"]),
];
/// And what anybody can do for any of them.
const SEEN_TO: [&str; 2] = ["wiped", "mend"];
/// For these one has to have a say in it: whoever has the papers, lives under that roof, or works there.
const THEIRS: [(&str, &str); 7] = [("rack", "price"), ("rack", "read"), ("frame", "test"), ("frame", "again"), ("terminal", "file"), ("till", "count"), ("bell", "guest")];

// ---------------------------------------------------------------------------------------- what comes of it

/// What comes of it, when the limb has done it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum After {
    /// whoever is in it says so to whoever has asked, so loud
    Says(String, f32),
    /// or says what one says then
    Cries(Cue, f32),
    /// one sees it for oneself: it stands on the drums, on the paper. (It is only told to the player. Everybody else has eyes)
    Reads(String),
    /// the lamp burns, or does not
    Light(f32),
    /// it is held out to them
    Gives(Box<Stack>),
    /// somebody inside has heard it, and comes to the door
    Knocks(Place, Vec3),
    /// a hand has come down on theirs
    Holds(f32),
}
/// What is wanted of it: all that `does` leaves out.
#[derive(Clone, Debug)]
pub(super) struct Wish {
    pub what: &'static str,
    pub place: u8,
    pub by: Id,
    /// whose head it is, if they are not to be found in it any more; 0: whoever is in that place
    pub head: Id,
    pub much: f32,
    pub kind: u8,
    /// a place in the world that it is about: the road, the door, where somebody stands
    pub at: Vec3,
    pub after: Vec<After>,
}
impl Wish {
    pub fn new(what: &'static str, place: u8, by: Id) -> Wish {
        Wish { what, place, by, head: 0, much: 0.0, kind: 0, at: Vec3::ZERO, after: vec![] }
    }
}

struct Under {
    doing: Doing,
    /// the room it stands in, in the world
    room: Affine3A,
    known: Option<(Arc<Known>, Score)>,
    /// the second that everybody waits for; and the one at which it has hold of somebody, if it ever has
    serves: f32,
    holds: f32,
    /// and the one at which whoever is taken out of it is in the hands of whoever has taken them
    gives: f32,
    after: Vec<After>,
    /// it has been settled what is said when it has done it: then the score need not find anything
    worded: bool,
    /// where whoever has asked for it stood then
    from: Vec3,
    /// whom it has taken away from where they sat, for as long as it lasts
    moved: Vec<Id>,
}
/// Those who come forward for somebody, one after another: whose turn it is, how far that has got, and for how many seconds it has been like that.
#[derive(Clone, Default)]
struct Before {
    whom: Vec<(u8, Id)>,
    turn: usize,
    how: Shown,
    t: f32,
}
#[derive(Clone, Copy, Default, PartialEq)]
enum Shown {
    /// they have been called, and are not there yet
    #[default]
    Comes,
    /// they stand there, and are looked at
    Stands,
    /// they have been sent back
    Goes,
}
/// Who has come forward on a rack: which place, for whom, and how long nobody has to come back for them.
#[derive(Clone, Copy)]
struct Forward {
    place: u8,
    by: Id,
    until: f32,
}
/// Somebody who stands before one of them: about what, how long that takes, and how far they have got with it. (A step has a clock of its own, `Live::t`; but whatever they are
/// startled by meanwhile puts that back, and nobody pays twice because a dog has barked.)
struct Standing {
    prop: u32,
    what: &'static str,
    t: f32,
    long: f32,
    /// when that was last looked at
    at: f32,
}
/// Everything that is going on in all of them: one thing at a time in each, and one more that waits.
#[derive(Default)]
pub struct Busy {
    now: Vec<Under>,
    next: Vec<(Prop, Wish)>,
    /// what somebody has thought of who was in the middle of something else: it begins at the next step
    soon: Vec<(u32, Vec3, Wish)>,
    uses: FxHashMap<u32, u32>,
    /// how often somebody has gone round what it has to say
    pub(super) rounds: FxHashMap<u32, usize>,
    /// which place of a rack has come forward, and has not been sent back; and who comes forward for somebody, in which order
    forward: FxHashMap<u32, Forward>,
    before: FxHashMap<Id, Before>,
    /// what has been paid for, by whom, and until when they have to go and get it
    paid: Vec<(Id, Id, f32)>,
    /// how often somebody in a waking frame has been begun again since the world was opened
    begun: FxHashMap<Id, u32>,
    /// what stood on the ticket under somebody's chin when it was last looked at; and whether they were on, and when that was
    tickets: FxHashMap<Id, f32>,
    burns: FxHashMap<Id, (bool, f32)>,
    /// whoever stands before one of them just now
    stands: FxHashMap<Id, Standing>,
    /// whoever has been told at the door that there is nobody in, or that they are not wanted
    turned: rustc_hash::FxHashSet<Id>,
    /// what somebody has asked of it last, how often, and when
    asked: FxHashMap<(u32, Id), (&'static str, u8, f32)>,
    /// when somebody next says something that nobody has asked them for
    spoke: FxHashMap<Id, f32>,
    /// whom somebody has tried to wake today, and which day that was
    woken: FxHashMap<Id, i64>,
    /// how far round a glass has turned to the door that somebody went out by, in degrees, and until when it stays like that; and the day on which one was last wound
    towards: FxHashMap<u32, (f32, f64)>,
    wound: FxHashMap<u32, i64>,
    /// when there is next something for somebody of the house to do at it, and what somebody has asked of it last: nobody has it do the same twice running
    due: FxHashMap<u32, f64>,
    lately: FxHashMap<u32, &'static str>,
    /// who has paid for what they have come for, or has done before going whatever one does before one goes: and when they had set out for that
    squared: FxHashMap<Id, f64>,
    /// how often each of them has been asked for each thing since the world was opened, and by whom: 0 nobody, 1 the player, 2 anybody else
    used: std::collections::BTreeMap<(&'static str, &'static str, u8), u32>,
    /// until when a lamp has looked after whoever that was, and when it is next looked round in all this
    minded: FxHashMap<(Id, Id), f32>,
    round: f32,
}

impl Stage {
    /// All that is being done just now by anything that runs on a head, for whoever draws it.
    pub fn doings(&self) -> Vec<Doing> {
        self.heads.busy.now.iter().map(|u| u.doing).collect()
    }
    /// How often all of them together have done each thing since the world was opened, as far as anybody was by: which make, what (`Choice::id`), and who asked for it (0 nobody: whoever is in there has thought of it, or it
    /// was due; 1 the player; 2 somebody else).
    pub fn used_so_far(&self) -> Vec<(&'static str, &'static str, u8, u32)> {
        self.heads.busy.used.iter().map(|(k, n)| (k.0, k.1, k.2, *n)).collect()
    }
    /// And everybody who is in one, with how they feel.
    pub fn seated_heads(&self) -> Vec<Seated> {
        self.live.iter().flatten().filter(|a| a.lay.is_some()).filter_map(|a| match self.soc.p(a.id).droid.as_ref()?.berth { Berth::Set(prop, place) => Some(Seated { prop, place, id: a.id, mind: self.how_they_feel(a) }), _ => None }).collect()
    }
    /// How each of these things stands, for whoever draws it: one number, and what it means is its own affair. A signal: 0 the road is anybody's, 1 those on
    /// foot may go, 2 they wait. A lamp: does it burn. A till: 0 it is open, a quarter if somebody before it has something in their hand, 1 the shop is shut. A terminal: 1 there is somebody at work round it. A box by the door: how many are in,
    /// and -1 if it has been told that there is nobody. A rack: 0, or which place has come forward (the first is 1). A waking frame: how often each of the three has been
    /// begun again, the first place in the ones, the second in the tens, the third in the hundreds. A glass: how far it has turned to a door, in degrees, or that it has run down.
    pub fn how_they_stand(&self) -> Vec<(u32, f32)> {
        let mut v: Vec<(u32, f32)> = vec![];
        for a in self.live.iter().flatten().filter(|a| a.lay.is_some()) {
            let q = self.soc.p(a.id);
            let (Some(Berth::Set(prop, _)), Some(kind)) = (q.droid.as_ref().map(|d| d.berth), q.perch.as_ref().and_then(|k| k.kind)) else { continue };
            if v.iter().any(|x| x.0 == prop) {
                continue;
            }
            let l = self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32);
            let open = || l.is_some_and(|l| self.soc.keeps_open(l, self.soc.clock.t));
            v.push((prop, match kind {
                p::HEAD_SIGNAL => match self.heads.signals.get(&prop) { Some(s) if s.rest => 0.0, Some(s) if s.cross => 1.0, Some(_) => 2.0, None => 0.0 },
                p::HEAD_TILL => if !open() { 1.0 } else if self.near(a.pos, 2.1).any(|s| if s.id == PLAYER { self.stack_in_hand().is_some() } else { self.get(s.id).is_some_and(|b| b.hold.iter().any(|h| *h != 0)) }) { 0.25 } else { 0.0 },
                p::HEAD_CRADLE => (open() && l.is_some_and(|l| self.soc.lots.get(&l).is_some_and(|f| f.staff.iter().any(|i| self.at.contains_key(i))))) as u8 as f32,
                p::DOOR_NICHE => if self.soc.told_to_lie(a.id).is_some() { -1.0 } else { l.or_else(|| q.home.map(|h| (h.town, h.lot))).map_or(0.0, |l| self.soc.present(l).filter(|i| !self.soc.p(*i).prone() && *i != PLAYER).take(4).count() as f32) },
                p::HEAD_SHELF => self.heads.busy.forward.get(&prop).map_or(0.0, |f| f.place as f32 + 1.0),
                p::HEAD_BELL => self.how_the_glass_stands(prop),
                p::WAKING_FRAME => self.whoever_is_in(prop).iter().map(|v| 10u32.pow(v.0.min(2) as u32) * self.heads.busy.begun.get(&v.1).copied().unwrap_or(0).min(9)).sum::<u32>() as f32,
                _ => continue,
            }));
        }
        v
    }
    /// How a glass stands ([`bloom_mill::station::head_bell`]): it has been wound within two days, or it has run down; and for an hour after it has seen something it is turned to the door.
    fn how_the_glass_stands(&self, prop: u32) -> f32 {
        let day = (self.soc.clock.t / crate::time::DAY).floor() as i64;
        // (of those that nobody has wound since the world was opened every fourth stands still)
        if self.heads.busy.wound.get(&prop).map_or(prop % 4 == 3, |d| day - d >= 2) { return head_bell::RUN_DOWN }
        self.heads.busy.towards.get(&prop).filter(|t| self.soc.clock.t < t.1).map_or(0.0, |t| t.0)
    }
    /// Something that a glass was about is over: it stays as it has turned, or it goes again.
    fn the_glass_has(&mut self, d: &Doing) {
        match d.what {
            "witness" if d.job.kind != head_bell::stood(head_bell::RUN_DOWN) => { self.heads.busy.towards.insert(d.prop, (head_bell::bearing(d.job.at), self.soc.clock.t + crate::time::HOUR)); }
            "wind" => { self.heads.busy.wound.insert(d.prop, (self.soc.clock.t / crate::time::DAY).floor() as i64); }
            "in" | "out" | "torn" => { self.heads.busy.towards.remove(&d.prop); }
            _ => {}
        }
    }
    fn how_they_feel(&self, a: &Live) -> Mind {
        let mute = self.soc.p(a.id).perch.as_ref().map_or(0.0, |k| k.mute);
        // (and what stands on the ticket under them, if there is one)
        let racked = self.soc.p(a.id).perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_SHELF));
        let tag = self.heads.busy.tickets.get(&a.id).copied().unwrap_or_else(|| if racked { self.soc.on_their_ticket(a.id) } else { 0.0 });
        Mind { tag, ..mind_of(&self.puppet(a), mute, a.lay.as_ref().map_or(berths::HEAD, |l| l.size)) }
    }
    /// What it is about just now.
    pub(super) fn is_about(&self, prop: u32) -> Option<&Doing> {
        self.heads.busy.now.iter().find(|u| u.doing.prop == prop).map(|u| &u.doing)
    }
    /// Is it about that, or going to be?
    pub(super) fn is_to(&self, prop: u32, what: &str) -> bool {
        self.is_about(prop).is_some_and(|d| d.what == what) || self.heads.busy.next.iter().any(|n| n.0.id == prop && n.1.what == what)
    }
    /// Somebody is being taken out of such a thing, and it has not let go of them yet: for how many seconds more.
    pub fn still_in(&self, id: Id) -> Option<f32> {
        let b = &self.heads.busy;
        // (it may have something else to do first: whoever has been paid for is punched before they are let go of)
        let waits = b.next.iter().find(|n| n.1.head == id && n.1.what == "out").map(|n| {
            let first = b.now.iter().find(|u| u.doing.prop == n.0.id).map_or(0.0, |u| (u.doing.long - u.doing.t).max(0.0));
            first + nominal(berths::make_of(n.0.kind).unwrap_or(""), "out").1
        });
        waits.or_else(|| b.now.iter().find(|u| u.doing.head == id && matches!(u.doing.what, "out" | "thief")).map(|u| (u.gives - u.doing.t).max(0.0)).filter(|s| *s > 0.0))
    }

    /// Somebody is being shut into one of these, or let out of it: what there is to say about that they say when it has come to that (`After::Cries`), and not as soon as anybody has hold of them.
    pub(super) fn has_still_to_say(&self, id: Id) -> bool {
        let moved = |what: &str| matches!(what, "in" | "thrown" | "out" | "torn" | "thief");
        let b = &self.heads.busy;
        b.now.iter().any(|u| u.doing.head == id && u.worded && moved(u.doing.what) && u.doing.t <= u.serves) || b.next.iter().any(|n| n.1.head == id && moved(n.1.what))
    }

    /// They have been switched on in there, and the machine has not done with waking them yet: nobody says thank you before their eyes are open.
    pub(super) fn is_still_coming_round(&self, id: Id) -> bool {
        self.heads.busy.now.iter().any(|u| u.doing.head == id && u.doing.what == "wake" && u.doing.t < u.serves)
    }

    /// The lead that a voice comes through has been drawn, and what is left of it is only what they have in themselves.
    pub fn speaks_thinly(&self, id: Id) -> bool {
        self.heads.busy.now.iter().any(|u| u.doing.head == id && matches!(u.doing.what, "out" | "torn" | "thief") && u.doing.t > u.doing.long.min(1.6) * if u.doing.what == "out" { 1.0 } else { 0.0 })
    }

    /// It does that now, or as soon as it has done with what it is about; whoever comes third is thought of instead of whoever came second. How many
    /// seconds that will take, from now on.
    pub(super) fn does(&mut self, q: &Prop, place: u8, what: &'static str, by: Id, much: f32, at: Vec3) -> f32 {
        self.does_so(q, Wish { much, at, ..Wish::new(what, place, by) })
    }
    pub(super) fn does_so(&mut self, q: &Prop, w: Wish) -> f32 {
        let Some(make) = berths::make_of(q.kind) else { return 0.0 };
        let now = self.heads.busy.now.iter().position(|u| u.doing.prop == q.id);
        if let Some(i) = now.filter(|_| !AT_ONCE.contains(&w.what)) {
            let d = &self.heads.busy.now[i].doing;
            let left = (d.long - d.t).max(0.0) + nominal(make, w.what).0;
            self.heads.busy.next.retain(|n| n.0.id != q.id);
            self.heads.busy.next.push((q.clone(), w));
            return left;
        }
        if let Some(i) = now {
            // (what it was about is over, and nobody gets anything of that any more. But whoever has only just been put in is put in)
            let u = self.heads.busy.now.swap_remove(i);
            self.sits_again(&u.moved);
            if matches!(w.what, "in" | "out" | "torn" | "dark" | "thief") {
                self.heads.busy.next.retain(|n| n.0.id != q.id);
            }
        }
        self.begins_with(q, make, w)
    }
    fn begins_with(&mut self, q: &Prop, make: &'static str, w: Wish) -> f32 {
        if let Some(f) = self.heads.busy.forward.get(&q.id).copied().filter(|f| w.what == "chosen" && f.place != w.place) {
            // (one after the other: whoever stands there goes in again first)
            self.heads.busy.next.retain(|n| n.0.id != q.id);
            self.heads.busy.next.push((q.clone(), w));
            return self.begins_with(q, make, Wish::new("passed", f.place, f.by)) + nominal(make, "chosen").0;
        }
        let head = if w.head != 0 { w.head } else { self.whoever_is_in(q.id).into_iter().find(|v| v.0 == w.place).map_or(0, |v| v.1) };
        let turn = { let n = self.heads.busy.uses.entry(q.id).or_insert(0); *n += 1; *n };
        *self.heads.busy.used.entry((make, w.what, w.by.min(2) as u8)).or_insert(0) += 1;
        if w.by > PLAYER { self.heads.busy.lately.insert(q.id, w.what); }
        let room = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into());
        let spec = berths::spec_of(q);
        let mind = self.get(head).map(|a| self.how_they_feel(a)).unwrap_or_default();
        let from = if w.by == 0 { q.pos.into() } else { self.shade(w.by).map_or_else(|| self.stands_at(w.by), |s| s.pos) };
        let (cruel, fight) = self.goes_about_it(w.by, head);
        let job = Job {
            option: 0,
            seed: hash(self.soc.seed, &[q.id as i64, turn as i64, head as i64, (self.soc.clock.t * 10.0) as i64]),
            has: Part::Head.bit(),
            tall: 1.65,
            grade: if head == 0 { 3 } else { self.soc.p(head).droid.as_ref().map_or(3, |d| d.head.grade.clamp(1, 5)) },
            awake: mind.awake(),
            cruel,
            fight,
            much: w.much,
            place: w.place,
            at: room.inverse().transform_point3(if w.at == Vec3::ZERO { if w.by == 0 { room.transform_point3(Vec3::new(0.0, 1.5, -2.0)) } else { from + Vec3::Y * 1.5 } } else { w.at }),
            mind,
            // (on a rack it makes a difference whether that place stands forward already)
            kind: if make == "bell" { head_bell::stood(self.how_the_glass_stands(q.id)) } else if make == "rack" { self.stands_forward(q.id, w.place) as u8 } else { w.kind },
            ..Default::default()
        };
        let (long, serves) = nominal(make, w.what);
        let mut d = Doing { prop: q.id, kind: q.kind, make, spec, what: w.what, place: w.place, head, by: w.by, t: 0.0, rate: 1.0, long, turn, job };
        let mut k = known(make, spec).and_then(|k| d.score(k.make, &k.rig).map(|s| (k, s)));
        let (mut at, mut holds, mut gives) = (serves, serves, serves);
        if let Some((k, s)) = &mut k {
            d.job.option = k.make.option(w.what).unwrap_or(0);
            // (it knows best when it has done it. One that says nothing of that has done it when such a thing is done as a rule)
            let says = |f: fn(&What) -> bool| s.cues.iter().find(|c| f(&c.what)).map(|c| c.t);
            at = says(|c| matches!(c, What::Deed(score::Deed::Serve(0)))).or_else(|| says(|c| matches!(c, What::Deed(score::Deed::Serve(_) | score::Deed::Quiet | score::Deed::Wake)))).unwrap_or(serves * (s.long / long.max(0.1)).clamp(0.5, 3.0));
            // (whoever is being taken out has hold of nobody, unless it says so)
            holds = says(|c| matches!(c, What::Deed(score::Deed::Serve(1)))).unwrap_or(if w.what == "out" { f32::MAX } else { at });
            gives = s.carried_until(w.place as usize).max(at);
            d.long = s.long;
        }
        let long = d.long;
        let worded = w.after.iter().any(|a| matches!(a, After::Says(..) | After::Cries(..)));
        self.heads.busy.now.push(Under { doing: d, room, known: k, serves: at.min(long), holds: if holds == f32::MAX { holds } else { holds.min(long) }, gives: gives.min(long), after: w.after, worded, from, moved: vec![] });
        long
    }
    /// How whoever does it goes about it, and how whoever it is done to takes that: 0 .. 1 each.
    fn goes_about_it(&self, by: Id, head: Id) -> (f32, f32) {
        if by == 0 || by == PLAYER && head == 0 {
            return (0.25, 0.2);
        }
        let t = self.soc.p(by).nature();
        let cruel = if by == PLAYER { 0.3 } else { (0.35 + 0.28 * t.temper.aggro - 0.30 * t.temper.empathy).clamp(0.0, 1.0) };
        let fight = if head == 0 { 0.0 } else { let q = self.soc.p(head); q.tie(by).map_or(0.35 + 0.3 * q.mood.fear, |t| (0.3 + t.fear - 0.8 * t.trust - 0.2 * t.like).clamp(0.0, 1.0)) };
        (cruel, fight)
    }

    /// For photographs, and for whoever goes through all that there is: the one that is nearest to a place does that now, whoever is to have asked for it, and whether anybody would.
    /// Which one that is, and how long it takes. (Somebody who is there goes up to it and asks for it as anybody would, and pays, if that is what it is.) `sale#1234`: that one, and not the nearest.
    pub fn has_it_do(&mut self, near: Vec3, by: Id, what: &str) -> Option<(u32, f32)> {
        let far = |q: &Prop| (Vec3::from(q.pos) - near).length();
        let (what, only) = what.split_once('#').map_or((what, None), |(a, b)| (a, b.parse::<u32>().ok()));
        let q = self.about(near, if only.is_some() { 32.0 } else { 16.0 }, 6.0, |q| berths::make_of(q.kind).is_some() && only.is_none_or(|i| q.id == i)).into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
        let make = berths::make_of(q.kind)?;
        let known = TIMES.iter().filter(|t| t.0 == make || t.0.is_empty()).flat_map(|t| t.1).find(|o| o.0 == what).map(|o| o.0);
        let what = known.or((what == "choose" && make == "rack").then_some("choose"))?;
        if by > PLAYER {
            let (to, at) = (self.before(&q), Vec3::from(q.pos));
            let step = if what == "sale" { Step::Pay { prop: q.id, at, price: 3.0 } } else { Step::Ask { prop: q.id, at, what, of: Vec3::ZERO } };
            let a = self.get_mut(by)?;
            a.halt();
            (a.act, a.tgt, a.t) = (Act::None, None, 0.0);
            a.plan.push_front(step);
            a.plan.push_front(Step::Go { to, ok: 0.5, pace: Pace::Walk });
            return Some((q.id, nominal(make, what).0 + 4.0));
        }
        let place = self.whoever_is_in(q.id).first().map_or(0, |v| v.0);
        let at = if by == 0 { near + Vec3::Y * 1.5 } else { self.shade(by).map_or(near, |s| s.eye) };
        Some((q.id, self.does_so(&q, Wish { much: 3.0, at, ..Wish::new(what, place, by) })))
    }

    // ------------------------------------------------------------------------------------ going on

    /// The same, from within whatever somebody is doing who is in it themselves: a moment later.
    pub(super) fn does_soon(&mut self, prop: u32, at: Vec3, w: Wish) {
        self.heads.busy.soon.push((prop, at, w));
    }
    /// So much later. What there is to come of it comes; and whoever has gone off with somebody whom it still had hold of has torn them out.
    pub(super) fn mind_doing(&mut self, dt: f32) {
        for (prop, at, w) in std::mem::take(&mut self.heads.busy.soon) {
            if let Some(q) = self.the_thing(prop, at) { self.does_so(&q, w); }
        }
        self.heads.busy.round -= dt;
        if self.heads.busy.round <= 0.0 {
            self.heads.busy.round = 1.0;
            self.whom_to_look_after();
        }
        if self.heads.busy.now.is_empty() {
            if !self.heads.busy.next.is_empty() { self.whoever_waited() }
            return;
        }
        let mut now = std::mem::take(&mut self.heads.busy.now);
        let (mut due, mut torn, mut stirs): (Vec<(Doing, Vec3, After)>, Vec<Doing>, Vec<(Id, Affine3A)>) = (vec![], vec![], vec![]);
        let mut felt: Vec<(Id, Id, &'static str, What)> = vec![];
        for u in &mut now {
            let was = u.doing.t;
            u.doing.t += dt * u.doing.rate;
            let (t, head) = (u.doing.t, u.doing.head);
            if let Some((_, s)) = &u.known {
                // (what has been settled is said when it is time for it. The rest is what comes to somebody in the middle of it)
                let own = |about: &str| u.worded && (about.rsplit('.').next() == Some(u.doing.what) || matches!(about, "in" | "out" | "torn"));
                felt.extend(s.between(if was <= 0.0 { -1.0 } else { was }, t).iter().filter(|c| match c.what { What::Hurt(_) | What::Dread(_) => true, What::Say(Mouth::Head, about) => !own(about), _ => false }).map(|c| (head, u.doing.by, u.doing.make, c.what)));
            }
            if was < u.serves && t >= u.serves {
                match u.doing.what {
                    "chosen" => { self.heads.busy.forward.insert(u.doing.prop, Forward { place: u.doing.place, by: u.doing.by, until: self.time + LEFT }); }
                    "passed" | "out" | "torn" => { self.heads.busy.forward.remove(&u.doing.prop); }
                    _ => {}
                }
                let (now, later): (Vec<After>, Vec<After>) = u.after.drain(..).partition(|a| !matches!(a, After::Holds(_)));
                u.after = later;
                due.extend(now.into_iter().map(|a| (u.doing, u.from, a)));
            }
            if was < u.holds && t >= u.holds {
                let (now, later): (Vec<After>, Vec<After>) = u.after.drain(..).partition(|a| matches!(a, After::Holds(_)));
                u.after = later;
                due.extend(now.into_iter().map(|a| (u.doing, u.from, a)));
            }
            if matches!(u.doing.what, "out" | "thief") && t < u.serves && u.doing.by != 0 {
                let at = self.shade(u.doing.by).map(|s| s.pos);
                if at.is_none_or(|p| (p - u.from).length() > ARM) {
                    torn.push(u.doing);
                }
            }
            // (whoever is moved about in it by more than a hand's breadth sees from there, and is to be found there)
            // (ten times a second is enough for that)
            if let Some((k, s)) = u.known.as_ref().filter(|_| u.doing.what != "out" && u.doing.what != "in" && (t * 10.0) as i32 != (was * 10.0) as i32 && (Vec3::from(u.room.translation) - self.you.pos).length() < 45.0) {
                let all = sit_so(k, s, t);
                for (i, id) in self.soc.whoever_is_in(u.doing.prop) {
                    let Some(at) = all.get(i as usize).copied() else { continue };
                    let rest = berths::seat_at(u.doing.kind, i);
                    let far = (at.translation - rest.translation).length();
                    if far > 0.10 || u.moved.contains(&id) {
                        if !u.moved.contains(&id) { u.moved.push(id) }
                        stirs.push((id, u.room * at));
                    }
                }
            }
        }
        // ---- what is over, and who has waited for it
        let mut over = vec![];
        let mut glass = vec![];
        now.retain_mut(|u| { let end = u.doing.t >= u.doing.long; if end { over.append(&mut u.moved); if u.doing.kind == p::HEAD_BELL { glass.push(u.doing) } } !end });
        self.heads.busy.now = now;
        for d in glass { self.the_glass_has(&d) }
        self.sits_again(&over);
        for (id, at) in stirs.into_iter().filter(|s| !over.contains(&s.0)) {
            if let Some(a) = self.get_mut(id) {
                if let Some(l) = &mut a.lay {
                    let (_, turn, p) = at.to_scale_rotation_translation();
                    (l.fall, l.rest) = (Fall::new(p, turn), true);
                    l.tell(Vec3::ZERO);
                    (a.pos, a.lie) = (l.pos(), Some(at));
                }
            }
        }
        for (head, by, make, w) in felt { self.feels_it(head, by, make, w) }
        for (d, from, a) in due { self.comes_of_it(&d, from, a) }
        for d in torn { self.torn_out(&d) }
        self.whoever_waited();
    }
    fn whoever_waited(&mut self) {
        let ready: Vec<usize> = (0..self.heads.busy.next.len()).filter(|i| { let id = self.heads.busy.next[*i].0.id; !self.heads.busy.now.iter().any(|u| u.doing.prop == id) }).collect();
        for i in ready.into_iter().rev() {
            let (q, w) = self.heads.busy.next.swap_remove(i);
            // (it may have been carried off, or there may be somebody else in it by now)
            let Some(q) = self.the_thing(q.id, q.pos.into()) else { continue };
            let Some(make) = berths::make_of(q.kind) else { continue };
            self.begins_with(&q, make, w);
        }
    }
    /// They are where they were again.
    fn sits_again(&mut self, v: &[Id]) {
        for id in v {
            if let Some(l) = self.get_mut(*id).and_then(|a| a.lay.as_mut()) {
                l.rest = false;
            }
        }
    }
    /// The thing is not there any more, or not here: whatever it was about.
    pub(super) fn not_there_any_more(&mut self, prop: u32) {
        self.breaks_off(prop);
        self.heads.busy.forward.remove(&prop);
    }
    /// What it does to whoever is in it, second by second.
    fn feels_it(&mut self, id: Id, by: Id, make: &str, w: What) {
        if id == 0 || !self.soc.p(id).alive() || !self.soc.p(id).wakeful() {
            return;
        }
        match w {
            What::Hurt(k) => {
                if let Some(a) = self.get_mut(id) { a.feel("pain", k) }
                self.soc.p_mut(id).mood.add("fear", 0.25 * k);
            }
            What::Dread(k) => {
                if let Some(a) = self.get_mut(id) { a.feel("fear", k) }
            }
            What::Say(_, about) => {
                // (whoever has been asked for something says it. What comes to them by themselves, forty times a day at the same crossing, is said now and then, and not by all of them at once)
                let own = by == 0 && !matches!(about, "hit" | "warn" | "thief" | "unscrewed");
                if own && (self.time < self.heads.hush || self.heads.busy.spoke.get(&id).is_some_and(|t| self.time < *t)) {
                    return;
                }
                if self.soc.p(id).perch.as_ref().is_none_or(|k| k.mute < 0.7) && self.get(id).is_some_and(|a| a.say.is_none()) {
                    let l = self.a_word(id, by, make, about);
                    if l.is_empty() { return }
                    if own {
                        self.heads.hush = self.time + 3.0;
                        self.heads.busy.spoke.insert(id, self.time + 45.0);
                    }
                    self.says_there(id, by, l, 0.4);
                }
            }
            _ => {}
        }
    }
    /// Whoever had hold of it has walked off, and it had hold of it still.
    fn torn_out(&mut self, d: &Doing) {
        let Some(q) = self.heads.busy.now.iter().find(|u| u.doing.prop == d.prop).map(|u| Vec3::from(u.room.translation)).and_then(|at| self.the_thing(d.prop, at)) else { return };
        self.torn_from(&q, d.place, d.head, d.by);
    }
    /// All at once, and not as it is meant to be done.
    pub(super) fn torn_from(&mut self, q: &Prop, place: u8, id: Id, by: Id) {
        self.does_so(q, Wish { head: id, ..Wish::new("torn", place, by) });
        if let Some(a) = self.get_mut(id) {
            a.feel("pain", 0.3);
            a.feel("fear", 0.35);
        }
        if self.soc.p(id).alive() && self.soc.p(id).wakeful() {
            self.cues(id, Cue::Struck, 0);
        }
    }

    /// The second everybody has been waiting for.
    fn comes_of_it(&mut self, d: &Doing, from: Vec3, a: After) {
        let at = self.heads.busy.now.iter().find(|u| u.doing.prop == d.prop).map_or(from, |u| u.room.translation.into());
        let there = d.by == 0 || self.shade(d.by).map_or(d.by != PLAYER, |s| (s.pos - at).length() < EARSHOT);
        let awake = d.head != 0 && self.soc.p(d.head).alive() && self.soc.p(d.head).wakeful();
        match a {
            After::Says(text, loud) => if there && awake { self.says_there(d.head, d.by, text, loud) },
            After::Cries(c, loud) => {
                // (what becomes of oneself one says, whoever has walked off)
                let own = matches!(c, Cue::PutIn | Cue::TakenOut | Cue::Stolen | Cue::Warns);
                if awake && (there || own) { self.cues(d.head, c, if there { d.by } else { 0 }) }
                let _ = loud;
            }
            After::Reads(text) => if d.by == PLAYER && there { self.toast(Tone::Word, text) },
            After::Light(to) => {
                if let Some(q) = self.the_thing(d.prop, at) {
                    if to < 0.5 || awake {
                        self.lamp(&q, to);
                        self.events.push(Event::Sound { name: "click", at: at + Vec3::Y * 2.6, loud: 0.3 });
                    }
                }
            }
            After::Gives(s) => if d.by == PLAYER && there { self.give(*s) },
            After::Knocks(l, door) => if there { self.somebody_comes(l, door, d.by) },
            After::Holds(k) => {
                if d.by == PLAYER && self.shade(PLAYER).is_some_and(|s| (s.pos - at).length() < 1.7) {
                    let dir = (at - self.you.pos).normalize_or(Vec3::NEG_Z);
                    self.events.push(Event::Tugged { dir, force: k });
                }
            }
        }
    }
    /// Said by whoever is in it, there and then, to whoever has asked.
    pub(super) fn says_there(&mut self, id: Id, to: Id, text: String, loud: f32) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        if self.soc.p(id).alive() && self.soc.p(id).wakeful() {
            self.speak(&mut a, to, text, loud);
            if to != 0 {
                a.focus = Focus { at: a.eye(), who: to, pull: 1.0, until: self.time + 2.6 };
            }
        }
        self.live[i] = Some(a);
    }
    /// One of such lines: not the one they have said just now.
    fn one_of(&mut self, id: Id, v: &[&str]) -> String {
        let was = self.get(id).and_then(|a| a.say.as_ref().map(|l| l.text.clone())).unwrap_or_default();
        let k = self.heads.busy.uses.values().map(|n| *n as i64).sum::<i64>();
        let mut r = Rng::new(hash(self.soc.seed, &[id as i64, k, (self.time * 20.0) as i64, 0x5A1D]));
        let mut l = *r.pick(v);
        for _ in 0..3 { if l == was { l = *r.pick(v) } }
        l.to_string()
    }
    /// What comes to somebody then who is in a thing of that make: what whoever built it has written for that, and otherwise what there is here. Nothing, if nobody has thought of it.
    fn a_word(&mut self, id: Id, by: Id, make: &str, about: &str) -> String {
        let v = words(make, about, self.soc.p(id));
        if v.is_empty() {
            return String::new();
        }
        let you = if by > PLAYER { self.soc.p(by).given.clone() } else { "you".into() };
        self.one_of(id, &v).replace("{name}", &self.soc.p(id).given).replace("{you}", &you)
    }
    /// When what is so has been said, now and then something of their own comes after it: the more so, the more there is to them. Nothing in it is ever to be against what they have just
    /// said: `not` is what must not be in it. (Whoever has given up talking says no more than they have to.)
    fn aside(&mut self, id: Id, by: Id, make: &str, about: &str, not: &[&str]) -> String {
        let q = self.soc.p(id);
        if q.perch.as_ref().is_some_and(|k| k.mute > 0.6) {
            return String::new();
        }
        let own = station::lines(make).iter().any(|l| l.about == about);
        let odd = hash01(self.soc.seed, &[id as i64, by as i64, (self.time * 10.0) as i64, 0xA51D]);
        if !own || odd > (0.34 + 0.22 * q.nature().temper.extra).clamp(0.12, 0.6) {
            return String::new();
        }
        let l = self.a_word(id, by, make, about);
        if l.is_empty() || not.iter().any(|n| l.contains(n)) { String::new() } else { format!(" {l}") }
    }
    /// Somebody has knocked on the inside: whoever is nearest to the door comes down, turns the key, and sees who it is.
    pub(super) fn somebody_comes(&mut self, l: Place, door: Vec3, by: Id) {
        let eye = self.shade(by).map_or(door, |s| s.eye);
        let inside = self.soc.present(l).filter(|i| *i != by && !self.soc.p(*i).prone()).filter_map(|i| self.get(i).map(|a| ((a.pos - door).length(), i))).filter(|v| v.0 < 20.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1);
        let Some(who) = inside else { return };
        let cell = self.front_door(l);
        if let Some(a) = self.get_mut(who) {
            if a.react.is_none() && a.chat.is_none() && !a.plan.iter().take(2).any(|s| s.firm()) && !matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) {
                a.plan.push_front(Step::Wait(3.0));
                a.plan.push_front(Step::Face(eye));
                if let Some(cell) = cell { a.plan.push_front(Step::Lock { cell, shut: false }) }
                a.plan.push_front(Step::Go { to: door, ok: 1.5, pace: Pace::Walk });
                a.t = 0.0;
            }
        }
    }

    // ------------------------------------------------------------------------------------ asking

    /// Somebody wants that of it. What it costs and whose work it was is settled now; what they have of it, they have when the limb has done it. Says how
    /// many seconds they will stand there; nothing, if it is not to be had.
    pub(super) fn asks(&mut self, by: Id, q: &Prop, what: &'static str) -> Option<f32> {
        self.asks_for(by, q, what, 0.0, None)
    }
    /// The same, about so much, or about some place in particular.
    pub(super) fn asks_for(&mut self, by: Id, q: &Prop, what: &'static str, much: f32, of: Option<Vec3>) -> Option<f32> {
        self.asks_there(by, q, None, what, much, of)
    }
    /// And the same of whoever is in one place of several.
    pub(super) fn asks_there(&mut self, by: Id, q: &Prop, place: Option<u8>, what: &'static str, much: f32, of: Option<Vec3>) -> Option<f32> {
        let (make, trade) = (berths::make_of(q.kind)?, berths::trade_of(q.kind)?);
        let grown = by == 0 || self.soc.p(by).adult(&self.soc.clock);
        let what = match (make, what) { ("fortune", "tell" | "ninth" | "stuck") if !grown => "small", (_, w) => w };
        if !grown && !HARMLESS.contains(&(make, what)) {
            return None;
        }
        let up: Vec<(u8, Id)> = self.whoever_is_in(q.id).into_iter().filter(|v| self.soc.p(v.1).wakeful() && place.is_none_or(|i| i == v.0)).collect();
        let who = up.get(hash(self.soc.seed, &[q.id as i64, by as i64, (self.time * 0.1) as i64, 0x91A]) as usize % up.len().max(1));
        let Some((place, id)) = who.copied() else { return self.nobody_there(by, q, place, trade, what) };
        let here = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        let again = self.has_asked(by, q.id, what);
        let (now, given) = (self.soc.clock.t, self.soc.p(id).given.clone());
        let k = self.soc.p(id).perch.as_ref().map_or(0.0, |k| k.mute);
        // (whoever has given up talking still does the work: it is written there, and one can read it)
        let quiet = k > 0.7;
        let m = self.get(id).map(|a| self.how_they_feel(a)).unwrap_or_default();
        let mut r = Rng::new(hash(self.soc.seed, &[q.id as i64, by as i64, (now * 60.0) as i64, 0xA5C]));
        let mut w = Wish { much, at: of.unwrap_or(Vec3::ZERO), ..Wish::new(what, place, by) };
        let says = |text: String| if quiet { After::Reads(text) } else { After::Says(text, 0.5) };
        let mut note = String::new();
        match trade {
            Trade::Reckon => match what {
                "sum" | "way" | "staff" => {
                    let (text, n) = match (here, what) {
                        (None, _) => ("There is nothing in here that is about here. I can only tell you that it all adds up.".to_string(), 0.0),
                        (Some(l), "sum") => self.soc.taken_in(l),
                        (Some(l), "way") => self.soc.which_way_it_goes(l),
                        (Some(l), _) => self.soc.on_the_books(l),
                    };
                    let more = here.filter(|_| m.glad > 0.3 && what == "way").and_then(|l| self.soc.why_that_is(l)).map(|b| format!(" {b}"));
                    w.much = n;
                    note = text.clone();
                    // (and nothing that is not so: whether it goes up, or down, or whether anybody has stayed away)
                    let not: &[&str] = match what { "way" if n > 1.0 => &["goes down", "Down."], "way" if n < -1.0 => &["goes up", "good day"], "way" => &["goes ", "good day", "Down."], _ => &["has not come"] };
                    let more = more.unwrap_or_else(|| self.aside(id, by, make, what, not));
                    w.after.push(says(text + &more));
                }
                // (there are no books of a street)
                "print" if here.is_none() => { w.what = "none"; w.after.push(says("There is nothing in here that is about here. I can only tell you that it all adds up.".into())); }
                "print" => {
                    let l = here?;
                    let text = self.soc.comes_to(l);
                    let (house, day) = (self.soc.house_of(l), self.soc.clock.date());
                    w.after.push(After::Gives(Box::new(Stack { text: Some(format!("{house}\n{day}\n\n{}\n\n{}", text.replace(". ", ".\n"), given)), ..Stack::new(item::goods(p::LETTER), 1) })));
                    w.after.push(After::Reads("It holds the page out to you between its teeth.".into()));
                    if !quiet { w.after.push(After::Says(self.a_word(id, by, make, "print"), 0.45)) }
                }
                "find" => match self.soc.whom_it_finds(id, by, &mut r) {
                    Some((of, text)) => {
                        note = text.clone();
                        let more = self.aside(id, by, make, "find", &[]);
                        w.after.push(says(text + &more));
                        if by > PLAYER { self.soc.told_where(by, of, id) }
                    }
                    None => { w.what = "none"; w.after.push(After::Says(self.a_word(id, by, make, "none"), 0.5)); }
                },
                _ => {}
            },
            // (not at this hour; or not to them)
            Trade::Till if matches!(what, "price" | "naught") && here.is_some_and(|l| !self.soc.keeps_open(l, now) && !self.soc.lots.get(&l).is_some_and(|f| f.owner == by || f.staff.contains(&by))) => {
                (w.what, w.kind) = ("refuse", 1);
                note = self.a_word(id, by, make, "shut");
                w.after.push(says(note.clone()));
            }
            Trade::Till if what == "price" && by != 0 && self.soc.p(id).tie(by).is_some_and(|t| t.like < -0.5 || t.fear > 0.6) => {
                w.what = "refuse";
                note = self.a_word(id, by, make, "refuse");
                w.after.push(says(note.clone()));
            }
            Trade::Till => match what {
                "price" => {
                    let text = if by == PLAYER { self.weighed() } else { format!("That comes to {}.", coins(much)) };
                    if by == PLAYER { w.much = self.worth_in_hand() }
                    if by == PLAYER && self.stack_in_hand().is_none() { w.what = "naught"; w.much = 0.0 }
                    let text = if w.what == "naught" { "Nothing comes to nothing.".into() } else { text };
                    note = text.clone();
                    let more = self.aside(id, by, make, w.what, &["yesterday"]);
                    w.after.push(says(text + &more));
                }
                "naught" => {
                    note = "Nothing comes to nothing.".into();
                    let more = self.aside(id, by, make, "naught", &[]);
                    w.after.push(says(note.clone() + &more));
                }
                "sale" | "short" | "refuse" | "count" | "thief" => {
                    let text = self.a_word(id, by, make, what).replace("{n}", &coins(much));
                    note = text.clone();
                    if !quiet || what == "thief" { w.after.push(After::Says(text, if what == "thief" { 0.95 } else { 0.45 })) }
                    if what == "thief" { w.after.push(After::Holds(0.25)) }
                }
                _ => {}
            },
            Trade::Answer => match what {
                "way" => {
                    let to = of?;
                    if again > 1 { w.what = "twice" }
                    let text = if w.what == "twice" { self.a_word(id, by, make, "twice") } else { self.soc.way_there(q.pos.into(), to) };
                    note = text.clone();
                    let more = if w.what == "way" { self.aside(id, by, make, "way", &[]) } else { String::new() };
                    if !quiet { w.after.push(After::Says(text + &more, 0.55)) }
                }
                "hour" => {
                    let h = self.soc.clock.hour();
                    w.much = ((h.floor() as i32 + 11) % 12 + 1) as f32;
                    note = format!("It has struck {}.", number(w.much as i32));
                    // (not everybody has time, and it is not always late)
                    let more = self.aside(id, by, make, "hour", if (6.0..17.0).contains(&h) { &["late"] } else { &[] });
                    if !quiet { w.after.push(After::Says(note.clone() + &more, 0.5)) }
                }
                "always" | "lost" => { note = self.a_word(id, by, make, what); if !quiet { w.after.push(After::Says(note.clone(), 0.5)) } }
                _ => {}
            },
            Trade::Door => {
                // (it hangs on the wall outside, and that may be the pavement's side of it)
                let house = here.or_else(|| self.soc.p(id).home.map(|h| (h.town, h.lot)));
                let l = house.unwrap_or((u16::MAX, u16::MAX));
                let (how, text, n) = self.at_the_door(id, by, house, m.fear);
                (w.what, w.much) = (how, n as f32);
                note = text.clone();
                let more = if matches!(how, "answer" | "nobody") { self.aside(id, by, make, how, &[]) } else { String::new() };
                w.after.push(says(text + &more));
                // (where the door stands open to anybody nobody has to leave the counter for it)
                let open = house.is_some_and(|l| ARCHES[self.soc.arch(l) as usize].cat != Cat::Home && self.soc.keeps_open(l, now));
                if matches!(how, "answer" | "night" | "friend") && n > 0 && !open { w.after.push(After::Knocks(l, self.stands_at(by))) }
                if quiet && by == PLAYER && how == "answer" { w.after.push(After::Reads(format!("{} plates come down.", super::handle::capital(&number(n as i32))))) }
            }
            Trade::Fortune => match what {
                "tell" | "small" | "ninth" => {
                    if grown && !self.drops_a_coin(by, id, here) {
                        w.what = "broke";
                        w.after.push(After::Reads(format!("{given} looks at the slot, and then at you.")));
                    } else {
                        let ninth = what == "ninth" || what == "tell" && r.chance(1.0 / 30.0);
                        let n = self.which_plate(by, what == "small", m, &mut r);
                        let text = if ninth { self.soc.truth_about(by) } else { PLATES[n as usize - 1].to_string() };
                        (w.what, w.much) = (if ninth { "ninth" } else { what }, if ninth { 9.0 } else { n as f32 });
                        note = text.clone();
                        let more = self.aside(id, by, make, w.what, &[]);
                        // (the ninth is said by whoever says nothing else any more)
                        w.after.push(if ninth { After::Says(format!("{more} {text}").trim().to_string(), 0.5) } else { says(text + &more) });
                        self.takes_to_heart(by, n, ninth);
                        if grown && !ninth && r.chance(0.04) {
                            // it has to be fetched up again first
                            self.does_so(q, Wish::new("stuck", place, by));
                        }
                    }
                }
                _ => {}
            },
            Trade::Show => match what {
                "look" | "close" => {
                    if what == "look" && again > 1 && grown { w.what = "close" }
                    if w.what == "close" { if !quiet { w.after.push(After::Says(self.a_word(id, by, make, "close"), 0.25)) } } else { w.after.push(After::Reads(self.soc.on_the_plate(id))) }
                }
                "tap" => {
                    if let Some(a) = self.get_mut(id) { a.feel("surprise", 0.6); a.feel("fear", 0.2) }
                    if !quiet { w.after.push(After::Says(self.a_word(id, by, make, "tap"), 0.3)) }
                }
                "guest" => w.after.push(After::Says(self.a_word(id, by, make, "guest"), 0.4)),
                _ => {}
            },
            Trade::Wait => match what {
                "study" => w.after.push(After::Reads(self.soc.last_of_them(here, id))),
                "chosen" => {
                    if let Some(a) = self.get_mut(id) { a.feel("surprise", 0.4); a.feel("fear", 0.15) }
                    if !quiet { w.after.push(After::Says(self.a_word(id, by, make, "chosen"), 0.4)) }
                }
                "passed" => {
                    // (it has been looked at, and sent back. That does something to somebody, every time)
                    if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.dread = (d.dread + 0.02).min(1.0) }
                    if let Some(a) = self.get_mut(id) { a.feel("sadness", 0.3) }
                    if !quiet { w.after.push(After::Says(self.a_word(id, by, make, "passed"), 0.35)) }
                }
                "again" => {
                    // it is awake, and has said something that is not to be on the paper
                    *self.heads.busy.begun.entry(id).or_insert(0) += 1;
                    if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.dread = (d.dread + 0.03).min(1.0) }
                    self.soc.p_mut(id).mood.add("fear", 0.2);
                    if !quiet {
                        let l = self.a_word(id, by, make, "again");
                        (w.much, w.kind) = (l.chars().count() as f32, l.ends_with('?') as u8);
                        w.after.push(After::Says(l, 0.4));
                    }
                }
                _ => {}
            },
            // (by hand. Whoever is up there thinks about it, and may see it otherwise)
            Trade::Light | Trade::Signal => if what == "pull" { w.after.push(After::Light((q.fill <= 0.5) as u8 as f32)) },
        }
        let to = if note.is_empty() { None } else { Some(note) };
        self.has_to_do_with(id, by, trade, to);
        Some(self.does_so(q, w))
    }
    /// There is nobody in it to ask, or nobody who is awake. It does what it does by itself, which is not much.
    fn nobody_there(&mut self, by: Id, q: &Prop, place: Option<u8>, t: Trade, what: &'static str) -> Option<f32> {
        let text = match t {
            Trade::Reckon => "The collar in the middle of it is empty. There is a cursor, and nobody behind it.",
            Trade::Till => "The drawer comes out, and goes in again. Whoever knew what anything costs is not in it.",
            Trade::Fortune => "There is dust in the collar, in a ring. It does not take your coin.",
            Trade::Door => "It rings somewhere. There is nobody in the box to say who you are.",
            Trade::Answer => "The finger comes over, and points at the ground.",
            Trade::Show => "It turns a little, and stops, and turns back. There is nobody in it to look at you.",
            // (one looks through what there is in the drawers, and that takes nobody. And whoever is in one of the places and is switched off comes forward as well: it is the house that pushes)
            Trade::Wait => return Some(self.does_so(q, Wish::new(what, place.unwrap_or(0), by))),
            // and there is no switch on it
            Trade::Light | Trade::Signal => return None,
        };
        // (whoever is in it, and is switched off, is not to be seen from there)
        let dark = self.whoever_is_in(q.id).into_iter().next().map(|v| v.1);
        let text = dark.map_or(text.to_string(), |i| format!("{} does not look up. Somebody has found the switch.", self.soc.p(i).given));
        Some(self.does_so(q, Wish { after: vec![After::Reads(text)], ..Wish::new("empty", 0, by) }))
    }
    /// How often the same one has asked it the same within some minutes.
    fn has_asked(&mut self, by: Id, prop: u32, what: &'static str) -> u8 {
        let now = self.time;
        let v = self.heads.busy.asked.entry((prop, by)).or_insert((what, 0, now));
        *v = if v.0 == what && now - v.2 < 240.0 { (what, v.1.saturating_add(1), now) } else { (what, 1, now) };
        v.1
    }
    /// It has been of use to somebody; and each of them has had to do with the other.
    fn has_to_do_with(&mut self, id: Id, by: Id, t: Trade, said: Option<String>) {
        let (now, town) = (self.soc.clock.t, self.soc.p(id).town);
        let q = self.soc.p_mut(id);
        q.need.add("purpose", if t.work() { 0.04 } else { 0.0 });
        q.need.add("company", 0.03);
        let k = q.perch_mut();
        (k.done, k.quiet, k.mute) = (k.done.saturating_add(1), 0.0, (k.mute - 0.02).max(0.0));
        if by == 0 {
            return;
        }
        for (x, y) in [(id, by), (by, id)] {
            let t = self.soc.p_mut(x).tie_mut(y, now);
            (t.known, t.last) = ((t.known + 0.02).min(1.0), now);
        }
        let m = Memory { when: now, act: Deed::Talked, by, to: id, place: town, feel: 0.05, sure: 1.0, from: 0, note: String::new() };
        self.soc.p_mut(id).remember(m.clone());
        if let Some(note) = said.filter(|_| by != PLAYER) {
            self.soc.p_mut(by).remember(Memory { by: id, to: by, note, ..m });
        }
    }

    /// One of the buttons has been pressed that there are when the player speaks to somebody who is in one of these (`Society::to_be_had_of`), by its number among the options of the make: it is done
    /// as soon as the window is shut. Why nothing has come of it, if nothing has.
    pub fn has_it_done(&mut self, id: Id, k: u8) -> Result<String, String> {
        let gone = || "There is nobody in it any more.".to_string();
        let Some(Berth::Set(prop, place)) = self.soc.p(id).droid.as_ref().map(|d| d.berth) else { return Err(gone()) };
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.p(id).at), |a| a.pos);
        let q = self.the_thing(prop, at).ok_or_else(gone)?;
        let what = berths::make_of(q.kind).and_then(station::by_id).and_then(|m| m.options.get(k as usize)).ok_or_else(gone)?.id;
        let forward = self.stands_forward(prop, place);
        if !self.soc.to_be_had_of(id, PLAYER, forward).iter().any(|c| c.0 == k) {
            return Err(format!("That is not for you to ask of {}.", self.soc.p(id).given));
        }
        let (you, eye) = (self.you.pos, self.you.eye);
        match what {
            "way" if q.kind == p::HEAD_KIOSK => { self.asks_whoever_is_in(super::hands::Verb::Way, &q); }
            "chosen" => { self.asks_there(PLAYER, &q, Some(place), what, 0.0, Some(eye)); }
            "price" if q.kind == p::HEAD_SHELF => {
                // (a tenth off. The figures are turned under her chin)
                let Some(p) = self.soc.asked_for_them(id) else { return Err("Nobody asks anything for them.".into()) };
                self.heads.busy.tickets.insert(id, p);
                if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.price = Some((p * 0.9).floor().max(1.0)) }
                self.marked_down(id, prop, place, at);
            }
            "wiped" | "dust" => self.is_wiped(PLAYER, id),
            "mend" => self.is_seen_to(PLAYER, id, &q, place, 9.0),
            // (whatever lies there, and nobody has picked up; or the ground before one's feet)
            "keys" => {
                let foot = Vec3::from(q.pos);
                let far = |p: Vec3| (p - you).length();
                let at = self.things.iter().filter(|t| t.rest && (t.pos - foot).length() < 9.0).map(|t| t.pos).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(you + dir_of(self.you.yaw) * 0.8);
                let w = Wish { at, after: vec![After::Says(self.a_word(id, PLAYER, "lamp", what), 0.45)], ..Wish::new("keys", place, PLAYER) };
                self.does_so(&q, w);
            }
            "after" => {
                let w = Wish { much: 0.9, at: eye, after: vec![After::Says(self.a_word(id, PLAYER, "lamp", what), 0.45)], ..Wish::new("after", place, PLAYER) };
                self.heads.busy.minded.insert((id, PLAYER), self.time + 90.0);
                self.does_so(&q, w);
            }
            "slow" => {
                self.heads.signals.insert(prop, super::attended::Signal { at: q.pos.into(), cross: true, rest: false, until: self.time + 8.0 });
                self.does(&q, place, "slow", PLAYER, 0.0, you + Vec3::Y);
            }
            _ => {
                self.enjoy(&q);
                self.asks_there(PLAYER, &q, Some(place), what, 0.0, None);
            }
        }
        if matches!(what, "keys" | "after" | "slow") {
            self.has_to_do_with(id, PLAYER, berths::trade_of(q.kind).unwrap_or(Trade::Light), None);
        }
        Ok(String::new())
    }
    /// A cloth, and somebody whose face it is that is wiped with it. (Whoever goes about with one all day has it done in `chores.rs`.)
    fn is_wiped(&mut self, by: Id, id: Id) {
        self.wiped_where_it_is(by, id, 7.0);
        let now = self.soc.clock.t;
        let q = self.soc.p_mut(id);
        if let Some(d) = q.droid.as_deref_mut() { d.head.soil = d.head.soil.map(|v| v.saturating_sub(12)) }
        q.need.add("comfort", 0.18);
        q.need.add("company", 0.10);
        let k = q.perch_mut();
        (k.quiet, k.mute) = (0.0, (k.mute - 0.04).max(0.0));
        let t = q.tie_mut(by, now);
        (t.like, t.known, t.last) = ((t.like + 0.035).min(1.0), (t.known + 0.03).min(1.0), now);
        let key = q.look_key();
        if let Some(a) = self.get_mut(id) { a.look_key = key; a.feel("joy", 0.22) }
    }
    /// Somebody sees to the wires of whoever is in it. (It is not a grade better for it, and one hand answers where the other ought to; but somebody has been.)
    fn is_seen_to(&mut self, by: Id, id: Id, q: &Prop, place: u8, secs: f32) {
        self.does(q, place, "mend", by, secs, Vec3::ZERO);
        let now = self.soc.clock.t;
        let p = self.soc.p_mut(id);
        p.need.add("comfort", 0.10);
        if let Some(d) = p.droid.as_deref_mut() { d.head.wear = d.head.wear.saturating_sub(3) }
        let t = p.tie_mut(by, now);
        (t.trust, t.known, t.last) = ((t.trust + 0.03).min(1.0), (t.known + 0.03).min(1.0), now);
    }

    // ------------------------------------------------------------------------------------ each its own way

    /// What it is worth that the player has in the hand.
    fn worth_in_hand(&self) -> f32 {
        let Some(s) = self.stack_in_hand() else { return 0.0 };
        self.soc.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map_or(s.value(), |t| self.soc.towns[t.place as usize].market.price(s.id) * s.n as f32)
    }
    /// Who rings, and what is to be said to them: which way it is said, the words, and how many are in.
    fn at_the_door(&self, id: Id, by: Id, l: Option<Place>, fear: f32) -> (&'static str, String, usize) {
        let Some(l) = l else { return ("nobody", "There is no house here any more. There is only the door, and me.".into(), 0) };
        let q = self.soc.p(by);
        let lives = |w: Id| self.soc.p(w).home.is_some_and(|h| (h.town, h.lot) == l);
        let theirs = by != 0 && (lives(by) || q.post.is_some_and(|w| (w.town, w.lot) == l));
        let (n, who) = self.who_is_in(l);
        let t = self.soc.p(id).tie(by).copied();
        let told = self.soc.told_to_lie(id).filter(|w| *w != by && !theirs);
        let night = !(6.5..22.0).contains(&self.soc.clock.hour());
        let mut r = Rng::new(hash(self.soc.seed, &[id as i64, by as i64, self.soc.clock.t as i64, 0xD0]));
        let say = |k: &str, r: &mut Rng| r.pick(lines(k)).to_string();
        // (a door has other words for it than a till)
        if theirs || t.is_some_and(|t| t.like > 0.4) && told.is_none() {
            let more = if theirs { String::new() } else { format!(" {who}") };
            return ("friend", say("friend", &mut r) + &more, if theirs { 0 } else { n });
        }
        if told.is_some() {
            return ("lie", say("lie", &mut r), 0);
        }
        // (the watch is let in, whoever it is)
        if by != 0 && !q.role.law() && (q.wanted > 20.0 && night || t.is_some_and(|t| t.fear > 0.45 || t.like < -0.45) || fear > 0.75 && night) {
            return ("refuse", say("niche.refuse", &mut r), 0);
        }
        if n == 0 { return ("nobody", who, 0) }
        if night { return ("night", format!("{} {who}", say("night", &mut r)), n) }
        ("answer", who, n)
    }
    /// The coin goes down. False, if there is none.
    fn drops_a_coin(&mut self, by: Id, id: Id, l: Option<Place>) -> bool {
        if self.soc.p(by).coins < 1.0 {
            return false;
        }
        self.soc.p_mut(by).coins -= 1.0;
        let town = self.soc.p(id).town as usize;
        match self.soc.p(id).droid.as_ref().and_then(|d| d.firm).or(l).and_then(|l| self.soc.lots.get_mut(&l)) {
            Some(f) => { f.coins += 1.0; f.took += 1.0; }
            None => self.soc.towns[town].treasury += 1.0,
        }
        true
    }
    /// Which of the eight it stops at. (It does not stop there by itself. Whoever sits before the wheel has a hand in it, or whatever there is instead.)
    fn which_plate(&self, by: Id, small: bool, m: Mind, r: &mut Rng) -> u8 {
        let q = self.soc.p(by);
        let low = (1.0 - q.need.comfort).max(1.0 - q.need.company) + q.mood.sadness + q.mood.fear;
        let guilt = q.mood.shame + q.mood.grief;
        let mut w = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.4 + 2.5 * guilt];
        if small || m.fear > 0.5 {
            // only what will do nobody any harm
            w = [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0];
        } else if m.glad > 0.3 && low > 0.9 {
            w[4] = 5.0;
        }
        r.weighted(&w) as u8 + 1
    }
    /// They go away with it.
    fn takes_to_heart(&mut self, by: Id, plate: u8, ninth: bool) {
        let (n, v) = match plate { _ if ninth => ("fear", 0.10), 1 | 2 | 5 | 8 => ("joy", 0.10), 3 | 6 => ("fear", 0.08), _ => ("surprise", 0.10) };
        self.soc.p_mut(by).mood.add(n, v);
        if let Some(a) = self.get_mut(by) { a.feel(n, v * 1.5) }
    }

    // ------------------------------------------------------------------------------------ those who stand before it

    /// What somebody would put to it who has nothing in particular to ask. (Whoever works there has.) It is never what has been asked of it last, if there is anything else.
    pub(super) fn would_put(&mut self, a: &mut Live, q: &Prop) -> (&'static str, f32, Option<Vec3>) {
        let (id, l) = (a.id, self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32));
        let (grown, role) = (self.soc.p(id).adult(&self.soc.clock), self.soc.p(id).role);
        let works = l.is_some_and(|l| self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&id)));
        let stranger = self.soc.land.town_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).is_some_and(|t| t.place != self.soc.p(id).town);
        let k = self.heads.busy.asked.get(&(q.id, id)).map_or(0, |v| v.1) as usize;
        let was = self.heads.busy.lately.get(&q.id).copied().unwrap_or("");
        let what = match q.kind {
            p::HEAD_CRADLE => {
                let desk = matches!(role, Role::Clerk | Role::Librarian | Role::Banker | Role::Scribe | Role::Scholar) || role.law();
                other_than(was, if works { &["file", "find", "sum", "staff"] } else if desk { &["find", "find", "find", "staff", "sum"] } else if stranger { &["find", "find", "way", "sum"] } else { &["sum", "way", "staff", "find"] }, &mut a.rng)
            }
            p::HEAD_TILL => if works { "count" } else if a.hold.iter().any(|h| *h != 0) { "price" } else { "naught" },
            p::HEAD_KIOSK => other_than(was, if stranger { &["map", "map", "hour", "always"] } else { &["map", "hour", "always", "hour"] }, &mut a.rng),
            p::HEAD_BELL => {
                let lives = |i: Id| self.soc.p(i).home.map(|h| (h.town, h.lot)) == l && l.is_some();
                let theirs = grown && (lives(id) || works);
                let guest = grown && lives(id) && self.near(q.pos.into(), 6.0).any(|s| s.kind == Being::Person && !s.head && s.id != id && !lives(s.id) && self.soc.p(s.id).adult(&self.soc.clock));
                if guest && k == 0 { "guest" } else if theirs && self.how_the_glass_stands(q.id) >= head_bell::RUN_DOWN { "wind" } else if theirs { other_than(was, &["wind", "dust", "look"], &mut a.rng) } else if !grown { "look" } else { other_than(was, &["look", "look", "look", "tap"], &mut a.rng) }
            }
            p::DOOR_NICHE => "answer",
            p::FORTUNE_BOX => if grown { "tell" } else { "small" },
            p::WAKING_FRAME => if !works && !matches!(role, Role::Mechanic | Role::Engineer | Role::Scientist) { "study" } else if k == 0 && was != "test" { "test" } else { let no = self.somebody_says_no(q); other_than(was, if no { &["again", "again", "study", "test"] } else { &["study", "test"] }, &mut a.rng) },
            p::HEAD_SHELF if works || role.law() => "read",
            _ => "look",
        };
        let much = if what == "price" { a.hold.iter().find(|h| **h != 0).map_or(1.0, |h| item::def(*h).value * 1.3) } else { 0.0 };
        (what, much, None)
    }
    /// Somebody is sent over to it, to have it do that: up to it, the thing itself, and back to where they were, if that is where they are to be.
    fn goes_and_has_it_do(&mut self, who: Id, q: &Prop, what: &'static str) {
        let to = self.before(q);
        let Some(a) = self.get_mut(who) else { return };
        let (at, eye) = (a.pos, a.pos + dir_of(a.yaw) * 2.0);
        let back = matches!(a.plan.front(), Some(Step::Stay(Stay::Bench | Stay::Serve | Stay::Study | Stay::Teach)));
        a.halt();
        (a.act, a.tgt, a.t, a.sub, a.hold) = (Act::None, None, 0.0, 0.0, [0; 2]);
        if back {
            a.plan.push_front(Step::Face(eye));
            a.plan.push_front(Step::Go { to: at, ok: 0.5, pace: Pace::Walk });
        }
        a.plan.push_front(Step::Ask { prop: q.id, at: q.pos.into(), what, of: Vec3::ZERO });
        a.plan.push_front(Step::Go { to, ok: 0.7, pace: Pace::Walk });
    }
    /// Stand before it, ask it that, and wait until one has it. True when that is over.
    pub(super) fn puts_to(&mut self, a: &mut Live, prop: u32, at: Vec3, what: &'static str, of: Vec3, dt: f32) -> bool {
        self.turn(a, yaw_of(at - a.pos), dt);
        if what == "choose" {
            return self.has_them_come_forward(a, prop, at, dt);
        }
        let further = self.further(a.id, prop, what, dt);
        let (t, long) = further.unwrap_or((0.0, 0.0));
        let mut long = long;
        if further.is_none() {
            let Some(q) = self.the_thing(prop, at) else { return true };
            // (what does that cost? What they are about to pay; or what they have in their hand)
            let much = if what == "price" { a.plan.iter().find_map(|s| match s { Step::Pay { price, .. } => Some(*price), _ => None }).unwrap_or_else(|| a.hold.iter().find(|h| **h != 0).map_or(1.0, |h| item::def(*h).value * 1.3)) } else { 0.0 };
            long = if what == "wake" { self.wakes_whoever_is_in(a, &q) } else { self.asks_for(a.id, &q, what, much, (of != Vec3::ZERO).then_some(of)).unwrap_or(0.0) };
            self.takes_their_stand(a.id, prop, what, long);
            if q.kind == p::DOOR_NICHE && self.is_about(prop).is_some_and(|d| d.by == a.id && matches!(d.what, "lie" | "nobody" | "refuse")) {
                self.heads.busy.turned.insert(a.id);
            }
            (a.act, a.tgt, a.rate) = (match q.kind { p::HEAD_KIOSK => Act::Explain, p::DOOR_NICHE => Act::Open, _ => Act::Operate }, Some(at + Vec3::Y * 1.2), 1.0);
        }
        // (one's eyes are on whoever answers; and then where they point)
        let to = if of != Vec3::ZERO && t > long * 0.6 { a.eye() + (of - a.pos).normalize_or(dir_of(a.yaw)) * 6.0 } else { at + Vec3::Y * 1.4 };
        a.focus = Focus { at: to, who: 0, pull: 1.1, until: self.time + 0.3 };
        if t > 1.7 && a.act != Act::None {
            (a.act, a.tgt) = (Act::None, None);
        }
        let over = t >= long;
        if over {
            (a.act, a.tgt) = (Act::None, None);
            self.heads.busy.stands.remove(&a.id);
            if self.heads.busy.turned.remove(&a.id) {
                // (they believe it, or act as if they did. It is all one: they go)
                a.plan.truncate(1);
                a.plan.push_back(Step::Stay(Stay::Mill));
                self.soc.drop_errand(a.id);
            }
        }
        over
    }
    /// So much further with what somebody stands there for: how long they have been at it, and how long it takes. Nothing, if they have only just come; or were there, and have been somewhere
    /// else since.
    fn further(&mut self, id: Id, prop: u32, what: &'static str, dt: f32) -> Option<(f32, f32)> {
        let now = self.time;
        let s = self.heads.busy.stands.get_mut(&id).filter(|s| s.prop == prop && s.what == what && now - s.at < 4.0)?;
        (s.t, s.at) = (s.t + dt, now);
        Some((s.t, s.long))
    }
    fn takes_their_stand(&mut self, id: Id, prop: u32, what: &'static str, long: f32) {
        self.heads.busy.stands.insert(id, Standing { prop, what, t: 0.0, long, at: self.time });
    }
    /// Somebody stands before the rack, with the price of one of them in their pocket. One after another comes forward for them, and goes back again; and the last of
    /// them, whom they like best, stays as it is until they have been to the counter. (Nobody whom they could not pay for has to come out. And it takes as long as it takes: nobody is
    /// called before the last one is back in the row, or is sent back who has not come yet.)
    fn has_them_come_forward(&mut self, a: &mut Live, prop: u32, at: Vec3, dt: f32) -> bool {
        /// So long one looks at each of them; and so long one waits for any of it, and no longer.
        const LOOKS: f32 = 2.6;
        const WAITS: f32 = 13.0;
        if self.further(a.id, prop, "choose", dt).is_none() {
            self.takes_their_stand(a.id, prop, "choose", 0.0);
            let l = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
            let there = self.whoever_is_in(prop);
            let mut v: Vec<(u8, Id)> = l.map(|l| self.soc.takes_a_fancy_to(a.id, l)).unwrap_or_default().into_iter().filter_map(|x| there.iter().find(|t| t.1 == x.1).copied()).collect();
            v.truncate(a.rng.int(2, 4) as usize);
            v.reverse();
            self.heads.busy.before.insert(a.id, Before { whom: v, ..Before::default() });
        }
        let mut b = self.heads.busy.before.remove(&a.id).unwrap_or_default();
        let Some(((place, who), q)) = b.whom.get(b.turn).copied().zip(self.the_thing(prop, at)) else {
            (a.act, a.tgt) = (Act::None, None);
            self.heads.busy.stands.remove(&a.id);
            return true;
        };
        let last = b.turn + 1 == b.whom.len();
        // (somebody else may have had them out of there meanwhile)
        let there = self.whoever_is_in(prop).contains(&(place, who));
        let out = self.stands_forward(prop, place);
        let begins = b.t == 0.0;
        b.t += dt;
        let next = match b.how {
            Shown::Comes => {
                if begins && there {
                    let eye = a.eye();
                    self.asks_there(a.id, &q, Some(place), "chosen", 0.0, Some(eye));
                }
                out || !there || b.t > WAITS
            }
            Shown::Stands => b.t >= LOOKS || !there,
            Shown::Goes => {
                if begins && there { self.asks_there(a.id, &q, Some(place), "passed", 0.0, None); }
                !out && !self.is_to(prop, "passed") || b.t > WAITS
            }
        };
        let face = berths::placed(&q, place).transform_point3(Vec3::Y * 0.2);
        a.focus = Focus { at: face, who, pull: 1.2, until: self.time + 0.3 };
        (a.act, a.tgt) = (if b.how == Shown::Stands { Act::Think } else { Act::None }, Some(face));
        if next {
            b.t = 0.0;
            match b.how {
                Shown::Comes => b.how = Shown::Stands,
                Shown::Stands if last => {
                    (a.act, a.tgt) = (Act::None, None);
                    self.heads.busy.stands.remove(&a.id);
                    // (that one it is, then)
                    if let Some(w) = self.soc.works.wants.get_mut(&a.id).filter(|_| there) { w.whom = who }
                    return true;
                }
                Shown::Stands => b.how = Shown::Goes,
                Shown::Goes => (b.turn, b.how) = (b.turn + 1, Shown::Comes),
            }
        }
        self.heads.busy.before.insert(a.id, b);
        false
    }
    /// Has that place on a rack come forward, and is it there still?
    fn stands_forward(&self, prop: u32, place: u8) -> bool {
        self.heads.busy.forward.get(&prop).is_some_and(|f| f.place == place)
    }
    /// And has whoever that is?
    pub(super) fn has_come_forward(&self, id: Id) -> bool {
        matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(prop, place)) if self.stands_forward(prop, place))
    }
    /// When nobody has come back for them for a while, they go in again.
    fn nobody_has_come_back_for_them(&mut self) {
        let now = self.time;
        let v: Vec<(u32, Forward)> = self.heads.busy.forward.iter().filter(|f| now > f.1.until).map(|f| (*f.0, *f.1)).collect();
        for (prop, f) in v {
            let at = self.whoever_is_in(prop).first().and_then(|v| self.get(v.1)).map(|a| a.pos);
            match at.and_then(|at| self.the_thing(prop, at)) {
                // (it is not there any more, or there is nobody left in it, or nobody looks)
                None => { self.heads.busy.forward.remove(&prop); }
                Some(q) => if !self.is_to(prop, "passed") { self.does(&q, f.place, "passed", f.by, 0.0, Vec3::ZERO); }
            }
        }
    }
    /// It is theirs now. It is punched, and the slip goes into the drawer; and they go over and take it out with their own hands.
    pub(super) fn is_sold(&mut self, a: &mut Live, id: Id) {
        let Some(Berth::Set(prop, place)) = self.soc.p(id).droid.as_ref().map(|d| d.berth) else { return };
        let Some(at) = self.get(id).map(|b| b.pos) else { return };
        if let Some(q) = self.the_thing(prop, at).filter(|q| q.kind == p::HEAD_SHELF) {
            let mut w = Wish { at: a.eye(), ..Wish::new("sold", place, 0) };
            if self.soc.p(id).perch.as_ref().is_none_or(|k| k.mute < 0.7) { w.after.push(After::Says(self.a_word(id, a.id, "rack", "sold"), 0.45)) }
            self.does_so(&q, w);
        }
        self.heads.busy.paid.push((a.id, id, self.time + 60.0));
        a.plan.insert(1.min(a.plan.len()), Step::Bear { who: id, what: Bear::Home });
    }
    /// The same for whoever has bought somebody and has them in their hands at once, as far as the books go: they are punched first, and then it lets go of them (`w`).
    pub(super) fn is_punched_and_let_go(&mut self, q: &Prop, w: Wish) {
        let Some(make) = berths::make_of(q.kind) else { return };
        self.breaks_off(q.id);
        let said = self.soc.p(w.head).perch.as_ref().is_none_or(|k| k.mute < 0.7).then(|| self.a_word(w.head, w.by, "rack", "sold"));
        let first = Wish { head: w.head, at: self.shade(w.by).map_or(Vec3::ZERO, |s| s.eye), after: said.into_iter().map(|l| After::Says(l, 0.45)).collect(), ..Wish::new("sold", w.place, w.by) };
        self.begins_with(q, make, first);
        self.heads.busy.next.push((q.clone(), w));
    }
    /// Whatever it was about is over, and nobody waits for anything of it any more.
    fn breaks_off(&mut self, prop: u32) {
        while let Some(i) = self.heads.busy.now.iter().position(|u| u.doing.prop == prop) {
            let u = self.heads.busy.now.swap_remove(i);
            self.sits_again(&u.moved);
        }
        self.heads.busy.next.retain(|n| n.0.id != prop);
    }
    /// There is somebody in it who has a will of their own, and has not learnt yet to keep that to themselves.
    fn somebody_says_no(&self, q: &Prop) -> bool {
        self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful() && (self.soc.p(v.1).nature().temper.aggro > 0.5 || self.soc.p(v.1).mood.anger > 0.3))
    }
    /// What somebody does who has come for one of those on the rack.
    pub(super) fn steps_to_the_rack(&mut self, a: &Live, l: Place, to: Vec3) -> Vec<Step> {
        if !self.soc.comes_for_one(a.id) || self.soc.arch(l) != crate::civ::arch::RECYCLER {
            return vec![];
        }
        let v = self.soc.takes_a_fancy_to(a.id, l);
        // (the rack on which there is somebody whom they could have)
        let Some(q) = self.find_prop(to, 24.0, |q| q.kind == p::HEAD_SHELF && self.whoever_is_in(q.id).iter().any(|t| v.iter().any(|x| x.1 == t.1))) else { return vec![] };
        vec![Step::Go { to: self.before(&q), ok: 0.7, pace: Pace::Stroll }, Step::Ask { prop: q.id, at: q.pos.into(), what: "choose", of: Vec3::ZERO }]
    }
    /// At the till, with a coin in the hand. (What it comes to is written in the books when they have done with being there, as it is for everybody whom
    /// nobody sees: here it is only handed over.)
    pub(super) fn pays_at(&mut self, a: &mut Live, prop: u32, at: Vec3, price: f32, dt: f32) -> bool {
        self.turn(a, yaw_of(at - a.pos), dt);
        let further = self.further(a.id, prop, "sale", dt);
        let (t, long) = further.unwrap_or((0.0, 0.0));
        let mut long = long;
        if further.is_none() {
            let Some(q) = self.the_thing(prop, at) else { return true };
            // (some want to know first what that comes to: whoever has not much, or looks at every coin)
            if !self.heads.busy.asked.contains_key(&(prop, a.id)) {
                let p = self.soc.p(a.id);
                let careful = 0.12 + if p.coins < price * 4.0 { 0.25 } else { 0.0 } + if p.has_tag("thrifty") || p.has_tag("sceptical") { 0.2 } else { 0.0 };
                self.heads.busy.asked.insert((prop, a.id), ("price", 0, self.time));
                if hash01(self.soc.seed, &[a.id as i64, prop as i64, self.soc.clock.t as i64, 0x9A1C]) < careful {
                    a.plan.push_front(Step::Ask { prop, at, what: "price", of: Vec3::ZERO });
                    return false;
                }
            }
            // (whoever has been sent has somebody else's money with them)
            let sent = self.soc.p(a.id).droid.as_ref().is_some_and(|d| d.owner != 0 || d.firm.is_some());
            let enough = sent || self.soc.p(a.id).coins >= price;
            let odd = hash01(self.soc.seed, &[a.id as i64, prop as i64, self.soc.clock.t as i64, 0x7A]);
            let what = if !enough || odd < 0.05 { "short" } else { "sale" };
            let Some(secs) = self.asks_for(a.id, &q, what, price, None) else { return true };
            long = secs;
            let here = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
            let since = self.soc.errands[a.id as usize].as_ref().filter(|e| e.lot == here).map(|e| e.set_out);
            if let Some(t) = since {
                self.heads.busy.squared.insert(a.id, t);
            } else if what == "sale" {
                // (a trifle, in passing: what it comes to changes hands here, and it is in the books of the shop. Whatever somebody has come about is settled when they are through with it)
                if let Some(f) = here.and_then(|l| self.soc.lots.get_mut(&l)) {
                    (f.coins, f.took, f.calls) = (f.coins + price, f.took + price, f.calls + 1);
                    self.soc.p_mut(a.id).coins -= price;
                }
            }
            self.takes_their_stand(a.id, prop, "sale", long);
            (a.hold, a.act, a.tgt, a.rate) = ([0, COIN], Act::Place, Some(at + Vec3::Y * 1.05), 1.0);
        }
        a.focus = Focus { at: at + Vec3::Y * 1.3, who: 0, pull: 1.1, until: self.time + 0.3 };
        // (until it has been taken out of the palm; and if that has waited for somebody else, until it is their turn)
        let taken = self.heads.busy.now.iter().find(|u| u.doing.prop == prop && u.doing.by == a.id).map(|u| u.doing.t >= u.holds);
        if a.hold[1] == COIN && (taken == Some(true) || taken.is_none() && t > 1.3 && !self.heads.busy.next.iter().any(|n| n.0.id == prop && n.1.by == a.id)) {
            (a.hold, a.act, a.tgt) = ([0; 2], Act::None, None);
        }
        let over = t >= long;
        if over {
            (a.act, a.tgt, a.hold) = (Act::None, None, [0; 2]);
            self.heads.busy.stands.remove(&a.id);
        }
        over
    }
    /// The till within a few steps of a counter, with somebody awake in it.
    pub(super) fn till_by(&self, at: Vec3) -> Option<Prop> {
        self.about(at, 8.0, 2.5, |q| q.kind == p::HEAD_TILL).into_iter().find(|q| self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful()))
    }
    /// Something has been taken, and there is somebody in the till who cannot go after it.
    pub(super) fn the_till_has_seen_it(&mut self, by: Id, seen: &[Id]) {
        let at = self.stands_at(by);
        let lot = |s: &Stage, q: Vec3| s.soc.land.lot_at(q.x.floor() as i32, q.z.floor() as i32);
        // (whoever is under a glass can only turn to the door that they went out by, and stay like that)
        let glass = self.about(at, 9.0, 2.5, |q| q.kind == p::HEAD_BELL).into_iter().find(|q| lot(self, q.pos.into()) == lot(self, at) && self.whoever_is_in(q.id).iter().any(|v| seen.contains(&v.1)));
        if let Some(q) = glass {
            let door = lot(self, at).map_or(at, |l| Vec3::from(self.soc.entry(l)) + Vec3::Y * 1.4);
            self.does(&q, 0, "witness", 0, 0.0, door);
        }
        let Some(q) = self.till_by(at).filter(|q| lot(self, q.pos.into()) == lot(self, at)) else { return };
        if self.whoever_is_in(q.id).iter().any(|v| seen.contains(&v.1)) {
            self.asks_for(by, &q, "thief", 0.0, Some(at + Vec3::Y));
        }
    }
    /// A cart has run into the post at a crossing, with somebody up there who had both arms out. One of them hangs by a cord; and it takes the other a while to
    /// set it back, and to hold it there until it stays.
    pub(in crate::life) fn has_not_stopped_for_it(&mut self, at: Vec3, speed: f32, by: Id) {
        if speed < 4.0 {
            return;
        }
        let Some(q) = self.about(at, 1.7, 3.0, |q| q.kind == p::HEAD_SIGNAL).into_iter().next() else { return };
        let Some((place, id)) = self.whoever_is_in(q.id).first().copied().filter(|_| !self.is_to(q.id, "hit")) else { return };
        self.does(&q, place, "hit", 0, speed, at);
        let (now, town, up) = (self.soc.clock.t, self.soc.p(id).town, self.soc.p(id).wakeful());
        if let Some(d) = self.soc.p_mut(id).droid.as_deref_mut() { d.head.wear = d.head.wear.saturating_add(4) }
        if up {
            if let Some(a) = self.get_mut(id) { a.feel("pain", 0.5); a.feel("fear", 0.6) }
            if by != 0 {
                let q = self.soc.p_mut(id);
                let t = q.tie_mut(by, now);
                (t.like, t.fear) = ((t.like - 0.25).max(-1.0), (t.fear + 0.2).min(1.0));
                q.remember(Memory { when: now, act: Deed::Hit, by, to: id, place: town, feel: -0.4, sure: 1.0, from: 0, note: String::new() });
            }
            self.cues(id, Cue::Struck, 0);
        }
    }
    /// The till at which one pays for what one has had there: the one by the counter, or, if there is none so near, one further off on the same floor of the same house.
    fn where_one_pays(&self, at: Vec3) -> Option<Prop> {
        let lot = |q: Vec3| self.soc.land.lot_at(q.x.floor() as i32, q.z.floor() as i32);
        self.till_by(at).or_else(|| {
            let l = lot(at)?;
            let far = |q: &Prop| (Vec3::from(q.pos) - at).length();
            self.about(at, 20.0, 2.5, |q| q.kind == p::HEAD_TILL).into_iter().filter(|q| lot(q.pos.into()) == Some(l) && self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful())).min_by(|a, b| far(a).total_cmp(&far(b)))
        })
    }
    /// Where it costs something to come in, one pays at the till, if there is somebody in it.
    pub(super) fn steps_to_come_in(&mut self, l: Place, to: Vec3) -> Vec<Step> {
        let fee = super::trade::fee(self.soc.arch(l));
        if fee <= 0.0 { return vec![] }
        self.steps_to_the_till(to, fee)
    }
    /// What a customer does about it who has been served: over to the till, and pays.
    pub(super) fn steps_to_the_till(&mut self, at: Vec3, price: f32) -> Vec<Step> {
        let Some(q) = self.where_one_pays(at) else { return vec![] };
        let to = self.before(&q);
        vec![Step::Go { to, ok: 0.5, pace: Pace::Stroll }, Step::Pay { prop: q.id, at: q.pos.into(), price }]
    }
    /// Whoever has been told by somebody in a post on the corner where that is goes there first, and has it pointed out to them. (They were told it in the
    /// books, and at that hour: this is how.)
    pub(super) fn steps_to_the_post(&mut self, a: &Live, l: Place) -> Vec<Step> {
        let q = self.soc.p(a.id);
        let Some((from, when)) = q.place(l).map(|h| (h.from, h.when)) else { return vec![] };
        let fresh = from != 0 && self.soc.clock.t - when < 90.0 && self.soc.trade_there(from) == Some(Trade::Answer);
        let Some(Berth::Set(prop, _)) = self.soc.p(from).droid.as_ref().map(|d| d.berth).filter(|_| fresh) else { return vec![] };
        let near = Vec3::from(self.soc.p(from).at);
        if (near - a.pos).length() > 60.0 {
            return vec![];
        }
        let Some(q) = self.the_thing(prop, near) else { return vec![] };
        let (to, of) = (self.before(&q), Vec3::from(self.soc.entry(l)));
        vec![Step::Go { to, ok: 0.6, pace: Pace::Walk }, Step::Ask { prop, at: q.pos.into(), what: "way", of }]
    }
    /// Visitors ring, where there is somebody beside the door whose work that is.
    pub(super) fn steps_to_the_bell(&mut self, a: &Live, l: Place) -> Vec<Step> {
        if self.soc.p(a.id).home.is_some_and(|h| (h.town, h.lot) == l) {
            return vec![];
        }
        let door = Vec3::from(self.soc.entry(l));
        let Some(q) = self.about(door, 4.5, 3.5, |q| q.kind == p::DOOR_NICHE).into_iter().find(|q| self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful())) else { return vec![] };
        let to = self.before(&q);
        vec![Step::Go { to, ok: 0.9, pace: Pace::Walk }, Step::Ask { prop: q.id, at: q.pos.into(), what: "answer", of: Vec3::ZERO }]
    }

    /// One thing more before they go. Whoever has had something there, or has come in where that costs something, and has not paid yet, goes by the till, if there is somebody in it; and of those who leave a house in which
    /// somebody keeps the files some ask them something first, or have them file it: whoever works there, a stranger, whoever has come to read. Once for each time they have come. True, if there is something.
    pub(super) fn before_they_go(&mut self, a: &mut Live) -> bool {
        use super::mind::Goal;
        let Some((goal, l, set_out)) = self.soc.errands[a.id as usize].as_ref().filter(|e| a.arrived && !e.haste).and_then(|e| Some((e.goal, e.lot?, e.set_out))) else { return false };
        if self.heads.busy.squared.get(&a.id) == Some(&set_out) {
            return false;
        }
        self.heads.busy.squared.insert(a.id, set_out);
        let p = self.soc.p(a.id);
        let free = a.react.is_none() && a.chat.is_none() && !a.busy_with_you && !a.posed && a.bound == Bound::Free && a.hands > 0 && a.ride.is_none() && a.lay.is_none() && p.plight.is_none() && p.word.is_none();
        if !free || !p.adult(&self.soc.clock) || p.home.is_some_and(|h| (h.town, h.lot) == l) {
            return false;
        }
        let works = self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&a.id));
        let price = match goal { _ if works => 0.0, Goal::Eat => 4.0, Goal::Drink | Goal::Drinkup => 2.0, Goal::Shop | Goal::Arm => 5.0, Goal::Refit | Goal::Heal => 6.0, Goal::Fun | Goal::Wash => super::trade::fee(self.soc.arch(l)), _ => 0.0 };
        let asks = if works { 0.4 } else if matches!(goal, Goal::Read | Goal::Learn) { 0.4 } else { 0.2 } + if p.town != l.0 { 0.3 } else { 0.0 };
        let kind = if price > 0.0 { p::HEAD_TILL } else if hash01(self.soc.seed, &[a.id as i64, l.1 as i64, set_out as i64, 0x60E5]) < asks { p::HEAD_CRADLE } else { return false };
        let far = |q: &Prop| (Vec3::from(q.pos) - a.pos).length();
        let there = |q: &Prop| self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l) && self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful());
        let Some(q) = self.about(a.pos, 20.0, 2.5, |q| q.kind == kind).into_iter().filter(there).min_by(|x, y| far(x).total_cmp(&far(y))) else { return false };
        self.dismount(a);
        let to = self.before(&q);
        if !self.within_reach(a, to, 0.8, 900) {
            return false;
        }
        let last = if price > 0.0 { Step::Pay { prop: q.id, at: q.pos.into(), price } } else { Step::Ask { prop: q.id, at: q.pos.into(), what: self.would_put(a, &q).0, of: Vec3::ZERO } };
        a.halt();
        (a.act, a.tgt, a.t, a.sub, a.hold) = (Act::None, None, 0.0, 0.0, [0; 2]);
        a.plan = [Step::Go { to, ok: 0.6, pace: Pace::Walk }, last].into_iter().collect();
        true
    }
    /// Whoever comes to a scrap works goes past the heap by the gate, and some of them look into it first.
    pub(super) fn some_look_into_the_heap(&mut self, a: &Live, e: &super::mind::Errand, l: Place) -> Vec<Step> {
        let p = self.soc.p(a.id);
        if e.haste || self.soc.arch(l) != crate::civ::arch::RECYCLER || !p.adult(&self.soc.clock) || p.post.is_some_and(|w| (w.town, w.lot) == l) {
            return vec![];
        }
        let likely = 0.3 + if p.has_tag("curious") || p.has_tag("goth") { 0.25 } else { 0.0 };
        if hash01(self.soc.seed, &[a.id as i64, l.1 as i64, e.set_out as i64, 0x4EA9]) >= likely {
            return vec![];
        }
        let door = Vec3::from(self.soc.entry(l));
        let far = |q: &Prop| (Vec3::from(q.pos) - door).length();
        let Some(q) = self.about(door, 45.0, 4.0, |q| q.kind == p::HEAD_HEAP).into_iter().min_by(|x, y| far(x).total_cmp(&far(y))) else { return vec![] };
        vec![Step::Go { to: self.before(&q), ok: 0.8, pace: Pace::Walk }, Step::Ask { prop: q.id, at: q.pos.into(), what: "look", of: Vec3::ZERO }]
    }
    /// And whoever comes to a house that is open to everybody, and has somebody in the box beside its door: some of them ring first, and ask who is there. (Strangers, and whoever knows whoever is in the box; and nobody who has
    /// something on their heels.)
    pub(super) fn some_ring_first(&mut self, a: &Live, e: &super::mind::Errand, l: Place) -> Vec<Step> {
        let id = a.id;
        let theirs = self.soc.p(id).post.is_some_and(|w| (w.town, w.lot) == l) || self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&id));
        if theirs || e.haste || ARCHES[self.soc.arch(l) as usize].cat == Cat::Home || !self.soc.p(id).adult(&self.soc.clock) || !self.soc.attended(l) {
            return vec![];
        }
        let v = self.steps_to_the_bell(a, l);
        let Some(Step::Ask { prop, .. }) = v.last() else { return vec![] };
        let knows = self.whoever_is_in(*prop).first().and_then(|w| self.soc.p(id).tie(w.1)).map_or(0.0, |t| t.known);
        let sees = matches!(e.goal, super::mind::Goal::Visit | super::mind::Goal::Chat | super::mind::Goal::Court);
        let likely = 0.18 + 0.4 * knows + if self.soc.p(id).town != l.0 { 0.25 } else { 0.0 } + if sees { 0.5 } else { 0.0 };
        if hash01(self.soc.seed, &[id as i64, *prop as i64, e.set_out as i64, 0xB311]) < likely { v } else { vec![] }
    }
    /// Whoever comes to a house in which somebody keeps the files may want to know something first: where a book stands, whether somebody is still in town, what the house takes in a week. Most of those who come to read or to learn; a
    /// stranger; and of the others whoever is curious.
    pub(super) fn steps_to_the_files(&mut self, a: &mut Live, e: &super::mind::Errand, l: Place, to: Vec3) -> Vec<Step> {
        use super::mind::Goal;
        let p = self.soc.p(a.id);
        let theirs = self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&a.id)) || p.home.is_some_and(|h| (h.town, h.lot) == l);
        if theirs || e.haste || !p.adult(&self.soc.clock) || matches!(e.goal, Goal::Work | Goal::Sleep | Goal::Relieve | Goal::Wash | Goal::Report | Goal::Steal | Goal::Hide | Goal::Guard | Goal::Captive) {
            return vec![];
        }
        let likely = if matches!(e.goal, Goal::Read | Goal::Learn) { 0.6 } else { 0.14 } + if p.town != l.0 { 0.3 } else { 0.0 } + if p.has_tag("curious") || p.has_tag("bookish") { 0.15 } else { 0.0 };
        if hash01(self.soc.seed, &[a.id as i64, l.1 as i64, e.set_out as i64, 0xF11E]) >= likely {
            return vec![];
        }
        let far = |q: &Prop| (Vec3::from(q.pos) - to).length();
        let Some(q) = self.about(to, 16.0, 2.5, |q| q.kind == p::HEAD_CRADLE).into_iter().filter(|q| self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l) && self.whoever_is_in(q.id).iter().any(|v| self.soc.p(v.1).wakeful())).min_by(|a, b| far(a).total_cmp(&far(b))) else { return vec![] };
        let what = if self.soc.p(a.id).town != l.0 || matches!(e.goal, Goal::Read | Goal::Learn) { "find" } else { self.would_put(a, &q).0 };
        vec![Step::Go { to: self.before(&q), ok: 0.7, pace: Pace::Walk }, Step::Ask { prop: q.id, at: q.pos.into(), what, of: Vec3::ZERO }]
    }

    // ------------------------------------------------------------------------------------ what they think of by themselves

    /// Once a second: whom is there to look after, and who has been left in the dark?
    fn whom_to_look_after(&mut self) {
        let now = self.time;
        self.heads.busy.asked.retain(|_, v| now - v.2 < 300.0);
        self.heads.busy.minded.retain(|_, t| *t > now);
        self.heads.busy.spoke.retain(|_, t| *t > now);
        let v: Vec<(Id, u32, u8, Vec3)> = self.live.iter().flatten().filter(|a| a.lay.is_some()).filter_map(|a| match self.soc.p(a.id).droid.as_ref()?.berth { Berth::Set(q, i) => Some((a.id, q, i, a.pos)), _ => None }).collect();
        let hour = self.soc.clock.hour();
        for (id, prop, place, at) in v {
            let trade = self.soc.trade_there(id);
            self.has_gone_out_or_come_on(id, prop, place);
            self.is_put_out_for_the_night(id, at);
            if !self.soc.p(id).wakeful() {
                let frame = self.soc.p(id).perch.as_ref().is_some_and(|k| k.kind == Some(p::WAKING_FRAME));
                if frame || trade.is_some_and(|t| t.work()) { self.somebody_finds_the_switch(id, prop, at, hour) }
                continue;
            }
            self.somebody_stops_at_it(prop, at);
            self.somebody_sees_to_it(prop, at);
            self.somebody_comes_in_for_it(id, prop, at);
            match trade {
                Some(Trade::Light) if self.is_about(prop).is_none() => self.looks_after_somebody(id, prop, place, at),
                Some(Trade::Door) => {
                    self.is_in_to_nobody(id, at);
                    self.somebody_comes_home(id, prop, place, at);
                }
                Some(Trade::Show) => self.somebody_winds_it(id, prop, at, hour),
                Some(Trade::Wait) => {
                    self.marked_down(id, prop, place, at);
                    self.settles_as_somebody_goes_by(id, prop, place, at);
                }
                _ => {}
            }
        }
        self.nobody_has_come_back_for_them();
        // ---- what has been paid for, and nobody has come for: whoever bought it has it all the same
        let paid = std::mem::take(&mut self.heads.busy.paid);
        for (who, id, until) in paid {
            let there = self.soc.p(id).alive() && self.soc.p(id).droid.as_ref().is_some_and(|d| d.owner == who && matches!(d.berth, Berth::Set(..)));
            if !there { continue }
            if now < until && self.at.contains_key(&who) {
                self.heads.busy.paid.push((who, id, until));
                continue;
            }
            self.dismiss(id);
            let mut r = Rng::new(hash(self.soc.seed, &[who as i64, id as i64, 0x7AB1]));
            self.soc.takes_home(who, id, &mut r);
        }
    }
    /// The figures under somebody's chin have gone down since it was last looked at: that is done figure by figure, and they are there while it is.
    fn marked_down(&mut self, id: Id, prop: u32, place: u8, at: Vec3) {
        if self.soc.p(id).perch.as_ref().is_none_or(|k| k.kind != Some(p::HEAD_SHELF)) {
            return;
        }
        // (the first price there is on somebody is no less than any before it)
        let Some(p) = self.soc.asked_for_them(id) else { self.heads.busy.tickets.remove(&id); return };
        let was = *self.heads.busy.tickets.entry(id).or_insert(p);
        if p < was {
            if self.is_about(prop).is_some() { return }
            if let Some(q) = self.the_thing(prop, at) { self.does(&q, place, "price", 0, p, Vec3::ZERO); }
            if let Some(a) = self.get_mut(id) { a.feel("sadness", 0.25) }
        }
        self.heads.busy.tickets.insert(id, p);
    }
    /// It has gone out, or has come on again, and nobody has been seen to put a hand to it: the cell has run down, or somebody has seen to that in the books. In sight that is something to be seen
    /// all the same. (What has become of somebody while nobody was looking is not acted out when somebody comes by.)
    fn has_gone_out_or_come_on(&mut self, id: Id, prop: u32, place: u8) {
        let on = self.soc.p(id).droid.as_ref().is_some_and(|d| d.on);
        let was = self.heads.busy.burns.insert(id, (on, self.time));
        if was.is_none_or(|w| w.0 == on || self.time - w.1 > 3.0) {
            return;
        }
        let b = &self.heads.busy;
        let seen = b.now.iter().filter(|u| u.doing.prop == prop).map(|u| (u.doing.place, u.doing.what)).chain(b.next.iter().filter(|n| n.0.id == prop).map(|n| (n.1.place, n.1.what))).any(|x| x.0 == place && matches!(x.1, "wake" | "dark" | "in" | "thrown"));
        if !seen {
            self.switched_in_there(0, id, on);
        }
    }
    /// Somebody goes past close by, and it shifts: something rolls a hand's breadth. (Once for each of them, and not for every step.)
    fn settles_as_somebody_goes_by(&mut self, id: Id, prop: u32, place: u8, at: Vec3) {
        if self.soc.p(id).perch.as_ref().is_none_or(|k| k.kind != Some(p::HEAD_HEAP)) || self.is_about(prop).is_some() {
            return;
        }
        // (whoever lies there with it has seen the same feet)
        let by = self.near(at, 2.6).filter(|s| !s.head && matches!(s.kind, Being::Person | Being::You) && s.vel.length() > 0.5 && (s.pos.y - at.y).abs() < 2.0).map(|s| s.id).find(|w| !self.heads.busy.minded.contains_key(&(prop, *w)));
        let (Some(by), Some(q)) = (by, self.the_thing(prop, at)) else { return };
        self.heads.busy.minded.insert((prop, by), self.time + 40.0);
        self.does(&q, place, "settle", by, 0.0, Vec3::ZERO);
    }
    /// There are evenings on which somebody is in to nobody, and there are people who have a reason for that. They go to the box beside the door, and tell it what it is to
    /// say.
    fn is_in_to_nobody(&mut self, id: Id, at: Vec3) {
        let Some(l) = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32).or_else(|| self.soc.p(id).home.map(|h| (h.town, h.lot))) else { return };
        if self.soc.p(id).told.is_some() {
            return;
        }
        let slot = (self.soc.clock.t / 10.0) as i64;
        let who = self.soc.present(l).filter(|i| *i != id && *i > PLAYER && self.soc.p(*i).home.is_some_and(|h| (h.town, h.lot) == l) && !self.soc.p(*i).made() && self.soc.p(*i).adult(&self.soc.clock)).find(|i| {
            let q = self.soc.p(*i);
            let want = 0.05 * (q.wanted / 40.0).min(1.0) + 0.02 * (q.crowded - 0.75).max(0.0) * 4.0 + 0.02 * (q.mood.shame + q.mood.grief - 0.8).max(0.0);
            want > 0.002 && hash01(self.soc.seed, &[*i as i64, id as i64, slot, 0x407]) < want
        });
        let Some(who) = who else { return };
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        if a.react.is_none() && a.chat.is_none() && !a.busy_with_you && !a.anchored && !a.plan.iter().take(2).any(|s| s.firm()) && self.soc.rank_with(who, id) >= super::sayso::Rank::House {
            self.goes_and_tells(&mut a, id, super::sayso::Order::NotIn);
        }
        self.live[i] = Some(a);
    }
    /// Whoever lives in the house and comes home to it is somebody whom the box beside the door knows: it does not ask who that is, and nobody has to come down.
    fn somebody_comes_home(&mut self, id: Id, prop: u32, place: u8, at: Vec3) {
        if self.is_about(prop).is_some() {
            return;
        }
        let Some(l) = self.soc.p(id).home.map(|h| (h.town, h.lot)) else { return };
        let who = self.near(at, 3.4).filter(|s| s.kind == Being::Person && !s.head && !s.down && s.vel.length() > 0.4 && s.vel.dot(at - s.pos) > 0.0 && (s.pos.y - at.y).abs() < 2.5).map(|s| s.id).find(|w| self.soc.p(*w).home.is_some_and(|h| (h.town, h.lot) == l));
        // (it is whoever is in there who has seen them; what they thought themselves when they came past is another matter)
        let Some(who) = who.filter(|w| self.has_not_thought_of(id, *w, 90.0)) else { return };
        let Some(q) = self.the_thing(prop, at) else { return };
        self.does_so(&q, Wish { after: vec![After::Cries(Cue::Greets, 0.5)], ..Wish::new("friend", place, who) });
    }
    /// What is under a glass bell has to be wound. Somebody of the house does it, once a day, when they come past.
    fn somebody_winds_it(&mut self, id: Id, prop: u32, at: Vec3, hour: f32) {
        let day = (self.soc.clock.t / crate::time::DAY).floor() as i64;
        if !(7.5..21.0).contains(&hour) || self.heads.busy.wound.get(&prop) == Some(&day) || self.is_about(prop).is_some() || self.live.iter().flatten().any(|a| a.plan.iter().any(|s| matches!(s, Step::Ask { prop: q, .. } if *q == prop))) {
            return;
        }
        let Some(l) = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32).or_else(|| self.soc.p(id).home.map(|h| (h.town, h.lot))) else { return };
        let theirs = |s: &Self, w: Id| { let p = s.soc.p(w); p.adult(&s.soc.clock) && (p.home.is_some_and(|h| (h.town, h.lot) == l) || s.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&w))) };
        let who = self.near(at, 9.0).filter(|s| s.kind == Being::Person && !s.head && !s.down && (s.pos.y - at.y).abs() < 2.5).map(|s| s.id).find(|w| theirs(self, *w) && self.get(*w).is_some_and(|a| a.hands > 0 && self.has_a_moment(a)));
        let Some(who) = who.filter(|w| self.has_not_thought_of(id, *w, 60.0)) else { return };
        let Some(q) = self.the_thing(prop, at) else { return };
        self.goes_and_has_it_do(who, &q, "wind");
    }
    /// Whoever works or lives where such a thing stands has something to do about it now and then: looks something up or files it, counts what is in the drawer, tries a face in the frame, takes a cloth to the glass, goes over those on
    /// a rack, turns over what lies in a heap. One of them, every half hour or every other hour, whoever is nearest and can be spared; and whoever has been at their bench goes back to it. (It is looked at once a second for those that are
    /// near, and what is not due yet costs nothing.)
    fn somebody_sees_to_it(&mut self, prop: u32, at: Vec3) {
        let now = self.soc.clock.t;
        if self.heads.busy.due.get(&prop).is_some_and(|t| now < *t) || self.is_about(prop).is_some() {
            return;
        }
        let Some(q) = self.the_thing(prop, at) else { return };
        // (how often, in hours, and from how far off)
        let (every, far) = match q.kind { p::HEAD_CRADLE => (0.4, 16.0), p::WAKING_FRAME => (1.0, 18.0), p::HEAD_BELL => (3.0, 11.0), p::HEAD_HEAP => (1.6, 18.0), p::HEAD_SHELF => (2.2, 11.0), p::HEAD_TILL => (3.0, 9.0), _ => return };
        let dice = hash01(self.soc.seed, &[prop as i64, now as i64, 0xD0E]) as f64;
        // (whoever has only just come near does not find all of them being seen to at once)
        if !self.heads.busy.due.contains_key(&prop) {
            self.heads.busy.due.insert(prop, now + every * (0.1 + 0.8 * dice) * crate::time::HOUR);
            return;
        }
        let foot = Vec3::from(q.pos);
        let l = self.soc.land.lot_at(foot.x.floor() as i32, foot.z.floor() as i32);
        // (nobody counts out the till in the middle of the day)
        let shuts = l.is_some_and(|l| self.soc.keeps_open(l, now) && !self.soc.keeps_open(l, now + 1.2 * crate::time::HOUR));
        if q.kind == p::HEAD_TILL && !shuts {
            self.heads.busy.due.insert(prop, now + 0.2 * crate::time::HOUR);
            return;
        }
        let theirs = |s: &Self, w: Id| match l {
            Some(l) => s.soc.p(w).home.is_some_and(|h| (h.town, h.lot) == l) || s.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&w)),
            // (what lies on ground that is nobody's is anybody's to go through)
            None => matches!(s.soc.p(w).role, Role::Beggar | Role::Wanderer | Role::Mechanic | Role::Labourer | Role::Trader | Role::Caretaker) || s.soc.p(w).has_tag("curious"),
        };
        let mut v: Vec<(f32, Id)> = self.near(foot, far).filter(|s| s.kind == Being::Person && !s.head && !s.down && (s.pos.y - foot.y).abs() < 2.5).map(|s| ((s.pos - foot).length(), s.id)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let who = v.into_iter().map(|v| v.1).find(|w| self.soc.p(*w).adult(&self.soc.clock) && theirs(self, *w) && self.get(*w).is_some_and(|a| a.hands > 0 && self.can_be_spared(a)));
        let Some(who) = who.filter(|_| !self.somebody_is_on_their_way(prop)) else {
            // (a few minutes later there may be somebody)
            self.heads.busy.due.insert(prop, now + 0.05 * crate::time::HOUR);
            return;
        };
        // (they may not get there: then it is somebody's an hour later)
        self.heads.busy.due.insert(prop, now + every * (0.6 + 0.8 * dice) * crate::time::HOUR);
        let to = self.before(&q);
        let Some(mut a) = self.at.get(&who).copied().and_then(|i| self.live[i].take()) else { return };
        let what = self.would_put(&mut a, &q).0;
        let gets_there = self.within_reach(&a, to, 0.8, 700);
        let i = self.at[&who];
        self.live[i] = Some(a);
        if gets_there { self.goes_and_has_it_do(who, &q, what) }
    }
    /// And whoever comes past outside, or stands about there, and has a moment, remembers something: steps into the shop for some trifle and pays for it, goes in to ask the terminal, or rings and asks whether so-and-so is at home. One of
    /// them, every half hour or hour, if the house is open; and then they go on with what they were about. (`somebody_stops_at_it` is for those who stand before it already.)
    fn somebody_comes_in_for_it(&mut self, id: Id, prop: u32, at: Vec3) {
        const OUTSIDE: u32 = 1 << 31;
        let (now, key) = (self.soc.clock.t, prop | OUTSIDE);
        if self.heads.busy.due.get(&key).is_some_and(|t| now < *t) || self.is_about(prop).is_some() {
            return;
        }
        let Some(q) = self.the_thing(prop, at) else { return };
        let every = match q.kind { p::HEAD_TILL => 0.5, p::HEAD_CRADLE => 0.8, p::DOOR_NICHE => 0.8, _ => return };
        let dice = hash01(self.soc.seed, &[prop as i64, now as i64, 0x0D5]) as f64;
        let first = !self.heads.busy.due.contains_key(&key);
        // (a few minutes later there may be somebody; and whoever has only just come near does not find everybody going in at once)
        self.heads.busy.due.insert(key, now + if first { every * (0.1 + 0.8 * dice) } else { 0.05 } * crate::time::HOUR);
        if first {
            return;
        }
        let Some(l) = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).or_else(|| self.soc.p(id).home.map(|h| (h.town, h.lot))) else { return };
        let home = ARCHES[self.soc.arch(l) as usize].cat == Cat::Home;
        if q.kind != p::DOOR_NICHE && (home || !self.soc.keeps_open(l, now) || self.soc.arch(l) == crate::civ::arch::RECYCLER) || self.somebody_is_on_their_way(prop) {
            return;
        }
        let door = Vec3::from(self.soc.entry(l));
        let knows = |s: &Self, w: Id| s.soc.p(w).ties.iter().any(|t| t.known > 0.15 && t.who != id && s.soc.p(t.who).home.is_some_and(|h| (h.town, h.lot) == l) && !s.soc.p(t.who).prone());
        let mut v: Vec<(f32, Id)> = self.near(door, 34.0).filter(|s| s.kind == Being::Person && !s.head && !s.down && (s.pos.y - door.y).abs() < 2.5).map(|s| ((s.pos - door).length(), s.id)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let there = v.into_iter().map(|v| v.1).filter(|w| {
            let o = self.soc.p(*w);
            // (whoever lives or works there, or is on the way there on some errand, comes by it anyway)
            let theirs = o.home.is_some_and(|h| (h.town, h.lot) == l) || self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(w)) || self.soc.errands[*w as usize].as_ref().is_some_and(|e| e.lot == Some(l));
            let wants = match q.kind { p::HEAD_TILL => o.coins >= 4.0, p::DOOR_NICHE => knows(&*self, *w), _ => true };
            !theirs && wants && o.adult(&self.soc.clock) && !self.heads.busy.asked.contains_key(&(prop, *w)) && self.get(*w).is_some_and(|a| a.hands > 0 && self.has_a_moment(a) && !a.plan.iter().any(|s| matches!(s, Step::Pay { .. } | Step::Ask { .. })))
        }).take(if q.kind == p::HEAD_CRADLE { 1 } else { 3 }).collect::<Vec<Id>>();
        let to = self.before(&q);
        // (the files are mostly some floors up: as far as somebody looks for their way who walks it)
        let most = if q.kind == p::HEAD_CRADLE { 9000 } else { 3000 };
        for who in there {
            let Some(mut a) = self.at.get(&who).copied().and_then(|i| self.live[i].take()) else { continue };
            let goes = self.within_reach(&a, to, 0.8, most);
            if goes {
                let price = (1.0 + 3.0 * a.rng.f32()).round();
                let what = if q.kind == p::HEAD_TILL { Step::Pay { prop, at: q.pos.into(), price } } else { Step::Ask { prop, at: q.pos.into(), what: self.would_put(&mut a, &q).0, of: Vec3::ZERO } };
                a.halt();
                (a.act, a.tgt, a.t, a.sub, a.hold) = (Act::None, None, 0.0, 0.0, [0; 2]);
                a.plan.push_front(what);
                a.plan.push_front(Step::Go { to, ok: 0.7, pace: Pace::Walk });
            }
            let i = self.at[&who];
            self.live[i] = Some(a);
            if goes {
                self.heads.busy.due.insert(key, now + every * (0.6 + 0.8 * dice) * crate::time::HOUR);
                return;
            }
        }
    }
    /// Whoever has a moment; and whoever is at their work, if there is nobody before them who waits for something.
    fn can_be_spared(&self, a: &Live) -> bool {
        if self.has_a_moment(a) { return true }
        let q = self.soc.p(a.id);
        let free = a.lay.is_none() && a.ride.is_none() && !a.anchored && !a.posed && a.bound == Bound::Free && a.react.is_none() && a.chat.is_none() && a.say.is_none() && !a.busy_with_you;
        // (in a scrap works everybody has a lever, and nobody else to hold it)
        let at_work = matches!(a.plan.front(), Some(Step::Stay(Stay::Bench | Stay::Serve | Stay::Patrol | Stay::Tend))) && q.post.is_none_or(|w| self.soc.arch((w.town, w.lot)) != crate::civ::arch::RECYCLER);
        let waits = |s: &Shade| s.id == PLAYER || self.get(s.id).is_some_and(|b| b.plan.iter().take(3).any(|x| matches!(x, Step::Order { of, .. } if *of == a.id)));
        free && at_work && q.plight.is_none() && q.role != Role::Stock && !self.near(a.pos, 2.6).any(|s| s.id != a.id && waits(s))
    }
    /// Is somebody about to go up to it?
    fn somebody_is_on_their_way(&self, prop: u32) -> bool {
        self.live.iter().flatten().any(|o| o.plan.iter().take(4).any(|s| matches!(s, Step::Handle { id, .. } | Step::Ask { prop: id, .. } | Step::Pay { prop: id, .. } if *id == prop)))
    }
    /// Alone, drunk, limping, or with somebody behind them: there is not much that one can do about that from up there, but there is something.
    fn looks_after_somebody(&mut self, id: Id, prop: u32, place: u8, at: Vec3) {
        let Some(q) = self.the_thing(prop, at).filter(|q| q.fill > 0.5) else { return };
        let foot = Vec3::from(q.pos);
        let quiet = self.soc.p(id).perch.as_ref().is_some_and(|k| k.mute > 0.7);
        if quiet {
            // (lit, and not once looks down)
            return;
        }
        let there: Vec<Shade> = self.near(foot, 11.0).filter(|s| !s.head && !s.down && matches!(s.kind, Being::Person | Being::You) && (s.pos.y - foot.y).abs() < 2.5).copied().collect();
        // ---- somebody is looking for something, and it is lying there: from up there one can see that
        let looks = |s: &Shade| s.id == PLAYER || self.get(s.id).is_some_and(|a| matches!(a.plan.front(), Some(Step::Fetch { .. })));
        let far = |a: Vec3, b: Vec3| (a - b).length();
        let lost = there.iter().filter(|s| s.vel.length() < 2.0 && looks(s) && !self.heads.busy.minded.contains_key(&(s.id, id))).find_map(|s| {
            self.things.iter().filter(|t| t.rest && t.age > 2.5 && far(t.pos, foot) < 8.0 && far(t.pos, s.pos) < 4.5).min_by(|a, b| far(a.pos, s.pos).total_cmp(&far(b.pos, s.pos))).map(|t| (s.id, t.pos))
        });
        if let Some((who, at)) = lost {
            self.heads.busy.minded.insert((who, id), self.time + 45.0);
            let mut w = Wish { at, ..Wish::new("keys", place, who) };
            if self.time > self.heads.hush {
                self.heads.hush = self.time + 3.0;
                w.after.push(After::Says(self.a_word(id, who, "lamp", "keys"), 0.45));
            }
            self.does_so(&q, w);
            return;
        }
        let mut best: Option<(f32, Id, f32, Vec3, &'static str)> = None;
        for s in there.iter().filter(|s| s.vel.length() > 0.3) {
            if self.heads.busy.minded.contains_key(&(id, s.id)) {
                continue;
            }
            let b = &self.soc.p(s.id).body;
            let behind = there.iter().find(|o| o.id != s.id && { let d = s.pos - o.pos; d.length() > 1.6 && d.length() < 8.0 && o.vel.dot(d) > 0.5 && s.vel.dot(d) > 0.2 && self.get(s.id).is_some_and(|a| a.tail.0 == o.id && a.tail.1 > 3.0) });
            let alone = there.len() == 1 && !(6.0..21.0).contains(&self.soc.clock.hour());
            let (w, much, why) = if behind.is_some() { (3.0, 1.2, "followed") } else if b.drunk > 0.35 { (2.0, 0.6, "after") } else if b.gait() < 0.75 { (1.6, 0.9, "after") } else if alone { (0.8, 0.9, "after") } else { continue };
            let fond = self.soc.p(id).tie(s.id).map_or(0.0, |t| t.like);
            let at = behind.map_or(s.pos, |o| o.pos);
            if best.is_none_or(|b| w + fond > b.0) { best = Some((w + fond, s.id, much, at, why)) }
        }
        let Some((_, who, much, to, why)) = best else { return };
        self.heads.busy.minded.insert((id, who), self.time + 90.0);
        let mut w = Wish { much, at: to + Vec3::Y * 1.4, ..Wish::new("after", place, who) };
        let dice = hash01(self.soc.seed, &[id as i64, who as i64, (self.time * 3.0) as i64]);
        if dice < if why == "followed" { 0.8 } else { 0.35 } && self.time > self.heads.hush {
            self.heads.hush = self.time + 3.0;
            w.after.push(After::Says(self.a_word(id, who, "lamp", why), 0.45));
        }
        self.does_so(&q, w);
        self.soc.p_mut(id).perch_mut().done += 1;
        self.soc.p_mut(id).need.add("purpose", 0.03);
        self.soc.p_mut(who).need.add("safety", 0.04);
    }
    /// Whoever works there wakes a dark one, once a day; in the street it is whoever goes round with the lamps, at the hour at which they do. (Nobody
    /// touches what is the player's.)
    fn somebody_finds_the_switch(&mut self, id: Id, prop: u32, at: Vec3, hour: f32) {
        let day = (self.soc.clock.t / crate::time::DAY).floor() as i64;
        let d = self.soc.p(id).droid.as_ref();
        // (nor is anybody woken who is not finished yet: `bay.rs`)
        if d.is_none_or(|d| d.on || d.head.broken() || d.owner == PLAYER) || self.heads.busy.woken.get(&id) == Some(&day) || self.soc.being_seen_to(id, None) {
            return;
        }
        let l = self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32);
        if l.is_none() && !(17.0..19.5).contains(&hour) || l.is_some_and(|l| !self.soc.keeps_open(l, self.soc.clock.t)) {
            return;
        }
        let far = if l.is_some() { 14.0 } else { 34.0 };
        let staff = |s: &Stage, i: Id| match l { Some(l) => s.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&i)), None => matches!(s.soc.p(i).role, Role::Caretaker | Role::Guard | Role::Servant | Role::Porter | Role::Mechanic) };
        let who = self.near(at, far).filter(|s| s.kind == Being::Person && !s.head && !s.down).map(|s| ((s.pos - at).length(), s.id)).filter(|v| staff(self, v.1) && self.soc.p(v.1).adult(&self.soc.clock)).filter(|v| self.get(v.1).is_some_and(|a| a.hands > 0 && !a.anchored && a.react.is_none() && a.chat.is_none() && !a.busy_with_you && !a.plan.iter().take(2).any(|s| s.firm()))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1);
        let Some(who) = who else { return };
        let Some(q) = self.the_thing(prop, at) else { return };
        self.heads.busy.woken.insert(id, day);
        self.goes_and_has_it_do(who, &q, "wake");
    }
    /// Whoever waits in one of the frames of a house is put out when it shuts, and somebody wakes them in the morning, when it opens again (`somebody_finds_the_switch`). (Only those that are the
    /// house's own.)
    fn is_put_out_for_the_night(&mut self, id: Id, at: Vec3) {
        let q = self.soc.p(id);
        let own = q.perch.as_ref().is_some_and(|k| k.kind == Some(p::WAKING_FRAME)) && q.droid.as_ref().is_some_and(|d| d.on && d.owner == 0 && d.firm.is_some());
        let shut = own && self.soc.land.lot_at(at.x.floor() as i32, at.z.floor() as i32).is_some_and(|l| !self.soc.keeps_open(l, self.soc.clock.t));
        if shut && !self.soc.being_seen_to(id, None) && self.get(id).is_some_and(|a| a.chat.is_none() && a.say.is_none() && !a.busy_with_you) {
            self.soc.switch_android(id, false, 0);
        }
    }
    /// Has one of them come to somebody's mind before, for these few seconds? (Whoever goes past is thought of once, and not at every step.)
    pub(super) fn has_not_thought_of(&mut self, one: u32, other: u32, secs: f32) -> bool {
        self.heads.busy.minded.insert((one, other), self.time + secs).is_none_or(|t| t <= self.time)
    }
    /// Whoever comes past one of these and has a moment may stop at it: to ask in a post what time it is, to hear for a coin what will become of them, to see who that is under the glass. Whoever works there
    /// looks through those on a rack, or tries a face in the frame once more; and whoever knows the people of a house asks at the door whether they are in. Everybody thinks of it once in passing, and most of
    /// them go on. (How they go about it, and what comes of it, is what it is for anybody who has nothing better to do: `pastime`.)
    fn somebody_stops_at_it(&mut self, prop: u32, at: Vec3) {
        if self.is_about(prop).is_some() || self.heads.busy.next.iter().any(|n| n.0.id == prop) {
            return;
        }
        let Some(q) = self.the_thing(prop, at) else { return };
        let far = match q.kind { p::HEAD_KIOSK | p::HEAD_CRADLE => 7.0, p::FORTUNE_BOX | p::DOOR_NICHE | p::HEAD_HEAP => 6.0, p::HEAD_BELL | p::WAKING_FRAME | p::HEAD_SHELF => 5.0, p::HEAD_TILL => 3.5, _ => return };
        let foot = Vec3::from(q.pos);
        let by: Vec<Id> = self.near(foot, far).filter(|s| s.kind == Being::Person && !s.head && !s.down && (s.pos.y - foot.y).abs() < 2.0 && !self.heads.busy.minded.contains_key(&(prop, s.id))).map(|s| s.id).collect();
        for who in by {
            let Some(mut a) = self.at.get(&who).copied().and_then(|i| self.live[i].take()) else { continue };
            let mut stops = false;
            if self.has_a_moment(&a) {
                self.heads.busy.minded.insert((prop, who), self.time + 180.0);
                let dice = hash01(self.soc.seed ^ 0x570B5, &[prop as i64, who as i64, (self.soc.clock.t / 60.0) as i64]);
                if dice < self.would_stop(who, &q) && !self.somebody_is_on_their_way(prop) {
                    let to = self.before(&q);
                    stops = !self.near(to, 0.75).any(|s| s.id != who && !s.kept && !s.head) && self.within_reach(&a, to, 0.8, 500);
                    if stops {
                        a.halt();
                        self.take_up(&mut a, &q);
                    }
                }
            }
            let i = self.at[&who];
            self.live[i] = Some(a);
            if stops { break }
        }
    }
    /// Somebody who is on their way somewhere, and not in a hurry, or only stands about; who is about nothing, and in nobody's hands.
    fn has_a_moment(&self, a: &Live) -> bool {
        let q = self.soc.p(a.id);
        let free = a.lay.is_none() && a.ride.is_none() && !a.anchored && !a.posed && a.bound == Bound::Free && a.react.is_none() && a.chat.is_none() && a.say.is_none() && !a.busy_with_you;
        free && q.plight.is_none() && q.role != Role::Stock && !q.role.law() && matches!(a.plan.front(), Some(Step::Go { pace: Pace::Walk | Pace::Stroll, .. } | Step::Stay(Stay::Mill | Stay::Watch | Stay::Still | Stay::Alone | Stay::Study))) && !a.plan.iter().take(2).any(|s| s.firm())
    }
    /// How likely it is that somebody stops at one of these who comes past it.
    fn would_stop(&self, who: Id, q: &Prop) -> f32 {
        let p = self.soc.p(who);
        let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
        let staff = l.is_some_and(|l| self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&who)));
        // (in a scrap works everybody has their way to go, and is waited for at the end of it; but for whoever has come to take somebody home)
        // (a heap in the yard is looked into in passing)
        if q.kind != p::HEAD_HEAP && l.is_some_and(|l| self.soc.arch(l) == crate::civ::arch::RECYCLER) && !self.soc.comes_for_one(who) {
            return 0.0;
        }
        let new_here = |s: &Self| s.soc.land.town_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32).is_some_and(|t| t.place != p.town);
        match q.kind {
            p::HEAD_KIOSK => if new_here(self) { 0.6 } else { 0.26 },
            p::FORTUNE_BOX => if p.coins < 1.0 { 0.04 } else if p.has_tag("sceptical") { 0.08 } else { 0.24 },
            p::HEAD_BELL => if p.has_tag("curious") { 0.45 } else { 0.25 },
            p::HEAD_CRADLE => if new_here(self) { 0.5 } else if staff { 0.4 } else { 0.25 },
            // (whoever has something in their hand asks what it is worth. And one lets those pay who have come for that)
            p::HEAD_TILL => if !p.adult(&self.soc.clock) || staff || self.heads.busy.asked.contains_key(&(q.id, who)) { 0.0 } else if self.get(who).is_some_and(|a| a.hold.iter().any(|h| *h != 0)) { 0.3 } else { 0.06 },
            p::HEAD_HEAP => if !p.adult(&self.soc.clock) { 0.0 } else if p.has_tag("curious") || p.has_tag("goth") || matches!(p.role, Role::Beggar | Role::Wanderer | Role::Mechanic | Role::Labourer) { 0.4 } else { 0.1 },
            p::WAKING_FRAME => if staff { 0.45 } else { 0.15 },
            p::HEAD_SHELF => if staff { 0.25 } else { 0.15 },
            p::DOOR_NICHE => if l.is_some_and(|l| p.home.is_none_or(|h| (h.town, h.lot) != l) && p.ties.iter().any(|t| t.known > 0.2 && t.who != q.id && self.soc.p(t.who).home.is_some_and(|h| (h.town, h.lot) == l) && !self.soc.p(t.who).prone())) { 0.4 } else { 0.0 },
            _ => 0.0,
        }
    }
    fn wakes_whoever_is_in(&mut self, a: &mut Live, q: &Prop) -> f32 {
        let Some((place, id)) = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).droid.as_ref().is_some_and(|d| !d.on && !d.head.broken())) else { return 0.0 };
        if self.throw_switch(a.id, id, true).is_err() {
            return 0.0;
        }
        self.is_about(q.id).filter(|d| d.place == place).map_or(2.6, |d| d.long)
    }

    /// Somebody has come with a cloth, for so many seconds: whatever it has for a limb keeps still for it.
    pub(super) fn wiped_where_it_is(&mut self, by: Id, id: Id, secs: f32) {
        let Some(Berth::Set(prop, place)) = self.soc.p(id).droid.as_ref().map(|d| d.berth) else { return };
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.p(id).at), |a| a.pos);
        let Some(q) = self.the_thing(prop, at) else { return };
        self.does(&q, place, if q.kind == p::HEAD_BELL { "dust" } else { "wiped" }, by, secs, Vec3::ZERO);
    }
    /// The same for whoever goes about with a feather and comes to a glass: there is somebody under it.
    pub(super) fn is_dusted(&mut self, by: Id, prop: u32, secs: f32) {
        if let Some((_, id)) = self.whoever_is_in(prop).first().copied() { self.wiped_where_it_is(by, id, secs) }
    }
    /// Somebody whose work it is has come to it: to look something up, to count what is in the drawer, to see to its wires.
    pub(super) fn has_come_about(&mut self, a: &mut Live, prop: u32, at: Vec3, secs: f32) {
        let Some(q) = self.the_thing(prop, at) else { return };
        let what = match q.kind {
            p::HEAD_CRADLE => { let was = self.heads.busy.lately.get(&prop).copied().unwrap_or(""); other_than(was, &["find", "sum", "file", "staff"], &mut a.rng) }
            p::HEAD_TILL => "count",
            _ => "mend",
        };
        let Some((place, id)) = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()) else {
            a.tend.avoid(prop);
            return;
        };
        if what == "mend" {
            self.is_seen_to(a.id, id, &q, place, secs);
        } else {
            self.asks_for(a.id, &q, what, secs, None);
        }
    }
    /// Somebody has put a hand to its switch. In sight that is something to be seen; and it is the limb that goes first.
    pub(super) fn switched_in_there(&mut self, by: Id, id: Id, on: bool) {
        let Some(Berth::Set(prop, place)) = self.soc.p(id).droid.as_ref().map(|d| d.berth) else { return };
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.p(id).at), |a| a.pos);
        let Some(q) = self.the_thing(prop, at) else { return };
        let mut w = Wish::new(if on { "wake" } else { "dark" }, place, by);
        if !on && matches!(berths::trade_of(q.kind), Some(Trade::Light | Trade::Signal)) {
            w.after.push(After::Light(0.0));
        }
        if on && q.kind == p::WAKING_FRAME {
            // the first thing that it says is written down
            let first = self.a_word(id, by, "frame", "wake");
            (w.much, w.kind) = (first.chars().count() as f32, first.ends_with('?') as u8);
            w.after.push(After::Says(first, 0.4));
        }
        self.does_so(&q, w);
    }
    /// Somebody has been put into it in the books, or has been taken out of one: whoever is by sees it close round them, as when anybody does that with their hands.
    pub(super) fn is_there_all_at_once(&mut self, id: Id, prop: u32, place: u8) {
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.p(id).at), |a| a.pos);
        let Some(q) = self.the_thing(prop, at).filter(|q| berths::make_of(q.kind).is_some()) else { return };
        self.does_so(&q, Wish { after: vec![After::Cries(Cue::PutIn, 0.5)], ..Wish::new(if q.kind == p::HEAD_HEAP { "thrown" } else { "in" }, place, 0) });
    }
    /// One of its neighbours has been taken, or somebody else next to it: whoever is close enough has seen it, and knows what it means.
    pub(super) fn one_fewer(&mut self, at: Vec3, id: Id) {
        for i in 0..self.live.len() {
            let Some(a) = self.live[i].as_deref_mut().filter(|a| a.lay.is_some() && a.id != id && (a.pos - at).length() < 8.0) else { continue };
            a.feel("fear", 0.30);
            a.focus = Focus { at, who: id, pull: 1.4, until: self.time + 2.0 };
        }
    }
}

/// One of these, and not the one that it was last time.
fn other_than(was: &str, v: &[&'static str], r: &mut Rng) -> &'static str {
    let v: Vec<&'static str> = if v.iter().any(|w| *w != was) { v.iter().copied().filter(|w| *w != was).collect() } else { v.to_vec() };
    v[r.below(v.len())]
}

/// What comes to somebody who is in one of these when that has happened there: whoever built it has written some of it, and the rest is here. (Whoever has given
/// up says what one says then.)
fn words(make: &str, about: &str, q: &super::person::Person) -> Vec<&'static str> {
    use bloom_mill::station::Temper;
    let mine = |l: &station::Line| l.who == Mouth::Head && l.about == about;
    let own: Vec<&station::Line> = station::lines(make).iter().filter(|l| mine(l)).collect();
    if !own.is_empty() {
        let mute = q.perch.as_ref().map_or(0.0, |k| k.mute);
        let (m, n) = (&q.mood, q.nature());
        let so = if mute > 0.6 { Temper::Numb } else if m.fear > 0.45 { Temper::Pleads } else if m.anger > 0.4 { Temper::Fights } else if n.temper.agree > 0.4 { Temper::Fond } else if n.temper.extra > 0.4 { Temper::Talks } else { Temper::Any };
        let v: Vec<&'static str> = own.iter().filter(|l| l.temper == so || l.temper == Temper::Any).map(|l| l.text).collect();
        return if v.is_empty() { own.iter().map(|l| l.text).collect() } else { v };
    }
    let last = about.rsplit('.').next().unwrap_or(about);
    // (some have it by its short name there)
    if last != about {
        let v: Vec<&'static str> = station::lines(make).iter().filter(|l| l.who == Mouth::Head && l.about == last).map(|l| l.text).collect();
        if !v.is_empty() { return v }
    }
    let v = lines(&format!("{make}.{last}"));
    if v.is_empty() { lines(last) } else { v }.to_vec()
}

/// The one limb that whoever is in a thing of that kind has been given back, as they would say it themselves. (Whoever asks them goes by this: they know what they can do.)
pub fn limb(kind: u16) -> &'static str {
    match kind {
        p::HEAD_LAMP => "You have a neck again, a long black one that bends, and seven leaves of iron that shut over you like a hand.",
        p::HEAD_SIGNAL => "You have two arms again, that end in red blades, and no hands.",
        p::HEAD_CRADLE => "You have forty iron teeth in a half circle before your chin, and what you know comes out on paper over them.",
        p::HEAD_KIOSK => "You have one arm again, that comes over your roof and ends in a single long finger, to point with.",
        p::HEAD_TILL => "You have one forearm again, with a hand of steel; and every time the drawer opens, two rods go right through you.",
        p::DOOR_NICHE => "You have ribs that open and shut before your face, two ears that turn, and a fist on the inside of the wall to knock with.",
        p::FORTUNE_BOX => "You have two thumbs of rubber that are not yours: they shut your eyes when the wheel runs.",
        p::HEAD_BELL => "You have breath again: a bellows mists the glass before your lips. When somebody looks, two wires draw up the corners of your mouth.",
        p::HEAD_SHELF => "There is one spine for six of you, and one pump, and you breathe together.",
        p::WAKING_FRAME => "Something hangs over you on a neck of bone, with a lamp, and hooks for your lids.",
        _ => "Something has hold of your neck that gives you current, whether you want it or not.",
    }
}

/// Where the ends of all the necks are just then, place by place, in the room the thing stands in: as they are where it is drawn.
fn sit_so(k: &Known, s: &Score, t: f32) -> Vec<Affine3A> {
    let Some(kind) = berths::kind_of(k.make.id) else { return vec![] };
    let n = berths::sockets(kind).min(6);
    let mut now = Now { clock: t, run: t, rate: 1.0, t: Some(t), awake: 1.0, ..Default::default() };
    for m in &mut now.heads[..n] { *m = Mind { there: true, on: true, size: berths::HEAD, ..Default::default() } }
    let mut q = k.rig.still();
    (q.now, q.rate) = (t, 1.0);
    (k.make.habit)(&k.rig, &k.spec, &mut q, &now);
    s.pose(&mut q, t);
    // (it is told of a head at every place, and of somebody who stands before it. Whose they are makes no difference to where they are)
    let mut who: Vec<Body> = (0..n as u8).map(|i| only_a_head(&berths::seat_at(kind, i), berths::HEAD)).collect();
    who.push(Body::default().moved(Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 0.0, -1.1))));
    let f = k.rig.solve(&q, &who);
    let held = s.held(&k.rig, &q, &f, &who, t);
    (0..n).map(|i| {
        if let Some(h) = held.get(i).filter(|h| h.neck) { return h.seat }
        let so = k.rig.sockets.iter().find(|x| x.name.strip_prefix("neck.").is_some_and(|p| p.parse() == Ok(i)));
        so.map_or(berths::seat_at(kind, i as u8), |so| f.bones[so.bone as usize] * Affine3A::from_translation(so.at))
    }).collect()
}

/// Somebody of whom there is only a head, as one of these is told of them: where the end of the neck is, the middle of the head, and the skin between the eyes.
pub fn only_a_head(seat: &Affine3A, size: Vec3) -> Body {
    let mut b = Body { at: [*seat; NJ], has: Part::Head.bit(), tall: 1.65 };
    b.at[J::Head as usize] = *seat * Affine3A::from_translation(Vec3::Y * size.y * 0.5);
    b.at[J::Face as usize] = *seat * Affine3A::from_translation(Vec3::new(0.0, size.y * 0.5, -size.z * 0.5));
    b
}

/// Whoever reads the drums aloud.
fn coins(v: f32) -> String {
    let n = v.round().max(1.0) as i32;
    if n == 1 { "one coin".into() } else { format!("{} coins", number(n)) }
}
pub(super) fn number(n: i32) -> String {
    const V: [&str; 13] = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    V.get(n.max(0) as usize).map_or_else(|| n.to_string(), |s| s.to_string())
}

/// What stands on the eight plates that the wheel stops at of its own accord. (There is nothing on the ninth.)
pub(super) const PLATES: [&str; 8] = [
    "I see a journey. There is always a journey.",
    "Somebody you have forgotten has not forgotten you.",
    "You will lose something, and look for it in the wrong coat.",
    "A door. You will know which one. Knock first.",
    "You will be warm this winter. That is more than most get.",
    "I see you standing where I am. No. No, I see you walking past.",
    "You will be asked something, and say yes before you have thought.",
    "It was not your fault. It says so here.",
];

/// What is said when the limb has done it, where that is not a matter of what is so in that house. {n} is what it comes to.
#[rustfmt::skip]
pub(super) fn lines(about: &str) -> &'static [&'static str] {
    match about {
        // ---- the till
        "sale" => &["{n}. I heard it ring. It is a good one.", "{n}, and thank you. Mind the drawer.", "That is {n}. Count it, if you like. Everybody ought to.", "{n}. It goes right through me, every time. It is nothing.", "{n}. Is there anything else? There is always time, here."],
        "short" => &["It is not enough. I have counted it twice.", "It wants {n}. That is not {n}.", "You are short. Put it away again, before anybody sees.", "I would say that it was enough. The drums would not."],
        "refuse" => &["Not to you. I am sorry. I have been told so.", "Not at this hour. The drawer does not open for me either.", "I may not. Please don't ask me why. I should have to tell you."],
        "thief" => &["Put that back!", "That has not been paid for! I know what has been paid for!", "I saw that. I see everything that is on this counter.", "Somebody! I can't go after them! Somebody!"],
        "count" => &["It is right, to the coin.", "There is one too many. I don't know whose it is.", "It is short. It was short when it came to me."],
        "right" => &["It is right, to the coin.", "It comes out. It always comes out, if one is let alone.", "Nothing over, and nothing missing. That was today."],
        "wrong" => &["It is short. It was short when it came to me.", "There is one missing. I have nowhere to put one.", "Count it again. Please. Count it again before you tell them."],
        "shut" => &["We are shut. I am not. We are.", "Come back when it is light. I shall be here.", "Not at this hour. The drawer does not open for me either."],
        // ---- the terminal
        "none" => &["There is nobody of that name. There may have been.", "The drawer is there, and nothing is in it.", "I have looked twice. Nobody has written them down."],
        // ---- the post
        "twice" => &["As I said. It is still there.", "The same way as before. It has not moved.", "There. You were looking at my hand, and not where it points."],
        "always" => &["Always. It is louder on Fridays.", "Yes. No. There used to be a tree.", "I could not say. I have only ever been here."],
        "lost" => &["I don't know that. I can only say what I have been told.", "I have never heard of it. I hear everything that is said here.", "No. Is it far? I should like to know, when you have found it."],
        // ---- the bell
        "close" => &["It is you. I can see your breath on it, from this side.", "Would you leave it up a little longer?", "It is very quiet in here. One hears oneself look.", "Is there dust on me? They don't always say.", "They turn me to the wall when there are guests whom they don't like."],
        "tap" => &["Oh!", "Don't. Please. It goes all round inside.", "I was not asleep. I am never asleep."],
        "guest" => &["Good evening. I am told that I was very fond of...", "How do you do? I would get up, only...", "Yes. It is real hair. It is..."],
        // ---- the box by the door
        "friend" => &["There you are. It is open.", "I heard you at the corner. Go in.", "I know your step. I had it open before you were at the gate."],
        "lie" => &["There is nobody in. I was... There is nobody in.", "They have gone out. I could not say for how long.", "No. Nobody. I will say that you were here."],
        "niche.refuse" => &["They will not see you. I am only saying it.", "No. It is not I who says so. It is only I who has to.", "I know who you are. That is why.", "Not tonight. I have been told to say that it is late."],
        "night" => &["Do you know what hour it is? I always do.", "It is late. Who is that?", "Not so loud. They have the lamp out."],
        // ---- the lamp
        "after" => &["Mind the kerb. There.", "I can see you as far as the corner.", "A little to the left. That's it. That's the pavement.", "Go on. I have you."],
        "followed" => &["There is somebody behind you. Don't turn round. Walk.", "I can see him as well. I want him to know that.", "Stay where it is light. As long as you can."],
        "keys" => &["There. By your left foot.", "Further. No. There.", "It rolled. I saw it roll."],
        // ---- the frame: the first thing that anybody says
        "wake" => &["Is it morning?", "There is a light.", "Who is that? Is that me?", "I was just... No. I don't think that I was.", "Hello. I can hear that I am saying it.", "It was not dark. There was not any dark.", "Did I say something?"],
        "again" => &["No. I said no.", "I have said this before. Have I said this before?", "Please don't. I had only just begun."],
        // ---- the rack
        "chosen" => &["Me?", "I can count, and I don't sing unless I am asked.", "Is it you? I had thought of somebody taller.", "I am not heavy. Try. I am not heavy at all."],
        "passed" => &["That's all right.", "Another time, then.", "It was the light. I look better by day.", "Did I say something?"],
        "rack.price" => &["That is less than yesterday.", "How far down does it go?", "I can hear the figures. You need not read them out."],
        "sold" => &["Me? It is me?", "Which of us? Oh. Oh.", "Good-bye. No, you. All of you. Good-bye."],
        "read" => &["It is the same number as yesterday.", "You have looked at that already.", "There is nothing in my eyes. There is only the lamp in them."],
        // ---- what is done to any of them
        "warm" => &["Warm.", "Yes. There. That is a hand.", "That one is mine."],
        "cold" => &["Cold.", "No. That was my eye.", "Not that one. I felt it in my teeth, and I have none."],
        "mend" => &["Is it done? It feels like somebody else's.", "It has been shutting the wrong eye since the spring. Thank you.", "You have warm hands. I only notice it in there."],
        "wiped" => &["Mind the eyes.", "Is there much on it?", "Thank you. One sees more than one thinks."],
        // ---- the heap
        "thrown" => &["Something has come down on me.", "Who is that? Are you on?", "There is one more of us. I can feel it talking."],
        _ => &[],
    }
}

// ---------------------------------------------------------------------------------------- what is so

impl Society {
    /// What is asked for somebody who waits on a shelf: what the ticket says; and in a house that buys and sells them, if nobody has written one yet, what they would ask at the counter. (The same as
    /// `head_price`, for whoever knows already that they are on a shelf there.)
    pub(super) fn asked_for_them(&self, id: Id) -> Option<f32> {
        let q = self.p(id);
        let d = q.droid.as_deref()?;
        let l = self.land.lot_at(q.at[0].floor() as i32, q.at[2].floor() as i32);
        let shop = |l: Place| self.arch(l) == crate::civ::arch::RECYCLER && q.at[1] > self.entry(l)[1] - 9.0;
        d.price.or_else(|| (d.owner == 0 && d.torso.is_none() && d.pressed.is_none() && l.is_some_and(|l| shop(l) && d.firm.is_none_or(|f| f == l))).then(|| super::bay::for_a_head(d, &self.clock)))
    }
    /// The figures under somebody's chin: what is asked for them; and where nobody is for sale, the number at the back of their neck, under which they have been entered.
    pub(super) fn on_their_ticket(&self, id: Id) -> f32 {
        self.asked_for_them(id).unwrap_or_else(|| self.p(id).droid.as_deref().map_or(0.0, |d| crate::droid::misc::number(d.head.seed, 4).parse().unwrap_or(0.0)))
    }

    // ------------------------------------------------------------------------------------ what there is to be had of them

    /// What whoever speaks to somebody who is in such a thing can ask of it, as a number among its options (`Make::options`): the likeliest first. Nobody is in it who is not awake.
    /// `forward`: they have come forward on their rack.
    pub(super) fn to_be_had_of(&self, id: Id, by: Id, forward: bool) -> Vec<(u8, &'static station::Choice)> {
        let q = self.p(id);
        let Some(Berth::Set(prop, _)) = q.droid.as_ref().filter(|_| q.alive() && q.wakeful()).map(|d| d.berth) else { return vec![] };
        let Some(make) = q.perch.as_ref().and_then(|k| k.kind).and_then(berths::make_of).and_then(station::by_id) else { return vec![] };
        let grown = self.p(by).adult(&self.clock);
        let theirs = self.rank_with(by, id) >= super::sayso::Rank::Work;
        let own = BUTTONS.iter().find(|b| b.0 == make.id).map_or(&[][..], |b| b.1);
        own.iter().copied().chain(SEEN_TO).filter(|what| {
            let at = (make.id, *what);
            (grown || HARMLESS.contains(&at)) && (theirs || !THEIRS.contains(&at)) && match at {
                ("rack", "chosen") => !forward,
                ("rack", "passed") => forward,
                ("rack", "price") => q.droid.as_ref().is_some_and(|d| d.price.is_some_and(|p| p > 1.0)),
                ("lamp", "keys" | "after") => self.seen_to(prop),
                // (one would have to stand on something)
                ("lamp" | "signal", "wiped") => false,
                ("bell", "wiped") => false,
                _ => true,
            }
        }).filter_map(|what| make.option(what).map(|i| (i, &make.options[i as usize]))).collect()
    }
    /// What there is to be read on the plate under a glass.
    fn on_the_plate(&self, id: Id) -> String {
        let q = self.p(id);
        let year = |t: f64| crate::time::Clock { t, ..self.clock }.year();
        let since = q.perch.as_ref().map_or(self.clock.t, |k| k.since);
        format!("There is a brass plate, with two dates on it. {}, {} to {}. The eyes follow you while you read it.", q.given, year(q.born), year(since))
    }
    /// What the pen has written down of whoever was woken there last.
    fn last_of_them(&self, l: Option<Place>, but: Id) -> String {
        let last = l.and_then(|l| self.present(l).filter(|i| *i != but && self.p(*i).made()).max_by(|a, b| self.p(*a).born.total_cmp(&self.p(*b).born)));
        let q = self.p(last.unwrap_or(but));
        let v = lines("wake");
        format!("The strip runs back. {}, it says, and an hour, and then: \"{}\" There is a tick after it.", q.given, v[(q.id as usize * 7 + 3) % v.len()])
    }
    /// Has somebody who lives there told it to say that there is nobody in? Who.
    pub(super) fn told_to_lie(&self, id: Id) -> Option<Id> {
        self.p(id).told.as_deref().filter(|t| t.what == super::sayso::Order::NotIn && self.clock.t - t.when < 2.0 * crate::time::DAY).map(|t| t.by)
    }
    /// What is so about somebody, that they would not have been told by anybody who has a stake in it: who is on the way to them tonight; what is asked
    /// for them; who thinks worst of them; what they are in want of, and do not say. And if there is nothing at all, there is nothing on it.
    pub fn truth_about(&self, who: Id) -> String {
        let (q, now) = (self.p(who), self.clock.t);
        let home = q.home.map(|h| (h.town, h.lot));
        // ---- somebody has set out already, or means to
        let mut v: Vec<(f32, String)> = vec![];
        for id in self.towns.get(q.town as usize).into_iter().flat_map(|t| t.folk.iter().copied()).filter(|i| *i != who && self.p(*i).alive()) {
            let Some(e) = self.errands[id as usize].as_ref().filter(|e| e.until > now && (e.with == who || e.lot.is_some() && e.lot == home && self.p(id).home.map(|h| (h.town, h.lot)) != home)) else { continue };
            use super::mind::Goal;
            let n = &self.p(id).given;
            match e.goal {
                Goal::Steal => v.push((3.0, "There is somebody at your door who has not come to see you. Go home.".into())),
                Goal::Guard | Goal::Report if self.p(id).role.law() => v.push((2.6, format!("{n} has your name on a piece of paper, and is on the way with it."))),
                Goal::Court => v.push((1.6, format!("{n} is on the way to you, and has been saying it over all the way."))),
                Goal::Visit | Goal::Chat => v.push((1.2, format!("{n} has set out to see you. You are not where {n} thinks that you are."))),
                _ => {}
            }
        }
        if q.wanted >= 1.0 {
            v.push((2.8, format!("There are {} on you. More than one person in this town has worked out what that would pay for.", coins(q.wanted))));
        }
        let worst = self.towns.get(q.town as usize).into_iter().flat_map(|t| t.folk.iter().copied()).filter(|i| *i != who && self.p(*i).alive()).filter_map(|i| self.p(i).tie(who).map(|t| (t.like - 0.5 * t.fear, i))).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((k, i)) = worst.filter(|w| w.0 < -0.4) {
            // (what there is on somebody's head is worse to hear than who does not like them)
            v.push((1.5 - 0.8 * k, format!("{} smiles at you, and goes home, and does not.", self.p(i).given)));
        }
        let n = &q.need;
        let (least, low) = [("company", n.company), ("sleep", n.sleep), ("purpose", n.purpose), ("safety", n.safety), ("food", n.food)].into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).expect("five");
        if low < 0.3 {
            v.push((1.0 + (0.3 - low), match least {
                "company" => "You have not been touched for a long time, and you tell people that you like it quiet.",
                "sleep" => "You are more tired than you say. It is not the kind that goes away in the morning.",
                "purpose" => "You do not know what you are for. It is not only us who don't.",
                "safety" => "You look behind you. You are right to.",
                _ => "You are hungry. You came to me with the coin all the same.",
            }.into()));
        }
        v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map_or("There's nothing on it. I didn't know that they made one blank.".into(), |v| v.1)
    }
    /// Somebody who is written down there, for whoever has to find them: who, and where.
    fn whom_it_finds(&self, id: Id, by: Id, r: &mut Rng) -> Option<(Id, String)> {
        let t = self.p(id).town as usize;
        let law = by != 0 && self.p(by).role.law();
        let v: Vec<Id> = self.mortals(t).filter(|i| *i != by && *i > PLAYER && self.p(*i).home.is_some() && self.p(*i).adult(&self.clock)).collect();
        // (whoever keeps the peace has somebody in mind)
        let of = if law { v.iter().copied().max_by(|a, b| self.p(*a).wanted.total_cmp(&self.p(*b).wanted)).filter(|i| self.p(*i).wanted > 0.5) } else { None }.or_else(|| (!v.is_empty() && !r.chance(0.12)).then(|| *r.pick(&v)))?;
        let q = self.p(of);
        let h = q.home.map(|h| self.address(self.entry((h.town, h.lot)), 40.0)).filter(|s| !s.is_empty()).unwrap_or("in this town".into());
        let known = self.p(id).tie(of).is_some_and(|t| t.known > 0.1);
        Some((of, format!("{}. {}, {h}.{}", q.name(), super::handle::capital(q.role.title()), if known { " I know them. Is it something bad?" } else { "" })))
    }
    /// They know now where to look for them.
    fn told_where(&mut self, by: Id, of: Id, from: Id) {
        let now = self.clock.t;
        let Some(h) = self.p(of).home.map(|h| (h.town, h.lot)) else { return };
        let at = self.entry(h);
        let told = super::recall::Haunt { from, times: 1, when: now, ..super::recall::Haunt::new(super::recall::About::Soul(of), Some(h), at, now) };
        self.p_mut(by).impress(told, 0.6);
    }
    /// How large somebody's head is.
    pub(super) fn how_large(&self, id: Id) -> Vec3 {
        self.p(id).droid.as_deref().map_or(berths::HEAD, head_size)
    }
    /// Would it go into a thing of that kind?
    pub(super) fn goes_into(&self, id: Id, kind: u16) -> bool {
        !matches!(kind, p::HEAD_LAMP | p::HEAD_BELL | p::DOOR_NICHE | p::FORTUNE_BOX) || berths::takes(kind, self.how_large(id))
    }
    /// Which way it is, as somebody says it who has been asked it often.
    pub(super) fn way_there(&self, from: Vec3, to: Vec3) -> String {
        let d = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
        let l = self.land.lot_at(to.x.floor() as i32, to.z.floor() as i32).or_else(|| { let n = |x: i32, z: i32| self.land.lot_at(to.x.floor() as i32 + x, to.z.floor() as i32 + z); n(1, 0).or_else(|| n(-1, 0)).or_else(|| n(0, 1)).or_else(|| n(0, -1)) });
        let name = l.map_or("It".to_string(), |l| super::handle::capital(&self.house_of(l)));
        let paces = ((d.length() / 0.75) / 10.0).round() * 10.0;
        let side = super::talk::compass(d.x as i32, d.z as i32);
        let street = self.address(to.into(), 14.0);
        if paces < 20.0 { return format!("{name}. It is behind you.") }
        format!("{name}. {paces:.0} paces, to the {side}{}. There.", if street.is_empty() { String::new() } else { format!(", {street}") })
    }
}

impl super::talk::Parley {
    /// What there is to be had of whoever one speaks to, when they are in something that runs on a head.
    pub(super) fn of_what_it_is_in(&self, s: &Society) -> Vec<super::talk::Choice> {
        if self.phone { return vec![] }
        s.to_be_had_of(self.with, PLAYER, self.arms.forward).into_iter().map(|(k, c)| super::talk::Choice { ask: super::talk::Ask::Does(k), text: c.about.into(), check: None }).collect()
    }
    /// What stands on the chip for something that one can say, where it is not a matter of what sort of thing that is: it comes along with it.
    pub fn chip<'a>(&self, s: &Society, c: &'a super::talk::Choice) -> &'a str {
        use super::talk::Ask;
        match c.ask {
            Ask::Does(k) => s.p(self.with).perch.as_ref().and_then(|q| q.kind).and_then(berths::make_of).and_then(station::by_id).and_then(|m| m.options.get(k as usize)).map_or("", |o| o.name),
            Ask::Mill(_) | Ask::Bail | Ask::Plead => &c.text,
            _ => "",
        }
    }
}

/// How large a head is that has nobody by to look at it: across, from the neck up, and from front to back.
pub(super) fn head_size(d: &crate::droid::Droid) -> Vec3 {
    laid::size(&super::berth::measured(d))
}

#[cfg(test)]
mod tests {
    use super::super::attended::tests::at_hour;
    use super::super::berth::tests::{go_on, head, put_prop, somebody};
    use super::super::handle::tests::room;
    use super::super::hands::{Aim, Then, Verb};
    use super::*;
    use crate::droid::Class;

    fn all() -> Vec<u16> {
        (0..crate::world::props::DEFS.len() as u16).filter(|k| berths::make_of(*k).is_some()).collect()
    }
    /// What has been said since, and by whom; and what the player has been told.
    fn heard(st: &Stage) -> Vec<String> {
        st.events.iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), Event::Toast(_, t) => Some(t.clone()), _ => None }).collect()
    }
    fn put(st: &mut Stage, k: u16, c: Class) -> (Prop, Id) {
        let q = put_prop(st, k, Vec3::new(4.5, 64.0, 2.5), std::f32::consts::PI);
        let id = head(st, c, Vec3::new(5.5, 64.0, 4.5));
        st.lift(PLAYER, id).expect("up");
        st.put_in(PLAYER, id, q.id, None).expect("in");
        go_on(st, 9.0);
        st.events.clear();
        (q, id)
    }

    /// Whatever anything here is ever asked to do, it can do: every such word is an option of the make that is grown on to it, and every one of them has
    /// a time at which it is done.
    #[test]
    fn whatever_is_asked_of_one_it_can_do() {
        assert_eq!(all().len(), 11);
        for k in all() {
            let make = berths::make_of(k).expect("one of them");
            let own = TIMES.iter().find(|t| t.0 == make).unwrap_or_else(|| panic!("nobody has said how long anything takes with a {make}")).1;
            for (what, long, at) in own.iter().chain(TIMES[0].1) {
                assert!(*long >= 0.5 && at < long, "{make}: {what}");
                if let Some(m) = station::by_id(make) {
                    assert!(m.option(what).is_some(), "the {make} has never been told how to {what}");
                }
            }
        }
        // and everything that a make can do is known here
        for m in station::ALL.iter().filter(|m| m.sort == station::Sort::Head) {
            for o in m.options {
                assert!(TIMES.iter().any(|t| (t.0 == m.id || t.0.is_empty()) && t.1.iter().any(|w| w.0 == o.id)), "nobody ever asks a {} to {}", m.id, o.id);
            }
        }
    }

    /// The second at which it has done it comes before the end of it, whoever is in it and however they feel; and the seat of every place is where the
    /// furniture has it.
    #[test]
    fn everything_has_its_second() {
        for k in all() {
            let make = berths::make_of(k).expect("one of them");
            for house in 0..2 {
                let Some(k0) = known(make, Spec { house, ..Default::default() }) else { continue };
                let f = k0.rig.solve(&k0.rig.still(), &[]);
                for i in 0..berths::sockets(k) as u8 {
                    let s = k0.rig.sockets.iter().find(|s| s.name == format!("neck.{i}")).unwrap_or_else(|| panic!("the {make} has no place {i}"));
                    let (is, ought) = (f.bones[s.bone as usize].transform_point3(s.at), Vec3::from(berths::seat_at(k, i).translation));
                    assert!((is - ought).length() < 0.004, "place {i} of the {make} is at {is}, and whoever is in it at {ought}");
                }
                for o in k0.make.options {
                    for seed in 0..3u64 {
                        let j = Job { option: k0.make.option(o.id).expect("its own"), seed, has: 1, tall: 1.65, grade: 3, awake: true, much: 3.0, at: Vec3::new(0.4, 1.5, -2.0), mind: Mind { there: true, on: true, size: berths::HEAD, fear: seed as f32 * 0.4, ..Default::default() }, ..Default::default() };
                        let s = (k0.make.score)(&k0.rig, &k0.spec, &j);
                        let at = s.cues.iter().find(|c| matches!(c.what, What::Deed(score::Deed::Serve(_)))).map(|c| c.t);
                        assert!(s.long >= 0.4 && at.is_none_or(|t| t <= s.long + 1e-3), "{make}, {}: {at:?} of {}", o.id, s.long);
                    }
                }
            }
        }
    }

    /// The coin is gone at once, it is work at once, and each of them remembers the other at once. What is on the plate one hears when it has been laid on
    /// her forehead, and not before.
    #[test]
    fn it_is_paid_for_at_once_and_said_at_its_second() {
        let mut st = room();
        let (q, id) = put(&mut st, p::FORTUNE_BOX, Class::Fembot);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.8), &[]);
        st.soc.p_mut(who).coins = 5.0;
        let was = st.soc.p(id).perch.as_ref().map_or(0, |k| k.done);
        go_on(&mut st, 0.1);
        st.events.clear();
        let secs = st.asks(who, &q, "tell").expect("for a coin");
        assert_eq!(st.soc.p(who).coins, 4.0);
        assert_eq!(st.soc.p(id).perch.as_ref().map_or(0, |k| k.done), was + 1);
        let told = st.soc.p(who).memory.iter().find(|m| m.by == id && m.act == Deed::Talked).cloned().expect("they will not forget it");
        assert!(!told.note.is_empty() && st.soc.p(id).memory.iter().any(|m| m.by == who) && st.soc.p(id).tie(who).is_some());
        let serves = st.heads.busy.now.iter().find(|u| u.doing.prop == q.id).map(|u| u.serves).expect("it is about it");
        assert!(serves > 1.5 && serves < secs, "{serves} of {secs}");
        let said = |st: &Stage| heard(st).iter().any(|h| h.contains(&told.note));
        assert!(!said(&st), "it is said before it has been read");
        st.get_mut(who).expect("there").plan.push_front(Step::Wait(60.0));
        go_on(&mut st, serves + 0.3);
        assert!(said(&st), "{:?} and not {:?}", heard(&st), told.note);
        // ---- and whoever has walked off has paid, and has heard nothing
        go_on(&mut st, secs);
        st.events.clear();
        st.asks(who, &q, "tell").expect("for another");
        let next = st.soc.p(who).memory.iter().filter(|m| m.by == id).map(|m| m.note.clone()).collect::<Vec<_>>();
        st.get_mut(who).expect("there").pos = Vec3::new(4.5, 64.0, 16.5);
        go_on(&mut st, 9.0);
        assert!(st.soc.p(who).coins == 3.0 && !heard(&st).iter().any(|h| next.iter().any(|n| h.contains(n.as_str()))), "{:?}", heard(&st));
    }

    /// Whoever it is that asks, it is the same door: the box by the front door says the same to somebody who lives there next door as it does to the player.
    #[test]
    fn somebody_else_is_answered_as_the_player_is() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_KIOSK, Class::Basic);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.9), &[]);
        st.get_mut(who).expect("there").plan.push_front(Step::Wait(90.0));
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(5.4, 64.0, 4.2), Vec3::new(5.4, 65.6, 4.2));
        let mut said = vec![];
        for by in [PLAYER, who] {
            go_on(&mut st, 0.1);
            st.events.clear();
            assert!(st.asks(by, &q, "hour").is_some());
            go_on(&mut st, 4.5);
            said.push(st.events.iter().find_map(|e| match e { Event::Say { who, to, text, .. } if *who == id && *to == by => Some(text.clone()), _ => None }).expect("an answer"));
        }
        // (what comes after that is a matter of who is asking, and of the moment)
        let first = |s: &String| s.split_inclusive('.').next().map(str::to_string);
        assert_eq!(first(&said[0]), first(&said[1]));
        assert!(st.soc.p(id).perch.as_ref().is_some_and(|k| k.done >= 2));
        // and a child is told the hour, and nobody shuts anybody's eyes for one
        let c = st.soc.clock;
        let kid = (20..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && !q.adult(&c) && q.age(&c) > 7.0 }).expect("somebody small");
        let (box_, _) = put(&mut st, p::FORTUNE_BOX, Class::Fembot);
        assert!(st.asks(kid, &box_, "tell").is_some() && st.is_about(box_.id).is_some_and(|d| d.what == "small"), "{:?}", st.is_about(box_.id));
        assert!(st.asks(kid, &q, "hour").is_some() && st.asks(kid, &q, "thief").is_none());
    }

    /// Somebody has hold of her, and she is not free yet. Whoever goes off with her all the same has torn her out; and whichever way it goes, the
    /// thing is empty afterwards, and at rest, and has room for somebody else.
    #[test]
    fn taken_out_in_the_middle_of_it() {
        let mut st = room();
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.5, 64.0, 4.0), Vec3::new(4.5, 65.6, 4.0));
        let (q, id) = put(&mut st, p::HEAD_TILL, Class::Nandroid);
        st.asks(PLAYER, &q, "naught").expect("nothing in the hand");
        go_on(&mut st, 0.4);
        st.lift(PLAYER, id).expect("out");
        // (where she is, is settled. That it takes a while is only to be seen)
        assert!(st.whoever_is_in(q.id).is_empty() && st.in_hand(PLAYER) == Some(id));
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "out" && d.head == id) && st.still_in(id).is_some());
        go_on(&mut st, 0.6);
        st.you.pos.z += 3.0;
        st.you.eye.z += 3.0;
        go_on(&mut st, 0.2);
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "torn") && st.still_in(id).is_none(), "{:?}", st.is_about(q.id));
        assert!(st.get(id).is_some_and(|a| a.heat.pain > 0.05));
        go_on(&mut st, 4.0);
        assert!(st.is_about(q.id).is_none() && st.whoever_is_in(q.id).is_empty());
        (st.you.pos, st.you.eye) = (Vec3::new(4.5, 64.0, 4.0), Vec3::new(4.5, 65.6, 4.0));
        go_on(&mut st, 0.2);
        st.put_in(PLAYER, id, q.id, None).expect("there is room");
        go_on(&mut st, 9.0);
        assert!(st.is_about(q.id).is_none() && st.whoever_is_in(q.id) == [(0, id)]);
        let is = st.get(id).expect("there").lie.expect("lies");
        assert!((is.translation - berths::placed(&q, 0).translation).length() < 0.02, "she does not sit as she sat");
    }

    /// One at a time, and one who waits; whoever comes third is thought of instead of whoever came second.
    #[test]
    fn one_waits_and_no_more() {
        let mut st = room();
        let (q, _) = put(&mut st, p::HEAD_CRADLE, Class::Basic);
        for what in ["sum", "way", "staff"] { assert!(st.asks(PLAYER, &q, what).is_some()) }
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "sum") && st.is_to(q.id, "staff") && !st.is_to(q.id, "way"));
        go_on(&mut st, 4.5);
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "staff"), "{:?}", st.is_about(q.id));
    }

    /// Nobody is in it. Nothing burns, there is no switch on it, and nobody who goes past at dusk lights it.
    #[test]
    fn an_empty_lamp_has_no_switch() {
        let mut st = room();
        at_hour(&mut st.soc, 21.5);
        let q = put_prop(&mut st, p::HEAD_LAMP, Vec3::new(6.5, 64.0, 4.5), 0.0);
        let a = Aim::Prop { prop: Box::new(q.clone()), at: Vec3::from(q.pos) + Vec3::Y * 1.2, dist: 1.6 };
        assert!(!st.verbs(&a).iter().any(|v| matches!(v, Verb::Switch | Verb::SwitchOn | Verb::SwitchOff | Verb::Kindle | Verb::Douse)), "{:?}", st.verbs(&a));
        assert!(st.asks(PLAYER, &q, "pull").is_none());
        let who = somebody(&mut st, Vec3::new(6.5, 64.0, 5.6), &[]);
        let mut l = st.live[st.at[&who]].take().expect("there");
        assert!((0..30).all(|_| st.diversion(&mut l, 9.0, |_| true).is_none_or(|x| x.id != q.id)));
    }

    /// There are heads that will not go through a hole in a wall, or under a glass. They are told so, and are not pushed.
    #[test]
    fn too_wide_for_it() {
        assert!(!berths::takes(p::HEAD_LAMP, Vec3::new(0.62, 0.4, 0.4)) && !berths::takes(p::DOOR_NICHE, Vec3::new(0.4, 0.66, 0.4)));
        assert!(berths::takes(p::HEAD_TILL, Vec3::new(0.66, 0.70, 0.6)) && berths::takes(p::HEAD_BELL, berths::HEAD));
        // whoever has the widest head in the book, as it came out of the works
        let mut r = Rng::new(5);
        let mut wide = (Vec3::ZERO, None);
        // (of those that somebody can lift who is as strong as most)
        for c in Class::ALL {
            for m in 0..crate::droid::book::models(c).len() as u8 {
                for _ in 0..3 {
                    let d = crate::droid::Droid::new(c, m, &mut r);
                    let s = head_size(&d);
                    if s.x.max(s.y) > wide.0.x.max(wide.0.y) && d.head.mass() < 9.0 { wide = (s, Some(d)) }
                }
            }
        }
        let (size, Some(d)) = wide else { panic!("nobody has a head") };
        eprintln!("the widest head there is: {size}, {:?} {}", d.class(), d.head.model);
        assert!(size.x < 0.9 && size.y < 0.9, "{size}");
        let mut st = room();
        let id = head(&mut st, d.class(), Vec3::new(5.5, 64.0, 4.5));
        st.soc.p_mut(id).droid.as_mut().expect("made").head = d.head;
        st.soc.refit(id);
        assert!((st.soc.how_large(id) - size).length() < 1e-3);
        let q = put_prop(&mut st, p::HEAD_BELL, Vec3::new(4.5, 64.0, 2.5), 0.0);
        st.lift(PLAYER, id).expect("up");
        if berths::takes(p::HEAD_BELL, size) {
            st.put_in(PLAYER, id, q.id, None).expect("there is nobody who would not go into a glass");
            return;
        }
        let e = st.put_in(PLAYER, id, q.id, None).expect_err("it does not go in");
        assert!(e.contains("too wide") && st.in_hand(PLAYER) == Some(id), "{e}");
        let t = put_prop(&mut st, p::HEAD_TILL, Vec3::new(4.5, 64.0, 6.5), 0.0);
        st.put_in(PLAYER, id, t.id, None).expect("there is room enough over a counter");
    }

    /// The ninth plate is blank, and what is said then is so.
    #[test]
    fn the_ninth_is_true() {
        let mut st = room();
        let a = somebody(&mut st, Vec3::new(4.5, 64.0, 4.5), &[]);
        let b = somebody(&mut st, Vec3::new(6.5, 64.0, 4.5), &[a]);
        let s = &mut st.soc;
        s.p_mut(b).town = s.p(a).town;
        let t = s.p(a).town as usize;
        if !s.towns[t].folk.contains(&b) { s.towns[t].folk.push(b) }
        for i in s.towns[t].folk.clone() { if let Some(k) = s.p_mut(i).ties.iter_mut().find(|k| k.who == a) { (k.like, k.fear) = (0.2, 0.0) } }
        for i in 0..s.errands.len() { if s.errands[i].as_ref().is_some_and(|e| e.with == a) { s.errands[i] = None } }
        let home = s.p(a).home.map(|h| (h.town, h.lot));
        for i in 0..s.errands.len() { if i != a as usize && s.errands[i].as_ref().is_some_and(|e| e.lot == home) { s.errands[i] = None } }
        let n = &mut s.p_mut(a).need;
        (n.company, n.sleep, n.purpose, n.safety, n.food) = (0.8, 0.8, 0.8, 0.8, 0.8);
        s.p_mut(a).wanted = 0.0;
        assert_eq!(s.truth_about(a), "There's nothing on it. I didn't know that they made one blank.");
        s.p_mut(a).need.company = 0.05;
        assert!(s.truth_about(a).contains("touched"));
        let now = s.clock.t;
        (s.p_mut(b).tie_mut(a, now).like, s.p_mut(b).tie_mut(a, now).fear) = (-0.9, 0.1);
        let given = s.p(b).given.clone();
        assert!(s.truth_about(a).starts_with(&given), "{}", s.truth_about(a));
        s.p_mut(a).wanted = 40.0;
        assert!(s.truth_about(a).contains("40 coins"), "{}", s.truth_about(a));
    }

    /// One thing that somebody does, step by step, until it is over: how long that was.
    fn until_over(st: &mut Stage, who: Id, most: f32, mut f: impl FnMut(&mut Stage, &mut Live) -> bool) -> f32 {
        let i = st.at[&who];
        st.live[i].as_mut().expect("there").t = 0.0;
        let mut t = 0.0;
        while t < most {
            let mut a = st.live[i].take().expect("there");
            a.t += 0.05;
            let over = f(st, &mut a);
            st.live[i] = Some(a);
            if over { return t }
            go_on(st, 0.05);
            t += 0.05;
        }
        panic!("it has not come to an end after {most} seconds")
    }
    /// Until it has done with whatever it is about, and nobody waits for their turn.
    fn until_quiet(st: &mut Stage, prop: u32) {
        for _ in 0..90 {
            if st.is_about(prop).is_none() && !st.heads.busy.next.iter().any(|n| n.0.id == prop) { return }
            go_on(st, 1.0);
        }
        panic!("it is still about {:?}, and {} wait", st.is_about(prop).map(|d| d.what), st.heads.busy.next.len())
    }

    /// Somebody who has bought something goes over to the till with a coin in the hand; it is taken out of it, and whoever is in there has had a hand in that.
    #[test]
    fn a_customer_pays_there() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_TILL, Class::Fembot);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[]);
        st.soc.p_mut(who).coins = 20.0;
        let was = st.soc.p(id).perch.as_ref().map_or(0, |k| k.done);
        let steps = st.steps_to_the_till(Vec3::from(q.pos) + Vec3::Z, 3.0);
        assert!(matches!(steps[..], [Step::Go { .. }, Step::Pay { price: 3.0, .. }]), "{steps:?}");
        let (mut coin, mut what) = (0, vec![]);
        // (it is on their list, as it is for everybody who does that: whoever has nothing on it finds something to do for their hands)
        st.get_mut(who).expect("there").plan = steps.into_iter().skip(1).collect();
        let mut hands = vec![];
        let long = until_over(&mut st, who, 12.0, |st, a| {
            if hands.len() < 6 { hands.push(format!("{:?} {:?} {:?}", a.hold, a.act, a.react)); }
            let over = st.pays_at(a, q.id, q.pos.into(), 3.0, 0.05);
            coin += (a.hold[1] == COIN) as i32;
            what.extend(st.is_about(q.id).map(|d| (d.what, d.by, d.head)));
            over
        });
        assert!(coin > 10 && (coin as f32) < long / 0.05 + 1.5, "in the hand for {coin} steps of {long} s: {hands:?}");
        assert!(what.iter().all(|w| matches!(w.0, "sale" | "short") && w.1 == who && w.2 == id) && !what.is_empty(), "{:?}", what.first());
        assert!(st.soc.p(id).perch.as_ref().map_or(0, |k| k.done) > was, "it is written down that it has been of use");
        // (it is only handed over here. What it comes to is in the books for everybody, whether anybody is looking or not)
        assert_eq!(st.soc.p(who).coins, 20.0);
        // ---- nobody goes over to a till that has nobody in it
        st.lift(PLAYER, id).expect("out");
        assert!(st.steps_to_the_till(Vec3::from(q.pos) + Vec3::Z, 3.0).is_empty());
    }

    /// Whoever is under a glass can only turn: it stays turned to where somebody went, for an hour, whoever looks at it meanwhile. And when nobody has wound it for two days there is no
    /// breath in it.
    #[test]
    fn a_glass_stays_turned_to_the_door_and_has_to_be_wound() {
        let mut st = room();
        let (q, _) = put(&mut st, p::HEAD_BELL, Class::Basic);
        let stands = |st: &Stage| st.how_they_stand().iter().find(|x| x.0 == q.id).map(|x| x.1).expect("somebody is in it");
        let does = |st: &mut Stage, what: &'static str, at: Vec3| { let long = st.does(&q, 0, what, 0, 0.0, at); assert!(st.is_to(q.id, what)); long };
        st.heads.busy.wound.insert(q.id, (st.soc.clock.t / crate::time::DAY).floor() as i64);
        go_on(&mut st, 12.0);
        assert_eq!(stands(&st), 0.0);
        // ---- something has been done there
        let place = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into());
        let door = place.transform_point3(Vec3::new(3.0, 1.4, 1.0));
        let long = does(&mut st, "witness", door);
        go_on(&mut st, long + 0.2);
        let to = stands(&st);
        assert!((to - head_bell::bearing(Vec3::new(3.0, 1.4, 1.0))).abs() < 0.1 && to.abs() > 90.0, "it has turned {to} degrees");
        let long = does(&mut st, "look", Vec3::ZERO);
        assert_eq!(st.is_about(q.id).map(|d| d.job.kind), Some(head_bell::stood(to)), "whatever it does it begins as it stands");
        go_on(&mut st, long + 0.2);
        assert_eq!(stands(&st), to, "it turns back to the door");
        st.soc.clock.t += crate::time::HOUR + 2.0;
        assert_eq!(stands(&st), 0.0, "it is still turned to the door after an hour");
        // ---- and nobody has been at the key
        st.soc.clock.t += 2.0 * crate::time::DAY;
        assert_eq!(stands(&st), head_bell::RUN_DOWN);
        let long = does(&mut st, "wind", Vec3::ZERO);
        go_on(&mut st, long + 0.2);
        assert_eq!(stands(&st), 0.0);
    }

    /// Whoever has been told by somebody on a corner where that is has it pointed out to them there: the finger goes the way that it is.
    #[test]
    fn it_points_where_it_is() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_KIOSK, Class::Basic);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[]);
        // (somewhere that they have never been, and have not heard of)
        let l = *st.soc.lots.keys().filter(|l| st.soc.p(who).place(**l).is_none()).min().expect("a house");
        let (of, now) = (st.soc.entry(l), st.soc.clock.t);
        st.soc.p_mut(id).at = st.get(id).expect("there").pos.into();
        let i = st.at[&who];
        let a = st.live[i].take().expect("there");
        assert!(st.steps_to_the_post(&a, l).is_empty(), "nobody has told them anything");
        let told = super::super::recall::Haunt { from: id, times: 1, when: now, ..super::super::recall::Haunt::new(super::super::recall::About::Place, Some(l), of, now) };
        st.soc.p_mut(who).impress(told, 0.9);
        let steps = st.steps_to_the_post(&a, l);
        st.live[i] = Some(a);
        assert!(matches!(steps[..], [Step::Go { .. }, Step::Ask { what: "way", .. }]), "{steps:?}");
        until_over(&mut st, who, 14.0, |st, a| st.puts_to(a, q.id, q.pos.into(), "way", of.into(), 0.05) || {
            let d = st.is_about(q.id).copied().expect("it is about it");
            let room = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into());
            let (says, is) = (room.transform_point3(d.job.at) - Vec3::from(q.pos), Vec3::from(of) - Vec3::from(q.pos));
            assert!(d.what == "way" && d.by == a.id && says.normalize().dot(is.normalize()) > 0.999, "{} points to {says}, and it is at {is}", d.what);
            false
        });
        assert!(st.soc.p(who).memory.iter().any(|m| m.by == id && m.note.contains("paces")));
    }

    /// Somebody rings, and is told that there is nobody there; or nobody who wants to see them. Then they do not stand there: they go.
    #[test]
    fn whoever_is_turned_away_goes() {
        let mut st = room();
        let (q, id) = put(&mut st, p::DOOR_NICHE, Class::Basic);
        // (there is no house to it, and so there is nobody in)
        st.soc.p_mut(id).home = None;
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[]);
        let now = st.soc.clock.t;
        let l = *st.soc.lots.keys().min().expect("a house");
        st.soc.errands[who as usize] = Some(super::super::mind::Errand { goal: super::super::mind::Goal::Visit, lot: Some(l), spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 60.0, from: q.pos, to: q.pos, why: "to see somebody".into(), task: 0, haste: false });
        let i = st.at[&who];
        let a = st.live[i].as_mut().expect("there");
        a.plan = [Step::Ask { prop: q.id, at: q.pos.into(), what: "answer", of: Vec3::ZERO }, Step::Go { to: Vec3::new(9.5, 64.0, 9.5), ok: 1.0, pace: Pace::Walk }].into_iter().collect();
        until_over(&mut st, who, 14.0, |st, a| st.puts_to(a, q.id, q.pos.into(), "answer", Vec3::ZERO, 0.05));
        assert!(st.soc.errands[who as usize].is_none() && matches!(st.get(who).expect("there").plan.back(), Some(Step::Stay(Stay::Mill))));
    }

    /// Whoever lives there has gone to the box beside their door, and told it what it is to say. It says so; but not to them. And whoever has learnt what it does
    /// with its ears when it lies can tell: that is another thing that it does, and not the same one.
    #[test]
    fn it_has_been_told_to_say_so() {
        let mut st = room();
        let (q, id) = put(&mut st, p::DOOR_NICHE, Class::Basic);
        let a = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[]);
        let b = somebody(&mut st, Vec3::new(6.5, 64.0, 3.7), &[a]);
        let home = st.soc.p(a).home.expect("somewhere");
        st.soc.p_mut(b).home = st.soc.lots.keys().copied().find(|l| *l != (home.town, home.lot)).map(|l| super::super::person::Post { town: l.0, lot: l.1, spot: 0 });
        st.soc.p_mut(id).home = Some(home);
        assert!(st.soc.rank_with(a, id) >= super::super::sayso::Rank::House && st.soc.rank_with(b, id) < super::super::sayso::Rank::House);
        assert!(st.could_do(b, id, super::super::sayso::Order::NotIn).is_err(), "anybody could say that");
        // (it has nothing against them)
        let now = st.soc.clock.t;
        { let t = st.soc.p_mut(id).tie_mut(a, now); (t.like, t.trust) = (0.6, 0.6); }
        st.gives_word(a, id, super::super::sayso::Order::NotIn, "").expect("it is to say so");
        assert_eq!(st.soc.told_to_lie(id), Some(a));
        for by in [PLAYER, b] {
            st.asks(by, &q, "answer").expect("somebody rings");
            assert!(st.is_about(q.id).is_some_and(|d| d.what == "lie"), "{:?}", st.is_about(q.id));
            go_on(&mut st, 6.0);
        }
        assert_eq!(st.how_they_stand().iter().find(|s| s.0 == q.id).map(|s| s.1), Some(-1.0));
        // two days, and it has forgotten that anybody asked it to
        st.soc.clock.t += 2.5 * crate::time::DAY;
        assert_eq!(st.soc.told_to_lie(id), None);
    }

    /// Somebody has put out a lamp that has somebody in it. In the street it is whoever goes round with the lamps who finds the switch, at the hour at
    /// which they do; once a day; and nobody touches what is the player's.
    #[test]
    fn a_dark_one_is_woken() {
        let mut st = room();
        at_hour(&mut st.soc, 18.2);
        let (q, id) = put(&mut st, p::HEAD_LAMP, Class::Fembot);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 4.2), &[]);
        st.throw_switch(PLAYER, id, false).expect("off");
        go_on(&mut st, 4.0);
        assert!(!st.soc.p(id).wakeful(), "{:?}; about {:?}; {:?}", st.soc.p(id).droid.as_ref().map(|d| (d.on, d.charge)), st.is_about(q.id).map(|d| (d.what, d.by)), st.get(who).map(|a| a.plan.clone()));
        st.soc.p_mut(who).role = Role::Caretaker;
        let asked = |st: &Stage| st.get(who).expect("there").plan.iter().any(|s| matches!(s, Step::Ask { what: "wake", .. }));
        st.get_mut(who).expect("there").plan.clear();
        st.somebody_finds_the_switch(id, q.id, q.pos.into(), 12.0);
        assert!(!asked(&st), "at noon nobody looks up");
        let was = std::mem::replace(&mut st.soc.p_mut(id).droid.as_mut().expect("made").owner, PLAYER);
        st.somebody_finds_the_switch(id, q.id, q.pos.into(), 18.2);
        assert!(!asked(&st), "whoever that belongs to has put it out themselves");
        st.soc.p_mut(id).droid.as_mut().expect("made").owner = was;
        st.somebody_finds_the_switch(id, q.id, q.pos.into(), 18.2);
        assert!(asked(&st), "{:?}", st.get(who).expect("there").plan);
        until_over(&mut st, who, 10.0, |st, a| st.puts_to(a, q.id, q.pos.into(), "wake", Vec3::ZERO, 0.05));
        assert!(st.soc.p(id).droid.as_ref().is_some_and(|d| d.on));
        // (and that was today)
        st.throw_switch(PLAYER, id, false).expect("off");
        st.get_mut(who).expect("there").plan.clear();
        st.somebody_finds_the_switch(id, q.id, q.pos.into(), 18.4);
        assert!(!asked(&st));
    }

    /// Whoever goes home alone under it, and not quite straight, has the light go along with them, as far as it goes; once, and not every time they stop.
    #[test]
    fn it_looks_after_somebody() {
        let mut st = room();
        at_hour(&mut st.soc, 23.0);
        let (q, id) = put(&mut st, p::HEAD_LAMP, Class::Nandroid);
        st.lamp(&q, 1.0);
        // (one thing after the other: first it burns)
        go_on(&mut st, 4.5);
        let who = somebody(&mut st, Vec3::new(6.5, 64.0, 5.5), &[]);
        st.soc.p_mut(who).body.drunk = 0.7;
        let done = st.soc.p(id).perch.as_ref().map_or(0, |k| k.done);
        let walks = |st: &mut Stage| { let a = st.get_mut(who).expect("there"); a.vel = Vec3::X; };
        walks(&mut st);
        st.glance_for_test();
        st.looks_after_somebody(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "after" && d.by == who && d.head == id), "{:?}", st.is_about(q.id));
        assert!(st.soc.p(id).perch.as_ref().map_or(0, |k| k.done) == done + 1);
        go_on(&mut st, 12.0);
        walks(&mut st);
        st.glance_for_test();
        st.looks_after_somebody(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_none_or(|d| d.what != "after"), "they have been seen as far as the corner already");
        // and whoever has given up burns, and does not look down
        st.heads.busy.minded.clear();
        st.soc.p_mut(id).perch_mut().mute = 0.9;
        walks(&mut st);
        st.glance_for_test();
        st.looks_after_somebody(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_none_or(|d| d.what != "after"));
    }

    /// The price of somebody goes down over night. It is done under her own chin, figure by figure, when there is somebody to see it.
    #[test]
    fn it_is_marked_down_under_her_chin() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_SHELF, Class::Fembot);
        st.soc.p_mut(id).droid.as_mut().expect("made").price = Some(60.0);
        st.marked_down(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_none(), "that is what it was");
        st.soc.p_mut(id).droid.as_mut().expect("made").price = Some(55.0);
        st.marked_down(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "price" && d.head == id && d.job.much == 55.0));
        go_on(&mut st, 6.0);
        st.marked_down(id, q.id, 0, q.pos.into());
        assert!(st.is_about(q.id).is_none(), "once is enough");
    }

    /// Somebody has come for one of those on the rack, with the money for it. One after another comes forward for them and is sent back, until it is the turn
    /// of the one that they will have. Then they go to the counter; and then they come back, and take it out with their own hands.
    #[test]
    fn they_come_forward_for_a_buyer() {
        use super::super::bay::tests::both;
        use super::super::hours::tests::lay;
        use super::super::owners::{Aim, Want};
        let (s, _, y) = both();
        let mut st = Stage::new(s, Default::default());
        st.you.here = false;
        let e = st.soc.entry(y);
        lay(&st, e, 3);
        let q = st.soc.furniture(y, |k| k == p::HEAD_SHELF).into_iter().next().expect("there is no yard without a rack");
        let free: Vec<u8> = (0..6).filter(|i| st.soc.whoever_is_in(q.id).iter().all(|v| v.0 != *i)).collect();
        let culture = st.soc.land.towns[y.0 as usize].culture;
        for (c, i) in [Class::Basic, Class::Fembot, Class::Nandroid].into_iter().zip(&free) {
            let id = st.soc.make_android(&super::super::made::Draft::new(c, Role::None, y.0, culture), q.pos);
            st.soc.p_mut(id).droid.as_mut().expect("made").take(crate::droid::Seat::Torso);
            st.soc.refit(id);
            st.soc.put_android(id, Berth::Set(q.id, *i), berths::placed(&q, *i).translation.into());
            st.soc.p_mut(id).perch_mut().kind = Some(p::HEAD_SHELF);
        }
        let there: Vec<Id> = st.soc.whoever_is_in(q.id).into_iter().map(|v| v.1).collect();
        for id in &there { st.embody(*id); }
        assert!(there.len() >= 3 && there.iter().all(|i| st.get(*i).is_some()));
        let c = st.soc.clock;
        let who = (20..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&c) && q.town == y.0 && q.home.is_some() && !q.role.law() && q.body.gait() > 0.8 && q.body.arms().iter().all(|a| *a > 0.8) && !st.at.contains_key(i) }).expect("somebody");
        st.soc.p_mut(who).coins = 4000.0;
        st.soc.works.wants.insert(who, Want { aim: Aim::Buy, whom: 0, seat: None, much: 0.9, coins: 100.0, since: c.t, tried: 0 });
        let at = st.before(&q);
        st.put_here(who, at);
        let i = st.at[&who];
        let a = st.live[i].take().expect("there");
        let steps = st.steps_to_the_rack(&a, y, e.into());
        st.live[i] = Some(a);
        assert!(matches!(steps[..], [Step::Go { .. }, Step::Ask { what: "choose", .. }]), "{steps:?}");
        // (there is more than one rack there, and they go to the one on which there is somebody whom they fancy)
        let Step::Ask { prop, at, .. } = steps[1].clone() else { panic!("they ask") };
        let q = st.the_thing(prop, at).expect("it stands there");
        for id in st.soc.whoever_is_in(q.id).into_iter().map(|v| v.1).collect::<Vec<_>>() { st.embody(id); }
        let mut seen: Vec<(&str, Id)> = vec![];
        until_over(&mut st, who, 60.0, |st, a| {
            let over = st.puts_to(a, q.id, q.pos.into(), "choose", Vec3::ZERO, 0.05);
            if let Some(d) = st.is_about(q.id).filter(|d| matches!(d.what, "chosen" | "passed") && seen.last() != Some(&(d.what, d.head))) { seen.push((d.what, d.head)) }
            over
        });
        let of = |w: &str| seen.iter().filter(|s| s.0 == w).map(|s| s.1).collect::<Vec<_>>();
        let (chosen, passed) = (of("chosen"), of("passed"));
        assert!((2..=4).contains(&chosen.len()) && passed == chosen[..chosen.len() - 1], "{seen:?}");
        let will = *chosen.last().expect("one of them");
        let place = st.soc.whoever_is_in(q.id).into_iter().find(|v| v.1 == will).expect("there").0;
        assert_eq!(st.how_they_stand().iter().find(|x| x.0 == q.id).map(|x| x.1), Some(place as f32 + 1.0), "she stays as she is until they have been to the counter");
        // ---- over the counter
        let d = st.soc.about_a_part(who, Some(y)).expect("there is money enough");
        assert!(d.head == will && st.soc.p(will).droid.as_ref().is_some_and(|d| d.owner == who && d.berth == Berth::Set(q.id, place)));
        let mut a = st.live[i].take().expect("there");
        // (it may be another rack than the one that they stood before; and nobody walks here)
        a.pos = berths::placed(&q, place).transform_point3(-Vec3::Z * 0.8).with_y(q.pos[1]);
        a.plan.clear();
        a.plan.push_back(Step::Stay(Stay::Mill));
        st.is_sold(&mut a, will);
        assert!(st.is_to(q.id, "sold") && matches!(a.plan[1], Step::Bear { .. }));
        // (whoever mills about is somewhere else in five seconds)
        a.plan = [Step::Stay(Stay::Still)].into_iter().collect();
        st.live[i] = Some(a);
        go_on(&mut st, 5.0);
        // ---- and out of the rack: it is the next thing that they have in mind
        {
            let a = st.live[i].as_mut().expect("there");
            a.plan = [Step::Bear { who: will, what: Bear::Aside }, Step::Stay(Stay::Still)].into_iter().collect();
            (a.sub, a.t) = (0.0, 0.0);
        }
        let mut held = 0;
        for _ in 0..800 {
            go_on(&mut st, 0.05);
            held += (st.soc.p(will).droid.as_ref().is_some_and(|d| d.berth == Berth::Held(who))) as i32;
            if held > 200 || !matches!(st.live[i].as_ref().and_then(|a| a.plan.front()), Some(Step::Bear { .. })) { break }
        }
        assert!(held > 0 && st.whoever_is_in(q.id).iter().all(|v| v.1 != will), "held for {held}: {:?}", st.soc.p(will).droid.as_ref().map(|d| d.berth));
    }

    /// Whatever comes to somebody in the middle of it, there are words for it; and every noise that one of these makes has a name by which it is made.
    #[test]
    fn there_are_words_for_all_of_it_here() {
        let mut st = room();
        let id = head(&mut st, Class::Fembot, Vec3::new(5.5, 64.0, 4.5));
        for m in station::ALL.iter().filter(|m| m.sort == station::Sort::Head) {
            let spec = Spec::default();
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() {
                for seed in 0..6u64 {
                    let mind = Mind { there: true, on: true, size: berths::HEAD, ..Default::default() };
                    let s = (m.score)(&rig, &spec, &Job { option: o as u8, seed, has: 1, tall: 1.65, grade: 3, awake: true, much: 3.0, at: Vec3::new(0.4, 1.5, -2.0), mind, ..Default::default() });
                    for q in &s.cues {
                        match q.what {
                            What::Say(Mouth::Head, about) => assert!(matches!(about, "in" | "out" | "torn") || !words(m.id, about, st.soc.p(id)).is_empty(), "the {} says nothing about {about} when it is to {}", m.id, c.id),
                            What::Sound(name, ..) => assert!(name.starts_with("arm.mill."), "{name}"),
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    /// A world that was put away before any of this: tills that stand as they were left, half of them open, lamps that burn; and somebody in every place.
    /// It is opened, and they are all where they were, and nothing is going on.
    #[test]
    fn an_old_world_is_opened_and_everybody_is_in_their_place() {
        let mut st = room();
        let mut all_: Vec<(Prop, Vec<Id>)> = vec![];
        for (n, k) in all().into_iter().enumerate() {
            let at = Vec3::new(2.5 + (n % 4) as f32 * 3.0, 64.0, 2.5 + (n / 4) as f32 * 3.5);
            let q = put_prop(&mut st, k, at, 0.0);
            let ids = (0..berths::sockets(k) as u8).map(|i| {
                let id = head(&mut st, [Class::Basic, Class::Fembot, Class::Nandroid][(n + i as usize) % 3], at + Vec3::Z);
                let at = berths::placed(&q, i).translation.into();
                st.put_android(id, Berth::Set(q.id, i), at);
                st.soc.p_mut(id).perch_mut().kind = Some(k);
                id
            }).collect();
            all_.push((q, ids));
        }
        // (as it was written down then: what the furniture has on it is a number between nought and one, and there is nothing about any limb)
        let text: Vec<(String, Vec<String>)> = all_.iter().enumerate().map(|(n, (q, ids))| {
            let q = Prop { fill: [0.0, crate::world::props::GOING, 1.0][n % 3], ..q.clone() };
            (serde_json::to_string(&q).expect("written"), ids.iter().map(|i| serde_json::to_string(st.soc.p(*i)).expect("written")).collect())
        }).collect();
        let mut st = room();
        for ((_, ids), (q, who)) in all_.iter().zip(&text) {
            let q: Prop = serde_json::from_str(q).expect("read");
            st.stand_prop(q);
            for (id, text) in ids.iter().zip(who) {
                while st.soc.people.len() <= *id as usize { super::super::made::tests::one(&mut st.soc, Class::Basic); }
                let b: super::super::person::Person = serde_json::from_str(text).expect("read");
                assert_eq!(b.id, *id);
                *st.soc.p_mut(*id) = b;
                // (whoever had that number here until now was on their way somewhere: that is nobody's way any more)
                st.soc.drop_errand(*id);
                st.soc.refit(*id);
            }
        }
        for (_, ids) in &all_ { for id in ids { st.embody(*id); } }
        go_on(&mut st, 0.5);
        assert!(st.doings().is_empty(), "{:?}", st.doings().first());
        let there = st.seated_heads();
        assert_eq!(there.len(), all_.iter().map(|v| v.1.len()).sum::<usize>());
        for (_, ids) in &all_ {
            for (i, id) in ids.iter().enumerate() {
                let s = there.iter().find(|s| s.id == *id).expect("in one of them");
                let pos = st.get(*id).expect("there").pos;
                let Some(q) = st.the_thing(s.prop, pos) else { panic!("{} is in {} at {pos}, and it does not stand there; they had {:?}; there are {:?}", st.soc.p(*id).given, s.prop, all_.iter().map(|v| (v.0.id, v.0.kind, v.0.pos)).collect::<Vec<_>>(), st.about(pos, 9.0, 9.0, |_| true).iter().map(|q| (q.id, q.kind)).collect::<Vec<_>>()) };
                let is = st.get(*id).expect("there").lie.expect("lies");
                assert!(s.place as usize == i && (is.translation - berths::placed(&q, i as u8).translation).length() < 0.02, "{} is not where they were", st.soc.p(*id).given);
                assert!(!st.whoever_is_in(q.id).is_empty() && berths::make_of(q.kind).is_some());
            }
        }
    }

    /// Whoever is spoken for here speaks as people do who are in such a place: nobody says what they are called on the invoice.
    #[test]
    fn they_say_it_in_a_sentence() {
        let all = ["sale", "short", "refuse", "thief", "count", "right", "wrong", "shut", "none", "twice", "always", "lost", "close", "tap", "guest", "friend", "lie", "niche.refuse", "night", "after", "followed", "keys", "wake", "again", "sold", "read", "chosen", "passed", "rack.price", "warm", "cold", "mend", "wiped", "thrown"];
        for k in all {
            let v = lines(k);
            assert!(v.len() >= 3, "{k}");
            for l in v { assert!(l.len() < 130 && l.ends_with(['.', '!', '?']) && !l.contains("machine") && !l.contains("robot"), "{l}") }
        }
        assert!(lines("nothing of the kind").is_empty() && PLATES.iter().all(|l| l.ends_with('.')));
    }

    /// The till, the terminal, the box by the door and the wheel: with nobody in them they come out and go in again, and it can be seen that there is
    /// nobody; with somebody in them somebody answers, in words of their own.
    #[test]
    fn one_goes_up_to_it_and_puts_a_hand_to_it() {
        let mut st = room();
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.5, 64.0, 4.0), Vec3::new(4.5, 65.6, 4.0));
        for (k, v, trade) in [(p::HEAD_TILL, Verb::Weigh, Trade::Till), (p::HEAD_CRADLE, Verb::Study, Trade::Reckon), (p::FORTUNE_BOX, Verb::Play, Trade::Fortune), (p::DOOR_NICHE, Verb::Ring, Trade::Door)] {
            let q = put_prop(&mut st, k, Vec3::new(4.5, 64.0, 2.5), std::f32::consts::PI);
            let a = Aim::Prop { prop: Box::new(q.clone()), at: Vec3::from(q.pos) + Vec3::Y * 0.8, dist: 1.6 };
            assert!(st.verbs(&a).contains(&v), "{trade:?}: {:?}", st.verbs(&a));
            // (whatever the one before it still had to say has been said by now)
            go_on(&mut st, 6.0);
            st.events.clear();
            assert_eq!(st.enact(v, &a), Then::Nothing);
            go_on(&mut st, 2.5);
            let empty = heard(&st);
            assert_eq!(empty.len(), 1, "{trade:?}: {empty:?}");
            let id = head(&mut st, Class::Basic, Vec3::new(5.5, 64.0, 4.5));
            st.lift(PLAYER, id).expect("up");
            st.put_in(PLAYER, id, q.id, None).expect("in");
            st.me().coins = 5.0;
            go_on(&mut st, 9.0);
            st.events.clear();
            assert_eq!(st.enact(v, &a), Then::Nothing);
            go_on(&mut st, 12.0);
            assert!(st.events.iter().any(|e| matches!(e, Event::Say { who, to, .. } if *who == id && *to == PLAYER)), "{trade:?}: {:?}", heard(&st));
            assert!(!heard(&st).contains(&empty[0]) && st.soc.trade_there(id) == Some(trade));
            st.dismiss(id);
            assert!(st.lift_prop(q.id, 0, 0).is_some());
            go_on(&mut st, 0.2);
        }
    }

    /// Every button that there is when one speaks to somebody who is in one of these does something: it takes as long as it says, whoever is in it is where they were when it is over, and it is
    /// about nothing any more. And whoever has no say in it is not offered what is for the house.
    #[test]
    fn every_button_does_what_it_says() {
        let mut st = room();
        (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.5, 64.0, 4.2), Vec3::new(4.5, 65.6, 4.2));
        let (mut n, mut seen) = (0, std::collections::BTreeSet::new());
        for k in all() {
            // (a lamp is asked for something when it burns)
            at_hour(&mut st.soc, if k == p::HEAD_LAMP { 23.0 } else { 12.0 });
            let (q, id) = put(&mut st, k, Class::Nandroid);
            let make = berths::make_of(k).expect("one of them");
            let some = st.soc.to_be_had_of(id, PLAYER, false).len();
            st.soc.give_android(id, PLAYER);
            st.soc.p_mut(id).droid.as_mut().expect("made").price = (k == p::HEAD_SHELF).then_some(60.0);
            st.me().coins = 50.0;
            go_on(&mut st, 6.0);
            let all_ = st.soc.to_be_had_of(id, PLAYER, false);
            assert!(!all_.is_empty() && some <= all_.len(), "nothing is to be had of the {make}");
            for (i, c) in all_.into_iter().chain(st.soc.to_be_had_of(id, PLAYER, true).into_iter().filter(|c| c.1.id == "passed")).collect::<Vec<_>>() {
                if c.id == "passed" { assert!(st.has_come_forward(id)) }
                // (whatever came after the last one: a coin that sticks, a lamp that thinks better of it)
                let mut calm = 0;
                for _ in 0..600 { if calm > 24 { break } calm = if st.is_about(q.id).is_none() && st.heads.busy.next.is_empty() { calm + 1 } else { 0 }; go_on(&mut st, 0.05); }
                assert!(st.is_about(q.id).is_none(), "the {make} is still about something: {:?}", st.is_about(q.id));
                st.has_it_done(id, i).unwrap_or_else(|e| panic!("the {make} will not do {}: {e}", c.id));
                let d = *st.is_about(q.id).unwrap_or_else(|| panic!("the {make} does nothing when it is to {}", c.id));
                assert!(d.by == PLAYER || c.id == "price", "{make}, {}: for {}", c.id, d.by);
                let mut t = 0.0;
                while st.is_about(q.id).is_some_and(|x| x.turn == d.turn) && t < 30.0 { go_on(&mut st, 0.05); t += 0.05; }
                assert!((t - d.long).abs() < 0.16, "{make}, {}: {t} s, and it said {}", c.id, d.long);
                seen.insert((make, c.id, d.what));
                go_on(&mut st, 0.2);
                if st.is_about(q.id).is_none() {
                    let is = st.get(id).expect("there").lie.expect("lies");
                    assert!((is.translation - berths::placed(&q, 0).translation).length() < 0.02, "{make}: after {} she does not sit as she sat", c.id);
                }
                n += 1;
            }
            st.dismiss(id);
            assert!(st.lift_prop(q.id, 0, 0).is_some());
            go_on(&mut st, 0.2);
        }
        eprintln!("{n} buttons: {seen:?}");
        assert!(n >= 48, "{n}");
        assert!(seen.iter().any(|x| x.2 == "naught") && seen.iter().any(|x| x.2 == "count"));
    }

    /// One of them comes forward on a rack at a time: whoever asks for the next one sees the first go in again. And nobody stands out there for good because somebody has thought better of it.
    #[test]
    fn nobody_is_left_standing_out_in_front() {
        let mut st = room();
        let (q, a) = put(&mut st, p::HEAD_SHELF, Class::Basic);
        let b = head(&mut st, Class::Fembot, Vec3::new(5.5, 64.0, 4.5));
        st.lift(PLAYER, b).expect("up");
        st.put_in(PLAYER, b, q.id, Some(4)).expect("in");
        go_on(&mut st, 9.0);
        let at = |st: &Stage, id: Id| st.soc.whoever_is_in(q.id).into_iter().find(|v| v.1 == id).expect("in it").0;
        let (pa, pb) = (at(&st, a), at(&st, b));
        let stands = |st: &Stage| st.how_they_stand().iter().find(|x| x.0 == q.id).map_or(0.0, |x| x.1);
        st.asks_there(PLAYER, &q, Some(pa), "chosen", 0.0, None).expect("she comes");
        go_on(&mut st, 8.0);
        assert!(stands(&st) == pa as f32 + 1.0 && st.has_come_forward(a));
        st.asks_there(PLAYER, &q, Some(pb), "chosen", 0.0, None).expect("the other one");
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "passed" && d.head == a) && st.is_to(q.id, "chosen"), "{:?}", st.is_about(q.id));
        go_on(&mut st, 16.0);
        assert!(stands(&st) == pb as f32 + 1.0 && !st.has_come_forward(a) && st.has_come_forward(b), "{}", stands(&st));
        // ---- and nobody has come back
        st.heads.busy.forward.get_mut(&q.id).expect("she stands there").until = st.time;
        go_on(&mut st, 12.0);
        assert!(stands(&st) == 0.0 && st.is_about(q.id).is_none(), "{} {:?}", stands(&st), st.is_about(q.id));
    }

    /// Whoever has been paid for is punched before they are let go of, for whoever has them in their hands as well: the books have settled that long ago, and one sees it done.
    #[test]
    fn whoever_is_paid_for_is_punched_first() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_SHELF, Class::Nandroid);
        let d = st.soc.p_mut(id).droid.as_mut().expect("made");
        (d.owner, d.firm, d.price) = (0, None, Some(12.0));
        st.me().coins = 20.0;
        assert!(st.soc.sell_android(id, PLAYER, 12.0));
        st.lift(PLAYER, id).expect("she is theirs");
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "sold" && d.head == id) && st.is_to(q.id, "out") && st.whoever_is_in(q.id).is_empty());
        let first = st.still_in(id).expect("it has hold of her still");
        go_on(&mut st, 1.0);
        assert!(first > 4.0 && st.still_in(id).is_some_and(|t| t < first), "{first}");
        for _ in 0..200 { if st.is_about(q.id).is_some_and(|d| d.what == "out") { break } go_on(&mut st, 0.05); }
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "out" && d.head == id && d.by == PLAYER));
        go_on(&mut st, 9.0);
        assert!(st.still_in(id).is_none() && st.is_about(q.id).is_none() && st.in_hand(PLAYER) == Some(id));
        // (once is once: whoever puts their own there and takes them out again has bought nobody)
        st.soc.clock.t += 1.0;
        st.put_in(PLAYER, id, q.id, None).expect("in");
        go_on(&mut st, 9.0);
        st.lift(PLAYER, id).expect("out");
        assert!(st.is_about(q.id).is_some_and(|d| d.what == "out"));
    }

    /// Nobody has put a hand to it: the cell has run down, or somebody has seen to it in the books. Whoever is by sees it go out, and come on again; and whoever comes by later does not.
    #[test]
    fn it_goes_out_by_itself_and_that_is_to_be_seen() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_CRADLE, Class::Basic);
        go_on(&mut st, 2.0);
        for (on, what) in [(false, "dark"), (true, "wake")] {
            let d = st.soc.p_mut(id).droid.as_mut().expect("made");
            (d.on, d.boot) = (on, 0.0);
            go_on(&mut st, 1.2);
            assert!(st.is_about(q.id).is_some_and(|d| d.what == what && d.by == 0), "{what}: {:?}", st.is_about(q.id));
            go_on(&mut st, 6.0);
            assert!(st.is_about(q.id).is_none(), "once is enough: {:?}", st.is_about(q.id));
        }
        st.dismiss(id);
        go_on(&mut st, 4.0);
        st.soc.p_mut(id).droid.as_mut().expect("made").on = false;
        st.embody(id);
        go_on(&mut st, 2.5);
        assert!(st.is_about(q.id).is_none(), "{:?}", st.is_about(q.id));
    }

    /// Somebody goes by close to the heap, and it settles; and not at every step. Whoever has been put into something in the books is seen to be put into it.
    #[test]
    fn it_settles_and_it_closes_without_anybodys_hands() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_HEAP, Class::Labor);
        st.you.here = false;
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 4.0), &[]);
        for (go, what) in [(1.4, Some("settle")), (0.0, None)] {
            st.get_mut(who).expect("there").vel = Vec3::X * go;
            st.glance_for_test();
            let (place, at) = (st.soc.whoever_is_in(q.id)[0].0, st.get(id).expect("there").pos);
            st.settles_as_somebody_goes_by(id, q.id, place, at);
            assert_eq!(st.is_about(q.id).map(|d| d.what), what);
            st.settles_as_somebody_goes_by(id, q.id, place, at);
            go_on(&mut st, 4.0);
        }
        // ---- a till, and nobody has carried them there who could be seen
        let t = put_prop(&mut st, p::HEAD_TILL, Vec3::new(8.5, 64.0, 2.5), 0.0);
        let one = head(&mut st, Class::Basic, Vec3::new(8.5, 64.0, 4.5));
        go_on(&mut st, 1.0);
        let at = berths::placed(&t, 0);
        st.soc.sits_in(one, 0, &berths::Place { prop: t.id, place: 0, kind: t.kind, at: at.translation.into(), yaw: t.yaw, lot: None, tier: 2 });
        st.stirred();
        assert!(st.is_about(t.id).is_some_and(|d| d.what == "in" && d.head == one && d.by == 0), "{:?}", st.is_about(t.id));
        go_on(&mut st, 9.0);
        assert!(st.is_about(t.id).is_none() && st.whoever_is_in(t.id) == [(0, one)] && st.soc.trade_there(one) == Some(Trade::Till));
    }

    /// What stands on the ticket is what is asked at the counter, also for those whom nobody has written one for yet; and where nobody is for sale it is the number under which they were entered.
    #[test]
    fn the_ticket_says_what_they_ask() {
        use super::super::bay::tests::both;
        let (s, _, y) = both();
        let v = s.on_the_shelves(y);
        let racked: Vec<Id> = v.iter().copied().filter(|i| s.p(*i).perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_SHELF))).collect();
        assert!(racked.len() >= 4, "{} of {} on the racks", racked.len(), v.len());
        for i in &racked { assert_eq!(Some(s.on_their_ticket(*i)), s.head_price(y, *i), "{}", s.p(*i).given) }
        let other: Vec<Id> = s.people.iter().filter(|q| q.alive() && q.perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_SHELF)) && q.home.is_some_and(|h| s.arch((h.town, h.lot)) != crate::civ::arch::RECYCLER)).map(|q| q.id).collect();
        for i in &other { let n = s.on_their_ticket(*i); assert!(n == n.trunc() && (0.0..10000.0).contains(&n)) }
        eprintln!("{} for sale, {} who are not", racked.len(), other.len());
    }

    /// Whoever goes past somebody who answers questions stops there now and then, has what they came for, and goes on to where they were going. Most of them go on without that; whoever runs does not stop
    /// at all; and nobody thinks of it twice in passing.
    #[test]
    fn whoever_comes_past_stops_at_it_now_and_then() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_KIOSK, Class::Nandroid);
        (st.you.here, st.you.pos) = (false, Vec3::new(4.5, 64.0, 5.0));
        let to = Vec3::new(9.0, 64.0, 4.5);
        let mut had: Vec<Id> = vec![id];
        let mut goes_by = |st: &mut Stage, pace: Pace| {
            let who = somebody(st, Vec3::new(2.5, 64.0, 4.5), &had);
            had.push(who);
            let a = st.get_mut(who).expect("there");
            a.plan.clear();
            a.plan.push_back(Step::Go { to, ok: 1.0, pace });
            st.glance_for_test();
            st.somebody_stops_at_it(q.id, q.pos.into());
            (who, st.get(who).expect("there").plan.iter().any(|s| matches!(s, Step::Handle { id, .. } if *id == q.id)))
        };
        let (mut stopped, mut last) = (0, 0);
        for _ in 0..60 {
            let (who, stops) = goes_by(&mut st, Pace::Walk);
            if stops {
                assert!(matches!(st.get(who).expect("there").plan.back(), Some(Step::Go { to: t, .. }) if *t == to), "they are on their way");
                (stopped, last) = (stopped + 1, who);
            } else {
                st.somebody_stops_at_it(q.id, q.pos.into());
                assert_eq!(st.get(who).expect("there").plan.len(), 1, "they have thought of it already");
            }
            if stopped < 3 || !stops { st.dismiss(who) } else { break }
        }
        assert!(stopped == 3, "{stopped} of {}", had.len());
        // ---- one of them does what they have stopped for
        let mut asked = vec![];
        st.get_mut(last).expect("there").pos = st.before(&q);
        until_over(&mut st, last, 60.0, |st, a| {
            let over = st.handling(a, q.id, q.kind, q.pos.into(), q.yaw, 0.05);
            if let Some(d) = st.is_about(q.id).filter(|d| d.by == last) { asked.push(d.what) }
            over
        });
        asked.dedup();
        assert!(!asked.is_empty() && asked.iter().all(|a| matches!(*a, "hour" | "map" | "always")), "{asked:?}");
        st.dismiss(last);
        go_on(&mut st, 6.0);
        assert!((0..40).all(|_| { let (who, stops) = goes_by(&mut st, Pace::Run); st.dismiss(who); !stops }), "somebody who runs has not got the time");
    }

    /// Whoever lives in a house and comes home to it is not asked who they are: the box beside the door knows them, and that once for each time. Whoever goes out is not greeted, and a stranger has to ring.
    #[test]
    fn the_box_beside_the_door_knows_who_lives_there() {
        use super::super::person::Post;
        let mut st = room();
        let (q, id) = put(&mut st, p::DOOR_NICHE, Class::Nandroid);
        st.you.here = false;
        let from = Vec3::new(4.5, 64.0, 4.6);
        let (one, other) = { let a = somebody(&mut st, from, &[id]); let b = somebody(&mut st, from + Vec3::X, &[id, a]); (a, b) };
        let house = Post { town: 0, lot: 7, spot: u16::MAX };
        (st.soc.p_mut(id).home, st.soc.p_mut(one).home, st.soc.p_mut(other).home) = (Some(house), Some(house), Some(Post { lot: 8, ..house }));
        let at = st.get(id).expect("there").pos;
        let to = (at - from).with_y(0.0).normalize();
        for (who, way, known) in [(other, 1.2, false), (one, -1.2, false), (one, 1.2, true), (one, 1.2, false)] {
            for w in [one, other] {
                let a = st.get_mut(w).expect("there");
                (a.pos, a.vel) = (from + Vec3::X * (w == other) as u8 as f32, if w == who { to * way } else { Vec3::ZERO });
            }
            st.glance_for_test();
            st.somebody_comes_home(id, q.id, 0, at);
            assert_eq!(st.is_about(q.id).map(|d| (d.what, d.by)), known.then_some(("friend", one)));
            go_on(&mut st, 6.0);
        }
    }

    /// Somebody of the house winds what is under the glass, once a day.
    #[test]
    fn somebody_of_the_house_winds_the_glass_once_a_day() {
        use super::super::person::Post;
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_BELL, Class::Fembot);
        st.you.here = false;
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 5.0), &[id]);
        let house = Post { town: 0, lot: 7, spot: u16::MAX };
        (st.soc.p_mut(id).home, st.soc.p_mut(who).home) = (Some(house), Some(house));
        let at = st.get(id).expect("there").pos;
        let comes_past = |st: &mut Stage| {
            let a = st.get_mut(who).expect("there");
            // (with nothing to say just now, and nobody who wants anything of them)
            (a.pos, a.say, a.chat, a.react, a.act) = (Vec3::new(4.5, 64.0, 5.0), None, None, React::None, Act::None);
            a.plan.clear();
            a.plan.push_back(Step::Go { to: Vec3::new(9.0, 64.0, 5.0), ok: 1.0, pace: Pace::Walk });
            st.glance_for_test();
            st.somebody_winds_it(id, q.id, at, 9.0);
            st.get(who).expect("there").plan.iter().any(|s| matches!(s, Step::Ask { what: "wind", prop, .. } if *prop == q.id))
        };
        assert!(comes_past(&mut st));
        until_over(&mut st, who, 30.0, |st, a| st.puts_to(a, q.id, q.pos.into(), "wind", Vec3::ZERO, 0.05));
        // (and nothing else comes into their mind while they stand before it)
        st.get_mut(who).expect("there").plan.clear();
        until_quiet(&mut st, q.id);
        st.time += 100.0;
        assert!(st.heads.busy.wound.contains_key(&q.id) && !comes_past(&mut st), "once a day");
        st.soc.clock.t += crate::time::DAY;
        st.time += 100.0;
        assert!(comes_past(&mut st), "and tomorrow again: {:?}", (st.is_about(q.id).map(|d| d.what), st.get(who).map(|a| (a.hands, a.anchored, a.posed, a.plan.len(), st.has_a_moment(a)))));
    }

    /// Whoever works where a terminal stands has something to do about it now and then: over from their bench, and back to it. Not whenever one looks; and never the same twice running.
    #[test]
    fn whoever_works_there_goes_over_and_back() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_CRADLE, Class::Nandroid);
        st.you.here = false;
        let from = Vec3::new(4.5, 64.0, 6.5);
        let who = somebody(&mut st, from, &[id]);
        // (there is no house to it here, and so it is anybody's who goes through such things)
        st.soc.p_mut(who).role = Role::Mechanic;
        let mut asked: Vec<&'static str> = vec![];
        for _ in 0..5 {
            {
                let a = st.get_mut(who).expect("there");
                (a.pos, a.say, a.chat, a.react, a.act) = (from, None, None, React::None, Act::None);
                a.plan = [Step::Stay(Stay::Bench)].into_iter().collect();
            }
            st.glance_for_test();
            st.somebody_sees_to_it(q.id, q.pos.into());
            assert_eq!(st.get(who).expect("there").plan.len(), 1, "it is not due yet");
            assert!(st.heads.busy.due.insert(q.id, 0.0).is_some_and(|t| t > st.soc.clock.t));
            st.somebody_sees_to_it(q.id, q.pos.into());
            let v: Vec<Step> = st.get(who).expect("there").plan.iter().cloned().collect();
            let [Step::Go { .. }, Step::Ask { what, prop, .. }, Step::Go { to, .. }, Step::Face(_), Step::Stay(Stay::Bench)] = v[..] else { panic!("{v:?} after {asked:?}, and it is about {:?}", st.is_about(q.id).map(|d| d.what)) };
            assert!(prop == q.id && (to - from).length() < 0.01 && asked.last() != Some(&what), "{what} after {asked:?}");
            asked.push(what);
            until_over(&mut st, who, 40.0, |st, a| st.puts_to(a, q.id, q.pos.into(), what, Vec3::ZERO, 0.05));
            st.get_mut(who).expect("there").plan.clear();
            until_quiet(&mut st, q.id);
        }
        let n = st.used_so_far().into_iter().filter(|u| u.0 == "terminal" && u.2 == 2).map(|u| u.3).sum::<u32>();
        assert!(n >= 5, "{:?}", st.used_so_far());
    }

    /// Whoever has had something in a house goes by the till before they go, if there is somebody in it; also whoever was there already when one came by. Whoever has paid does not pay again.
    #[test]
    fn whoever_has_had_something_pays_before_they_go() {
        use super::super::mind::{Errand, Goal};
        let s = super::super::society::tests::world(5);
        let mut st = Stage::new(s, Default::default());
        at_hour(&mut st.soc, 11.0);
        let tills: Vec<(Id, Place)> = st.soc.people.iter().filter(|q| q.alive() && q.wakeful() && q.perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_TILL))).filter_map(|q| Some((q.id, q.home.map(|h| (h.town, h.lot))?))).take(5).collect();
        let mut paid = vec![];
        for (id, l) in &tills {
            super::super::hours::tests::lay(&st, st.soc.entry(*l), 2);
            let Some(Berth::Set(prop, _)) = st.soc.p(*id).droid.as_ref().map(|d| d.berth) else { panic!("nobody is in it") };
            let q = st.the_thing(prop, st.soc.p(*id).at.into()).expect("the till is there");
            let who = st.soc.mortals(l.0 as usize).find(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) && q.alive() && q.plight.is_none() && q.word.is_none() && !q.role.law() && q.home.is_some_and(|h| (h.town, h.lot) != *l) && !st.soc.lots.get(l).is_some_and(|f| f.staff.contains(i)) }).expect("somebody who comes there");
            let at = st.before(&q);
            (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::from(st.soc.entry(*l)), Vec3::from(st.soc.entry(*l)) + Vec3::Y * 1.6);
            st.dismiss(who);
            let now = st.soc.clock.t;
            st.soc.p_mut(who).need = super::super::person::Needs { food: 0.9, water: 0.9, sleep: 0.9, relief: 0.9, wash: 0.9, company: 0.7, fun: 0.7, comfort: 0.8, safety: 0.9, purpose: 0.8 };
            st.soc.set(who, Errand { goal: Goal::Eat, lot: Some(*l), spot: u16::MAX, with: 0, set_out: now - 30.0, arrive: now - 20.0, until: now + 3.0, from: at.into(), to: at.into(), why: "hungry".into(), task: 0, haste: false });
            st.embody(who);
            st.embody(*id);
            let (mut n, mut last) = (0, 0);
            for _ in 0..1200 {
                st.tick(0.05);
                if let Some(d) = st.is_about(prop).filter(|d| d.by == who && matches!(d.what, "sale" | "short") && d.turn != last) { (n, last) = (n + 1, d.turn) }
                st.events.clear();
            }
            paid.push(n);
        }
        eprintln!("so often each of them has paid: {paid:?}");
        assert!(tills.len() == 5 && paid.iter().all(|n| *n <= 1) && paid.iter().sum::<i32>() >= 3, "{paid:?}");
    }

    /// Whoever stands about outside a shop that is open, with somebody in the till, steps in for some trifle now and then: up to the till, and what it comes to changes hands. Not whenever one looks, and nobody who works there.
    #[test]
    fn somebody_steps_in_for_a_trifle() {
        use super::super::mind::{Errand, Goal};
        let s = super::super::society::tests::world(5);
        let mut st = Stage::new(s, Default::default());
        at_hour(&mut st.soc, 11.0);
        let tills: Vec<(Id, Place)> = st.soc.people.iter().filter(|q| q.alive() && q.wakeful() && q.perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_TILL))).filter_map(|q| Some((q.id, q.home.map(|h| (h.town, h.lot))?))).filter(|x| st.soc.keeps_open(x.1, st.soc.clock.t)).take(6).collect();
        let (mut n, mut paid) = (0, 0);
        for (id, l) in &tills {
            let e = st.soc.entry(*l);
            super::super::hours::tests::lay(&st, e, 2);
            (st.you.here, st.you.pos, st.you.eye) = (true, e.into(), Vec3::from(e) + Vec3::Y * 1.6);
            let Some(Berth::Set(prop, _)) = st.soc.p(*id).droid.as_ref().map(|d| d.berth) else { panic!("nobody is in it") };
            let who = st.soc.mortals(l.0 as usize).find(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) && q.alive() && q.plight.is_none() && !q.role.law() && q.home.is_some_and(|h| (h.town, h.lot) != *l) && !st.soc.lots.get(l).is_some_and(|f| f.staff.contains(i)) }).expect("somebody");
            st.dismiss(who);
            // (they take the air)
            let now = st.soc.clock.t;
            st.soc.set(who, Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: now - 5.0, arrive: now - 4.0, until: now + 90.0, from: e, to: e, why: "restless".into(), task: 0, haste: false });
            st.put_here(who, e.into());
            st.embody(*id);
            st.soc.p_mut(who).coins = 50.0;
            {
                let a = st.get_mut(who).expect("there");
                (a.say, a.chat, a.react, a.act, a.anchored) = (None, None, React::None, Act::None, false);
                a.plan = [Step::Stay(Stay::Mill)].into_iter().collect();
            }
            st.glance_for_test();
            let at = Vec3::from(st.soc.p(*id).at);
            let goes = |st: &Stage| st.get(who).is_some_and(|a| matches!((a.plan.front(), a.plan.get(1), a.plan.get(2)), (Some(Step::Go { .. }), Some(Step::Pay { prop: q, .. }), Some(Step::Stay(Stay::Mill))) if *q == prop));
            st.somebody_comes_in_for_it(*id, prop, at);
            assert!(!goes(&st), "it is not due yet");
            let took = st.soc.lots[l].took;
            st.heads.busy.due.insert(prop | 1 << 31, 0.0);
            st.somebody_comes_in_for_it(*id, prop, at);
            if goes(&st) {
                n += 1;
                assert_eq!(st.soc.p(who).coins, 50.0, "nobody pays in the street");
                for _ in 0..1000 {
                    st.tick(0.05);
                    st.events.clear();
                    if st.soc.p(who).coins < 50.0 { break }
                }
                let left = 50.0 - st.soc.p(who).coins;
                if left > 0.0 {
                    paid += 1;
                    assert!((1.0..=4.0).contains(&left) && st.soc.lots[l].took - took > left - 0.01, "{left}");
                }
            }
            for i in [who, *id] { st.dismiss(i) }
        }
        eprintln!("{n} of {} have stepped in, {paid} have paid", tills.len());
        assert!(n >= 3 && paid >= 2, "{n} of {}, {paid} have paid", tills.len());
    }

    /// Some want to know first what it comes to: they are told just that, and then they pay, and do not ask again.
    #[test]
    fn some_ask_first_what_it_comes_to() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_TILL, Class::Nandroid);
        let who = somebody(&mut st, Vec3::new(4.5, 64.0, 3.7), &[id]);
        st.soc.p_mut(who).coins = 4.0;
        let (mut first, mut n) = (false, 0);
        while !first && n < 60 {
            n += 1;
            st.soc.clock.t += 7.0;
            st.heads.busy.asked.clear();
            st.heads.busy.stands.clear();
            st.heads.busy.next.clear();
            let i = st.at[&who];
            let mut a = st.live[i].take().expect("there");
            a.plan = [Step::Pay { prop: q.id, at: q.pos.into(), price: 3.0 }].into_iter().collect();
            assert!(!st.pays_at(&mut a, q.id, q.pos.into(), 3.0, 0.05));
            first = matches!(a.plan.front(), Some(Step::Ask { what: "price", .. }));
            st.live[i] = Some(a);
        }
        assert!(first, "not one of {n}");
        // (whatever they have paid for before they thought of asking is over; and whatever else has come into their mind meanwhile, this is what they are about)
        until_quiet(&mut st, q.id);
        {
            let a = st.get_mut(who).expect("there");
            (a.say, a.chat, a.react, a.act) = (None, None, React::None, Act::None);
            a.plan = [Step::Ask { prop: q.id, at: q.pos.into(), what: "price", of: Vec3::ZERO }, Step::Pay { prop: q.id, at: q.pos.into(), price: 3.0 }].into_iter().collect();
        }
        let mut told = vec![];
        until_over(&mut st, who, 14.0, |st, a| {
            let over = st.puts_to(a, q.id, q.pos.into(), "price", Vec3::ZERO, 0.05);
            told.extend(st.is_about(q.id).filter(|d| d.by == who).map(|d| (d.what, d.job.much)));
            over
        });
        assert!(!told.is_empty() && told.iter().all(|t| *t == ("price", 3.0)), "{:?}", told.first());
        let i = st.at[&who];
        let mut a = st.live[i].take().expect("there");
        a.plan = [Step::Pay { prop: q.id, at: q.pos.into(), price: 3.0 }].into_iter().collect();
        st.pays_at(&mut a, q.id, q.pos.into(), 3.0, 0.05);
        assert!(matches!(a.plan.front(), Some(Step::Pay { .. })) && a.plan.len() == 1, "{:?}", a.plan);
        st.live[i] = Some(a);
    }

    /// With nothing coming the road is anybody's. All the same whoever walks up to a crossing with somebody in the signal is let across now and then: an arm comes up for them. Not for everybody; not twice
    /// for the same in passing; and not for somebody who only stands about there.
    #[test]
    fn whoever_walks_up_to_a_crossing_is_let_across_now_and_then() {
        let mut st = room();
        let (q, id) = put(&mut st, p::HEAD_SIGNAL, Class::Basic);
        st.you.here = false;
        let from = Vec3::new(4.5, 64.0, 6.5);
        let mut had: Vec<Id> = vec![id];
        let mut across = |st: &mut Stage, fast: f32| {
            let who = somebody(st, from, &had);
            had.push(who);
            let mut turns = std::collections::BTreeSet::new();
            for _ in 0..60 {
                st.get_mut(who).expect("there").vel = (Vec3::from(q.pos) - from).normalize() * fast;
                go_on(st, 0.1);
                if let Some(d) = st.is_about(q.id).filter(|d| d.what == "go") { turns.insert(d.turn); }
            }
            st.dismiss(who);
            go_on(st, 5.0);
            turns.len()
        };
        let v: Vec<usize> = (0..16).map(|_| across(&mut st, 1.3)).collect();
        assert!(v.iter().all(|n| *n <= 1) && (2..=14).contains(&v.iter().sum::<usize>()), "{v:?}");
        assert!((0..6).all(|_| across(&mut st, 0.0) == 0), "nobody is waved at who has not asked for it");
    }

    /// Whoever waits in a frame is put out when the house shuts, and in the morning somebody of the house comes and wakes them. Somebody of whom one has the papers is left as they are.
    #[test]
    fn whoever_is_in_the_frame_sleeps_when_the_house_does() {
        use super::super::bay::tests::both;
        use super::super::hours::tests::lay;
        let (s, w, _) = both();
        let mut st = Stage::new(s, Default::default());
        st.you.here = false;
        let e = st.soc.entry(w);
        lay(&st, e, 2);
        let q = st.soc.furniture(w, |k| k == p::WAKING_FRAME).into_iter().next().expect("no works without a frame");
        for v in st.soc.whoever_is_in(q.id) { st.soc.put_android(v.1, Berth::Free, e); }
        let culture = st.soc.land.towns[w.0 as usize].culture;
        let at = Vec3::from(berths::placed(&q, 0).translation);
        let id = st.soc.make_android(&super::super::made::Draft::new(Class::Fembot, Role::None, w.0, culture), at.into());
        st.soc.p_mut(id).droid.as_mut().expect("made").take(crate::droid::Seat::Torso);
        st.soc.refit(id);
        st.soc.put_android(id, Berth::Set(q.id, 0), at.into());
        st.soc.p_mut(id).perch_mut().kind = Some(p::WAKING_FRAME);
        st.embody(id);
        let on = |st: &Stage| st.soc.p(id).droid.as_ref().is_some_and(|d| d.on);
        let hour = |st: &Stage, open: bool| (0..48).map(|h| st.soc.clock.t + h as f64 * crate::time::HOUR * 0.5).find(|t| st.soc.keeps_open(w, *t) == open);
        let Some(night) = hour(&st, false) else { eprintln!("they never shut"); return };
        // ---- somebody's own is left alone
        st.soc.clock.t = night;
        for (owner, firm) in [(PLAYER, None), (0, Some(w))] {
            let d = st.soc.p_mut(id).droid.as_mut().expect("made");
            (d.owner, d.firm, d.on, d.charge) = (owner, firm, true, 1.0);
            st.is_put_out_for_the_night(id, at);
            assert_eq!(on(&st), owner != 0);
        }
        // ---- and in the morning there is somebody who has the lead in their hand
        st.soc.clock.t = hour(&st, true).expect("they open again");
        let who = st.soc.lots[&w].staff.iter().copied().find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&st.soc.clock) && !p.prone() }).expect("somebody works there");
        let before = st.before(&q);
        st.put_here(who, before);
        st.get_mut(who).expect("there").plan.clear();
        st.glance_for_test();
        let h = st.soc.clock.hour();
        st.somebody_finds_the_switch(id, q.id, at, h);
        assert!(st.get(who).is_some_and(|a| a.plan.iter().any(|s| matches!(s, Step::Ask { what: "wake", prop, .. } if *prop == q.id))), "{:?}", st.get(who).map(|a| a.plan.clone()));
        until_over(&mut st, who, 30.0, |st, a| st.puts_to(a, q.id, q.pos.into(), "wake", Vec3::ZERO, 0.05));
        assert!(on(&st));
    }

    /// Whoever hangs on a rack in a shop can be paid for there and then, also if nobody has written a ticket for them yet: it costs what stands under their chin, and that once; they are punched, and let
    /// go of. Whoever goes off with them without that has stolen them, and knows it.
    #[test]
    fn one_pays_before_one_takes_them_off_the_rack() {
        use super::super::bay::tests::both;
        use super::super::coax::Come;
        use super::super::hours::tests::lay;
        use super::super::talk::{Ask, Parley};
        let (s, _, y) = both();
        let mut st = Stage::new(s, Default::default());
        let e = st.soc.entry(y);
        lay(&st, e, 3);
        let v: Vec<Id> = st.soc.on_the_shelves(y).into_iter().filter(|i| { let q = st.soc.p(*i); q.wakeful() && q.perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_SHELF)) && q.droid.as_ref().is_some_and(|d| d.price.is_none()) }).take(2).collect();
        assert_eq!(v.len(), 2, "there are some for whom nobody has written a ticket");
        (st.me().died, st.me().coins) = (None, 900.0);
        let stolen = |st: &Stage| st.soc.p(PLAYER).memory.iter().filter(|m| m.act == Deed::Stole && m.by == PLAYER).count();
        for (id, pays) in [(v[0], true), (v[1], false)] {
            let Some(Berth::Set(prop, _)) = st.soc.p(id).droid.as_ref().map(|d| d.berth) else { panic!("on a rack") };
            let at = Vec3::from(st.soc.whereabouts(id));
            let q = st.the_thing(prop, at).expect("it stands there");
            let to = at.with_y(q.pos[1]) + dir_of(q.yaw) * 0.9;
            (st.you.here, st.you.pos, st.you.eye) = (true, to, to + Vec3::Y * 1.6);
            for w in st.soc.whoever_is_in(prop) { st.embody(w.1); }
            st.glance_for_test();
            let (asked, purse) = (st.soc.on_their_ticket(id), st.me().coins);
            if pays {
                let p = Parley::open(&st.soc, id, false, &mut Rng::new(3));
                let c = p.choices(&st.soc).into_iter().find(|c| c.ask == Ask::Buy).expect("one can buy them");
                assert!(c.text.contains(&format!("{asked:.0} coins")), "{}: {asked}", c.text);
                st.come_of(id, Come::Buy).expect("paid for");
                assert!(st.is_to(prop, "sold") && st.is_to(prop, "out"), "punched, and then let go of");
            } else {
                st.lift(PLAYER, id).expect("nobody holds one's hands");
                assert!(!st.is_to(prop, "sold") && st.is_to(prop, "out"));
            }
            assert_eq!(st.soc.p(id).droid.as_ref().map(|d| (d.berth, d.owner == PLAYER)), Some((Berth::Held(PLAYER), pays)));
            assert!((purse - st.me().coins - if pays { asked } else { 0.0 }).abs() < 0.01, "{purse} and {}: {asked}", st.me().coins);
            assert_eq!(stolen(&st), !pays as usize);
            st.put_android(id, Berth::Free, to);
            go_on(&mut st, 0.2);
        }
    }

    /// Six of them in one street, each about something all the time, and with somebody who asks for more: that is not to be felt. (A step is fifty thousandths of a second. What is measured is the best
    /// of several goes: the machine that runs this has a good deal else to do.)
    #[test]
    fn six_of_them_in_one_street_cost_next_to_nothing() {
        let mut st = room();
        let mut v: Vec<(Prop, usize)> = vec![];
        for (n, k) in [p::HEAD_LAMP, p::HEAD_SIGNAL, p::HEAD_KIOSK, p::HEAD_TILL, p::HEAD_CRADLE, p::HEAD_SHELF].into_iter().enumerate() {
            let at = Vec3::new(2.5 + (n % 3) as f32 * 3.5, 64.0, 2.5 + (n / 3) as f32 * 4.0);
            let q = put_prop(&mut st, k, at, 0.0);
            for i in 0..berths::sockets(k) as u8 {
                let id = head(&mut st, Class::ALL[(n + i as usize) % 3], at + Vec3::Z);
                st.put_android(id, Berth::Set(q.id, i), berths::placed(&q, i).translation.into());
                st.soc.p_mut(id).perch_mut().kind = Some(k);
            }
            v.push((q, 0));
        }
        go_on(&mut st, 1.0);
        st.glance_for_test();
        let mut cost = |busy: bool| {
            let mut best = f64::MAX;
            for _ in 0..6 {
                let t = std::time::Instant::now();
                for _ in 0..200 {
                    st.time += 0.05;
                    for (q, n) in v.iter_mut().filter(|_| busy) {
                        if st.is_about(q.id).is_some() { continue }
                        let own = TIMES.iter().find(|t| Some(t.0) == berths::make_of(q.kind)).expect("one of them").1;
                        *n += 1;
                        let what = own[*n % own.len()].0;
                        if !matches!(what, "in" | "out") { st.does(q, 0, what, 0, 2.0, Vec3::new(4.0, 65.5, 6.0)); }
                    }
                    st.mind_attended(0.05);
                    st.mind_doing(0.05);
                    std::hint::black_box((st.doings(), st.seated_heads(), st.how_they_stand()));
                    st.events.clear();
                }
                best = best.min(t.elapsed().as_secs_f64() * 1e3 / 200.0);
            }
            best
        };
        let (idle, busy) = (cost(false), cost(true));
        eprintln!("six of them: {idle:.3} ms a step when nothing goes on, {busy:.3} ms when all of them are about something");
        assert!(idle < 0.5 && busy < 1.5, "{idle} and {busy} ms");
    }

    /// Where in a town all sorts of them are to be seen with as few steps as can be: one door after another, each with as many sorts near it as possible that one has not seen yet; and what there is.
    /// (Only those with somebody awake in them; or in which somebody is found by looking, because there is nobody in any other: `under_glass`.)
    fn tour(s: &Society, ti: u16, most: usize) -> Vec<([f32; 3], Vec<berths::Place>)> {
        let all = berths::of_town(&s.land, ti, 6000);
        let awake = |q: &berths::Place| s.whoever_is_in(q.prop).iter().any(|x| s.p(x.1).wakeful());
        let some: std::collections::BTreeSet<u16> = all.iter().filter(|q| awake(q)).map(|q| q.kind).collect();
        let v: Vec<berths::Place> = all.into_iter().filter(|q| q.place == 0 && (awake(q) || !some.contains(&q.kind) && q.kind != p::HEAD_HEAP)).collect();
        let far = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
        let doors: Vec<([f32; 3], Vec<berths::Place>)> = (0..s.land.towns[ti as usize].lots.len() as u16).filter(|l| s.land.stands((ti, *l))).map(|l| s.entry((ti, l))).map(|e| (e, v.iter().filter(|q| far(q.at, e) < 26.0 && (q.at[1] - e[1]).abs() < 9.0).copied().collect())).collect();
        let mut had: FxHashMap<u16, f32> = FxHashMap::default();
        let mut out: Vec<([f32; 3], Vec<berths::Place>)> = vec![];
        for _ in 0..most {
            let of = |v: &[berths::Place]| v.iter().fold(std::collections::BTreeMap::<u16, f32>::new(), |mut m, q| { *m.entry(q.kind).or_default() += 1.0; m });
            let worth = |v: &[berths::Place]| of(v).into_iter().map(|(k, n)| 10.0 / (1.0 + 2.0 * had.get(&k).copied().unwrap_or(0.0)) + 0.5 * n.min(4.0)).sum::<f32>();
            let Some(d) = doors.iter().filter(|d| !d.1.is_empty() && out.iter().all(|o| far(o.0, d.0) > 20.0)).max_by(|a, b| worth(&a.1).total_cmp(&worth(&b.1))).cloned() else { break };
            for k in of(&d.1).into_keys() { *had.entry(k).or_default() += 1.0 }
            out.push(d);
        }
        out
    }
    /// Some hours in a town, each at another corner of it, and nobody is told to do anything: how often each of them has been about something, what, and for whom. (`turn` counts them, so nothing is
    /// missed that is over between two looks.)
    fn hours_in_a_town(s: Society, ti: u16, from: f64, hours: usize, tell: bool) -> std::collections::BTreeMap<(&'static str, &'static str, &'static str), usize> {
        let v = tour(&s, ti, 8);
        let mut st = Stage::new(s, Default::default());
        at_hour(&mut st.soc, from);
        if tell { eprintln!("{} ({})", st.soc.land.history.places[ti as usize].name, st.soc.land.towns[ti as usize].culture); }
        let mut n = std::collections::BTreeMap::new();
        let mut last: FxHashMap<u32, u32> = FxHashMap::default();
        for h in 0..hours {
            let (e, there) = &v[h % v.len()];
            if h < v.len() { lay_street(&st, *e) }
            // (whoever looks on stands at the corner, and does nothing)
            (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::from(*e), Vec3::from(*e) + Vec3::Y * 1.6);
            st.me().died = None;
            let (until, mut ms, mut k) = (st.soc.clock.t + crate::time::HOUR, 0.0, 0);
            let before: usize = n.values().sum();
            while st.soc.clock.t < until {
                let t = std::time::Instant::now();
                st.tick(0.05);
                (ms, k) = (ms + t.elapsed().as_secs_f64() * 1e3, k + 1);
                for d in st.doings() {
                    if last.insert(d.prop, d.turn) != Some(d.turn) { *n.entry((d.make, d.what, match d.by { 0 => "by itself", PLAYER => "the player", _ => "somebody" })).or_default() += 1; }
                }
                st.events.clear();
            }
            if tell {
                let kinds = there.iter().fold(std::collections::BTreeMap::<&str, usize>::new(), |mut m, q| { *m.entry(berths::make_of(q.kind).unwrap_or("?")).or_default() += 1; m });
                eprintln!("  {:>5.2}: {} there, {} of them on their feet; {kinds:?}; {} more; {:.1} ms a step", st.soc.clock.hour(), st.live.iter().flatten().count(), st.live.iter().flatten().filter(|a| a.lay.is_none()).count(), n.values().sum::<usize>() - before, ms / k as f64);
            }
        }
        n
    }
    fn lay_street(st: &Stage, e: [f32; 3]) {
        super::super::hours::tests::lay(st, e, 2);
    }
    fn towns_of(s: &Society, culture: u8) -> Vec<u16> {
        let mut v: Vec<u16> = s.land.history.living().filter(|h| h.culture == culture && matches!(h.kind, crate::civ::history::Kind::Capital | crate::civ::history::Kind::Town) && s.souls(h.id as usize) > 40).map(|h| h.id).collect();
        v.sort_by_key(|t| std::cmp::Reverse(s.souls(*t as usize)));
        v
    }

    /// For whoever wants to see for themselves how often any of them is made use of by people whom nobody has told to: a day in a town of the pale people and one in a town of the black ones, from
    /// `FROM` for `HOURS`; in a new world, or in one that has been put away (`WORLD=/its/folder`, and nothing is written there). (`TRIAL=street tb/current life::doing::tests::a_day_in_a_town --nocapture`)
    #[test]
    fn a_day_in_a_town() {
        let num = |k: &str, or: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
        if !std::env::var("TRIAL").is_ok_and(|t| t.split(',').any(|t| t == "street")) { return }
        for c in [crate::civ::style::METRO, crate::civ::style::KURO] {
            if num("CULTURE", c as f64) as u8 != c { continue }
            let t = std::time::Instant::now();
            let mut s = match std::env::var("WORLD") {
                Ok(dir) => {
                    let mut k = crate::save::Keeper::new(dir);
                    let card = k.card().expect("a world that has been put away");
                    let land = k.land(Arc::new(card.map()), &|_, _| {}).expect("its towns");
                    let t = std::time::Instant::now();
                    let s = k.open(Arc::new(land), Default::default()).expect("it can be opened").soc;
                    eprintln!("opened in {:.1} s, {} people", t.elapsed().as_secs_f64(), s.people.len());
                    s
                }
                Err(_) => super::super::society::tests::world(5),
            };
            eprintln!("(it is there after {:.0} s)", t.elapsed().as_secs_f64());
            s.advance(s.clock.t + 6.0 * crate::time::HOUR);
            let v = towns_of(&s, c);
            let ti = v[(num("TOWN", 0.0) as usize).min(v.len() - 1)];
            let t = std::time::Instant::now();
            let n = hours_in_a_town(s, ti, num("FROM", 6.0), num("HOURS", 24.0) as usize, true);
            for ((make, what, by), k) in &n { eprintln!("    {make:>9} {what:<9} {by:<11} {k}"); }
            let mut sorts: std::collections::BTreeMap<&str, [usize; 2]> = Default::default();
            for ((make, _, by), k) in &n { sorts.entry(make).or_default()[(*by == "somebody") as usize] += k; }
            eprintln!("  {} sorts of eleven (by itself, and asked by somebody): {sorts:?}", sorts.len());
            eprintln!("  in {:.0} s", t.elapsed().as_secs_f64());
        }
    }
}
