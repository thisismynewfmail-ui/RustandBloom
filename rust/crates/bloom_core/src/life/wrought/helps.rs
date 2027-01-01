//! One door for all of them, and for everybody: has somebody something for that?
//!
//! It is asked wherever the world has always asked whether somebody has a tool: at a lock, at a rock, at a wound, on a stair, in the dark. So a thing works for whoever has it, a
//! courier as well as the player, near by and three countries off; and nobody who asks has to know what there is.
//!
//! What somebody has in their hand comes first, then what they have on, then what is in their bag (`Person::helped`, which needs nothing but the person). Then whoever goes along with
//! them, and what stands within reach (`Stage::helped`).

use super::wares::{ease, of_item, Does, Goes, Ware, Way};
use super::*;
use crate::droid::{book, Class};
use crate::life::item::{self, WEAR0};
use crate::life::stage::Stage;
use glam::Vec3;

/// Where it is that helps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At { Hand, Body, Bag, Beside }

/// The best there is for that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Help {
    /// how much, in whatever that is measured in
    pub much: f32,
    pub no: u32,
    pub item: u16,
    pub grade: u8,
    /// how much whoever is in it cares to; 1 for what has nobody in it
    pub will: f32,
    pub at: At,
}

/// How good a thing is at something, from its row, its grade, and whose limb it was.
pub fn measure(w: &Ware, d: Does, grade: u8, of: Option<(Class, u8, u32)>) -> f32 {
    let labour = of.is_some_and(|o| o.0 == Class::Labor);
    let deft = || of.map_or(0.8, |o| book::model(o.0, o.1).can.deft);
    let e = ease(grade);
    match d {
        Does::Pick => (w.main * e + w.num("deft") * deft()).min(w.num("most")),
        Does::Dig => e * if labour { w.num("labour") } else { w.main },
        // (it holds whoever leans on it, however old it is: it only gets better than that)
        Does::Lean => (w.main * e).max(w.main),
        Does::Sew | Does::Close => (w.main * e).min(0.98),
        Does::Bear if w.id == "hindsight" => w.num("armour") * e,
        // (a hound is bought for what she does to whoever comes; here it is how far off she hears them)
        Does::Behind if w.id == "hound" => w.num("wakes") * e,
        // what is done or is not
        Does::Open | Does::Rain | Does::Answer | Does::Carry => 1.0,
        _ => w.bold(grade),
    }
}

/// What a piece of armour out of the Plate Room keeps off, 0 to 1: a garment has only one number for its kind, and here it goes by whose back that was.
pub fn bears(g: &Garment) -> Option<f32> {
    let w = of_item(WEAR0 + g.def)?;
    let (e, of) = (ease(6 - g.quality.clamp(1, 5)), of_print(g.seed));
    if w.id != "shellback" {
        return Some(w.num("armour") * e);
    }
    let class = of.map_or(Class::Basic, |o| o.0);
    let which = match g.def().id { "backplate" => 0, "shinplates" => 1, _ => 2 };
    let v = match class {
        Class::Labor => [w.num("labour back"), w.num("labour shins"), w.num("labour forearms")][which],
        Class::Nandroid => w.num("china"),
        _ => [w.main, w.num("shins"), w.num("forearms")][which],
    };
    Some((v * e).min(0.92))
}
/// What a garment out of the great works keeps off a part of whoever has it on: nothing at all, where it is not.
pub fn covers(g: &Garment, part: crate::life::med::Part) -> f32 {
    use crate::life::med::Part::*;
    let there = match g.def().id {
        "backplate" => matches!(part, Chest | Belly | Hips),
        "shinplates" => matches!(part, ShinL | ShinR | FootL | FootR),
        "armplates" => matches!(part, ForeArmL | ForeArmR),
        _ => matches!(part, Head | Neck),
    };
    if there { bears(g).unwrap_or(0.0) } else { 0.0 }
}
/// Of china: it stops one blow, whatever that is, and then it is gone.
pub fn is_china(g: &Garment) -> bool {
    of_item(WEAR0 + g.def).is_some_and(|w| w.id == "shellback") && of_print(g.seed).is_some_and(|o| o.0 == Class::Nandroid)
}

fn offered(id: u16, q: u8, print: u32, no: u32, d: Does, at: At) -> Option<Help> {
    let w = of_item(id).filter(|w| w.does.contains(&d))?;
    let grade = 6 - q.clamp(1, 5);
    Some(Help { much: measure(w, d, grade, of_print(print)), no, item: id, grade, will: 1.0, at })
}
/// Which of two is of more use: what does it better; and of two that do it alike, what is nearer to hand.
fn better(w: &Ware, a: &Help, b: &Help) -> bool {
    if w.less { a.much < b.much } else { a.much > b.much }
}

impl Person {
    /// The best they have about them for that. (Nothing in anybody's own bag is asked for its number who has none: this costs a look at every slot, and no more.)
    pub fn helped(&self, d: Does) -> Option<Help> {
        let mut best: Option<Help> = None;
        let mut take = |h: Option<Help>| if let Some(h) = h {
            let w = of_item(h.item).expect("it is one of them");
            if best.as_ref().is_none_or(|b| better(w, &h, b)) { best = Some(h) }
        };
        if let Some(s) = self.hand.as_ref().filter(|s| s.id >= item::LATCHKEY && s.id < WEAR0) {
            take(offered(s.id, s.q, s.data, s.no(), d, At::Hand));
        }
        for g in self.wear.items.iter().filter(|g| g.wrought != 0 && !self.wear.off.contains(&g.slot())) {
            take(offered(WEAR0 + g.def, g.quality, g.seed, g.wrought, d, At::Body));
        }
        // (whoever has one on them that is meant to be worn has not got it on)
        for s in self.bag.iter().filter(|s| s.id >= item::LATCHKEY && s.id < WEAR0) {
            take(offered(s.id, s.q, s.data, s.no(), d, At::Bag));
        }
        best
    }
}

impl Society {
    /// The same, with what whoever is in it makes of whoever has it. Nobody who is not grown has the use of any of them.
    pub fn helped(&self, who: Id, d: Does) -> Option<Help> {
        // (most of the time there are none in the world)
        if self.wrought.is_empty() || self.too_young(who) {
            return None;
        }
        let h = self.p(who).helped(d)?;
        Some(Help { will: self.will(h.no, who), ..h })
    }
    /// Does somebody have a hand on them that has opened that door before?
    pub fn opens_that(&self, who: Id, l: Place) -> Option<Help> {
        if self.wrought.is_empty() || self.too_young(who) {
            return None;
        }
        let q = self.p(who);
        q.hand.iter().chain(q.bag.iter()).filter(|s| s.id == item::LATCHKEY && s.wrought != 0).find(|s| self.page(s.wrought).is_some_and(|w| w.opens.contains(&l))).map(|s| Help {
            much: 1.0, no: s.wrought, item: s.id, grade: 6 - s.q.clamp(1, 5), will: 1.0, at: At::Bag,
        })
    }
}

impl Stage {
    /// And besides: whoever goes along with them, and what stands within reach of where they are.
    pub fn helped(&self, who: Id, d: Does) -> Option<Help> {
        if self.soc.wrought.is_empty() || self.soc.too_young(who) {
            return None;
        }
        let own = if who == PLAYER { self.in_your_hand(d) } else { None }.or_else(|| self.soc.helped(who, d));
        if own.is_some() {
            return own;
        }
        let here = if who == PLAYER { self.you.pos } else { self.get(who).map_or_else(|| Vec3::from(self.soc.whereabouts(who)), |a| a.pos) };
        self.whoever_stands_by(here, who, d)
    }
    /// What the player holds is what the belt says, and that comes before anything else they have.
    fn in_your_hand(&self, d: Does) -> Option<Help> {
        let s = self.soc.p(PLAYER).bag.slots.get(self.you.slot)?.as_ref().filter(|s| s.no() != 0)?;
        let h = offered(s.id, s.q, s.data, s.no(), d, At::Hand)?;
        Some(Help { will: self.soc.will(h.no, PLAYER), ..h })
    }
    /// Whoever is there on another body, and whatever stands there with somebody in it, that does such a thing for that person.
    pub fn whoever_stands_by(&self, here: Vec3, who: Id, d: Does) -> Option<Help> {
        let mut best: Option<(f32, Help)> = None;
        for w in self.soc.wrought.values().filter(|w| w.who != 0) {
            let k = w.ware();
            if !matches!(k.way, Way::Body | Way::Fixture) || !k.does.contains(&d) {
                continue;
            }
            let q = self.soc.p(w.who);
            let Some(b) = q.droid.as_deref().filter(|b| q.wakeful() && b.into == Some(w.no)) else { continue };
            // (a hound goes with whoever it follows; a box stands where it stands, and serves whoever is let into the house)
            let there = match k.way { Way::Body => q.follows == who || b.owner == who, _ => b.berth.fixed() };
            let far = (self.get(w.who).map_or_else(|| Vec3::from(q.at), |a| a.pos) - here).length();
            if !there || far > reach(k, d) {
                continue;
            }
            if best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, Help { much: measure(k, d, w.grade, w.parts.first().map(|l| (l.class, l.model, l.seed))), no: w.no, item: 0, grade: w.grade, will: self.soc.will(w.no, who), at: At::Beside }));
            }
        }
        best.map(|b| b.1)
    }
}

/// From how far off somebody has something of one that goes about, or stands there.
fn reach(w: &Ware, d: Does) -> f32 {
    match d {
        Does::Bench | Does::Close => w.num("reach"),
        Does::Behind => w.num("wakes"),
        Does::Tell | Does::Watch => w.main,
        _ => 6.0,
    }
}

/// How many times quicker than with bare hands one breaks a block with that, if it has an arm for a handle.
pub fn digs(s: &Stack) -> Option<f32> {
    let w = of_item(s.id).filter(|w| w.id == "helve")?;
    // (three strokes, and then one that counts for two)
    Some(measure(w, Does::Dig, 6 - s.q.clamp(1, 5), of_print(s.data)) * (w.num("twice") + 1.0) / w.num("twice"))
}
/// How much better one bargains with an eye on one's wrist: that is a matter of how good a one it is, and of what she cares to say.
pub fn haggles(h: &Help) -> f32 {
    wares::ware("valuer").map_or(0.0, |w| w.num("trade")) * ease(h.grade) * h.will.clamp(0.3, 1.0)
}

/// Is that a weapon with somebody in it, or a part of somebody? Then it is asked for by its number and not by what it is.
pub fn is_an_arm(w: &Ware) -> bool {
    matches!(w.goes, Goes::Arm(_))
}
