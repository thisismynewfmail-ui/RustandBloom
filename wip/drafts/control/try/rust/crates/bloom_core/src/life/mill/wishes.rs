//! Somebody has something made of somebody: what can come of whom, what that comes to, and how far it has got.
//!
//! It is agreed on at the Intake of a great works, on a green sheet (`works_order.gd`), and signed there. Nothing is given for whoever is brought; it is whoever brings them who pays, and only what has been made is paid for: until it lies behind
//! its door the money is written on the order, and not in the till ([`Society::cannot_be_made`]). The people of the town do it by the same words and at the same prices, and go by what they can spare ([`Society::what_they_order`]).
//!
//! What has been ordered goes through a line of states, one after the other ([`Come`]): signed, hung, the first cut, making, tried, ready, fetched. Whatever is shown, promised or said about it is said of the state that it has reached and
//! of no other. Until the first cut whoever signed can have them back; after it nobody can.

use super::bargain::Brought;
use super::desk::{pronouns, Why};
use super::roads::{arms_for, TAKEN};
use super::{Arrival, Id, Order, Place};
use crate::droid::{book, Class, Droid, Limb, Lump, Seat};
use crate::life::handle::capital;
use crate::life::person::{Deed, Person, Role, PLAYER};
use crate::life::society::Society;
use crate::life::tidings::Tone;
use crate::life::wrought::wares::{ware, Goes, Line, Ware, WARES};
use crate::life::wrought::{good, refused, taken_for};
use crate::rng::{hash, Rng};
use crate::time::DAY;
use bloom_mill::plan;
use bloom_mill::works::{Errand, Letter};
use serde::{Deserialize, Serialize};

/// How far something that has been ordered has got.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Come {
    /// it stands on the sheet, and whoever it is about stands in the hall
    #[default]
    Signed,
    /// they hang there
    Hung,
    /// they sit opposite themselves: from now on nobody has them back
    Begun,
    /// so many boxes of its road have done their part
    Making(u8),
    /// somebody has tried it, and it does what it is for
    Tried,
    /// it lies behind its door
    Ready,
    Fetched,
    /// it is not to be had, and the money is given back
    Never,
}
/// One thing that is to be made of somebody.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Thing {
    /// its row (`wrought::wares::WARES`), and where it can be one of several, which
    pub kind: String,
    pub shape: u8,
    /// what was paid for it
    pub fee: f32,
    pub come: Come,
    /// since when it is so
    pub when: f64,
    /// the number on it, and the door behind which it lies, as soon as there is either
    pub no: u32,
    pub door: u16,
    /// so many times somebody has been told that it lies there
    pub told: u8,
}
/// And what stands on the sheet besides.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wish {
    /// what is on the plate, if it is not to be their name; whether that stands beside it; and whether there is to be nothing at all
    pub plate: String,
    pub keeps: bool,
    pub bare: bool,
    /// they are put off first; whoever signed asks them, when it comes to that; the governor is taken out
    pub off: bool,
    pub myself: bool,
    pub free: bool,
    /// arms that are put to it: the house's, or one that somebody has brought in a bag
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arms: Vec<Limb>,
    /// the two colours of the coat they came in
    pub cloth: [u32; 2],
    /// what all that costs, and the arms of the house
    pub costs: f32,
    /// since when they have been waited for at the place where she is asked, by the clock of the house; and whether the box has rung for them
    pub waits: u64,
    pub rung: bool,
    /// they have come along, and she has seen them
    pub along: bool,
}

/// What somebody would like to have, as they have written it down: into what, what else of what is over, and the ticks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wished {
    pub kind: String,
    pub shape: u8,
    pub more: Vec<String>,
    pub plate: String,
    pub keeps: bool,
    pub bare: bool,
    pub off: bool,
    pub myself: bool,
    pub free: bool,
}
/// What the ticks on the green sheet cost: coins.
pub const TICKS: [(&str, &str, f32); 5] = [
    ("off", "Off first", 2.0),
    ("myself", "I will ask {them} myself", 0.0),
    ("keeps", "{they} keeps {their} own name", 2.0),
    ("bare", "Nothing engraved", 1.0),
    ("free", "Without the governor", 15.0),
];
/// An arm of the house, for whoever has too few.
pub const ARM: f32 = 2.0;
/// So many things besides, of what is over.
pub const MOST: usize = 3;
/// Less than what was paid by so much, for whoever has them back before the first cut.
pub const THOUGHT: f32 = 2.0;
/// An order that nothing comes of lapses after so many days.
const LAPSES: f64 = 9.0 * DAY;

/// What there is of somebody, or of something, as far as that matters for what can come of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stuff {
    /// who is in it; nought: nobody
    pub who: Id,
    /// left, and right
    pub arms: [bool; 2],
    pub back: bool,
    pub shins: bool,
    pub kg: f32,
    /// what the head by itself weighs
    pub head: f32,
    /// there is nothing in that head any more
    pub quiet: bool,
    pub flat: bool,
}
impl Stuff {
    pub fn of_somebody(id: Id, d: &Droid) -> Stuff {
        let has = |s: Seat| d.limb(s).is_some_and(|x| !x.broken());
        Stuff { who: id, arms: [has(Seat::ArmL), has(Seat::ArmR)], back: d.torso.is_some(), shins: has(Seat::LegL) || has(Seat::LegR), kg: d.mass(), head: d.head.mass(), quiet: d.head.broken(), flat: d.pressed.is_some() }
    }
    pub fn of_a_part(x: &Lump) -> Stuff {
        let has = |s: Seat| x.limb.seat == s && !x.limb.broken() || s.hook().and_then(|i| x.on[i]).is_some_and(|l| !l.broken());
        Stuff { arms: [has(Seat::ArmL), has(Seat::ArmR)], back: x.limb.seat == Seat::Torso, shins: has(Seat::LegL) || has(Seat::LegR), kg: x.mass(), flat: x.pressed.is_some(), ..Stuff::default() }
    }
    fn hands(&self) -> u8 {
        self.arms.iter().filter(|a| **a).count() as u8
    }
}

/// Why it cannot be that, in the words of whoever stands behind the counter. (Those that are said at other counters as well are in `wrought::refused`.)
pub mod no {
    pub const A_BLOCK: &str = "That is a block. There is no table for that.";
    pub const NOBODY: &str = "There is nobody in there to be awake in it.";
    pub const QUIET: &str = "There is nothing left in there that would light up.";
    pub const TOO_HEAVY: &str = "That back does not go through the rolls.";
    pub const STAYS_DOWN: &str = "It would not leave the ground. We have tried.";
    pub const OWN_HAND: &str = "It would have to be a hand of her own that does it.";
    pub const TAKEN: &str = "That has been taken already. It is the same arm.";
    pub const ONE_SPINE: &str = "She has one back. You will have to choose.";
    pub const OURS: &str = "One of ours. No.";
    pub const ELSEWHERE: &str = "Not here. They do that in the other town.";
    pub const SILENT: &str = "It can be done silent, or it can be done on Thursday.";
}

/// Can that come of it? So many arms of the house it takes; or why not.
pub fn could_be(s: &Stuff, kind: &str) -> Result<u8, &'static str> {
    let Some(w) = ware(kind) else { return Err(refused::NO_SUCH) };
    if s.flat { return Err(no::A_BLOCK); }
    let (has, wants, back) = (s.hands(), arms_for(kind), w.takes.contains(&7) || w.takes.contains(&6));
    if s.kg > 160.0 && back { return Err(no::TOO_HEAVY); }
    if s.who == 0 {
        // ---- a limb out of somebody's bag, or a trunk that is nobody's
        return if w.awake() { Err(no::NOBODY) } else if if back { s.back } else { has >= wants } { Ok(0) } else { Err(refused::NOTHING_TO_HOLD_WITH) };
    }
    if s.quiet && w.takes.contains(&1) { return Err(no::QUIET); }
    if kind == "scout" && s.head > 7.0 { return Err(no::STAYS_DOWN); }
    if !w.awake() { return if if back { s.back } else { has >= wants } { Ok(0) } else { Err(refused::NOTHING_TO_HOLD_WITH) }; }
    // (it has to be a hand of her own that pulls, or steers)
    if matches!(kind, "roadster" | "sidearm" | "longeye") && (has == 0 || !s.back) { return Err(no::OWN_HAND); }
    // (without any she goes on the forelegs of the hound)
    if kind == "hound" && has == 0 { return Ok(0); }
    Ok(wants.saturating_sub(has))
}
/// Which fields of the chart are taken for it, of whoever that is. (Of an arm it is the right one, if there is one.)
pub fn fields_of(s: &Stuff, kind: &str) -> Vec<u8> {
    let arm = if s.arms[1] { 10 } else { 9 };
    let mut v: Vec<u8> = TAKEN.iter().find(|t| t.0 == kind).map_or(vec![], |t| t.1.iter().flat_map(|x| x.1).map(|f| if *f == 0 { arm } else { *f }).collect());
    if let Some(w) = ware(kind) { for f in w.takes { if !v.contains(f) { v.push(*f); } } }
    v.retain(|f| match f { 9 => s.arms[0], 10 => s.arms[1], 6 | 7 => s.back, 11 => s.shins, 1..=5 | 12 => s.who != 0, _ => true });
    v.sort_unstable();
    v.dedup();
    v
}
/// Of all that has nobody in it: what else could be made of what is over when that is made, and these besides; and why not, of the others.
pub fn what_is_over(s: &Stuff, kind: &str, more: &[String]) -> Vec<(&'static str, Result<(), &'static str>)> {
    let own = |k: &str| arms_for(k);
    let backs = |k: &str| match k { "shellback" => Some(7u8), "backbone" => Some(6), _ => ware(k).filter(|w| w.takes.contains(&7)).map(|_| 7) };
    let used: u8 = std::iter::once(kind).chain(more.iter().map(String::as_str)).filter(|k| *k != "shellback").map(own).sum();
    let left = s.hands().saturating_sub(used);
    WARES.iter().filter(|w| !w.awake()).map(|w| (w.id, match could_be(s, w.id) {
        Err(e) => Err(e),
        Ok(_) if more.len() >= MOST => Err(no::TAKEN),
        Ok(_) => match backs(w.id) {
            Some(b) if std::iter::once(kind).chain(more.iter().map(String::as_str)).any(|k| backs(k) == Some(b)) => Err(no::ONE_SPINE),
            Some(_) => Ok(()),
            None if left >= own(w.id) => Ok(()),
            None => Err(no::TAKEN),
        },
    })).collect()
}
/// One after the other: first what needs an arm, then what is made of the back; and last of all what they become themselves.
fn in_a_row(kind: &str, more: &[String]) -> Vec<String> {
    let mut v: Vec<String> = more.to_vec();
    v.sort_by_key(|k| matches!(k.as_str(), "shellback" | "backbone") as u8 * 2 + (k == "shellback") as u8);
    v.push(kind.into());
    v
}

/// What it comes to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bill {
    /// in the order in which they are made
    pub things: Vec<(String, f32)>,
    /// so many arms of the house; and what those and the ticks cost
    pub arms: u8,
    pub ticks: f32,
}
impl Bill {
    pub fn all(&self) -> f32 {
        self.things.iter().map(|t| t.1).sum::<f32>() + self.ticks
    }
}
/// One of the things on the green sheet, as it stands there for whoever is on the scales.
#[derive(Clone)]
pub struct Row {
    pub ware: &'static Ware,
    pub fee: f32,
    /// so many arms of the house; or why they cannot become that
    pub could: Result<u8, &'static str>,
    /// which fields are taken, and how good a one would come of it, 1 to 5
    pub takes: Vec<u8>,
    pub grade: u8,
    /// what else could be made of what is over
    pub over: Vec<(&'static str, Result<(), &'static str>)>,
    /// in so many minutes of the clock on the wall
    pub minutes: f32,
    /// what whoever it is about says to it; they read it too, upside down
    pub says: &'static str,
}
/// The whole sheet.
#[derive(Clone)]
pub struct Sheet {
    pub who: Id,
    pub name: String,
    pub stuff: Stuff,
    /// why they cannot be made into anything at all
    pub why: Option<String>,
    pub rows: Vec<Row>,
    /// what the clerk would make of them, and why
    pub clerk: (&'static str, &'static str),
    /// in so many minutes the first cut is made; and one more round takes so many
    pub cut: f32,
    pub round: f32,
}

/// What somebody says who reads on the sheet, upside down, what they are to become.
pub const HERS: [(&str, &str); 23] = [
    ("hound", "Would I be allowed indoors?"),
    ("burden", "Is it far, mostly?"),
    ("scout", "How high does one go?"),
    ("orderly", "Would they mind that it is me?"),
    ("post", "Which hours?"),
    ("shellback", "Is there nobody in that one?"),
    ("brolly", "That is my good coat."),
    ("hindsight", "Which way would I be looking?"),
    ("doorward", "Which street?"),
    ("nightwatch", "All of it? The whole night?"),
    ("journeyman", "What would I be making?"),
    ("wireless", "Would I know what I was saying?"),
    ("roadster", "I never learnt to ride a bicycle. Does that matter?"),
    ("backbone", "Is there nobody in that one? Could it be that one?"),
    ("sidearm", "I should have to know whom for."),
    ("longeye", "How far away are they?"),
    ("helve", "The right one is the stronger. I ought to say so."),
    ("lantern", "That is one of the nice ones."),
    ("lodestar", "Whom would I have to find?"),
    ("valuer", "Would anybody believe me?"),
    ("latchkey", "Whose door is it?"),
    ("stitch", "I always did the buttons."),
    ("stick", "Is it for somebody old?"),
];
/// And whatever it is.
pub const ANY: [&str; 2] = ["Would you still know me?", "Whatever is the least trouble."];
/// What whoever stands behind the counter says while somebody turns the sheet over.
pub const CLERK: [&str; 5] = [
    "Made into something? Then it is the green one. Nothing is paid for them. You pay us.",
    "Four houses in nineteen years. I should think of a key.",
    "Will you ask her yourself, when it comes to it? Some do. It goes better.",
    "She has one spine. You will have to choose.",
    "Most people take the umbrella.",
];

/// The box of a road at which somebody is asked for something, counted from nought: and what the workshop is called where that is.
pub fn asks_at(road: u8) -> (u8, &'static str) {
    [(3, "the Kennels"), (2, "the Plate Room"), (4, "the Parlour"), (1, "the Mews"), (0, "the Proof House"), (1, "the Lamp Room"), (0, "the Glovers")][(road.clamp(1, 7) - 1) as usize]
}
/// How one of the things stands, for whoever has it before them in print: and no more is said of it than is so.
pub fn as_it_stands(t: &Thing) -> String {
    let what = a(&t.kind);
    match t.come {
        Come::Signed => format!("[ ] {what}: ordered"),
        Come::Hung => format!("[ ] {what}: ordered, and hung up"),
        Come::Begun | Come::Making(_) => format!("[ ] {what}: is being made"),
        Come::Tried => format!("[ ] {what}: made, and tried"),
        Come::Ready => format!("[x] {what}: lies ready, {}", super::pickup::where_that_is(t.door)),
        Come::Fetched => format!("[x] {what}: fetched"),
        Come::Never => format!("[ ] {what}: not to be had any more"),
    }
}
/// How a thing is called when one speaks of it: "a lantern", "an orderly".
pub fn a(kind: &str) -> String {
    let n = ware(kind).map_or("thing", |w| w.name);
    let n = n.split(',').next().unwrap_or(n);
    format!("{} {n}", if n.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
}

impl Society {
    /// Is that one of the houses in which things are made of people? It has little doors by the street.
    pub(in crate::life) fn makes_things(&self, l: Place) -> bool {
        self.works.mills.at(l).is_some_and(|m| plan::is_great(m.house))
    }
    /// What it costs: a weapon as much as it will be worth.
    pub(in crate::life) fn fee_for(&self, kind: &str, grade: u8) -> f32 {
        let k = (grade.clamp(1, 5) - 1) as f32 / 4.0;
        match kind { "sidearm" => (85.0 + 55.0 * k).round(), "longeye" => (240.0 + 140.0 * k).round(), k => ware(k).map_or(0.0, |w| w.fee) }
    }
    /// How good a one would come of them, as far as one can say that before they have been asked.
    pub fn would_come_out(&self, id: Id, kind: &str) -> u8 {
        let (Some(w), Some(d)) = (ware(kind), self.p(id).droid.as_deref()) else { return 3 };
        good::grade(&taken_for(w, d), self.suits(id, kind), 0.4, false, 0)
    }
    /// May that one be made into anything, by whoever has brought them? Err: what is said about it.
    pub(in crate::life) fn may_be_made(&self, id: Id, by: Id) -> Result<(), String> {
        if self.too_young(by) { return Err(refused::YOUNG.into()); }
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return Err(refused::BORN.into()) };
        if self.made_into(id).is_some() { return Err(refused::TWICE.into()); }
        if self.works.mills.all.iter().any(|m| m.1.hand(id).is_some() || m.1.built.iter().any(|b| b.2 == id)) { return Err(no::OURS.into()); }
        let [they, them, _] = pronouns(q);
        if d.owner == 0 { return Err(capital(&format!("{they} belongs to nobody but {}. {} would have to sign, and {they} says no. We did ask.", itself(them), capital(they)))); }
        if d.owner != by { return Err(format!("It says here that {they} is somebody else's. Bring them along.")); }
        Ok(())
    }
    /// What it comes to; or why not.
    pub(in crate::life) fn is_to_cost(&self, l: Place, s: &Stuff, w: &Wished) -> Result<Bill, String> {
        let m = self.works.mills.at(l).ok_or("There is no works here.")?;
        let arms = could_be(s, &w.kind).map_err(str::to_string)?;
        if w.more.len() > MOST { return Err(no::TAKEN.into()); }
        for (i, k) in w.more.iter().enumerate() {
            let over = what_is_over(s, &w.kind, &w.more[..i]);
            over.iter().find(|o| o.0 == k).ok_or(refused::NO_SUCH.to_string())?.1.map_err(str::to_string)?;
        }
        let free = w.free && ware(&w.kind).is_some_and(|k| matches!(k.goes, Goes::Arm(_)));
        if free && plan::look(m.house) != plan::KURO { return Err(no::ELSEWHERE.into()); }
        let awake = ware(&w.kind).is_some_and(|k| k.awake());
        let grade = |k: &str| if s.who != 0 { self.would_come_out(s.who, k) } else { 3 };
        let ticks = [w.off && s.who != 0, false, w.keeps && awake && !w.bare, w.bare, free].into_iter().zip(TICKS).map(|(on, t)| if on { t.2 } else { 0.0 }).sum::<f32>() + ARM * arms as f32;
        Ok(Bill { things: in_a_row(&w.kind, &w.more).into_iter().map(|k| { let c = self.fee_for(&k, grade(&k)); (k, c) }).collect(), arms, ticks })
    }
    /// An arm that is nobody's: one off a hook in the Store, the best there is; and if none hangs there, one off the rope.
    fn an_arm_of_the_house(&mut self, l: Place, side: Seat, tag: u64) -> Limb {
        let like = |x: &Lump| x.limb.seat == side && !x.limb.broken() && x.limb.grade >= 2 && x.pressed.is_none();
        let had = self.lots.get_mut(&l).and_then(|f| {
            let k = f.stock.slots.iter().enumerate().filter_map(|(i, s)| Some((i, s.as_ref()?.lump.as_deref().filter(|x| like(x))?.limb.grade))).max_by_key(|x| x.1)?.0;
            f.stock.slots[k].take()?.lump
        });
        if let Some(x) = had { return x.limb; }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, tag as i64, side as i64, 0xA2A]));
        let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
        let culture = self.land.towns[l.0 as usize].culture;
        let m = (0..12).map(|_| book::pick(c, culture, &mut r)).find(|m| book::model(c, *m).arms).unwrap_or(0);
        Limb { grade: 3, ..Limb::new(c, m, side, r.next_u64() as u32) }
    }
    /// Which houses they lived in, and which they had a key to: a hand remembers doors.
    pub(in crate::life) fn doors_of(&self, id: Id) -> Vec<Place> {
        let q = self.p(id);
        let own = |h: &crate::life::person::Post| (h.town, h.lot);
        let of = q.droid.as_deref().map_or(0, |d| d.owner);
        let theirs = if of != 0 { self.p(of).home.as_ref().map(own) } else { None };
        let mut v: Vec<Place> = [q.home.as_ref().map(own), q.post.as_ref().map(own), theirs].into_iter().flatten().filter(|p| self.land.towns.get(p.0 as usize).is_some_and(|t| (p.1 as usize) < t.lots.len())).collect();
        v.dedup();
        v.truncate(4);
        v
    }

    /// What it would look like, made of them, for whoever draws the sheet: a page that is made up for it, and that nobody keeps.
    pub fn as_it_would_be(&self, l: Place, s: &Stuff, part: Option<&Lump>, kind: &str, shape: u8) -> Option<crate::droid::wrought::Drawn> {
        use crate::body::wardrobe::Slot;
        let w = ware(kind)?;
        let packed = |c: crate::color::Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let q = self.people.get(s.who as usize).filter(|_| s.who != 0);
        let (parts, head) = match q.and_then(|q| q.droid.as_deref()) { Some(d) => (taken_for(w, d), Some(d.head)), None => (part?.all().copied().collect(), None) };
        let cloth = q.and_then(|q| q.wear.get(Slot::Jacket).or(q.wear.get(Slot::OuterTop))).map_or([0x4A5A78, 0x2E3440], |g| [packed(g.a), packed(g.b)]);
        let (hair, iris) = self.colours_of(s.who, head.as_ref());
        let feels = if w.awake() && s.who != 0 { self.beads(s.who).iter().take(crate::life::wrought::BEADS as usize).map(|b| (b.feel * 100.0).clamp(-100.0, 100.0) as i8).collect() } else { vec![] };
        let page = crate::life::wrought::Wrought {
            kind: w.id.into(), of: s.who, who: if w.awake() { s.who } else { 0 }, head, parts: parts.into_iter().take(5).collect(), pose: crate::life::wrought::pose_of(w.id), cloth, hair, iris, feels, beads: if w.awake() { (1 << crate::life::wrought::BEADS) - 1 } else { 0 },
            plate: q.map_or(String::new(), |q| q.given.clone()), keeps: true, steel: self.is_the_black_house(l), set: 2, grade: 4, ..Default::default()
        };
        Some(crate::droid::wrought::Drawn { shape, ..page.drawn(crate::droid::wrought::WHOLE) })
    }

    /// And of whatever goes about on a body of its own: they, as they would stand there.
    pub fn as_they_would_stand(&self, id: Id, kind: &str) -> Option<Droid> {
        let Goes::Walks(models) = ware(kind)?.goes else { return None };
        let d = self.people.get(id as usize).filter(|_| id != 0)?.droid.as_deref()?;
        let (torso, limbs) = super::roads::another_body(id, models, &taken_for(ware(kind)?, d), hash(self.seed, &[id as i64, 0xB0D1E5]) as u32)?;
        Some(Droid { torso: Some(torso), limbs, own: [0.4; 5], ..d.clone() })
    }

    // ------------------------------------------------------------- signed

    /// It is signed: what is to be made of whom, for whom, and what has been paid. Whoever it is about stands in the hall already (`gives_up`), or it is a thing that lies on the counter. The number of the order. (Whether whoever signs has the
    /// money is asked before that.)
    pub(in crate::life) fn is_ordered(&mut self, l: Place, by: Id, s: &Stuff, part: Option<Lump>, w: &Wished, b: &Bill, doors: Vec<Place>) -> u32 {
        use crate::body::wardrobe::Slot;
        let now = self.clock.t;
        let packed = |c: crate::color::Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let cloth = if s.who == 0 { [0; 2] } else { let q = self.p(s.who); q.wear.get(Slot::Jacket).or(q.wear.get(Slot::OuterTop)).map_or([0; 2], |g| [packed(g.a), packed(g.b)]) };
        let lot = if s.who != 0 { self.works.mills.at(l).and_then(|m| m.page_of(s.who)).map_or(0, |t| t.no) } else { 0 };
        let missing: Vec<Seat> = [Seat::ArmR, Seat::ArmL].into_iter().filter(|x| !s.arms[(*x == Seat::ArmR) as usize]).take(b.arms as usize).collect();
        let arms = missing.into_iter().map(|x| self.an_arm_of_the_house(l, x, now as u64)).collect();
        let wish = Wish { plate: w.plate.trim().chars().filter(|c| !c.is_control()).take(crate::life::wrought::PLATE).collect(), keeps: w.keeps && !w.bare, bare: w.bare, off: w.off && s.who != 0, myself: w.myself && s.who != 0, free: w.free, arms, cloth, costs: b.ticks, ..Wish::default() };
        let things: Vec<Thing> = b.things.iter().map(|(k, fee)| Thing { kind: k.clone(), fee: *fee, shape: if *k == w.kind { w.shape } else { 0 }, when: now, ..Thing::default() }).collect();
        let words: Vec<String> = things.iter().map(|t| t.kind.clone()).collect();
        let no = self.orders_there(l, Order { what: Errand::Made, lot, by, paid: b.all(), how: w.kind.clone(), things, wish: Some(Box::new(wish)), ..Order::default() });
        if by != 0 { self.p_mut(by).coins -= b.all(); }
        let (how, more) = (words[0].clone(), words[1..].join(" "));
        if let Some(m) = self.works.mills.at_mut(l) {
            if let Some(t) = m.page_mut(lot).filter(|_| lot != 0) { (t.order, t.doors, t.ticks) = (no, doors, super::desk::Ticks { off: w.off, ..Default::default() }); }
            match m.gate.iter_mut().rev().find(|a| a.who == s.who && s.who != 0) {
                Some(a) => { (a.letter, a.order, a.how, a.more, a.calm) = (Letter::M, no, how, more, false); }
                None => m.gate.push(Arrival { what: part.into_iter().collect(), by, at: now, letter: Letter::M, order: no, how, more, ..Arrival::default() }),
            }
        }
        no
    }

    // ------------------------------------------------------------- one after the other

    pub(super) fn wish_of(&self, l: Place, order: u32) -> Option<Wish> {
        self.works.mills.at(l)?.orders.iter().find(|o| o.no == order && order != 0)?.wish.as_deref().cloned()
    }
    /// It has got as far as that: what has been ordered of somebody, or that one thing of all that has been. Nothing goes back in that line.
    pub(super) fn has_come_as_far_as(&mut self, l: Place, order: u32, kind: &str, to: Come) {
        if order == 0 { return; }
        let now = self.clock.t;
        let Some(o) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order)) else { return };
        // (whoever hangs there hangs there for all of it)
        if to == Come::Hung { for t in o.things.iter_mut().filter(|t| t.come < to) { (t.come, t.when) = (to, now); } return; }
        if let Some(t) = o.things.iter_mut().find(|t| t.kind == kind && t.come < Come::Ready).filter(|t| t.come < to) { (t.come, t.when) = (to, now); }
        self.rings_for_whoever_asks(l, order);
    }
    /// It lies behind its door, and has a number. Now it is paid; and now, and not before, somebody is told.
    pub(super) fn is_ready_for_them(&mut self, l: Place, order: u32, kind: &str, no: u32, door: u16) {
        let now = self.clock.t;
        let Some(o) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order && order != 0)) else { return };
        let last = o.things.last().is_some_and(|t| t.kind == kind);
        let Some(t) = o.things.iter_mut().find(|t| t.kind == kind && t.come < Come::Ready) else { return };
        (t.come, t.when, t.no, t.door) = (Come::Ready, now, no, door);
        // (what the ticks cost is owed with the last of it)
        let due = t.fee + if last { o.wish.as_ref().map_or(0.0, |w| w.costs) } else { 0.0 };
        let by = o.by;
        self.into_the_till(l, due);
        self.is_printed_anew(l, order);
        self.is_told_that_it_is_ready(l, order, kind, door, by);
    }
    /// One of the things, or all that is still to come, cannot be made: it has been stolen on the way, or let out, or it has not done what it is for the second time either. The whole of what was paid for it is given back that minute, and
    /// whoever has paid is told which it is. Nobody else is taken for it: it was to be them.
    pub(super) fn cannot_be_made(&mut self, l: Place, order: u32, kind: Option<&str>, why: &str) {
        let now = self.clock.t;
        let Some(o) = self.works.mills.at_mut(l).and_then(|m| m.orders.iter_mut().find(|o| o.no == order && order != 0)) else { return };
        let costs = o.wish.as_ref().map_or(0.0, |w| w.costs);
        let n = o.things.len();
        let (mut back, mut which) = (0.0, vec![]);
        for (i, t) in o.things.iter_mut().enumerate() {
            if t.come >= Come::Ready || kind.is_some_and(|k| k != t.kind) || kind.is_some() && !which.is_empty() { continue; }
            (t.come, t.when) = (Come::Never, now);
            back += t.fee + if i + 1 == n { costs } else { 0.0 };
            which.push(t.kind.clone());
        }
        if which.is_empty() { return; }
        let (by, lot) = (o.by, o.lot);
        let over = o.things.iter().all(|t| matches!(t.come, Come::Never | Come::Fetched));
        self.is_paid_back(l, by, back);
        self.is_printed_anew(l, order);
        if over { if let Some(m) = self.works.mills.at_mut(l) { m.orders.retain(|x| x.no != order); } }
        let name = self.works.mills.at(l).and_then(|m| m.page(lot)).map(|t| t.name.clone()).filter(|_| lot != 0);
        let what: Vec<String> = which.iter().map(|k| a(k)).collect();
        let what = super::talk::listed(&what.iter().map(String::as_str).collect::<Vec<_>>());
        if by == PLAYER {
            let of = name.map_or(String::new(), |n| format!(" of {n}"));
            self.works.word.push((Tone::Word, format!("The scrap works has written: {what} cannot be made{of}. {why} They have sent back all that was paid for it, \u{a4}{back:.2}.")));
        } else if by != 0 { self.is_told_that_nothing_comes_of_it(by, lot, &what); }
    }
    fn is_paid_back(&mut self, l: Place, by: Id, much: f32) {
        // (the dead want nothing back)
        if by != 0 && self.p(by).alive() { self.p_mut(by).coins += much; } else { self.into_the_till(l, much); }
    }
    /// Whoever signed has thought better of it, and it has not been begun: they have them back, for two coins. Err: what is said.
    pub(in crate::life) fn thinks_better_before_the_cut(&mut self, by: Id, l: Place, who: Id) -> Result<f32, String> {
        let Some(m) = self.works.mills.at(l) else { return Err("There is no works here.".into()) };
        let Some(o) = m.orders.iter().find(|o| o.what == Errand::Made && o.lot != 0 && m.page(o.lot).is_some_and(|p| p.who == who)).cloned() else { return Err("It does not say here that anything is to be made of them.".into()) };
        if o.by != by { return Err("That is for whoever signed.".into()); }
        if o.things.iter().any(|t| t.come >= Come::Begun) { return Err("It has been begun.".into()); }
        let (now, no) = (self.clock.t, o.no);
        let back = (o.paid - THOUGHT).max(0.0);
        self.is_paid_back(l, by, back);
        self.into_the_till(l, o.paid - back);
        if let Some(k) = self.works.mills.at(l).and_then(|m| m.gate.iter().position(|a| a.who == who)) {
            // (they stand in the hall yet, and have only to turn round)
            if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); m.orders.retain(|x| x.no != no); if let Some(t) = m.page_mut(o.lot) { t.order = 0; } }
            if let Some(d) = self.p_mut(who).droid.as_deref_mut() { (d.berth, d.firm) = (crate::droid::Berth::Free, None); }
            self.give_android(who, by);
            self.is_had_back(by, l, who);
            return Ok(back);
        }
        let Some(m) = self.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        // (the same order, and the same number on it: only that it is they themselves who are wanted now)
        if let Some(x) = m.orders.iter_mut().find(|x| x.no == no) { (x.what, x.paid, x.since) = (Errand::Owner, 0.0, now); x.things.clear(); x.wish = None; }
        if let Some(t) = m.page_mut(o.lot) { (t.order, t.kept) = (0, now + super::desk::FORTNIGHT); }
        if let Some(t) = m.token_of(who) { let d = &mut m.works.flow.tok_mut(t).c.docket; (d.letter, d.errand, d.how, d.begun) = (Letter::K, Errand::Owner, String::new(), false); d.more.clear(); }
        let i = m.inside_mut(who, now);
        (i.hope, i.gone) = (1.0, (i.gone - 0.25).max(0.0));
        Ok(back)
    }
    /// Every five seconds: is what has been ordered still on its way? What nobody carries any more is not made; and what nobody has been able to make for nine days is not made either.
    pub(super) fn is_still_being_made(&mut self, l: Place, o: &Order) {
        let Some(m) = self.works.mills.at(l) else { return };
        if o.things.iter().all(|t| t.come >= Come::Ready) { return; }
        let on_its_way = m.works.flow.toks.iter().any(|t| t.c.docket.order == o.no && t.c.docket.what != bloom_mill::works::What::Ware) || m.gate.iter().any(|a| a.order == o.no);
        if !on_its_way {
            let begun = o.things.iter().any(|t| t.come >= Come::Begun);
            self.cannot_be_made(l, o.no, None, if begun { "It has got lost on the way." } else { "Whoever it was to be is not there any more." });
        } else if self.clock.t - o.since > LAPSES && !o.things.iter().any(|t| t.come == Come::Ready) {
            self.cannot_be_made(l, o.no, None, "It has lain there for nine days.");
        }
    }

    // ------------------------------------------------------------- what the people of the town have made

    /// Somebody of the town stands at the counter with one of theirs, and has them made into something: they pay, and nothing is given for them. None: they have not got the money, or do not care for it.
    pub(in crate::life) fn has_something_made_of_them(&mut self, by: Id, whom: Id, l: Place, why: Why) -> Option<crate::life::owners::Dealt> {
        let mut r = crate::life::works::daily(self, 0x0A5E, whom as i64);
        let (w, b) = self.what_they_order(l, by, whom, why, &mut r)?;
        let s = Stuff::of_somebody(whom, self.p(whom).droid.as_deref()?);
        let (name, doors) = (self.p(whom).given.clone(), self.doors_of(whom));
        let before = self.p(by).coins;
        let n = self.gives_up(whom, by, l, super::desk::Ticks::default(), why)?;
        // (whatever was given for them goes back into the till)
        let paid = (self.p(by).coins - before).max(0.0);
        self.p_mut(by).coins -= paid;
        self.into_the_till(l, paid);
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(whom)).map_or(0, |t| t.no);
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { t.paid = 0.0; if let Some(s) = t.steps.first_mut() { s.1 = super::Step::In(0.0); } }
        // (out by the gate before anybody had turned round: then there is nothing to be ordered)
        if self.works.mills.at(l).is_none_or(|m| !m.gate.iter().any(|a| a.who == whom)) { return Some(crate::life::owners::Dealt { what: format!("something for {name}"), looks: n.turned, ..Default::default() }); }
        self.is_ordered(l, by, &s, None, &w, &b, doors);
        // (their half of the ticket has said something else)
        let order = self.works.mills.at(l).and_then(|m| m.page(lot)).map_or(0, |t| t.order);
        self.is_printed_anew(l, order);
        let (what, now) = (a(&w.kind), self.clock.t);
        self.p_mut(by).note(now, format!("I have ordered {what}. It is to be made of {name}. It costs less than one would think."), 0.5, vec![whom]);
        Some(crate::life::owners::Dealt { what, bill: b.all(), looks: n.turned, ..Default::default() })
    }
    /// Somebody of the town has come for what they have ordered: they lay their half on the counter, and the arm fetches it. None: nothing of theirs lies there.
    pub(in crate::life) fn calls_for_theirs(&mut self, by: Id, l: Place) -> Option<crate::life::owners::Dealt> {
        let g = self.plan_at(l)?;
        let s = g.find("pickup")?;
        let now = self.clock.t;
        let m = self.works.mills.at(l)?;
        let v: Vec<(u32, String, bloom_mill::flow::Tok)> = m.orders.iter().filter(|o| o.what == Errand::Made && o.by == by).flat_map(|o| o.things.iter().filter(|t| t.come == Come::Ready).map(move |t| (o.no, t.kind.clone(), t.door)))
            .filter_map(|(no, kind, door)| Some((no, kind, m.works.flow.kept(s).find(|k| k.1.c.docket.order == no && k.0 == door)?.1.id))).collect();
        let first = v.first()?.1.clone();
        let m = self.works.mills.at_mut(l)?;
        for (order, _, tok) in v { if !m.counter.iter().any(|c| c.tok == tok) { m.counter.push(super::pickup::Call { by, asks: super::pickup::Asks::Fetch, tok, order, since: now }); } }
        m.works.flow.nudge(s);
        Some(crate::life::owners::Dealt { what: a(&first), ..Default::default() })
    }

    /// Somebody gives somebody up at a great works, and has the money for something: what they have made of them. None: they only want them gone, as most people do.
    pub(in crate::life) fn what_they_order(&self, l: Place, owner: Id, whom: Id, why: Why, r: &mut Rng) -> Option<(Wished, Bill)> {
        if !self.makes_things(l) || self.too_young(owner) || self.may_be_made(whom, owner).is_err() { return None; }
        let (o, q) = (self.p(owner), self.p(whom));
        let s = Stuff::of_somebody(whom, q.droid.as_deref()?);
        let spare = (o.coins - 6.0) * 0.3;
        // (of ten who have the money for it six like the idea)
        if spare < 5.0 || !r.chance(0.6) { return None; }
        let full = self.are_about(l) >= super::pickup::WAITS;
        let lost = o.memory.iter().any(|m| m.act == Deed::Vanished) || o.mood.grief > 0.5;
        let good: Vec<(&'static str, f32)> = WARES.iter().filter(|w| could_be(&s, w.id).is_ok() && !(full && w.awake())).map(|w| {
            // ---- why they give them up, and what they do all day
            let by_why = match (why, w.id) {
                (Why::Mother, "wireless" | "lantern") => 6.0,
                (Why::Cross, "helve" | "roadster") => 4.0,
                (Why::Worn, "stick" | "journeyman") => 4.0,
                (Why::Afraid, "doorward") => 6.0,
                (Why::Rent, "helve" | "brolly" | "latchkey") => 2.0,
                (Why::New, "lodestar") => 3.0,
                (Why::New, _) => 0.4,
                _ => 1.0,
            };
            (w.id, w.asked * by_why * by_trade(o, w.id) * if lost && w.id == "lodestar" { 4.0 } else { 1.0 })
        }).filter(|(k, _)| self.fee_for(k, 3) + ARM * could_be(&s, k).unwrap_or(0) as f32 <= spare).collect();
        if good.is_empty() { return None; }
        let kind = good[r.weighted(&good.iter().map(|g| g.1).collect::<Vec<_>>())].0;
        let like = o.tie(whom).map_or(0.0, |t| t.like);
        let awake = ware(kind).is_some_and(|w| w.awake());
        // (three in ten have them put off first, and that is those who have known them longest; one in six says that they will ask them themselves)
        let mut w = Wished { kind: kind.into(), shape: r.below(4) as u8, off: r.chance((0.18 + 0.5 * like.max(0.0)).min(0.7)), keeps: awake && r.chance(0.35 + 0.4 * like.max(0.0)), myself: r.chance(0.17), ..Wished::default() };
        // (and what is over is worth something too, to whoever can do with it)
        if r.chance(0.22) { if let Some(k) = what_is_over(&s, kind, &[]).into_iter().filter(|x| x.1.is_ok()).map(|x| x.0).nth(r.below(3)) { w.more.push(k.into()); } }
        loop {
            let b = self.is_to_cost(l, &s, &w).ok()?;
            if b.all() <= spare { return Some((w, b)); }
            if !w.more.is_empty() { w.more.clear() } else if w.keeps { w.keeps = false } else if w.off { w.off = false } else { return None; }
        }
    }
}
/// What somebody can do with in their day, who does that for a living.
fn by_trade(o: &Person, kind: &str) -> f32 {
    let is = |v: &[Role]| v.contains(&o.role);
    let good = match kind {
        "roadster" | "hindsight" => is(&[Role::Courier]),
        "hound" | "sidearm" => is(&[Role::Guard, Role::Captain, Role::Soldier]),
        "nightwatch" => is(&[Role::Farmer, Role::Herder, Role::Hunter]),
        "burden" => is(&[Role::Porter, Role::Trader]),
        "stitch" => is(&[Role::Tailor, Role::Weaver, Role::Nurse]),
        "helve" => is(&[Role::Builder, Role::Mason, Role::Miner, Role::Labourer, Role::Woodcutter, Role::Farmer]),
        "orderly" => is(&[Role::Medic, Role::Nurse]),
        "wireless" => is(&[Role::Barkeep, Role::Waiter]),
        "valuer" => is(&[Role::Dealer, Role::Banker, Role::Jeweller, Role::Keeper]),
        _ => false,
    };
    if good { 6.0 } else { 1.0 }
}
/// Herself, himself, itself.
fn itself(them: &str) -> &'static str {
    match them { "him" => "himself", "it" => "itself", "her" => "herself", _ => "themselves" }
}
/// What stands on the sheet, tab by tab.
pub const TABS: [(Line, &str); 7] = [(Line::Kennels, "Beasts"), (Line::Mews, "Wheels"), (Line::Parlour, "House"), (Line::Plate, "Plate"), (Line::Glovers, "Hands"), (Line::Lamps, "Lamps"), (Line::Proof, "Arms")];

impl crate::life::stage::Stage {
    /// What is on the scales, or could be: somebody who stands beside one, or something in one's bag.
    pub fn stuff_of(&self, what: Brought) -> Option<(Stuff, Option<Lump>)> {
        match what {
            Brought::Who(id) => Some((Stuff::of_somebody(id, self.soc.p(id).droid.as_deref()?), None)),
            Brought::Slot(i) => { let x = **self.soc.p(PLAYER).bag.slots.get(i)?.as_ref()?.lump.as_ref()?; Some((Stuff::of_a_part(&x), Some(x))) }
        }
    }
    /// The green sheet, for whoever that is: what they can become, and what not, and why. (It is asked for when somebody else is on the scales, and not three times a second.)
    pub fn wishes_there(&self, l: Place, what: Brought, more: &[String]) -> Option<Sheet> {
        if !self.soc.makes_things(l) { return None; }
        let (s, part) = self.stuff_of(what)?;
        let why = if s.who != 0 { self.soc.may_be_made(s.who, PLAYER).err() } else if self.soc.too_young(PLAYER) { Some(refused::YOUNG.into()) } else { None };
        let minutes = |v: Vec<u64>| v.last().map_or(0.0, |ms| *ms as f32 / 60_000.0);
        let rows = WARES.iter().map(|w| {
            let grade = if s.who != 0 { self.soc.would_come_out(s.who, w.id) } else { part.as_ref().map_or(3, |x| good::grade(&[x.limb], good::fits(x.limb.model().id, w.id), 0.4, false, 0)) };
            Row {
                ware: w, fee: self.soc.fee_for(w.id, grade), could: could_be(&s, w.id), takes: fields_of(&s, w.id), grade, over: what_is_over(&s, w.id, more), minutes: minutes(bloom_mill::orders::takes_about(&[w.id])),
                says: HERS.iter().find(|h| h.0 == w.id).map_or(ANY[0], |h| h.1),
            }
        }).collect();
        let name = if s.who != 0 { self.soc.p(s.who).given.clone() } else { part.map_or(String::new(), |x| x.limb.plain()) };
        let [cut, all] = [&["latchkey"][..], &["latchkey", "latchkey"]].map(|v| minutes(bloom_mill::orders::takes_about(v)));
        Some(Sheet { who: s.who, name, stuff: s, why, rows, clerk: if s.who != 0 { self.soc.clerk_would_say(s.who) } else { ("", "") }, cut: bloom_mill::orders::to_the_cut() as f32 / 60_000.0, round: all - cut })
    }
    /// What it comes to as it is written there now. Err: why it cannot be.
    pub fn comes_to_there(&self, l: Place, what: Brought, w: &Wished) -> Result<Bill, String> {
        let Some((s, _)) = self.stuff_of(what) else { return Err("You have not got that with you.".into()) };
        self.soc.is_to_cost(l, &s, w)
    }
    /// The green sheet is signed. Err: why it is not.
    pub fn signs_the_green_sheet(&mut self, l: Place, what: Brought, w: &Wished, why: Why) -> Result<super::bargain::Left, String> {
        if !self.soc.makes_things(l) { return Err(refused::NO_SUCH.into()); }
        if !self.creative && !self.soc.is_in(PLAYER, l) { return Err("One would have to go there.".into()); }
        if self.soc.too_young(PLAYER) { return Err(refused::YOUNG.into()); }
        let Some(h) = self.brings_there(l).into_iter().find(|h| h.what == what) else { return Err("You have not got that with you.".into()) };
        if let Some(w) = h.why { return Err(w); }
        let Some((s, part)) = self.stuff_of(what) else { return Err("They do not take that.".into()) };
        if s.who != 0 { self.soc.may_be_made(s.who, PLAYER)?; }
        let b = self.soc.is_to_cost(l, &s, w)?;
        let has = self.soc.p(PLAYER).coins;
        if has < b.all() { return Err(format!("You have \u{a4}{has:.2}, and {} is \u{a4}{:.2}.", a(&w.kind), b.all())); }
        let name = h.name.clone();
        if s.who == 0 {
            // ---- a limb out of the bag: it lies on the counter, and has a number of its own order
            let Brought::Slot(i) = what else { return Err("They do not take that.".into()) };
            self.soc.p_mut(PLAYER).bag.slots[i] = None;
            self.soc.is_ordered(l, PLAYER, &s, part, w, &b, vec![]);
            self.events.push(crate::life::stage::Event::Sound { name: "metal", at: self.you.pos + glam::Vec3::Y, loud: 0.5 });
            return Ok(super::bargain::Left { coins: -b.all(), lot: 0, words: format!("The {name} is laid on the green cloth. It is to be {}.", a(&w.kind)), new: 0 });
        }
        let id = s.who;
        self.near_enough(PLAYER, id).or_else(|e| if self.creative { Ok(()) } else { Err(e) })?;
        let doors = self.soc.doors_of(id);
        let before = self.soc.p(PLAYER).coins;
        self.is_scrapped(PLAYER, l, id, super::desk::Ticks::default(), why)?;
        // (nothing is paid for them: whatever came out of the till goes back into it)
        let (lot, paid) = self.soc.works.mills.at(l).and_then(|m| m.page_of(id)).map_or((0, 0.0), |t| (t.no, t.paid));
        if paid > 0.0 {
            self.soc.p_mut(PLAYER).coins -= paid;
            self.soc.into_the_till(l, paid);
        }
        if let Some(t) = self.soc.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)) { t.paid = 0.0; if let Some(s) = t.steps.first_mut() { s.1 = super::Step::In(0.0); } }
        // (whoever has nothing left in them that does as it is told may be gone before anybody has turned round: then nothing is signed)
        if self.soc.works.mills.at(l).is_none_or(|m| !m.gate.iter().any(|a| a.who == id)) { return Err(format!("{name} is gone. {} was out by the gate before anybody had turned round.", capital(pronouns(self.soc.p(id))[0]))); }
        self.soc.is_ordered(l, PLAYER, &s, None, w, &b, doors);
        if !self.soc.is_handed_a_ticket(PLAYER, l, id) { self.toast(Tone::Word, "They hold out the ticket. There is no room for it in your bag, and they let go of it."); }
        Ok(super::bargain::Left { coins: self.soc.p(PLAYER).coins - before, lot, words: format!("{name} is told to stand over there. It is to be {}.", a(&w.kind)), new: 0 })
    }
}
