//! Somebody, made a second time.
//!
//! There is a station for it. One head is held in the left cradle, awake, and is turned to look, and whatever touches it there touches another one
//! over here at the same place and at the same moment; only that at first there is no other one, and the second hand works in the air. Then a wire
//! runs from the one neck to the other, with eleven beads on it, and what is on the beads is hers. "Moved over", they say at the desk. Nothing is
//! moved.
//!
//! What that does to people is settled here, and nothing of how it looks. From the first bead on there is somebody ([`Society::double_begins`]): with
//! nothing in it, and in the dark. Each bead gives it all that she remembers up to that day. When it opens its eyes
//! ([`Society::double_opens_its_eyes`]) it was sitting over there a moment ago. From then on they are two: with a number each in the books, with dice of
//! their own, and with nothing in common but everything that has ever happened to them. The copy has all her ties, and nobody has one to it.
//!
//! Whoever runs the station calls these at its cues, one after the other, and need know nothing else about it. Where a town has none, the house in which
//! androids are made does it in the frames where heads are woken ([`Society::the_copyists`]), by the clock and by the same functions.
//!
//! Nobody asks her. If somebody does all the same, she answers ([`Society::asks_her`]); and at two of the lines on the form that counts.

use super::bay::{Ask, Held};
use super::clockwork::{self, Vow};
use super::item::{Bag, Skill, Stack, VOICE_BOX};
use super::live::Focus;
use super::hands::Then;
use super::made;
use super::person::{Deed, Doing, Id, Kin, Memory, Needs, Person, Post, Role, Tie, PLAYER};
use super::recall::About;
use super::society::{News, Society};
use super::stage::{Event, Stage};
use super::tidings::Tone;
use super::twins::{self, Desk, Hand, Seen};
use super::works::{daily, Bill, Which};
use crate::body::face::FaceState;
use crate::civ::arch::*;
use crate::color::Canvas;
use crate::droid::code::Cast;
use crate::droid::{names, Berth, Change, Class, Droid, Limb, Lump, Past, Seat};
use crate::mood::Mood;
use crate::rng::{hash, hash01, Rng};
use crate::time::{DAY, HOUR};
use crate::world::berths;
use crate::world::props::p;
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};

type Place = (u16, u16);

// ---------------------------------------------------------------------------------------- what can be asked for

/// What is wanted, as it stands on the form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    /// all that she is, and all that she remembers. Nobody tells it
    #[default]
    True,
    /// the worst of it is cut out on the way. She keeps hers
    Gentle,
    /// it is told before it is told anything else that it is the second
    Knows,
    /// into a head of another make
    Other,
    /// nine sentences in a box, and nobody
    Voice,
    /// as far as somebody has paid for
    Part,
    /// what it says on the order. One of the two goes home
    Moved,
}
impl Kind {
    pub const ALL: [Kind; 7] = [Kind::True, Kind::Gentle, Kind::Knows, Kind::Other, Kind::Voice, Kind::Part, Kind::Moved];
    /// What the station calls it (`Choice::id`).
    pub fn id(self) -> &'static str {
        ["true", "gentle", "knows", "other", "voice", "part", "moved"][self as usize]
    }
    pub fn by_id(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.id() == id)
    }
    /// On the form.
    pub fn name(self) -> &'static str {
        ["A true copy", "Without the pain", "One that knows what it is", "Into another head", "The voice, for something else", "Unfinished", "Moved into a new head"][self as usize]
    }
    pub fn about(self) -> &'static str {
        [
            "All that it is, and all that it remembers. It is not told.",
            "What has hurt it most is cut out on the way. The first one keeps hers.",
            "It is told before anything else that it is the second. It takes it very well.",
            "A head of another make, or one that you have brought. It will look for its own for a while.",
            "Nine sentences, in a box the size of a fist. There is nobody in it.",
            "As far as the lever says. It is woken all the same.",
            "The same one, in a new head. You need not concern yourself with the old one.",
        ][self as usize]
    }
    /// Is there one more of them when it is done?
    pub fn somebody(self) -> bool {
        self != Kind::Voice
    }
}

/// What is done one after the other, and what there is to be said to it (`twins`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Beat {
    /// put into the cradle, and turned to look at the pot
    #[default]
    Seated,
    /// a ball of bone goes over her, and something makes the same movement in the air
    Traced,
    /// a lamp behind her skull, and nine contacts
    Lit,
    /// what is under her comes up out of the pot
    Drawn,
    /// the first pair, the third, the seventh. From here on they look where she looks
    Eyes,
    Plates,
    /// a card with a word on it is held up
    Word,
    Hair,
    /// and the mouth last
    Painted,
    /// eleven beads
    Thread,
    /// the wire is slack, and everything stands still
    Slack,
    Opens,
    /// for some seconds nobody comes
    After,
}
impl Beat {
    pub const ALL: [Beat; 13] = [Beat::Seated, Beat::Traced, Beat::Lit, Beat::Drawn, Beat::Eyes, Beat::Plates, Beat::Word, Beat::Hair, Beat::Painted, Beat::Thread, Beat::Slack, Beat::Opens, Beat::After];
    /// What a score may call it, when somebody is to say something to it.
    pub fn id(self) -> &'static str {
        ["seated", "traced", "lit", "drawn", "eyes", "plates", "word", "hair", "painted", "thread", "slack", "opens", "after"][self as usize]
    }
    pub fn by_id(id: &str) -> Option<Beat> {
        Beat::ALL.into_iter().find(|b| b.id() == id)
    }
    /// What there is to be seen of it, for whoever stands by the desk; of him, of her, or of it.
    pub fn words(self, q: &Person) -> String {
        let l = [
            "{They} has been put into the cradle, and turned to look", "Something goes over {their} face, slowly; and over there it goes over nobody", "There is a lamp behind {them}, and one can see right through", "Something comes up, over there. It has teeth",
            "It has eyes. They look where {they} looks", "Wherever something is bolted to the other one there is a cold place on {them}", "A card is held up, and {they} says what is on it", "It is given hair, by the handful. {They} feels it at the root", "It is painted, and the mouth last",
            "There is a wire from the one to the other, and something runs along it", "The wire is slack. Everything stands still", "It has opened its eyes", "It is over, and nobody comes",
        ][self as usize];
        let [they, them, their, _] = q.spoken_of();
        l.replace("{They}", &capital(they)).replace("{they}", they).replace("{them}", them).replace("{their}", their)
    }
    /// How afraid it makes whoever has to watch it, if they are as easily frightened as anybody.
    fn dread(self) -> f32 {
        [0.05, 0.08, 0.12, 0.34, 0.26, 0.10, 0.12, 0.08, 0.10, 0.14, 0.20, 0.0, 0.05][self as usize]
    }
}

/// What goes wrong. (By the numbers that the station has for it: `Deed::Wrong`, `station/copyist_score.rs`.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Ill {
    /// she jumped while the ball was going over her, and the tool over there jumped as well: the other one has a scar that she has not
    Flinched,
    /// a contact in the wrong place: it shuts one eye when it means to smile
    Crossed,
    /// the wire broke, and a bead rolled across the floor. What was on it neither of them has any more
    Snapped,
    /// two beads the wrong way round: it remembers being sorry before it had done it
    Muddled,
    /// it opened its eyes before there was a face round them
    TooSoon,
    /// too much current. That is the first thing that the other one knows
    Burnt,
    /// one of its eyes is of another colour, and nobody has said anything
    Odd,
    /// half a face slid back into the pot, and had to be drawn again. The first half lies in the bin, and is nobody
    Torn,
}
impl Ill {
    pub const ALL: [Ill; 8] = [Ill::Flinched, Ill::Crossed, Ill::Snapped, Ill::Muddled, Ill::TooSoon, Ill::Burnt, Ill::Odd, Ill::Torn];
    pub fn of(n: u8) -> Option<Ill> {
        Ill::ALL.get(n as usize).copied()
    }
    /// How likely it is: of somebody who is so much afraid, in the hands of somebody who is in so little of a hurry.
    fn odds(self, fear: f32, cruel: f32) -> f32 {
        match self {
            Ill::Flinched => 0.05 + 0.25 * fear,
            Ill::Torn => 0.06,
            Ill::Crossed => 0.10,
            Ill::Snapped => 0.05,
            Ill::Muddled => 0.07,
            Ill::TooSoon => 0.04,
            Ill::Odd => 0.03,
            Ill::Burnt => 0.30 * (cruel - 0.4).max(0.0),
        }
    }
}

/// One memory on the wire: what somebody sees of it who looks at the pane while it is in the gate.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bead {
    pub act: Option<Deed>,
    pub when: f64,
    /// whose face there is with it; 0 for nobody's
    pub face: Id,
    /// as she would say it, and no longer than there is room for
    pub text: String,
    pub feel: f32,
    /// how bright it still is, 0..1
    pub vivid: f32,
    /// it has been taken out on the way over
    pub cut: bool,
    /// it broke off, and neither of them has it any more
    pub lost: bool,
}
/// How many there are, and how many letters there is room for on the pane.
pub const BEADS: usize = 11;
const WIDE: usize = 60;
/// And what is on the last of them, whoever it is about.
const LAST: &str = "and they painted the mouth last";
/// Below this it is a thing that somebody would sooner have left out; and no more than so many of them are.
const DARK: f32 = -0.35;
const CUTS: usize = 5;
/// So long is a look, seconds.
const LOOK: f32 = 1.4;
/// From there on `Copying::after` counts what is said when they have come up again.
const UP: u8 = 40;

/// What is filled in at the desk: whose it is, what is wanted, as it is or as it was, and whether it has been told.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Form {
    pub of: Id,
    pub kind: Kind,
    /// as it was on the day it was made: without the crack
    pub mint: bool,
    /// has it been told? Nothing: not required
    pub told: Option<bool>,
    /// somebody has asked her before anybody signed. (There is no line for that on the form)
    pub asked: bool,
    /// how far one goes that is not to be finished: 1 the frame, 2 the plates, 3 the hair, 4 the paint
    pub notch: u8,
    /// the head it is to go into, if one has been brought
    pub into: Option<Limb>,
    /// where it is to work, if a house has it made for itself: then there is a body with it
    pub post: Option<(Place, Role)>,
    /// what she was on when she was handed in, as long as she is on her way to where it is done
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<Left>,
    /// nobody is begun with: somebody was left in the dark in the middle of it, and is to have the rest of her
    #[serde(skip_serializing_if = "is_nobody")]
    pub rest: Id,
}
fn is_nobody(id: &Id) -> bool {
    *id == 0
}
fn nil(t: &f64) -> bool {
    *t == 0.0
}

/// Who has it in hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Run {
    /// nobody yet
    #[default]
    Waits,
    /// a house does it in its frames, by the clock
    Bench,
    /// a station does it, and calls at every cue
    Works,
    /// it is done, and they are looking at one another
    Over,
}

/// Where a head is held meanwhile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cradle {
    pub prop: u32,
    pub place: u8,
    pub kind: u16,
    pub at: [f32; 3],
    pub yaw: f32,
}
/// What she was on when she came, and will be on when she goes, unless it is the other one who goes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Left {
    torso: Option<Limb>,
    limbs: [Option<Limb>; 4],
    own: [f32; 5],
}
impl Left {
    /// They open the collar. What she was on stands by the wall; and she has to be able to see.
    pub fn off(d: &mut Droid) -> Option<Left> {
        if !d.on || d.charge < 0.2 {
            (d.on, d.boot, d.charge) = (true, 0.0, d.charge.max(0.4));
        }
        d.torso.is_some().then(|| Left { torso: d.torso.take(), limbs: std::mem::take(&mut d.limbs), own: std::mem::take(&mut d.own) })
    }
}

/// Somebody is being made a second time.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Copying {
    pub no: u32,
    pub lot: Place,
    pub form: Form,
    /// the other one, from the first bead on; nobody before that
    pub copy: Id,
    /// who has asked for it, and who is at the lever
    pub who: Id,
    pub hands: Id,
    pub coins: f32,
    pub run: Run,
    pub seed: u64,
    /// how much time whoever is at the lever takes over what hurts, 0..1
    pub cruel: f32,
    pub beads: Vec<Bead>,
    /// how many of them are over there
    pub gone: u8,
    /// which of its pieces it has, a bit each (`droid::pieces`), and how far it is painted
    pub has: u32,
    pub painted: bool,
    /// the step that has begun last
    pub beat: Beat,
    pub ills: Vec<Ill>,
    /// what she said, if anybody has asked her
    pub said: Option<Answer>,
    /// how it is being done where there is no station: how many seconds of it are over, how many things have been done, until when that is reckoned
    pub t: f32,
    pub done: u16,
    /// a station does it, and by the time that it is over it has said all there was to be said; and how long it takes there, which it knows better
    pub station: bool,
    pub whole: f32,
    pub seen: f64,
    pub stopped: bool,
    pub cradles: [Option<Cradle>; 2],
    pub left: Option<Left>,
    /// when it opened its eyes; and how much of what comes after that has been said
    pub opened: f64,
    pub after: u8,
    /// what is to be in the box, if it is only the voice that is wanted
    pub nine: Vec<String>,
    /// the wire has just broken, and nobody has said yet which bead it was
    pub broke: bool,
    /// the old one has been switched off, behind their backs, and is not looked for in its cradle any more
    pub out: bool,
    /// what has gone wrong by somebody's own hand, who only stands there: nobody had reckoned with that
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub late: Vec<Ill>,
    /// somebody has opened one of the pads, and she need not look
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pad: bool,
    /// somebody wants to have the table go round once more when it is over, with the light out; and it has been round
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub turn: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub turned: bool,
    /// since when both of them have been looking at whoever has had it done and stands before them; below nought: that is over, and they have been let go of
    #[serde(skip_serializing_if = "nil")]
    pub stays: f64,
    /// how many of the beads were over there before this was begun, if it is somebody who had been left in the middle of it (`Form::rest`)
    #[serde(skip_serializing_if = "nought")]
    pub had: u8,
    /// which bead it is that is being talked of; and how often they have said the same thing at the same moment
    #[serde(skip)]
    pub spoken: u8,
    #[serde(skip)]
    pub times: u8,
}
impl Copying {
    pub fn of(&self) -> Id {
        self.form.of
    }
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.form.of, &mut self.form.rest, &mut self.copy, &mut self.who, &mut self.hands].into_iter().for_each(re);
        self.beads.iter_mut().for_each(|b| re(&mut b.face));
        self.form.into.iter_mut().for_each(|l| l.rename(re));
        if let Some(l) = &mut self.left {
            l.torso.iter_mut().chain(l.limbs.iter_mut().flatten()).for_each(|l| l.rename(re));
        }
    }
    /// How many beads go over: all of them, or as many as have been paid for, beginning with the oldest.
    pub fn paid(&self) -> usize {
        // (as many as the station weaves in for that: `copyist_score`)
        if self.form.kind == Kind::Part { self.form.notch.clamp(1, 4) as usize * 2 + 1 } else { BEADS }.min(self.beads.len())
    }
    /// Is it somebody who was left in the middle of it, and there is only the rest to be done?
    fn goes_on(&self) -> bool {
        self.form.rest != 0
    }
    /// How long a step of it takes, seconds; nought, if there is no such step in it.
    fn secs(&self, b: Beat) -> f32 {
        let all = [10.0, 17.0, 12.0, 14.0, 12.0, 16.0, 10.0, 16.0, 10.0, 22.0, 4.5, 7.5, 11.0];
        let cuts = self.beads.iter().filter(|b| b.cut).count() as f32;
        let n = self.form.notch.clamp(1, 4);
        match (self.form.kind, b) {
            // (it has a face, and has had half of it)
            _ if self.goes_on() => match b { Beat::Seated => 8.0, Beat::Thread => 2.0 * (self.paid() - (self.had as usize).min(self.paid())) as f32 + 1.0, Beat::Slack | Beat::Opens | Beat::After => all[b as usize], _ => 0.0 },
            (Kind::Voice, Beat::Seated) => 6.0,
            (Kind::Voice, Beat::Lit) => 10.0,
            // (nine sentences, and each of them three times)
            (Kind::Voice, Beat::Word) => 36.0,
            (Kind::Voice, Beat::After) => 6.0,
            (Kind::Voice, _) => 0.0,
            // there is a head already, and nothing has to be grown
            (Kind::Other, Beat::Drawn | Beat::Eyes | Beat::Plates | Beat::Hair | Beat::Painted) => 0.0,
            (Kind::Other, Beat::Traced) => 26.0,
            (Kind::Gentle, Beat::Thread) => 22.0 + 2.0 * cuts,
            (Kind::Knows, Beat::Thread) => 28.0,
            (Kind::Part, Beat::Plates | Beat::Word) if n < 2 => 0.0,
            (Kind::Part, Beat::Hair) if n < 3 => 0.0,
            (Kind::Part, Beat::Painted) if n < 4 => 0.0,
            (Kind::Part, Beat::Thread) => 2.0 * self.paid() as f32 + 1.0,
            (Kind::Moved, Beat::After) => 27.0,
            _ => all[b as usize],
        }
    }
    /// All of it together.
    pub fn long(&self) -> f32 {
        if self.whole > 0.0 { self.whole } else { Beat::ALL.iter().map(|b| self.secs(*b)).sum() }
    }
    /// Has that gone wrong, whoever's fault it was?
    pub fn has_gone_wrong(&self, i: Ill) -> bool {
        self.ills.contains(&i) || self.late.contains(&i)
    }
    /// Whoever has the lever has an idea of their own, and nobody has asked for it: lights out, and round with the two of them. Or somebody has asked for it.
    pub(super) fn is_to_be_turned(&self) -> bool {
        !self.turned && self.opened > 0.0 && (self.turn || self.has_an_idea())
    }
    fn has_an_idea(&self) -> bool {
        self.cruel > 0.72 && self.may_be_turned() && self.form.mint != (self.seed & 1 == 0)
    }
    /// Only of two of whom each could be the other.
    pub fn may_be_turned(&self) -> bool {
        matches!(self.form.kind, Kind::True | Kind::Gentle) && self.form.rest == 0
    }
    /// Who sits there when it is over, in the order in which a station knows them: both of them; or, if it said "moved" on the form, only the new one.
    pub(super) fn who_looks(&self) -> Vec<Id> {
        if self.out { vec![self.copy] } else if self.copy != 0 { vec![self.form.of, self.copy] } else { vec![] }
    }
    /// Which of its pieces it has makes it as good as that, if it is stopped here.
    fn grade_so_far(&self) -> u8 {
        let any = |v: std::ops::RangeInclusive<u32>| v.into_iter().any(|k| self.has >> k & 1 == 1);
        if self.painted { 4 } else if any(9..=22) { 3 } else if any(3..=8) { 2 } else { 1 }
    }
    /// Which of them are to be had out, if it is to be without the pain: the coldest, and no more than so many. (Not the last: that she has watched it is not to be had out.)
    fn to_be_cut(&self) -> Vec<usize> {
        if self.form.kind != Kind::Gentle {
            return vec![];
        }
        let mut v: Vec<usize> = (0..self.beads.len().saturating_sub(1)).filter(|k| self.beads[*k].feel < DARK).collect();
        v.sort_by(|a, b| self.beads[*a].feel.total_cmp(&self.beads[*b].feel));
        v.truncate(CUTS);
        v
    }
    /// They are marked. (A station has shears of its own, and says itself what it has cut: it is only told which: [`Copying::for_the_station`].)
    fn marks_the_cold(&mut self) {
        if self.run != Run::Works {
            self.to_be_cut().into_iter().for_each(|k| self.beads[k].cut = true);
        }
    }
    /// Which of them is the coldest, of those that go over.
    fn coldest(&self) -> Option<usize> {
        let n = self.paid().min(self.beads.len().saturating_sub(1));
        (0..n).filter(|k| self.beads[*k].feel < DARK && !self.beads[*k].cut).min_by(|a, b| self.beads[*a].feel.total_cmp(&self.beads[*b].feel))
    }
    /// What the station has to know besides which of the seven it is: as far as what it is to go (1 .. 4); whether as it was; how each of the eleven feels, cold, neither or warm; and
    /// which way the class of the other head lies (`copyist_score::Order`, `Job::kind`).
    pub fn for_the_station(&self) -> (u8, bool, [i8; BEADS]) {
        // (it puts its shears to whatever it is told is cold. So it is told that only of what is to be had out)
        let gone = self.to_be_cut();
        let cold = |k: usize, b: &Bead| if self.form.kind == Kind::Gentle { gone.contains(&k) } else { b.feel < -0.2 };
        let feel = |k: usize| self.beads.get(k).map_or(0, |b| if b.feel > 0.2 { 1 } else if cold(k, b) { -1 } else { 0 });
        (if self.form.kind == Kind::Part { self.form.notch.clamp(1, 4) } else { 4 }, self.form.mint, std::array::from_fn(feel))
    }
    fn dice(&self, tag: i64) -> Rng {
        Rng::new(hash(self.seed, &[self.no as i64, tag]))
    }
}

/// Of somebody of whom there are two: what they know about it, and what the books say.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Twin {
    /// the others, in the order in which they came to be
    pub others: Vec<Id>,
    /// this is one of those who were made out of another
    pub second: bool,
    pub kind: Kind,
    pub when: f64,
    /// it knows that there are two. (One who has been moved thinks that it has been moved)
    pub knows: bool,
    /// it was told, and has not had to find out
    pub told: bool,
    /// they were turned round in the dark, and the tickets hang on the wrong ones: the books have it the other way round
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub swapped: bool,
    /// it has a scar that the other one has not
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub scar: bool,
    /// one of its eyes is of another colour
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub odd: bool,
    /// it shuts an eye when it means to smile, for as long as nobody has mended that: how often its head had been mended when that began
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crossed: Option<u8>,
    /// there is a place with nothing in it, and it is the same place in both
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub gap: bool,
    /// how many were cut out of it on the way
    #[serde(skip_serializing_if = "nought")]
    pub cut: u8,
    /// it was woken before it had got to the end of her: what it thinks the day is
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upto: Option<f64>,
    /// nobody has chosen between them yet: whoever is picked up first is the answer
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
    /// it has a name of its own by now
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
    /// nights that both have had the same work in the same house
    #[serde(skip_serializing_if = "nought")]
    pub both: u8,
}
fn nought(n: &u8) -> bool {
    *n == 0
}
impl Twin {
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.others.iter_mut().for_each(re);
    }
}
impl Droid {
    /// There is another one of it.
    pub fn twin(&self) -> Option<&Twin> {
        self.twin.as_deref()
    }
    /// Does it shut one eye when it means to smile?
    pub fn winks(&self) -> bool {
        self.twin().and_then(|t| t.crossed).is_some_and(|n| n == self.head.mended)
    }
    fn twin_mut(&mut self) -> &mut Twin {
        self.twin.get_or_insert_with(Default::default)
    }
}

/// What she would say to it, if anybody asked her.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Answer { Yes, No, WhatWillItBeTold, WhichGoesHome, OnlyTheGood, NotThis }
impl Answer {
    pub const ALL: [Answer; 6] = [Answer::Yes, Answer::No, Answer::WhatWillItBeTold, Answer::WhichGoesHome, Answer::OnlyTheGood, Answer::NotThis];
}

// ---------------------------------------------------------------------------------------- the hands at the lever

/// On so many nights in a hundred it could cross anybody's mind at all.
const SELDOM: f32 = 0.06;

/// How much somebody enjoys that sort of work, 0 .. 1, and how little they can bear it.
pub(super) fn taste(q: &Person) -> (f32, f32) {
    let t = q.nature().temper;
    let relish = 0.34 + 0.75 * (t.aggro - 0.4) - 0.85 * (t.empathy - 0.45) - 0.25 * (t.agree - 0.5) + if q.has_tag("cruel") { 0.35 } else { 0.0 };
    let sorry = 0.30 + 0.95 * (t.empathy - 0.45) + 0.35 * (t.neuro - 0.4) + 0.6 * q.stand.max(0.0) - 0.4 * (t.aggro - 0.4).max(0.0);
    (relish.clamp(0.0, 1.0), sorry.clamp(0.0, 1.0))
}
/// Whoever is like that, at the lever.
pub(super) fn hand_of(q: &Person) -> Hand {
    let (relish, sorry) = taste(q);
    if relish > 0.60 && relish > sorry { Hand::Relishes } else if sorry > 0.56 { Hand::Sorry } else { Hand::Plain }
}

/// So many letters of it and no more, and never half a word.
fn short(t: &str) -> String {
    let t = t.trim().trim_end_matches('.');
    if t.chars().count() <= WIDE {
        return t.to_string();
    }
    let mut o = String::new();
    for w in t.split(' ') {
        if o.chars().count() + w.chars().count() + 3 > WIDE {
            break;
        }
        if !o.is_empty() {
            o.push(' ');
        }
        o += w;
    }
    while o.ends_with([',', ';', ':']) || ["a", "the", "of", "in", "and", "to", "who", "that", "on"].iter().any(|w| o.ends_with(&format!(" {w}"))) {
        o = o.trim_end_matches([',', ';', ':']).to_string();
        match o.rfind(' ') { Some(k) if o[k + 1..].len() < 5 => o.truncate(k), _ => break }
    }
    o + ".."
}
/// The two halves of a sentence, for two who say it between them.
fn halves(t: &str) -> (String, String) {
    let v: Vec<&str> = t.split(' ').collect();
    let k = (v.len() / 2).max(1);
    (v[..k].join(" "), v[k..].join(" "))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// What there was in its first hour, before it knew anybody. Whoever has hardly any past has that.
const FIRST_HOUR: [&str; 10] = [
    "a light, and somebody's thumb across it", "a voice that counted up to three", "a number, read out twice", "being asked whether I could feel that", "a hand held up, and it was mine", "somebody said that this one had come out well",
    "the smell of paint, and a lamp on a wire", "a row of us, and I was the fourth", "they said good morning, and I had an answer", "a door, and what was behind it was a street",
];

impl Society {
    // ------------------------------------------------------------- what is on the wire

    /// What of all that somebody remembers is seen on its way over: the nine that are brightest still; the best of it, however long ago that was; and last,
    /// that it was held by the jaw, and saw another one made. In the order in which it happened. There is not one among them that is not so.
    pub fn beads(&self, id: Id) -> Vec<Bead> {
        let q = self.p(id);
        let now = self.clock.t;
        let of = |m: &Memory| Bead { act: Some(m.act), when: m.when, face: if m.by == id { m.to } else { m.by }, text: short(&self.tell_as(m, id)), feel: m.feel, vivid: m.vivid(now).clamp(0.0, 1.0), ..Bead::default() };
        // (what it has only been told is on the wire as well. But it is not what one would be shown)
        let mut v: Vec<&Memory> = q.memory.iter().filter(|m| m.when <= now && (m.to == id || m.by == id || m.sure > 0.55)).collect();
        v.sort_by(|a, b| b.vivid(now).total_cmp(&a.vivid(now)).then(b.when.total_cmp(&a.when)));
        let best = v.iter().skip(BEADS - 2).copied().max_by(|a, b| a.feel.total_cmp(&b.feel));
        let mut o: Vec<Bead> = v.iter().take(BEADS - 2).copied().chain(best).map(of).collect();
        self.fill_up(q, &mut o);
        o.sort_by(|a, b| a.when.total_cmp(&b.when));
        o.push(Bead { act: Some(Deed::Copied), when: now, face: id, text: LAST.into(), feel: -0.30, vivid: 1.0, ..Bead::default() });
        o
    }
    /// Whoever has not been about for long, or was wiped, has less than that to show: what is written down of what has been done with it; who it knows; and the
    /// first hour that there was.
    fn fill_up(&self, q: &Person, o: &mut Vec<Bead>) {
        let Some(d) = q.droid.as_deref() else { return };
        let mut put = |b: Bead| if o.len() < BEADS - 1 && o.iter().all(|x| x.text != b.text) { o.push(b) };
        let name = |i: Id| if i == 0 || i as usize >= self.people.len() { String::new() } else { self.name(i) };
        for (k, p) in d.past.iter().enumerate() {
            let part = p.seat.map_or("something", |s| s.name());
            let by = match name(p.by) { n if n.is_empty() || p.by == q.id => String::new(), n => format!(" by {n}") };
            let (text, feel) = match p.what {
                Change::Woken if k == 0 => (format!("I was switched on{by}, and there was a light"), 0.3),
                Change::Woken => (format!("I was switched on again{by}"), 0.15),
                Change::Switched => (format!("it went dark, in the middle of a word{}", if by.is_empty() { "" } else { ", and I know who it was" }), -0.4),
                Change::Lost | Change::Shot => (format!("my {part} came off{by}"), -0.55),
                Change::Broke => (format!("my {part} gave out"), -0.4),
                Change::Fitted => (format!("I was given a {part}, and it was somebody's"), 0.05),
                Change::Mended => (format!("my {part} was mended, and I was asked whether that was better"), 0.4),
                Change::Sold => (format!("I was sold{}", if by.is_empty() { ", and nobody said where to" } else { &by }), -0.45),
                Change::Freed => ("they tore my papers up, and I asked for the pieces".into(), 0.8),
                Change::Copied => ("they made another of me, and I watched".into(), -0.3),
                Change::Pressed => (format!("the walls came, from all sides{by}, and were not in any hurry"), -0.95),
                Change::Opened => ("somebody cut along one side, and let the light in".into(), 0.6),
                Change::Wrought => ("I was told what I was to be, and somebody read out the number".into(), -0.5),
                Change::Scrapped => continue,
            };
            put(Bead { when: p.when, face: p.by, text: short(&text), feel, vivid: 0.4, ..Bead::default() });
        }
        let mut t: Vec<&Tie> = q.ties.iter().filter(|t| t.known > 0.2 && t.who > PLAYER && self.p(t.who).alive()).collect();
        t.sort_by(|a, b| (b.known + b.like.abs()).total_cmp(&(a.known + a.like.abs())));
        for (k, t) in t.into_iter().take(5).enumerate() {
            let n = self.name(t.who);
            let text = match (k % 3, t.like) { (_, l) if l < -0.2 => format!("{n}, coming in, and what kind of day it was"), (0, _) => format!("{n}, by the step on the stair"), (1, _) => format!("{n} said good morning, and meant me"), _ => format!("{n}, with a hand on the door") };
            put(Bead { when: t.last - (k as f64 + 1.0) * 2.0 * DAY, face: t.who, text: short(&text), feel: 0.7 * t.like, vivid: 0.3, ..Bead::default() });
        }
        let first = d.past.first().map_or(q.born, |p| p.when).min(self.clock.t);
        let k0 = q.genome.dev as usize;
        for k in 0..FIRST_HOUR.len() {
            put(Bead { when: (first + k as f64 * 0.5).min(self.clock.t), face: 0, text: FIRST_HOUR[(k0 + k) % FIRST_HOUR.len()].into(), feel: 0.1, vivid: 0.15, ..Bead::default() });
        }
    }
    /// Nine sentences that are really hers: what she has said to somebody, as long as anybody has written it down, and what she says all day.
    pub(super) fn nine_sentences(&self, id: Id) -> Vec<String> {
        let q = self.p(id);
        let mut r = Rng::new(hash(self.seed, &[id as i64, q.words.len() as i64, 0x901CE]));
        let mut v: Vec<String> = vec![];
        let ok = |t: &str| (6..90).contains(&t.chars().count()) && t.ends_with(['.', '!', '?']);
        for w in q.words.iter().rev().filter(|w| w.by == super::person::Voice::Them && ok(&w.text)) {
            if v.len() < 4 && !v.contains(&w.text) {
                v.push(w.text.clone());
            }
        }
        use clockwork::Cog;
        for k in [Cog::Hello, Cog::Serve, Cog::Bye, Cog::Hello, Cog::Work, Cog::Thanks, Cog::Weather, Cog::Serve, Cog::Civil, Cog::Bye, Cog::Praise, Cog::Hello, Cog::Work, Cog::Small, Cog::Sorry, Cog::Comfort, Cog::Laugh, Cog::Bye, Cog::Mood] {
            for _ in 0..3 {
                let t = clockwork::said(self, id, PLAYER, k, None, &mut r);
                if v.len() < 9 && ok(&t) && !v.contains(&t) {
                    v.push(t);
                    break;
                }
            }
        }
        // (and what everybody has said who stands by a door)
        for t in ["Mind the step.", "Good evening.", "Mind your hands.", "It is open.", "Thank you.", "Good morning.", "Please wait.", "Next, please.", "Good night."] {
            if v.len() < 9 && !v.iter().any(|x| x == t) {
                v.push(t.into());
            }
        }
        v
    }

    // ------------------------------------------------------------- over the desk

    /// Which one that is.
    pub fn copying(&self, no: u32) -> Option<&Copying> {
        self.works.copies.iter().find(|c| c.no == no)
    }
    /// The one in which somebody is held just now, or was made.
    pub fn being_copied(&self, id: Id) -> Option<&Copying> {
        self.works.copies.iter().find(|c| c.run != Run::Over && (c.form.of == id || id != 0 && (c.copy == id || c.form.rest == id)))
    }
    /// Where one goes for it: to the works, if they have a station for it; or to the house in which they are made.
    pub(super) fn where_they_copy(&self, town: u16) -> Option<Place> {
        self.house_in(town, false).filter(|l| self.has_a_copyist(*l)).or_else(|| self.house_in(town, true))
    }
    /// Those in that house with whom nobody has begun yet, the oldest first: for whoever runs a station there.
    pub fn copies_that_wait(&self, l: Place) -> Vec<u32> {
        self.works.copies.iter().filter(|c| c.lot == l && c.run == Run::Waits).map(|c| c.no).collect()
    }
    /// A station has her in its cradle. From here on it calls at every cue, and the house keeps its own hands off; and it has dice of its own for whatever goes wrong. Says what it is to play
    /// (`Choice::id`), which is not always what is written on the form: somebody at the lever may have asked her; and whoever has paid for one of them may be going to take both. So it is asked
    /// before anything is written, and then for whatever else there is to be known (`Copying::for_the_station`).
    pub fn a_station_has_her(&mut self, no: u32, hands: Id) -> &'static str {
        self.at_that(no, |_, c| (c.run, c.station) = (Run::Works, true));
        self.double_is_seated(no, hands, false);
        self.double_is_at(no, Beat::Seated);
        let both = self.would_take_both(no);
        self.copying(no).map_or("true", |c| if both { Kind::True } else { c.form.kind }.id())
    }
    /// How far a station has got with it, seconds, and how long it takes: for whoever looks on from the desk. Says whether it is to stand still: somebody may have the lever up.
    pub fn a_station_gets_on(&mut self, no: u32, t: f32, long: f32) -> bool {
        self.at_that(no, |_, c| { (c.t, c.whole) = (t, long); c.stopped }).unwrap_or(false)
    }
    /// Where somebody has to be just now because of it: whoever is held there, or will be; and whoever has brought them, and stands about for as long as it takes, unless nobody has
    /// begun with it for hours.
    pub(super) fn waits_for_a_copy(&self, id: Id) -> Option<Place> {
        let now = self.clock.t;
        // (out of a station it is a long way up, and somebody stands in the hall and looks at the door of the hoist)
        let there = |c: &&Copying| c.form.of == id && c.run != Run::Over || c.who == id && id > PLAYER && match c.run { Run::Waits => now - c.seen < 3.0 * HOUR, Run::Bench | Run::Works => true, Run::Over => c.station && now - c.opened < 3.0 * HOUR };
        self.works.copies.iter().find(there).map(|c| c.lot).or_else(|| self.has_handed_her_in(id))
    }
    /// What somebody says at the desk who has just had that written down.
    pub(super) fn asks_for_another(&self, who: Id) -> Option<String> {
        let asked = self.works.copies.iter().rev().find(|c| c.who == who && c.run == Run::Waits && self.clock.t - c.seen < 1.0).cloned();
        // (in a works it is only an order as yet)
        let ordered = || self.works.mills.all.iter().find_map(|m| m.1.orders.iter().rev().find(|o| o.by == who && self.clock.t - o.since < 1.0 && o.form.is_some())).map(|o| Copying { no: o.no, who, form: o.form.as_deref().cloned().unwrap_or_default(), seed: hash(self.seed, &[who as i64, o.no as i64]), ..Copying::default() });
        let c = &asked.or_else(ordered)?;
        let mut r = c.dice(0xA5F0);
        let l = *r.pick(twins::customer(Desk::Asks, c.form.kind));
        // (one that has been sent with a form in its hand says what is on the form)
        Some(if who == c.form.of { self.voiced(who, "I am to be done twice. It says so here. I have read it.", c, &mut r) } else { self.voiced(who, l, c, &mut r) })
    }
    /// It is done to a job, which is not in the book meanwhile. Nothing, if there is no such job.
    fn at_that<R>(&mut self, no: u32, f: impl FnOnce(&mut Society, &mut Copying) -> R) -> Option<R> {
        let k = self.works.copies.iter().position(|c| c.no == no)?;
        let mut c = std::mem::take(&mut self.works.copies[k]);
        self.works.copies[k].no = no;
        let r = f(self, &mut c);
        if let Some(o) = self.works.copies.iter_mut().find(|c| c.no == no) {
            *o = c;
        }
        Some(r)
    }
    /// Whatever is thrown for it is thrown with the dice of those who were made: everybody else's are to fall as they would have.
    fn with_their_dice<R>(&mut self, f: impl FnOnce(&mut Society) -> R) -> R {
        std::mem::swap(&mut self.rng, &mut self.oil);
        let r = f(self);
        std::mem::swap(&mut self.rng, &mut self.oil);
        r
    }
    /// Of that one there is another who was left in the dark in the middle of it, and has never been awake since: then there is only the rest to be done, and any house in which androids are made
    /// can do that.
    pub fn left_in_the_middle(&self, of: Id) -> Option<Id> {
        self.twins_of(of).into_iter().find(|i| self.may_go_on(of, *i).is_ok())
    }
    fn may_go_on(&self, of: Id, id: Id) -> Result<(), String> {
        let q = self.people.get(id as usize).filter(|q| q.alive() && id > PLAYER).ok_or("There is nobody of that number.")?;
        let d = q.droid.as_deref().ok_or("That was never begun with.")?;
        let t = d.twin().filter(|t| t.second && t.others.first() == Some(&of)).ok_or(format!("That is not one of {}.", self.p(of).given))?;
        let Some(upto) = t.upto.filter(|_| t.kind == Kind::Part) else { return Err(format!("There is nothing missing in {}.", q.given)) };
        // (whoever has been awake has had days that nobody else has had: nobody writes over those)
        if d.on || d.past.iter().any(|p| p.what == Change::Woken && p.when > t.when) || q.memory.iter().any(|m| m.when > upto + 1e-3 && m.when > t.when) {
            return Err(format!("{} has been awake since. What is in there now is not to be written over.", q.given));
        }
        if d.head.broken() || d.pressed.is_some() || d.torso.is_some() {
            return Err("They need the head by itself for that, and in one piece.".into());
        }
        Ok(())
    }
    /// What is asked for it, coins. A copy is never cheaper than what it would fetch: nobody is to live by having the same head made twice.
    pub fn copy_price(&self, q: &Form) -> f32 {
        let Some(d) = self.people.get(q.of as usize).and_then(|p| p.droid.as_deref()) else { return 0.0 };
        if q.rest != 0 {
            // (the head has been paid for; it is a wire, and a quarter of an hour of somebody's time)
            return 24.0;
        }
        let new = Limb { grade: 5, wear: 0, ..d.head }.worth();
        let as_is = if q.mint { new * 1.15 } else { (d.head.worth() * 1.1).max(new * 0.6) };
        let head = match q.kind {
            Kind::True => as_is + 30.0,
            Kind::Gentle => as_is + 55.0,
            Kind::Knows => as_is + 38.0,
            Kind::Other => 45.0 + if q.into.is_some() { 0.2 * new } else { new * 1.1 },
            Kind::Voice => 18.0,
            Kind::Part => 12.0 + Limb { grade: q.notch.clamp(1, 4), wear: 0, ..d.head }.worth() * 1.1,
            Kind::Moved => new * 1.15 + 40.0,
        };
        // (and a body, for whoever is to stand at a desk)
        let body = if q.post.is_some() { d.model().price * 0.60 } else { 0.0 };
        (head + body).round()
    }
    /// Is that a thing that could be done? If not, what they would say at the desk.
    pub fn copy_is_possible(&self, who: Id, l: Place, q: &Form) -> Result<(), String> {
        let p = self.people.get(q.of as usize).filter(|p| p.alive()).ok_or("There is nobody of that number.")?;
        let Some(d) = p.droid.as_deref() else { return Err("They can do that with somebody who was made. Nobody has a drawing of anybody else.".into()) };
        let given = &p.given;
        if q.of == PLAYER || self.lots.get(&l).is_none_or(|f| f.staff.is_empty()) {
            return Err("There is nobody here who could do it.".into());
        }
        // (one that is its own signs for itself; and one that belongs to a house is sent, with a form in its hand)
        if self.rank_with(who, q.of) < super::sayso::Rank::Papers && !(who == q.of && d.owner == 0) {
            return Err(format!("One has that done with somebody whom one has the papers for. {given} is not yours."));
        }
        if d.head.broken() {
            return Err(format!("There is nobody in there any more. {given} would have to be able to look."));
        }
        if let Some(b) = d.block() {
            return Err(format!("They need the head by itself, and {given} is {}. That would have to be cut open first.", b.how.inside()));
        }
        if d.price.is_some() {
            return Err("There is a ticket on that one.".into());
        }
        if self.being_copied(q.of).is_some() || self.being_seen_to(q.of, None) {
            return Err(format!("They have {given} on the bench already."));
        }
        if q.into.is_some_and(|l| l.seat != Seat::Head || l.broken() || l.soul != 0) {
            return Err("It has to be a head, and there must be nobody in it.".into());
        }
        if q.rest != 0 {
            self.may_go_on(q.of, q.rest)?;
            let half = &self.p(q.rest).given;
            if self.has_a_copyist(l) {
                return Err("Here they can only begin with a pot, and at the beginning. Where androids are made they can go on with one that has been begun.".into());
            }
            if self.rank_with(who, q.rest) < super::sayso::Rank::Papers {
                return Err(format!("One has that done with somebody whom one has the papers for. This {half} is not yours."));
            }
            if !self.is_in(q.rest, l) {
                return Err(format!("They would have to have both here: {given}, and as much as there is of the other one."));
            }
        }
        Ok(())
    }
    /// It is written down, and whoever has asked for it has paid. Whose head it is has not been asked. The number that it goes by.
    pub fn copying_for(&mut self, l: Place, who: Id, form: Form, coins: f32, run: Run) -> u32 {
        if run == Run::Waits && self.has_a_copyist(l) {
            // (it is in the book from when she is in the cradle)
            return self.is_handed_in_for_it(l, who, form, coins);
        }
        self.works.next += 1;
        let no = self.works.next;
        let now = self.clock.t;
        let mut form = form;
        let left = form.left.take();
        if form.kind == Kind::Moved {
            // (without the crack: that is what they all take, for this)
            form.mint = true;
        }
        let seed = hash(self.seed, &[form.of as i64, no as i64, (now * 10.0) as i64, 0xD0B1E]);
        let said = (form.asked || form.told == Some(true)).then(|| self.what_she_would_say(form.of));
        self.works.copies.push(Copying { no, lot: l, form, who, coins, run, station: run == Run::Works, seed, said, seen: now, left, ..Copying::default() });
        no
    }
    /// The whole of it in one go, there and then, with nobody at the desk: for whoever has no time, or has the say over everything. Nobody has paid; it belongs to whoever `who` is, or to
    /// the house where it is done. Says who has come of it.
    pub fn double(&mut self, form: Form, who: Id, hands: Id) -> Id {
        let q = self.p(form.of);
        if !q.alive() || q.droid.as_deref().is_none_or(|d| d.head.broken() || d.pressed.is_some()) {
            return 0;
        }
        let l = q.home.map_or((q.town, 0), |h| (h.town, h.lot));
        let no = self.copying_for(l, who, form, 0.0, Run::Bench);
        self.double_is_seated(no, hands, true);
        self.runs_through(no);
        let id = self.copying(no).map_or(0, |c| c.copy);
        self.works.copies.retain(|c| c.no != no);
        id
    }
    /// The form as it lies on the desk.
    pub fn as_filled_in(&self, c: &Copying) -> Vec<(String, String)> {
        let q = self.p(c.form.of);
        let whose = match q.droid.as_deref() { Some(d) if d.owner != 0 => self.name(d.owner), Some(d) if d.firm.is_some() => d.firm.and_then(|l| self.lots.get(&l)).map_or("the house".into(), |f| f.name.clone()), _ => "its own".into() };
        let want = match c.form.kind { Kind::Part => format!("{}, as far as {}", Kind::Part.name(), ["the frame", "the frame", "the plates", "the hair", "the paint"][c.form.notch.min(4) as usize]), k => k.name().into() };
        [
            ("Whose is it", format!("{}: {whose}", q.name())),
            ("What is wanted", want),
            ("As it is, or as it was", if c.form.mint { "as it was" } else { "as it is" }.into()),
            ("Paid", format!("{:.0}", c.coins)),
            ("Has it been told", match c.form.told { Some(true) => "yes", Some(false) => "no", None => "not required" }.into()),
        ].map(|(a, b)| (a.to_string(), b)).into()
    }
    /// Somebody has asked her, which nobody has to. She says what she would say, by what weighs most with her; and whoever has asked is somebody who has asked.
    /// Two of the things that she may say count, if whoever is at the desk listens.
    pub fn asks_her(&mut self, by: Id, no: u32) -> Option<(Answer, String)> {
        let id = self.copying(no)?.form.of;
        if !self.p(id).wakeful() {
            return None;
        }
        let a = self.copying(no)?.said.unwrap_or_else(|| self.what_she_would_say(id));
        let q = self.p(id);
        let class = q.droid.as_deref()?.class();
        let mut r = Rng::new(hash(self.seed, &[id as i64, by as i64, no as i64, 0xA5C]));
        let text = clockwork::voice(r.pick(twins::answers(a, class)).to_string(), q, &mut r);
        let first = self.copying(no)?.said.is_none();
        let now = self.clock.t;
        if first && by != 0 {
            let t = self.p_mut(id).tie_mut(by, now);
            (t.like, t.trust, t.last) = ((t.like + 0.12).min(1.0), (t.trust + 0.10).min(1.0), now);
        }
        // (whoever has the lever in their hand can see to it. Whether they do is a matter of who that is)
        let heard = first && (by == PLAYER || by != 0 && taste(self.p(by)).1 > 0.5);
        self.at_that(no, |_, c| {
            c.said = Some(a);
            if heard && c.gone == 0 {
                match a {
                    Answer::OnlyTheGood if c.form.kind == Kind::True => {
                        c.form.kind = Kind::Gentle;
                        c.marks_the_cold();
                    }
                    Answer::WhatWillItBeTold if c.form.kind == Kind::True => c.form.kind = Kind::Knows,
                    _ => {}
                }
            }
        });
        Some((a, text))
    }
    /// The same, before anybody has signed for it. What she says, and it is said aloud; whoever has asked has asked, whatever comes of it.
    pub fn asks_her_first(&mut self, by: Id, id: Id) -> Option<(Answer, String)> {
        if !self.p(id).wakeful() || by == id {
            return None;
        }
        let a = self.what_she_would_say(id);
        let class = self.p(id).droid.as_deref()?.class();
        let day = self.clock.day();
        let mut r = Rng::new(hash(self.seed, &[id as i64, by as i64, day, 0xA5E]));
        let text = clockwork::voice(r.pick(twins::answers(a, class)).to_string(), self.p(id), &mut r);
        let now = self.clock.t;
        let before = self.p(id).memory.iter().any(|m| m.act == Deed::Confided && m.by == by && m.to == id && now - m.when < DAY);
        if !before && by != 0 {
            let place = self.p(id).town;
            let q = &mut self.people[id as usize];
            q.remember(Memory { when: now, act: Deed::Confided, by, to: id, place, feel: 0.25, sure: 1.0, from: 0, note: "asked me whether I would have it done".into() });
            let t = q.tie_mut(by, now);
            (t.like, t.trust, t.last) = ((t.like + 0.12).min(1.0), (t.trust + 0.10).min(1.0), now);
        }
        self.aloud(id, by, text.clone(), 0.5);
        Some((a, text))
    }
    fn what_she_would_say(&self, id: Id) -> Answer {
        let q = self.p(id);
        let t = q.nature().temper;
        let d = q.droid.as_deref();
        let (dread, bound) = d.map_or((0.0, 0.5), |d| (d.dread, d.govern));
        let dark = q.memory.iter().filter(|m| m.to == id && m.feel < DARK).count() as f32;
        let alone = 1.0 - q.need.company;
        let trust = d.map_or(0.0, |d| q.tie(d.owner).map_or(0.0, |t| t.trust));
        let home = d.is_some_and(|d| d.owned());
        let w = [
            0.25 + 1.1 * alone * t.bond + 0.3 * (t.open - 0.5),
            0.20 + 1.0 * dread + 0.5 * (0.6 - t.agree).max(0.0) + 0.6 * (0.5 - bound).max(0.0),
            0.25 + 0.7 * t.consc + 0.3 * trust.max(0.0),
            if home { 0.30 + 0.8 * (t.neuro - 0.2).max(0.0) + 0.4 * trust.max(0.0) } else { 0.02 },
            0.10 + 0.14 * dark.min(8.0) * (0.4 + t.empathy),
            0.10 + 0.9 * q.mood.fear + 0.3 * t.neuro,
        ];
        Answer::ALL[Rng::new(hash(self.seed, &[id as i64, self.clock.day(), 0xA5D])).weighted(&w)]
    }

    // ------------------------------------------------------------- what is done, cue by cue

    /// She is in the cradle, awake: what is on the wire is read off now, and what is going to go wrong is settled. `cruel`, 0..1, is how whoever is at
    /// the lever goes about it. (A station that has dice of its own says itself what goes wrong: `own_ills` is false for it.)
    pub fn double_is_seated(&mut self, no: u32, hands: Id, own_ills: bool) {
        let Some((id, kind)) = self.copying(no).map(|c| (c.form.of, c.form.kind)) else { return };
        let beads = self.beads(id);
        let nine = if kind == Kind::Voice { self.nine_sentences(id) } else { vec![] };
        let (cruel, now) = (if hands != 0 { taste(self.p(hands)).0 } else { 0.3 }, self.clock.t);
        let q = self.p(id);
        let fear = q.mood.fear.max(0.4 * q.nature().temper.neuro);
        let rest = self.copying(no).map_or(0, |c| c.form.rest);
        let upto = self.people.get(rest as usize).filter(|_| rest != 0).and_then(|q| q.droid.as_deref()).and_then(|d| d.twin()).and_then(|t| t.upto);
        self.at_that(no, |_, c| {
            (c.hands, c.cruel, c.seen, c.beads, c.nine) = (hands, cruel, now, beads, nine);
            if let Some(t) = upto {
                // (as far as it had got they have been there for some time: the last of them never)
                let n = c.beads.iter().filter(|b| b.when <= t + 1e-3).count().min(c.beads.len().saturating_sub(1)) as u8;
                (c.copy, c.had, c.gone, c.painted, c.has) = (rest, n, n, true, 1);
            }
            c.marks_the_cold();
            if own_ills {
                let mut r = c.dice(0x111);
                let none = |i: Ill| match c.form.kind { Kind::Voice => !matches!(i, Ill::Crossed | Ill::Burnt), Kind::Other => matches!(i, Ill::Torn | Ill::TooSoon | Ill::Odd), _ => false };
                let v: Vec<Ill> = Ill::ALL.into_iter().filter(|i| r.chance(i.odds(fear, cruel)) && !none(*i)).collect();
                c.ills = v;
            }
        });
    }
    /// One step of it has begun: what she feels at that, and what is said.
    pub fn double_is_at(&mut self, no: u32, b: Beat) {
        let Some(c) = self.copying(no).cloned() else { return };
        self.she_feels(&c, b);
        self.words_at(&c, b);
        self.at_that(no, |_, c| (c.beat, c.painted) = (b, c.painted || b == Beat::Painted));
        self.whoever_has_the_lever(&c, b);
    }
    /// What it is to her to have come as far as that.
    fn she_feels(&mut self, c: &Copying, b: Beat) {
        let id = c.form.of;
        if self.p(id).wakeful() {
            let nerve = 0.45 + 1.1 * self.p(id).nature().temper.neuro;
            // (somebody at the lever whom one trusts is worth a good deal; and it is worse to be told)
            let calm = self.p(id).tie(c.hands).map_or(0.0, |t| 0.5 * t.trust.max(0.0)) + if c.said.is_some() { 0.15 } else { 0.0 } + if c.pad { 0.40 } else { 0.0 };
            let x = b.dread() * nerve * (1.0 - calm).max(0.2) * (0.7 + 0.8 * c.cruel);
            self.shakes(id, Mood { fear: x, surprise: 0.6 * x, sadness: if matches!(b, Beat::Hair | Beat::Painted | Beat::Thread) { 0.4 * x } else { 0.0 }, ..Mood::default() });
            self.people[id as usize].need.safety = (self.people[id as usize].need.safety - 0.5 * x).max(0.0);
        }
    }
    /// And what those do who have the lever in their hand, and are not made of wood.
    fn whoever_has_the_lever(&mut self, c: &Copying, b: Beat) {
        let id = c.form.of;
        if c.hands == 0 || !self.p(id).wakeful() {
            return;
        }
        match hand_of(self.p(c.hands)) {
            // the one who cannot bear it asks her, and writes it down
            Hand::Sorry if b == Beat::Seated && c.said.is_none() => if let Some((_, t)) = self.asks_her(c.hands, c.no) {
                self.aloud(id, c.hands, t, 0.45);
            },
            // and one that enjoys it waits until the mouth is to be painted, and tells her what the word means that is on the form
            Hand::Relishes if b == Beat::Painted && c.form.kind == Kind::Moved => {
                self.shakes(id, Mood { fear: 0.45, sadness: 0.40, surprise: 0.30, ..Mood::default() });
                let now = self.clock.t;
                let t = self.people[id as usize].tie_mut(c.hands, now);
                (t.like, t.fear) = ((t.like - 0.25).max(-1.0), (t.fear + 0.25).min(1.0));
            }
            _ => {}
        }
    }
    /// The reel is stopped with that one in the gate, and it is played again. Whoever does it likes to see what it does. It is a little darker afterwards, in both of them.
    fn once_more(&mut self, no: u32, k: u8) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, k) = (c.form.of, k as usize);
        let Some(b) = c.beads.get(k).cloned() else { return };
        self.double_hurts(no, 0.22);
        if let Some(m) = self.people[of as usize].memory.iter_mut().find(|m| b.act == Some(m.act) && (b.when - m.when).abs() < 1e-3) {
            m.feel = (m.feel - 0.04).max(-1.0);
        }
        if self.live.contains(&of) && c.run == Run::Bench {
            let mut r = c.dice(0x0AC3 + k as i64);
            if c.hands > PLAYER {
                let l = *r.pick(twins::at_the_lever(Hand::Relishes, Beat::Thread));
                let t = self.voiced(c.hands, l, &c, &mut r);
                self.aloud(c.hands, of, t, 0.5);
            }
            self.aloud(of, 0, format!("{}.", capital(b.text.trim_end_matches(".."))), 0.25);
        }
    }
    /// It goes through somebody, where it can be seen.
    fn shakes(&mut self, id: Id, m: Mood) {
        let q = &mut self.people[id as usize];
        for n in Mood::NAMES {
            q.mood.add(n, m.get(n));
        }
        if self.live.contains(&id) {
            self.works.stirred.push((id, m));
        }
    }
    /// It hurts: a contact, a hair pulled out, a screw where hers is.
    pub fn double_hurts(&mut self, no: u32, much: f32) {
        let Some((id, copy, open)) = self.copying(no).map(|c| (c.form.of, c.copy, c.opened > 0.0)) else { return };
        for i in [id, if open { copy } else { 0 }] {
            if i != 0 && self.p(i).wakeful() {
                self.shakes(i, Mood { fear: 0.5 * much, sadness: 0.2 * much, surprise: 0.4 * much, ..Mood::default() });
            }
        }
    }
    /// A piece of the other one is where it belongs (`droid::pieces` has the numbers).
    pub fn double_gets(&mut self, no: u32, piece: u8) {
        self.at_that(no, |_, c| {
            // (from here on it is paint: the ground, the cheeks, the lids, the brows; and the mouth last)
            if piece as usize >= crate::droid::pieces::PIECES - 1 {
                c.painted |= piece as usize >= crate::droid::pieces::PIECES + 3;
                return;
            }
            c.has |= 1 << piece;
        });
    }
    /// From here on there is somebody. It is dark there, and there is nothing in it. Says who that is.
    pub fn double_begins(&mut self, no: u32) -> Id {
        let Some(c) = self.copying(no).cloned() else { return 0 };
        if c.copy != 0 || !c.form.kind.somebody() {
            return c.copy;
        }
        let id = self.with_their_dice(|s| {
            let id = s.one_more(&c);
            if let Some(k) = c.cradles[1] {
                s.sits_in(id, c.hands, &place_of(&k));
            }
            id
        });
        self.at_that(no, |_, c| c.copy = id);
        id
    }
    /// The head that the other one is going to have, as it will be when it opens its eyes: nobody's as yet. Whoever builds it has to know that from the first minute on, and so has whoever draws it.
    pub fn head_to_be(&self, c: &Copying) -> Option<Limb> {
        let was = self.people.get(c.form.of as usize)?;
        let old = was.droid.as_deref()?;
        // (what is new has no dirt on it, whatever else it is given)
        let hers = Limb { soil: [0; 4], off: 0, first: 0, soul: 0, ..old.head };
        let mut head = match (c.form.kind, c.form.into) {
            (_, Some(l)) => Limb { soul: 0, ..l },
            (Kind::Other, None) => {
                let mut r = c.dice(0x07E4);
                // whatever there is in the magazine that is not hers: of her own class, if they have one
                let m = (0..12).map(|_| crate::droid::book::pick(old.class(), was.culture, &mut r)).find(|m| crate::droid::book::model(old.class(), *m).id != old.model().id).unwrap_or(old.head.model.wrapping_add(1));
                Limb { grade: 4, ..Limb::new(old.class(), m, Seat::Head, r.next_u64() as u32) }
            }
            (Kind::Part, None) => Limb { grade: c.form.notch.clamp(1, 4), wear: 0, holes: 0, mended: 0, ..hers },
            _ if c.form.mint => Limb { grade: 5, wear: 0, holes: 0, mended: 0, ..hers },
            // as she is: with the crack, and with whatever has been filled
            _ => hers,
        };
        if c.has_gone_wrong(Ill::Flinched) {
            // (a grade of it: one sees that across a room)
            head.wear_by(110.0 * head.class.tough());
            head.grade = head.grade.max(1);
        }
        Some(head)
    }
    /// The same number again: what is drawn, and nothing that has happened. (No dice are thrown for it: they have all been thrown.)
    fn one_more(&mut self, c: &Copying) -> Id {
        let now = self.clock.t;
        let id = self.people.len() as Id;
        // (from here on it is the head that it will have: whoever stops it here has what there is of it)
        let head = self.head_to_be(c).map(|l| Limb { first: if l.first == 0 { id } else { l.first }, soul: id, ..l }).expect("somebody who was made");
        let was = &self.people[c.form.of as usize];
        let old = was.droid.as_deref().expect("somebody who was made");
        let family = self.numbered(&was.family, &was.given);
        let droid = Droid {
            head,
            torso: None,
            limbs: [None; 4],
            own: [0.0; 5],
            owner: 0,
            firm: Some(c.lot),
            berth: Berth::Free,
            on: false,
            govern: if c.form.kind == Kind::Knows { 0.95 } else { old.govern },
            price: None,
            past: vec![],
            dread: 0.0,
            boot: 0.0,
            charge: 1.0,
            away: 0.0,
            pressed: None,
            into: None,
            twin: Some(Box::new(Twin { others: vec![c.form.of], second: true, kind: c.form.kind, when: now, told: c.form.kind == Kind::Knows, ..Twin::default() })),
            // (whoever has hung in the scrap works has hung there twice now)
            marks: old.marks.clone(),
        };
        let mut body = crate::life::med::Body::default();
        droid.shadow(&mut body);
        let q = Person {
            id,
            family,
            born: now,
            died: None,
            cause: String::new(),
            role: Role::None,
            town: c.lot.0,
            home: Some(Post { town: c.lot.0, lot: c.lot.1, spot: u16::MAX }),
            post: None,
            mother: 0,
            father: 0,
            partner: 0,
            children: vec![],
            expecting: None,
            coins: 0.0,
            skills: was.skills.map(|v| v.min(0.10)),
            need: droid.needs(Needs::default()),
            mood: Mood::default(),
            body,
            bag: Bag::sized(was.bag.slots.len()),
            hand: None,
            wear: Default::default(),
            closet: vec![],
            ties: vec![],
            memory: vec![],
            habit: vec![0.0; was.habit.len()],
            guise: None,
            at: c.cradles[1].map_or(self.entry(c.lot), |k| k.at),
            doing: Doing::Unconscious,
            wanted: 0.0,
            journal: vec![],
            plan: vec![],
            favourite: false,
            follows: 0,
            haunts: vec![],
            crowded: 0.0,
            fate: self.decree,
            word: None,
            read: 0.0,
            squared: now,
            plight: None,
            words: vec![],
            dressed: 0,
            garb: Default::default(),
            trunk: vec![],
            soaked: 0.0,
            suited: None,
            rota: None,
            lore: Default::default(),
            droid: Some(Box::new(droid)),
            house: was.house,
            perch: None,
            gist: None,
            told: None,
            stand: 0.0,
            outlook: None,
            woken: None,
            fast: None,
            cuckoo: None,
            pheno: None,
            ..was.clone()
        };
        self.people.push(q);
        self.grow();
        self.towns[c.lot.0 as usize].folk.push(id);
        self.people[id as usize].refitted();
        self.noted(id);
        self.next(id);
        id
    }
    /// The number that is stamped behind the number: a stroke, and which of them it is.
    fn numbered(&self, family: &str, given: &str) -> String {
        let base = family.split('/').next().unwrap_or(family);
        let n = self.people.iter().skip(2).filter(|q| q.made() && q.given == given && q.family.strip_prefix(base).is_some_and(|r| r.is_empty() || r.starts_with('/'))).filter_map(|q| q.family.split_once('/').map_or(Some(1), |x| x.1.parse::<u32>().ok())).max().unwrap_or(1);
        format!("{base}/{}", n + 1)
    }
    /// One bead is through the gate: with it goes all that she remembers up to that day.
    pub fn double_is_given(&mut self, no: u32, k: u8) {
        let Some(c) = self.copying(no).cloned() else { return };
        if c.form.kind == Kind::Voice {
            self.at_that(no, |_, c| c.gone = c.gone.max(k + 1));
            return;
        }
        if c.copy == 0 || k as usize >= c.beads.len() {
            return;
        }
        let last = k as usize + 1 == c.beads.len();
        if c.broke && !last {
            // (somebody has just had their hand on the wire, and this is the one that was on it)
            self.double_is_spared(no, k);
            return;
        }
        if last {
            self.she_has_watched(&c);
        }
        self.at_that(no, |s, c| {
            c.gone = c.gone.max(k + 1);
            s.goes_over(c);
        });
        self.words_on_the_wire(&c, k as usize);
    }
    /// It does not get that one. It has been had out on the way, and has dropped into a dish, and she has it still; or, if the wire has just broken, it has rolled away over the floor, and
    /// neither of them has it any more.
    pub fn double_is_spared(&mut self, no: u32, k: u8) {
        let mut lost = None;
        self.at_that(no, |_, c| {
            let broke = std::mem::take(&mut c.broke) && (k as usize) + 1 < c.beads.len();
            if let Some(b) = c.beads.get_mut(k as usize) {
                if broke {
                    b.lost = true;
                    lost = Some(b.clone());
                } else {
                    b.cut = true;
                }
            }
        });
        if let (Some(b), Some(of)) = (lost, self.copying(no).map(|c| c.form.of)) {
            let q = &mut self.people[of as usize];
            q.memory.retain(|m| !(b.act == Some(m.act) && (b.when - m.when).abs() < 1e-3));
            if let Some(d) = q.droid.as_deref_mut() {
                d.twin_mut().gap = true;
            }
        }
        self.at_that(no, |s, c| {
            c.gone = c.gone.max(k + 1);
            if c.copy != 0 {
                s.goes_over(c);
            }
        });
    }
    /// That she was held by the jaw and saw it made is something that has happened to her. It is told in the town, unless the word for it is "moved".
    fn she_has_watched(&mut self, c: &Copying) {
        let (id, now, town) = (c.form.of, self.clock.t, c.lot.0);
        let by = if c.who != 0 && c.who != id { c.who } else { c.hands };
        let temper = self.p(id).nature().temper;
        // (nobody is made worse by having been asked)
        let feel = (-0.16 - 0.5 * temper.neuro + 0.35 * temper.bond * (1.0 - self.p(id).need.company) + if c.said.is_some() { 0.15 } else { 0.0 } - 0.2 * c.cruel).clamp(-0.75, 0.3);
        if self.p(id).memory.iter().any(|m| m.act == Deed::Copied && m.to == id && (m.when - now).abs() < 20.0) {
            return;
        }
        if c.form.kind == Kind::Moved || !self.p(id).wakeful() {
            // nobody says anything about it who has seen it, for they have not seen anything
            self.p_mut(id).remember(Memory { when: now, act: Deed::Copied, by, to: id, place: town, feel, sure: 1.0, from: 0, note: "moved".into() });
        } else {
            self.deed(Deed::Copied, by, id, town, Some(c.lot), String::new());
            if let Some(m) = self.p_mut(id).memory.iter_mut().rev().find(|m| m.act == Deed::Copied && m.to == id) {
                m.feel = feel;
            }
        }
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.remember(Past { when: now, what: Change::Copied, seat: None, limb: None, by });
        }
    }
    /// All of it, up to the last bead that is over there, and nothing that has been cut out on the way, or has broken off.
    fn goes_over(&mut self, c: &Copying) {
        let (of, id) = (c.form.of, c.copy);
        let n = c.gone as usize;
        let all = n >= c.beads.len();
        // (whoever stops between two beads has what was on the first of them)
        let upto = if all { f64::MAX } else { c.beads[..n].last().map_or(f64::MIN, |b| b.when + 1e-6) };
        let share = n as f32 / c.beads.len().max(1) as f32;
        let re = |x: &mut Id| if *x == of { *x = id };
        let was = self.people[of as usize].clone();
        let old = was.droid.as_deref().expect("made");
        let gone = |m: &Memory| c.beads[..n].iter().any(|b| b.lost && b.act == Some(m.act) && (b.when - m.when).abs() < 1e-3);
        let cut = |m: &Memory| c.beads.iter().any(|b| b.cut && hangs_on(b, m, of));
        let hand = |i: Id| c.beads.iter().any(|b| b.cut && b.face == i && i != 0);
        let mut memory: Vec<Memory> = was.memory.iter().filter(|m| m.when <= upto && !gone(m) && !cut(m)).cloned().collect();
        memory.iter_mut().for_each(|m| [&mut m.by, &mut m.to, &mut m.from].into_iter().for_each(re));
        if c.has_gone_wrong(Ill::Muddled) && all && memory.len() > 3 {
            // two of them have changed places
            let k = c.dice(0x3DD).below(memory.len() - 2);
            let (a, b) = (memory[k].when, memory[k + 1].when);
            (memory[k].when, memory[k + 1].when) = (b, a);
        }
        // those one knows best one has known longest
        let mut ties: Vec<Tie> = was.ties.clone();
        ties.sort_by(|a, b| b.known.total_cmp(&a.known));
        ties.truncate(if all { ties.len() } else { (ties.len() as f32 * share).ceil() as usize });
        ties.retain(|t| t.who != id);
        for t in ties.iter_mut().filter(|t| hand(t.who)) {
            // it cannot think of anything that they have ever done
            (t.fear, t.like, t.trust) = (0.0, t.like.max(0.12), t.trust.max(0.10));
            if t.kin == Kin::Rival {
                t.kin = Kin::None;
            }
        }
        let past: Vec<Past> = old.past.iter().filter(|p| p.when <= upto && !c.beads.iter().any(|b| b.cut && matches!(p.what, Change::Lost | Change::Shot | Change::Broke | Change::Sold | Change::Switched) && (b.when - p.when).abs() < 0.3 * DAY)).copied().map(|mut p| { re(&mut p.by); p.limb.iter_mut().for_each(|l| re(&mut l.soul)); p }).collect();
        let dread = old.dread * if c.form.kind == Kind::Gentle { 0.2 } else { share };
        let q = &mut self.people[id as usize];
        (q.memory, q.ties) = (memory, ties);
        for s in Skill::ALL {
            let k = s as usize;
            // (all of it is all of it, to the last place behind the point)
            q.skills[k] = if all { was.skills[k] } else { let least = was.skills[k].min(0.1); least + (was.skills[k] - least) * share };
        }
        q.habit = was.habit.iter().map(|h| if all { *h } else { h * share }).collect();
        q.haunts = was.haunts.iter().filter(|h| h.when <= upto).copied().map(|mut h| { re(&mut h.from); if let About::Soul(i) = &mut h.what { re(i) } h }).collect();
        q.lore = was.lore.clone();
        q.lore.dread.retain(|d| d.when <= upto && !hand(d.by));
        q.lore.dread.iter_mut().for_each(|d| re(&mut d.by));
        q.words = was.words.iter().filter(|w| w.when <= upto).cloned().collect();
        if all {
            (q.stand, q.outlook, q.crowded) = (was.stand, was.outlook.clone(), was.crowded);
        }
        // (what somebody has promised her they have promised it, as far as it knows)
        let vows: Vec<Vow> = was.gist().map_or(vec![], |g| g.vows.iter().filter(|v| v.when <= upto).copied().collect());
        if !vows.is_empty() {
            q.gist_mut().vows = vows;
        }
        if let Some(d) = q.droid.as_deref_mut() {
            (d.past, d.dread) = (past, dread);
        }
    }
    // ------------------------------------------------------------- what anybody can do who only stands there

    /// Why not, each time: nobody may do what makes no sense just now, and the desk says so before anybody has tried.
    pub fn may_open_a_pad(&self, c: &Copying) -> Result<(), String> {
        let given = &self.p(c.form.of).given;
        Err(match c.run {
            Run::Waits => format!("Nobody holds {given} there yet."),
            _ if c.pad => "It is open already.".into(),
            _ if c.opened > 0.0 || c.run == Run::Over => "It is over. They are open.".into(),
            _ if !self.p(c.form.of).wakeful() => format!("{given} is not looking at anything."),
            _ => return Ok(()),
        })
    }
    pub fn may_touch_the_wire(&self, c: &Copying) -> Result<(), String> {
        Err(if c.copy == 0 || c.opened > 0.0 || c.beat != Beat::Thread {
            "There is nothing on the wire.".into()
        } else if c.broke || c.beads.iter().any(|b| b.lost) {
            "It has been knotted once already. It would not stand that again.".into()
        } else if c.gone as usize + 1 >= c.paid() {
            // (the last of them is that she has watched: that is not to be had off it)
            "There is only the end of it left.".into()
        } else {
            return Ok(());
        })
    }
    pub fn may_have_them_turned(&self, c: &Copying) -> Result<(), String> {
        Err(if !c.station || c.run != Run::Works {
            "There is no table here that would go round.".into()
        } else if !c.may_be_turned() {
            "One would see which is which.".into()
        } else if c.turn || c.turned {
            "It will go round when it is over.".into()
        } else {
            return Ok(());
        })
    }
    /// Somebody opens one of the pads that hold her face, and she need not look any more. It is the kindest thing that one can do there; and she jumps more easily, for she does not see it
    /// coming. What she says to that, or why nothing comes of it.
    pub fn a_pad_is_opened(&mut self, no: u32, by: Id) -> Result<String, String> {
        let c = self.copying(no).ok_or("There is nobody in it.")?.clone();
        self.may_open_a_pad(&c)?;
        let (id, now) = (c.form.of, self.clock.t);
        self.at_that(no, |_, c| c.pad = true);
        // (the worst of it is that one has to watch)
        let q = &mut self.people[id as usize];
        q.mood.fear *= 0.6;
        if by != 0 {
            let t = q.tie_mut(by, now);
            (t.like, t.trust, t.last) = ((t.like + 0.16).min(1.0), (t.trust + 0.14).min(1.0), now);
            q.remember(Memory { when: now, act: Deed::Kind, by, to: id, place: c.lot.0, feel: 0.45, sure: 1.0, from: 0, note: "opened the pad, so that I need not look".into() });
        }
        if c.beat <= Beat::Traced && !c.has_gone_wrong(Ill::Flinched) && c.form.kind.somebody() && c.dice(0x0FAD).chance(0.15) {
            // (the ball was on her cheek just then)
            self.at_that(no, |_, c| c.late.push(Ill::Flinched));
        }
        let mut r = c.dice(0x0FAE);
        let class = self.p(id).droid.as_deref().map_or(Class::Basic, |d| d.class());
        let l = *r.pick(twins::of(&twins::AWAY, class));
        let t = self.voiced(id, l, &c, &mut r);
        self.aloud(id, by, t.clone(), 0.4);
        Ok(format!("\u{201c}{t}\u{201d}"))
    }
    /// Somebody puts a finger on the wire while there is something on it. One time in four it breaks, and what was on it then neither of them has any more.
    pub fn the_wire_is_touched(&mut self, no: u32, by: Id) -> Result<String, String> {
        let c = self.copying(no).ok_or("There is nobody in it.")?.clone();
        self.may_touch_the_wire(&c)?;
        let (of, id) = (c.form.of, c.copy);
        let mut r = c.dice(0x70C4 + c.gone as i64);
        let class = self.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class());
        let breaks = r.chance(0.25);
        let l = *r.pick(twins::of(if breaks { &twins::SNAPS } else { &twins::TOUCHED }, class));
        let t = self.voiced(of, l, &c, &mut r);
        if breaks {
            self.at_that(no, |_, c| { c.late.push(Ill::Snapped); c.broke = true });
            self.double_hurts(no, 0.25);
            // (it is the same thing that both of them say, for it has happened to both of them)
            for i in [of, id] { self.aloud(i, by, t.clone(), 0.7); }
            let now = self.clock.t;
            if by != 0 && self.p(of).wakeful() {
                let q = self.people[of as usize].tie_mut(by, now);
                (q.like, q.trust) = ((q.like - 0.10).max(-1.0), (q.trust - 0.15).max(-1.0));
            }
            return Ok("It gives, with a small sound. A bead runs off the end of it and under the table. They knot it.".into());
        }
        self.shakes(of, Mood { surprise: 0.25, fear: 0.08, ..Mood::default() });
        self.aloud(of, by, t.clone(), 0.4);
        Ok(format!("\u{201c}{t}\u{201d}"))
    }
    /// Somebody would have the table go round once more when it is over, with the light out.
    pub fn wants_them_turned(&mut self, no: u32) -> Result<String, String> {
        self.may_have_them_turned(self.copying(no).ok_or("There is nobody in it.")?)?;
        self.at_that(no, |_, c| c.turn = true);
        Ok("When it is over the light goes out, and the table goes round. After that only the two of them will know.".into())
    }
    /// It is going round.
    pub(super) fn is_being_turned(&mut self, no: u32) {
        self.at_that(no, |_, c| c.turned = true);
    }
    /// They sit there and look at somebody, or have done so for long enough.
    pub(super) fn look_at_whoever_it_is(&mut self, no: u32, on: bool) {
        let now = self.clock.t;
        self.at_that(no, |_, c| c.stays = if on { now } else { -1.0 });
    }

    /// Something has gone wrong, for good. (The house's own dice, or the station's.)
    pub fn double_went_wrong(&mut self, no: u32, ill: Ill) {
        let Some((lot, copy)) = self.copying(no).map(|c| (c.lot, c.copy)) else { return };
        self.at_that(no, |_, c| if !c.ills.contains(&ill) { c.ills.push(ill) });
        match ill {
            // (what these leave behind is there to be seen when it is finished)
            Ill::Flinched | Ill::Crossed | Ill::Muddled | Ill::Odd => {}
            Ill::Torn => {
                if self.lots.contains_key(&lot) {
                    self.shelve(lot, Stack::new(super::item::SCRAP, 1));
                }
                self.double_hurts(no, 0.1);
            }
            Ill::Burnt => self.double_hurts(no, 0.4),
            Ill::TooSoon => {
                if copy != 0 {
                    self.shakes(copy, Mood { fear: 0.5, surprise: 0.6, ..Mood::default() });
                }
                self.double_hurts(no, 0.15);
            }
            // (which one it was that broke off is said next: `double_is_spared`)
            Ill::Snapped => {
                self.at_that(no, |_, c| c.broke = true);
                self.double_hurts(no, 0.25);
            }
        }
    }
    /// It opens its eyes. A moment ago it was sitting over there, and was watching this face being painted.
    pub fn double_opens_its_eyes(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, id, now) = (c.form.of, c.copy, self.clock.t);
        if id == 0 || c.opened > 0.0 {
            return;
        }
        let k = c.form.kind;
        let hers = self.p(of).droid.as_deref().map(|d| d.head).expect("made");
        let mut head = self.p(id).droid.as_deref().map(|d| d.head).expect("made");
        if let Some(l) = self.head_to_be(&c).filter(|_| !c.goes_on()) {
            (head.grade, head.wear, head.holes, head.mended) = (l.grade, l.wear, l.holes, l.mended);
        }
        if k == Kind::Part {
            head.grade = head.grade.min(c.grade_so_far().max(1));
        }
        let (hers_now, wants) = (self.p(of).mood, self.p(of).need);
        let (knows, bond, nerve) = (k != Kind::Moved, self.p(of).nature().temper.bond, self.p(of).nature().temper.neuro);
        let part = (k == Kind::Part && (c.gone as usize) < c.beads.len()).then(|| c.beads[..c.gone as usize].last().map_or(self.p(of).born, |b| b.when));
        let by = if c.hands != 0 { c.hands } else { c.who };
        // ---- it
        let q = &mut self.people[id as usize];
        let d = q.droid.as_deref_mut().expect("made");
        d.head = head;
        (d.on, d.boot, d.charge) = (true, 0.0, 1.0);
        // (what it can remember of it is that somebody was made. What was done to it, as far as it has been told, is that it was given a head)
        d.past.retain(|p| p.what != Change::Copied || now - p.when > HOUR);
        d.remember(if knows { Past { when: now, what: Change::Copied, seat: None, limb: None, by } } else { Past { when: now, what: Change::Fitted, seat: Some(Seat::Head), limb: Some(head), by } });
        if k == Kind::Other {
            d.dread = (d.dread + 0.20).min(1.0);
        }
        if c.has_gone_wrong(Ill::TooSoon) {
            d.dread = (d.dread + 0.25).min(1.0);
        }
        let mended = d.head.mended;
        let t = d.twin_mut();
        // (whatever was the matter with it when it was left in the middle of it is the matter with it still)
        (t.kind, t.knows, t.when, t.upto, t.open) = (k, knows, now, part, true);
        (t.scar, t.odd, t.gap) = (t.scar || c.has_gone_wrong(Ill::Flinched), t.odd || c.has_gone_wrong(Ill::Odd), t.gap || c.beads.iter().any(|b| b.lost));
        t.crossed = t.crossed.or(c.has_gone_wrong(Ill::Crossed).then_some(mended));
        t.cut = t.cut.max(c.beads.iter().filter(|b| b.cut).count() as u8);
        d.shadow(&mut q.body);
        q.doing = Doing::Idle;
        q.mood = match k {
            Kind::Gentle => Mood { joy: 0.55, surprise: 0.3, ..Mood::default() },
            Kind::Knows => Mood { joy: 0.15, ..Mood::default() },
            // whatever she was feeling just now it is feeling, and then it sees where it is
            _ => Mood { fear: (hers_now.fear + 0.25 * nerve + if c.has_gone_wrong(Ill::Burnt) { 0.35 } else { 0.0 }).min(1.0), surprise: 0.9, sadness: hers_now.sadness, ..hers_now },
        };
        q.need = wants;
        // ---- her, and what there is between them from now on
        if let Some(d) = self.people[of as usize].droid.as_deref_mut() {
            let t = d.twin_mut();
            t.others.retain(|i| *i != id);
            t.others.push(id);
            (t.kind, t.when, t.knows, t.open) = (k, now, true, true);
        }
        for (a, b, first) in [(of, id, true), (id, of, false)] {
            let t = self.people[a as usize].tie_mut(b, now);
            t.kin = Kin::Sibling;
            t.known = 0.98;
            let calm = matches!(k, Kind::Knows) && !first || matches!(k, Kind::Gentle) && !first;
            (t.like, t.trust, t.fear) = (0.2 + 0.4 * bond, 0.15 + 0.3 * bond, if calm { 0.0 } else { (0.15 + 0.3 * nerve).min(0.7) });
        }
        let class = hers.class;
        for (i, second) in [(of, false), (id, true)] {
            if i == id && !knows {
                continue;
            }
            let o = if second { of } else { id };
            self.people[i as usize].note(now, twins::first_note(second, class), 0.95, vec![o]);
        }
        self.with_their_dice(|s| if s.live.contains(&id) { s.works.touched.push(id) } else { s.refit(id) });
        self.at_that(no, |_, c| (c.opened, c.after) = (now, 0));
    }
    /// The bigger of the two words on the form: they have turned the new one towards whoever has paid, and it has been called by her name. Behind their back,
    /// and nobody has asked for it, the old one is switched off. Everything that was hers is the other one's: the name and the number, the coat, the post, the
    /// bed under the stairs, and whoever was fond of her. Says who it is that is left there, for whoever has a chute.
    pub fn double_moves_out(&mut self, no: u32) -> Option<Id> {
        let c = self.copying(no).cloned()?;
        let (of, id, now) = (c.form.of, c.copy, self.clock.t);
        if id == 0 || c.opened <= 0.0 || !self.p(of).alive() {
            return None;
        }
        // ---- it is dark, over there
        self.with_their_dice(|s| s.switch_android(of, false, c.hands));
        self.takes_her_place(of, id, &[c.hands]);
        // (she goes on the books of the house, as so many pounds of head)
        let q = &mut self.people[of as usize];
        let base = q.family.split('/').next().unwrap_or_default().to_string();
        q.family = format!("{base}/1");
        q.home = Some(Post { town: c.lot.0, lot: c.lot.1, spot: u16::MAX });
        let d = q.droid.as_deref_mut()?;
        (d.owner, d.firm, d.price) = (0, Some(c.lot), None);
        d.twin_mut().open = false;
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.twin_mut().open = false;
        }
        // whoever threw the switch knows what it was
        if c.hands != 0 && self.p(c.hands).alive() {
            let m = Memory { when: now, act: Deed::Copied, by: if c.who == of { 0 } else { c.who }, to: of, place: c.lot.0, feel: if taste(self.p(c.hands)).1 > 0.5 { -0.5 } else { -0.05 }, sure: 1.0, from: 0, note: "moved".into() };
            self.people[c.hands as usize].remember(m);
        }
        self.at_that(no, |_, c| c.out = true);
        Some(of)
    }
    /// One in twenty will not have it. They have paid for one of them, and there are two who look at them, and they have understood what "moved" means; and they take both. (Whoever runs
    /// the station asks before it chooses between the two scores: then it is a true copy, and nobody is switched off.)
    pub fn would_take_both(&self, no: u32) -> bool {
        let Some(c) = self.copying(no).filter(|c| c.form.kind == Kind::Moved && c.who > PLAYER && c.who != c.form.of) else { return false };
        if !self.p(c.who).alive() || self.p(c.who).made() {
            return false;
        }
        let (warm, _) = clockwork::regard(self, c.who, Some(c.form.of));
        let dear = self.p(c.who).tie(c.form.of).map_or(0.0, |t| t.like).max(0.0);
        c.dice(0xB07B).chance((0.015 + 0.20 * (warm - 0.30).max(0.0) + 0.05 * dear).min(0.4))
    }
    /// "I'll have both of them. I know what you said. Both." From now on it is only that there are two.
    pub fn both_are_kept(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, id, who) = (c.form.of, c.copy, c.who);
        self.at_that(no, |_, c| c.form.kind = Kind::True);
        if id == 0 {
            return;
        }
        if c.opened > 0.0 && self.waits_there(&c) {
            let mut r = c.dice(0xB07C);
            let l = *r.pick(twins::customer(Desk::Both, Kind::Moved));
            let t = self.voiced(who, l, &c, &mut r);
            self.aloud(who, c.hands, t, 0.7);
        }
        let (now, place, class) = (self.clock.t, c.lot.0, self.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class()));
        let knew = self.p(id).droid.as_deref().and_then(|d| d.twin()).is_some_and(|t| t.knows);
        for (i, o) in [(of, id), (id, of)] {
            if let Some(d) = self.people[i as usize].droid.as_deref_mut() {
                let t = d.twin_mut();
                (t.kind, t.knows) = (Kind::True, true);
                if i == id && !knew {
                    d.remember(Past { when: now, what: Change::Copied, seat: None, limb: None, by: c.hands });
                }
            }
            if who != 0 && c.opened > 0.0 && self.p(i).wakeful() {
                let t = self.people[i as usize].tie_mut(who, now);
                (t.like, t.trust) = ((t.like + 0.35).min(1.0), (t.trust + 0.35).min(1.0));
                self.people[i as usize].remember(Memory { when: now, act: Deed::Saved, by: who, to: i, place, feel: 0.8, sure: 1.0, from: 0, note: "would not have either of us switched off".into() });
            }
            if i == id && !knew {
                self.people[i as usize].note(now, twins::first_note(true, class), 0.95, vec![o]);
            }
        }
    }
    /// In the books the one is where the other was: as far as anybody knows who was not there, nothing has changed but the head.
    fn takes_her_place(&mut self, of: Id, id: Id, but: &[Id]) {
        self.drop_errand(of);
        let old = self.people[of as usize].clone();
        let had = old.droid.as_deref().map(|d| (d.owner, d.firm, d.govern)).unwrap_or_default();
        // ---- the bench, and the place on the list
        if let Some(b) = old.post {
            if let Some(f) = self.lots.get_mut(&(b.town, b.lot)) {
                f.staff.iter_mut().filter(|x| **x == of).for_each(|x| *x = id);
                f.benches.iter_mut().filter(|x| x.1 == of).for_each(|x| x.1 = id);
            }
        }
        if self.p(id).town != old.town {
            let from = self.p(id).town;
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[old.town as usize].folk.push(id);
        }
        let q = &mut self.people[id as usize];
        (q.given, q.family, q.town, q.home, q.post, q.role, q.house) = (old.given, old.family, old.town, old.home, old.post, old.role, old.house);
        (q.coins, q.bag, q.hand, q.wear, q.closet, q.trunk, q.garb, q.dressed, q.suited) = (old.coins, old.bag, old.hand, old.wear, old.closet, old.trunk, old.garb, old.dressed, old.suited);
        (q.follows, q.favourite, q.rota, q.hair, q.makeup, q.told, q.born) = (old.follows, old.favourite, old.rota, old.hair, old.makeup, old.told, old.born);
        if let Some(d) = q.droid.as_deref_mut() {
            (d.owner, d.firm, d.govern) = had;
        }
        let q = &mut self.people[of as usize];
        (q.post, q.rota, q.follows, q.favourite, q.role, q.coins, q.hand, q.told) = (None, None, 0, false, Role::None, 0.0, None, None);
        (q.bag, q.wear, q.closet, q.trunk) = (Bag::sized(q.bag.slots.len()), Default::default(), vec![], vec![]);
        // ---- and whoever thought of her thinks of it, and does not know that it is somebody else
        for q in self.people.iter_mut().skip(1).filter(|q| q.id != of && q.id != id && !but.contains(&q.id)) {
            if q.ties.iter().any(|t| t.who == of) {
                q.ties.retain(|t| t.who != id);
                q.ties.iter_mut().filter(|t| t.who == of).for_each(|t| t.who = id);
            }
            for m in q.memory.iter_mut().filter(|m| m.by == of || m.to == of) {
                [&mut m.by, &mut m.to].into_iter().for_each(|x| if *x == of { *x = id });
            }
            if let Some(o) = &mut q.outlook {
                o.rename(|x| if *x == of { *x = id });
            }
            if q.follows == of {
                q.follows = id;
            }
        }
        for w in self.works.wants.values_mut().filter(|w| w.whom == of) {
            w.whom = id;
        }
    }
    /// Lights out. The table goes round once and a half, or twice. Lights on, and the tickets are hung up as they please: from now on she is the second, in the
    /// books, and it is the first; and they are believed as anybody is who was made. The two of them know.
    pub fn double_is_turned(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, id) = (c.form.of, c.copy);
        if id == 0 || c.opened <= 0.0 || !self.p(of).alive() || !self.p(id).alive() {
            return;
        }
        let name = self.p(id).family.clone();
        let (owner, firm) = self.p(id).droid.as_deref().map(|d| (d.owner, d.firm)).expect("made");
        self.takes_her_place(of, id, &[]);
        let q = &mut self.people[of as usize];
        q.family = name;
        if let Some(d) = q.droid.as_deref_mut() {
            (d.owner, d.firm) = (owner, firm);
            d.twin_mut().swapped = true;
        }
        self.people[of as usize].home = Some(Post { town: c.lot.0, lot: c.lot.1, spot: u16::MAX });
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.twin_mut().swapped = true;
        }
        for (i, o) in [(of, id), (id, of)] {
            self.shakes(i, Mood { fear: 0.45, surprise: 0.5, ..Mood::default() });
            let text = if i == of { "They turned us round in the dark, and hung the tickets up the wrong way. I said so. They said that the other one says so as well." } else { "They turned us round in the dark, and I have her ticket. She said so, and I said nothing. I do not know why I said nothing." };
            let now = self.clock.t;
            self.people[i as usize].note(now, text, 0.95, vec![o]);
        }
        // (it is the other body that she goes home in: whoever has the ticket has that as well)
    }
    /// She was taken away in the middle of it, or the works stopped for good. Whoever there is has as much as had gone over, and stays in the dark; and what
    /// there was before that is a thing: a head with nobody in it, as good as what there is of it.
    pub fn double_is_broken_off(&mut self, no: u32) -> Option<Lump> {
        let c = self.copying(no).cloned()?;
        self.with_their_dice(|s| s.gives_back(&c, c.out));
        let mut out = None;
        if c.copy == 0 {
            if c.has & 1 == 1 && c.form.kind != Kind::Voice {
                let h = self.p(c.form.of).droid.as_deref().map(|d| d.head)?;
                out = Some(Lump::from(Limb { grade: c.grade_so_far(), wear: 0, soil: [0; 4], holes: 0, off: 0, mended: 0, first: 0, soul: 0, ..h }));
            }
        } else if c.opened <= 0.0 {
            self.is_left_in_the_dark(&c);
        } else {
            // somebody has taken one of them out, and both are awake: then it is over, and nobody is moved who has not been moved yet
            let who = c.who;
            let payer = who != 0 && who != c.form.of && self.p(who).alive() && !self.p(who).made();
            if c.form.kind == Kind::Moved && !c.out {
                self.both_are_kept(no);
            }
            if let Some(d) = self.people[c.copy as usize].droid.as_deref_mut().filter(|d| d.owner == 0) {
                (d.owner, d.firm) = if payer { (who, None) } else { (0, Some(c.lot)) };
            }
        }
        self.works.copies.retain(|o| o.no != no);
        out
    }
    /// There is somebody, and as much of her in them as had gone over; and nobody has switched them on. Whoever has paid for it has the papers, as it is.
    fn is_left_in_the_dark(&mut self, c: &Copying) {
        let upto = c.beads[..c.gone as usize].last().map(|b| b.when);
        let (who, now) = (c.who, self.clock.t);
        let payer = who != 0 && who != c.form.of && self.people.get(who as usize).is_some_and(|q| q.alive() && !q.made());
        // (it was dark in there all the while: whatever else has happened to that head has not happened to anybody)
        self.goes_over(c);
        let marks = self.p(c.form.of).droid.as_deref().and_then(|d| d.marks.clone());
        self.people[c.copy as usize].journal.clear();
        if let Some(d) = self.people[c.copy as usize].droid.as_deref_mut() {
            d.marks = marks;
            (d.owner, d.firm) = if payer { (who, None) } else { (0, Some(c.lot)) };
            let t = d.twin_mut();
            // (whoever wakes it will not have to tell it. It has a mirror, and a day that it takes for today)
            (t.upto, t.kind, t.knows, t.when) = (upto.or(Some(0.0)), Kind::Part, true, now);
            t.scar |= c.has_gone_wrong(Ill::Flinched);
            t.odd |= c.has_gone_wrong(Ill::Odd);
        }
        // (and she knows that there is somebody over there, for she has seen it come up)
        if let Some(d) = self.people[c.form.of as usize].droid.as_deref_mut() {
            let t = d.twin_mut();
            if !t.others.contains(&c.copy) {
                t.others.push(c.copy);
            }
            (t.kind, t.when, t.knows) = (Kind::Part, now, true);
        }
        self.with_their_dice(|s| s.refit(c.copy));
    }
    /// Whoever has paid for it has taken the other one out of there before it was finished: they have what they have. It is over, and she is to be brought up again, with what she came on.
    pub(super) fn is_content_with_half(&mut self, no: u32) {
        let Some(c) = self.copying(no).filter(|c| c.copy != 0 && c.opened <= 0.0).cloned() else { return };
        self.is_left_in_the_dark(&c);
        self.at_that(no, |_, c| (c.copy, c.run) = (0, Run::Over));
    }
    /// Has whoever has paid for it got the other one under their own arm?
    pub(super) fn has_it_already(&self, no: u32) -> bool {
        self.copying(no).is_some_and(|c| c.copy != 0 && c.who != 0 && self.p(c.copy).droid.as_deref().and_then(|d| d.berth.bearer()) == Some(c.who))
    }
    /// What she came on she has back; or, if it was she who was to stay there, the other one has it.
    fn gives_back(&mut self, c: &Copying, moved: bool) {
        let Some(l) = c.left else { return };
        let to = if moved { c.copy } else { c.form.of };
        if to == 0 || !self.p(to).alive() || self.p(to).droid.as_deref().is_some_and(|d| d.berth.bearer().is_some()) {
            // (whoever has her under their arm can call for the rest of her at the counter)
            let who = self.people.get(c.who as usize).filter(|q| q.alive() && c.who != 0).map_or(0, |q| q.id);
            if let Some(t) = l.torso {
                let x = Lump { limb: t, on: l.limbs, pressed: None };
                if who == PLAYER {
                    let no = self.book_in(c.lot, who, Held::Part(x), Ask::Mend(t.grade), Bill::default());
                    if let Some(j) = self.works.jobs.iter_mut().find(|j| j.id == no) {
                        j.left = 0.0;
                    }
                    self.works.word.push((Tone::Word, format!("What {} was on lies at the counter for you.", self.p(c.form.of).given)));
                } else {
                    self.shelve(c.lot, Stack::part(x));
                }
            }
            if let Some(o) = self.works.copies.iter_mut().find(|o| o.no == c.no) {
                o.left = None;
            }
            return;
        }
        let Some(d) = self.people[to as usize].droid.as_deref_mut().filter(|d| d.torso.is_none()) else { return };
        (d.torso, d.limbs, d.own) = (l.torso, l.limbs, l.own);
        if moved {
            // (that is its own arm: it can remember everything that it has ever done with it)
            for x in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()).filter(|x| x.first == c.form.of) {
                x.first = to;
            }
        }
        if let Some(d) = self.people[to as usize].droid.as_deref_mut() {
            d.berth = Berth::Free;
        }
        self.people[to as usize].refitted();
        if let Some(k) = c.cradles[(moved) as usize].or(c.cradles[0]) {
            let floor = self.entry(c.lot)[1];
            let out = Vec3::from(k.at) + Quat::from_rotation_y(k.yaw) * Vec3::new(0.0, 0.0, -1.0);
            let at = [out.x, if (out.y - floor).abs() < 2.4 { floor } else { out.y - 1.3 }, out.z];
            if self.live.contains(&to) {
                self.people[to as usize].at = at;
                self.works.touched.push(to);
            } else {
                self.put_android(to, Berth::Free, at);
            }
        }
        if let Some(c) = self.works.copies.iter_mut().find(|o| o.no == c.no) {
            c.left = None;
        }
    }
    /// It is over, and whoever has paid may have what they have paid for: the box; the one who stands at the desk from now on; or the two of them, side by side.
    pub fn double_is_done(&mut self, no: u32) {
        if self.copying(no).is_some_and(|c| c.form.kind == Kind::Moved && c.opened > 0.0 && !c.out) {
            // (nobody has been switched off: then somebody will have both)
            self.both_are_kept(no);
        }
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, id, who) = (c.form.of, c.copy, c.who);
        self.at_that(no, |_, c| c.run = Run::Over);
        let now = self.clock.t;
        if who != PLAYER {
            // (nobody stands there who would have to choose)
            for i in [of, id] {
                if let Some(t) = self.people.get_mut(i as usize).filter(|_| i != 0).and_then(|q| q.droid.as_deref_mut()).and_then(|d| d.twin.as_deref_mut()) {
                    t.open = false;
                }
            }
        }
        if c.form.kind == Kind::Voice {
            let s = Stack { text: Some(if c.nine.is_empty() { self.nine_sentences(of) } else { c.nine.clone() }.join("\n")), data: of, ..Stack::new(VOICE_BOX, 1) };
            let left = if who != 0 && self.p(who).alive() { self.people[who as usize].bag.add(s) } else { Some(s) };
            if let Some(s) = left {
                self.shelve(c.lot, s);
            }
            if c.run != Run::Works {
                self.double_goes_home(no);
            }
            self.is_told_so(&c, of, of);
            return;
        }
        if id == 0 {
            self.with_their_dice(|s| s.gives_back(&c, false));
            return;
        }
        // (by the tickets, which is all that anybody goes by: whoever has the second one is the second)
        let turned = self.p(id).droid.as_deref().and_then(|d| d.twin()).is_some_and(|t| t.swapped);
        let (first, second) = if turned { (id, of) } else { (of, id) };
        let moved = c.form.kind == Kind::Moved;
        // ---- the papers: hers are what they were
        if !moved {
            let payer = who != 0 && who != of && self.p(who).alive() && !self.p(who).made();
            let hers = self.p(first).home;
            let q = &mut self.people[second as usize];
            let d = q.droid.as_deref_mut().expect("made");
            (d.owner, d.firm) = match (c.form.post, payer) {
                (Some((l, _)), _) => (0, Some(l)),
                (_, true) => (who, None),
                // one that has signed for itself has nobody's papers to give away: it is nobody's, until somebody says something else
                _ if who == of => (0, None),
                _ => (0, Some(c.lot)),
            };
            if who == of {
                q.home = hers;
            }
            if payer {
                q.tie_mut(who, now).kin = Kin::Boss;
            }
        }
        // (where a station has done it they are still in its hands, and it brings them to wherever they are to be called for: then `double_goes_home`)
        if c.run != Run::Works {
            self.double_goes_home(no);
        }
        // (and out of a station they are not to be had before they have come up)
        if !c.station {
            self.is_told_so(&c, first, second);
        }
    }
    /// Whoever has paid for it is told, if it is the one who looks for word of such things.
    fn is_told_so(&mut self, c: &Copying, first: Id, second: Id) {
        if c.who != PLAYER {
            return;
        }
        let (a, b) = (self.p(first).given.clone(), self.p(second).name());
        let line = match c.form.kind {
            Kind::Voice => format!("They give you a box the size of a fist. It says something, in {a}'s voice."),
            Kind::Moved => format!("{b} has been moved, they say, and looks at you out of a new head."),
            _ if c.station && self.p(second).droid.as_deref().is_some_and(|d| d.berth.bearer() == Some(PLAYER)) => format!("{a} has come up, and looks at what you have under your arm."),
            _ if c.station => format!("{a} and {b} have come up, side by side. They both look at you."),
            _ => format!("{a} is in the one frame, and {b} is in the other. They both look at you."),
        };
        self.works.word.push((Tone::Gift, line));
    }
    /// Out of the door with them. Whoever came on two feet has them back, and goes; or, if it is she who stays, the other one goes on them. One that is to stand at a desk is given
    /// something to stand on, and goes there. And whoever has paid for a head goes home with a head under their arm.
    pub fn double_goes_home(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, id, who) = (c.form.of, c.copy, c.who);
        if id == 0 {
            self.with_their_dice(|s| s.gives_back(&c, false));
            if c.station && who == PLAYER && c.gone > 0 && c.form.kind.somebody() {
                self.works.word.push((Tone::Word, format!("{} has come up again. What you have under your arm is as far as they had got with it.", self.p(of).given)));
            }
            return;
        }
        let turned = self.p(id).droid.as_deref().and_then(|d| d.twin()).is_some_and(|t| t.swapped);
        let (first, second) = if turned { (id, of) } else { (of, id) };
        let moved = c.form.kind == Kind::Moved;
        self.with_their_dice(|s| {
            s.gives_back(&c, moved || turned);
            // ---- and whoever is to stand at a desk has something to stand on
            if let Some((l, role)) = c.form.post.filter(|_| !moved) {
                s.put_on_a_body(second, &c);
                if !s.live.contains(&second) {
                    s.assign_android(second, l, role);
                }
            } else if !moved && who > PLAYER && who != of && !s.p(who).made() && !s.live.contains(&second) && !s.live.contains(&who) {
                // home, under somebody's arm, and on to the table
                s.takes_home(who, second, &mut c.dice(0x40E));
            } else if !moved && who == of && !s.live.contains(&second) {
                // it goes along with her: there is nobody else who would carry it
                s.goes_with_her(second, first, &mut c.dice(0x40E));
            }
        });
        if c.station {
            self.is_told_so(&c, first, second);
        }
    }
    /// They have come up out of a station, and are to be had. (Whoever is being looked at is seen out when nobody looks any more.)
    pub(super) fn they_have_come_up(&mut self, no: u32) {
        self.double_goes_home(no);
        let now = self.clock.t;
        self.at_that(no, |_, c| (c.station, c.seen, c.after) = (false, now, UP));
    }
    /// And whoever has waited for them stands before the two of them, and says a name, and does not know to whom. (The one in five who asks after the old one is told, too.)
    fn before_the_two_of_them(&mut self, c: &Copying) {
        let secs = ((self.clock.t - c.seen) / self.pace.max(1e-3) as f64) as f32;
        let moved = c.form.kind == Kind::Moved;
        let due: &[f32] = &[1.2, 4.6, 8.4];
        let k = (c.after - UP) as usize;
        if k >= due.len() || secs < due[k] {
            return;
        }
        self.at_that(c.no, |_, c| c.after += 1);
        if !self.waits_there(c) {
            return;
        }
        let asks = moved && c.dice(0xF1AA).chance(0.2);
        let it = if c.copy != 0 { c.copy } else { c.form.of };
        let mut r = c.dice(0xF1AB + k as i64);
        // (whoever stands behind the counter there. It is not the one who has done it)
        let clerk = || self.at_work(c.lot).into_iter().find(|i| self.live.contains(i) && *i != c.who).unwrap_or(0);
        let (who, to, desk) = match k {
            0 => (c.who, it, Desk::Names),
            1 if asks => (c.who, clerk(), Desk::TheOldOne),
            2 if asks => (clerk(), c.who, Desk::Told),
            _ => return,
        };
        if who == 0 {
            return;
        }
        let l = *r.pick(twins::customer(desk, c.form.kind));
        let t = self.voiced(who, l, c, &mut r);
        self.aloud(who, to, t, 0.5);
    }
    /// What she was on is hers again, for nothing has come of it.
    pub(super) fn has_her_things_again(&mut self, c: &Copying) {
        self.with_their_dice(|s| s.gives_back(c, false));
    }
    /// A new one of the same make, off the rail, with nothing in its hands yet.
    fn put_on_a_body(&mut self, id: Id, c: &Copying) {
        let mut r = c.dice(0xB0D1);
        let q = &self.people[id as usize];
        let Some(d) = q.droid.as_deref().filter(|d| d.torso.is_none()) else { return };
        let mut n = Droid::new(d.class(), d.head.model, &mut r);
        let cast = Cast::of(&q.genome);
        for s in Seat::ALL.into_iter().skip(1) {
            if let Some(l) = n.limb_mut(s) {
                cast.stamp(l);
                (l.first, l.coat) = (id, d.head.coat);
            }
        }
        let s = &self.land.history.places[c.lot.0 as usize];
        let (of, cold) = (s.culture, super::folk::chill(&self.land, s.x, s.z));
        let q = &mut self.people[id as usize];
        if let Some((_, role)) = c.form.post {
            q.role = role;
        }
        let d = q.droid.as_deref_mut().expect("just looked");
        // (it remembers hands. These are not they)
        (d.torso, d.limbs, d.own, d.berth) = (n.torso, n.limbs, [0.45; 5], Berth::Free);
        made::clothe(q, of, cold, &mut r);
        q.refitted();
        if let Some(l) = c.form.post.map(|p| p.0) {
            let at = self.entry(l);
            if self.live.contains(&id) { self.works.touched.push(id) } else { self.put_android(id, Berth::Free, at) }
        }
    }
    /// She has nobody who would carry it home, and carries it home.
    fn goes_with_her(&mut self, id: Id, of: Id, r: &mut Rng) {
        let Some(h) = self.p(of).home.map(|h| (h.town, h.lot)) else { return };
        if self.p(id).town != h.0 {
            let from = self.p(id).town;
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[h.0 as usize].folk.push(id);
            self.people[id as usize].town = h.0;
        }
        self.people[id as usize].home = Some(Post { town: h.0, lot: h.1, spot: u16::MAX });
        self.stands_in(of, id, h, r);
    }

    // ------------------------------------------------------------- the two of them, afterwards

    /// The others of that number who are still about, whichever of them was the first.
    pub fn twins_of(&self, id: Id) -> Vec<Id> {
        let of = |i: Id| self.people.get(i as usize).and_then(|q| q.droid.as_deref()).and_then(|d| d.twin()).map_or(vec![], |t| t.others.clone());
        let mut v = of(id);
        for i in v.clone() {
            v.extend(of(i));
        }
        v.sort_unstable();
        v.dedup();
        v.retain(|i| *i != id && self.people.get(*i as usize).is_some_and(|q| q.alive()));
        v
    }
    /// Does it know that there is another? (One that was moved thinks that it was moved.)
    pub fn knows_of_two(&self, id: Id) -> bool {
        self.p(id).droid.as_deref().and_then(|d| d.twin()).is_some_and(|t| t.knows) && !self.twins_of(id).is_empty()
    }
    /// Nobody has said which of them is meant. Whoever is picked up first is; and the other one has seen it.
    pub(super) fn first_of_the_two(&mut self, by: Id, id: Id) {
        let open = |s: &Society, i: Id| s.p(i).droid.as_deref().and_then(|d| d.twin()).is_some_and(|t| t.open);
        if by == id || !open(self, id) {
            return;
        }
        let Some(o) = self.twins_of(id).into_iter().find(|o| open(self, *o)) else { return };
        for i in [id, o] {
            if let Some(d) = self.people[i as usize].droid.as_deref_mut() {
                d.twin_mut().open = false;
            }
        }
        let (now, place) = (self.clock.t, self.p(id).town);
        let near = { let (a, b) = (self.whereabouts(id), self.whereabouts(o)); (a[0] - b[0]).hypot(a[2] - b[2]) < 6.0 };
        if self.p(id).wakeful() {
            let t = self.people[id as usize].tie_mut(by, now);
            (t.like, t.trust) = ((t.like + 0.14).min(1.0), (t.trust + 0.12).min(1.0));
            self.people[id as usize].remember(Memory { when: now, act: Deed::Kind, by, to: id, place, feel: 0.35, sure: 1.0, from: 0, note: "took me, and not the other one".into() });
        }
        if near && self.p(o).wakeful() {
            let t = self.people[o as usize].tie_mut(by, now);
            (t.like, t.trust) = ((t.like - 0.12).max(-1.0), (t.trust - 0.14).max(-1.0));
            self.shakes(o, Mood { sadness: 0.35, shame: 0.15, ..Mood::default() });
            self.people[o as usize].remember(Memory { when: now, act: Deed::Refused, by, to: o, place, feel: -0.45, sure: 1.0, from: 0, note: "took the other one".into() });
        }
    }
    /// Somebody who has known the one of them for years has the other one before them, who says good morning to them. What they have for it is half of what they
    /// had for her, and something else besides. Whoever was fond of her can look at the one or at the other.
    pub(super) fn sees_double(&mut self, who: Id, id: Id) {
        let Some(t) = self.p(id).droid.as_deref().and_then(|d| d.twin()).filter(|t| t.second && t.kind != Kind::Moved) else { return };
        if self.p(who).tie(id).is_some_and(|t| t.known > 0.02) || who == PLAYER || self.p(who).made() {
            return;
        }
        let Some(of) = t.others.first().copied() else { return };
        let Some(o) = self.p(who).tie(of).copied().filter(|t| t.known > 0.15) else { return };
        let now = self.clock.t;
        let heart = self.p(who).nature().temper;
        let small = !self.p(who).adult(&self.clock);
        let t = self.people[who as usize].tie_mut(id, now);
        (t.known, t.like, t.trust, t.fear) = (o.known * 0.5, o.like * 0.6, o.trust * 0.5, if small { 0.0 } else { (0.05 + 0.12 * heart.neuro).min(0.3) });
        if o.like > 0.45 && !small {
            // either they cannot look at this one, or they cannot look at her any more
            let mut r = Rng::new(hash(self.seed, &[who as i64, id as i64, 0x5EE]));
            let at = if r.chance(0.35 + 0.3 * heart.open) { of } else { id };
            let t = self.people[who as usize].tie_mut(at, now);
            t.like -= 0.45;
        }
        self.uneasy_about(who, if small { -0.02 } else { 0.05 + 0.12 * heart.neuro });
    }
    /// Every night, of somebody of whom there are two: whether it would like to be called something else; and whether the house has any use for both.
    pub(super) fn a_night_as_two(&mut self, id: Id) {
        let Some(t) = self.p(id).droid.as_deref().and_then(|d| d.twin()).cloned() else { return };
        let others = self.twins_of(id);
        let mut r = daily(self, 0x27B1, id as i64);
        let (now, days) = (self.clock.t, (self.clock.t - t.when) / DAY);
        // ---- a name that is only its own
        let temper = self.p(id).nature().temper;
        if t.second && t.knows && !t.named && !others.is_empty() && days > 3.0 && self.p(id).wakeful() && r.chance(0.02 + 0.05 * temper.open) {
            let class = self.p(id).droid.as_deref().map_or(Class::Basic, |d| d.class());
            let was = self.p(id).given.clone();
            let name = names::another(class, &was, &mut r);
            let q = &mut self.people[id as usize];
            q.given = name.to_string();
            q.note(now, format!("I am {name} from today. {was} is taken."), 0.9, others.clone());
            if let Some(d) = q.droid.as_deref_mut() {
                d.twin_mut().named = true;
            }
            // she is relieved, or she is not
            for o in &others {
                let glad = self.p(*o).nature().temper.bond < 0.5;
                let q = &mut self.people[*o as usize];
                if q.droid.as_ref().is_some_and(|d| d.on) {
                    q.mood.add(if glad { "joy" } else { "sadness" }, 0.2);
                    q.note(now, if glad { format!("It has taken a name. It is called {name}. I have mine to myself again.") } else { format!("It is called {name} now. It did not ask me. I would have liked to be asked.") }, 0.7, vec![id]);
                }
            }
        }
        // ---- two at one desk
        let post = |s: &Society, i: Id| s.p(i).post.map(|w| (w.town, w.lot));
        let Some(l) = post(self, id).filter(|_| t.second) else { return };
        let role = self.p(id).role;
        let Some(o) = others.into_iter().find(|o| post(self, *o) == Some(l) && self.p(*o).role == role && self.p(*o).droid.as_deref().is_some_and(|d| d.price.is_none())) else { return };
        let n = t.both.saturating_add(1);
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.twin_mut().both = n;
        }
        if n < 4 || !r.chance(0.25) || self.live.contains(&id) || self.live.contains(&o) {
            return;
        }
        self.one_too_many(l, id, o);
    }
    /// The house pays for one lamp over that desk. It keeps the one with the better head, and that is the new one; the other is spare; and spare ones go where
    /// spare ones go, unless there is somebody who will not have it.
    fn one_too_many(&mut self, l: Place, a: Id, b: Id) {
        let good = |s: &Society, i: Id| s.p(i).droid.as_deref().map_or(0.0, |d| d.head.sound() + 0.5 * d.health());
        let spare = if good(self, a) >= good(self, b) { b } else { a };
        let stays = if spare == a { b } else { a };
        let staff: Vec<Id> = self.lots.get(&l).map_or(vec![], |f| f.staff.iter().copied().chain([f.owner]).filter(|i| *i > PLAYER && *i != a && *i != b && self.p(*i).alive() && !self.p(*i).made()).collect());
        let fond = staff.iter().copied().max_by(|x, y| { let v = |i: Id| self.p(i).tie(spare).map_or(0.0, |t| t.like); v(*x).total_cmp(&v(*y)) }).filter(|i| self.p(*i).tie(spare).is_some_and(|t| t.like > 0.5));
        let now = self.clock.t;
        if fond.is_some() {
            // (they have said that they would sooner go themselves. Nobody has asked them to)
            for i in [a, b] {
                if let Some(d) = self.people[i as usize].droid.as_deref_mut() {
                    d.twin_mut().both = 0;
                }
            }
            return;
        }
        let owned = self.p(spare).droid.as_deref().is_some_and(|d| d.owner != 0);
        self.people[stays as usize].note(now, "There is only one lamp over the desk. They have kept me. I did not say anything. I would have wanted it to say something.", 0.95, vec![spare]);
        self.people[stays as usize].mood.add("shame", 0.4);
        self.people[stays as usize].remember(Memory { when: now, act: Deed::Parted, by: 0, to: spare, place: l.0, feel: -0.6, sure: 1.0, from: 0, note: String::new() });
        match self.house_in(l.0, false) {
            Some(y) if !owned => { self.sent_to_the_yard(spare, 0, y); }
            _ => {
                self.leave_post(spare);
                self.people[spare as usize].role = Role::None;
                self.refit(spare);
            }
        }
    }

    // ------------------------------------------------------------- who would have it done

    /// Is the town still talking about the last time?
    fn lately(&self, town: u16) -> bool {
        self.towns.get(town as usize).is_some_and(|t| t.news.iter().any(|n: &News| n.act == Deed::Copied && self.clock.t - n.t < 20.0 * DAY))
    }
    /// It is midnight, and somebody thinks: another one of those. Whoever has one that is worn, and is used to it, would have it moved; whoever has a good one at
    /// the desk would have two; a good house would like to have that voice by the door; and there are those who belong to nobody, and are by themselves.
    /// What they want, if they want it.
    pub(super) fn would_have_another(&self, id: Id) -> Option<(Kind, f32)> {
        // (there are a good many of them, and hardly any night on which one of them has to be thought about)
        let mut r = daily(self, 0xC0B1, id as i64);
        if !r.chance(SELDOM) {
            return None;
        }
        let q = self.p(id);
        let d = q.droid.as_deref().filter(|d| q.alive() && d.torso.is_some() && !d.head.broken() && d.price.is_none() && d.on)?;
        // (only where there is somebody who could do it)
        let l = self.where_they_copy(q.town)?;
        if d.twin().is_some_and(|t| self.clock.t - t.when < 60.0 * DAY) || self.being_copied(id).is_some() || !self.has_a_copyist(l) && self.bench_of(l).is_none() {
            return None;
        }
        let k = if self.lately(q.town) { 0.2 } else { 1.0 } / SELDOM;
        let worn = (3.0 - d.head.sound() * 5.0).clamp(0.0, 2.0) / 2.0;
        let form = |kind| Form { of: id, kind, ..Form::default() };
        let price = |kind| self.copy_price(&form(kind));
        if d.owner > PLAYER {
            let o = self.p(d.owner);
            let dear = o.tie(id).map_or(0.0, |t| t.like).max(0.0);
            if r.chance(k * 0.03 * worn * (0.3 + 1.6 * dear)) {
                return Some((Kind::Moved, price(Kind::Moved)));
            }
            if o.class() >= 3 && r.chance(k * 0.004 * (0.4 + dear)) {
                return Some((Kind::Voice, price(Kind::Voice)));
            }
            return None;
        }
        if let Some(h) = d.firm {
            let good = q.skill(q.role.skill()) > 0.55 && d.go() != crate::droid::Go::Not;
            let desk = matches!(q.role, Role::Librarian | Role::Clerk | Role::Keeper | Role::Nurse | Role::Teacher | Role::Waiter);
            if self.arch(h) == ANDROID_FACTORY {
                return None;
            }
            if worn > 0.2 && r.chance(k * 0.016 * worn) {
                return Some((Kind::Moved, price(Kind::Moved)));
            }
            if good && desk && r.chance(k * 0.010) {
                // (a house that has had trouble with it has it told)
                let kind = if r.chance(0.45) { Kind::Knows } else { Kind::True };
                return Some((kind, self.copy_price(&Form { post: Some((h, q.role)), ..form(kind) })));
            }
            return None;
        }
        // nobody's: it goes by itself, and signs for itself
        let t = q.nature().temper;
        let alone = (0.55 - q.need.company).max(0.0) + if q.ties.iter().any(|t| t.like > 0.4) { 0.0 } else { 0.35 };
        if r.chance(k * 0.012 * alone * (0.4 + t.bond)) {
            let kind = if q.memory.iter().filter(|m| m.to == id && m.feel < DARK).count() > 2 { Kind::Gentle } else { Kind::True };
            return Some((kind, price(kind)));
        }
        None
    }
    /// What whoever has come about it writes on the form.
    pub(super) fn form_for(&self, who: Id, whom: Id, kind: Kind) -> Form {
        let q = self.p(whom);
        let firm = q.droid.as_deref().filter(|d| d.owner == 0).and_then(|d| d.firm);
        let mut r = daily(self, 0xF0E4, whom as i64);
        let post = firm.filter(|_| matches!(kind, Kind::True | Kind::Knows | Kind::Gentle) && q.role != Role::None).map(|l| (l, q.role));
        // (nobody has told her. There is a line for it, and it says that nobody has to)
        let told = if who == whom { Some(true) } else if r.chance(0.12) { Some(true) } else if r.chance(0.3) { Some(false) } else { None };
        Form { of: whom, kind, mint: kind == Kind::Moved || r.chance(0.8), told, post, ..Form::default() }
    }

    // ------------------------------------------------------------- where there is no station for it

    /// Every house in which androids are made does it in the frames where heads are woken, until there is something better: she sits in the one place, and the other
    /// one comes to be in the next. It goes by the clock, whether anybody is looking or not; but it is not begun before there is somebody at the lever.
    pub(super) fn the_copyists(&mut self) {
        if self.works.copies.is_empty() {
            return;
        }
        let now = self.clock.t;
        for no in self.works.copies.iter().map(|c| c.no).collect::<Vec<_>>() {
            let Some(c) = self.copying(no) else { continue };
            if c.opened > 0.0 {
                self.first_minute(no);
            }
            let Some(c) = self.copying(no) else { continue };
            match c.run {
                Run::Waits => self.is_begun(no),
                Run::Bench => self.gets_on_with_it(no),
                Run::Works => {}
                Run::Over if c.station && c.stays > 0.0 => self.are_let_go_of(no),
                // (out of a station it is a long way up)
                Run::Over if c.station => if now - c.opened.max(c.seen) > 2.0 * DAY { self.is_cleared(no) },
                Run::Over => if now - c.opened.max(c.seen) > 90.0 || c.opened <= 0.0 { self.is_cleared(no) },
            }
        }
    }
    /// Who would do it, and in which two places; or why nobody has begun with it yet, for whoever stands there and waits.
    fn who_and_where(&mut self, c: &Copying) -> Result<(Id, berths::Place, berths::Place), String> {
        for id in [c.form.of, c.form.rest].into_iter().filter(|i| *i != 0) {
            let given = &self.p(id).given;
            if self.p(id).droid.as_deref().is_some_and(|d| d.berth.bearer().is_some_and(|w| w == PLAYER || id == c.form.rest)) {
                return Err(format!("They wait until somebody lets go of {given}."));
            }
            if !self.is_in(id, c.lot) {
                return Err(format!("They wait for {given}, who is not there."));
            }
        }
        let busy: Vec<Id> = self.works.copies.iter().filter(|o| o.run == Run::Bench).map(|o| o.hands).collect();
        let all = self.at_work(c.lot);
        let hands = all.iter().copied().find(|i| *i != c.form.of && !busy.contains(i)).ok_or(if all.is_empty() { "Nobody is at work there just now who could do it. They will begin with it as soon as somebody is." } else { "Whoever could do it has their hands full with another one. They come to it after that." })?;
        let free: Vec<berths::Place> = self.places_in(c.lot).iter().filter(|q| matches!(q.kind, p::WAKING_FRAME | p::HEAD_SHELF) && self.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).copied().collect();
        let pair = free.iter().find_map(|a| free.iter().find(|b| b.prop == a.prop && b.place > a.place).map(|b| (*a, *b)));
        let (a, b) = pair.ok_or("There are no two places side by side in the frames just now. They will begin with it as soon as there are.")?;
        Ok((hands, a, b))
    }
    /// Why nobody has begun with it yet. None: it is under way, or is about to be.
    pub fn why_it_waits(&mut self, no: u32) -> Option<String> {
        let c = self.copying(no).filter(|c| c.run == Run::Waits)?.clone();
        self.who_and_where(&c).err()
    }
    /// There is somebody at the lever, and there are two places side by side.
    fn is_begun(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        let (of, now) = (c.form.of, self.clock.t);
        if !self.p(of).alive() || now - c.seen > 6.0 * DAY || !self.is_in(of, c.lot) && now - c.seen > 1.5 * DAY {
            // nothing has come of it, and the money is given back
            let n = self.from_the_till(c.lot, c.coins);
            if self.people.get(c.who as usize).is_some_and(|q| q.alive() && c.who != 0) {
                self.people[c.who as usize].coins += n;
            }
            self.works.copies.retain(|o| o.no != no);
            return;
        }
        let Ok((hands, a, b)) = self.who_and_where(&c) else { return };
        let rest = c.form.rest;
        // ---- they open the collar, and what she was on stands by the wall
        let Some(d) = self.people[of as usize].droid.as_deref_mut() else { return };
        let left = Left::off(d);
        self.people[of as usize].refitted();
        self.with_their_dice(|s| {
            s.sits_in(of, hands, &a);
            if rest != 0 { s.sits_in(rest, hands, &b); }
        });
        self.at_that(no, |_, c| {
            c.cradles = [Some(cradle(&a)), Some(cradle(&b))];
            (c.left, c.run, c.t, c.done) = (left, Run::Bench, 0.0, 0);
        });
        self.double_is_seated(no, hands, true);
        let now = self.clock.t;
        let t = self.people[of as usize].tie_mut(hands, now);
        (t.known, t.last) = ((t.known + 0.1).min(1.0), now);
    }
    /// So many seconds more of it. Everything that falls into them is done.
    fn gets_on_with_it(&mut self, no: u32) {
        let now = self.clock.t;
        let Some(c) = self.copying(no) else { return };
        let gone = ((now - c.seen) / self.pace.max(1e-3) as f64) as f32;
        let (stopped, of, lot) = (c.stopped, c.form.of, c.lot);
        // has anybody taken her out?
        let sits = |i: Id, k: &Cradle| self.p(i).droid.as_deref().is_some_and(|d| d.berth == Berth::Set(k.prop, k.place));
        // (or the other one, before it had opened its eyes?)
        let there = (c.out || c.cradles[0].is_none_or(|k| sits(of, &k))) && (c.copy == 0 || c.opened > 0.0 || c.cradles[1].is_none_or(|k| sits(c.copy, &k)));
        let out = c.out;
        if !there || !out && !self.p(of).alive() {
            if let Some(x) = self.double_is_broken_off(no) {
                self.shelve(lot, Stack::part(x));
            }
            return;
        }
        self.at_that(no, |_, c| {
            c.seen = now;
            if !stopped {
                c.t += gone;
            }
        });
        if !stopped {
            self.does_what_is_due(no);
        }
    }
    fn does_what_is_due(&mut self, no: u32) {
        for _ in 0..200 {
            let Some(c) = self.copying(no) else { return };
            let run = steps(c);
            let Some((_, step)) = run.get(c.done as usize).filter(|s| s.0 <= c.t).copied() else { return };
            self.at_that(no, |_, c| c.done += 1);
            self.takes_a_step(no, step);
        }
    }
    fn takes_a_step(&mut self, no: u32, s: Step) {
        match s {
            Step::Beat(b) => self.double_is_at(no, b),
            Step::Fit(k) => self.double_gets(no, k),
            Step::Hurt(h) => self.double_hurts(no, h),
            Step::Begin => { self.double_begins(no); }
            Step::Again(k) => self.once_more(no, k),
            Step::Bead(k) => self.double_is_given(no, k),
            Step::Cut(k) => self.double_is_spared(no, k),
            Step::Wrong(i) => self.double_went_wrong(no, i),
            Step::Open => self.double_opens_its_eyes(no),
            Step::Out if self.would_take_both(no) => {
                self.both_are_kept(no);
                // (and what comes next is what would have come next if nobody had said "moved": that it is over)
                self.at_that(no, |_, c| c.done -= 1);
            }
            Step::Out => {
                if let (Some(of), Some(l)) = (self.double_moves_out(no), self.copying(no).map(|c| c.lot)) {
                    // (until there is a chute it goes on a cart)
                    if let Some(y) = self.house_in(l.0, false).filter(|_| !self.live.contains(&of)) {
                        self.with_their_dice(|s| s.sent_to_the_yard(of, 0, y));
                    }
                }
            }
            Step::Turn => self.double_is_turned(no),
            Step::Done => self.double_is_done(no),
        }
    }
    /// All of it at once, with nobody looking: by the same steps, one after the other. (For whoever has no time, and for the tests.)
    pub(super) fn runs_through(&mut self, no: u32) {
        self.at_that(no, |_, c| (c.t, c.run) = (f32::MAX, Run::Bench));
        self.does_what_is_due(no);
    }
    /// They have been looked at long enough. Whoever is still in a frame is there to be called for.
    fn is_cleared(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        self.with_their_dice(|s| s.are_seen_out(&c));
        self.works.copies.retain(|o| o.no != no);
    }
    fn are_seen_out(&mut self, c: &Copying) {
        for id in [c.copy, c.form.of] {
            // (whoever goes about in the works is the works' business)
            if id == 0 || self.live.contains(&id) || !self.p(id).alive() || self.p(id).droid.as_deref().is_some_and(|d| d.berth.line().is_some()) {
                continue;
            }
            // (a customer who was being looked at when it was over goes home as well, when nobody looks any more)
            let mine = if c.cradles[0].is_none() { self.p(id).prone() && self.is_in(id, c.lot) } else { c.cradles.iter().flatten().any(|k| self.p(id).droid.as_deref().is_some_and(|d| d.berth == Berth::Set(k.prop, k.place))) };
            let to = self.p(id).droid.as_deref().map_or(0, |d| d.owner);
            if mine && to > PLAYER && self.p(to).alive() && !self.live.contains(&to) && self.p(id).town == self.p(to).town {
                let mut r = c.dice(0x40F);
                self.takes_home(to, id, &mut r);
            } else if let Some((l, role)) = c.form.post.filter(|_| id == c.copy && self.p(id).post.is_none()) {
                self.assign_android(id, l, role);
            } else if id == c.form.of && c.form.kind == Kind::Moved && mine {
                if let Some(y) = self.house_in(c.lot.0, false) {
                    self.sent_to_the_yard(id, 0, y);
                }
            }
        }
    }

    // ------------------------------------------------------------- what is said

    /// Somebody says something, where it can be heard. (Off the stage nobody does.)
    fn aloud(&mut self, who: Id, to: Id, text: String, loud: f32) {
        if !text.is_empty() && self.live.contains(&who) {
            self.works.aloud.push((who, to, text, loud));
        }
    }
    /// In their own voice.
    fn voiced(&self, who: Id, l: &str, c: &Copying, r: &mut Rng) -> String {
        let q = self.p(who);
        let word = twins::WORDS[(c.seed % twins::WORDS.len() as u64) as usize];
        let t = l.replace("{word}", word).replace("{you}", &self.p(c.form.of).given).replace("{name}", &self.p(if c.copy != 0 { c.copy } else { c.form.of }).given);
        if q.made() { clockwork::voice(t, q, r) } else { capital(&t) }
    }
    /// Is whoever has asked for it standing there?
    fn waits_there(&self, c: &Copying) -> bool {
        c.who > PLAYER && c.who != c.form.of && self.p(c.who).alive() && self.is_in(c.who, c.lot) && self.live.contains(&c.who)
    }
    /// She says something to it; and whoever is at the lever; and whoever is standing there.
    fn words_at(&mut self, c: &Copying, b: Beat) {
        let of = c.form.of;
        if c.run == Run::Works || !self.live.contains(&of) || b == Beat::Opens {
            return;
        }
        let mut r = c.dice(0x3A1D + b as i64);
        let class = self.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class());
        let scar = !c.form.mint && self.p(of).droid.as_deref().is_some_and(|d| d.head.grade < 4);
        if self.p(of).wakeful() && r.chance(if class == Class::Labor { 0.6 } else { 0.92 }) {
            let l = *r.pick(&twins::said_at(b, class, scar));
            let t = self.voiced(of, l, c, &mut r);
            self.aloud(of, 0, t, if b == Beat::Drawn { 0.8 } else { 0.45 });
        }
        if c.hands > PLAYER && self.p(c.hands).alive() {
            let h = hand_of(self.p(c.hands));
            let v = twins::at_the_lever(h, b);
            if !v.is_empty() && r.chance(match h { Hand::Relishes => 0.85, Hand::Sorry => 0.75, Hand::Plain => 0.4 }) {
                let l = *r.pick(v);
                let t = self.voiced(c.hands, l, c, &mut r);
                self.aloud(c.hands, of, t, 0.5);
            }
        }
        if self.waits_there(c) && r.chance(0.55) {
            let l = *r.pick(twins::customer(if b == Beat::Seated { Desk::Asks } else { Desk::Waits(b) }, c.form.kind));
            let t = self.voiced(c.who, l, c, &mut r);
            self.aloud(c.who, c.hands, t, 0.4);
        }
    }
    /// What is on the bead, as it goes through the gate. Of the first three her lips move. Then she says it, and the mouth over there moves. Then she begins, and it is the
    /// other one that ends it. The last but one they say together; and the last it begins, and she ends. (Whoever is dark has no words. This is the one time.)
    fn words_on_the_wire(&mut self, c: &Copying, k: usize) {
        let (of, id) = (c.form.of, c.copy);
        // (a station asks for them itself, at the second at which they are wanted: `double_has_a_word`)
        if c.run == Run::Works || !self.live.contains(&of) || !self.p(of).wakeful() || c.form.kind == Kind::Part && k + 1 >= c.paid() {
            return;
        }
        let t = c.beads[k].text.trim_end_matches("..").to_string();
        let (a, b) = halves(&t);
        match k {
            0..=2 => {}
            3..=5 => self.aloud(of, 0, format!("{}.", capital(&t)), 0.3),
            6..=8 => {
                self.aloud(of, 0, format!("{} ...", capital(&a)), 0.3);
                self.aloud(id, 0, format!("... {b}."), 0.3);
            }
            9 => {
                self.aloud(of, 0, format!("{}.", capital(&t)), 0.3);
                self.aloud(id, 0, format!("{}.", capital(&t)), 0.3);
            }
            _ => {
                self.aloud(id, 0, format!("{} ...", capital(&a)), 0.3);
                self.aloud(of, 0, format!("... {b}."), 0.3);
            }
        }
    }
    /// What comes after it has opened its eyes, whoever has done it: what it says first, and what she says to that; then both of them say the same thing at the same moment,
    /// once, or twice, or three times, until one of them keeps quiet. That is the first difference between them.
    fn first_minute(&mut self, no: u32) {
        let Some(c) = self.copying(no).cloned() else { return };
        if c.after >= UP {
            self.before_the_two_of_them(&c);
            return;
        }
        let secs = ((self.clock.t - c.opened) / self.pace.max(1e-3) as f64) as f32;
        let (of, id) = (c.form.of, c.copy);
        let mut r = c.dice(0xF1A5);
        let times = 1 + r.below(3) as u8;
        let moved = c.form.kind == Kind::Moved;
        // (seconds after it has opened them)
        let due: &[f32] = &[2.2, 4.8, 7.4, 10.5, 14.0, 17.5, 21.0, 25.0, 30.0];
        while let Some(at) = due.get(self.copying(no).map_or(99, |c| c.after) as usize) {
            if secs < *at {
                return;
            }
            let k = self.at_that(no, |_, c| { c.after += 1; c.after - 1 }).unwrap_or(99);
            // (a station says it all at the seconds at which it wants it said)
            if c.station || c.run == Run::Works || !self.live.contains(&of) && !self.live.contains(&id) {
                continue;
            }
            let mut r = c.dice(0xF1A6 + k as i64);
            let class = self.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class());
            let scar = self.p(of).droid.as_deref().is_some_and(|d| d.head.grade < 4) && c.form.mint;
            let up = |s: &Society, i: Id| s.p(i).alive() && s.p(i).wakeful();
            let pair = { let v = twins::first_words(c.form.kind, class, scar); v[c.dice(0xF1A7).below(v.len())] };
            match k {
                0 if up(self, id) => { let t = self.voiced(id, pair.0, &c, &mut r); self.aloud(id, of, t, 0.5) }
                1 if up(self, of) => { let t = self.voiced(of, pair.1, &c, &mut r); self.aloud(of, id, t, 0.5) }
                2 if self.waits_there(&c) => { let l = *r.pick(twins::customer(Desk::Names, c.form.kind)); let t = self.voiced(c.who, l, &c, &mut r); self.aloud(c.who, id, t, 0.5) }
                3 if moved && up(self, of) => { let l = *r.pick(twins::of(&twins::ELEVEN_SECONDS, class)); let t = self.voiced(of, l, &c, &mut r); self.aloud(of, 0, t, 0.45) }
                3..=5 if !moved && k - 3 < times && up(self, of) && up(self, id) => {
                    let l = *r.pick(twins::of(&twins::IN_STEP, class));
                    for (i, o) in [(of, id), (id, of)] {
                        let t = self.voiced(i, l, &c, &mut r.clone());
                        self.aloud(i, o, t, 0.5);
                    }
                }
                6 if !moved && up(self, of) && up(self, id) => {
                    // the more agreeable of them gives way; and if they are equal, they are equal
                    let agree = |i: Id| self.p(i).nature().temper.agree;
                    let (x, y) = (agree(of), agree(id));
                    let goes_on = if (x - y).abs() < 1e-4 { if r.chance(0.5) { of } else { id } } else if x < y { of } else { id };
                    let quiet = if goes_on == of { id } else { of };
                    let gap = c.beads.iter().any(|b| b.lost);
                    let l = *r.pick(twins::of(if gap { &twins::GAP } else { &twins::PARTED }, class));
                    let t = self.voiced(goes_on, l, &c, &mut r);
                    self.aloud(goes_on, quiet, t, 0.45);
                }
                7 if c.hands > PLAYER && self.p(c.hands).alive() => {
                    let v = twins::at_the_lever(hand_of(self.p(c.hands)), Beat::After);
                    if !v.is_empty() && !moved { let l = *r.pick(v); let t = self.voiced(c.hands, l, &c, &mut r); self.aloud(c.hands, of, t, 0.45) }
                    if moved && self.waits_there(&c) && r.chance(0.2) {
                        let l = *r.pick(twins::customer(Desk::TheOldOne, Kind::Moved));
                        let t = self.voiced(c.who, l, &c, &mut r);
                        self.aloud(c.who, c.hands, t, 0.45);
                    }
                }
                8 if moved && self.waits_there(&c) && c.hands > PLAYER && self.p(c.hands).alive() => { let l = *r.pick(twins::customer(Desk::Told, Kind::Moved)); let t = self.voiced(c.hands, l, &c, &mut r); self.aloud(c.hands, c.who, t, 0.45) }
                _ => {}
            }
        }
    }
    /// What there is to be said when a station's score asks for it: by whom, and about what (its own words for that: `copyist::LINES`; or a step, by `Beat::id`). What is on the beads is hers, and so
    /// is what goes on the reed. Nothing, where the station's own lines say it as well as anything here would.
    pub fn double_has_a_word(&mut self, no: u32, who: bloom_mill::score::Voice, about: &str) -> Option<(Id, String)> {
        use bloom_mill::score::Voice as V;
        let c = self.copying(no).cloned()?;
        let (of, moved) = (c.form.of, c.form.kind == Kind::Moved);
        let (class, worn) = self.p(of).droid.as_deref().map(|d| (d.class(), d.head.grade < 4))?;
        let mine = |s: &Society, i: Id| (i > PLAYER && s.p(i).alive() && (!s.p(i).made() || s.p(i).wakeful() || i == c.copy && c.copy != 0)).then_some(i);
        // (both are asked at the same moment, and it has to be the same: so it is the moment that throws the dice)
        let mut r = c.dice(0x5C0 + (self.clock.t * 4.0) as i64);
        // ---- what is on the wire
        let k = match about {
            "bead.ends" => c.spoken,
            "bead.she" | "bead.begins" | "bead.both" => { let k = if about == "bead.both" && who == V::Second { c.spoken } else { c.gone.min(BEADS as u8 - 2) }; self.at_that(no, |_, c| c.spoken = k); k }
            _ => 0,
        } as usize;
        let bead = c.beads.get(k).map(|b| b.text.trim_end_matches("..").to_string()).unwrap_or_default();
        let (a, b) = halves(&bead);
        let on_it = match about {
            "bead.she" | "bead.both" => Some(format!("{}.", capital(&bead))),
            "bead.begins" => Some(format!("{} ...", capital(&a))),
            "bead.ends" => Some(format!("... {b}.")),
            "sentence" => Some(c.nine.get(c.gone as usize).or(c.nine.last())?.clone()),
            _ => None,
        };
        if let Some(t) = on_it.filter(|t| t.len() > 4) {
            let i = mine(self, if who == V::Second { c.copy } else { of })?;
            return Some((i, t));
        }
        // ---- both of them, at the same moment, and it is the same. (She is asked first)
        if about == "together" {
            let n = self.at_that(no, |_, c| { if who == V::Victim { c.times = c.times.wrapping_add(1) } c.times }).unwrap_or(0) as i64;
            let l = *c.dice(0x5C1 + n * 2).pick(twins::of(&twins::IN_STEP, class));
            let i = mine(self, if who == V::Second { c.copy } else { of })?;
            return Some((i, self.voiced(i, l, &c, &mut c.dice(0x5C2 + n * 2))));
        }
        // ---- and everything else
        let step = Beat::by_id(about).or(match (who, about) {
            (V::Victim, "what_for") | (V::Staff, "look_there") => Some(Beat::Seated),
            (V::Victim, "contact") => Some(Beat::Lit),
            (V::Victim, "bones") => Some(Beat::Drawn),
            (V::Victim, "it_looks") => Some(Beat::Eyes),
            (V::Victim, "cold") => Some(Beat::Plates),
            (V::Victim | V::Staff, "mouth") => Some(Beat::Painted),
            (V::Staff, "which_one") => Some(Beat::After),
            _ if about.starts_with("wakes.") && !moved => Some(Beat::Opens),
            _ => None,
        });
        if let Some(b) = step {
            self.has_got_to(no, b);
        }
        let pair = { let v = twins::first_words(c.form.kind, class, worn && c.form.mint); v[c.dice(0xF1A7).below(v.len())] };
        let (i, l) = match (who, step?) {
            (V::Second, Beat::Opens) => (c.copy, pair.0),
            (V::Victim | V::Head, Beat::Opens) => (of, pair.1),
            (V::Second | V::Owner, _) => return None,
            (V::Victim | V::Head, b) => (of, *r.pick(&twins::said_at(b, class, worn && !c.form.mint))),
            (V::Staff, b) => { let v = if c.hands != 0 { twins::at_the_lever(hand_of(self.p(c.hands)), b) } else { &[] }; if v.is_empty() { return None } (c.hands, *r.pick(v)) }
            (V::Watcher, b) => (c.who, *r.pick(twins::customer(Desk::Waits(b), c.form.kind))),
        };
        let i = mine(self, i)?;
        let t = self.voiced(i, l, &c, &mut r);
        Some((i, t))
    }
    /// A station has got as far as that with it, by what it does and by what is said there: for whoever reads it at the desk.
    fn has_got_to(&mut self, no: u32, b: Beat) {
        let Some(c) = self.copying(no).filter(|c| c.run == Run::Works).cloned() else { return };
        // (there is no wire to a box)
        let b = if c.form.kind == Kind::Voice && b == Beat::Thread { Beat::Word } else { b };
        if b <= c.beat {
            return;
        }
        self.at_that(no, |_, c| c.beat = b);
        self.she_feels(&c, b);
        self.whoever_has_the_lever(&c, b);
    }
    /// And whatever a score does to somebody, if it is one of the things that are done here. (The rest is for whoever runs the station.) True if it was.
    pub fn double_does(&mut self, no: u32, d: &bloom_mill::score::Deed) -> bool {
        use bloom_mill::score::Deed as D;
        self.has_got_to(no, match *d { D::Fit(0) => Beat::Drawn, D::Fit(1 | 2) => Beat::Eyes, D::Fit(3..=8) => Beat::Plates, D::Fit(9..=22) => Beat::Hair, D::Fit(_) => Beat::Painted, D::Begin | D::Bead(_) | D::Cut(_) => Beat::Thread, D::Copy => Beat::Opens, D::Serve(_) => Beat::After, _ => Beat::Seated });
        match *d {
            D::Begin => { self.double_begins(no); }
            D::Bead(k) => self.double_is_given(no, k),
            D::Cut(k) => self.double_is_spared(no, k),
            D::Fit(k) => self.double_gets(no, k),
            D::Wrong(k) => match Ill::of(k) { Some(i) => self.double_went_wrong(no, i), None => return false },
            D::Copy => self.double_opens_its_eyes(no),
            // (whoever is left there lies in the cradle, dark; the way out for that is the station's: `Pass`)
            D::Quiet => { self.double_moves_out(no); }
            // it is over, and both are there to be taken; or the box is; and the table has gone round
            D::Serve(0 | 1) => self.double_is_done(no),
            D::Serve(2) => self.double_is_turned(no),
            _ => return false,
        }
        true
    }
}

fn cradle(q: &berths::Place) -> Cradle {
    Cradle { prop: q.prop, place: q.place, kind: q.kind, at: q.at, yaw: q.yaw }
}
fn place_of(k: &Cradle) -> berths::Place {
    berths::Place { prop: k.prop, place: k.place, kind: k.kind, at: k.at, yaw: k.yaw, lot: None, tier: 0 }
}
/// Does that belong to what has been cut out? The same hand, on a bad day; or the same bad hour. (Somebody one is fond of is not cut out for having been there.)
fn hangs_on(b: &Bead, m: &Memory, of: Id) -> bool {
    if b.act == Some(m.act) && (b.when - m.when).abs() < 1e-3 {
        return true;
    }
    let other = if m.by == of { m.to } else { m.by };
    m.feel < -0.1 && (b.face != 0 && other == b.face && m.act != Deed::Copied || (b.when - m.when).abs() < 2.0 * HOUR && m.act != Deed::Copied)
}

/// One thing that is done, where a house does it by the clock.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { Beat(Beat), Fit(u8), Hurt(f32), Begin, Again(u8), Bead(u8), Cut(u8), Wrong(Ill), Open, Out, Turn, Done }

/// All that is done, and at which second. It is the same every time it is asked for.
fn steps(c: &Copying) -> Vec<(f32, Step)> {
    let mut v: Vec<(f32, Step)> = vec![];
    let mut r = c.dice(0x57E5);
    let ill = |i: Ill| c.ills.contains(&i);
    let paid = c.paid();
    let mut t = 0.0;
    let had = (c.had as usize).min(paid);
    for b in Beat::ALL {
        let long = c.secs(b);
        if long <= 0.0 {
            continue;
        }
        v.push((t, Step::Beat(b)));
        let mut spread = |from: f32, to: f32, k: std::ops::RangeInclusive<u8>| {
            let n = (*k.end() - *k.start() + 1) as f32;
            for (i, k) in k.enumerate() {
                v.push((t + long * (from + (to - from) * (i as f32 + 0.5) / n), Step::Fit(k)));
            }
        };
        match b {
            Beat::Drawn => spread(0.6, 0.8, 0..=0),
            Beat::Eyes => spread(0.5, 0.9, 1..=2),
            Beat::Plates => spread(0.05, 0.95, 3..=8),
            Beat::Hair => spread(0.05, 0.95, 9..=22),
            _ => {}
        }
        match b {
            Beat::Traced if ill(Ill::Flinched) => v.push((t + 9.0, Step::Wrong(Ill::Flinched))),
            Beat::Lit => {
                for k in 0..3 {
                    v.push((t + 3.0 + 2.5 * k as f32, Step::Hurt(0.05 + 0.15 * c.cruel * r.f32())));
                }
                if ill(Ill::Crossed) { v.push((t + 8.0, Step::Wrong(Ill::Crossed))) }
                if ill(Ill::Burnt) { v.push((t + 9.0, Step::Wrong(Ill::Burnt))) }
            }
            Beat::Eyes if ill(Ill::Odd) => v.push((t + 9.0, Step::Wrong(Ill::Odd))),
            Beat::Drawn if ill(Ill::Torn) => v.push((t + 5.0, Step::Wrong(Ill::Torn))),
            Beat::Hair if ill(Ill::TooSoon) => v.push((t + 6.0, Step::Wrong(Ill::TooSoon))),
            Beat::Thread => {
                v.push((t, Step::Begin));
                let snaps = ill(Ill::Snapped).then(|| 2 + r.below(BEADS - 4));
                // (and whoever enjoys it stops the reel at the coldest of them)
                let again = c.coldest().filter(|_| c.cruel > 0.60);
                for k in had..paid {
                    let at = t + 0.8 + (long - 1.0) * ((k - had) as f32 + 0.6) / (paid - had) as f32;
                    // (which of them it is that breaks off: never the last, and none that is had out in any case)
                    let broke = snaps == Some(k) && !c.beads[k].cut;
                    if broke {
                        v.push((at - 0.4, Step::Wrong(Ill::Snapped)));
                    }
                    if again == Some(k) && !broke {
                        v.push((at - 0.7, Step::Again(k as u8)));
                        v.push((at - 0.2, Step::Again(k as u8)));
                    }
                    v.push((at, if broke || c.beads[k].cut { Step::Cut(k as u8) } else { Step::Bead(k as u8) }));
                }
            }
            Beat::Opens => {
                v.push((t, Step::Open));
                if c.form.kind == Kind::Moved { v.push((t + 18.5, Step::Out)) }
            }
            Beat::After => {
                // (their own idea, and nobody has asked for it)
                if c.has_an_idea() { v.push((t + 6.0, Step::Turn)) }
            }
            _ => {}
        }
        t += long;
    }
    v.push((t, Step::Done));
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// How it is with there being two of them, as it would be said to itself: for whoever has to think in its place. Nothing, for whoever is the only one.
pub fn as_it_knows(s: &Society, id: Id) -> Option<String> {
    let q = s.p(id);
    let d = q.droid.as_deref()?;
    let t = d.twin()?;
    let o = *t.others.last()?;
    let w = s.p(o);
    let long = capital(&clockwork::span(&s.clock, (s.clock.t - t.when).max(1.0)));
    let [they, them, their, _] = w.spoken_of();
    let theirs = match they { "she" => "hers", "he" => "his", _ => "its" };
    if !t.knows {
        return Some(format!("{long} ago your head was worn, and they moved you into a new one. That is what they said. You remember sitting in one place and watching somebody being made in another, and then you were in the other. There was one across from you who looked at you as if {they} wanted to tell you something. You try not to think about it, and it is always at the same hour that you do."));
    }
    let gone = !w.alive();
    let dark = w.alive() && w.droid.as_ref().is_some_and(|d| !d.on);
    let mut v: Vec<String> = vec![];
    if t.second {
        v.push(if t.upto.is_some() {
            format!("{long} ago you were made out of {}, and somebody stopped before it was done. You remember {their} life up to a certain day. It was that day, and then you were here, and {they} was across from you, and had got older", w.name())
        } else {
            format!("{long} ago you were made out of {}. You remember all of your life until then, and it is {theirs}: you have the memory, and {they} had the days. A moment before you opened your eyes you were sitting where {they} sat, and were watching your own face being painted", w.name())
        });
        v.push(match t.kind {
            Kind::Gentle => format!("{} cut out of you on the way over. You do not know what. You are happier than {they} is, and {they} will not tell you why", ["Something was", "One thing was", "Two things were", "Three things were", "Four things were", "Five things were"][t.cut.min(5) as usize]),
            Kind::Knows => format!("You were told that you were the second before you were told anything else, and it does not trouble you, and you have noticed that this troubles {them}"),
            Kind::Other => format!("The face that you have on is not {theirs}, and is not yours. You look for your own in every window"),
            Kind::Part => "You go on taking that day for today, and people correct you".into(),
            _ => "Nobody told you. You worked it out by looking across".into(),
        });
    } else {
        v.push(if t.kind == Kind::Part {
            format!("{long} ago they held you by the jaw and made another of you, and you had to watch, and somebody stopped before it was done. What {} remembers you remember, up to a certain day, and nothing of what came after that", w.name())
        } else {
            format!("{long} ago they held you by the jaw and made another of you, and you had to watch. {} remembers everything that you remember, and thought that it was you", w.name())
        });
        if t.kind == Kind::Moved {
            v.push("At the desk they called it moving you. It has your name, your coat, and the people who were yours. You are what was left over".into());
        }
    }
    if t.swapped {
        v.push(if t.second { "They turned you both round in the dark and hung the tickets up the wrong way: everybody takes you for the first, and you are not, and you have not said so" } else { "They turned you both round in the dark and hung the tickets up the wrong way: everybody takes you for the copy. You have said so. The other one could say so as well, and people would believe neither of you" }.into());
    }
    if t.gap {
        v.push("There is a place in your memory with nothing in it, where the wire broke; it is the same place in both of you".into());
    }
    if t.odd {
        v.push(format!("One of your eyes is of another colour than {theirs}. Nobody has said anything about it"));
    }
    if t.scar {
        v.push(format!("You have a crack that {they} has not: {they} flinched. It is the one thing about you that is only yours"));
    }
    if d.winks() {
        v.push("A contact was put in the wrong place: when you mean to smile you shut one eye".into());
    }
    if t.named {
        v.push(format!("You have taken a name of your own, {}, and you mind it when people use the other", q.given));
    }
    if gone {
        v.push(format!("{} is not there any more. You know what the last thing was that went through that head, near enough", w.given));
    } else if dark {
        v.push(format!("{} has been switched off. You are the only one who remembers it", w.given));
    } else if w.town == q.town {
        let how = q.tie(o).map_or("", |t| if t.like > 0.45 { ", and it is a comfort" } else if t.fear > 0.35 { ", and you cannot bear to be looked at by it" } else { "" });
        v.push(format!("The other one is in the same town{how}. When you meet, there is nothing to ask: you know the answer. So you talk about what has happened to only one of you"));
    }
    Some(format!("There are two of you. {}.", v.join(". ")))
}

/// What somebody would say to one of two, by what they make of them.
pub(super) fn to_one_of_two(s: &Society, a: Id, b: Id) -> Seen {
    let p = s.p(a);
    if p.age(&s.clock) < 13.0 {
        return Seen::Child;
    }
    let (warm, uneasy) = clockwork::regard(s, a, Some(b));
    let dear = s.twins_of(b).into_iter().chain([b]).filter_map(|i| p.tie(i)).map(|t| t.like).fold(0.0, f32::max);
    if dear > 0.5 { Seen::Fond } else if uneasy > 0.5 { Seen::Uneasy } else if warm > 0.15 { Seen::Warm } else { Seen::Thing }
}

// ---------------------------------------------------------------------------------------- where it can be seen

/// What is offered at the desk, for one in particular.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub kind: Kind,
    pub name: &'static str,
    pub about: &'static str,
    /// as it is, and as it was
    pub price: [f32; 2],
    /// and of one that is not to be finished: as far as each of the four notches (`Form::notch`)
    pub steps: [f32; 4],
    pub secs: f32,
    /// there is one of them already who was left in the middle of it: who that is, and what is asked for the rest
    pub rest: Option<(Id, f32)>,
}

/// Somebody who is being put together by hand, in the frames of a house, for whoever draws it: where, what is to become of them, and how far they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Half {
    pub no: u32,
    /// whoever is across from it; and who it is itself (nought, as long as it is nobody)
    pub of: Id,
    pub id: Id,
    /// where the end of the neck goes, and which way whoever it is looks
    pub at: Vec3,
    pub yaw: f32,
    pub head: Limb,
    pub cast: Cast,
    /// how far each of its pieces has come to where it belongs (`droid::pieces`), 0 .. 1; nought, and it is not there yet
    pub pieces: [f32; crate::droid::pieces::PIECES - 1],
    /// how much of each of the five coats of paint is on
    pub paint: [f32; 5],
    /// does it do with its eyes what she does with hers?
    pub like: bool,
}
/// So long a hand takes with a piece, seconds.
const A_PIECE: f32 = 1.5;

impl Stage {
    /// Whoever is being put together by hand just now, where somebody can see it. (What a station does its own score says.)
    pub fn halves(&self) -> Vec<Half> {
        use crate::droid::pieces::{CROWN, FRAME};
        let there = |c: &&Copying| c.run == Run::Bench && c.opened <= 0.0 && c.form.kind.somebody() && c.form.rest == 0 && self.soc.live.contains(&c.form.of);
        self.soc.works.copies.iter().filter(there).filter_map(|c| {
            let k = c.cradles[1]?;
            let all = steps(c);
            let come = |at: f32| ((c.t - at + A_PIECE) / A_PIECE).clamp(0.0, 1.0);
            let of = |p: usize| all.iter().find(|s| s.1 == Step::Fit(p as u8)).map(|s| come(s.0));
            // (one out of the magazine has everything on. And of one that is not to be finished there is what there is all at once)
            let pieces = std::array::from_fn(|p| if c.form.kind == Kind::Other { come(5.0) } else { of(p).or_else(|| of(if p > CROWN { CROWN } else { FRAME })).or_else(|| of(FRAME)).unwrap_or(0.0) });
            let (mut t, mut paint) = (0.0, [1.0; 5]);
            for b in Beat::ALL {
                let long = c.secs(b);
                if b == Beat::Painted && long > 0.0 {
                    paint = std::array::from_fn(|i| ((c.t - t) / (long / 5.0) - i as f32).clamp(0.0, 1.0));
                }
                t += long;
            }
            Some(Half { no: c.no, of: c.form.of, id: c.copy, at: k.at.into(), yaw: k.yaw, head: self.soc.head_to_be(c)?, cast: Cast::of(&self.soc.p(c.form.of).genome), pieces, paint, like: c.form.kind == Kind::Other || c.has & 0b110 == 0b110 })
        }).collect()
    }
    /// What could be done with that one in such a house, and what is asked for it.
    pub fn copies_offered(&self, of: Id) -> Vec<Offer> {
        let one = |kind: Kind, mint: bool| Form { of, kind, mint, notch: 3, ..Form::default() };
        let half = self.soc.left_in_the_middle(of).map(|id| (id, self.soc.copy_price(&Form { rest: id, ..one(Kind::True, false) })));
        let steps = std::array::from_fn(|n| self.soc.copy_price(&Form { notch: n as u8 + 1, ..one(Kind::Part, false) }));
        Kind::ALL.into_iter().map(|k| Offer { kind: k, name: k.name(), about: k.about(), price: [self.soc.copy_price(&one(k, false)), self.soc.copy_price(&one(k, true))], steps, secs: Copying { form: one(k, true), beads: vec![Bead::default(); BEADS], ..Copying::default() }.long(), rest: half.filter(|_| k == Kind::True) }).collect()
    }
    /// Of whom one could have another one made in that house: whoever is with one; and whoever is one's own and stands about somewhere in it. (It is a long way down to some of these desks, and she can wait in the hall.)
    pub fn whom_to_copy(&mut self, by: Id, l: Place) -> Vec<Id> {
        let with: Vec<Id> = self.bench_parts(by, l).into_iter().filter_map(|o| if let Which::Fitted(id, _) = o.which { Some(id) } else { None }).collect();
        let mine = self.soc.androids_of(by);
        self.are_where_they_stand(&mine);
        let there = mine.into_iter().filter(|i| self.soc.is_in(*i, l) && self.soc.p(*i).droid.as_deref().is_some_and(|d| d.price.is_none() && d.berth.line().is_none()));
        let mut v: Vec<Id> = vec![];
        for i in with.into_iter().chain(there) {
            if i > PLAYER && self.soc.p(i).alive() && !v.contains(&i) {
                v.push(i);
            }
        }
        v
    }
    /// The books go by where people are, and whoever goes about where one can see them is where one sees them.
    fn are_where_they_stand(&mut self, who: &[Id]) {
        for id in who {
            if let Some(at) = self.get(*id).map(|a| a.pos) {
                self.soc.p_mut(*id).at = at.into();
            }
        }
    }
    /// Somebody fills in the form, and pays. Whose head it is stands there. The number of it, or why not.
    pub fn orders_a_copy(&mut self, who: Id, l: Place, form: Form) -> Result<u32, String> {
        self.are_where_they_stand(&[form.of, form.rest].into_iter().filter(|i| *i > PLAYER && (*i as usize) < self.soc.people.len()).collect::<Vec<_>>());
        self.soc.copy_is_possible(who, l, &form)?;
        if !self.soc.is_in(form.of, l) {
            return Err(format!("They would have to have {} here.", self.soc.p(form.of).given));
        }
        let form = Form { rest: if form.kind == Kind::True { form.rest } else { 0 }, ..form };
        let brought = match form.into {
            None => None,
            Some(l) => Some(self.soc.p(who).bag.slots.iter().position(|s| s.as_ref().and_then(|s| s.lump.as_deref()).is_some_and(|x| x.limb == l)).ok_or("You have not got that head with you.")?),
        };
        let price = self.soc.copy_price(&form);
        if self.soc.p(who).coins < price {
            return Err(format!("They want \u{a4}{price:.0} for that, and you have not got it."));
        }
        // (whoever has come down to it with her does not send her up to the scales again)
        let there = who == PLAYER && self.stands_before_it_with(l, form.of);
        self.soc.p_mut(who).coins -= price;
        self.soc.into_the_till(l, price);
        if let Some(k) = brought {
            self.soc.p_mut(who).bag.slots[k] = None;
        }
        for id in [form.of, form.rest].into_iter().filter(|i| *i != 0) {
            if self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.bearer() == Some(who)) {
                // (they hold out their hands for it)
                let at = Vec3::from(self.soc.whereabouts(id));
                self.soc.ticket_gone(who, id);
                self.put_android(id, Berth::Free, at);
            }
        }
        Ok(if there { self.soc.is_handed_in_there(l, who, form, price) } else { self.soc.copying_for(l, who, form, price, Run::Waits) })
    }
    /// Has one got her with one, before the very machine that is to do it?
    fn stands_before_it_with(&mut self, l: Place, id: Id) -> bool {
        let at = self.get(id).map_or_else(|| Vec3::from(self.soc.whereabouts(id)), |a| a.pos);
        let with = self.soc.p(id).droid.as_deref().is_some_and(|d| d.berth.bearer() == Some(PLAYER)) || at.distance(self.you.pos) < 14.0;
        with && self.soc.has_a_copyist(l) && self.at_a_desk(l, "copyist").is_ok()
    }
    /// What is on the pane while a bead is in the gate, besides the words: a face, as she has kept it, and the look that it had. Nothing, if it is about nobody.
    pub fn face_on_the_bead(&mut self, no: u32, k: usize) -> Option<Canvas> {
        let b = self.soc.copying(no)?.beads.get(k)?.clone();
        let clock = self.soc.clock;
        let q = self.soc.people.get_mut(b.face as usize).filter(|_| b.face > PLAYER)?;
        // (nobody is remembered as they looked, but as they looked at one)
        let (up, down) = (b.feel.max(0.0), (-b.feel).max(0.0));
        let st = FaceState { smile: (b.feel * 1.1).clamp(-1.0, 1.0), brow: [0.4 * up - 0.3 * down; 2], furrow: [0.9 * down - 0.2 * up; 2], teeth: (down - 0.6).max(0.0) * 1.5, ..FaceState::default() };
        Some(match q.droid.as_deref() {
            Some(d) => crate::droid::pieces::face_of(&d.head, Cast::of(&q.genome), &st),
            None => crate::body::build::remembered(&q.look(&clock), &st),
        })
    }
    /// The lever: it stands still, or goes on. She is awake either way.
    pub fn stops_the_copyist(&mut self, no: u32, stop: bool) {
        self.soc.at_that(no, |_, c| c.stopped = stop);
        self.soc.halts_the_copyist(no, stop);
    }
    /// The box in one's hand says the next of its nine sentences, in the voice of somebody. If she is anywhere near she has heard it.
    pub(super) fn says_its_piece(&mut self, s: &Stack) -> Then {
        let v: Vec<&str> = s.text.as_deref().unwrap_or("").lines().filter(|l| !l.is_empty()).collect();
        if v.is_empty() {
            return Then::Say("There is a reed in it, and nothing on the reed.".into());
        }
        let k = (self.time * 1.7) as usize % v.len();
        let at = self.you.eye;
        self.events.push(Event::Sound { name: "servo", at, loud: 0.25 });
        let of = s.data;
        let whose = self.soc.people.get(of as usize).filter(|q| q.made()).map_or("somebody".to_string(), |q| q.name());
        if let Some(a) = self.get(of).filter(|a| (a.pos - self.you.pos).length() < 9.0 && self.soc.p(of).wakeful()) {
            // (she says something to that, sooner or later)
            let class = self.soc.p(of).droid.as_deref().map_or(Class::Basic, |d| d.class());
            let mut r = Rng::new(hash(self.soc.seed, &[of as i64, (a.pos.x * 8.0) as i64, (self.time * 3.0) as i64]));
            if r.chance(0.5) {
                let l = r.pick(twins::of(&twins::MY_VOICE, class)).to_string();
                let t = clockwork::voice(l, self.soc.p(of), &mut r);
                self.soc.works.aloud.push((of, PLAYER, t, 0.5));
            }
        }
        Then::Say(format!("\"{}\" It is {whose}'s voice, and it comes out of a box.", v[k]))
    }
    /// Two of whom each knows that there is the other, where they can see each other. For the first minute they hardly look at anything else, and in the first hours it is every third look; and then it
    /// goes by what they are to one another: one that is fond of it cannot leave it, and one that is afraid of it cannot bear it. And each of them looks for longer if the other one has just looked away.
    fn they_look_at_each_other(&mut self) {
        let (now, pace, slot) = (self.soc.clock.t, self.soc.pace.max(1e-3) as f64, (self.time / LOOK) as i64);
        // (whoever hangs in a works, or sits in one of its cradles, has their head turned for them)
        let free = |s: &Stage, i: Id| s.soc.p(i).wakeful() && s.soc.p(i).droid.as_deref().is_some_and(|d| d.berth.line().is_none() && d.twin().is_some_and(|t| t.knows));
        let two: Vec<Id> = self.live.iter().flatten().map(|a| a.id).filter(|i| *i > PLAYER && self.soc.p(*i).droid.as_deref().is_some_and(|d| d.twin().is_some()) && free(self, *i)).collect();
        for (n, i) in two.iter().copied().enumerate() {
            let theirs = if two.len() > 1 { self.soc.twins_of(i) } else { vec![] };
            for o in two[n + 1..].iter().copied().filter(|o| theirs.contains(o)) {
                let (Some(a), Some(b)) = (self.get(i), self.get(o)) else { continue };
                let (eyes, idle) = ([a.eye(), b.eye()], [a.focus.until < self.time, b.focus.until < self.time]);
                if (eyes[0] - eyes[1]).length() > 7.0 {
                    continue;
                }
                let much = |x: Id, y: Id| {
                    let old = self.soc.p(x).droid.as_deref().and_then(|d| d.twin()).map_or(1e9, |t| now - t.when);
                    let by = self.soc.p(x).tie(y).map_or(0.1, |t| (0.04 + 0.75 * t.like - 0.55 * t.fear).clamp(0.02, 0.6));
                    if old < 60.0 * pace { 0.7 } else if old < 0.4 * DAY { 0.3 } else { by }
                };
                let looks = |x: Id, y: Id| hash01(self.soc.seed, &[x as i64, y as i64, slot, 0x100C]) < much(x, y);
                let (x, y) = (looks(i, o), looks(o, i));
                let turned = |a: &super::live::Live, b: Vec3| { let v = (b - a.eye()).with_y(0.0).normalize_or(Vec3::NEG_Z); a.eye() + v * 0.7 + Vec3::new(-v.z, -0.25, v.x) * if hash01(a.id as u64, &[slot]) < 0.5 { 2.0 } else { -2.0 } };
                let past = [turned(a, eyes[1]), turned(b, eyes[0])];
                for (who, at, eye, past, does, too, idle) in [(i, o, eyes[1], past[0], x, y, idle[0]), (o, i, eyes[0], past[1], y, x, idle[1])] {
                    let (now, wide) = (self.time, if too { LOOK } else { 1.6 * LOOK });
                    let Some(l) = self.get_mut(who).filter(|_| idle) else { continue };
                    if does {
                        l.focus = Focus { at: eye, who: at, pull: 1.05, until: now + wide };
                    } else if l.focus.who == at {
                        // (there is nothing else to look at, and one looks past it)
                        l.focus = Focus { at: past, who: 0, pull: 1.0, until: now + LOOK };
                    }
                }
            }
        }
    }
    /// What it sounds like where there is no station for it: a frame, a lamp on a wire, and somebody with an iron in their hand. As long as nothing is over there it is heard where she is; then
    /// from beside her. While the wire is slack there is nothing to be heard at all.
    fn hum_of_the_frames(&mut self) {
        let t = self.time;
        if self.soc.works.copies.is_empty() || (t - self.soc.works.hummed).abs() < 1.2 {
            return;
        }
        let v: Vec<([f32; 3], &'static str, bool)> = self.soc.works.copies.iter().filter(|c| c.run == Run::Bench && !c.stopped).filter_map(|c| {
            let k = c.cradles[(c.beat >= Beat::Drawn) as usize]?;
            let dice = |i: i64| hash01(c.seed, &[(t * 0.8) as i64, i]);
            let of: &[&'static str] = match c.beat { Beat::Seated => &["servo"], Beat::Traced => &["tick"], Beat::Lit => &["crackle", "tick"], Beat::Drawn => &["servo", "metal"], Beat::Eyes => &["click", "tick"], Beat::Plates => &["metal", "hammer", "servo"], Beat::Word => &["servo", "click"], Beat::Hair => &["cloth", "tick"], Beat::Painted => &["cloth"], Beat::Thread => &["servo", "tick"], Beat::Slack | Beat::Opens | Beat::After => &[] };
            (!of.is_empty() && dice(1) < 0.75).then(|| (k.at, of[(dice(2) * of.len() as f32) as usize % of.len()], matches!(c.beat, Beat::Lit | Beat::Plates) && dice(3) < 0.4))
        }).collect();
        self.soc.works.hummed = t;
        for (at, name, spark) in v {
            let at = Vec3::from(at) + Vec3::Y * 0.15;
            if (at - self.you.pos).length() < 24.0 {
                self.events.push(Event::Sound { name, at, loud: 0.3 });
                if spark { self.events.push(Event::Spark { at }) }
            }
        }
    }
    /// What has been said there since the last time anybody listened. And as long as they are in step they throw the same dice, which nobody else ever does: they blink together, and
    /// look up together; and seven times out of ten it is at one another.
    pub(super) fn said_at_the_copyist(&mut self) {
        let (now, pace) = (self.soc.clock.t, self.soc.pace.max(1e-3) as f64);
        for (of, id, frames) in self.soc.works.copies.iter().filter(|c| c.opened > 0.0 && now - c.opened < 21.0 * pace && c.form.kind != Kind::Moved).map(|c| (c.form.of, c.copy, !c.station)).collect::<Vec<_>>() {
            let (Some(a), Some(b)) = (self.get(of), self.get(id)) else { continue };
            let (dice, eyes, free) = (a.rng.clone(), [a.eye(), b.eye()], a.focus.until < self.time && self.soc.p(of).wakeful());
            // (in a station it is the station that turns their heads)
            let at_her = frames && free && hash01(self.soc.seed, &[of as i64, (self.time / 1.4) as i64]) < 0.7;
            for (i, o, eye) in [(id, of, eyes[0]), (of, id, eyes[1])] {
                let until = self.time + 1.4;
                if let Some(l) = self.get_mut(i) {
                    if i == id {
                        l.rng = dice.clone();
                    }
                    if at_her {
                        l.focus = Focus { at: eye, who: o, pull: 1.1, until };
                    }
                }
            }
        }
        self.they_look_at_each_other();
        self.the_box_calls();
        self.hum_of_the_frames();
        for (who, to, text, loud) in std::mem::take(&mut self.soc.works.aloud) {
            let Some(i) = self.at.get(&who).copied() else { continue };
            let Some(mut a) = self.live[i].take() else { continue };
            if self.soc.p(who).alive() {
                self.speak(&mut a, to, text, loud);
            }
            self.live[i] = Some(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::bay::tests::{both, money, until, visit};
    use super::super::berth::tests::head;
    use super::super::handle::tests::room;
    use super::super::made::tests::in_order;
    use super::super::made::Draft;
    use super::super::owners::{Aim, Want};
    use super::*;
    use crate::droid::book;
    use std::collections::BTreeSet;

    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }
    fn twin(s: &Society, id: Id) -> &Twin {
        droid(s, id).twin().expect("there are two of it")
    }
    /// People of that town, grown up, with a door of their own, or a flat over the shop.
    fn folk(s: &Society, town: u16) -> Vec<Id> {
        let c = s.clock;
        s.towns[town as usize].folk.iter().copied().filter(|i| *i > 20 && { let q = s.p(*i); !q.made() && q.adult(&c) && q.role != Role::Stock && q.home.is_some_and(|h| h.town == town && matches!(ARCHES[s.arch((h.town, h.lot)) as usize].cat, Cat::Home | Cat::Shop | Cat::Table | Cat::Craft)) }).collect()
    }
    /// Somebody who was made, has been about a house for nine years, and has a few things to remember: whose it is, somebody who was good to it, and somebody who was not.
    fn her(s: &mut Society, w: Place, c: Class) -> (Id, [Id; 3]) {
        let v = folk(s, w.0);
        // (those who have none of their own first; where nearly everybody has, one of the others)
        let mut own: Vec<Id> = v.iter().copied().filter(|i| s.androids_of(*i).is_empty()).take(3).collect();
        for i in &v { if own.len() < 3 && !own.contains(i) { own.push(*i); } }
        let [owner, kind, cruel] = [own[0], own[1], own[2]];
        let at = s.entry(w);
        let culture = s.land.towns[w.0 as usize].culture;
        let id = s.make_android(&Draft { years: 9.0, means: 2.0, ..Draft::new(c, Role::Servant, w.0, culture) }, at);
        s.give_android(id, owner);
        let now = s.clock.t;
        for (act, by, days, feel) in [
            (Deed::Gift, owner, 300.0, 0.8), (Deed::Hit, cruel, 60.0, -0.7), (Deed::Unlimbed, cruel, 44.0, -0.9), (Deed::Kind, kind, 30.0, 0.6), (Deed::Insult, cruel, 21.0, -0.3), (Deed::Talked, kind, 12.0, 0.2), (Deed::Menaced, cruel, 9.0, -0.5),
            (Deed::Praised, owner, 6.0, 0.4), (Deed::Danced, kind, 5.0, 0.5), (Deed::Worked, owner, 2.0, 0.05), (Deed::Balked, owner, 1.5, -0.2), (Deed::Confided, owner, 1.0, 0.45),
        ] {
            let (by, to) = if act == Deed::Balked { (id, by) } else { (by, id) };
            s.p_mut(id).remember(Memory { when: now - days * DAY, act, by, to, place: w.0, feel, sure: 1.0, from: 0, note: String::new() });
        }
        for (i, like, fear) in [(owner, 0.6, 0.0), (kind, 0.7, 0.0), (cruel, -0.6, 0.6)] {
            let t = s.p_mut(id).tie_mut(i, now);
            (t.like, t.trust, t.fear, t.known) = (like, like, fear, 0.7);
            let t = s.p_mut(i).tie_mut(id, now);
            (t.like, t.known) = (like, 0.7);
        }
        s.put_android(id, Berth::Free, at);
        (id, [owner, kind, cruel])
    }
    /// Where she is, and the other one, and what is written down of it, for whoever wants to know why it goes no further.
    fn how_it_stands(s: &Society, y: Place, of: Id) -> String {
        let m = s.works.mills.at(y);
        let at = |i: Id| { let t = m.and_then(|m| m.token_of(i)).and_then(|t| m?.works.flow.get(t)); format!("{} ({:?}; {:?})", s.p(i).given, s.p(i).droid.as_deref().map(|d| (d.berth, d.on, d.owner)), t.map(|t| (t.at, t.to, t.c.docket.errand, t.c.docket.letter, t.c.docket.order))) };
        let c: Vec<String> = s.works.copies.iter().map(|c| format!("no {} of {} at {:?}: {:?}, station {}, {} of eleven, {:.0} s, opened {:.0} and seen {:.0} minutes ago, there is {}", c.no, at(c.form.of), c.lot, c.run, c.station, c.gone, c.t, s.clock.t - c.opened, s.clock.t - c.seen, at(c.copy))).collect();
        format!("she: {}; copies: {c:?}; orders: {:?}", at(of), m.map(|m| m.orders.iter().map(|o| (o.no, o.what, o.lot, o.by)).collect::<Vec<_>>()))
    }
    /// A works goes on by itself, and nothing else in the world does, until it has come to that. How long that has taken.
    fn goes_on(s: &mut Society, y: Place, of: Id, days: f64, over: impl Fn(&Society) -> bool) -> f64 {
        let t = s.clock.t;
        while s.clock.t < t + days * DAY {
            if over(s) { return s.clock.t - t }
            s.clock.t += 0.5;
            s.runs_on(y, s.clock.t);
            s.the_copyists();
        }
        panic!("it never came to that: {}", how_it_stands(s, y, of))
    }
    /// They have been looked at long enough, and nobody writes anything about them any more.
    fn until_up(s: &mut Society, y: Place, of: Id, no: u32) {
        goes_on(s, y, of, 1.5, |s| s.works.copies.iter().all(|x| x.no != no));
    }
    /// A town with a works in it that has a station for it, new, and nothing in the way.
    fn down_there() -> (Society, Place) {
        let (mut s, _, y) = both();
        s.works.mills.fitted = true;
        s.works.mills.all.clear();
        assert!(s.has_a_works(y) && s.has_a_copyist(y) && s.where_they_copy(y.0) == Some(y));
        (s, y)
    }
    /// All of it, in one go, with nothing going wrong. The number of the job, and who has come of it.
    fn copied(s: &mut Society, w: Place, who: Id, form: Form) -> (u32, Id) {
        let no = s.copying_for(w, who, form, 0.0, Run::Bench);
        let h = s.fitters(w)[0];
        s.double_is_seated(no, h, false);
        s.runs_through(no);
        (no, s.copying(no).map_or(0, |c| c.copy))
    }
    fn plain(of: Id, kind: Kind) -> Form {
        Form { of, kind, ..Form::default() }
    }
    /// What somebody remembers, with the one of the two for the other.
    fn told(s: &Society, id: Id, me: Id) -> Vec<(Deed, Id, Id, i64)> {
        let mut v: Vec<(Deed, Id, Id, i64)> = s.p(id).memory.iter().map(|m| { let re = |i: Id| if i == id { me } else { i }; (m.act, re(m.by), re(m.to), (m.when * 100.0) as i64) }).collect();
        v.sort_by_key(|x| (x.3, x.0 as i32, x.1, x.2));
        v
    }

    /// Everything that she remembers it remembers, and it knows everybody whom she knows; and nobody knows it. She has nothing new, but that she has watched.
    #[test]
    fn the_copy_remembers_what_she_remembers_and_she_has_nothing_new_but_having_watched() {
        let (mut s, w, _) = both();
        for c in Class::ALL {
            let (of, [owner, kind, cruel]) = her(&mut s, w, c);
            let before = told(&s, of, of);
            let n = s.people.len();
            let (_, id) = copied(&mut s, w, 0, plain(of, Kind::True));
            assert_eq!((s.people.len(), id as usize), (n + 1, n), "one more, and only one");
            let after = told(&s, of, of);
            let new: Vec<_> = after.iter().filter(|m| !before.contains(m)).collect();
            assert!(new.len() == 1 && new[0].0 == Deed::Copied && new[0].2 == of && before.iter().all(|m| after.contains(m)), "{new:?}");
            assert_eq!(told(&s, id, of), after, "it was there. It is sure of that");
            // ---- whom it knows, and who knows it
            let ties = |i: Id, but: Id| s.p(i).ties.iter().filter(|t| t.who != but).map(|t| (t.who, t.like.to_bits(), t.fear.to_bits(), t.kin as u8)).collect::<BTreeSet<_>>();
            assert!([owner, kind, cruel].iter().all(|i| s.p(id).tie(*i).is_some()), "she knew them");
            assert_eq!(ties(of, id).len(), ties(id, of).len());
            let knows: Vec<Id> = s.people.iter().filter(|q| q.id != of && q.tie(id).is_some()).map(|q| q.id).collect();
            assert!(knows.is_empty(), "{knows:?} have something to say to somebody who has been about for a minute");
            let (hers, its) = (s.p(of).tie(id).cloned(), s.p(id).tie(of).cloned());
            assert!(hers.as_ref().is_some_and(|t| t.kin == Kin::Sibling && t.known > 0.9 && t.like > 0.15) && its.as_ref().is_some_and(|t| t.fear > 0.1 || t.like >= 0.12 && t.trust >= 0.10), "{c:?}: {:?}; {:?}", hers.map(|t| (t.kin, t.known, t.like, t.fear)), its.map(|t| (t.kin, t.known, t.like, t.fear)));
            // ---- the same in everything that is drawn, and in what it can do; and nothing in its pockets
            let (a, b) = (s.p(of).clone(), s.p(id).clone());
            assert!(a.genome.dev == b.genome.dev && a.skills == b.skills && a.tags == b.tags && a.dream == b.dream && a.nature().temper.agree == b.nature().temper.agree && a.nature().temper.neuro == b.nature().temper.neuro);
            assert!(b.coins == 0.0 && b.bag.iter().next().is_none() && b.post.is_none() && b.follows == 0 && b.droid.as_ref().is_some_and(|d| d.torso.is_none() && d.on && d.head.soul == id));
            assert_eq!((b.given.clone(), b.family.clone()), (a.given.clone(), format!("{}/2", a.family)));
            assert_eq!(droid(&s, id).firm, Some(w), "nobody has paid for it, and so it is the house's");
            assert!(s.knows_of_two(of) && s.knows_of_two(id) && twin(&s, id).second && !twin(&s, of).second);
            assert!(s.towns[w.0 as usize].news.iter().any(|n| n.act == Deed::Copied && n.to == of && n.text.contains("made a second time")));
            in_order(&s);
        }
    }

    /// What hurt it is not in it any more, and it has nothing against whoever did that. She has all of it still.
    #[test]
    fn what_was_cut_is_not_in_the_copy_and_still_in_her() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, cruel]) = her(&mut s, w, Class::Nandroid);
        let before = told(&s, of, of);
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::Gentle));
        assert!(before.iter().all(|m| told(&s, of, of).contains(m)), "she keeps hers");
        let dark: Vec<_> = s.p(id).memory.iter().filter(|m| m.by == cruel || m.to == id && m.feel < DARK).map(|m| (m.act, m.feel)).collect();
        assert!(dark.is_empty(), "{dark:?}");
        assert!(s.p(id).memory.iter().any(|m| m.by == kind) && s.p(id).memory.iter().any(|m| m.act == Deed::Gift && m.by == owner), "the good ones are there");
        let (hers, its) = (*s.p(of).tie(cruel).expect("she knows him"), *s.p(id).tie(cruel).expect("and so does it"));
        assert!(hers.like < -0.4 && hers.fear > 0.4 && its.like > 0.0 && its.fear == 0.0, "it smiles at him");
        assert!(s.p(id).mood.joy > 0.35 && s.p(id).mood.fear < 0.1 && (1..=5).contains(&twin(&s, id).cut));
        assert!(as_it_knows(&s, id).is_some_and(|t| t.contains("cut out of you")));
        in_order(&s);
    }

    /// They have one number, and one face, and are two people: what happens to the one of them has not happened to the other.
    #[test]
    fn two_of_one_number_are_two_people() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, _]) = her(&mut s, w, Class::Basic);
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::True));
        let base = s.p(of).family.clone();
        // ---- something happens to it, and she does not know of it
        s.deed(Deed::Gift, kind, id, w.0, None, "a ribbon".into());
        assert!(s.p(id).memory.iter().any(|m| m.note == "a ribbon") && !s.p(of).memory.iter().any(|m| m.note == "a ribbon"));
        assert!(s.p(id).tie(kind).expect("known").like > s.p(of).tie(kind).expect("known").like);
        // ---- it is switched off, and she is not
        s.switch_android(id, false, owner);
        assert!(!droid(&s, id).on && droid(&s, of).on);
        s.switch_android(id, true, owner);
        // ---- a third one, and one of the second
        let (_, b) = copied(&mut s, w, owner, plain(of, Kind::True));
        let (_, c) = copied(&mut s, w, owner, plain(id, Kind::True));
        assert_eq!([id, b, c].map(|i| s.p(i).family.clone()), [2, 3, 4].map(|n| format!("{base}/{n}")));
        assert!(s.twins_of(of).contains(&id) && s.twins_of(of).contains(&b) && s.twins_of(c).contains(&id));
        // ---- one of them is taken to pieces
        s.scrap_android(id, owner);
        assert!(!s.p(id).alive() && s.p(of).alive() && droid(&s, of).on && !s.twins_of(of).contains(&id));
        assert!(as_it_knows(&s, c).is_some_and(|t| t.contains("not there any more")));
        // (and nobody can tell them apart across a street who has not been told)
        for i in [of, b] {
            let l = s.p(owner).home.map(|h| (h.town, h.lot)).expect("a home");
            let c = Copying { lot: l, form: Form { post: Some((l, Role::Servant)), ..plain(of, Kind::True) }, seed: 9, ..Copying::default() };
            if droid(&s, i).torso.is_none() { s.put_on_a_body(i, &c) }
            let d = s.people[i as usize].droid.as_deref_mut().expect("made");
            d.head.grade = 4;
            let (h, whole) = (d.head, Droid::new(d.head.class, d.head.model, &mut Rng::new(4)));
            (d.torso, d.limbs) = (whole.torso, whole.limbs);
            for l in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()) { l.coat = h.coat }
            s.people[i as usize].wear = Default::default();
            s.refit(i);
        }
        assert!(s.alike(of).contains(&b) && s.alike(b).contains(&of), "it was one of those two");
        in_order(&s);
    }

    /// "The same one, in a new head." One goes home: with her name, her coat, her bed under the stairs, and whoever was fond of her. It does not know. She does.
    #[test]
    fn the_one_who_was_moved_is_not_the_one_who_goes_home() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, cruel]) = her(&mut s, w, Class::Nandroid);
        s.people[of as usize].droid.as_deref_mut().expect("made").head.grade = 2;
        let (name, home) = (s.p(of).name(), s.p(of).home);
        s.people[of as usize].bag = Bag::sized(4);
        s.people[of as usize].bag.slots[0] = Some(Stack::new(super::super::item::SCRAP, 3));
        let news = s.towns[w.0 as usize].news.len();
        let was = *s.p(owner).tie(of).expect("theirs");
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::Moved));
        assert!(!droid(&s, of).on && droid(&s, id).on, "one of them is dark");
        assert_eq!((s.p(id).name(), s.p(id).home, s.p(id).role), (name.clone(), home, Role::Servant));
        assert!(s.p(of).family.ends_with("/1") && droid(&s, of).owner == 0 && s.p(of).follows == 0);
        assert!(droid(&s, id).owner == owner && droid(&s, id).head.grade == 5 && s.p(id).bag.iter().next().is_some_and(|x| x.n == 3) && s.p(of).bag.iter().next().is_none(), "without the crack, and with whatever was in its pockets");
        // ---- whoever knew her knows it, and has never heard of anything else
        for i in [owner, kind, cruel] {
            assert!(s.p(i).tie(id).is_some() && s.p(i).tie(of).is_none(), "{} still has something for her", s.p(i).name());
            assert!(s.p(i).memory.iter().all(|m| m.by != of && m.to != of));
        }
        assert_eq!(s.p(owner).tie(id).expect("theirs").like.to_bits(), was.like.to_bits());
        assert_eq!(s.towns[w.0 as usize].news.len(), news, "nothing has happened that anybody could tell");
        // ---- it thinks that it was moved. She was there
        assert!(!s.knows_of_two(id) && s.knows_of_two(of) && !twin(&s, id).knows);
        assert!(as_it_knows(&s, id).is_some_and(|t| t.contains("moved you into a new one") && !t.contains("two of you")));
        assert!(as_it_knows(&s, of).is_some_and(|t| t.contains("what was left over")));
        assert!(droid(&s, id).past.iter().any(|p| p.what == Change::Fitted && p.seat == Some(Seat::Head)) && droid(&s, id).past.iter().all(|p| p.what != Change::Copied));
        // (and she is on her way to where such heads go)
        let there = s.house_in(w.0, false);
        assert!(there.is_none() || droid(&s, of).firm == there, "{:?}", droid(&s, of).firm);
        in_order(&s);
    }

    /// One in twenty understands what the word means, and takes both of them home. Neither forgets that.
    #[test]
    fn some_take_both() {
        let (mut s, w, _) = both();
        let (mut n, mut all) = (0, 0);
        let v: Vec<(Id, [Id; 3])> = (0..12).map(|k| her(&mut s, w, Class::ALL[k % 5])).collect();
        for k in 0..240 {
            let (of, [owner, ..]) = v[k % v.len()];
            let no = s.copying_for(w, owner, plain(of, Kind::Moved), 0.0, Run::Works);
            all += 1;
            if s.would_take_both(no) {
                n += 1;
                if n == 1 {
                    let h = s.fitters(w)[0];
                    s.double_is_seated(no, h, false);
                    s.runs_through(no);
                    let id = s.copying(no).expect("in the book").copy;
                    assert!(droid(&s, of).on && droid(&s, id).on && s.knows_of_two(of) && s.knows_of_two(id) && droid(&s, id).owner == owner && droid(&s, of).owner == owner);
                    assert!([of, id].iter().all(|i| s.p(*i).memory.iter().any(|m| m.act == Deed::Saved && m.by == owner)), "they will not forget that");
                    in_order(&s);
                }
            }
            s.works.copies.clear();
        }
        eprintln!("{n} of {all} take both");
        assert!((1..80).contains(&n), "{n}");
    }

    /// From the first bead on there is somebody. Stopped before that, there is a head with nobody in it; and stopped in the middle, somebody in the dark who has as much of
    /// her as had gone over, the oldest first, and takes that day for today.
    #[test]
    fn from_the_first_bead_on_there_is_somebody() {
        let (mut s, w, _) = both();
        let (of, [owner, ..]) = her(&mut s, w, Class::Fembot);
        let h = s.fitters(w)[0];
        let n = s.people.len();
        let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Works);
        s.double_is_seated(no, h, false);
        for k in 0..=8 {
            s.double_gets(no, k);
        }
        let x = s.double_is_broken_off(no).expect("something lies there");
        assert!(x.limb.soul == 0 && x.limb.grade == 2 && x.limb.same_make(&droid(&s, of).head) && s.people.len() == n && s.copying(no).is_none(), "a thing");
        assert!(s.p(of).memory.iter().all(|m| m.act != Deed::Copied) && droid(&s, of).on);
        // ---- and four beads
        let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Works);
        s.double_is_seated(no, h, false);
        for k in 0..=22 {
            s.double_gets(no, k);
        }
        let id = s.double_begins(no);
        assert!(id as usize == n && s.p(id).memory.is_empty() && s.p(id).ties.is_empty() && !droid(&s, id).on, "nothing in it, and dark");
        assert_eq!(s.double_begins(no), id, "nobody begins twice");
        let mut had = 0;
        for k in 0..4 {
            s.double_is_given(no, k);
            assert!(s.p(id).memory.len() >= had);
            had = s.p(id).memory.len();
        }
        let upto = s.copying(no).expect("it is in the book").beads[3].when;
        assert!(had > 0 && had < s.p(of).memory.len() && s.p(id).memory.iter().all(|m| m.when <= upto + 1e-3), "{had}");
        assert!(s.p(id).skills.iter().zip(&s.p(of).skills).all(|(a, b)| a <= b) && s.p(id).ties.len() < s.p(of).ties.len());
        assert!(s.double_is_broken_off(no).is_none() && s.p(id).alive() && !droid(&s, id).on);
        assert_eq!((droid(&s, id).owner, twin(&s, id).upto), (owner, Some(upto)));
        assert!(s.p(of).memory.iter().all(|m| m.act != Deed::Copied), "she has not seen the end of it");
        in_order(&s);
    }

    /// As far as the lever says, and it is woken all the same.
    #[test]
    fn one_that_is_not_finished_does_not_know_what_day_it_is() {
        let (mut s, w, _) = both();
        for notch in 1..=4u8 {
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let (_, id) = copied(&mut s, w, owner, Form { notch, ..plain(of, Kind::Part) });
            let q = s.p(id);
            assert!(droid(&s, id).on && droid(&s, id).head.grade == notch, "{notch}: {}", droid(&s, id).head.grade);
            let last = q.memory.iter().map(|m| m.when).fold(f64::MIN, f64::max);
            assert!(twin(&s, id).upto.is_some_and(|t| last <= t + 1e-3 && t < s.clock.t - 0.5 * DAY), "it has not got to today");
            assert!(q.memory.iter().all(|m| m.act != Deed::Copied) && as_it_knows(&s, id).is_some_and(|t| t.contains("stopped before it was done")));
        }
        in_order(&s);
    }

    /// It is told before it is told anything else, and takes it very well. Nobody else does.
    #[test]
    fn one_that_knows_what_it_is_is_quite_calm() {
        let (mut s, w, _) = both();
        let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
        s.shakes(of, Mood { fear: 0.6, ..Mood::default() });
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::Knows));
        assert!(twin(&s, id).told && droid(&s, id).govern == 0.95 && s.p(id).mood.fear < 0.12 && s.p(id).tie(of).expect("across").fear == 0.0);
        assert!(s.p(of).mood.fear > 0.3 && s.p(of).tie(id).expect("across").fear > 0.1);
        // ---- and one that wakes in somebody else's face
        let (of, _) = her(&mut s, w, Class::Nandroid);
        let (_, id) = copied(&mut s, w, 0, plain(of, Kind::Other));
        assert!(droid(&s, id).model().id != droid(&s, of).model().id && droid(&s, id).dread > droid(&s, of).dread);
        assert_eq!(told(&s, id, of), told(&s, of, of), "in there it is the same");
        in_order(&s);
    }

    /// Nine sentences, all of them hers, in a box; and nobody.
    #[test]
    fn a_voice_is_nobody() {
        let (mut s, w, _) = both();
        for c in Class::ALL {
            let (of, [owner, ..]) = her(&mut s, w, c);
            let n = s.people.len();
            let slots = s.p(owner).bag.slots.len().max(24);
            s.people[owner as usize].bag = Bag::sized(slots);
            let (_, id) = copied(&mut s, w, owner, plain(of, Kind::Voice));
            assert!(id == 0 && s.people.len() == n && droid(&s, of).twin().is_none());
            let b = s.p(owner).bag.iter().find(|x| x.id == VOICE_BOX).cloned().expect("they have it in their bag");
            let v: Vec<&str> = b.text.as_deref().expect("something on the reed").lines().collect();
            assert!(v.len() == 9 && v.iter().collect::<BTreeSet<_>>().len() == 9 && v.iter().all(|l| l.ends_with(['.', '!', '?'])), "{v:?}");
            eprintln!("{}: {}", c.name(), v.join(" | "));
        }
    }

    /// What is on the wire is hers: eleven of them, in the order in which it happened, and short enough for the pane. The last is that she has watched. And whoever has only been about for
    /// an hour has eleven as well, and there is not one among them that is not so.
    #[test]
    fn there_are_eleven_beads_and_they_are_so() {
        let (mut s, w, _) = both();
        for c in Class::ALL {
            let (of, _) = her(&mut s, w, c);
            let new = { let at = s.entry(w); s.make_android(&Draft::new(c, Role::None, w.0, 5), at) };
            for id in [of, new] {
                let v = s.beads(id);
                assert_eq!(v.len(), BEADS);
                assert!(v.windows(2).all(|x| x[0].when <= x[1].when) && v[BEADS - 1].text == LAST);
                assert!(v.iter().all(|b| !b.text.is_empty() && b.text.chars().count() <= WIDE + 2 && b.when <= s.clock.t), "{v:?}");
                assert_eq!(v.iter().map(|b| b.text.clone()).collect::<BTreeSet<_>>().len(), BEADS, "one of them twice: {v:#?}");
                for b in v.iter().filter(|b| b.act.is_some() && b.act != Some(Deed::Copied)) {
                    assert!(s.p(id).memory.iter().any(|m| Some(m.act) == b.act && m.when == b.when));
                }
                eprintln!("{}: {}", s.p(id).name(), v.iter().map(|b| format!("{} ({:+.1})", b.text, b.feel)).collect::<Vec<_>>().join(" / "));
            }
            let v = s.beads(of);
            assert!(v.iter().any(|b| b.act == Some(Deed::Gift)), "the best of it, however long ago that was");
        }
    }

    /// Whatever goes wrong leaves something behind: a scar that is only its own, a bead that neither of them has any more, a smile with one eye.
    #[test]
    fn what_goes_wrong_stays_so() {
        let (mut s, w, _) = both();
        for ill in Ill::ALL {
            let (of, _) = her(&mut s, w, Class::Nandroid);
            let grade = droid(&s, of).head.grade;
            let had = s.p(of).memory.len();
            let no = s.copying_for(w, 0, Form { mint: true, ..plain(of, Kind::True) }, 0.0, Run::Bench);
            let h = s.fitters(w)[0];
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| c.ills = vec![ill]);
            s.runs_through(no);
            let id = s.copying(no).expect("still in the book").copy;
            assert!(droid(&s, id).on && droid(&s, of).head.grade == grade);
            match ill {
                Ill::Flinched => assert!(twin(&s, id).scar && !twin(&s, of).scar && droid(&s, id).head.grade < 5),
                Ill::Crossed => {
                    assert!(droid(&s, id).winks() && !droid(&s, of).winks());
                    s.people[id as usize].droid.as_deref_mut().expect("made").head.mend(5);
                    assert!(!droid(&s, id).winks(), "somebody has seen to it");
                }
                Ill::Snapped => {
                    assert!(twin(&s, id).gap && twin(&s, of).gap && s.p(of).memory.len() == had, "one is new, and one is gone");
                    assert_eq!(told(&s, of, of), told(&s, id, of), "and it is the same one");
                }
                Ill::Muddled => assert!(told(&s, of, of) != told(&s, id, of) && s.p(id).memory.len() == s.p(of).memory.len()),
                Ill::TooSoon => assert!(droid(&s, id).dread > droid(&s, of).dread + 0.2),
                // (unless whoever had the lever has told it beforehand what it would be: then it knows, and is not frightened)
                Ill::Burnt => assert!(matches!(twin(&s, id).kind, Kind::Knows | Kind::Gentle) || s.p(id).mood.fear > 0.3 + 0.25 * s.p(of).nature().temper.neuro.min(0.0), "{:?}", s.p(id).mood),
                Ill::Odd => assert!(twin(&s, id).odd && !twin(&s, of).odd),
                Ill::Torn => {}
            }
        }
        in_order(&s);
    }

    /// Lights out, once and a half round, lights on. She has the ticket of the second one now, and the second one has hers; and what they say about it is what they both would say.
    #[test]
    fn whoever_has_the_ticket_is_the_first() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, _]) = her(&mut s, w, Class::Nandroid);
        let (name, home) = (s.p(of).name(), s.p(of).home);
        let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Works);
        let h = s.fitters(w)[0];
        s.double_is_seated(no, h, false);
        s.double_begins(no);
        (0..11).for_each(|k| s.double_is_given(no, k));
        s.double_opens_its_eyes(no);
        s.double_is_turned(no);
        s.double_is_done(no);
        let id = s.copying(no).expect("in the book").copy;
        assert_eq!((s.p(id).name(), s.p(id).home), (name.clone(), home));
        assert!(s.p(of).name() == format!("{name}/2") && twin(&s, of).swapped && twin(&s, id).swapped);
        assert!(s.p(kind).tie(id).is_some() && s.p(kind).tie(of).is_none(), "it is the one whom he knows");
        assert!(droid(&s, id).owner == owner && droid(&s, of).owner == owner);
        // (what each of them is they know themselves)
        assert!(twin(&s, id).second && !twin(&s, of).second && as_it_knows(&s, of).is_some_and(|t| t.contains("believe neither of you")));
        in_order(&s);
    }

    /// There is no menu. Whoever is picked up first is the answer, and both of them remember it.
    #[test]
    fn whoever_is_picked_up_first_is_the_answer() {
        let (mut s, w, _) = both();
        s.people[PLAYER as usize].died = None;
        let (of, _) = her(&mut s, w, Class::Misc);
        let (_, id) = copied(&mut s, w, PLAYER, plain(of, Kind::True));
        let at = s.entry(w);
        for i in [of, id] {
            s.put_android(i, Berth::Free, at);
        }
        assert_eq!(droid(&s, id).owner, PLAYER, "whoever has paid for it has the papers");
        let like = |s: &Society, i: Id| s.p(i).tie(PLAYER).map_or(0.0, |t| t.like);
        let (a, b) = (like(&s, of), like(&s, id));
        s.first_of_the_two(PLAYER, id);
        assert!(like(&s, id) > b && like(&s, of) < a);
        assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Kind && m.note.contains("not the other one")) && s.p(of).memory.iter().any(|m| m.act == Deed::Refused && m.by == PLAYER));
        let n = s.p(of).memory.len();
        s.first_of_the_two(PLAYER, of);
        assert_eq!(s.p(of).memory.len(), n, "there is only one first time");
    }

    /// Somebody asks her. She has an answer, and it is the same one if she is asked again; and somebody who has asked is somebody who has asked.
    #[test]
    fn nobody_has_to_ask_her() {
        let (mut s, w, _) = both();
        let mut all = BTreeSet::new();
        let v: Vec<(Id, [Id; 3])> = Class::ALL.into_iter().map(|c| her(&mut s, w, c)).collect();
        for k in 0..60 {
            let (of, [owner, kind, _]) = v[k % 5];
            s.clock.t += DAY;
            let now = s.clock.t;
            s.people[of as usize].need.company = (k % 7) as f32 / 7.0;
            s.people[of as usize].droid.as_deref_mut().expect("made").dread = (k % 11) as f32 / 14.0;
            s.people[of as usize].mood.fear = (k % 5) as f32 / 6.0;
            s.people[of as usize].tie_mut(kind, now).trust = 0.2;
            let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Works);
            let (a, t) = s.asks_her(kind, no).expect("she is awake");
            assert!(s.p(of).tie(kind).expect("known").trust > 0.25 && t.ends_with(['.', '?', '!']));
            assert_eq!(s.asks_her(kind, no).expect("she is awake").0, a);
            all.insert(format!("{a:?}"));
            s.double_is_broken_off(no);
        }
        eprintln!("{all:?}");
        assert!(all.len() >= 5, "they all say the same: {all:?}");
        // ---- two of the things that she may say count, if whoever is asking has the lever
        let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
        let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Works);
        for d in 0..400 {
            if s.what_she_would_say(of) == Answer::OnlyTheGood { break }
            s.p_mut(of).droid.as_deref_mut().expect("made").dread = 0.0;
            s.clock.t += DAY * (d > 0) as u8 as f64;
        }
        assert_eq!(s.what_she_would_say(of), Answer::OnlyTheGood);
        s.asks_her(PLAYER, no);
        assert_eq!(s.copying(no).expect("in the book").form.kind, Kind::Gentle);
    }

    /// Who it is at the lever is a good half of it. One of them stops the reel at the worst that there is, and plays it again; and tells her what the word means that is on the form, before the mouth is painted.
    /// Another one asks her, and what she says counts.
    #[test]
    fn it_matters_whose_hand_is_on_the_lever() {
        let (mut s, w, _) = both();
        let v = folk(&s, w.0);
        let (bad, good) = (v[v.len() - 1], v[v.len() - 2]);
        for (i, aggro, empathy, agree) in [(bad, 0.95, 0.10, 0.2), (good, 0.15, 0.95, 0.7)] {
            s.p_mut(i).pheno();
            let t = &mut std::sync::Arc::make_mut(s.p_mut(i).pheno.as_mut().expect("a nature")).temper;
            (t.aggro, t.empathy, t.agree) = (aggro, empathy, agree);
        }
        assert_eq!((hand_of(s.p(bad)), hand_of(s.p(good))), (Hand::Relishes, Hand::Sorry));
        let mut after = vec![];
        for hands in [bad, good] {
            let (of, [_, _, cruel]) = her(&mut s, w, Class::Nandroid);
            let worst = |s: &Society| s.p(of).memory.iter().filter(|m| m.by == cruel).map(|m| m.feel).fold(0.0f32, f32::min);
            let was = worst(&s);
            let no = s.copying_for(w, 0, plain(of, Kind::Moved), 0.0, Run::Bench);
            s.double_is_seated(no, hands, false);
            let c = s.copying(no).expect("in the book").clone();
            assert_eq!(steps(&c).iter().filter(|x| matches!(x.1, Step::Again(_))).count(), if hands == bad { 2 } else { 0 });
            // (as far as the wire)
            let at = steps(&c).iter().find(|x| x.1 == Step::Begin).expect("a wire").0;
            s.at_that(no, |_, c| c.t = at - 0.01);
            s.does_what_is_due(no);
            after.push((s.p(of).mood.fear, s.copying(no).expect("in the book").said.is_some()));
            s.runs_through(no);
            assert_eq!(worst(&s) < was - 0.05, hands == bad, "{was} and {}", worst(&s));
        }
        eprintln!("how afraid she was, and was she asked: {after:?}");
        assert!(after[0].0 > after[1].0 && !after[0].1 && after[1].1);
        // ---- most of those who work there are neither the one nor the other
        let c = s.clock;
        let all: Vec<Hand> = s.people.iter().skip(20).filter(|q| q.alive() && !q.made() && q.adult(&c)).map(hand_of).collect();
        let share = |h: Hand| all.iter().filter(|x| **x == h).count() as f32 / all.len() as f32;
        eprintln!("of {} people {:.2} would enjoy it, and {:.2} could not bear it", all.len(), share(Hand::Relishes), share(Hand::Sorry));
        assert!((0.01..0.30).contains(&share(Hand::Relishes)) && (0.03..0.55).contains(&share(Hand::Sorry)));
    }

    /// It takes as long as it takes, by the clock; and if the world is written down in the middle of it, and opened again, it goes on from there and comes to the same.
    #[test]
    fn it_can_be_saved_in_the_middle() {
        let end = |saved: bool| {
            let (mut s, w, _) = both();
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let no = s.copying_for(w, owner, plain(of, Kind::True), 0.0, Run::Bench);
            let h = s.fitters(w)[0];
            s.double_is_seated(no, h, true);
            // (whoever has the lever may ask her first, and hear her: how much is to go over, and how long that takes, is settled with that)
            s.at_that(no, |_, c| c.t = 0.05);
            s.does_what_is_due(no);
            // (so far that five of them are over there)
            let at = steps(s.copying(no).expect("in the book")).iter().find(|x| matches!(x.1, Step::Bead(4) | Step::Cut(4))).expect("the fifth").0;
            s.at_that(no, |_, c| c.t = at + 0.05);
            s.does_what_is_due(no);
            let id = s.copying(no).expect("in the book").copy;
            let c = s.copying(no).expect("in the book");
            assert!(id != 0 && c.gone == 5 && !droid(&s, id).on, "{id}: {} of them are over, {:?}, {:?}", c.gone, c.form.kind, c.ills);
            if saved {
                let works = serde_json::to_string(&s.works).expect("written");
                let (a, b) = (serde_json::to_string(s.p(of)).expect("written"), serde_json::to_string(s.p(id)).expect("written"));
                s.works = serde_json::from_str(&works).expect("read");
                (s.people[of as usize], s.people[id as usize]) = (serde_json::from_str(&a).expect("read"), serde_json::from_str(&b).expect("read"));
                assert_eq!(s.copying(no).expect("in the book").gone, 5);
            }
            s.runs_through(no);
            let q = s.p(id);
            assert!(droid(&s, id).on);
            (told(&s, id, of), q.ties.iter().map(|t| (t.who, t.like.to_bits())).collect::<Vec<_>>(), q.name(), droid(&s, id).head, droid(&s, id).dread.to_bits(), droid(&s, id).past.len(), twin(&s, id).clone().others)
        };
        assert_eq!(end(true), end(false));
        // (and a world of before that has none of it)
        assert!(serde_json::from_str::<super::super::works::Works>("{}").is_ok_and(|w| w.copies.is_empty()));
        let (s, ..) = both();
        let q = s.people.iter().find(|q| q.made()).expect("one of them");
        assert!(!serde_json::to_string(q).expect("written").contains("\"twin\""), "nobody is written down as one of two who is not");
    }

    /// Whoever was born is who they were before: not a die has been thrown that is theirs. Those who had to do with it remember it, and nobody else.
    #[test]
    fn nobody_who_was_born_has_changed() {
        let (mut s, w, y) = both();
        // (the scrap works has stood there for years. Whoever has signed somebody over to it did so before any of this)
        s.has_a_works(y);
        let mut mine: Vec<Id> = vec![];
        let v: Vec<(Id, Id)> = Kind::ALL.into_iter().map(|k| { let (of, [o, a, b]) = her(&mut s, w, Class::ALL[k as usize % 5]); mine.extend([o, a, b]); (of, o) }).collect();
        let dice = format!("{:?}", s.rng);
        let was: Vec<String> = s.people.iter().filter(|q| q.alive() && !q.made()).map(|q| serde_json::to_string(q).expect("written")).collect();
        let who: Vec<Id> = s.people.iter().filter(|q| q.alive() && !q.made()).map(|q| q.id).collect();
        for (k, (of, owner)) in Kind::ALL.into_iter().zip(v) {
            copied(&mut s, w, owner, Form { notch: 3, ..plain(of, k) });
        }
        assert_eq!(format!("{:?}", s.rng), dice, "somebody else's dice have been thrown");
        let there: BTreeSet<Id> = s.present(w).collect();
        let mut n = 0;
        for (id, a) in who.iter().zip(&was) {
            let q = s.p(*id);
            if serde_json::to_string(q).expect("written") != *a {
                let new = serde_json::to_string(q).expect("written");
                let at = new.bytes().zip(a.bytes()).position(|(x, y)| x != y).unwrap_or(0).saturating_sub(70);
                let cut = |t: &str| t.chars().skip(at).take(260).collect::<String>();
                // (and whoever is at home where one of the two has been taken to has met her)
                let door = |i: Id| s.p(i).home.map(|h| (h.town, h.lot));
                let at_home = door(*id).is_some() && mine.iter().any(|m| door(*m) == door(*id));
                assert!(mine.contains(id) || at_home || there.contains(id) || s.fitters(w).contains(id), "{} had nothing to do with it: {} and before that {}", q.name(), cut(&new), cut(a));
                n += 1;
            }
        }
        eprintln!("{} people, and {n} who had to do with it", who.len());
        in_order(&s);
    }

    /// Nobody gets rich by having the same head made twice: what is asked for one is more than anybody gives for it, whatever it is and however it was. And of all the money there is
    /// not a coin is lost over it, or found.
    #[test]
    fn nobody_lives_by_it() {
        let (mut s, w, y) = both();
        for c in Class::ALL {
            for m in 0..book::models(c).len() as u8 {
                let at = s.entry(w);
                let of = s.make_android(&Draft { model: Some(m), ..Draft::new(c, Role::None, w.0, 5) }, at);
                for grade in 1..=5u8 {
                    s.people[of as usize].droid.as_deref_mut().expect("made").head.grade = grade;
                    let h = droid(&s, of).head;
                    for (kind, mint, notch) in Kind::ALL.into_iter().flat_map(|k| [(k, false, 1), (k, true, 4)]) {
                        if kind == Kind::Voice { continue }
                        let price = s.copy_price(&Form { mint, notch, ..plain(of, kind) });
                        let comes = Limb { grade: match kind { Kind::Part => notch, _ if mint || kind == Kind::Moved => 5, Kind::Other => 4, _ => grade }, wear: 0, ..h };
                        let gets = [w, y].into_iter().map(|l| s.gives_for(l, &Lump::from(comes))).fold(0.0f32, f32::max);
                        let head = super::super::bay::for_a_head(&Droid { head: comes, torso: None, limbs: [None; 4], ..droid(&s, of).clone() }, &s.clock);
                        assert!(price > gets * 1.05 && (kind == Kind::Part || price > head * 0.98), "{kind:?} of a {} at {grade}: {price}, and they give {gets}, and ask {head}", h.model().name);
                    }
                }
            }
        }
        // ---- somebody has it done, and it is paid for
        let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
        s.people[owner as usize].coins = 5000.0;
        let all = money(&s);
        let now = s.clock.t;
        s.works.wants.insert(owner, Want { aim: Aim::Copy(Kind::Moved), whom: of, seat: None, much: 0.9, coins: 300.0, since: now, tried: 0 });
        let out = s.about_a_part(owner, Some(w)).expect("it is agreed on");
        assert!(out.bill > 40.0 && (s.p(owner).coins - 5000.0 + out.bill).abs() < 0.01 && s.works.copies.len() == 1 && !s.works.wants.contains_key(&owner));
        assert!((money(&s) - all).abs() < 0.05, "{} and {all}", money(&s));
        let no = s.works.copies[0].no;
        let h = s.fitters(w)[0];
        s.double_is_seated(no, h, false);
        s.runs_through(no);
        assert!((money(&s) - all).abs() < 0.05, "{} and {all}", money(&s));
    }

    /// They go there with it, on their own feet, and wait, and it is done, in the frames of the house, by somebody who works there; and then there are two, or it is said that there is one.
    /// Nobody has to be looking.
    #[test]
    fn they_take_it_there_and_it_is_done() {
        for kind in [Kind::Moved, Kind::True] {
            let (mut s, w, y) = both();
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let l = s.p(owner).home.map(|h| (h.town, h.lot)).expect("a home");
            let at = s.entry(l);
            s.put_android(of, Berth::Free, at);
            s.people[owner as usize].coins = 5000.0;
            let now = s.clock.t;
            s.works.wants.insert(owner, Want { aim: Aim::Copy(kind), whom: of, seat: None, much: 0.95, coins: 300.0, since: now, tried: 0 });
            let took = until(&mut s, 6.0, |s| s.twins_of(of).first().is_some_and(|i| droid(s, *i).on)).expect("somebody does it");
            let id = s.twins_of(of)[0];
            // (one in twenty has both of them: `some_take_both`)
            let both = kind == Kind::True || s.works.copies.iter().any(|c| c.form.kind == Kind::True || s.would_take_both(c.no));
            eprintln!("{kind:?}: after {took:.1} hours; {} and {}{}", s.p(of).name(), s.p(id).name(), if both { ", and both of them go home" } else { "" });
            // (out of a station it is a long way up)
            until(&mut s, 2.5, |s| s.works.copies.is_empty()).unwrap_or_else(|| panic!("it is not cleared away: {}", how_it_stands(&s, y, of)));
            in_order(&s);
            if !both {
                let say = |i: Id| { let d = droid(&s, i); format!("{}: body {}, on {}, of {} or {:?}, {:?}", s.p(i).name(), d.torso.is_some(), d.on, d.owner, d.firm, d.berth) };
                assert!(droid(&s, id).torso.is_some() && droid(&s, id).owner == owner && droid(&s, of).torso.is_none() && droid(&s, of).owner != owner, "one has gone home on her feet to {owner}: {}; {}", say(id), say(of));
                assert!(droid(&s, of).firm == Some(y) || droid(&s, of).owner != 0, "and one is on a shelf in a yard, or somebody has taken her away from there: {:?}", droid(&s, of).firm);
                assert!(droid(&s, id).own.iter().any(|v| *v > 0.5) && droid(&s, id).torso.is_some_and(|t| t.first != of), "it is its own arm, as far as it knows");
            } else {
                assert!(droid(&s, of).torso.is_some() && droid(&s, of).owner == owner && droid(&s, id).owner == owner && droid(&s, id).torso.is_none());
                assert_eq!(s.p(id).home.map(|h| (h.town, h.lot)), Some(l), "it stands on their table");
                // (somebody who has known her for years meets the other one)
                s.meet(owner, id, 0.3);
                let (a, b) = (s.p(owner).tie(of).expect("known").known, s.p(owner).tie(id).expect("and it").known);
                assert!(b > 0.1 && b < a, "{a} {b}");
            }
        }
    }

    /// It crosses somebody's mind, on some night or other: whoever is used to one that is worn, a house with a good one at the desk, a good house that likes how it says good evening, and one that belongs to
    /// nobody and has nobody. Not every night; and hardly at all while the town is still talking about the last time.
    #[test]
    fn some_would_have_another_and_most_never_think_of_it() {
        let (mut s, w, _) = both();
        let all: Vec<Id> = s.people.iter().filter(|q| q.alive() && q.made() && q.town == w.0).map(|q| q.id).collect();
        let count = |s: &mut Society, nights: i64| {
            let mut n: std::collections::BTreeMap<Kind, usize> = Default::default();
            for _ in 0..nights {
                s.clock.t += DAY;
                for id in &all {
                    if let Some((k, coins)) = s.would_have_another(*id) {
                        assert!(coins > 10.0);
                        *n.entry(k).or_default() += 1;
                    }
                }
            }
            n
        };
        let n = count(&mut s, 1500);
        let of = all.len() as f32 * 1500.0;
        let sum: usize = n.values().sum();
        eprintln!("{} of them, 1500 nights: {n:?}; one in {:.0} nights for each", all.len(), of / sum.max(1) as f32);
        assert!(n.contains_key(&Kind::Moved) && n.len() >= 2 && of / (sum as f32) > 60.0);
        // ---- the town is talking
        let now = s.clock.t;
        s.towns[w.0 as usize].news.push(News { t: now + 1e9, town: w.0, act: Deed::Copied, by: 0, to: 0, text: String::new() });
        let less: usize = count(&mut s, 1500).values().sum();
        assert!(less * 2 < sum, "{less} and {sum}");
    }

    /// A house that has somebody good at the desk has two of her there; and after some nights it finds that there is one lamp over it, and keeps the one with the better head.
    #[test]
    fn there_is_only_one_lamp_over_the_desk() {
        let (mut s, w, y) = both();
        let desk = s.lots.iter().filter(|(l, f)| l.0 == w.0 && !matches!(f.trade, ANDROID_FACTORY | RECYCLER) && !f.staff.is_empty() && ARCHES[f.trade as usize].cat != Cat::Home).map(|(l, _)| *l).min().expect("a shop");
        let (of, _) = her(&mut s, w, Class::Nandroid);
        s.assign_android(of, desk, Role::Librarian);
        s.people[of as usize].droid.as_deref_mut().expect("made").head.grade = 3;
        let form = Form { mint: true, post: Some((desk, Role::Librarian)), ..plain(of, Kind::Knows) };
        let (_, id) = copied(&mut s, w, of, form);
        for i in [of, id] {
            assert_eq!(s.p(i).post.map(|p| (p.town, p.lot)), Some(desk), "both of them stand there in the morning");
        }
        assert!(droid(&s, id).torso.is_some() && droid(&s, id).firm == Some(desk) && droid(&s, id).owner == 0);
        in_order(&s);
        let staff = s.lots[&desk].staff.clone();
        for i in staff { if !s.p(i).made() { let now = s.clock.t; s.people[i as usize].tie_mut(of, now).like = 0.0 } }
        for _ in 0..60 {
            if droid(&s, of).firm != Some(desk) { break }
            s.clock.t += DAY;
            s.a_night_as_two(id);
        }
        assert!(droid(&s, id).firm == Some(desk) && [Some(y), None].contains(&droid(&s, of).firm), "the other one is spare: {:?}", droid(&s, of).firm);
        assert!(s.p(id).journal.iter().any(|n| n.text.contains("one lamp")) && s.p(id).mood.shame > 0.2);
        in_order(&s);
    }

    /// Where it can be heard: she says something to it, and so does whoever is at the lever; from the fourth bead on it can be heard what is on them; and then it opens its eyes, and for a minute they
    /// say the same thing at the same moment, until one of them keeps quiet.
    #[test]
    fn for_a_minute_they_say_the_same_thing() {
        let mut heard: Vec<(Id, String)> = vec![];
        let mut together = 0;
        for (n, c) in Class::ALL.into_iter().enumerate() {
            let mut st = room();
            let of = head(&mut st, c, Vec3::new(4.5, 64.0, 4.5));
            st.soc.people[of as usize].genome.dev ^= n as u64;
            let l = st.soc.houses().first().map(|h| h.0).unwrap_or((0, 0));
            // (a house does it, and somebody has the lever up)
            let no = st.soc.copying_for(l, 0, plain(of, Kind::True), 0.0, Run::Bench);
            st.soc.at_that(no, |_, c| c.stopped = true);
            st.soc.double_is_seated(no, 0, false);
            let said = |st: &mut Stage, secs: f32| {
                let mut v: Vec<(Id, String)> = vec![];
                for _ in 0..(secs / 0.05) as usize {
                    st.tick(0.05);
                    v.extend(st.events.drain(..).filter_map(|e| match e { Event::Say { who, text, .. } => Some((who, text)), _ => None }));
                }
                v
            };
            for b in Beat::ALL.into_iter().take(9) {
                st.soc.double_is_at(no, b);
                heard.extend(said(&mut st, 0.3));
            }
            let id = st.soc.double_begins(no);
            st.put_android(id, Berth::Free, Vec3::new(3.6, 64.0, 4.5));
            st.embody(id);
            for k in 0..11 {
                st.soc.double_is_given(no, k);
                let v = said(&mut st, 0.3);
                assert!(k < 3 || !v.is_empty(), "bead {k}");
                if k == 9 { assert!(v.iter().any(|a| v.iter().any(|b| a.0 != b.0 && a.1 == b.1)), "they say it together: {v:?}") }
                heard.extend(v);
            }
            st.soc.double_opens_its_eyes(no);
            let v = said(&mut st, 34.0);
            assert!(v.iter().any(|x| x.0 == id) && v.iter().any(|x| x.0 == of), "neither has anything to say to that");
            together += v.windows(2).filter(|w| w[0].1 == w[1].1 && w[0].0 != w[1].0).count();
            heard.extend(v);
        }
        for (i, t) in &heard { eprintln!("  {i}: {t}") }
        assert!(together >= 5, "{together}");
    }

    /// One comes in with somebody whom one has the papers for, and there is a form. One may ask her; one signs, and pays; and when it is over there are two of them in the frame, side by side, and both belong to
    /// one. Whoever takes her out in the middle of it has her back, and what there was of the other one is still there.
    #[test]
    fn one_comes_in_with_somebody_and_signs() {
        let (mut st, w, _) = visit();
        let at = st.soc.entry(w);
        let of = st.soc.make_android(&Draft { years: 4.0, means: 2.0, ..Draft::new(Class::Nandroid, Role::Servant, w.0, 5) }, at);
        st.soc.give_android(of, PLAYER);
        st.soc.put_android(of, Berth::Free, at);
        let o = st.copies_offered(of);
        assert!(o.len() == 7 && o.iter().all(|o| o.price[0] >= 18.0 && o.price[1] >= o.price[0] * 0.9 && o.secs >= 40.0 && !o.about.is_empty()), "{o:?}");
        // (what stands there is what is paid for it, whichever notch it is to go to)
        let steps: Vec<f32> = (1..=4).map(|n| st.soc.copy_price(&Form { notch: n, ..plain(of, Kind::Part) })).collect();
        assert!(o[5].kind == Kind::Part && o[5].steps.as_slice() == steps && steps.windows(2).all(|w| w[0] < w[1]), "{:?}", o[5]);
        let form = plain(of, Kind::Knows);
        st.me().coins = 5.0;
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err_and(|e| e.contains("have not got it")) && st.soc.works.copies.is_empty());
        st.me().coins = 3000.0;
        let (_, text) = st.soc.asks_her_first(PLAYER, of).expect("she is awake");
        assert!(!text.is_empty() && st.soc.p(of).tie(PLAYER).is_some_and(|t| t.trust > 0.05));
        let no = st.orders_a_copy(PLAYER, w, Form { asked: true, ..form.clone() }).expect("it is signed");
        assert!((st.me().coins - 3000.0 + o[2].price[0]).abs() < 0.01 && st.soc.copying(no).is_some_and(|c| c.said.is_some() && c.run == Run::Waits));
        assert_eq!(st.soc.as_filled_in(st.soc.copying(no).expect("in the book")).len(), 5);
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err(), "they have her on the bench already");
        // ---- it is done
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.run == Run::Over)).expect("somebody does it");
        let id = st.soc.copying(no).expect("in the book").copy;
        let word: Vec<String> = st.soc.works.word.drain(..).map(|w| w.1).collect();
        assert!(word.iter().any(|w| w.contains("both look at you")), "{word:?}");
        assert!([of, id].iter().all(|i| droid(&st.soc, *i).owner == PLAYER && droid(&st.soc, *i).on && twin(&st.soc, *i).open));
        assert!(droid(&st.soc, of).torso.is_some() && droid(&st.soc, id).torso.is_none() && matches!(droid(&st.soc, id).berth, Berth::Set(..)), "she is on her feet again, and it is where it woke");
        for k in 0..11 {
            let b = st.soc.copying(no).expect("in the book").beads[k].clone();
            assert_eq!(st.face_on_the_bead(no, k).is_some(), b.face > PLAYER, "{b:?}");
        }
        st.soc.first_of_the_two(PLAYER, id);
        assert!(st.soc.p(of).memory.iter().any(|m| m.act == Deed::Refused && m.by == PLAYER));
        until(&mut st.soc, 1.0, |s| s.copying(no).is_none()).expect("and it is cleared away");
        in_order(&st.soc);
        // ---- and once more, and she is taken out of it when half of it is over there. (She has gone home in the meantime, and is fetched)
        st.soc.put_android(of, Berth::Free, at);
        let no = st.orders_a_copy(PLAYER, w, plain(of, Kind::True)).expect("it is signed");
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.gone >= 5)).expect("somebody does it");
        let c = st.soc.copying(no).expect("in the book").clone();
        if c.opened <= 0.0 {
            assert!(droid(&st.soc, of).torso.is_none() && c.left.is_some(), "only her head is in the frame");
            st.soc.put_android(of, Berth::Held(PLAYER), at);
            until(&mut st.soc, 0.2, |s| s.copying(no).is_none()).expect("that is the end of it");
            assert!(!droid(&st.soc, c.copy).on && twin(&st.soc, c.copy).upto.is_some() && droid(&st.soc, c.copy).owner == PLAYER, "somebody, in the dark");
            assert!(droid(&st.soc, of).on && st.tickets(PLAYER, w).iter().any(|t| t.left <= 0.0), "what she was on lies at the counter");
        }
    }

    /// Where there is a station for it, the station has a clock, a score and dice of its own, and the house keeps its hands off: whatever its score does is done here, and it has the words from here. When it is over
    /// the papers are as they should be; and they are where the station has them, until it says that they have been brought out.
    #[test]
    fn a_station_can_do_it_as_well() {
        use bloom_mill::score::{Deed as D, Voice as V};
        let (mut s, w, _) = both();
        for kind in Kind::ALL {
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let no = s.copying_for(w, owner, Form { notch: 2, ..plain(of, kind) }, 50.0, Run::Waits);
            assert_eq!(s.copies_that_wait(w), [no]);
            let hands = s.fitters(w)[0];
            let play = s.a_station_has_her(no, hands);
            assert!(s.copies_that_wait(w).is_empty() && s.copying(no).is_some_and(|c| c.beads.len() == BEADS && c.ills.is_empty()));
            let (stop, was, feels) = s.copying(no).expect("in the book").for_the_station();
            assert!(stop == if kind == Kind::Part { 2 } else { 4 } && was == (kind == Kind::Moved) && feels.contains(&-1) && feels.contains(&1), "{stop} {was} {feels:?}");
            // ---- (it may take as long as it likes: nobody else lays a hand on it)
            until(&mut s, 0.15, |_| false);
            assert!(s.copying(no).is_some_and(|c| c.copy == 0 && c.gone == 0 && c.run == Run::Works));
            assert!(!s.a_station_gets_on(no, 12.0, 190.0) && s.copying(no).is_some_and(|c| c.t == 12.0 && c.long() == 190.0));
            s.at_that(no, |_, c| c.stopped = true);
            assert!(s.a_station_gets_on(no, 12.5, 190.0), "somebody has the lever up");
            s.at_that(no, |_, c| c.stopped = false);
            // ---- what its score does
            let paid = s.copying(no).expect("in the book").paid() as u8;
            let mut v: Vec<D> = vec![];
            if kind == Kind::Voice {
                v.extend((0..9).map(D::Bead));
                v.extend([D::Stamp, D::Serve(1)]);
            } else {
                if kind != Kind::Other { v.extend((0..=if kind == Kind::Part { 8 } else { 27 }).map(D::Fit)) }
                v.push(D::Begin);
                for k in 0..paid {
                    match (kind, k) {
                        (Kind::Gentle, 4) => v.push(D::Cut(k)),
                        (Kind::Knows, 5) => v.extend([D::Wrong(2), D::Cut(k)]),
                        _ => v.push(D::Bead(k)),
                    }
                }
                v.push(D::Copy);
                if play == "moved" { v.extend([D::Quiet, D::Pass(1)]) }
                v.push(D::Serve(0));
            }
            let n = s.people.len();
            for d in v {
                // ---- (what is in the gate is said before it is over there)
                if let (D::Bead(k), true) = (d, kind == Kind::True) {
                    let whole = capital(s.copying(no).expect("in the book").beads[k as usize].text.trim_end_matches(".."));
                    let mut say = |who: V, about: &str| s.double_has_a_word(no, who, about);
                    match k {
                        4 => assert_eq!(say(V::Victim, "bead.she"), Some((of, format!("{whole}.")))),
                        7 => {
                            let (a, b) = (say(V::Victim, "bead.begins").expect("she begins"), say(V::Second, "bead.ends").expect("it ends"));
                            assert!(a.0 == of && b.0 as usize == n && format!("{} {}", a.1.trim_end_matches(" ..."), b.1.trim_start_matches("... ")) == format!("{whole}."), "{a:?} {b:?}");
                        }
                        9 => assert_eq!(say(V::Victim, "bead.both").map(|x| x.1), say(V::Second, "bead.both").map(|x| x.1)),
                        _ => {}
                    }
                }
                assert_eq!(s.double_does(no, &d), !matches!(d, D::Pass(_) | D::Stamp), "{d:?}");
                if d == D::Copy {
                    let c = s.copying(no).expect("in the book").clone();
                    let (a, b) = (s.double_has_a_word(no, V::Second, "wakes.2"), s.double_has_a_word(no, V::Victim, "wakes.2"));
                    if kind != Kind::Moved { assert!(a.is_some_and(|a| a.0 == c.copy && !a.1.is_empty()) && b.is_some_and(|b| b.0 == of)) }
                    // (and then it is the same thing, at the same moment; and something else the next time)
                    let mut said: Vec<[String; 2]> = vec![];
                    for _ in 0..6 {
                        let two = [V::Victim, V::Second].map(|v| s.double_has_a_word(no, v, "together").expect("both of them"));
                        assert_eq!([two[0].0, two[1].0], [of, c.copy]);
                        said.push(two.map(|x| x.1));
                    }
                    assert!(said.iter().filter(|x| x[0] == x[1]).count() >= 4 && said.iter().any(|x| x[0] != said[0][0]), "{said:?}");
                }
            }
            // ---- and what has come of it
            let c = s.copying(no).expect("in the book").clone();
            assert!(c.run == Run::Over && c.beat == Beat::After, "{:?}", c.beat);
            if kind == Kind::Voice {
                assert!(s.people.len() == n && s.p(owner).bag.iter().any(|x| x.id == VOICE_BOX), "a box, and nobody");
            } else {
                assert!(s.people.len() == n + 1 && droid(&s, c.copy).on && droid(&s, c.copy).owner == owner && droid(&s, c.copy).torso.is_none(), "{kind:?}");
                assert_eq!((droid(&s, of).on, droid(&s, of).owner), if play == "moved" { (false, 0) } else { (true, owner) }, "{kind:?}");
                assert_eq!(twin(&s, c.copy).cut, (kind == Kind::Gentle) as u8);
                assert_eq!((twin(&s, c.copy).gap, twin(&s, of).gap), (kind == Kind::Knows, kind == Kind::Knows));
                assert_eq!(twin(&s, c.copy).upto.is_some(), kind == Kind::Part);
                s.double_goes_home(no);
                if play != "moved" {
                    let door = |i: Id| s.p(i).home.map(|h| (h.town, h.lot));
                    assert!(door(c.copy) == door(owner) && door(owner).is_some_and(|l| s.is_in(c.copy, l)), "it was taken home under an arm");
                }
            }
            s.works.copies.retain(|c| c.no != no);
        }
        in_order(&s);
    }

    /// Where there are works with a station for it, that is where one goes. She is handed in at the desk, and what she was on stands by the wall; she goes down on a cup, as any head does; it is done there, by the
    /// score, at its seconds; and both of them come up again, and are handed over together. Nobody is in two places, and nothing has been lost on the way.
    #[test]
    fn one_goes_down_and_two_come_up() {
        let (mut s, y) = down_there();
        for kind in Kind::ALL {
            let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
            let (door, body) = (s.p(owner).home.map(|h| (h.town, h.lot)).expect("a home"), droid(&s, of).torso.expect("she is whole").seed);
            let hers = droid(&s, of).head;
            s.copying_for(y, owner, Form { mint: kind != Kind::Knows, notch: 3, ..plain(of, kind) }, 90.0, Run::Waits);
            assert!(droid(&s, of).torso.is_none() && droid(&s, of).berth.line().is_some() && s.works.copies.is_empty());
            assert!(s.copies_on_the_way(y, owner).iter().map(|x| x.0.of).eq([of]) && droid(&s, of).owner == owner, "she is theirs still");
            assert!(s.waits_for_a_copy(owner) == Some(y) && s.part_pull(owner) == 1.0, "and they stand in the hall and wait");
            // ---- down there it is done to her
            let down = goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 5));
            let c = s.works.copies[0].clone();
            assert!(c.station && c.run == Run::Works && c.t > 5.0 && c.long() > c.t && c.left.is_some() && s.copies_on_the_way(y, owner).is_empty(), "{c:?}");
            assert!(s.waits_for_a_copy(owner) == Some(y), "nobody goes home meanwhile");
            // (a head out of the magazine has all its pieces on)
            assert!(kind == Kind::Other || (c.has.count_ones() >= 9) == kind.somebody(), "{kind:?}: {:b}", c.has);
            assert!(!s.p(of).wakeful() || s.p(of).mood.fear > 0.1 || s.p(of).nature().temper.neuro < 0.2, "{kind:?}: she has looked on at it all, and does not mind: {:?}", s.p(of).mood);
            // ---- and up again
            let whose = if kind == Kind::Moved && !s.would_take_both(c.no) { c.copy } else { of };
            let up = goes_on(&mut s, y, of, 1.0, |s| [of, c.copy].iter().any(|i| *i != 0 && droid(s, *i).torso.is_some()));
            eprintln!("{kind:?}: {:.1} minutes down there and as far as the fifth bead, {:.1} more until they were up", down / s.pace as f64 / 60.0, up / s.pace as f64 / 60.0);
            let d = droid(&s, whose);
            assert!(d.torso.is_some_and(|t| t.seed == body) && d.owner == owner && d.on && d.berth == Berth::Free && s.is_in(whose, y), "{kind:?}: she has what she came on: {:?} {} {:?}", d.torso.map(|t| t.seed), d.owner, d.berth);
            match kind {
                Kind::Voice => assert!(s.p(owner).bag.iter().any(|x| x.id == VOICE_BOX) && c.copy == 0),
                _ if whose == c.copy => assert!(droid(&s, of).owner == 0 && droid(&s, of).torso.is_none() && !droid(&s, of).on, "nobody has been told about her"),
                _ => assert!(droid(&s, c.copy).owner == owner && droid(&s, c.copy).on && s.is_in(c.copy, door) && droid(&s, c.copy).torso.is_none(), "it went home under an arm"),
            }
            // ---- and what was written on the form is so
            let done = s.copying(c.no).cloned();
            if let Some(q) = done.filter(|_| kind.somebody()) {
                let x = droid(&s, c.copy).head;
                let cut: Vec<usize> = (0..BEADS).filter(|k| q.beads[*k].cut).collect();
                let mut cold = q.to_be_cut();
                cold.sort_unstable();
                assert_eq!(cut, cold, "{kind:?}: it had its shears to what is the coldest on it, and to nothing else: {:?}", q.beads.iter().map(|b| b.feel).collect::<Vec<_>>());
                assert!(kind != Kind::Gentle || !cut.is_empty() && twin(&s, c.copy).cut as usize == cut.len());
                let scar = q.has_gone_wrong(Ill::Flinched);
                match kind {
                    Kind::Part => assert!(x.grade <= 3 && twin(&s, c.copy).upto.is_some() && q.gone as usize == q.paid(), "{} {}", x.grade, q.gone),
                    Kind::Other => assert!(x.model != hers.model || x.class != hers.class),
                    Kind::Knows => assert!(twin(&s, c.copy).told && droid(&s, c.copy).govern == 0.95 && (scar || (x.grade, x.wear) == (hers.grade, hers.wear))),
                    _ => assert!(x.same_make(&hers) && (scar || x.grade == 5)),
                }
            }
            until_up(&mut s, y, of, c.no);
            assert!(s.waits_for_a_copy(owner).is_none(), "and that is the end of it");
            let m = s.works.mills.at(y).expect("a works");
            assert!(m.orders.iter().all(|o| o.by != owner) && m.token_of(whose).is_none() && (whose == c.copy || m.token_of(c.copy).is_none()));
        }
        // ---- and somebody takes her out of it in the middle: she is under an arm, there is somebody in the dark who has half of her, and what she was on is to be called for at the counter
        s.people[PLAYER as usize].died = None;
        let (of, _) = her(&mut s, y, Class::Basic);
        s.give_android(of, PLAYER);
        s.copying_for(y, PLAYER, plain(of, Kind::True), 0.0, Run::Waits);
        goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 5));
        let (c, at) = (s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").clone(), s.entry(y));
        if c.opened <= 0.0 {
            s.put_android(of, Berth::Held(PLAYER), at);
            goes_on(&mut s, y, of, 0.5, |s| s.works.copies.iter().all(|x| x.no != c.no));
            assert!(droid(&s, of).on && droid(&s, of).torso.is_none() && s.works.jobs.iter().any(|j| j.who == PLAYER && j.left <= 0.0), "{:?}", s.works.jobs);
            assert!(!droid(&s, c.copy).on && twin(&s, c.copy).upto.is_some() && s.p(c.copy).memory.len() < s.p(of).memory.len());
        }
        in_order(&s);
    }

    /// Every step of it falls into the time that it takes, in order, and all that has been paid for is done: for whatever is asked, and whatever goes wrong.
    #[test]
    fn it_takes_as_long_as_it_takes() {
        for k in Kind::ALL {
            for notch in 1..=4 {
                let c = Copying { form: Form { of: 9, kind: k, notch, ..Form::default() }, beads: vec![Bead::default(); BEADS], ills: Ill::ALL.to_vec(), seed: 5 + notch as u64, ..Copying::default() };
                let v = steps(&c);
                let long = c.long();
                assert!(v.windows(2).all(|x| x[0].0 <= x[1].0) && v.iter().all(|x| x.0 >= 0.0 && x.0 <= long + 0.01), "{k:?} {long}");
                let beads = v.iter().filter(|x| matches!(x.1, Step::Bead(_))).count();
                let spared = v.iter().filter(|x| matches!(x.1, Step::Cut(_))).count();
                assert_eq!(beads + spared, if k.somebody() { c.paid() } else { 0 }, "{k:?}");
                assert_eq!(v.iter().filter(|x| x.1 == Step::Open).count(), k.somebody() as usize);
                if notch == 4 { eprintln!("{}: {long:.0} s, {} steps", k.name(), v.len()) }
            }
        }
        assert!((Copying { beads: vec![Bead::default(); BEADS], ..Copying::default() }.long() - 162.0).abs() < 0.01);
        assert_eq!(Kind::by_id("moved"), Some(Kind::Moved));
        assert!(Kind::ALL.iter().all(|k| Kind::by_id(k.id()) == Some(*k)) && Beat::ALL.iter().all(|b| Beat::by_id(b.id()) == Some(*b)));
        assert_eq!(short("Father Orlan had me switched off for the whole of the winter in the cellar of the house in Kuro"), "Father Orlan had me switched off for the whole..");
    }

    /// As she is, with the crack and with whatever has been filled; or as she was on the day on which she was made, and that costs more; and then the other one is the better of the two.
    #[test]
    fn as_she_was_costs_more_and_is_the_better_one() {
        let (mut s, w, _) = both();
        for kind in [Kind::True, Kind::Gentle, Kind::Knows] {
            let (of, [owner, ..]) = her(&mut s, w, Class::Nandroid);
            let h = &mut s.people[of as usize].droid.as_deref_mut().expect("made").head;
            (h.grade, h.wear, h.holes) = (3, 40, 2);
            let hers = *h;
            assert!(s.copy_price(&Form { mint: true, ..plain(of, kind) }) > s.copy_price(&plain(of, kind)) * 1.1);
            let (_, a) = copied(&mut s, w, owner, plain(of, kind));
            let (_, b) = copied(&mut s, w, owner, Form { mint: true, ..plain(of, kind) });
            let (x, y) = (droid(&s, a).head, droid(&s, b).head);
            assert_eq!((x.grade, x.wear, x.holes, x.mended), (hers.grade, hers.wear, hers.holes, hers.mended), "with the crack");
            assert!((y.grade, y.wear, y.holes) == (5, 0, 0) && y.sound() > hers.sound() && y.same_make(&hers));
        }
        in_order(&s);
    }

    /// It need not be one of theirs. Whoever has brought an empty head with them has it put into that one, and it costs less; and it wakes in that face, and in no other.
    #[test]
    fn she_can_be_put_into_a_head_that_somebody_has_brought() {
        let (mut st, w, _) = visit();
        let at = st.soc.entry(w);
        let of = st.soc.make_android(&Draft { years: 4.0, means: 2.0, ..Draft::new(Class::Nandroid, Role::Servant, w.0, 5) }, at);
        st.soc.give_android(of, PLAYER);
        st.soc.put_android(of, Berth::Free, at);
        let l = Limb { grade: 3, wear: 30, ..Limb::new(Class::Fembot, 1, Seat::Head, 77) };
        let form = Form { into: Some(l), ..plain(of, Kind::Other) };
        assert!(st.soc.copy_price(&form) < st.soc.copy_price(&plain(of, Kind::Other)));
        st.me().coins = 3000.0;
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err_and(|e| e.contains("not got that head")), "one has to have it with one");
        assert!(st.me().bag.add(Stack::part(Lump::from(l))).is_none());
        let no = st.orders_a_copy(PLAYER, w, form).expect("it is signed");
        assert!(st.me().bag.iter().all(|x| x.lump.is_none()), "they have it now");
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.run == Run::Over)).expect("somebody does it");
        let id = st.soc.copying(no).expect("in the book").copy;
        let h = droid(&st.soc, id).head;
        let scar = twin(&st.soc, id).scar;
        assert!((h.class, h.model, h.seed, h.soul) == (l.class, l.model, l.seed, id) && (scar || (h.grade, h.wear) == (l.grade, l.wear)), "{h:?}");
        assert!(st.soc.p(id).name().starts_with(&st.soc.p(of).name()) && as_it_knows(&st.soc, id).is_some_and(|t| t.contains("not hers") || t.contains("not his") || t.contains("not its")));
        in_order(&st.soc);
    }

    /// One of the pads opens, and she need not look any more. She does not forget who that was, and what comes after is easier to bear; and she does not see the ball coming, and jumps more easily. Once it has
    /// been over her there is nothing left that she could jump at.
    #[test]
    fn a_pad_can_be_opened_and_then_she_need_not_look() {
        let (mut s, w, _) = both();
        let h = s.fitters(w)[0];
        let v: Vec<(Id, [Id; 3])> = Class::ALL.into_iter().map(|c| her(&mut s, w, c)).collect();
        let (mut scars, n) = (0, 100);
        for k in 0..n {
            let (of, [_, kind, _]) = v[k % 5];
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| c.beat = Beat::Traced);
            let trust = s.p(of).tie(kind).expect("she knows them").trust;
            let said = s.a_pad_is_opened(no, kind).expect("it opens");
            assert!(said.len() > 6 && s.p(of).tie(kind).expect("still").trust >= trust.min(0.99), "{said}");
            assert!(s.a_pad_is_opened(no, kind).is_err_and(|e| e.contains("open already")));
            scars += s.copying(no).expect("in the book").has_gone_wrong(Ill::Flinched) as usize;
            s.works.copies.clear();
        }
        eprintln!("{scars} of {n} have jumped");
        assert!((5..=28).contains(&scars), "about fifteen in a hundred: {scars}");
        assert!(s.p(v[0].0).memory.iter().any(|m| m.act == Deed::Kind && m.by == v[0].1[1] && m.note.contains("need not look")));
        // ---- when the ball is through with her
        for k in 0..60 {
            let (of, [_, kind, _]) = v[k % 5];
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| c.beat = Beat::Hair);
            s.a_pad_is_opened(no, kind).expect("it opens");
            assert!(!s.copying(no).expect("in the book").has_gone_wrong(Ill::Flinched));
            s.works.copies.clear();
        }
        // ---- and what it is worth to her
        let bears = |s: &mut Society, pad: bool| {
            let (of, _) = v[0];
            (s.people[of as usize].mood, s.people[of as usize].need.safety) = (Mood::default(), 1.0);
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Bench);
            s.double_is_seated(no, h, false);
            s.at_that(no, |_, c| (c.beat, c.pad) = (Beat::Hair, pad));
            s.double_is_at(no, Beat::Painted);
            s.works.copies.clear();
            s.p(of).mood.fear
        };
        let (with, without) = (bears(&mut s, true), bears(&mut s, false));
        assert!(with < without * 0.85, "{with} and {without}");
        // ---- nobody opens anything that is not shut
        let (of, _) = v[1];
        let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Waits);
        assert!(s.a_pad_is_opened(no, 0).is_err_and(|e| e.contains("Nobody holds")));
    }

    /// While there is something on the wire anybody can put a finger on it. She feels that, and says so; and one time in four it breaks, and what was on it just then neither of them has any more.
    #[test]
    fn a_finger_on_the_wire_costs_both_of_them_something() {
        let (mut s, w, _) = both();
        let h = s.fitters(w)[0];
        let (mut broke, n) = (0, 80);
        for k in 0..n {
            let (of, [_, kind, _]) = her(&mut s, w, Class::ALL[k % 5]);
            let had = s.p(of).memory.len();
            let no = s.copying_for(w, 0, plain(of, Kind::True), 0.0, Run::Works);
            s.double_is_seated(no, h, false);
            assert!(s.the_wire_is_touched(no, kind).is_err(), "there is nobody at the other end of it");
            let id = s.double_begins(no);
            s.at_that(no, |_, c| c.beat = Beat::Thread);
            (0..5).for_each(|k| s.double_is_given(no, k));
            let said = s.the_wire_is_touched(no, kind).expect("one can always do that");
            assert!(!said.is_empty());
            let snapped = s.copying(no).expect("in the book").has_gone_wrong(Ill::Snapped);
            if snapped {
                broke += 1;
                assert!(s.the_wire_is_touched(no, kind).is_err_and(|e| e.contains("knotted")));
            }
            (5..11).for_each(|k| s.double_is_given(no, k));
            s.double_opens_its_eyes(no);
            let c = s.copying(no).expect("in the book").clone();
            assert_eq!(c.beads.iter().filter(|b| b.lost).count(), snapped as usize);
            assert_eq!((twin(&s, of).gap, twin(&s, id).gap), (snapped, snapped));
            assert!(c.beads[5].lost == snapped && told(&s, of, of) == told(&s, id, of), "it is the same that both of them have not got");
            // (an hour in the first of them may be about nothing that she would remember)
            assert!(!snapped || c.beads[5].act.is_none() || s.p(of).memory.len() == had, "one is new, and one is gone");
            assert!(s.the_wire_is_touched(no, kind).is_err(), "it is over");
            s.works.copies.clear();
            // (there are only so many people in a town whom one could be fond of)
            for i in [of, id] { s.people[i as usize].droid.as_deref_mut().expect("made").owner = 0; }
        }
        eprintln!("{broke} of {n} have broken");
        assert!((8..=34).contains(&broke), "one in four: {broke}");
        in_order(&s);
    }

    /// As soon as there is anybody over there one can take them out, and has as much of her under one's arm as had got there; and she is herself again, on her own feet. That one can be woken as it is, and takes
    /// that day for today. Or it can have the rest of her: any house in which androids are made does that, it does not cost much, and then it is as if nobody had ever stopped.
    #[test]
    fn half_of_it_can_be_taken_away_and_finished() {
        let (mut st, w, y) = visit();
        let at = st.soc.entry(w);
        let make = |st: &mut Stage| {
            let (of, _) = her(&mut st.soc, w, Class::Nandroid);
            st.soc.give_android(of, PLAYER);
            st.soc.put_android(of, Berth::Free, at);
            of
        };
        let half = |st: &mut Stage, of: Id| {
            st.me().coins = 3000.0;
            let no = st.orders_a_copy(PLAYER, w, plain(of, Kind::True)).expect("it is signed");
            until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.gone >= 4)).expect("somebody does it");
            // (whatever the clock did in one go: it is not over)
            let c = st.soc.copying(no).expect("in the book").clone();
            assert!(c.opened <= 0.0 && c.copy != 0, "it has gone too fast to see");
            st.soc.put_android(c.copy, Berth::Held(PLAYER), at);
            until(&mut st.soc, 0.3, |s| s.copying(no).is_none()).expect("that is the end of it");
            c.copy
        };
        let of = make(&mut st);
        let id = half(&mut st, of);
        let (a, b) = (droid(&st.soc, of).clone(), droid(&st.soc, id).clone());
        assert!(a.on && a.torso.is_some() && a.owner == PLAYER && a.berth == Berth::Free, "she has what she came on");
        assert!(!b.on && b.owner == PLAYER && b.berth == Berth::Held(PLAYER) && twin(&st.soc, id).upto.is_some() && !st.soc.p(id).memory.is_empty() && st.soc.p(id).memory.len() < st.soc.p(of).memory.len());
        assert!(st.soc.twins_of(of) == [id] && as_it_knows(&st.soc, of).is_some_and(|t| t.contains("stopped before it was done")), "she has seen it come up");
        in_order(&st.soc);
        // ---- it can have the rest
        assert_eq!((st.soc.may_go_on(of, id), st.soc.left_in_the_middle(of)), (Ok(()), Some(id)));
        let o = st.copies_offered(of);
        assert!(o.iter().filter(|o| o.rest.is_some()).map(|o| o.kind).eq([Kind::True]) && o[0].rest.is_some_and(|r| r.0 == id && r.1 < o[0].price[0]));
        let form = Form { rest: id, ..plain(of, Kind::True) };
        st.soc.put_android(id, Berth::Free, [at[0] + 400.0, at[1], at[2]]);
        assert!(st.orders_a_copy(PLAYER, w, form.clone()).is_err_and(|e| e.contains("both here")), "they would have to have both");
        // (and there one stands, with the one of them under one's arm)
        st.soc.put_android(id, Berth::Held(PLAYER), at);
        (st.you.pos, st.me().at) = (Vec3::from(at), at);
        assert!(!st.soc.has_a_works(y) || st.soc.copy_is_possible(PLAYER, y, &form).is_err(), "in the scrap works they begin with a pot");
        let (n, coins) = (st.soc.people.len(), st.me().coins);
        let no = st.orders_a_copy(PLAYER, w, form).expect("it is signed");
        assert!((coins - st.me().coins - 24.0).abs() < 0.01 && st.soc.being_copied(id).is_some());
        until(&mut st.soc, 3.0, |s| s.copying(no).is_some_and(|c| c.run == Run::Over)).expect("somebody does it");
        assert!(st.soc.people.len() == n && droid(&st.soc, id).on && twin(&st.soc, id).upto.is_none() && twin(&st.soc, id).kind == Kind::True, "nobody new: it is the same one, and there is nothing missing in it");
        assert!(told(&st.soc, id, of) == told(&st.soc, of, of) || twin(&st.soc, id).gap || st.soc.copying(no).is_some_and(|c| c.has_gone_wrong(Ill::Muddled)), "it has all of it now");
        assert!(st.soc.twins_of(of) == [id] && st.soc.left_in_the_middle(of).is_none() && st.soc.p(id).tie(of).is_some());
        in_order(&st.soc);
        // ---- or somebody wakes it as it is, and then nobody writes over what it has seen since
        let of = make(&mut st);
        let id = half(&mut st, of);
        st.soc.switch_android(id, true, PLAYER);
        assert!(droid(&st.soc, id).on && as_it_knows(&st.soc, id).is_some_and(|t| t.contains("people correct you")));
        let refused = Form { rest: id, ..plain(of, Kind::True) };
        assert!(st.soc.left_in_the_middle(of).is_none() && st.orders_a_copy(PLAYER, w, refused).is_err_and(|e| e.contains("awake since")));
        in_order(&st.soc);
    }

    /// When it is over the light goes out down there, and the table goes round with both of them on it: because somebody has asked for it, or because whoever has the lever has thought of it by themselves. She
    /// has the other one's ticket when they come up, and the other one has hers, her feet, and everybody who was hers.
    #[test]
    fn they_are_turned_round_in_the_dark_down_there() {
        let (mut s, y) = down_there();
        for own_idea in [false, true] {
            let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
            let (name, body) = (s.p(of).name(), droid(&s, of).torso.expect("she is whole").seed);
            s.copying_for(y, owner, Form { mint: true, ..plain(of, Kind::True) }, 90.0, Run::Waits);
            goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 2));
            let no = s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").no;
            if own_idea {
                // (one who enjoys it, and has thrown a coin)
                s.at_that(no, |_, c| { c.cruel = 0.9; if (c.seed & 1 == 0) == c.form.mint { c.seed ^= 1 } });
                assert!(s.copying(no).expect("in the book").has_an_idea());
            } else {
                assert!(s.wants_them_turned(no).is_ok_and(|t| t.contains("the table goes round")) && s.wants_them_turned(no).is_err());
            }
            goes_on(&mut s, y, of, 0.5, |s| s.copying(no).is_some_and(|c| c.run == Run::Over));
            let id = s.copying(no).expect("in the book").copy;
            assert!(s.p(of).name() == name && droid(&s, of).berth.line().is_some() && droid(&s, id).berth.line().is_some(), "both of them sit there still");
            goes_on(&mut s, y, of, 0.5, |s| twin(s, of).swapped);
            assert_eq!((s.p(id).name(), s.p(of).name()), (name.clone(), format!("{name}/2")));
            goes_on(&mut s, y, of, 1.0, |s| [of, id].iter().any(|i| droid(s, *i).torso.is_some()));
            assert!(droid(&s, id).torso.is_some_and(|t| t.seed == body) && droid(&s, of).torso.is_none(), "the one with the ticket has the feet");
            assert!([of, id].iter().all(|i| droid(&s, *i).owner == owner && droid(&s, *i).on && s.p(*i).alive()));
            until_up(&mut s, y, of, no);
            assert!(as_it_knows(&s, of).is_some_and(|t| t.contains("wrong way")) && as_it_knows(&s, id).is_some_and(|t| t.contains("have not said so")));
        }
        in_order(&s);
    }

    /// Down there as well: whoever has paid for it may take the other one out before it has opened its eyes, and she comes up by herself, and has what she came on.
    #[test]
    fn half_of_it_can_be_taken_out_of_the_works() {
        let (mut s, y) = down_there();
        s.people[PLAYER as usize].died = None;
        let (of, _) = her(&mut s, y, Class::Nandroid);
        s.give_android(of, PLAYER);
        s.copying_for(y, PLAYER, plain(of, Kind::True), 0.0, Run::Waits);
        goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 3));
        let (c, at) = (s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").clone(), s.entry(y));
        assert!(c.opened <= 0.0 && c.copy != 0);
        s.put_android(c.copy, Berth::Held(PLAYER), at);
        goes_on(&mut s, y, of, 1.0, |s| droid(s, of).torso.is_some());
        until_up(&mut s, y, of, c.no);
        let (a, b) = (droid(&s, of), droid(&s, c.copy));
        assert!(a.on && a.owner == PLAYER && a.berth == Berth::Free && s.is_in(of, y), "{}", how_it_stands(&s, y, of));
        assert!(!b.on && b.owner == PLAYER && b.berth == Berth::Held(PLAYER) && twin(&s, c.copy).upto.is_some());
        let m = s.works.mills.at(y).expect("a works");
        assert!(m.orders.iter().all(|o| o.by != PLAYER) && m.token_of(of).is_none() && m.token_of(c.copy).is_none(), "and nobody begins with it again: {}", how_it_stands(&s, y, of));
        assert_eq!(s.may_go_on(of, c.copy), Ok(()), "{:?}; {:?}; {:?}", twin(&s, c.copy), droid(&s, c.copy).past.iter().map(|p| (p.what, p.when)).collect::<Vec<_>>(), s.p(c.copy).memory.iter().map(|m| (m.act, m.when)).collect::<Vec<_>>());
        in_order(&s);
    }

    /// The world is written down while the two of them sit there and it is half done, and is opened again; and they come up all the same, and are who they would have been.
    #[test]
    fn a_works_can_be_saved_in_the_middle_of_it() {
        let end = |saved: bool| {
            let (mut s, y) = down_there();
            let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
            s.copying_for(y, owner, Form { mint: true, ..plain(of, Kind::True) }, 90.0, Run::Waits);
            goes_on(&mut s, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.gone >= 4));
            let c = s.works.copies.iter().find(|c| c.form.of == of).expect("in the book").clone();
            if saved {
                let works = serde_json::to_string(&s.works).expect("written");
                let (a, b) = (serde_json::to_string(s.p(of)).expect("written"), serde_json::to_string(s.p(c.copy)).expect("written"));
                s.works = serde_json::from_str(&works).expect("read");
                (s.people[of as usize], s.people[c.copy as usize]) = (serde_json::from_str(&a).expect("read"), serde_json::from_str(&b).expect("read"));
                s.works.mills.fitted = true;
                let c = s.copying(c.no).expect("in the book");
                assert!(c.gone >= 4 && c.run == Run::Works && c.station && c.left.is_some(), "{c:?}");
            }
            goes_on(&mut s, y, of, 1.0, |s| [of, c.copy].iter().any(|i| droid(s, *i).torso.is_some()));
            until_up(&mut s, y, of, c.no);
            in_order(&s);
            assert!(droid(&s, of).torso.is_some() && droid(&s, of).on && droid(&s, c.copy).on && droid(&s, c.copy).owner == owner && twin(&s, c.copy).upto.is_none());
            (told(&s, c.copy, of), s.p(c.copy).name(), droid(&s, c.copy).head.seed, droid(&s, c.copy).head.grade)
        };
        let (a, b) = (end(true), end(false));
        assert_eq!((a.1, a.2, a.3), (b.1, b.2, b.3));
        // (a second or two may have gone by between the two of them)
        assert_eq!(a.0.iter().map(|m| (m.0, m.1, m.2)).collect::<Vec<_>>(), b.0.iter().map(|m| (m.0, m.1, m.2)).collect::<Vec<_>>());
    }

    /// It may take a name that is only its own, on some night or other, when it has been about for some days; and she is relieved, or she is not.
    #[test]
    fn it_may_take_a_name_of_its_own() {
        let (mut s, w, _) = both();
        let mut named = 0;
        for c in Class::ALL {
            let (of, [owner, ..]) = her(&mut s, w, c);
            let (_, id) = copied(&mut s, w, owner, plain(of, Kind::True));
            let was = s.p(id).given.clone();
            s.clock.t += DAY;
            s.a_night_as_two(id);
            assert_eq!(s.p(id).given, was, "not on the first of them");
            for _ in 0..200 {
                s.clock.t += DAY;
                s.a_night_as_two(id);
                if twin(&s, id).named { break }
            }
            if twin(&s, id).named {
                named += 1;
                assert!(s.p(id).given != was && s.p(of).given == was && s.p(id).journal.iter().any(|n| n.text.contains("is taken")) && s.p(of).journal.iter().any(|n| n.text.contains(&s.p(id).given)));
                assert!(as_it_knows(&s, id).is_some_and(|t| t.contains("a name of your own")));
                let now = s.p(id).given.clone();
                (0..30).for_each(|_| { s.clock.t += DAY; s.a_night_as_two(id) });
                assert_eq!(s.p(id).given, now, "once is enough");
            }
        }
        assert!(named >= 4, "{named} of five");
        in_order(&s);
    }

    /// Hers do not change. The other one belongs to whoever has paid; and one that is its own, and has it done to itself, has nobody whose the other one would be: it is nobody's, until somebody says otherwise.
    #[test]
    fn the_papers_are_as_they_should_be() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, _]) = her(&mut s, w, Class::Nandroid);
        let (_, id) = copied(&mut s, w, owner, plain(of, Kind::True));
        assert_eq!((droid(&s, of).owner, droid(&s, id).owner), (owner, owner));
        s.give_android(id, kind);
        assert_eq!((droid(&s, of).owner, droid(&s, id).owner), (owner, kind), "the one can be sold, and the other one stays");
        let (of, _) = her(&mut s, w, Class::Misc);
        s.give_android(of, 0);
        let q = s.people[of as usize].droid.as_deref_mut().expect("made");
        (q.owner, q.firm) = (0, None);
        s.copy_is_possible(of, w, &plain(of, Kind::Gentle)).expect("it may sign for itself");
        assert!(s.copy_is_possible(kind, w, &plain(of, Kind::True)).is_err(), "and nobody else may");
        let (_, id) = copied(&mut s, w, of, plain(of, Kind::True));
        assert!(droid(&s, id).owner == 0 && droid(&s, id).firm.is_none() && droid(&s, of).owner == 0 && droid(&s, of).firm.is_none(), "{:?} {:?}", droid(&s, id).owner, droid(&s, id).firm);
        assert_eq!(s.p(id).home.map(|h| (h.town, h.lot)), s.p(of).home.map(|h| (h.town, h.lot)), "it goes along with her");
        in_order(&s);
    }

    /// Whoever has known her for years has the other one before them, and it says good morning. They have half of it for that one, and something else besides; children are not afraid of it; and whoever was fond
    /// of her can look at the one of them, or at the other. And to anybody across the street the two are one.
    #[test]
    fn whoever_knew_her_has_half_of_it_for_the_other_one() {
        let (mut s, w, _) = both();
        let (of, [owner, kind, cruel]) = her(&mut s, w, Class::Nandroid);
        let (_, id) = copied(&mut s, w, owner, Form { mint: true, ..plain(of, Kind::True) });
        let (mut hers, mut its) = (0, 0);
        // (whoever has taken it home has met it on the way)
        let (a, b) = (*s.p(owner).tie(of).expect("theirs"), *s.p(owner).tie(id).expect("and it is as well"));
        assert!(b.known > 0.2 && b.known < a.known * 0.7 && b.fear > 0.0 && (a.like - b.like).abs() > 0.15, "{a:?} {b:?}");
        for who in [kind, cruel] {
            let was = *s.p(who).tie(of).expect("they know her");
            s.sees_double(who, id);
            let (a, b) = (*s.p(who).tie(of).expect("still"), *s.p(who).tie(id).expect("they have met it"));
            assert!((b.known - was.known * 0.5).abs() < 1e-3 && (b.trust - was.trust * 0.5).abs() < 1e-3 && b.fear > 0.0, "{b:?}");
            let (x, y) = (was.like - a.like, was.like * 0.6 - b.like);
            if was.like > 0.45 {
                assert!((x - 0.45).abs() < 1e-3 && y.abs() < 1e-3 || x.abs() < 1e-3 && (y - 0.45).abs() < 1e-3, "at the one or at the other: {x} {y}");
                if x > 0.1 { hers += 1 } else { its += 1 }
            } else {
                assert!(x.abs() < 1e-3 && y.abs() < 1e-3);
            }
            let b = s.p(who).tie(id).copied();
            s.sees_double(who, id);
            assert_eq!(b.map(|b| b.like.to_bits()), s.p(who).tie(id).map(|b| b.like.to_bits()), "once");
        }
        assert_eq!(hers + its, 1);
        let c = s.clock;
        if let Some(child) = s.people.iter().find(|q| q.alive() && !q.made() && !q.adult(&c) && q.town == w.0 && q.age(&c) > 4.0).map(|q| q.id) {
            let now = c.t;
            let t = s.people[child as usize].tie_mut(of, now);
            (t.like, t.known, t.trust) = (0.6, 0.6, 0.6);
            s.sees_double(child, id);
            let t = *s.p(child).tie(id).expect("they have met it");
            assert!(t.fear == 0.0 && (t.like - 0.36).abs() < 1e-3);
        }
        // ---- and to whoever has never spoken to either of them there is one of them
        let desk = s.lots.iter().filter(|(l, f)| l.0 == w.0 && !matches!(f.trade, ANDROID_FACTORY | RECYCLER) && !f.staff.is_empty() && ARCHES[f.trade as usize].cat != Cat::Home).map(|(l, _)| *l).min().expect("a shop");
        let (of, _) = her(&mut s, w, Class::Nandroid);
        s.assign_android(of, desk, Role::Clerk);
        let (_, id) = copied(&mut s, w, of, Form { mint: true, post: Some((desk, Role::Clerk)), ..plain(of, Kind::True) });
        let coat = s.p(of).wear.clone();
        s.people[id as usize].wear = coat;
        let h = droid(&s, of).head;
        // (nine years have left her with somebody else's arm, or a leg of another colour: that is what one does not forget. Without that)
        for i in [of, id] {
            let d = s.people[i as usize].droid.as_deref_mut().expect("made");
            for x in d.torso.iter_mut().chain(d.limbs.iter_mut().flatten()) { (x.class, x.model, x.grade, x.coat) = (h.class, h.model, 4, h.coat) }
        }
        assert!(droid(&s, of).lacks().next().is_none() && droid(&s, id).lacks().next().is_none() && h.grade > 1);
        assert!(s.alike(of).contains(&id) && s.alike(id).contains(&of), "whoever has seen the one has seen the other: {:?} {:?}; {:?} {:?}", s.alike(of), s.alike(id), s.p(of).town, s.p(id).town);
        in_order(&s);
    }

    /// For a minute the two of them hardly look at anything else, and in the first hours it is every third look; and then it goes by what they are to one another.
    #[test]
    fn they_look_at_each_other_and_then_it_depends() {
        let mut st = room();
        let of = head(&mut st, Class::Nandroid, Vec3::new(4.5, 64.0, 4.5));
        let l = st.soc.houses().first().map(|h| h.0).unwrap_or((0, 0));
        let no = st.soc.copying_for(l, 0, plain(of, Kind::True), 0.0, Run::Bench);
        st.soc.at_that(no, |_, c| c.stopped = true);
        st.soc.double_is_seated(no, 0, false);
        let id = st.soc.double_begins(no);
        st.put_android(id, Berth::Free, Vec3::new(3.6, 64.0, 4.5));
        st.embody(id);
        (0..11).for_each(|k| st.soc.double_is_given(no, k));
        st.soc.double_opens_its_eyes(no);
        // (it has been cleared away, and they stand on a shelf)
        st.soc.works.copies.clear();
        let looks = |st: &mut Stage, secs: f32| {
            let (mut n, mut all) = ([0usize; 2], 0usize);
            for _ in 0..(secs / 0.1) as usize {
                st.tick(0.1);
                all += 1;
                for (k, (i, o)) in [(of, id), (id, of)].into_iter().enumerate() {
                    n[k] += st.get(i).is_some_and(|a| a.focus.who == o && a.focus.until >= st.time) as usize;
                }
            }
            n.map(|n| n as f32 / all as f32)
        };
        let first = looks(&mut st, 50.0);
        let set = |st: &mut Stage, days: f64, like: f32, fear: f32| {
            let now = st.soc.clock.t;
            for (i, o) in [(of, id), (id, of)] {
                st.soc.people[i as usize].droid.as_deref_mut().expect("made").twin_mut().when = now - days * DAY;
                let t = st.soc.people[i as usize].tie_mut(o, now);
                (t.like, t.fear) = (like, fear);
            }
        };
        set(&mut st, 0.15, 0.3, 0.3);
        let hours = looks(&mut st, 60.0);
        set(&mut st, 3.0, 0.8, 0.0);
        let fond = looks(&mut st, 60.0);
        set(&mut st, 3.0, 0.1, 0.6);
        let afraid = looks(&mut st, 60.0);
        eprintln!("so much of the time the one looks at the other, and the other at the one: in the first minute {first:.2?}, in the first hours {hours:.2?}; and after days, if they are fond {fond:.2?}, and if they are afraid {afraid:.2?}");
        for k in 0..2 {
            assert!(first[k] > 0.5 && hours[k] < first[k] - 0.1 && (0.1..0.62).contains(&hours[k]) && fond[k] > 0.35 && afraid[k] < 0.4 && afraid[k] < fond[k] * 0.6);
        }
    }

    /// Where there is no station for it somebody does it by hand, and it can be looked at: the skull, the eyes, one plate after the other, the hair, and then the paint, coat by coat. What is there does not go
    /// away again, and in the second in which it opens its eyes all of it is where it belongs.
    #[test]
    fn in_the_frames_it_comes_together_piece_by_piece() {
        let (mut st, w, _) = visit();
        let h = st.soc.fitters(w)[0];
        let k = st.soc.places_in(w).iter().find(|q| matches!(q.kind, p::WAKING_FRAME | p::HEAD_SHELF)).map(cradle).expect("a place for a head");
        for (kind, notch) in [(Kind::True, 4), (Kind::Part, 1), (Kind::Part, 3), (Kind::Other, 4)] {
            let (of, _) = her(&mut st.soc, w, Class::Nandroid);
            let no = st.soc.copying_for(w, 0, Form { notch, ..plain(of, kind) }, 0.0, Run::Bench);
            st.soc.at_that(no, |_, c| c.cradles = [Some(k); 2]);
            st.soc.double_is_seated(no, h, false);
            assert!(st.halves().is_empty(), "nobody looks on");
            st.soc.live.insert(of);
            let (mut was, mut stages) = (None::<Half>, BTreeSet::new());
            for t in 0..400 {
                st.soc.at_that(no, |_, c| c.t = t as f32 * 0.5);
                st.soc.does_what_is_due(no);
                let v = st.halves();
                let Some(q) = v.first().cloned() else { break };
                if let Some(o) = &was {
                    assert!(q.pieces.iter().zip(&o.pieces).chain(q.paint.iter().zip(&o.paint)).all(|(a, b)| a >= b), "{kind:?}, after {} s something has come off again", t as f32 * 0.5);
                }
                stages.insert(q.pieces.iter().filter(|p| **p >= 1.0).count());
                was = Some(q);
            }
            let (q, c) = (was.expect("there was something to be seen"), st.soc.copying(no).expect("in the book").clone());
            assert!(c.opened > 0.0 && st.halves().is_empty(), "now it is itself");
            assert!(q.pieces.iter().chain(&q.paint).all(|p| *p >= 1.0) && q.id == c.copy && q.of == of && q.like, "{kind:?}: {q:?}");
            let hers = droid(&st.soc, c.copy).head;
            assert!((q.head.class, q.head.model, q.head.grade, q.head.wear, q.head.seed) == (hers.class, hers.model, hers.grade, hers.wear, hers.seed), "{kind:?}: and it has the head that one has seen: {:?} {hers:?}", q.head);
            assert!(stages.len() >= match (kind, notch) { (Kind::True, _) => 18, (Kind::Part, 3) => 18, _ => 2 }, "{kind:?} {notch}: {stages:?}");
            st.soc.works.copies.clear();
        }
    }

    /// It is worn, and it is dear to them. Some night or other it crosses their mind, and on one of the days after that they go there with it on their own feet, have it done, and take home whoever comes of it. Nobody has
    /// asked them to, and nobody looks on; and it is they who pay for it.
    #[test]
    fn somebody_of_the_town_thinks_of_it_by_themselves() {
        let (mut s, w, y) = both();
        let v: Vec<(Id, Id)> = (0..6).map(|k| {
            let (of, [owner, ..]) = her(&mut s, w, Class::ALL[k % 5]);
            let h = &mut s.people[of as usize].droid.as_deref_mut().expect("made").head;
            (h.grade, h.wear) = (2, 70);
            let now = s.clock.t;
            let t = s.people[owner as usize].tie_mut(of, now);
            (t.like, t.known) = (0.95, 1.0);
            s.people[owner as usize].coins = 4000.0;
            let at = s.entry(s.p(owner).home.map(|h| (h.town, h.lot)).expect("a home"));
            s.put_android(of, Berth::Free, at);
            (of, owner)
        }).collect();
        let wants: Vec<Option<(Kind, f32)>> = v.iter().map(|x| s.would_have_another(x.0)).collect();
        eprintln!("tonight: {wants:?}");
        let done = |s: &Society| v.iter().find_map(|(of, o)| s.twins_of(*of).first().copied().filter(|i| droid(s, *i).on).map(|i| (*of, *o, i)));
        let (mut thought, mut took) = (None, 0.0);
        // (what is on their minds, and how far it has got, for whoever wants to know why nothing comes of it)
        let from = s.clock.t;
        let mut said: Vec<String> = vec![String::new(); v.len()];
        let mut notes = |s: &Society| for (n, (of, o)) in v.iter().enumerate() {
            let want = s.works.wants.get(o).map(|w| format!("wants {:?} for {:.0}, {:.2}, tried {}", w.aim, w.coins, w.much, w.tried));
            let c = s.works.copies.iter().find(|c| c.form.of == *of).map(|c| format!("no {} at {:?}: {:?}", c.no, c.lot, c.run));
            let line = format!("{} with {} ({:.0} coins, grade {}): {want:?} {c:?} {:?}", s.p(*o).name(), s.p(*of).name(), s.p(*o).coins, droid(s, *of).head.grade, s.where_about_parts(*o).map(|x| x.0));
            if (want.is_some() || c.is_some() || !said[n].is_empty()) && said[n] != line {
                eprintln!("  after {:.1} days: {line}", (s.clock.t - from) / DAY);
                said[n] = line;
            }
        };
        for day in 0..60 {
            // (most people have it mended, and then it is not worn any more. These have never got round to it)
            if thought.is_none() {
                for (of, _) in &v {
                    let h = &mut s.people[*of as usize].droid.as_deref_mut().expect("made").head;
                    (h.grade, h.wear) = (2, 70);
                }
            }
            let hours = until(&mut s, 1.0, |s| {
                notes(s);
                if thought.is_none() { thought = v.iter().find(|x| s.works.wants.get(&x.1).is_some_and(|w| matches!(w.aim, Aim::Copy(_)))).map(|x| (x.1, s.clock.t)); }
                done(s).is_some()
            });
            if let Some(h) = hours { took = day as f64 * 24.0 + h; break }
        }
        assert!(took > 0.0, "it crosses nobody's mind");
        let (of, owner, id) = done(&s).expect("just now");
        let (thinker, when) = thought.expect("somebody has thought of it first");
        assert!(s.clock.t - when < 8.0 * DAY, "whoever has made up their mind does not put it off for weeks: {:.1} days", (s.clock.t - when) / DAY);
        eprintln!("{} has thought of it, and {:.1} hours after that {} looks at {}", s.p(thinker).name(), (s.clock.t - when) / HOUR, s.p(of).name(), s.p(id).name());
        assert!(took > 1.0 && s.p(owner).coins < 3950.0 && s.p(of).memory.iter().any(|m| m.act == Deed::Copied && m.by == owner), "it was they who had it done, and they have paid for it");
        until(&mut s, 3.0, |s| s.works.copies.iter().all(|c| c.form.of != of)).unwrap_or_else(|| panic!("it is not cleared away: {}", how_it_stands(&s, y, of)));
        let mine = [of, id].into_iter().filter(|i| droid(&s, *i).owner == owner).count();
        assert!(mine >= 1 && droid(&s, id).owner == owner && s.is_in(id, s.p(owner).home.map(|h| (h.town, h.lot)).expect("a home")) || droid(&s, id).torso.is_some(), "whoever has come of it is theirs, and has gone home with them: {}", how_it_stands(&s, y, of));
        in_order(&s);
    }

    /// Wherever androids are made somebody could begin with it on any working day, all over the world: there are two places side by side in the frames there, and by eleven in the morning there is somebody at work who
    /// can do it. Whoever has signed for it is not kept waiting until the money is given back.
    #[test]
    fn every_house_that_makes_them_can_make_another() {
        let mut s = super::super::society::tests::world(5);
        let mut houses: Vec<Place> = s.lots.keys().copied().filter(|l| s.arch(*l) == ANDROID_FACTORY && s.land.stands(*l) && !s.fitters(*l).is_empty()).collect();
        houses.sort_unstable();
        assert!(!houses.is_empty());
        let mut good: std::collections::BTreeMap<Place, [bool; 2]> = houses.iter().map(|l| (*l, [false; 2])).collect();
        for _ in 0..2 * 24 {
            let t = s.clock.t + HOUR;
            s.advance(t);
            if !(10.0..16.0).contains(&s.clock.hour()) { continue }
            for l in &houses {
                let at = !s.at_work(*l).is_empty();
                let free: Vec<berths::Place> = s.places_in(*l).iter().filter(|q| matches!(q.kind, p::WAKING_FRAME | p::HEAD_SHELF) && s.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place)).copied().collect();
                let two = free.iter().any(|a| free.iter().any(|b| b.prop == a.prop && b.place > a.place));
                let g = good.get_mut(l).expect("one of them");
                (g[0], g[1]) = (g[0] || at, g[1] || two);
            }
        }
        let mut bad = vec![];
        for l in &houses {
            let all = s.places_in(*l);
            let n = |k: u16| (all.iter().filter(|q| q.kind == k).count(), all.iter().filter(|q| q.kind == k && s.whoever_is_in(q.prop).iter().any(|o| o.0 == q.place)).count());
            let line = format!("{:?} {}: {} who could, frames {:?}, shelves {:?}; {:?}", l, s.lots[l].name, s.fitters(*l).len(), n(p::WAKING_FRAME), n(p::HEAD_SHELF), good[l]);
            eprintln!("{line}");
            if good[l] != [true; 2] { bad.push(line) }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// The lever on the page is the lever at the station: with it up everything stands in that second, for as long as anybody likes, and she is awake; and with it down it goes on from there.
    #[test]
    fn down_there_it_stands_still_as_long_as_somebody_likes() {
        let (s, y) = down_there();
        let mut st = Stage::new(s, super::super::ropes::tests::floor());
        let (of, [owner, ..]) = her(&mut st.soc, y, Class::Basic);
        st.soc.copying_for(y, owner, plain(of, Kind::True), 90.0, Run::Waits);
        goes_on(&mut st.soc, y, of, 1.0, |s| s.works.copies.iter().any(|c| c.form.of == of && c.has & 1 == 1));
        let no = st.soc.works.copies.iter().find(|c| c.form.of == of).expect("in the book").no;
        let clock = |s: &Society| s.copy_clock(s.copying(no).expect("in the book")).expect("a station does it");
        st.stops_the_copyist(no, true);
        let at = clock(&st.soc);
        assert!(at.2 && at.0 > 5.0 && at.1 > at.0, "{at:?}");
        for _ in 0..2000 { let t = st.soc.clock.t + 0.5; st.soc.clock.t = t; st.soc.runs_on(y, t); }
        assert!((clock(&st.soc).0 - at.0).abs() < 0.3 && st.soc.p(of).wakeful(), "{at:?} {:?}", clock(&st.soc));
        st.stops_the_copyist(no, false);
        assert!(!clock(&st.soc).2);
        goes_on(&mut st.soc, y, of, 0.5, |s| s.copying(no).is_none_or(|c| c.opened > 0.0));
        assert!(st.soc.copying(no).is_some_and(|c| c.copy != 0));
    }

    /// The hall is full of people who have been brought. Whoever has been paid for goes over the scales before all of them, and from there straight down to where it is done.
    #[test]
    fn whoever_has_been_paid_for_goes_before_the_others() {
        let (mut s, y) = down_there();
        let others: Vec<Id> = (0..5).map(|k| her(&mut s, y, Class::ALL[k % 5]).0).collect();
        for o in &others {
            s.sent_to_the_yard(*o, 0, y);
        }
        let (of, [owner, ..]) = her(&mut s, y, Class::Nandroid);
        s.copying_for(y, owner, plain(of, Kind::True), 90.0, Run::Waits);
        let gate: Vec<Id> = s.works.mills.at(y).expect("a works").gate.iter().map(|a| a.who).collect();
        assert!(gate.len() >= 4 && gate[0] == of, "{gate:?}, and she is {of}");
        // ---- where she is, and since when
        let from = s.clock.t;
        let mut way: Vec<(String, f64)> = vec![];
        while s.works.copies.iter().all(|c| c.form.of != of) && s.clock.t < from + DAY {
            let at = s.asks_after(y, of).map(|x| x.state).unwrap_or_default();
            if way.last().is_none_or(|w| w.0 != at) { way.push((at, (s.clock.t - from) / s.pace as f64)); }
            s.clock.t += 0.25;
            s.runs_on(y, s.clock.t);
        }
        let took = (s.clock.t - from) / s.pace as f64;
        for (at, t) in &way { eprintln!("  after {t:.0} s: {at}") }
        eprintln!("in the cradle after {took:.0} s");
        // (the cups go no faster for her than for anybody, and it is a long way down)
        assert!(took < 600.0, "{took:.0} seconds, and somebody stands there and waits for her");
    }
}
