//! Things with somebody in them, and things that were a part of somebody: what the great works make out of whoever is brought there.
//!
//! There is one page to each such thing ([`Wrought`], `Society::wrought`), and one number that stands on both. The thing itself is a thing like any other:
//! a stack in a bag, a coat, a weapon, a piece of furniture, something on wheels. All that it carries is its number (`Stack::no`); so it can be bought and
//! stolen, lent, lost and saved wherever things can, and nobody has to know anything about it who only wants to put it into a box. Whoever wants to know
//! more asks the page.
//!
//! Whoever is awake in such a thing is somebody, under the same number as ever: alive, with a memory, with ties to people, somebody who can be looked for and
//! mourned. They are where the thing is. That is never written down as if it were true by itself: it is read off the thing, by looking for it (`whereis.rs`).
//!
//! * `wares.rs`: what is made, a row to each, with all that can be measured or said about it;
//! * `good.rs`: what somebody is good for, and how good a one comes of it;
//! * `whereis.rs`: the look round: where every one of them is, twice a second near by and once a night everywhere;
//! * `helps.rs`: the one door at which the rest of the world asks whether somebody has something for that;
//! * `acts.rs`: what they need, what wears them, and what each does that none before it has done;
//! * `words.rs`: what they say.
//!
//! None of it is for anybody under eighteen: they are not given one, nor sold, lent or left one, they cannot use one, and they are told nothing about it.

use super::item::Stack;
use super::person::{Id, *};
use super::society::Society;
use crate::body::wardrobe::{self, Garment};
use crate::color::Rgb;
use crate::droid::{Berth, Change, Limb, Past, Seat};
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use bloom_arms::dice::Dice;
use bloom_arms::{Maker, Piece};
use serde::{Deserialize, Serialize};
use wares::{scales, ware, Goes, Ware, Way};

pub mod acts;
pub mod good;
pub mod helps;
pub mod wares;
pub mod whereis;
pub mod words;
#[cfg(test)]
mod tests;

/// A house, or any place with a door: which town, and which lot in it.
pub type Place = (u16, u16);

/// How whoever is in it came to agree.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Asked {
    /// nobody was asked: there is nobody in it, or they were off
    #[default]
    Nobody,
    /// whoever ordered it asked them, to their face
    You,
    /// somebody of the house did
    House,
    /// they said neither yes nor no, or said no; and a clamp did it for them
    Clamp,
}

/// How far each hand is shut, in degrees: elbow, wrist, fingers, thumb.
pub type Pose = [[i16; 4]; 2];

/// One thing, and all that is known about it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wrought {
    /// the number on it, never given twice
    pub no: u32,
    /// its row (`wares::WARES`)
    pub kind: String,
    /// where it was made, and under which lot whoever it was had been written down there
    pub works: Place,
    pub lot: u32,
    /// whose limbs these are; 0 for those of the house
    pub of: Id,
    /// who is awake in it; 0 for nobody
    pub who: Id,
    /// who gave them up, and who ordered it; 0 the house itself
    pub by: Id,
    pub to: Id,
    pub made: f64,
    /// 1 to 5
    pub grade: u8,
    /// how often they had been made into something before
    pub times: u8,
    pub asked: Asked,
    /// the head that is in it; or, where only the beads are, the one that hangs empty somewhere, so that it can be found again
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<Limb>,
    /// as they were that day: five at the most
    pub parts: Vec<Limb>,
    pub pose: Pose,
    /// the two colours of the coat they came in
    pub cloth: [u32; 2],
    /// the colours of the hair and of the eyes
    pub hair: u32,
    pub iris: u32,
    /// what is on the plate, eighteen letters at the most; and whether the name they had stands beside it
    pub plate: String,
    pub keeps: bool,
    /// which of the eleven beads are lit, a bit each, the first of them the lowest
    pub beads: u16,
    /// what the eight notes are drawn from
    pub notes: u32,
    /// of a key: the houses it opens. Of whoever keeps a door: whom they are to let in. Of a needle: at whom it points
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub opens: Vec<Place>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lets: Vec<Id>,
    pub points: Id,
    /// of whoever works at a bench: which recipes, and how far they are with each
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bench: Vec<(u16, f32)>,
    /// the governor has been taken out
    pub free: bool,
    /// in the black house brass is steel, the number large and the name small and red
    pub steel: bool,
    /// how it is set: how far a lamp is open, 0 shut, 1 half, 2 open
    pub set: u8,
    pub uses: u32,
    pub mended: u8,
    /// when it was last oiled, when anybody last had a word for whoever is in it, and until when they say nothing of their own accord
    pub oil: f64,
    pub spoken: f64,
    pub hush: f64,
    /// where it was seen last, and who had it
    pub last: ([f32; 3], Id),
    /// for how many nights nobody has found it
    #[serde(skip_serializing_if = "nought")]
    pub missed: u8,
}
fn nought(v: &u8) -> bool {
    *v == 0
}

/// All that anybody under eighteen is ever told about any of them.
pub const NOT_FOR_YOU: &str = "That's not for you.";
/// How many letters go on a plate, and how many beads on a wire.
pub const PLATE: usize = 18;
pub const BEADS: u8 = 11;

impl Wrought {
    pub fn ware(&self) -> &'static Ware {
        // (a row is never taken out; whoever has a page out of a world that knows more than this one has something that is a row at least)
        ware(&self.kind).unwrap_or(&wares::WARES[0])
    }
    /// The number it was bought for, as good as it is by now.
    pub fn bold(&self) -> f32 {
        self.ware().bold(self.grade)
    }
    /// How many of the beads are lit.
    pub fn lit(&self) -> u32 {
        self.beads.count_ones()
    }
    /// It has lost a grade: and with it one of the eleven days, the first to go being the one that was brightest longest ago. (The day on the
    /// scales, which is the last, goes last.)
    fn loses_a_grade(&mut self) {
        self.grade = self.grade.saturating_sub(1).max(1);
        if self.who != 0 && self.lit() > 1 {
            let at = (hash(self.notes as u64, &[self.no as i64, self.lit() as i64]) % (self.lit() as u64 - 1)) as u32;
            if let Some(i) = (0..BEADS).filter(|i| self.beads >> i & 1 == 1).nth(at as usize) {
                self.beads &= !(1 << i);
            }
        }
    }
    /// Everybody's number in it is somebody else's now.
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.of, &mut self.who, &mut self.by, &mut self.to, &mut self.points, &mut self.last.1].into_iter().for_each(re);
        self.lets.iter_mut().for_each(re);
        self.head.iter_mut().chain(&mut self.parts).for_each(|l| l.rename(re));
    }
}

/// An order, as it lies before whoever makes it.
#[derive(Clone, Debug, Default)]
pub struct Making {
    pub kind: &'static str,
    /// where it can be one of several, which: the iron at the end of a helve
    pub shape: u8,
    pub works: Place,
    pub lot: u32,
    pub of: Id,
    pub who: Id,
    pub by: Id,
    pub to: Id,
    pub asked: Asked,
    /// they were put off first
    pub off: bool,
    pub head: Option<Limb>,
    pub parts: Vec<Limb>,
    /// how well it goes with them (`Society::suits`); nought, and it is asked for
    pub suits: f32,
    /// how much afraid they were when they were asked
    pub fear: f32,
    pub times: u8,
    pub cloth: [u32; 2],
    pub plate: String,
    pub keeps: bool,
    pub free: bool,
    pub opens: Vec<Place>,
    pub points: Id,
}

/// Why something is not made, in the words of whoever has to say it.
pub mod refused {
    pub const NOTHING_TO_HOLD_WITH: &str = "There is nothing there to hold it with.";
    pub const YOUNG: &str = "Not for anybody your age.";
    pub const BORN: &str = "That one was born. We have no drawer for it.";
    pub const TWICE: &str = "This has been through once. If you want her taken out of it, that is the other counter.";
    pub const NO_SUCH: &str = "We do not make that here.";
}

impl Society {
    /// The page about a number, if there is one.
    pub fn page(&self, no: u32) -> Option<&Wrought> {
        if no == 0 { None } else { self.wrought.get(&no) }
    }
    pub fn page_mut(&mut self, no: u32) -> Option<&mut Wrought> {
        if no == 0 { None } else { self.wrought.get_mut(&no) }
    }
    /// Is there somebody in it, and who?
    pub fn soul_in(&self, s: &Stack) -> Option<Id> {
        self.soul_of(s.no())
    }
    pub fn soul_of(&self, no: u32) -> Option<Id> {
        self.page(no).map(|w| w.who).filter(|w| *w != 0 && self.p(*w).alive())
    }
    /// What somebody has been made into.
    pub fn made_into(&self, id: Id) -> Option<&Wrought> {
        self.people.get(id as usize)?.droid.as_deref().and_then(|d| d.into).and_then(|n| self.page(n)).filter(|w| w.who == id)
    }
    /// Is it nobody's business because they are not grown?
    pub fn too_young(&self, id: Id) -> bool {
        id != 0 && !self.p(id).adult(&self.clock)
    }

    /// It is made: there is a page about it from now on, and whoever is in it is in it. The number; or why not, in the words of whoever says so. (What it is
    /// carried as is another matter: `goods_of`.)
    pub fn is_made_into(&mut self, m: Making) -> Result<u32, &'static str> {
        let Some(w) = ware(m.kind) else { return Err(refused::NO_SUCH) };
        let born = |i: Id| i != 0 && !self.p(i).made();
        if born(m.of) || born(m.who) {
            return Err(refused::BORN);
        }
        if self.too_young(m.to) || self.too_young(m.by) {
            return Err(refused::YOUNG);
        }
        if m.who != 0 && (!w.awake() || !self.p(m.who).alive()) || m.who == 0 && w.awake() {
            return Err(refused::NO_SUCH);
        }
        if m.who != 0 && self.made_into(m.who).is_some() {
            return Err(refused::TWICE);
        }
        let hands = m.parts.iter().filter(|l| l.seat.arm()).count();
        if w.arm && hands == 0 || w.takes.contains(&9) && w.takes.contains(&10) && w.id != "hound" && w.id != "shellback" && hands == 0 {
            return Err(refused::NOTHING_TO_HOLD_WITH);
        }
        let now = self.clock.t;
        self.next_wrought = self.next_wrought.max(self.wrought.keys().next_back().copied().unwrap_or(0)) + 1;
        let no = self.next_wrought;
        let of = if m.of != 0 { m.of } else { m.who };
        let mut r = Rng::new(hash(self.seed, &[no as i64, of as i64, 0x3A0E]));
        let suits = if m.suits > 0.0 { m.suits } else if of != 0 { self.suits(of, w.id) } else { good::fits(m.parts.first().map_or("", |l| l.model().id), w.id) };
        let grade = good::grade(&m.parts, suits, m.fear, m.asked == Asked::Clamp, m.times);
        // (one in twenty goes dark in the making, out of dread)
        let dark = m.off || m.who != 0 && r.chance(0.05);
        let head = m.head.or_else(|| if of != 0 { self.p(of).droid.as_deref().map(|d| d.head) } else { None });
        let (hair, iris) = self.colours_of(of, head.as_ref());
        let page = Wrought {
            no, kind: w.id.into(), works: m.works, lot: m.lot, of: m.of, who: m.who, by: m.by, to: m.to, made: now, grade, times: m.times, asked: if m.off { Asked::Nobody } else { m.asked },
            head: head.map(|l| if w.way == Way::Awake { Limb { soul: 0, ..l } } else { l }), parts: m.parts.iter().take(5).copied().collect(), pose: pose_of(w.id), cloth: m.cloth, hair, iris,
            plate: m.plate.chars().filter(|c| !c.is_control()).take(PLATE).collect(), keeps: m.keeps, beads: if w.awake() { (1 << BEADS) - 1 } else { 0 }, notes: r.next_u64() as u32,
            opens: m.opens, lets: vec![], points: m.points, bench: vec![], free: m.free, steel: self.is_the_black_house(m.works), set: 2, uses: 0, mended: 0, oil: now, spoken: now, hush: 0.0,
            last: (if of != 0 { self.whereabouts(of) } else { [0.0; 3] }, m.to), missed: 0,
        };
        self.wrought.insert(no, page);
        if m.who != 0 {
            self.goes_into(m.who, no, w.way, m.to, dark);
        }
        Ok(no)
    }
    /// The same without a works: out of somebody who is there, as they are, and all at once. For whoever has everything there is, and for trying out.
    pub fn is_made_at_once(&mut self, id: Id, kind: &'static str, to: Id) -> Result<u32, &'static str> {
        let Some(w) = ware(kind) else { return Err(refused::NO_SUCH) };
        let q = self.p(id);
        let Some(d) = q.droid.as_deref() else { return Err(refused::BORN) };
        let packed = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let coat = q.wear.get(wardrobe::Slot::Jacket).or(q.wear.get(wardrobe::Slot::OuterTop)).map_or([0x4A5A78, 0x2E3440], |g| [packed(g.a), packed(g.b)]);
        let homes = [q.home, q.post].into_iter().flatten().map(|h| (h.town, h.lot)).collect::<std::collections::BTreeSet<_>>();
        let parts = taken_for(w, d);
        let m = Making {
            kind: w.id, of: id, who: if w.awake() { id } else { 0 }, by: d.owner, to, asked: if w.awake() { Asked::You } else { Asked::Nobody }, head: Some(d.head), parts: parts.clone(), fear: 0.4, cloth: coat,
            plate: q.given.clone(), keeps: true, opens: if w.does.contains(&wares::Does::Open) { homes.into_iter().collect() } else { vec![] }, points: if w.id == "lodestar" { d.owner } else { 0 }, ..Making::default()
        };
        let no = self.is_made_into(m)?;
        if !w.awake() {
            // (it has been taken off them, whatever else becomes of them)
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() {
                for l in &parts {
                    if let Some(k) = l.seat.hook() { if d.limbs[k].is_some_and(|o| o.seed == l.seed) { d.limbs[k] = None } }
                }
            }
            self.refit(id);
        }
        Ok(no)
    }
    /// Somebody is in the thing with that number, and nowhere else.
    fn goes_into(&mut self, id: Id, no: u32, way: Way, to: Id, dark: bool) {
        let now = self.clock.t;
        self.drop_errand(id);
        self.leave_post(id);
        let at = self.whereabouts(id);
        let q = self.p_mut(id);
        (q.at, q.follows) = (at, 0);
        let Some(d) = q.droid.as_deref_mut() else { return };
        d.into = Some(no);
        (d.owner, d.price) = (to, None);
        if way != Way::Body {
            (d.torso, d.limbs, d.own) = (None, [None; 4], [0.0; 5]);
            d.berth = Berth::Wrought(no);
        }
        (d.on, d.boot, d.charge, d.pressed) = (!dark, 0.0, 1.0, None);
        d.remember(Past { when: now, what: Change::Wrought, seat: None, limb: None, by: to });
        q.refitted();
        self.noted(id);
    }
    /// The colours of somebody's hair and eyes, as whoever draws them has them.
    fn colours_of(&self, id: Id, head: Option<&Limb>) -> (u32, u32) {
        let packed = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
        let cast = if id != 0 { crate::droid::code::Cast::of(&self.p(id).genome) } else { crate::droid::code::Cast::plain() };
        let look = head.map(|l| crate::droid::wrought::hair_and_eyes(l, &cast));
        look.map_or((0x3A2E28, 0x4A7A9A), |(h, i)| (packed(h), packed(i)))
    }
    /// Is that the house of those who build in black?
    pub fn is_the_black_house(&self, l: Place) -> bool {
        l != (0, 0) && self.land.history.places.get(l.0 as usize).is_some_and(|p| p.culture == crate::civ::style::KURO)
    }

    /// What a page is carried as: one stack, or three, if it is worn. (Of whoever goes about on another body, or on wheels, there is nothing to carry.)
    pub fn goods_of(&self, no: u32, shape: u8) -> Vec<Stack> {
        let Some(w) = self.page(no) else { return vec![] };
        w.goods(shape)
    }

    /// How much whoever is in it cares to do for whoever has it, 0 to 1. Under .2 they do what the iron does and no more.
    pub fn will(&self, no: u32, holder: Id) -> f32 {
        let Some(w) = self.page(no) else { return 0.0 };
        if w.who == 0 {
            // (where there never was anybody there is nobody to be asked. Where there was, and is not any more, the iron does what iron does)
            return if w.ware().awake() { 0.2 } else { 1.0 };
        }
        let q = self.p(w.who);
        if !q.wakeful() {
            return 0.2;
        }
        let (like, trust, fear) = q.tie(holder).map_or((0.0, 0.0, 0.0), |t| (t.like, t.trust, t.fear));
        // (thirty hours without a word are nothing. After that each day counts)
        let days = ((self.clock.t - w.spoken - 30.0 * HOUR) / DAY).max(0.0) as f32;
        let asked = if w.asked == Asked::You && w.to == holder { 0.15 } else { 0.0 } - if w.asked == Asked::Clamp { 0.2 } else { 0.0 };
        (0.5 + 0.5 * like + 0.25 * trust - 0.3 * fear + asked - (0.1 * days).min(0.5)).clamp(0.0, 1.0)
    }
    /// Somebody has had a word for whoever is in it, or has laid a hand on it for a moment: the days count from nothing again.
    pub fn a_word_for(&mut self, no: u32) {
        let now = self.clock.t;
        if let Some(w) = self.page_mut(no) {
            w.spoken = now;
        }
    }
    /// The page is closed: there is no such thing any more. Whoever was in it is somebody who is in nothing.
    pub fn page_is_closed(&mut self, no: u32) -> Option<Wrought> {
        let w = self.wrought.remove(&no)?;
        if let Some(d) = (w.who != 0).then(|| self.p_mut(w.who).droid.as_deref_mut()).flatten().filter(|d| d.into == Some(no)) {
            d.into = None;
            if d.berth == Berth::Wrought(no) {
                d.berth = Berth::Free;
            }
        }
        if w.who != 0 {
            self.noted(w.who);
        }
        Some(w)
    }
    /// Everybody in the books under another number than before: so on the pages too.
    pub(super) fn rename_pages(&mut self, re: impl Fn(&mut Id) + Copy) {
        self.wrought.values_mut().for_each(|w| w.rename(re));
    }
}

impl Wrought {
    /// What it is carried as.
    pub fn goods(&self, shape: u8) -> Vec<Stack> {
        let w = self.ware();
        let s = scales(self.grade);
        let plate = (!self.plate.is_empty()).then(|| self.plate.clone());
        let print = self.parts.first().map_or(0, print_of);
        match w.goes {
            Goes::Thing(v) => vec![Stack { q: s.q, data: print, wrought: self.no, text: plate, ..Stack::new(v[shape as usize % v.len()], 1) }],
            Goes::Worn(v) => {
                let (a, b) = self.parts.first().map_or((0x8A8D92, 0x4A4C52), |l| (l.model().paint.shell, l.model().paint.second));
                v.iter().filter_map(|n| wardrobe::def(n)).map(|def| {
                    let g = Garment::named(wardrobe::DEFS[def as usize].id, a, b, wardrobe::Pattern::Solid, s.q);
                    Stack::garment(Garment { seed: print, wrought: self.no, ..g })
                }).collect()
            }
            Goes::Arm(v) => {
                let class = v[self.parts.first().map_or(0, |l| l.class as usize).min(v.len() - 1)];
                let p = Piece::forge(Maker::Nobody, class, s.arm, &mut Dice::new(self.notes as u64 ^ 0x6EA7));
                vec![Stack::armed(Piece { seed: print, wrought: self.no, story: 0, ..p })]
            }
            Goes::Stands(_) => w.items().first().map(|k| Stack { q: s.q, make: Some([0, 3, self.no]), text: plate, ..Stack::new(*k, 1) }).into_iter().collect(),
            Goes::Walks(_) | Goes::Rolls(_) => vec![],
        }
    }
}

/// How the hands are shut in each of them, to begin with.
pub fn pose_of(kind: &str) -> Pose {
    let one = |p: [i16; 4]| [[0; 4], p];
    let both = |p: [i16; 4]| [p, p];
    match kind {
        "sidearm" => one([0, 78, 84, 58]),
        "longeye" => one([0, 0, 12, 30]),
        "roadster" => both([4, 12, 80, 55]),
        "helve" => one([0, 0, 88, 60]),
        "latchkey" => one([0, 0, 70, 40]),
        "stitch" => one([0, -35, 48, 46]),
        "stick" => one([0, -62, 30, 25]),
        "brolly" => one([0, 90, 30, 25]),
        "lantern" => both([0, 20, 35, 20]),
        "doorward" => one([0, 0, 40, 40]),
        "nightwatch" => one([35, 0, 84, 60]),
        "wireless" => one([30, 25, 50, 45]),
        "journeyman" => both([80, 0, 60, 50]),
        "burden" => both([0, 0, 60, 40]),
        _ => [[0; 4]; 2],
    }
}

/// Of what make a limb is, in a number: which class, which model, and which casting of it. A thing carries that with it, so that it can be known for what it is, and
/// drawn, by whoever has not got its page.
pub fn print_of(l: &Limb) -> u32 {
    1 << 31 | (l.class as u32) << 28 | (l.model as u32 & 0x7F) << 21 | l.seed & 0x1F_FFFF
}
/// And back: class, model and casting.
pub fn of_print(v: u32) -> Option<(crate::droid::Class, u8, u32)> {
    if v >> 31 == 0 {
        return None;
    }
    let class = *crate::droid::Class::ALL.get((v >> 28 & 7) as usize)?;
    Some((class, (v >> 21 & 0x7F) as u8, v & 0x1F_FFFF))
}
/// What a thing says of whose it was, wherever that is written on it.
pub fn print_on(s: &Stack) -> u32 {
    s.wear.as_ref().map(|g| g.seed).or(s.piece.map(|p| p.seed)).unwrap_or(s.data)
}

/// Which limbs of somebody a thing takes, out of what they have on: for whoever has no machines, but only the two of them before him.
pub fn taken_for(w: &Ware, d: &crate::droid::Droid) -> Vec<Limb> {
    let has = |s: Seat| d.limb(s).copied();
    let mut v: Vec<Limb> = vec![];
    if w.arm {
        v.extend(has(Seat::ArmR).or(has(Seat::ArmL)));
    }
    for f in w.takes {
        match f {
            9 => v.extend(has(Seat::ArmL)),
            10 => v.extend(has(Seat::ArmR)),
            11 => v.extend(has(Seat::LegL).into_iter().chain(has(Seat::LegR))),
            6 | 7 => v.extend(has(Seat::Torso)),
            _ => {}
        }
    }
    v.truncate(5);
    v
}
