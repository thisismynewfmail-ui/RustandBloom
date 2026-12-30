//! Parts: what comes off somebody and what goes on, with whose leave, what that is like, and what is asked for them.
//!
//! Anything fits anything, and nothing comes off without its being the worse for it (`Droid::take`, `Droid::fit`). Whoever does it,
//! at whatever bench, comes through here: whose it is and whether it lets one, the hands it takes, the bag it goes into, and what
//! becomes of whoever it was done to. That is never a scene. They are afraid, or glad; they trust somebody less; there is a hand
//! on them that they look at when there is nothing else to do; and in a year or so they do not look at it any more. Whatever else
//! in the world goes by what people feel, want and can do goes by that as well.
//!
//! The two houses are next door: `bay` is where parts are mended and people made, `scrap` is where they go in the end. What everybody
//! else has to do with parts, who own somebody and are short of money, or are their own and are saving up for a leg, is `owners`.

use super::bay::{Ask, Held, Job};
use super::item::{Skill, Stack};
use super::live::{Bound, Live, React};
use super::made::strain;
use super::mind::Goal;
use super::person::{Deed, Id, Kin, Memory, Person, Role, Voice, PLAYER};
use super::society::Society;
use super::stage::{Event, Noise, Plea, Stage};
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::droid::{Berth, Change, Class, Droid, Go, Limb, Lump, Past, Seat, Soil};
use crate::genome::Temper;
use crate::mood::Mood;
use crate::rng::Rng;
use crate::time::{Clock, DAY, HOUR};
use glam::Vec3;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

pub(super) type Place = (u16, u16);

/// A part a machine at a works can get at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// in the bag, in such a place
    Slot(usize),
    /// on somebody
    Fitted(Id, Seat),
}
#[derive(Clone, Debug)]
pub struct OnBench {
    pub which: Which,
    pub limb: Limb,
    /// "in the bag", or on whom
    pub whose: String,
    /// or is that the place where there is none, and one could be made for it?
    pub there: bool,
}
/// What something costs, in coins and in hours.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bill {
    pub coins: f32,
    pub hours: f32,
}
/// What one can go home with from a showroom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// one that stands there with a ticket on it
    Standing(Id),
    /// one that has to be made
    Order { class: Class, model: u8, coat: u8 },
}
#[derive(Clone, Debug)]
pub struct Offered {
    pub what: Wanted,
    pub name: String,
    /// what the brochure says
    pub words: String,
    pub price: f32,
    /// what its parts are worth, head first, in the order of `Seat::ALL`; none, where there is none
    pub grades: [Option<u8>; 6],
}
/// What there is in the heaps and on the shelves.
#[derive(Clone, Debug, Default)]
pub struct Yard {
    pub parts: Vec<(Lump, f32)>,
    pub heads: Vec<(Id, f32)>,
    /// what is given for a part, against what it is worth: at the best, for one that is worn down to the grade below
    pub pays: f32,
    /// and what they would give just now for each of the parts in the player's bag: its place there, and coins
    pub mine: Vec<(usize, f32)>,
}

/// Something that was done to somebody while nobody was in. They will find out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unfelt {
    pub id: Id,
    /// whose hand it was, if they will know it: whoever switched them off is whoever it was
    pub by: Id,
    pub what: Change,
    pub at: Seat,
    pub limb: Limb,
    /// how much of its own it was
    pub own: f32,
}

/// What the two houses have in hand, and what people have made up their minds about: it is kept with the rest of the books.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Works {
    /// have the houses been fitted out, as they stood on the first morning?
    pub stocked: bool,
    /// work that has been taken in and not been given out again, in the order it came
    pub jobs: Vec<Job>,
    pub next: u32,
    /// who means to do something about a part, or about one of them
    pub wants: FxHashMap<Id, super::owners::Want>,
    /// what is on its way to the press, at which yard
    pub belt: Vec<(Place, super::scrap::Load)>,
    pub unfelt: Vec<Unfelt>,
    /// who is being made a second time, and how far that has got (`double`)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<super::double::Copying>,
    /// the scrap works, and everybody and everything in them (`mill`)
    pub mills: super::mill::Mills,
    /// when the benches were last looked at
    pub seen: f64,
    /// those in sight whom something has been done to in the books, for the stage to see to; and what went through them
    #[serde(skip)]
    pub touched: Vec<Id>,
    #[serde(skip)]
    pub stirred: Vec<(Id, Mood)>,
    /// what there is to tell the player
    #[serde(skip)]
    pub word: Vec<(Tone, String)>,
    /// what is said while somebody is made a second time: by whom, to whom, and how loud
    #[serde(skip)]
    pub aloud: Vec<(Id, Id, String, f32)>,
    /// and when anything was last heard of the work itself, stage seconds
    #[serde(skip)]
    pub hummed: f32,
    /// what a box on the wall of a scrap works has called last, and where, and when (`life::mill::copies`)
    #[serde(skip)]
    pub called: Vec<(i64, f32)>,
}
impl Works {
    /// Somebody has changed places with somebody else in the books: every number in it that is a person's.
    pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for j in &mut self.jobs {
            j.rename(re);
        }
        self.wants = std::mem::take(&mut self.wants).into_iter().map(|(mut who, mut w)| { re(&mut who); re(&mut w.whom); (who, w) }).collect();
        for (_, l) in &mut self.belt {
            l.rename(re);
        }
        self.copies.iter_mut().for_each(|c| c.rename(re));
        self.mills.rename(re);
        for u in &mut self.unfelt {
            [&mut u.id, &mut u.by].into_iter().for_each(re);
            u.limb.rename(re);
        }
    }
}

// ---------------------------------------------------------------------------------------- what a part is worth to anybody

/// What a house asks for a part against what it is worth.
pub const ASKS: f32 = 0.86;
/// What a yard gives for one, against what it will be worth by the time it has come off somebody else (`resale`).
pub const GIVES: f32 = 0.40;
/// Nobody anywhere gives more than this. A grade is worth about a quarter of a part and costs half of that to put back, so whoever
/// gave more than half would be paying people to carry the same arm from one counter to the next.
pub const MOST: f32 = 0.46;

/// What whoever buys a part goes by: the grade under the one it has. That is what it will be by the time it has been on somebody and come
/// off them again; and how far it is worn within its grade they do not ask. So nothing is to be made by having a thing put right only
/// to sell it, wherever one has it from.
pub fn resale(l: &Limb) -> f32 {
    if l.grade == 0 {
        return l.worth() * 0.5;
    }
    Limb { grade: l.grade - 1, wear: 0, ..*l }.worth()
}

/// How dear it is just now: legs go when the pavements freeze, and whatever lifts is wanted when the harvest comes in.
pub fn tide(c: &Clock, l: &Limb) -> f32 {
    let near = |s: f32| (1.0 - ((c.season() - s + 6.0) % 4.0 - 2.0).abs()).max(0.0);
    let (winter, autumn) = (near(3.0), near(2.0));
    0.94 + 0.12 * winter * if l.seat.leg() { 1.0 } else { 0.4 } + 0.10 * autumn * if l.class == Class::Labor && l.seat.arm() { 1.0 } else { 0.2 }
}

// ---------------------------------------------------------------------------------------- what it is to have them on

/// What is to be said of something one has on, by whoever is wearing it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct About {
    pub at: Seat,
    pub limb: Limb,
    /// how much it has become its own: 0 a stranger's .. 1 it does not think about it
    pub own: f32,
    /// it was made with it
    pub mine: bool,
    /// against what it was drawn with: 1 as strong, as clever, and grades better (over nought) or worse than the rest of it
    pub strong: f32,
    pub deft: f32,
    pub better: f32,
    /// a left arm in the right shoulder
    pub crossed: bool,
    /// what is stencilled on it, when that is somebody else's number
    pub number: Option<u8>,
}

impl Droid {
    /// What there is to be said of the part in that socket.
    pub fn about(&self, at: Seat) -> Option<About> {
        let l = *self.limb(at)?;
        let me = self.head.soul;
        let (was, now) = (self.head.model().can, l.model().can);
        let rest: Vec<f32> = self.all().filter(|(s, _)| *s != at).map(|(_, l)| l.sound() * 5.0).collect();
        let mean = rest.iter().sum::<f32>() / rest.len().max(1) as f32;
        let mine = l.first == me && me != 0 || at == Seat::Head;
        Some(About {
            at,
            limb: l,
            own: if at == Seat::Head { 1.0 } else { self.own[at.i() - 1] },
            mine,
            strong: now.lift * (0.35 + 0.65 * l.sound()) / was.lift.max(0.05),
            deft: now.deft * (0.3 + 0.7 * l.sound()) / was.deft.max(0.05),
            better: l.sound() * 5.0 - mean,
            crossed: l.seat != at,
            number: (!mine && l.model().paint.badge == crate::droid::book::Badge::Number).then_some((l.seed % 90 + 10) as u8),
        })
    }
    /// How likely a hand of it is to come down harder than it was meant to: 0 a watchmaker's .. 1 a cup is not safe with it. It is what the
    /// arm was not drawn for, strength first of all; and what it is not used to yet, for one learns to hold back; and what is worn out.
    pub fn clumsy(&self, at: Seat) -> f32 {
        let Some(a) = self.about(at).filter(|a| a.limb.grade > 0) else { return 0.0 };
        let strong = 0.10 * (a.strong - 1.2).clamp(0.0, 4.0) * (1.0 - 0.65 * a.own);
        let blunt = 0.45 * (1.0 - a.deft).max(0.0) * (1.0 - 0.3 * a.own);
        (strong + blunt + 0.30 * (1.0 - a.own) + 0.25 * (0.4 - a.limb.sound()).max(0.0)).clamp(0.0, 1.0)
    }
    /// What its two hands are worth between them for whatever wants doing neatly, 1 being an ordinary pair. (`Able::deft` is the better of
    /// them by itself. But most things take the one to hold and the other to do it; and what has come to grief has to be swept up.)
    pub fn handy(&self) -> f32 {
        let of = |s: Seat| self.limb(s).filter(|l| l.grade > 0).map(|l| l.model().can.deft * (0.3 + 0.7 * l.sound()) * (1.0 - 0.45 * self.clumsy(s)));
        match (of(Seat::ArmL), of(Seat::ArmR)) {
            (Some(a), Some(b)) => 0.6 * a.max(b) + 0.4 * a.min(b),
            (a, b) => 0.62 * a.or(b).unwrap_or(0.0),
        }
    }
}

/// How somebody goes about in a body that is not all their own, or not all there, as far as it changes what they would like to do.
/// (Asked once for every decision and not for every goal.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bent {
    /// would rather not be looked at
    shy: f32,
    /// something in it is made for a fight, or for carrying, and wants to be at it
    rough: f32,
    /// too much trouble to go anywhere for the sake of it
    lame: f32,
}
impl Bent {
    pub fn of(d: &Droid, q: &Temper) -> Bent {
        let o = d.odd();
        // (who was sold as something to look at, and who was not)
        let vain = [0.30, 1.0, 0.85, 0.08, 0.15][d.class() as usize] * (0.55 + 0.9 * q.neuro);
        let a = d.able();
        let drawn = d.model().can;
        Bent {
            shy: (vain * (0.9 * o.missing + 0.45 * o.strange + 0.40 * o.ruin)).min(1.0),
            rough: (0.35 * (a.hit / drawn.hit.max(0.1) - 1.3).max(0.0) + 0.25 * (a.lift / drawn.lift.max(0.1) - 1.3).max(0.0)).min(1.0),
            lame: (1.0 - a.speed / drawn.speed.max(0.1)).clamp(0.0, 1.0),
        }
    }
    /// What that adds to a wish, or takes off it.
    pub fn on(&self, g: Goal) -> f32 {
        match g {
            Goal::Chat | Goal::Visit | Goal::Fun | Goal::Revel | Goal::Busk => -0.34 * self.shy - 0.10 * self.lame,
            Goal::Stroll | Goal::Read | Goal::Worship => -0.22 * self.shy - 0.24 * self.lame,
            Goal::Solitude | Goal::Hide | Goal::Rest => 0.20 * self.shy + 0.08 * self.lame,
            Goal::Guard | Goal::Build => 0.18 * self.rough - 0.15 * self.lame,
            Goal::Work => 0.06 * self.rough,
            _ => 0.0,
        }
    }
}

/// What a hand goes on doing that did it for years, whoever's shoulder it hangs from now.
pub(super) fn habit(role: Role) -> Option<Act> {
    use Role::*;
    Some(match role {
        Librarian => Act::Shelve,
        Servant | Nurse | Waiter | Keeper => Act::Dust,
        Caretaker => Act::Sweep,
        Clerk | Scribe | Banker | Scholar => Act::Write,
        Cook | Baker | Barkeep | Barista => Act::Stir,
        Miner | Mason => Act::Mine,
        Smith | Mechanic | Carpenter | Builder => Act::Hammer,
        Labourer | Porter => Act::Push,
        Guard | Soldier | Captain | Gladiator => Act::Guard,
        Gardener | Farmer => Act::Water,
        // (a `None` by itself would be a trade here)
        _ => return Option::None,
    })
}

/// A night in the body it has: what is strange on it is a little less so. Whoever is easily frightened is longer about it, a part
/// that hurts is noticed for longer, and what was its own to begin with it knows at once.
pub(super) fn settles(d: &mut Droid, year: f32, q: &Temper) {
    let me = d.head.soul;
    let kind = d.class();
    for i in 0..5 {
        let Some(l) = d.limb(Seat::ALL[i + 1]) else { continue };
        let k = (0.45 + 0.65 * l.sound()) * (1.35 - 0.7 * q.neuro) * if l.first == me && me != 0 { 12.0 } else if l.class == kind { 1.3 } else { 1.0 };
        d.own[i] = (d.own[i] + (2.6 * k / year).min(0.5) * (1.0 - d.own[i])).min(1.0);
    }
    // and with the whole of it one comes to terms, or does not
    let o = d.odd();
    let to = ((0.30 * o.strange + 0.65 * o.missing + 0.25 * o.ruin) * (0.55 + 0.9 * q.neuro)).min(1.0);
    d.dread += (to - d.dread) * 0.05;
}

// ---------------------------------------------------------------------------------------- with whose leave

/// With whose leave something is done to somebody's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leave {
    /// by their own hands
    Own,
    /// they let it be done, because of who it is that is doing it
    Trust,
    /// whoever has the papers for them does it, or has it done
    Papers,
    /// nobody was in
    Dark,
    /// they were held, or tied, or had nothing to lift against it
    Force,
}
impl Leave {
    /// What that makes of it.
    fn sting(self) -> f32 {
        match self { Leave::Own => 0.20, Leave::Trust => 0.35, Leave::Papers => 0.75, Leave::Dark => 1.0, Leave::Force => 1.6 }
    }
}

/// How many hands somebody has to do it with, leaving out the one it is about.
pub(super) fn hands_of(p: &Person, but: Option<Seat>) -> u8 {
    let arms = p.body.arms();
    match &p.droid {
        Some(d) => [Seat::ArmL, Seat::ArmR].into_iter().filter(|s| Some(*s) != but && d.limb(*s).is_some_and(|l| l.grade > 0) && arms[(*s == Seat::ArmR) as usize] > 0.3).count() as u8,
        None => arms.into_iter().filter(|a| *a > 0.3).count() as u8,
    }
}
/// What somebody can carry off, one way or another, kilograms: what they cannot lift they can still drag (`Droid::portable`).
fn carries(p: &Person) -> f32 {
    p.droid.as_ref().map_or(110.0, |d| (70.0 * d.able().lift).max(40.0))
}

impl Society {
    /// Does it let them, or can it not help it? `held`: it is tied, or on the ground, or has given in. `gift`: there is something it
    /// has not got, and here is somebody with one of those; nobody says no to that but whoever is afraid of them.
    pub(super) fn with_leave(&self, by: Id, id: Id, held: bool, gift: bool) -> Result<Leave, String> {
        let p = self.p(id);
        let Some(d) = p.droid.as_deref().filter(|_| p.alive()) else { return Err("There is nothing about them that comes off.".into()) };
        if !d.on || d.boot > 0.0 {
            return Ok(Leave::Dark);
        }
        if by == id {
            return Ok(Leave::Own);
        }
        let ph = p.nature();
        let q = &ph.temper;
        let (like, trust, fear) = p.tie(by).map_or((0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear));
        // how much of a no there is left in it
        let bound = d.compelled(q.consc, q.agree);
        // (whoever has no hand and no foot to do anything about it can only say so)
        let helpless = held || hands_of(p, None) == 0 && d.go() == Go::Not || d.berth.bearer() == Some(by);
        let friend = like + trust > 0.75 && fear < 0.4;
        let [it, ..] = crate::droid::names::pronoun(d.model().voice);
        if d.owner == by && by != 0 {
            return if bound > 0.24 || like + trust > 0.1 { Ok(Leave::Papers) } else if helpless { Ok(Leave::Force) } else { Err(format!("{} steps back out of reach. You may have the papers, {it} says.", p.given)) };
        }
        if p.follows == by && by != 0 && fear < 0.6 || friend || gift && !held && fear < 0.5 && like > -0.4 {
            return Ok(Leave::Trust);
        }
        if helpless {
            return Ok(Leave::Force);
        }
        if d.owner != 0 {
            return Err(format!("{} belongs to {}.", p.given, self.p(d.owner).name()));
        }
        if d.firm.is_some() {
            return Err(format!("{} belongs to the house.", p.given));
        }
        // nobody's: it does as it is told, whoever tells it, for as long as anything makes it. Whoever is their own may say no
        if bound > 0.36 { Ok(Leave::Papers) } else { Err(format!("{} would rather {it} were asked first, and by somebody {it} knew.", p.given)) }
    }

    /// How long it takes to have a part off somebody, or to put one on, seconds: whoever has done it often is half as long about it, a body takes
    /// longer than an arm, what has rusted in comes hard, and nobody holds still for it who has not said yes.
    pub fn takes(&self, by: Id, id: Id, at: Seat, how: Leave) -> f32 {
        let q = self.p(by);
        let knows = q.skill(Skill::Metal).max(q.skill(Skill::Craft) * 0.9);
        let d = self.p(id).droid.as_deref();
        let rust = d.and_then(|d| d.limb(at)).map_or(0.0, |l| l.soil(Soil::Rust));
        let first = if at == Seat::Torso { 9.0 } else if at.leg() { 6.5 } else { 5.0 };
        let still = match how { Leave::Own => 1.5, Leave::Force => 1.35, Leave::Papers => 1.0, Leave::Trust | Leave::Dark => 0.85 };
        first * (1.25 - 0.7 * knows) * (1.0 + 0.6 * rust) * still
    }

    /// Something has been done to somebody's body. What they make of it is in what they feel, whom they trust, what they
    /// remember, and how much of themselves they take themselves for. `own` is how much of its own the part was that is gone, or
    /// how much it is of the one that has come; `empty`, that there was nothing there before.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn felt(&mut self, id: Id, by: Id, how: Leave, what: Change, at: Seat, l: &Limb, own: f32, empty: bool) {
        let now = self.clock.t;
        let i = id as usize;
        let q = self.people[i].nature().temper;
        let (role, town) = (self.people[i].role, self.people[i].town);
        let me = id;
        let size = if at == Seat::Torso { 1.0 } else if at.leg() { 0.72 } else { 0.62 };
        let used = strain(role, at).min(1.3);
        let words = self.what_it_writes(id, by, how, what, at, l, empty);
        let p = &mut self.people[i];
        let Some(d) = p.droid.as_deref_mut() else { return };
        if how == Leave::Dark || !d.on {
            // nobody was in. They will find out
            self.works.unfelt.push(Unfelt { id, by, what, at, limb: *l, own });
            return;
        }
        let mine = l.first == me;
        let (k, nerve) = (how.sting(), 0.45 + 1.1 * q.neuro);
        let mut h = Mood::default();
        let (mut like, mut trust, mut fear) = (0.0f32, 0.0f32, 0.0f32);
        let mut told = None;
        match what {
            Change::Lost | Change::Shot | Change::Broke => {
                let bond = 0.25 + 0.75 * own;
                // something that never became its own, and was falling to bits, is no loss to anybody
                let rid = own < 0.3 && l.grade <= 2 && !mine;
                let k = if rid { k * 0.45 } else { k };
                h.fear = 0.42 * k * nerve * (0.6 + 0.4 * size);
                h.surprise = 0.5;
                h.sadness = 0.34 * bond * size * k.min(1.0);
                h.grief = if mine { 0.50 * size * k.min(1.0) } else { 0.0 };
                h.anger = if how == Leave::Force { 0.15 + 0.6 * q.aggro } else { 0.0 };
                h.joy = if rid && how != Leave::Force { 0.15 } else { 0.0 };
                p.need.safety = (p.need.safety - 0.26 * k * size).max(0.0);
                p.need.comfort = (p.need.comfort - 0.22 * size).max(0.0);
                p.need.purpose = (p.need.purpose - 0.24 * used).max(0.0);
                d.dread = (d.dread + if rid { -0.03 } else { (0.05 + 0.13 * bond) * k * size * nerve }).clamp(0.0, 1.0);
                (like, trust, fear) = (-0.20 * k * k * bond * size, -0.18 * k * k * size, 0.22 * k * k * nerve * size);
                if how != Leave::Own {
                    told = Some((Deed::Unlimbed, -(0.12 + 0.42 * k * bond * size).min(0.95)));
                }
            }
            Change::Fitted => {
                let fine = l.sound();
                let soiled = (l.soil(Soil::Dirt) + l.soil(Soil::Rust) + l.soil(Soil::Oil)) / 3.0;
                // its own again is worth more than any new one; a stranger's is worth what it can do, less whose it was
                let good = if mine { 0.95 } else { (0.30 * empty as u8 as f32 + 0.75 * (fine - 0.35) + 0.30 * own - 0.25 * soiled).clamp(-0.45, 0.85) };
                h.joy = good.max(0.0) * 0.8;
                h.surprise = 0.35;
                h.disgust = if mine { 0.0 } else { ((0.45 - own) * 0.6 + 0.5 * soiled).clamp(0.0, 0.6) * nerve };
                h.fear = if mine { 0.0 } else { 0.10 * k * nerve };
                // one's own arm, and one had stopped looking for it
                h.love = if mine { 0.3 } else { 0.0 };
                p.need.comfort = (p.need.comfort + 0.18 * empty as u8 as f32 + 0.10 * good).clamp(0.0, 1.0);
                p.need.purpose = (p.need.purpose + 0.22 * used * empty as u8 as f32).min(1.0);
                p.mood.pride = (p.mood.pride + (0.4 * (fine - 0.7)).max(0.0)).min(1.0);
                d.dread = (d.dread - 0.20 * good - 0.08 * empty as u8 as f32 + if mine { 0.0 } else { 0.04 * nerve }).clamp(0.0, 1.0);
                if how != Leave::Force {
                    (like, trust, fear) = (0.34 * good, 0.22 * good, -0.12 * good.max(0.0));
                }
                if how != Leave::Own {
                    told = Some(if good > 0.0 { (Deed::Healed, 0.20 + 0.55 * good) } else { (Deed::Unlimbed, -0.15) });
                }
            }
            // (`own` says how many grades that was)
            Change::Mended => {
                let good = (0.16 * own).min(0.6);
                (h.joy, h.surprise) = (good, 0.2);
                p.need.comfort = (p.need.comfort + 0.12 * own).min(1.0);
                d.dread = (d.dread - 0.05 * own).max(0.0);
                (like, trust, fear) = (0.10 * own, 0.08 * own, -0.04 * own);
                told = (how != Leave::Own).then_some((Deed::Healed, 0.2 + 0.1 * own));
            }
            // (everything at once, and they were there for all of it: `life::pressed`)
            Change::Pressed => {
                (h.fear, h.surprise, h.grief) = ((0.75 * nerve).min(1.0), 0.6, 0.45);
                h.anger = if how == Leave::Force { 0.2 + 0.6 * q.aggro } else { 0.05 };
                (p.need.safety, p.need.comfort, p.need.purpose) = (0.0, 0.0, (p.need.purpose - 0.5).max(0.0));
                d.dread = (d.dread + 0.50 * nerve).clamp(0.0, 1.0);
                (like, trust, fear) = (-0.45 * k, -0.45 * k, 0.55 * k * nerve);
                told = (how != Leave::Own).then_some((Deed::Unmade, -0.95));
            }
            Change::Opened => {
                (h.joy, h.surprise, h.fear) = (0.45, 0.5, 0.15 * nerve);
                (p.need.safety, p.need.comfort) = ((p.need.safety + 0.3).min(1.0), (p.need.comfort + 0.2).min(1.0));
                d.dread = (d.dread - 0.30).max(0.0);
                (like, trust, fear) = (0.35, 0.30, -0.10);
                told = (how != Leave::Own).then_some((Deed::Healed, 0.85));
            }
            _ => {}
        }
        // what goes through them now, and what is left of it by the evening
        for n in Mood::NAMES {
            p.mood.add(n, h.get(n) * 0.45);
        }
        p.mood.grief = (p.mood.grief + 0.5 * h.grief).min(1.0);
        if by != 0 && by != id && (like, trust, fear) != (0.0, 0.0, 0.0) {
            let t = p.tie_mut(by, now);
            t.like = (t.like + like).clamp(-1.0, 1.0);
            t.trust = (t.trust + trust).clamp(-1.0, 1.0);
            t.fear = (t.fear + fear).clamp(0.0, 1.0);
            t.known = (t.known + 0.05).min(1.0);
            if t.kin == Kin::Friend && t.like < -0.2 {
                t.kin = Kin::None;
            }
        }
        if let Some((act, feel)) = told {
            let note = p.droid.as_ref().and_then(|d| d.block()).filter(|_| what == Change::Pressed).map_or_else(|| l.plain(), |q| q.how.done().into());
            p.remember(Memory { when: now, act, by, to: id, place: town, feel, sure: 1.0, from: 0, note });
        }
        if let Some((text, weight)) = words {
            p.note(now, text, weight, if by > PLAYER && by != id { vec![by] } else { vec![] });
        }
        if self.live.contains(&id) {
            self.works.stirred.push((id, h));
        }
    }
    /// What it would write down about it in the evening, if it is worth the ink: which part, whose it was, and whose hands those were.
    #[allow(clippy::too_many_arguments)]
    fn what_it_writes(&self, id: Id, by: Id, how: Leave, what: Change, at: Seat, l: &Limb, empty: bool) -> Option<(String, f32)> {
        let (mine, part) = (l.first == id, if at == Seat::Torso { "body" } else { at.name() });
        let hand = if by != 0 && by != id { self.p(by).name() } else { "Somebody".to_string() };
        // (whoever had it before, if that can be told from the number on it)
        let of = Some(l.first).filter(|f| *f != 0 && !mine).and_then(|f| self.people.get(f as usize)).map_or(String::new(), |q| format!(" It was {}'s before.", q.given));
        let kind = l.model().name;
        if let (Change::Pressed | Change::Opened, Some(d)) = (what, self.p(id).droid.as_deref()) {
            return Some((super::pressed::written(d, what, &hand, self.p(id).genome.dev), 0.95));
        }
        Some(match (what, how) {
            (Change::Lost, Leave::Own) => (format!("I took the {part} off myself. It takes one hand, and one has to look."), 0.45),
            (Change::Lost, _) if !mine => (format!("{hand} has the {part} that I had on. It was a {kind}. I had only just stopped looking at it."), 0.4),
            (Change::Lost, Leave::Trust) => (format!("{hand} took my {part} off. I said yes. It is still a strange thing to say."), 0.55),
            (Change::Lost, Leave::Force) => (format!("{hand} took my {part}. I was there for all of it."), 0.9),
            (Change::Lost, _) => (format!("{hand} had my {part} taken off. Nobody asked me. There is a draught where it was."), 0.8),
            (Change::Fitted, _) if mine => (format!("I have my own {part} back. It knew where to go."), 0.85),
            (Change::Fitted, Leave::Own) => (format!("I have a {part} again. It is a {kind}.{of} I put it on myself, and then I stood there and moved it.", kind = l.label()), 0.8),
            (Change::Fitted, _) if empty => (format!("There is a {part} on me again. It is a {kind}.{of}"), 0.65),
            (Change::Fitted, _) => (format!("They have put another {part} on me. It is a {kind}.{of} It does as I say, and then a little more."), 0.6),
            _ => return None,
        })
    }

    /// Whoever was off when something was done to them, and is not any more, finds out. They do not know whose hand it was,
    /// unless it is the one that was on the switch.
    pub(super) fn finds_out(&mut self) {
        if self.works.unfelt.is_empty() {
            return;
        }
        let in_ = |s: &Society, id: Id| s.p(id).alive() && s.p(id).droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0);
        let (known, rest): (Vec<Unfelt>, Vec<Unfelt>) = std::mem::take(&mut self.works.unfelt).into_iter().filter(|u| self.p(u.id).alive()).partition(|u| in_(self, u.id));
        self.works.unfelt = rest;
        for u in known {
            let d = self.p(u.id).droid.as_ref().expect("just looked");
            // it was not there when they woke up. Or something was
            let still = match u.what { Change::Lost => d.limb(u.at).is_none_or(|l| l.seed != u.limb.seed), Change::Fitted => d.limb(u.at).is_some_and(|l| l.seed == u.limb.seed), _ => true };
            let hand = d.past.iter().rev().find(|p| p.what == Change::Switched).map_or(0, |p| p.by);
            let own = d.owner != 0 && d.owner == u.by;
            let by = if hand == u.by || own || u.what != Change::Lost { u.by } else { 0 };
            if still {
                // (a thief leaves a hole. Whoever is at a bench because it went there has something else in the place of it)
                let filled = self.p(u.id).droid.as_ref().is_some_and(|d| d.has(u.at));
                let how = if filled && self.asked_for_it(u.id, by) { Leave::Trust } else if u.what == Change::Lost && !own { Leave::Force } else { Leave::Papers };
                self.felt(u.id, by, how, u.what, u.at, &u.limb, u.own, u.what == Change::Fitted);
            }
        }
    }

    /// Were those the hands of somebody at a bench, to which it went by itself, being its own?
    fn asked_for_it(&self, id: Id, by: Id) -> bool {
        by == id || by != 0 && self.p(id).droid.as_ref().is_some_and(|d| !d.owned()) && self.p(by).post.is_some_and(|w| self.bench_of((w.town, w.lot)).is_some())
    }
    /// Is there something on this one that was once on that one?
    pub(super) fn mine_on(&self, me: Id, them: Id) -> Option<(Seat, Limb)> {
        let (a, b) = (self.p(me).droid.as_deref()?, self.p(them).droid.as_deref()?);
        let lost = |l: &Limb| a.past.iter().any(|p| p.what == Change::Lost && p.limb.is_some_and(|x| x.seed == l.seed && x.same_make(l) && x.seat == l.seat));
        Seat::ALL[1..].iter().filter_map(|s| b.limb(*s).map(|l| (*s, *l))).find(|(_, l)| l.first == me || lost(l))
    }
    /// It sees its own arm go by on somebody else. That is a good deal the first time, and a little every time after.
    pub(super) fn own_on_another(&mut self, me: Id, them: Id) -> bool {
        let Some((s, l)) = self.mine_on(me, them) else { return false };
        let now = self.clock.t;
        let town = self.p(me).town;
        let p = &mut self.people[me as usize];
        if !p.droid.as_ref().is_some_and(|d| d.on && d.boot <= 0.0) {
            return false;
        }
        let q = p.nature().temper;
        let last = p.memory.iter().filter(|m| m.act == Deed::Worn && m.by == them).map(|m| m.when).fold(f64::MIN, f64::max);
        if now - last < 0.5 * DAY {
            return false;
        }
        let k = if last == f64::MIN { 1.0 } else { 0.35 };
        // (one that it never had time to get used to is only an arm)
        let k = k * if l.first == me { 1.0 } else { 0.4 };
        let missing = p.droid.as_ref().is_some_and(|d| !d.has(s));
        let h = Mood { grief: 0.42 * k * (0.5 + q.bond), surprise: 0.6 * k, anger: 0.30 * k * q.aggro, sadness: if missing { 0.3 * k } else { 0.1 * k }, ..Mood::default() };
        for n in Mood::NAMES {
            p.mood.add(n, h.get(n) * 0.5);
        }
        if let Some(d) = p.droid.as_deref_mut() {
            d.dread = (d.dread + 0.05 * k).min(1.0);
        }
        let t = p.tie_mut(them, now);
        // whoever has it on did not ask for it either, mostly; and still
        t.like = (t.like - 0.08 * k * (0.4 + q.aggro)).max(-1.0);
        t.known = (t.known + 0.1).min(1.0);
        p.memory.retain(|m| !(m.act == Deed::Worn && m.by == them));
        p.remember(Memory { when: now, act: Deed::Worn, by: them, to: me, place: town, feel: -0.5 * k.max(0.5), sure: 1.0, from: 0, note: l.seat.name().into() });
        if self.live.contains(&me) {
            self.works.stirred.push((me, h));
        }
        true
    }

    /// A part changes, in the books: who did it and what came or went is written down with whoever it was done to.
    pub(super) fn it_remembers(&mut self, id: Id, by: Id, what: Change, at: Seat, limb: Limb) {
        let when = self.clock.t;
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            d.remember(Past { when, what, seat: Some(at), limb: Some(limb), by });
        }
        if self.live.contains(&id) { self.works.touched.push(id) } else { self.refit(id) }
    }
    /// A part comes off somebody, whoever has hold of it afterwards. It is a grade the worse for it.
    pub(super) fn comes_off(&mut self, id: Id, by: Id, how: Leave, at: Seat) -> Option<Lump> {
        let d = self.people[id as usize].droid.as_deref_mut()?;
        let own = at.i().checked_sub(1).map_or(0.0, |i| d.own[i]);
        let l = d.take(at)?;
        self.felt(id, by, how, Change::Lost, at, &l.limb, own, false);
        self.it_remembers(id, by, Change::Lost, at, l.limb);
        Some(l)
    }
    /// And one goes on. If it will not, it is given back, and why.
    pub(super) fn goes_on(&mut self, id: Id, by: Id, how: Leave, at: Seat, l: Lump) -> Result<(), (Lump, String)> {
        let Some(d) = self.people[id as usize].droid.as_deref_mut() else { return Err((l, "It would not hold.".into())) };
        d.fit(l, at).map_err(|w| (l, w.text().to_string()))?;
        if at == Seat::Torso {
            // (whatever it sat in, or stood on, it is not only a head any more)
            self.people[id as usize].perch = None;
        }
        let d = self.people[id as usize].droid.as_deref().expect("it was a moment ago");
        let own = d.own[at.i() - 1];
        // (has it been without for long enough to have missed it?)
        let empty = d.past.iter().rev().find(|p| p.what == Change::Lost && p.seat == Some(at)).is_none_or(|p| self.clock.t - p.when > HOUR);
        self.felt(id, by, how, Change::Fitted, at, &l.limb, own, empty);
        self.it_remembers(id, by, Change::Fitted, at, l.limb);
        Ok(())
    }
    /// Something of somebody's is not where it was, and nobody saw who had it.
    pub(super) fn part_missed(&mut self, owner: Id, id: Id, l: &Limb) {
        if owner <= PLAYER || !self.p(owner).alive() {
            return;
        }
        let (now, town) = (self.clock.t, self.p(id).town);
        let note = format!("the {} off {}", l.seat.name(), self.p(id).given);
        self.people[owner as usize].remember(Memory { when: now, act: Deed::Stole, by: 0, to: owner, place: town, feel: -0.4, sure: 1.0, from: 0, note });
    }
    /// What somebody asks for a part who has one, or gives for one that is held out to them. At the counter of a house it is what the house
    /// asks and gives; anybody else has heard what those are.
    pub(super) fn part_price(&self, id: Id, x: &Lump, selling: bool) -> f32 {
        let l = self.p(id).post.map(|w| (w.town, w.lot)).filter(|l| self.lots.get(l).is_some_and(|f| super::bay::is_house(f.trade)));
        match (l, selling) {
            (Some(l), true) => self.gives_for(l, x),
            (Some(l), false) => self.asks_for(l, x),
            (None, true) => x.all().map(resale).sum::<f32>() * 0.36,
            (None, false) => (x.all().map(|q| q.worth() * tide(&self.clock, q)).sum::<f32>() * 0.96).max(1.0),
        }
    }
    /// Who would say that it was theirs: whoever has the papers, or keeps the place that has.
    pub(super) fn says_mine(&self, id: Id) -> Id {
        let Some(d) = &self.p(id).droid else { return 0 };
        if d.owner != 0 { d.owner } else { d.firm.and_then(|l| self.lots.get(&l)).map_or(0, |f| f.owner) }
    }
}

// ---------------------------------------------------------------------------------------- with one's hands

/// Where on somebody a socket is, for whatever flies out of it.
fn joint(a: &Live, at: Seat) -> Vec3 {
    let up = match at { Seat::Head => 0.90, Seat::Torso => 0.84, s if s.arm() => 0.76, _ => 0.46 };
    a.pos + Vec3::Y * a.tall * up + Vec3::new(a.yaw.cos(), 0.0, -a.yaw.sin()) * (0.24 * at.side())
}

impl Stage {
    /// Tied, on the ground, or giving in to whoever it is: there is not much they can do about anything.
    fn held_down(&self, by: Id, id: Id) -> bool {
        self.get(id).is_some_and(|a| a.bound != Bound::Free || matches!(a.react, React::Down { .. }) || matches!(a.react, React::Yield { to, .. } if to == by) || a.posed)
    }
    fn where_is(&self, id: Id) -> Vec3 {
        if id == PLAYER && self.you.here { return self.you.pos }
        self.get(id).map_or_else(|| self.soc.whereabouts(id).into(), |a| a.pos)
    }
    /// Is it theirs to touch? Whoever has the papers may do as they like, as long as there is anything in it that does as it is
    /// told; a friend is let; and whoever is off, or held, does not say no.
    pub fn may_touch(&self, by: Id, id: Id) -> Result<(), String> {
        let short = self.soc.p(id).droid.as_ref().is_some_and(|d| d.lacks().next().is_some());
        self.soc.with_leave(by, id, self.held_down(by, id), short).map(|_| ())
    }
    /// The same, and whether they can get at it, and have the hands for it.
    fn hands_on(&self, by: Id, id: Id, at: Seat, gift: bool) -> Result<Leave, String> {
        let gift = gift && self.soc.p(id).droid.as_ref().is_some_and(|d| !d.has(at));
        let how = self.soc.with_leave(by, id, self.held_down(by, id), gift)?;
        let q = self.soc.p(id);
        if self.soc.works.jobs.iter().any(|j| j.has(id) && j.stand != 0 && j.left > 0.0) {
            return Err(format!("They have {} on the bench. One does not put one's hands in there.", q.given));
        }
        let seen = if by == PLAYER { self.you.here && self.at.contains_key(&id) } else { self.at.contains_key(&by) && self.at.contains_key(&id) };
        if by != id && seen && (self.where_is(by) - self.where_is(id)).length() > 5.5 {
            return Err(format!("{} is too far away for that.", q.given));
        }
        let (has, wants) = if by == id { (hands_of(q, Some(at)), 1) } else { (hands_of(self.soc.p(by), None), 2) };
        if by == id && at == Seat::Torso {
            return Err("Nobody does that to themselves.".into());
        }
        if has < wants {
            return Err(match (by == id, has) { (true, _) => "It takes a hand to do that, and it cannot be that one.", (_, 0) => "One cannot do that without hands.", _ => "It takes two hands: one to hold, and one to turn." }.into());
        }
        Ok(how)
    }

    /// Once it has been done: what is to be seen and heard of it, and who was looking.
    fn what_it_meant(&mut self, by: Id, id: Id, how: Leave, what: Change, at: Seat, l: &Limb) {
        self.refit(id);
        let i = at.hook();
        // (a limb that has only just been put on hangs there until something in it has been round)
        if let (Change::Fitted, Some(i)) = (what, i) {
            self.soc.p_mut(id).body.limp[i] = 0.9;
        }
        if let Some((p, metal)) = self.get(id).map(|a| (joint(a, at), l.class != Class::Nandroid)) {
            self.events.push(Event::Sound { name: if what == Change::Lost { "servo" } else { "click" }, at: p, loud: 0.5 });
            self.events.push(Event::Sound { name: if metal { "metal" } else { "knock" }, at: p, loud: 0.3 });
            if l.sound() < 0.75 || what == Change::Lost {
                self.events.push(Event::Spark { at: p });
            }
            self.noises.push(Noise { at: p, loud: 4.0, by, dire: false, plea: Plea::None });
        }
        self.see_done(by, id, how, what, l);
        if by == PLAYER {
            let now = self.soc.clock.t;
            let given = self.soc.p(id).given.clone();
            let part = l.seat.name();
            let line = if what == Change::Lost { format!("You take the {part} off {given}.") } else { format!("You put a {} on {given}, where the {} goes.", l.plain(), at.name()) };
            self.soc.p_mut(id).keep_word(now, Voice::Deed, line);
        }
    }
    /// Whoever was looking has something to say to it: whoever it belongs to, whoever is fond of it, and everybody who is made
    /// the same way.
    fn see_done(&mut self, by: Id, id: Id, how: Leave, what: Change, l: &Limb) {
        if what != Change::Lost || by == id {
            return;
        }
        let seen: Vec<Id> = self.onlookers(&[by, id]).into_iter().filter(|w| *w != by && *w != id).collect();
        let owner = self.soc.says_mine(id);
        let place: [f32; 3] = self.where_is(id).into();
        // ---- it was somebody's
        let owned = self.soc.p(id).droid.as_ref().is_some_and(|d| d.owned());
        if owned && owner != by && how != Leave::Trust {
            if seen.is_empty() {
                self.soc.part_missed(owner, id, l);
            } else if by == PLAYER {
                self.soc.took(by, id, Some(l));
                self.caught(owner, l.worth());
            } else {
                self.soc.theft_of(by, id, Some(l), place, &seen);
                if !seen.contains(&owner) {
                    self.soc.part_missed(owner, id, l);
                }
            }
        }
        // ---- and it was them
        if how == Leave::Force {
            let feel = self.soc.p(id).memory.iter().rev().find(|m| m.act == Deed::Unlimbed && m.by == by).map_or(-0.6, |m| m.feel);
            self.soc.wrong(Deed::Unlimbed, by, id, feel.min(-0.4), place, &seen);
        }
        let now = self.soc.clock.t;
        let town = self.soc.p(id).town;
        let m = Memory { when: now, act: Deed::Unlimbed, by, to: id, place: town, feel: -0.3 * how.sting(), sure: 1.0, from: 0, note: l.seat.name().into() };
        for w in seen {
            let made = self.soc.p(w).made();
            if how != Leave::Force && (made || self.soc.minds_for(w, id) > 0.99) {
                self.soc.hear(w, &m, by);
            }
            if made {
                let t = self.soc.p_mut(w).tie_mut(by, now);
                t.fear = (t.fear + 0.08 * how.sting()).min(1.0);
            }
            if let Some(a) = self.get_mut(w) {
                a.feel("fear", if made { 0.35 } else { 0.10 } * how.sting());
                a.feel("disgust", 0.12 * how.sting());
            }
        }
    }

    /// A part goes on, out of somebody's bag.
    pub fn fit_part(&mut self, by: Id, id: Id, at: Seat, slot: usize) -> Result<(), String> {
        let how = self.hands_on(by, id, at, true)?;
        let Some(l) = self.soc.p(by).bag.slots.get(slot).and_then(|s| s.as_ref()).and_then(|s| s.lump.as_deref().copied()) else { return Err("That is not a part of anybody.".into()) };
        if l.limb.soul != 0 {
            return Err(crate::droid::Wont::Somebody.text().into());
        }
        self.soc.goes_on(id, by, how, at, l).map_err(|e| e.1)?;
        self.soc.p_mut(by).bag.slots[slot] = None;
        if at == Seat::Torso {
            self.stands_beside_it(id);
        }
        self.what_it_meant(by, id, how, Change::Fitted, at, &l.limb);
        Ok(())
    }
    /// There is a body under somebody again who was only a head. Whatever they sat in, and whoever had hold of them: they stand beside that now,
    /// or lie there, and the ticket for them is worth nothing.
    fn stands_beside_it(&mut self, id: Id) {
        let berth = self.soc.p(id).droid.as_ref().map_or(Berth::Free, |d| d.berth);
        self.soc.p_mut(id).perch = None;
        if berth == Berth::Free {
            return;
        }
        let from = berth.bearer().map_or_else(|| self.where_is(id), |w| self.where_is(w));
        if let Some(w) = berth.bearer() {
            self.soc.ticket_gone(w, id);
        }
        let to = self.step_off(from, 2, |q| (q - from).length()).unwrap_or(from);
        self.put_android(id, Berth::Free, to);
        // (out of a bag nobody has been seen for a while)
        self.put_here(id, to);
    }
    /// A part comes off, into somebody's bag: that place in it, or wherever there is one. What is more than they can hold lies where
    /// it came off.
    pub fn strip_part(&mut self, by: Id, id: Id, at: Seat, slot: Option<usize>) -> Result<(), String> {
        if at == Seat::Head {
            return Err("That is not a part of anybody. That is who it is.".into());
        }
        let how = self.hands_on(by, id, at, false)?;
        let Some(d) = self.soc.p(id).droid.as_deref().filter(|d| d.has(at)) else { return Err("There is nothing there.".into()) };
        let mass = d.limb(at).map_or(0.0, |l| l.mass()) + if at == Seat::Torso { d.limbs.iter().flatten().map(|l| l.mass()).sum() } else { 0.0 };
        let bag = &self.soc.p(by).bag;
        let heavy = mass > carries(self.soc.p(by));
        let Some(i) = slot.filter(|i| bag.slots.get(*i).is_some_and(|s| s.is_none())).or_else(|| bag.slots.iter().position(|s| s.is_none())).or(heavy.then_some(usize::MAX)) else { return Err("There is no room left in the bag.".into()) };
        // (whose it was goes with it, if whoever takes it has no right to it)
        let owner = self.soc.says_mine(id);
        let theirs = if owner != by && matches!(how, Leave::Force | Leave::Dark) { owner } else { 0 };
        let from = self.get(id).map_or_else(|| self.where_is(id) + Vec3::Y * 0.6, |a| joint(a, at));
        let l = self.soc.comes_off(id, by, how, at).expect("just looked");
        let s = Stack { owner: theirs, ..Stack::part(l) };
        if heavy {
            self.drop_at(s, from, Vec3::ZERO);
            if by == PLAYER {
                self.toast(Tone::Word, format!("The {} is more than you can hold. It lies where it fell.", l.limb.plain()));
            }
        } else {
            self.soc.p_mut(by).bag.slots[i] = Some(s);
        }
        self.what_it_meant(by, id, how, Change::Lost, at, &l.limb);
        Ok(())
    }
    /// Across from one shoulder to the other; and if there is something there, the two change places. Whatever moves has been out of
    /// its socket, and is a grade the worse for it.
    pub fn shift_part(&mut self, by: Id, id: Id, from: Seat, to: Seat) -> Result<(), String> {
        if from == to || !from.goes(to) {
            return Err("It does not go there.".into());
        }
        let how = self.hands_on(by, id, from, false)?;
        let d = self.soc.p(id).droid.as_deref().expect("somebody who is made");
        if by == id && d.has(to) && to.arm() {
            return Err("It takes a hand to do that, and it cannot be either of those.".into());
        }
        let Some(a) = d.limb(from).copied() else { return Err("There is nothing there.".into()) };
        if !d.socket(to) {
            return Err(crate::droid::Wont::NoHips.text().into());
        }
        let place = self.get(id).map_or_else(|| self.where_is(id) + Vec3::Y * 0.8, |a| joint(a, to));
        let first = self.soc.comes_off(id, by, how, from).expect("just looked");
        let other = if self.soc.p(id).droid.as_ref().is_some_and(|d| d.has(to)) { self.soc.comes_off(id, by, how, to) } else { None };
        for (l, s) in [(Some(first), to), (other, from)] {
            if let Some(Err((l, _))) = l.map(|l| self.soc.goes_on(id, by, how, s, l)) {
                // (whatever has given out in the course of it is on the ground)
                self.drop_at(Stack::part(l), place, Vec3::ZERO);
            }
        }
        self.what_it_meant(by, id, how, Change::Fitted, to, &a);
        Ok(())
    }
    /// The switch at the back of the neck. Whoever is off does not object to being switched on; the other way about it is as with
    /// anything else that is done to them.
    pub fn throw_switch(&mut self, by: Id, id: Id, on: bool) -> Result<(), String> {
        let how = self.soc.leave_for_the_switch(by, id, self.held_down(by, id))?;
        let q = self.soc.p(id);
        let d = q.droid.as_deref().expect("somebody who is made");
        if d.on == on {
            return Ok(());
        }
        if on && d.head.broken() {
            return Err("There is nobody in there any more.".into());
        }
        if by != id && hands_of(self.soc.p(by), None) == 0 {
            return Err("One cannot do that without hands.".into());
        }
        let (given, now) = (q.given.clone(), self.soc.clock.t);
        if !on && by != id && by != 0 {
            // it is dark in there. They know who it was, and that they were not asked
            let k = how.sting();
            let nerve = q.nature().temper.neuro;
            let p = self.soc.p_mut(id);
            let t = p.tie_mut(by, now);
            t.trust = (t.trust - 0.10 * k * k).max(-1.0);
            t.fear = (t.fear + 0.10 * k * k * (0.4 + nerve)).min(1.0);
            if how == Leave::Force {
                t.like = (t.like - 0.25).max(-1.0);
                p.need.safety = (p.need.safety - 0.3).max(0.0);
            }
        }
        // (in front of whom, if it said no?)
        let seen = (!on && by != id && by != 0 && how == Leave::Force).then(|| self.onlookers(&[by, id]));
        self.soc.switch_android(id, on, by);
        self.refit(id);
        if on {
            self.soc.finds_out();
        }
        if let Some(seen) = seen {
            let at = self.where_is(id);
            self.soc.put_out_by(by, id, at.into(), &seen);
            self.bystanders(id, by, at);
        }
        if let Some(p) = self.get(id).map(|a| a.eye()) {
            self.events.push(Event::Sound { name: "click", at: p, loud: 0.45 });
        }
        self.switched_in_there(by, id, on);
        if by == PLAYER {
            self.soc.p_mut(id).keep_word(now, Voice::Deed, format!("You switch {given} {}.", if on { "on" } else { "off" }));
        }
        Ok(())
    }

    /// What somebody does with their hands who has nothing else to do with them, and something on their mind about them: looks at the
    /// one that is not theirs, tries what it can do, feels for the one that is not there; or the hand gets on with what it did for
    /// years. Nothing, mostly; and nothing at all, for whoever is all of a piece.
    pub(super) fn at_its_own_hands(&self, a: &mut Live) -> Option<(Act, f32)> {
        let d = self.soc.p(a.id).droid.as_deref()?;
        let now = self.soc.clock.t;
        let hands = a.hands;
        let mut w: Vec<(Act, f32, f32)> = vec![(Act::None, 3.0, 0.0)];
        let arms = [Seat::ArmL, Seat::ArmR];
        if hands == 1 && arms.iter().any(|s| d.socket(*s) && !d.has(*s)) {
            w.push((Act::MissArm, 0.5 + 2.0 * d.dread, 4.2));
        }
        for s in arms.into_iter().filter(|_| hands > 0) {
            let Some(l) = d.limb(s).filter(|l| l.grade > 0) else { continue };
            let strange = 1.0 - d.own[s.i() - 1];
            if strange < 0.12 {
                continue;
            }
            let since = d.past.iter().rev().find(|p| p.what == Change::Fitted && p.seat == Some(s)).map_or(99.0, |p| ((now - p.when) / DAY) as f32);
            w.push((Act::SeeHand, 1.5 * strange * strange, 4.4));
            if since < 3.0 {
                w.push((Act::TryArm, 1.8 * strange * (1.0 - since / 3.0), 5.6));
            }
            // (whose it was, and what they did with it all day)
            if let Some(act) = Some(l.first).filter(|f| *f > PLAYER && *f != a.id).and_then(|f| habit(self.soc.p(f).role)) {
                w.push((act, 0.7 * strange, 3.2));
            }
        }
        let k = a.rng.weighted(&w.iter().map(|x| x.1).collect::<Vec<_>>());
        (w[k].0 != Act::None).then_some((w[k].0, w[k].2))
    }
    /// Whatever has gone through somebody in the books, who can be seen: it shows on them now. And whoever has been put somewhere
    /// there is there.
    pub(super) fn stirred(&mut self) {
        for (id, m) in std::mem::take(&mut self.soc.works.stirred) {
            if let Some(a) = self.get_mut(id) {
                for n in Mood::NAMES {
                    a.feel(n, m.get(n));
                }
            }
        }
        let mut v = std::mem::take(&mut self.soc.works.touched);
        v.sort_unstable();
        v.dedup();
        for id in v {
            if !self.soc.p(id).alive() || self.get(id).is_none() {
                continue;
            }
            let (at, berth, along) = { let p = self.soc.p(id); (Vec3::from(p.at), p.droid.as_ref().map_or(Berth::Free, |d| d.berth), p.follows == PLAYER) };
            let stood = self.get(id).filter(|a| a.put && a.anchored).map(|a| a.pos);
            // (something is not on them any more that was on them a moment ago, or is: that can be heard)
            let changed = self.get(id).filter(|a| a.look_key != self.soc.p(id).look_key()).map(|a| a.pos + Vec3::Y * if a.seat > 0.3 { a.seat + 0.1 } else { 0.9 });
            match (berth, stood) {
                (Berth::Free, Some(from)) => {
                    // off the bench, or down from the plinth, onto the floor beside it
                    let to = self.step_off(from, 3, |q| (q - at).length()).unwrap_or(at);
                    self.put_android(id, Berth::Free, to);
                    if let Some(a) = self.get_mut(id) {
                        (a.stance, a.seat) = (Stance::Stand, 0.0);
                        if along && !a.put {
                            a.react = React::Follow { who: PLAYER };
                        }
                    }
                }
                (Berth::Free, None) => self.refit(id),
                _ => {
                    let was = self.get(id).and_then(|a| a.lay.as_ref().map(|l| l.berth()));
                    self.put_android(id, berth, at);
                    if let Berth::Set(prop, place) = berth {
                        if was.is_some_and(|w| w != berth) { self.is_there_all_at_once(id, prop, place) }
                    }
                }
            }
            if let Some(at) = changed {
                self.events.push(Event::Sound { name: "servo", at, loud: 0.45 });
                self.events.push(Event::Sound { name: "metal", at, loud: 0.3 });
                self.events.push(Event::Spark { at });
            }
        }
        for (tone, line) in std::mem::take(&mut self.soc.works.word) {
            self.toast(tone, line);
        }
        self.said_at_the_copyist();
        if !self.soc.let_go.is_empty() {
            self.let_out_in_sight();
        }
    }
}

/// What is asked of the parts of a job, for whoever reads its ticket.
impl Job {
    /// Is this one of those it is about?
    pub fn has(&self, id: Id) -> bool {
        matches!(&self.what, Held::On(i, _) | Held::New(i, _) if *i == id)
    }
    /// "left arm: sound", "the whole of her".
    pub fn label(&self) -> String {
        let part = match &self.what { Held::Part(l) => l.limb.plain(), Held::On(_, s) => s.name().to_string(), Held::New(..) => "a new one".into() };
        match &self.ask {
            Ask::Mend(to) => format!("{part}, to be made {}", crate::droid::GRADES[(*to).min(5) as usize]),
            Ask::Spray(0) => format!("{part}, to be stripped to its own paint"),
            Ask::Spray(c) => format!("{part}, to be sprayed {}", crate::droid::book::SPRAYS[(*c as usize - 1).min(crate::droid::book::SPRAYS.len() - 1)].0),
            Ask::Fit(l) => format!("{} to go on, for the {part}", l.limb.plain()),
            Ask::Make => part,
            Ask::Undo => "to be taken to pieces".into(),
        }
    }
}

/// So much of something, by dice, for whoever asks once a day.
pub(super) fn daily(s: &Society, tag: i64, id: i64) -> Rng {
    Rng::new(crate::rng::hash(s.seed, &[tag, id, s.clock.day()]))
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::room;
    use super::super::item::SCRAP;
    use super::super::live::Seen;
    use super::super::made::tests::{in_order, one};
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::book;

    /// One of a kind, new, beside the player, with papers in somebody's name, or in nobody's.
    fn beside(st: &mut Stage, c: Class, owner: Id) -> Id {
        let id = one(&mut st.soc, c);
        if owner != 0 {
            st.soc.give_android(id, owner);
        }
        let at = st.you.pos + Vec3::X * 1.4;
        st.put_here(id, at);
        st.glance_for_test();
        id
    }
    fn droid(s: &Society, id: Id) -> &Droid {
        s.p(id).droid.as_deref().expect("somebody who was made")
    }
    fn grades(s: &Society, id: Id) -> [Option<u8>; 6] {
        Seat::ALL.map(|q| droid(s, id).limb(q).map(|l| l.grade))
    }
    /// The part in the player's bag, and where in it.
    fn in_bag(st: &Stage) -> Option<(usize, Lump)> {
        st.soc.p(PLAYER).bag.slots.iter().enumerate().find_map(|(i, s)| Some((i, **s.as_ref()?.lump.as_ref()?)))
    }

    /// What comes off is a grade the worse for it. What it came off is not, and nor is anything else they have on: with the hands,
    /// across from one shoulder to the other, by the whole body, and in the books, where nobody was looking.
    #[test]
    fn it_comes_off_a_grade_the_worse_and_nothing_else_does() {
        let mut st = room();
        let id = beside(&mut st, Class::Fembot, PLAYER);
        let new = Some(5);
        assert_eq!(grades(&st.soc, id), [new; 6]);
        st.strip_part(PLAYER, id, Seat::ArmL, None).expect("the papers are in order");
        assert_eq!(grades(&st.soc, id), [new, new, None, new, new, new]);
        let (slot, x) = in_bag(&st).expect("an arm in the bag");
        assert!(x.limb.grade == 4 && x.limb.off == 1 && x.limb.first == id && st.get(id).is_some_and(|a| a.hands == 1));
        st.fit_part(PLAYER, id, Seat::ArmL, slot).expect("where it came from");
        assert_eq!(grades(&st.soc, id), [new, new, Some(4), new, new, new]);
        assert!(in_bag(&st).is_none() && st.get(id).is_some_and(|a| a.hands == 2));
        // ---- from one side to the other: both have been out of their sockets
        st.shift_part(PLAYER, id, Seat::ArmL, Seat::ArmR).expect("an arm goes in either");
        assert_eq!(grades(&st.soc, id), [new, new, Some(4), Some(3), new, new]);
        assert!(st.shift_part(PLAYER, id, Seat::ArmL, Seat::LegL).is_err());
        // ---- the body, and everything on it: that has only been carried
        st.strip_part(PLAYER, id, Seat::Torso, None).expect("the papers are in order");
        assert_eq!(grades(&st.soc, id), [new, None, None, None, None, None]);
        let x = st.things.iter().find_map(|t| t.stack.lump.as_deref().copied()).or(in_bag(&st).map(|q| q.1)).expect("a body");
        assert!(x.limb.seat == Seat::Torso && x.limb.grade == 4 && x.on.map(|l| l.map(|l| l.grade)) == [Some(4), Some(3), new, new]);
        assert!(st.soc.p(id).alive() && st.strip_part(PLAYER, id, Seat::Head, None).is_err());
        // ---- and where nobody could see it
        let far = one(&mut st.soc, Class::Fembot);
        let x = st.soc.comes_off(far, 0, Leave::Papers, Seat::LegR).expect("a leg");
        assert!(x.limb.grade == 4 && grades(&st.soc, far) == [new, new, new, new, new, None]);
        st.soc.goes_on(far, 0, Leave::Papers, Seat::LegL, x).map_err(|e| e.1).expect_err("there is one there");
        st.soc.goes_on(far, 0, Leave::Papers, Seat::LegR, x).map_err(|e| e.1).expect("it went in there before");
        assert_eq!(grades(&st.soc, far), [new, new, new, new, new, Some(4)]);
        in_order(&st.soc);
    }

    /// With nothing left of it no socket closes on it, and whoever tried has it still.
    #[test]
    fn nought_does_not_go_on() {
        let mut st = room();
        let id = beside(&mut st, Class::Basic, PLAYER);
        st.soc.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(Seat::LegL)).expect("a leg").grade = 1;
        st.strip_part(PLAYER, id, Seat::LegL, None).expect("the papers are in order");
        let (slot, x) = in_bag(&st).expect("a leg in the bag");
        assert!(x.limb.broken());
        assert_eq!(st.fit_part(PLAYER, id, Seat::LegL, slot).expect_err("broken"), crate::droid::Wont::Broken.text());
        assert!(in_bag(&st) == Some((slot, x)) && !droid(&st.soc, id).has(Seat::LegL));
        // whoever makes it one again has something that can be put on
        st.me().bag.slots[slot].as_mut().and_then(|s| s.lump.as_mut()).expect("still there").limb.mend(1);
        st.fit_part(PLAYER, id, Seat::LegL, slot).expect("there is a frame in it now");
        assert_eq!(grades(&st.soc, id)[4], Some(1));
    }

    /// Somebody who is only a head is given a body out of a bag, wherever they are just then: in a socket, or in the hands of whoever gives it to them.
    /// They get down from there, and stand on it; and nobody has a ticket for them any more.
    #[test]
    fn a_body_for_whoever_had_none() {
        for held in [false, true] {
            let mut st = room();
            let id = beside(&mut st, Class::Nandroid, PLAYER);
            let body = st.soc.comes_off(id, PLAYER, Leave::Papers, Seat::Torso).expect("a body");
            st.refit(id);
            if held {
                st.lift(PLAYER, id).expect("a head is not heavy");
                assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.locked()));
            } else {
                let at = st.where_is(id) + Vec3::Y * 1.1;
                st.put_android(id, Berth::Set(77, 0), at);
            }
            assert!(st.soc.p(id).put());
            let slot = st.soc.p(PLAYER).bag.slots.iter().position(|s| s.is_none()).expect("room");
            st.me().bag.slots[slot] = Some(Stack::part(body));
            st.fit_part(PLAYER, id, Seat::Torso, slot).expect("it is a body");
            let (q, d) = (st.soc.p(id), droid(&st.soc, id));
            assert!(d.whole() && d.berth == Berth::Free && !q.put() && q.perch.is_none() && st.soc.p(PLAYER).bag.iter().all(|s| s.lump.is_none()), "{held}: {:?}", d.berth);
            for _ in 0..20 {
                st.tick(0.05);
            }
            assert!(st.get(id).is_some_and(|a| !a.put && a.lay.is_none() && a.go == Go::Walk && (a.pos.y - 64.0).abs() < 0.3), "{held}: {:?}", st.get(id).map(|a| a.pos));
        }
    }

    /// Whoever has the papers, a friend, and nobody else; unless there is nobody in to say no, or nothing to say it with.
    #[test]
    fn whose_they_are_and_whether_they_let_one() {
        let mut st = room();
        let id = beside(&mut st, Class::Fembot, 0);
        st.soc.p_mut(id).droid.as_mut().expect("made").govern = 0.1;
        let off = |st: &mut Stage| st.strip_part(PLAYER, id, Seat::ArmL, None);
        // ---- their own, and one has never been introduced
        assert!(off(&mut st).is_err() && st.may_touch(PLAYER, id).is_err() && droid(&st.soc, id).whole());
        // ---- somebody else's
        let town = st.soc.p(id).town as usize;
        let who = st.soc.mortals(town).find(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) && q.home.is_some() && q.role != Role::Stock }).expect("somebody");
        st.soc.give_android(id, who);
        let e = off(&mut st).expect_err("she is not theirs");
        assert!(e.contains(&st.soc.p(who).name()), "{e}");
        // ---- tied up, or with a cloth over the lamps, they do not say no; it is not the same
        st.get_mut(id).expect("there").bound = Bound::Tied;
        assert_eq!(st.soc.with_leave(PLAYER, id, st.held_down(PLAYER, id), false), Ok(Leave::Force));
        st.get_mut(id).expect("there").bound = Bound::Free;
        st.soc.switch_android(id, false, who);
        assert_eq!(st.soc.with_leave(PLAYER, id, false, false), Ok(Leave::Dark));
        st.soc.switch_android(id, true, who);
        assert!(off(&mut st).is_err());
        // ---- a friend may
        let now = st.soc.clock.t;
        let t = st.soc.p_mut(id).tie_mut(PLAYER, now);
        (t.like, t.trust) = (0.6, 0.6);
        assert_eq!(st.soc.with_leave(PLAYER, id, false, false), Ok(Leave::Trust));
        off(&mut st).expect("a friend");
        // ---- and nobody turns down an arm who has only one, except from somebody they are afraid of
        let t = st.soc.p_mut(id).tie_mut(PLAYER, now);
        (t.like, t.trust, t.fear) = (0.0, 0.0, 0.0);
        assert!(st.may_touch(PLAYER, id).is_ok() && off(&mut st).is_err());
        let (slot, _) = in_bag(&st).expect("an arm");
        st.soc.p_mut(id).tie_mut(PLAYER, now).fear = 0.8;
        assert!(st.fit_part(PLAYER, id, Seat::ArmL, slot).is_err());
        st.soc.p_mut(id).tie_mut(PLAYER, now).fear = 0.0;
        st.fit_part(PLAYER, id, Seat::ArmL, slot).expect("a gift");
    }

    /// A thief with a spanner is longer about a leg than about an arm, and somebody who has done nothing else for years is out of the street
    /// again before either has begun. Whoever fights it is no help.
    #[test]
    fn it_takes_as_long_as_it_takes() {
        let mut s = world(5);
        let id = one(&mut s, Class::Basic);
        let v: Vec<Id> = (20..9000).filter(|i| { let q = s.p(*i); q.alive() && !q.made() && q.adult(&s.clock) }).take(2).collect();
        (s.p_mut(v[0]).skills[Skill::Metal as usize], s.p_mut(v[0]).skills[Skill::Craft as usize]) = (0.05, 0.05);
        s.p_mut(v[1]).skills[Skill::Metal as usize] = 0.95;
        let secs = |s: &Society, by: usize, at: Seat, how: Leave| s.takes(v[by], id, at, how);
        assert!(secs(&s, 1, Seat::ArmL, Leave::Dark) < 0.6 * secs(&s, 0, Seat::ArmL, Leave::Dark));
        assert!(secs(&s, 0, Seat::ArmL, Leave::Dark) < secs(&s, 0, Seat::LegL, Leave::Dark) && secs(&s, 0, Seat::LegL, Leave::Dark) < secs(&s, 0, Seat::Torso, Leave::Dark));
        assert!(secs(&s, 0, Seat::ArmL, Leave::Force) > secs(&s, 0, Seat::ArmL, Leave::Papers));
        let clean = secs(&s, 0, Seat::ArmL, Leave::Dark);
        s.p_mut(id).droid.as_mut().and_then(|d| d.limb_mut(Seat::ArmL)).expect("an arm").get_on(Soil::Rust, 1.0);
        assert!(secs(&s, 0, Seat::ArmL, Leave::Dark) > 1.3 * clean);
        assert!(v.iter().all(|by| Seat::ALL.iter().all(|at| (1.0..20.0).contains(&s.takes(*by, id, *at, Leave::Force)))));
    }

    /// One hand holds, and one turns. Whoever does it to themselves needs only one, and it cannot be the one it is about.
    #[test]
    fn it_takes_hands() {
        let mut st = room();
        let id = beside(&mut st, Class::Basic, PLAYER);
        let by = beside(&mut st, Class::Labor, PLAYER);
        for i in [id, by] {
            let now = st.soc.clock.t;
            for o in [id, by] {
                if i != o {
                    let t = st.soc.p_mut(i).tie_mut(o, now);
                    (t.like, t.trust) = (0.8, 0.8);
                }
            }
        }
        st.strip_part(by, id, Seat::ArmR, None).expect("with two hands");
        assert!(st.soc.p(by).bag.iter().any(|s| s.lump.is_some()));
        st.soc.comes_off(by, 0, Leave::Own, Seat::ArmL).expect("an arm");
        assert!(st.strip_part(by, id, Seat::ArmL, None).expect_err("one hand").contains("two hands"));
        // ---- by oneself
        assert!(st.strip_part(id, id, Seat::ArmL, None).is_err(), "it has taken off the only arm it has, with that arm");
        st.strip_part(id, id, Seat::LegL, None).expect("one hand is enough for that");
        assert!(st.strip_part(id, id, Seat::Torso, None).is_err());
        let slot = st.soc.p(id).bag.find(|s| s.lump.is_some()).expect("a leg in the bag");
        st.fit_part(id, id, Seat::LegL, slot).expect("and on again");
        // ---- with none it is all over
        st.soc.comes_off(by, 0, Leave::Own, Seat::ArmR).expect("an arm");
        assert!(st.strip_part(by, id, Seat::LegL, None).expect_err("no hands").contains("without hands"));
    }

    /// There is nowhere to put it, and so it stays where it is.
    #[test]
    fn the_bag_is_full_and_the_arm_stays_on() {
        let mut st = room();
        let id = beside(&mut st, Class::Nandroid, PLAYER);
        let full = |s: &mut Option<Stack>| *s = Some(Stack::new(SCRAP, 1));
        st.me().bag.slots.iter_mut().for_each(full);
        let was = droid(&st.soc, id).clone();
        assert!(st.strip_part(PLAYER, id, Seat::ArmR, None).expect_err("no room").contains("no room"));
        assert!(*droid(&st.soc, id) == was && st.things.is_empty());
        st.me().bag.slots[3] = None;
        st.strip_part(PLAYER, id, Seat::ArmR, Some(0)).expect("there is room now");
        assert!(in_bag(&st).is_some_and(|q| q.0 == 3 && q.1.limb.grade == 4));
    }

    /// Somebody else's arm, off somebody who is switched off: whoever sees that has seen a theft; and if nobody does, there is an owner in
    /// the evening who does not know who it was.
    #[test]
    fn somebody_is_looking() {
        for looking in [true, false] {
            let mut st = room();
            let id = one(&mut st.soc, Class::Fembot);
            let town = st.soc.p(id).town as usize;
            let v: Vec<Id> = st.soc.mortals(town).filter(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) && q.home.is_some() && q.role != Role::Stock }).take(2).collect();
            st.soc.give_android(id, v[0]);
            let here = st.you.pos;
            st.put_here(id, here + Vec3::X * 1.4);
            st.put_here(v[1], here + Vec3::Z * 4.0);
            st.glance_for_test();
            st.soc.switch_android(id, false, v[0]);
            st.refit(id);
            if looking {
                st.get_mut(v[1]).expect("there").seen = vec![Seen { id: PLAYER, at: here, sure: 1.0, clear: 1.0, t: 0.0 }];
            }
            st.strip_part(PLAYER, id, Seat::ArmL, None).expect("nobody is in");
            let knows = |i: Id, by: Id| st.soc.p(i).memory.iter().any(|m| m.act == Deed::Stole && m.by == by);
            assert_eq!(knows(v[1], PLAYER), looking);
            assert_eq!((knows(v[0], PLAYER), knows(v[0], 0)), (looking, !looking));
            // (and it is in the bag as what it is)
            assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.lump.is_some() && s.owner == v[0]));
        }
    }

    /// The same arm, off the same one on the same day: by force, by whoever has the papers, and by a friend. It is not the same thing.
    #[test]
    fn what_it_is_like_goes_by_whose_hands_it_was() {
        let mut s = world(5);
        let by = (20..9000).find(|i| { let q = s.p(*i); q.alive() && !q.made() && q.adult(&s.clock) }).expect("somebody");
        let id = one(&mut s, Class::Fembot);
        let first = s.p(id).clone();
        let (need, mood) = (first.need, first.mood);
        let mut one_of = |how: Leave| {
            *s.p_mut(id) = first.clone();
            s.comes_off(id, by, how, Seat::ArmR).expect("an arm");
            let q = s.p(id);
            let t = q.tie(by).expect("they know who it was");
            let d = q.droid.as_deref().expect("made");
            assert!(q.need.safety < need.safety && q.need.purpose <= need.purpose && q.mood.grief > mood.grief && q.mood.fear > mood.fear);
            assert!(d.past.last().is_some_and(|p| p.what == Change::Lost && p.by == by && p.seat == Some(Seat::ArmR)) && first.droid.as_ref().is_some_and(|f| f.dread < d.dread));
            (q.mood.fear - mood.fear, d.dread, t.like, t.trust, t.fear)
        };
        let v = [Leave::Force, Leave::Papers, Leave::Trust].map(&mut one_of);
        eprintln!("by force {:?}\nwith papers {:?}\nby a friend {:?}", v[0], v[1], v[2]);
        assert!(v[0].1 > v[1].1 && v[1].1 > v[2].1, "dread");
        assert!(v[0].2 < v[1].2 && v[1].2 < v[2].2 && v[0].3 < v[1].3 && v[1].3 < v[2].3, "whom they like, and trust");
        assert!(v[0].4 > v[1].4 && v[1].4 > v[2].4, "whom they are afraid of");
        assert!(v[2].2 > -0.15, "a friend is still a friend");
    }

    /// An arm that never became anybody's, and was falling to bits, is no loss; a good one in its place is a good day; and nobody is as
    /// glad of the best there is as of the one they were made with.
    #[test]
    fn a_better_one_and_ones_own() {
        let mut s = world(5);
        let id = one(&mut s, Class::Fembot);
        let by = (20..9000).find(|i| { let q = s.p(*i); q.alive() && !q.made() && q.adult(&s.clock) }).expect("somebody");
        let own = s.comes_off(id, by, Leave::Trust, Seat::ArmL).expect("her own");
        let calm = |s: &mut Society| { s.p_mut(id).mood = Mood::default(); s.p_mut(id).droid.as_mut().expect("made").dread = 0.3; };
        let dread = |s: &Society| droid(s, id).dread;
        // ---- somebody else's, and nearly done for
        let m = droid(&s, id).head.model;
        let mut old = Limb::new(Class::Basic, 0, Seat::ArmL, 41);
        (old.grade, old.first) = (1, 77);
        s.clock.t += 2.0 * DAY;
        calm(&mut s);
        s.goes_on(id, by, Leave::Trust, Seat::ArmL, Lump::from(old)).map_err(|e| e.1).expect("it fits");
        let poor = (s.p(id).mood.joy, dread(&s), s.p(id).mood.disgust);
        calm(&mut s);
        s.comes_off(id, by, Leave::Trust, Seat::ArmL).expect("the old one");
        assert!(dread(&s) <= 0.31 && s.p(id).mood.grief == 0.0, "nobody is sorry about that one");
        // ---- a new one, of her own make
        s.clock.t += 2.0 * DAY;
        calm(&mut s);
        s.goes_on(id, by, Leave::Trust, Seat::ArmL, Lump::from(Limb::new(Class::Fembot, m, Seat::ArmL, 42))).map_err(|e| e.1).expect("it fits");
        let good = (s.p(id).mood.joy, dread(&s), s.p(id).mood.disgust);
        s.comes_off(id, by, Leave::Trust, Seat::ArmL).expect("the new one");
        // ---- and the one she came with
        s.clock.t += 2.0 * DAY;
        calm(&mut s);
        s.goes_on(id, by, Leave::Trust, Seat::ArmL, own).map_err(|e| e.1).expect("it fits");
        let mine = (s.p(id).mood.joy, dread(&s), s.p(id).mood.disgust);
        eprintln!("joy, dread, disgust: {poor:?} {good:?} {mine:?}");
        assert!(poor.0 < good.0 && good.0 < mine.0 && poor.1 > good.1 && good.1 > mine.1 && poor.2 > good.2 && mine.2 == 0.0);
        assert!(s.p(id).mood.love > 0.0 && s.p(id).memory.iter().any(|m| m.act == Deed::Healed && m.by == by));
    }

    /// A maid with the arm of somebody who carried bricks: stronger, and with a number on it; the cups are not safe, she is worse at
    /// what she was made for and better at what she was not, and in a year she does not look at it any more.
    #[test]
    fn a_maid_with_a_builders_arm() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let k = book::models(Class::Labor).iter().position(|m| m.arms && m.paint.badge == book::Badge::Number).unwrap_or(0) as u8;
        let was = droid(&s, id).clone();
        s.comes_off(id, 0, Leave::Own, Seat::ArmR).expect("an arm");
        s.goes_on(id, 0, Leave::Own, Seat::ArmR, Lump::from(Limb { first: 91, ..Limb::new(Class::Labor, k, Seat::ArmR, 137) })).map_err(|e| e.1).expect("anything fits");
        let mut d = droid(&s, id).clone();
        let (l, r) = (d.about(Seat::ArmL).expect("left"), d.about(Seat::ArmR).expect("right"));
        eprintln!("{l:?}\n{r:?}\nclumsy {:.2} {:.2}", d.clumsy(Seat::ArmL), d.clumsy(Seat::ArmR));
        assert!(l.mine && l.own == 1.0 && !r.mine && r.own < 0.3 && r.strong > 1.5 * l.strong && r.deft < l.deft);
        assert!((10..100).contains(&r.number.expect("a number")) && l.number.is_none());
        assert!(d.clumsy(Seat::ArmR) > d.clumsy(Seat::ArmL) + 0.2);
        for (role, better) in [(Role::Servant, false), (Role::Nurse, false), (Role::Tailor, false), (Role::Porter, true), (Role::Labourer, true)] {
            assert_eq!(d.gets_done(role) > was.gets_done(role), better, "{}: {} and then {}", role.title(), was.gets_done(role), d.gets_done(role));
        }
        let q = s.p(id).nature().temper.clone();
        let (new, all) = (Bent::of(&d, &q), Bent::of(&was, &q));
        assert!(new.on(Goal::Fun) < all.on(Goal::Fun) && new.on(Goal::Solitude) > all.on(Goal::Solitude) && all.on(Goal::Fun) == 0.0);
        // ---- it takes its time, and it is done
        let clumsy = d.clumsy(Seat::ArmR);
        let mut half = 0;
        for day in 1..=48 {
            settles(&mut d, 48.0, &q);
            if half == 0 && d.own[2] > 0.5 {
                half = day;
            }
        }
        eprintln!("half hers after {half} days, and {:.2} after a year", d.own[2]);
        assert!((3..30).contains(&half) && d.own[2] > 0.8 && d.clumsy(Seat::ArmR) < clumsy && d.own[0] == 1.0);
        // (one's own is one's own again within the week)
        d.own[1] = 0.75;
        (0..5).for_each(|_| settles(&mut d, 48.0, &q));
        assert!(d.own[1] > 0.95);
    }

    /// It goes by, on somebody else, and it moves. That is a good deal the first time.
    #[test]
    fn ones_own_arm_on_somebody_else() {
        let mut s = world(5);
        let (a, b) = (one(&mut s, Class::Fembot), one(&mut s, Class::Fembot));
        assert!(s.mine_on(a, b).is_none() && !s.own_on_another(a, b));
        let x = s.comes_off(a, 0, Leave::Dark, Seat::ArmL).expect("an arm");
        s.comes_off(b, 0, Leave::Own, Seat::ArmR).expect("an arm");
        s.goes_on(b, 0, Leave::Own, Seat::ArmR, x).map_err(|e| e.1).expect("it goes in on the other side");
        assert!(s.mine_on(a, b).is_some_and(|(at, l)| at == Seat::ArmR && l.first == a));
        let was = s.p(a).mood.grief;
        // (in the books they meet, and that is when it is seen)
        s.meet(a, b, 0.1);
        let q = s.p(a);
        assert!(q.mood.grief > was + 0.1 && q.memory.iter().filter(|m| m.act == Deed::Worn && m.by == b).count() == 1);
        assert!(!s.own_on_another(a, b), "it has only just seen it");
        let first = s.p(a).mood.grief;
        s.p_mut(a).mood = Mood::default();
        s.clock.t += 2.0 * DAY;
        assert!(s.own_on_another(a, b) && s.p(a).mood.grief < first * 0.6 && s.p(a).memory.iter().filter(|m| m.act == Deed::Worn).count() == 1);
        assert!(!s.own_on_another(b, a));
    }

    /// Nobody was in when it was done. They come round, and count; and they know whose hand it was if it was the one on the switch.
    #[test]
    fn they_wake_up_and_count() {
        for same in [true, false] {
            let mut st = room();
            let id = beside(&mut st, Class::Nandroid, 0);
            let thief = (20..9000).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && q.adult(&st.soc.clock) }).expect("somebody");
            st.soc.switch_android(id, false, if same { thief } else { 0 });
            let (mood, dread) = (st.soc.p(id).mood, droid(&st.soc, id).dread);
            st.soc.comes_off(id, thief, Leave::Dark, Seat::ArmL).expect("an arm");
            assert!(st.soc.p(id).mood == mood && droid(&st.soc, id).dread == dread && st.soc.works.unfelt.len() == 1, "nobody was in");
            st.soc.finds_out();
            assert_eq!(st.soc.works.unfelt.len(), 1);
            st.throw_switch(PLAYER, id, true).expect("nobody minds that");
            let q = st.soc.p(id);
            let m = q.memory.iter().find(|m| m.act == Deed::Unlimbed).expect("it is gone");
            assert_eq!(m.by, if same { thief } else { 0 });
            assert!(q.mood.fear > mood.fear && droid(&st.soc, id).dread > dread && st.soc.works.unfelt.is_empty());
            assert_eq!(q.tie(thief).is_some_and(|t| t.like < 0.0), same);
        }
    }

    /// Whoever takes up somebody else's life has their tickets, their wants, and what was done to them.
    #[test]
    fn every_number_in_the_order_book_changes_places() {
        let mut w = Works { stocked: true, ..Works::default() };
        let l = Limb { first: 40, ..Limb::new(Class::Basic, 0, Seat::ArmL, 3) };
        w.jobs.push(Job { id: 1, lot: (0, 0), who: 40, what: Held::On(40, Seat::ArmL), ask: Ask::Fit(Lump::from(l)), coins: 1.0, hours: 1.0, left: 1.0, taken: 0.0, hands: 40, stand: 0, kind: 0, at: [0.0; 3], yaw: 0.0, slot: 0, wake: false, way: 0.0 });
        w.jobs.push(Job { what: Held::New(40, vec![(Seat::ArmL, l)]), ask: Ask::Make, ..w.jobs[0].clone() });
        w.wants.insert(40, super::super::owners::Want { aim: super::super::owners::Aim::Mend, whom: 40, seat: None, much: 1.0, coins: 0.0, since: 0.0, tried: 0 });
        w.belt.push(((0, 0), super::super::scrap::Load::Head(40)));
        w.belt.push(((0, 0), super::super::scrap::Load::Part(Lump::from(l))));
        w.unfelt.push(Unfelt { id: 40, by: 40, what: Change::Lost, at: Seat::ArmL, limb: l, own: 1.0 });
        let again: Works = serde_json::from_str(&serde_json::to_string(&w).expect("json")).expect("and back");
        assert!(again.jobs == w.jobs && again.wants == w.wants && again.belt == w.belt && again.unfelt == w.unfelt && again.stocked);
        w.rename(|x: &mut Id| if *x == 40 { *x = PLAYER });
        let text = serde_json::to_string(&w).expect("json");
        assert!(!text.contains("40"), "{text}");
        // (and a world that never heard of any of this has none of it)
        assert!(serde_json::from_str::<Works>("{}").is_ok_and(|w| !w.stocked && w.jobs.is_empty()));
    }
}
