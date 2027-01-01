//! People and weapons: who knows what to do with one, who is afraid of which, who would like to be seen with
//! what, and who carries anything at all.
//!
//! Nobody is told what a weapon is. Whoever grew up where cartridges come from knows a cartridge; the work of
//! strangers has to be puzzled out, and a thing that fell with a star says nothing to a farmer's daughter but
//! that it is pretty, and hums. What has been *done* to somebody with a weapon they remember by the weapon, by
//! the place it hurt, and for a long time.

use super::item::*;
use super::med::Part;
use super::person::{Id, *};
use crate::body::wardrobe::{Outfit, Pattern, Slot};
use crate::civ::style::*;
use crate::color::Rgb;
use crate::rng::{hash, hash01};
use crate::time::{Clock, DAY};
use bloom_arms::dice::Dice;
use bloom_arms::{Era, Weapon};
use serde::{Deserialize, Serialize};

/// What somebody knows about weapons, what has been done to them with one, and which one they cannot get out of
/// their head.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lore {
    /// how far they have got with each kind they have had in their hands, 0 .. 1
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hands: Vec<(Class, f32)>,
    /// and with the notions of each maker
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub makers: Vec<(Maker, f32)>,
    /// what has been done to them and has not been got over
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dread: Vec<Dread>,
    /// seen on somebody else, or in a window
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wish: Option<Wish>,
    /// carried, and not theirs: it goes with the post, and back to the town with it. Which kind, and which one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lent: Option<(Class, u32)>,
    /// something they mean to go and see somebody about
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lack: Option<Lack>,
    /// what somebody of that trade had with them used to be worth so much, when a sword was a ware like any other: for
    /// `Person::standing`, on the first morning, and for nothing else
    #[serde(skip)]
    pub once: f32,
}
impl Lore {
    pub fn is_none(&self) -> bool {
        self.hands.is_empty() && self.makers.is_empty() && self.dread.is_empty() && self.wish.is_none() && self.lent.is_none() && self.lack.is_none()
    }
    pub fn hand(&self, c: Class) -> f32 {
        self.hands.iter().find(|h| h.0 == c).map_or(0.0, |h| h.1)
    }
    pub fn maker(&self, m: Maker) -> f32 {
        self.makers.iter().find(|h| h.0 == m).map_or(0.0, |h| h.1)
    }
    /// A little further with this one. `k` is how much of an occasion it was.
    pub fn learn(&mut self, p: &Piece, k: f32) {
        fn up<T: PartialEq>(v: &mut Vec<(T, f32)>, t: T, k: f32) {
            match v.iter_mut().find(|h| h.0 == t) {
                Some(h) => h.1 += (1.0 - h.1) * k,
                None => v.push((t, k.min(1.0))),
            }
        }
        up(&mut self.hands, p.class, k);
        up(&mut self.makers, p.maker, k * 0.8);
    }
}

/// Something that was done to them with a weapon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dread {
    pub how: How,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Class>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maker: Option<Maker>,
    /// where it hurt: it still does, when they see one
    pub part: Part,
    pub by: Id,
    /// 0 forgotten .. 1 for life
    pub depth: f32,
    pub when: f64,
    pub times: u16,
}
impl Dread {
    /// What is left of it: the worst of it goes within a week or two, the rest hardly at all.
    pub fn now(&self, now: f64) -> f32 {
        let days = ((now - self.when) / DAY).max(0.0) as f32;
        self.depth * (0.45 + 0.55 * (-days / 9.0).exp()) * (-days / 900.0).exp()
    }
}

/// A weapon somebody would give a good deal for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wish {
    pub class: Class,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maker: Option<Maker>,
    /// that very one, and nothing else will do
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<Piece>,
    pub want: f32,
    pub since: f64,
    /// who has it, if anybody they know of
    #[serde(default)]
    pub whose: Id,
}

/// Why somebody would go to where weapons are to be had. (Saved by name.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Why {
    /// they are paid to have one, or would not come home without
    Trade,
    /// something has happened to them, or they think it will
    Fright,
    /// there is one they cannot get out of their head
    Fancy,
    /// nothing left to put in it
    Rounds,
    /// it would fetch something, and they have no more use for it
    Rid,
}
impl Why {
    /// As they would say it, if anybody asked where they were going.
    pub fn text(self) -> &'static str {
        match self {
            Why::Trade => "nobody should do that work with empty hands",
            Why::Fright => "does not feel safe without one",
            Why::Fancy => "has seen one that will not go out of their head",
            Why::Rounds => "there is nothing left to put in it",
            Why::Rid => "it would fetch something, and it only hangs there",
        }
    }
}
/// Something that has to be seen to.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lack {
    pub why: Why,
    /// 0 some day .. 1 today
    pub want: f32,
    /// how often they have come home as they went
    #[serde(default)]
    pub tried: u8,
}

/// A number out of a temper: -1 .. 1 instead of 0 .. 1.
fn lean(v: f32) -> f32 {
    ((v - 0.5) * 2.0).clamp(-1.0, 1.0)
}

/// What a trade teaches about such things.
fn trade(r: Role) -> f32 {
    match r {
        Role::Soldier | Role::Captain => 0.42,
        Role::Guard | Role::Raider => 0.36,
        Role::Explorer | Role::Hunter => 0.33,
        Role::Gladiator | Role::Smith | Role::Mechanic | Role::Engineer => 0.30,
        Role::Scientist | Role::Scholar => 0.24,
        Role::Sailor | Role::Trader | Role::Trainer => 0.16,
        Role::Farmer | Role::Herder | Role::Woodcutter | Role::Miner | Role::Butcher => 0.10,
        Role::Child => -0.20,
        _ => 0.04,
    }
}
/// How hard it is to make somebody of that trade run.
pub fn nerve(r: Role) -> f32 {
    match r {
        Role::Soldier | Role::Captain | Role::Gladiator => 0.42,
        Role::Guard | Role::Raider => 0.34,
        Role::Hunter | Role::Explorer | Role::Smith | Role::Sailor => 0.14,
        Role::Child => -0.6,
        _ => 0.0,
    }
}
/// And what one picks up by growing up somewhere.
fn upbringing(culture: u8) -> f32 {
    match culture {
        KURO => 0.70,
        METRO => 0.55,
        CROWN | GRAU | DEEP | SALT => 0.34,
        HEARTH | YUKI | OSSU => 0.16,
        _ => 0.05,
    }
}

/// Whose makers those have who were here before (`Person::elder`): the number after everybody else's. Nobody has ever come in to
/// them with anything.
pub const BEFORE: u8 = 11;

impl Person {
    /// Which people's makers they grew up with.
    pub fn arms_of(&self) -> u8 {
        if self.elder { BEFORE } else { self.culture }
    }
    /// How well they would manage with this in their hands: 0 no idea which way round .. 1 without looking.
    pub fn know(&self, w: &Weapon) -> f32 {
        let (c, m) = (w.piece.class, w.piece.maker);
        let home = if Maker::of_people(self.arms_of()).iter().any(|q| q.0 == m && q.1 >= 0.5) { 0.14 } else { 0.0 };
        let skill = self.skill(if c.flies() { Skill::Aim } else { Skill::Fight }) * 0.4;
        // (what nobody made, nobody's upbringing is much help with. Unless it was their own who did)
        let (of_use, asks) = match w.era { Era::Star if home == 0.0 => (0.60, 0.80), Era::Husk => (0.75, 0.85), _ => (1.0, 0.90) };
        let all = (upbringing(self.culture) + trade(self.role)) * of_use + home + skill + self.lore.hand(c) * 0.6 + self.lore.maker(m) * 0.35;
        ((all - w.knack * asks) / 0.35 + 0.45).clamp(0.0, 1.0)
    }
    /// Do they so much as see that it is one?
    pub fn sees_weapon(&self, w: &Weapon) -> bool {
        // a blade is a blade, and anything with a hole in the end is known by the hole. What has neither has to be
        // known from somewhere
        let odd = matches!(w.era, Era::Star | Era::Husk);
        !odd || self.know(w) > 0.12 || !self.lore.dread.is_empty() && self.lore.dread.iter().any(|d| d.class == Some(w.piece.class) || d.how == w.harm)
    }
    /// How much of a dread they have of it.
    pub fn flinches(&self, w: &Weapon, now: f64) -> f32 {
        self.lore
            .dread
            .iter()
            .map(|d| {
                let like = if d.class == Some(w.piece.class) { 1.0 } else if d.how == w.harm { 0.7 } else if w.extra.is_some_and(|e| e.0 == d.how) { 0.5 } else if d.maker.is_some() && d.maker == Some(w.piece.maker) { 0.25 } else { 0.0 };
                // (in whoever was made, what current has done does not wear off: `spark`)
                self.still_dreads(d, now) * like
            })
            .fold(0.0, f32::max)
    }
    pub fn flinches_at(&self, h: How, now: f64) -> f32 {
        self.lore.dread.iter().filter(|d| d.how == h).map(|d| d.now(now)).fold(0.0, f32::max)
    }

    /// What was just done to them settles in: with what, where it hurt, by whom, and how bad it was.
    #[allow(clippy::too_many_arguments)]
    pub fn brand(&mut self, how: How, p: Option<&Piece>, part: Part, by: Id, force: f32, now: f64) -> f32 {
        let t = self.pheno().temper;
        // it is not the depth of the wound that does it: it is not having been able to do anything about it
        let cruel = match how {
            How::Shock => 1.0, How::Fire | How::Acid | How::Whip => 0.9, How::Plasma | How::Beam | How::Sonic => 0.8, How::Cold | How::Toxin | How::Blast => 0.7, How::Heavy | How::Shot | How::Crush => 0.6, How::Club => 0.5,
            How::Edge | How::Point | How::Gun | How::Bow => 0.5, How::Force => 0.4, How::Blunt => 0.2,
        };
        let soft = (0.75 + 0.35 * lean(t.neuro) - 0.25 * lean(t.self_control) - 0.15 * lean(t.aggro)).clamp(0.25, 1.4);
        let add = (cruel * (0.22 + 0.6 * force.min(1.2)) * soft * self.takes_it()).clamp(0.0, 0.9);
        let same = |d: &&mut Dread| d.how == how && (d.class == p.map(|p| p.class) || d.class.is_none());
        let depth = match self.lore.dread.iter_mut().find(same) {
            Some(d) => {
                // a second time is worse than twice as bad
                let was = d.now(now);
                (d.depth, d.when, d.part, d.times) = ((was + (1.0 - was) * add * 1.15).min(1.0), now, part, d.times.saturating_add(1));
                if by != 0 {
                    d.by = by;
                }
                d.depth
            }
            None => {
                self.lore.dread.push(Dread { how, class: p.map(|p| p.class), maker: p.map(|p| p.maker), part, by, depth: add, when: now, times: 1 });
                add
            }
        };
        if self.lore.dread.len() > 8 {
            let least = self.lore.dread.iter().enumerate().min_by(|a, b| a.1.now(now).total_cmp(&b.1.now(now))).map(|d| d.0);
            self.lore.dread.remove(least.unwrap_or(0));
        }
        depth
    }

    /// How much they would like to be seen with it, or would hate to be: -1 .. 1. It has nothing to do with what
    /// it can do.
    pub fn fancy(&self, w: &Weapon, now: f64) -> f32 {
        let ph = self.nature();
        let t = &ph.temper;
        let p = &w.piece;
        let tag = |s: &str| self.has_tag(s) as u8 as f32;
        let mut v = 0.55 * w.cool;
        // does it go with what they have on? It matters to some more than to others
        let show = 0.24 + 0.55 * tag("vain") + 0.25 * tag("preppy") + 0.28 * tag("goth") + 0.16 * self.makeup + 0.16 * lean(t.extra).max(0.0);
        v += becomes(&self.wear, p) * show * 1.6;
        // home-made, or from as far away as can be had?
        let own = Maker::of_people(self.arms_of()).iter().any(|q| q.0 == p.maker && q.1 >= 0.5);
        v += if own { 0.12 + 0.10 * tag("loyal") + 0.08 * tag("homebody") } else { 0.18 * lean(t.novelty) + 0.10 * tag("curious") + 0.08 * tag("adventurous") - 0.10 * tag("homebody") };
        if tag("goth") > 0.0 && matches!(p.maker, Maker::Eisenbart | Maker::Elder | Maker::Husbandry) {
            v += 0.25;
        }
        if tag("superstitious") > 0.0 && matches!(p.maker, Maker::Elder | Maker::Visitor | Maker::Husbandry) {
            v -= 0.35;
        }
        // something to be frightened of, for better or worse
        v += w.dire * (0.35 * lean(t.aggro) - 0.30 * lean(t.neuro) - 0.25 * lean(t.agree)) - 0.2 * tag("gentle") * w.dire;
        // everybody has a colour
        let mine = hash01(self.genome.dev, &[0xC0104]) * std::f32::consts::TAU;
        for (i, k) in [(0usize, 0.05f32), (2, 0.12)] {
            let [_, a, b] = Rgb::hex(p.hues()[i]).lab();
            let c = (a.hypot(b) / 0.14).min(1.0);
            v += k * c * (b.atan2(a) - mine).cos();
        }
        // too heavy to carry, or too strange to be any use
        v -= (w.brawn - self.muscle - 0.1).max(0.0) * 0.8;
        v += 0.28 * (self.know(w) - 0.45);
        if p.story != 0 {
            v += 0.2;
        }
        v += 0.08 * (hash01(self.genome.dev, &[p.seed as i64, p.class as i64]) - 0.5) * 2.0;
        (v - 1.3 * self.flinches(w, now)).clamp(-1.0, 1.0)
    }

    /// What it would be worth to them in a fight: harm done, where it reaches, and whether they can work it.
    pub fn trusts(&self, a: &Arm, w: &Weapon, far: f32, gentle: bool) -> f32 {
        let know = self.know(w);
        let c = w.piece.class;
        let fast = a.damage * a.pellets as f32 / (a.pace.max(0.25) + if a.load > 0 { a.reload / a.load as f32 } else { 0.0 });
        if gentle {
            return if a.how == How::Shock { 100.0 * (0.3 + know) } else if matches!(a.how, How::Club | How::Blunt | How::Whip) { 40.0 - a.damage * 0.2 } else { -a.damage };
        }
        let reach = if c.flies() { if far > a.reach { 0.2 } else if far < 1.6 && c.is_long() { 0.55 } else { 1.35 } } else { 0.62 / (1.0 + (far - a.reach).max(0.0) * 0.08) };
        let strong = 1.0 - (a.brawn - self.muscle - 0.15).max(0.0);
        // (whoever has no idea how it goes off has a heavy stick of an awkward shape)
        let of_use = if c.flies() { 0.06 + 0.94 * know } else { 0.5 + 0.5 * know };
        (fast.min(220.0) + 12.0) * reach * strong * of_use
    }
}

impl Person {
    /// Is there anything on them to hold a weapon with? (Of those who were put together some have wheels there, and some have paws.)
    pub fn could_hold_one(&self) -> bool {
        self.droid.as_ref().is_none_or(|d| d.able().hands > 0 && d.gear() != crate::droid::Gear::Paws)
    }
    /// Have they anything on them that is meant for it, and not for the kitchen? (Cheap to ask.)
    pub fn goes_armed(&self) -> bool {
        self.bag.slots.iter().flatten().any(|s| s.piece.is_some_and(|q| !q.class.is_tool()))
    }
    /// Is this the one the town has lent them?
    pub fn on_loan(&self, s: &Stack) -> bool {
        self.lore.lent.is_some_and(|l| s.piece.is_some_and(|q| (q.class, q.seed) == l))
    }
}

/// The best thing to hand for hurting someone who is so far off, or for stopping them: its place in the bag.
pub fn best_slot(p: &Person, far: f32, gentle: bool) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, s) in p.bag.slots.iter().enumerate() {
        let Some(s) = s else { continue };
        let Some(w) = s.facts() else { continue };
        let a = s.arm().expect("it has facts");
        if a.load > 0 && a.flies && s.data == 0 && p.bag.count(a.ammo) == 0 {
            continue;
        }
        let v = p.trusts(&a, &w, far, gentle);
        if best.is_none_or(|b| v > b.0) {
            best = Some((v, i));
        }
    }
    best.map(|b| b.1)
}

/// How well a thing in these colours sits with what somebody has on: about -1 .. 1.
pub fn becomes(o: &Outfit, p: &Piece) -> f32 {
    let [main, hold, trim] = p.hues().map(Rgb::hex);
    let (tags, formal) = manner(p.maker);
    let (mut sum, mut all) = (0.0, 0.0);
    for g in o.items.iter().filter(|g| !o.off.contains(&g.slot())) {
        let w = match g.slot() {
            Slot::Jacket => 1.0,
            Slot::OuterTop => if o.get(Slot::Jacket).is_some() { 0.4 } else { 1.0 },
            Slot::OuterBottom => 0.6,
            Slot::FeetOuter | Slot::Hands => 0.3,
            Slot::Hat => 0.25,
            _ => continue,
        };
        let (d, b) = (g.def(), if g.pat == Pattern::Solid { 0.15 } else { 0.4 });
        let hue = pair(main, g.a) * (1.0 - b) * 0.7 + pair(hold, g.a) * (1.0 - b) * 0.3 + pair(main, g.b).max(pair(trim, g.a)) * b;
        let kin = d.tags.iter().filter(|t| tags.contains(t)).count().min(2) as f32 * 0.8 - 0.6;
        let dress = 1.0 - ((d.formal - formal).abs() / 0.5).min(2.0);
        sum += w * (0.40 * hue + 0.35 * kin + 0.25 * dress);
        all += w;
    }
    if all > 0.0 { sum / all } else { 0.0 }
}
/// Two colours side by side. Black, steel and white go with anything.
fn pair(a: Rgb, b: Rgb) -> f32 {
    let ([la, aa, ba], [lb, ab, bb]) = (a.lab(), b.lab());
    let (c, light) = (aa.hypot(ba).min(ab.hypot(bb)), ((la - lb).abs() - 0.12).clamp(-0.12, 0.30));
    let d = (ba.atan2(aa) - bb.atan2(ab)).abs();
    let d = d.min(std::f32::consts::TAU - d);
    light + if c < 0.035 { 0.35 } else if d < 0.45 { 0.7 } else if d > 2.5 { 0.45 } else { -0.7 * (c / 0.12).min(1.0) }
}
/// In what company each maker's work is seen (words of the wardrobe), and how dressed up it is.
fn manner(m: Maker) -> (&'static [&'static str], f32) {
    match m {
        Maker::Hob => (&["hearth", "farm", "smith", "forest"], 0.15),
        Maker::Verrier => (&["crown", "noble", "banker", "leader"], 0.85),
        Maker::Union => (&["metro", "police", "guard", "soldier", "worker"], 0.35),
        Maker::Quietline => (&["metro", "office", "banker", "police"], 0.7),
        Maker::Raijin => (&["kuro", "tech", "punk", "street"], 0.4),
        Maker::Eisenbart => (&["grau", "goth", "soldier", "noble"], 0.65),
        Maker::Shirakawa => (&["yuki", "shrine", "noble"], 0.7),
        Maker::Cinderlock => (&["deep", "maker", "smith", "miner"], 0.3),
        Maker::Wrackham => (&["salt", "sailor", "tavern"], 0.35),
        Maker::Sethar => (&["ossu", "priest", "noble"], 0.7),
        Maker::Gutter | Maker::Tarnish => (&["rags", "punk", "street", "wander"], 0.05),
        Maker::Visitor => (&["kuro", "tech", "scholar"], 0.5),
        Maker::Husbandry => (&["husk", "tech", "goth"], 0.2),
        Maker::Elder => (&["goth", "priest", "scholar"], 0.6),
        Maker::Works => (&["metro", "kuro", "guard", "noble"], 0.6),
        Maker::Nobody => (&["farm", "rags", "wander"], 0.0),
    }
}

// ----------------------------------------------------------------------- who carries what

/// What somebody of this calling is likely to have, and how likely each.
pub(super) fn calling(r: Role) -> &'static [(Class, f32)] {
    use Class::*;
    match r {
        Role::Guard => &[(Pistol, 1.0), (Revolver, 0.9), (Baton, 0.9), (Spear, 0.9), (Sword, 0.6), (Curved, 0.6), (Shotgun, 0.5), (Carbine, 0.4), (Rifle, 0.4), (Crossbow, 0.5), (Mace, 0.5), (Bill, 0.5), (Cudgel, 0.4), (Scatter, 0.3), (Smg, 0.3), (Stick, 0.25), (Prod, 1.5)],
        Role::Captain => &[(Revolver, 1.2), (Sword, 1.3), (Pistol, 1.0), (Curved, 1.2), (Carbine, 0.5), (Smg, 0.4), (Great, 0.3), (Arc, 0.15), (Prod, 1.0)],
        Role::Soldier => &[(Carbine, 1.4), (Rifle, 1.5), (Smg, 0.8), (Shotgun, 0.7), (Long, 0.25), (Rotary, 0.08), (Thumper, 0.10), (Spear, 0.8), (Sword, 0.6), (Curved, 0.8), (Crossbow, 0.9), (Bow, 0.6), (Great, 0.4), (Bill, 0.5), (Scatter, 0.4), (Flamer, 0.10), (Arc, 0.2), (Emitter, 0.6), (Prod, 1.0)],
        Role::Hunter => &[(Rifle, 1.2), (Bow, 1.4), (Long, 0.35), (Crossbow, 0.8), (Shotgun, 0.7), (Scatter, 0.6), (Spear, 0.5)],
        Role::Explorer => &[(Revolver, 1.0), (Pistol, 0.8), (Rifle, 0.5), (Bow, 0.5), (Hatchet, 0.7), (Crossbow, 0.3), (Shotgun, 0.4), (Sword, 0.3), (Scatter, 0.2)],
        Role::Raider => &[(Smg, 1.0), (Shotgun, 1.1), (Pistol, 1.0), (Mace, 0.8), (Hatchet, 0.8), (Cleaver, 0.5), (Spear, 0.6), (Board, 0.3), (Carbine, 0.5), (Rotary, 0.10), (Flamer, 0.2), (Thumper, 0.15), (Whip, 0.3), (Stick, 0.4)],
        Role::Gladiator => &[(Sword, 1.0), (Spear, 0.9), (Mace, 0.8), (Great, 0.8), (Curved, 0.7), (Whip, 0.6), (Hatchet, 0.4)],
        // ---- and those who are not armed by trade, now and then
        Role::Farmer => &[(Shotgun, 1.0), (Scatter, 0.8), (Bill, 1.0), (Hatchet, 0.6)],
        Role::Herder => &[(Stick, 1.2), (Whip, 0.8), (Cudgel, 0.8), (Bow, 0.3)],
        Role::Barkeep => &[(Cudgel, 1.0), (Scatter, 0.4), (Shotgun, 0.5), (Board, 0.2)],
        Role::Sailor | Role::Fisher => &[(Knife, 1.0), (Hatchet, 0.4), (Whip, 0.2), (Pistol, 0.2)],
        Role::Woodcutter | Role::Builder => &[(Hatchet, 1.0)],
        Role::Miner | Role::Mason => &[(Sledge, 1.0)],
        Role::Trader | Role::Courier | Role::Banker | Role::Dealer | Role::Mayor | Role::Ruler | Role::Judge | Role::Jeweller => &[(Pistol, 1.0), (Revolver, 0.8), (Knife, 0.3), (Smg, 0.05), (Sword, 0.2)],
        Role::Wanderer | Role::Beggar => &[(Knife, 1.0), (Cudgel, 0.8), (Board, 0.4), (Pistol, 0.2), (Hatchet, 0.3), (Whip, 0.05)],
        Role::Scientist => &[(Baton, 1.0), (Arc, 0.05), (Ray, 0.05)],
        _ => &[(Knife, 1.0), (Pistol, 0.4), (Cudgel, 0.4)],
    }
}
/// The chance that somebody who is not armed by trade has anything at all.
fn chance(p: &Person) -> f32 {
    let base: f32 = match p.role {
        // (nobody walks behind cattle with nothing in their hand)
        Role::Herder => 0.62,
        Role::Farmer | Role::Barkeep | Role::Trader | Role::Dealer => 0.14,
        Role::Wanderer | Role::Sailor | Role::Miner | Role::Woodcutter => 0.16,
        Role::Courier | Role::Fisher | Role::Builder | Role::Mason => 0.08,
        Role::Banker | Role::Mayor | Role::Ruler | Role::Judge | Role::Jeweller => 0.10,
        Role::Beggar | Role::Scientist => 0.05,
        Role::Child | Role::Stock | Role::Priest | Role::Monk | Role::Nurse | Role::Medic | Role::Teacher => 0.0,
        _ => 0.02,
    };
    let own = match p.culture { SALT | DEEP => 1.4, METRO | KURO => 1.15, YUKI | CROWN => 0.8, HEARTH | OSSU => 0.9, _ => 1.0 };
    (base * own * if p.has_tag("anxious") { 1.4 } else { 1.0 } * if p.has_tag("gentle") { 0.5 } else { 1.0 }).min(base.max(0.4))
}

/// The one everybody starts out with, if the smiths have got round to telling its story.
pub fn shock_stick() -> Piece {
    let mut d = Dice::new(0x5C0C);
    match bloom_arms::story::STORIES.iter().position(|s| s.name == "Shock Stick") {
        Some(k) => Piece::storied(k, &mut d),
        None => Piece::forge(Maker::Cinderlock, Class::Stick, 2, &mut d),
    }
}

/// How good a weapon comes somebody's way. (Never one of those that are told stories about: there is one of each
/// in the world, and `armoury.rs` knows where.)
pub fn grade(wealth: u8, up: f32, d: &mut Dice) -> u8 {
    let x = d.f() + (wealth as f32 - 1.0) * 0.045 + up;
    if x < 0.12 { 0 } else if x < 0.68 { 1 } else if x < 0.90 { 2 } else if x < 0.982 { 3 } else { 4 }
}
/// Which maker, for somebody of these people. `rough` for those who take what they can get.
pub fn maker(culture: u8, class: Class, rough: f32, d: &mut Dice) -> Option<Maker> {
    let mut v: Vec<(Maker, f32)> = vec![];
    let mut add = |of: &[(Maker, f32)], k: f32| for (m, w) in of {
        let makes = m.makes().iter().find(|q| q.0 == class).map_or(0.0, |q| q.1);
        if makes * w * k > 0.0 {
            v.push((*m, makes * w * k));
        }
    };
    add(Maker::of_people(culture), 1.0 - rough);
    if culture != BEFORE {
        add(Maker::of_people(10), rough.max(0.02));
    }
    if v.is_empty() {
        return None;
    }
    let w: Vec<f32> = v.iter().map(|q| q.1).collect();
    Some(v[d.weighted(&w)].0)
}

/// The same, for things that everybody has and only few are known for: a kitchen's cleaver, a surgeon's knife.
/// Then it is the village smith's, or whoever's it is that makes most of them.
pub fn by_whom(culture: u8, class: Class, d: &mut Dice) -> Maker {
    let own: Vec<(Maker, f32)> = Maker::of_people(culture).iter().map(|(m, w)| (*m, w * m.makes().iter().find(|q| q.0 == class).map_or(0.0, |q| q.1))).filter(|q| q.1 > 0.0).collect();
    if !own.is_empty() {
        return own[d.weighted(&own.iter().map(|q| q.1).collect::<Vec<_>>())].0;
    }
    if Maker::Hob.can_make(class) { Maker::Hob } else { Piece::plain(class).maker }
}
/// What somebody works with that is a blade all the same.
pub fn tool(p: &Person, class: Class) -> Stack {
    let mut d = Dice::new(hash(p.genome.dev, &[0x7001, class as i64]));
    let (by, good) = (by_whom(p.culture, class, &mut d), grade(p.class(), 0.04, &mut d).clamp(1, 3));
    let mut q = Piece::forge(by, class, good, &mut d);
    q.worn = d.range(8.0, 40.0) as u8;
    Stack::armed(q)
}

/// One of a kind out of this list, by somebody these people buy from.
fn one_of(kinds: &[(Class, f32)], culture: u8, rough: f32, good: u8, d: &mut Dice) -> Option<Piece> {
    // (what nobody round here makes, nobody round here carries)
    let w: Vec<f32> = kinds.iter().map(|(c, k)| {
        let have: f32 = Maker::of_people(culture).iter().map(|(m, w)| w * m.makes().iter().find(|q| q.0 == *c).map_or(0.0, |q| q.1)).sum::<f32>() * (1.0 - rough) + rough * Maker::of_people(10).iter().map(|(m, w)| w * m.makes().iter().find(|q| q.0 == *c).map_or(0.0, |q| q.1)).sum::<f32>();
        k * have.min(1.0)
    }).collect();
    if w.iter().sum::<f32>() <= 0.0 {
        return None;
    }
    let c = kinds[d.weighted(&w)].0;
    Some(Piece::forge(maker(culture, c, rough, d)?, c, good, d))
}

/// What somebody carries when nobody has given or taken anything: with everything it is fed with. The same every
/// time it is asked, and nobody's dice are touched. Under eighteen it is always nothing.
pub fn kit(p: &Person, clock: &Clock) -> Vec<Stack> {
    let mut out = vec![];
    if !p.adult(clock) || p.role == Role::Stock {
        return out;
    }
    let mut d = Dice::new(hash(p.genome.dev, &[0x4152_4D53, p.role as i64]));
    let armed = p.role.armed();
    if !armed && d.f() >= chance(p) {
        return out;
    }
    let up = match p.role { Role::Captain | Role::Ruler => 0.16, Role::Soldier | Role::Mayor | Role::Banker => 0.05, Role::Wanderer | Role::Beggar => -0.12, _ => 0.0 };
    let rough = match p.role { Role::Raider => 0.85, Role::Wanderer | Role::Beggar => 0.55, Role::Explorer | Role::Courier | Role::Sailor => 0.10, _ => 0.02 };
    let good = grade(p.class(), up, &mut d);
    let (whose, rough) = if p.elder { (BEFORE, 0.0) } else { (p.culture, rough) };
    if let Some(q) = one_of(calling(p.role), whose, rough, good, &mut d) {
        load_up(&mut out, q, armed, &mut d);
    }
    // something for when it comes to that
    let second: &[(Class, f32)] = match p.role {
        Role::Guard | Role::Captain if d.chance(0.35) => &[(Class::Baton, 1.0), (Class::Cudgel, 0.7), (Class::Knife, 0.3), (Class::Stick, 0.2)],
        Role::Soldier | Role::Hunter | Role::Raider if d.chance(0.45) => &[(Class::Knife, 1.0), (Class::Hatchet, 0.3), (Class::Pistol, 0.4)],
        _ => &[],
    };
    if !second.is_empty() {
        let good = good.min(2);
        if let Some(q) = one_of(second, whose, rough, good, &mut d) {
            if out.iter().all(|s| s.piece.is_none_or(|o| o.class != q.class)) {
                load_up(&mut out, q, false, &mut d);
            }
        }
    }
    out
}
/// The weapon, not new, and what goes into it.
fn load_up(out: &mut Vec<Stack>, mut q: Piece, plenty: bool, d: &mut Dice) {
    q.worn = (d.range(4.0, 46.0) * if q.grade == 0 { 1.5 } else { 1.0 }) as u8;
    let s = Stack::armed(q);
    let f = q.facts();
    out.push(s);
    let id = feed(q.class);
    if id != 0 {
        let per = super::wield::worth(q.class, f.load);
        let n = if per > 1 { if plenty { d.int(2, 4) } else { d.int(0, 1) } } else { (f.load as i32 * if plenty { d.int(2, 4) } else { d.int(0, 2) }).min(120) };
        if n > 0 {
            out.push(Stack::new(id, n as u16));
        }
    }
}

/// Give somebody what goes with their calling, if they have nothing of the kind yet. True if they got anything.
pub fn equip(p: &mut Person, clock: &Clock) -> bool {
    if p.bag.iter().any(|s| s.arms().is_some_and(|q| !q.class.is_tool())) {
        return false;
    }
    let v = kit(p, clock);
    if matches!(p.role, Role::Guard | Role::Soldier) {
        // (out of the town's armoury, and not for good)
        p.lore.lent = v.iter().find_map(|s| s.piece).map(|q| (q.class, q.seed));
    }
    let any = !v.is_empty();
    for s in v {
        p.bag.add(s);
    }
    any
}

/// Everything a dealer in weapons deals in.
pub const RACK: &[(Class, f32)] = &[
    (Class::Pistol, 1.0), (Class::Revolver, 1.0), (Class::Smg, 0.35), (Class::Carbine, 0.45), (Class::Rifle, 0.9), (Class::Long, 0.25), (Class::Shotgun, 0.9), (Class::Scatter, 0.5), (Class::Rotary, 0.03), (Class::Thumper, 0.06),
    (Class::Arc, 0.10), (Class::Flamer, 0.05), (Class::Ray, 0.02), (Class::Bow, 0.8), (Class::Crossbow, 0.7), (Class::Knife, 0.9), (Class::Sword, 0.8), (Class::Curved, 0.7), (Class::Great, 0.35), (Class::Hatchet, 0.5),
    (Class::Mace, 0.5), (Class::Spear, 0.6), (Class::Bill, 0.3), (Class::Whip, 0.25), (Class::Baton, 0.4), (Class::Stick, 0.35), (Class::Sledge, 0.2),
];
/// What stands in the rack of a shop: the `k`th weapon it ever had in.
pub fn in_stock(seed: u64, town: u16, lot: u16, k: u32, culture: u8, wealth: u8, second_hand: bool) -> Piece {
    let mut d = Dice::new(hash(seed, &[town as i64, lot as i64, k as i64, 0x4152_4D53]));
    off_the_rack(RACK, culture, wealth, second_hand, if second_hand { 0.5 } else { 0.03 }, &mut d)
}
/// The same for whoever deals in less. `rough` is how much of it nobody would put their name to.
pub fn off_the_rack(kinds: &[(Class, f32)], culture: u8, wealth: u8, second_hand: bool, rough: f32, d: &mut Dice) -> Piece {
    let good = grade(wealth, if second_hand { -0.08 } else { 0.05 }, d);
    let mut p = one_of(kinds, culture, rough, good, d).unwrap_or_else(|| Piece::plain(kinds.first().map_or(Class::Knife, |k| k.0)));
    p.worn = if second_hand { d.range(25.0, 70.0) as u8 } else { d.range(0.0, 6.0) as u8 };
    p
}

/// Is it the same weapon, however much has happened to it meanwhile?
pub fn same(a: &Piece, b: &Piece) -> bool {
    Piece { worn: 0, tally: 0, ..*a } == Piece { worn: 0, tally: 0, ..*b }
}
/// What one would fetch, near enough, for whoever has no time to look at it closely.
pub fn rough_worth(p: &Piece) -> f32 {
    let dear = [0.35, 0.85, 1.4, 2.6, 5.5, 12.0][p.grade.min(5) as usize];
    p.class.base().value * dear * p.maker.mods().value * (1.0 - 0.0055 * p.worn.min(100) as f32)
}

/// How much somebody would like to have a weapon that is lying there, or hanging there, for nothing: 0 leave it
/// .. 1 already in their hands.
pub fn worth_taking(p: &mut Person, s: &Stack, clock: &Clock, danger: f32) -> f32 {
    if !p.adult(clock) {
        return 0.0;
    }
    let (Some(w), Some(a)) = (s.facts(), s.arm()) else { return 0.0 };
    let now = clock.t;
    let liking = p.fancy(&w, now);
    let t = p.pheno().temper;
    let need = {
        // better than what they have?
        let mine = best_slot(p, 8.0, false).and_then(|i| p.bag.slots[i].as_ref()).and_then(|s| Some(p.trusts(&s.arm()?, &*s.facts()?, 8.0, false))).unwrap_or(9.0);
        let this = p.trusts(&a, &w, 8.0, false);
        ((this / mine.max(1.0)).ln() * 0.35).clamp(-0.3, 0.7) * if p.role.armed() { 1.0 } else { 0.35 + danger }
    };
    let greed = (w.value / (p.coins + 40.0)).min(1.5) * (0.22 + 0.25 * p.has_tag("greedy") as u8 as f32 + 0.15 * p.has_tag("sly") as u8 as f32 - 0.18 * p.has_tag("honest") as u8 as f32);
    // off a body, at that
    let qualms = 0.30 + 0.20 * lean(t.agree) + 0.15 * p.has_tag("squeamish") as u8 as f32 - 0.15 * lean(t.aggro) - if p.role.armed() { 0.2 } else { 0.0 };
    (liking * 0.75 + need + greed - qualms * if s.owner != 0 { 1.0 } else { 0.4 }).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::folk;
    use crate::rng::Rng;

    fn someone(culture: u8, role: Role, seed: u64) -> (Person, Clock) {
        let mut r = Rng::new(seed);
        let g = folk::founder(culture, seed % 2 == 0, 5, &mut r);
        let clock = Clock { t: 1.0e7, ..Clock::new(0, 4) };
        let mut p = folk::newborn(g, culture, "Test", clock.t - 30.0 * 48.0 * DAY, 0, &mut r);
        p.role = role;
        (p, clock)
    }

    /// Whoever grew up with it can work it, and a farmer's daughter cannot work what fell with a star.
    #[test]
    fn knowing_depends_on_where_one_comes_from() {
        let (girl, _) = someone(HEARTH, Role::Farmer, 7);
        let (guard, _) = someone(METRO, Role::Soldier, 8);
        let (clerk, _) = someone(METRO, Role::Clerk, 9);
        let of = |m, c| Piece::of_number(c, m, 2, 11).facts();
        let (ray, gun, fowler, knife) = (of(Maker::Visitor, Class::Ray), of(Maker::Union, Class::Carbine), of(Maker::Hob, Class::Scatter), of(Maker::Hob, Class::Knife));
        assert!(girl.know(&ray) < 0.05 && !girl.sees_weapon(&ray), "{}", girl.know(&ray));
        assert!(girl.know(&gun) < 0.55, "{}", girl.know(&gun));
        assert!(girl.know(&fowler) > 0.7 && girl.know(&knife) > 0.9);
        assert!(guard.know(&gun) > 0.95 && guard.know(&ray) < 0.6);
        assert!(clerk.know(&ray) < 0.3);
        // and it can be learnt
        let mut girl = girl;
        for _ in 0..30 {
            girl.lore.learn(&ray.piece, 0.12);
        }
        assert!(girl.know(&ray) > 0.5, "{}", girl.know(&ray));
        assert!(girl.sees_weapon(&ray));
    }

    /// What was done to somebody comes back when they see such a thing, fades slowly, and is worse the second time.
    #[test]
    fn a_shock_is_not_forgotten() {
        let (mut p, clock) = someone(HEARTH, Role::Baker, 3);
        let stick = Piece::plain(Class::Stick);
        let f = stick.facts();
        assert_eq!(p.flinches(&f, clock.t), 0.0);
        let one = p.brand(How::Shock, Some(&stick), Part::ForeArmL, 1, 0.4, clock.t);
        assert!(one > 0.15 && p.flinches(&f, clock.t) > 0.15);
        let two = p.brand(How::Shock, Some(&stick), Part::Chest, 1, 0.4, clock.t + 10.0);
        assert!(two > one * 1.4 && p.lore.dread.len() == 1 && p.lore.dread[0].times == 2);
        let year = p.flinches(&f, clock.t + 200.0 * DAY);
        assert!(year > 0.05 && year < two * 0.7, "{year} of {two}");
        // and it is the current they fear, whatever it comes out of
        assert!(p.flinches(&Piece::plain(Class::Baton).facts(), clock.t + 20.0) > 0.0);
        assert_eq!(p.flinches(&Piece::plain(Class::Bow).facts(), clock.t + 20.0), 0.0);
        assert!(p.fancy(&f, clock.t + 20.0) < 0.0);
    }

    /// Soldiers have something, most people nothing, children never.
    #[test]
    fn not_everybody_is_armed() {
        let mut n = [0; 3];
        for s in 0..300u64 {
            let (p, c) = someone((s % 9) as u8, Role::Soldier, 1000 + s);
            let k = kit(&p, &c);
            n[0] += k.iter().any(|q| q.piece.is_some()) as i32;
            assert_eq!(k, kit(&p, &c), "it is the same one every time");
            let (p, c) = someone((s % 9) as u8, Role::Baker, 5000 + s);
            n[1] += !kit(&p, &c).is_empty() as i32;
            let (mut p, c) = someone((s % 9) as u8, Role::Soldier, 9000 + s);
            p.born = c.t - 14.0 * 48.0 * DAY;
            n[2] += !kit(&p, &c).is_empty() as i32;
        }
        assert!(n[0] > 285 && n[1] < 25 && n[2] == 0, "{n:?}");
    }

    /// A people carries mostly what is made at home.
    #[test]
    fn each_people_has_its_own() {
        for c in 0..9u8 {
            let mut own = 0;
            let mut all = 0;
            for s in 0..120u64 {
                let (p, k) = someone(c, Role::Soldier, 70 + s * 13);
                for q in kit(&p, &k).iter().filter_map(|s| s.piece) {
                    all += 1;
                    own += Maker::of_people(c).iter().any(|m| m.0 == q.maker && m.1 >= 0.5) as i32;
                }
            }
            assert!(own * 10 > all * 6, "people {c}: {own} of {all}");
        }
    }

    /// Eight revolvers of one maker, all as good as each other, laid out on a cloth. People take the one that goes with
    /// their coat rather than another, and the vain more so; and nobody takes one like the one they were shot with.
    #[test]
    fn looks_count() {
        let (mut gain, mut n) = ([0.0f32; 2], 0);
        for seed in 0..220u64 {
            let (mut p, clock) = someone(METRO, Role::Clerk, seed + 40);
            folk::clothe(&mut p, METRO, &clock, 0.6, &mut Rng::new(seed));
            let cloth: Vec<Piece> = (0..8).map(|k| Piece::of_number(Class::Revolver, Maker::Cinderlock, 2, seed * 8 + k)).collect();
            let all = cloth.iter().map(|q| becomes(&p.wear, q)).sum::<f32>() / 8.0;
            let most = cloth.iter().map(|q| becomes(&p.wear, q)).fold(-9.0f32, f32::max) - all;
            if most < 0.02 {
                continue;
            }
            for (k, vain) in [(0usize, false), (1, true)] {
                p.tags = if vain { vec!["vain".into()] } else { vec!["practical".into()] };
                let best = cloth.iter().copied().max_by(|a, b| p.fancy(&a.facts(), clock.t).total_cmp(&p.fancy(&b.facts(), clock.t))).expect("eight");
                gain[k] += (becomes(&p.wear, &best) - all) / most;
            }
            // and then one of them is used on somebody
            let one = cloth[(seed % 8) as usize];
            let before = p.fancy(&one.facts(), clock.t);
            p.brand(How::Heavy, Some(&one), Part::ThighL, 77, 0.8, clock.t);
            assert!(p.fancy(&one.facts(), clock.t) < before - 0.1, "seed {seed}: {before}");
            n += 1;
        }
        let gain = gain.map(|g| g / n as f32);
        // (0: they do not look at all. 1: it is all they look at)
        assert!(gain[0] > 0.08 && gain[1] > gain[0] * 1.4 && gain[1] < 0.95, "{gain:?} of {n}");
    }

    /// What people make of what their own people make, and of what strangers do. For whoever changes a number in `fancy`:
    /// `cargo test -p bloom_core life::arms::tests::tastes -- --ignored --nocapture`
    #[test]
    #[ignore = "a table to look at, not a test"]
    fn tastes() {
        for c in 0..9u8 {
            let own = Maker::of_people(c)[0].0;
            let far = Maker::of_people((c + 4) % 9)[0].0;
            let mut line = format!("{own:?} and {far:?}:");
            for m in [own, far] {
                let (mut go, mut like, mut yes) = (vec![], vec![], 0);
                for seed in 0..80u64 {
                    let (mut p, clock) = someone(c, Role::Clerk, seed + 7);
                    let mut r = Rng::new(seed);
                    folk::clothe(&mut p, c, &clock, 0.5, &mut r);
                    p.tags = folk::persona(&p.pheno().temper, &mut r);
                    for k in 0..6 {
                        let kinds = m.makes();
                        let q = Piece::of_number(kinds[(seed as usize + k) % kinds.len()].0, m, (k % 4) as u8, seed * 6 + k as u64);
                        go.push(becomes(&p.wear, &q));
                        like.push(p.fancy(&q.facts(), clock.t));
                        yes += (like[like.len() - 1] > 0.45) as u32;
                    }
                }
                let of = |v: &[f32]| { let m = v.iter().sum::<f32>() / v.len() as f32; (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()) };
                let (a, b) = (of(&go), of(&like));
                line += &format!("  goes {:+.2} ±{:.2}, liked {:+.2} ±{:.2}, a third {}%;", a.0, a.1, b.0, b.1, yes * 100 / like.len() as u32);
            }
            println!("{line}");
        }
    }
}
