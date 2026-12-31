//! Flesh: wounds, blood, pain, sickness and mending.
//!
//! Nothing here is a hit-point bar. Wounds sit in places; each bleeds, hurts and may
//! fester. Blood carries oxygen; when there is too little of either the mind goes, and
//! then the rest.

use super::item::{How, Med as Dose};
use crate::body::build::{Mark, MarkKind};
use crate::body::skeleton::B;
use crate::genome::{BloodType, Med as Constitution};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Part { Head, EyeR, EyeL, Neck, Chest, Belly, Hips, UpArmR, ForeArmR, HandR, UpArmL, ForeArmL, HandL, ThighR, ShinR, FootR, ThighL, ShinL, FootL }
pub const PARTS: usize = 19;

impl Part {
    pub const ALL: [Part; PARTS] = [
        Part::Head, Part::EyeR, Part::EyeL, Part::Neck, Part::Chest, Part::Belly, Part::Hips, Part::UpArmR, Part::ForeArmR, Part::HandR, Part::UpArmL,
        Part::ForeArmL, Part::HandL, Part::ThighR, Part::ShinR, Part::FootR, Part::ThighL, Part::ShinL, Part::FootL,
    ];
    pub fn name(self) -> &'static str {
        [
            "head", "right eye", "left eye", "neck", "chest", "belly", "hips", "right upper arm", "right forearm", "right hand", "left upper arm", "left forearm",
            "left hand", "right thigh", "right shin", "right foot", "left thigh", "left shin", "left foot",
        ][self as usize]
    }
    /// How much a wound here matters: bleeding, pain, share of the body it can ruin.
    fn weight(self) -> (f32, f32, f32) {
        match self {
            Part::Head => (0.9, 1.1, 1.0),
            Part::EyeR | Part::EyeL => (0.25, 1.6, 0.0),
            Part::Neck => (2.4, 1.0, 1.0),
            Part::Chest => (1.5, 0.9, 0.9),
            Part::Belly => (1.2, 1.1, 0.7),
            Part::Hips => (1.0, 0.9, 0.5),
            Part::ThighR | Part::ThighL => (1.3, 0.8, 0.2),
            Part::UpArmR | Part::UpArmL => (0.8, 0.7, 0.1),
            _ => (0.5, 0.8, 0.0),
        }
    }
    pub fn bone(self) -> B {
        match self {
            Part::Head | Part::EyeR | Part::EyeL => B::Head,
            Part::Neck => B::Neck,
            Part::Chest => B::Chest,
            Part::Belly => B::Spine,
            Part::Hips => B::Pelvis,
            Part::UpArmR => B::UArmR,
            Part::ForeArmR => B::FArmR,
            Part::HandR => B::HandR,
            Part::UpArmL => B::UArmL,
            Part::ForeArmL => B::FArmL,
            Part::HandL => B::HandL,
            Part::ThighR => B::ThighR,
            Part::ShinR => B::ShinR,
            Part::FootR => B::FootR,
            Part::ThighL => B::ThighL,
            Part::ShinL => B::ShinL,
            Part::FootL => B::FootL,
        }
    }
    pub fn is_limb(self) -> bool {
        self as u8 >= Part::UpArmR as u8
    }
    /// 0 head, 1 torso, 2 left arm, 3 right arm, 4 left leg, 5 right leg
    pub fn region(self) -> usize {
        match self {
            Part::Head | Part::EyeR | Part::EyeL | Part::Neck => 0,
            Part::Chest | Part::Belly | Part::Hips => 1,
            Part::UpArmL | Part::ForeArmL | Part::HandL => 2,
            Part::UpArmR | Part::ForeArmR | Part::HandR => 3,
            Part::ThighL | Part::ShinL | Part::FootL => 4,
            _ => 5,
        }
    }
    /// Struck at `h` (0 soles .. 1 crown) and `side` (-1 their left .. 1 their right).
    pub fn at(h: f32, side: f32, front: bool, r: &mut Rng) -> Part {
        let right = if side.abs() < 0.12 { r.chance(0.5) } else { side > 0.0 };
        let arm = side.abs() > 0.62;
        let pick = |a: Part, b: Part| if right { a } else { b };
        if h > 0.86 {
            if front && h > 0.90 && h < 0.955 && side.abs() > 0.10 && side.abs() < 0.55 { pick(Part::EyeR, Part::EyeL) } else { Part::Head }
        } else if h > 0.80 {
            Part::Neck
        } else if h > 0.62 {
            if arm { pick(Part::UpArmR, Part::UpArmL) } else { Part::Chest }
        } else if h > 0.52 {
            if arm { pick(Part::ForeArmR, Part::ForeArmL) } else { Part::Belly }
        } else if h > 0.44 {
            if arm { pick(Part::HandR, Part::HandL) } else { Part::Hips }
        } else if h > 0.25 {
            pick(Part::ThighR, Part::ThighL)
        } else if h > 0.07 {
            pick(Part::ShinR, Part::ShinL)
        } else {
            pick(Part::FootR, Part::FootL)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hurt { Bullet, Cut, Stab, Bruise, Burn, Bite, Shock, Break, Graft, Welt, Prongs, Scorch, Pellets, Exit, Frost, Acid }

impl Hurt {
    fn mark(self) -> MarkKind {
        match self {
            Hurt::Bullet | Hurt::Stab => MarkKind::Bullet,
            Hurt::Cut => MarkKind::Slash,
            Hurt::Bruise | Hurt::Break => MarkKind::Bruise,
            Hurt::Burn => MarkKind::Burn,
            Hurt::Bite => MarkKind::Bite,
            Hurt::Shock => MarkKind::Shock,
            Hurt::Graft => MarkKind::Graft,
            Hurt::Welt => MarkKind::Welt,
            Hurt::Prongs => MarkKind::Prongs,
            Hurt::Scorch => MarkKind::Scorch,
            Hurt::Pellets => MarkKind::Pellets,
            Hurt::Exit => MarkKind::Exit,
            Hurt::Frost => MarkKind::Frost,
            Hurt::Acid => MarkKind::Acid,
        }
    }
    /// Is the skin broken?
    pub fn open(self) -> bool {
        !matches!(self, Hurt::Bruise | Hurt::Break | Hurt::Shock | Hurt::Prongs | Hurt::Welt | Hurt::Frost)
    }
    /// Is it one of those that a salve is for?
    pub fn burnt(self) -> bool {
        matches!(self, Hurt::Burn | Hurt::Scorch | Hurt::Prongs | Hurt::Shock | Hurt::Acid | Hurt::Frost)
    }
    pub fn name(self) -> &'static str {
        [
            "gunshot wound", "cut", "stab wound", "bruise", "burn", "bite", "electrical burn", "fracture", "graft", "welt", "twin electrical burn", "seared hole", "shot wound", "exit wound", "frostbite", "acid burn",
        ][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wound {
    pub part: Part,
    pub kind: Hurt,
    /// 0 scratch .. 1 mortal
    pub depth: f32,
    /// share of all blood lost per minute while open
    pub bleed: f32,
    /// 0 clean .. 1 septic
    pub fester: f32,
    pub bound: bool,
    pub sewn: bool,
    pub clean: bool,
    pub set: bool,
    pub cinched: bool,
    /// hours since it happened
    pub age: f32,
    /// where on the part it sits: how far round it from the middle of the front, by way of their own right (a quarter is
    /// the right side of it, a half the back), and how far down it
    pub u: f32,
    pub v: f32,
    pub seed: u32,
    /// how deep it was on the day: what is left when it has closed is as big as that
    #[serde(default)]
    pub worst: f32,
}

/// Everything about a body that changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body {
    /// 1 full
    pub blood: f32,
    pub wounds: Vec<Wound>,
    /// one bit per part that is gone
    pub lost: u32,
    /// replaced by something that is not flesh
    pub grafted: u32,
    pub pain: f32,
    /// tremor from current, fades in seconds
    pub shock: f32,
    /// 1 alert .. 0 gone
    pub wits: f32,
    pub air: f32,
    /// core temperature, degrees C
    pub heat: f32,
    pub wind: f32,
    pub drunk: f32,
    pub toxin: f32,
    pub numb: f32,
    pub awake: f32,
    pub drowsy: f32,
    pub ill: f32,
    pub illness: String,
    pub nausea: f32,
    pub scars: Vec<Mark>,
    /// each limb that will not do as it is told: left arm, right arm, left leg, right leg.
    /// 0 fine .. 1 hanging there; it comes back within the minute
    #[serde(default)]
    pub limp: [f32; 4],
    /// on fire
    #[serde(default)]
    pub alight: f32,
    /// something on them that goes on eating
    #[serde(default)]
    pub acid: f32,
    /// frozen stiff
    #[serde(default)]
    pub chill: f32,
    /// ears ringing, and everything far away
    #[serde(default)]
    pub ring: f32,
    /// what goes on inside somebody who was put together and not born (`spark`). Nobody else has any of it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wires: Option<Box<super::spark::Wires>>,
}
impl Default for Body {
    fn default() -> Self {
        Body {
            blood: 1.0, wounds: vec![], lost: 0, grafted: 0, pain: 0.0, shock: 0.0, wits: 1.0, air: 1.0, heat: 36.8, wind: 1.0, drunk: 0.0, toxin: 0.0, numb: 0.0,
            awake: 0.0, drowsy: 0.0, ill: 0.0, illness: String::new(), nausea: 0.0, scars: vec![], limp: [0.0; 4], alight: 0.0, acid: 0.0, chill: 0.0, ring: 0.0, wires: None,
        }
    }
}

/// What a blow did, so that everyone can react to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    pub depth: f32,
    pub broke: bool,
    pub severed: bool,
    pub blinded: bool,
    pub downed: bool,
    pub killed: bool,
    /// the breath knocked out of them
    pub winded: bool,
    /// which limb has given out, as in `Body::limp`
    pub numbed: Option<usize>,
}

/// A blow on its way in.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub part: Part,
    pub how: How,
    pub power: f32,
    /// 0 bare .. 1 plate over that part
    pub cover: f32,
    /// where on the part: round it from the middle of the front, and down it, 0 .. 1 each
    pub place: Option<[f32; 2]>,
    /// from the hand of somebody within reach, and not from across the street
    pub touch: bool,
}

/// How each kind of harm goes about it.
struct Way {
    /// share of it that iron plate would stop
    stop: f32,
    hurt: Hurt,
    /// share of all blood a minute, for a wound of depth 1
    flow: f32,
    /// how readily bones go
    bone: f32,
    /// what it is worth to the head, the throat, the heart and the bowels
    vital: [f32; 4],
    /// how dead it leaves an arm or a leg
    numb: f32,
}
fn way(how: How) -> Way {
    let w = |stop, hurt, flow, bone, vital, numb| Way { stop, hurt, flow, bone, vital, numb };
    match how {
        How::Blunt => w(0.45, Hurt::Bruise, 0.008, 1.0, [0.8, 0.5, 0.0, 0.0], 0.35),
        How::Edge => w(0.92, Hurt::Cut, 0.11, 0.0, [0.8, 0.8, 0.2, 0.2], 0.45),
        How::Point => w(0.70, Hurt::Stab, 0.13, 0.0, [0.9, 0.85, 0.50, 0.25], 0.45),
        How::Shock => w(0.30, Hurt::Shock, 0.0, 0.0, [0.3, 0.3, 0.12, 0.0], 2.6),
        How::Gun => w(0.52, Hurt::Bullet, 0.16, 0.8, [1.8, 1.2, 0.62, 0.25], 0.8),
        How::Bow => w(0.70, Hurt::Stab, 0.08, 0.2, [1.2, 1.1, 0.55, 0.2], 0.7),
        How::Heavy => w(0.34, Hurt::Bullet, 0.24, 1.3, [1.9, 1.5, 0.80, 0.42], 1.0),
        How::Shot => w(0.62, Hurt::Pellets, 0.10, 0.4, [1.3, 1.0, 0.4, 0.2], 0.7),
        How::Club => w(0.48, Hurt::Bruise, 0.012, 1.15, [0.85, 0.6, 0.0, 0.0], 0.85),
        How::Crush => w(0.30, Hurt::Bruise, 0.05, 1.7, [1.15, 0.9, 0.25, 0.1], 1.1),
        How::Whip => w(0.80, Hurt::Welt, 0.03, 0.0, [0.3, 0.4, 0.0, 0.0], 0.5),
        How::Fire => w(0.40, Hurt::Burn, 0.0, 0.0, [0.5, 0.5, 0.2, 0.0], 0.3),
        How::Cold => w(0.35, Hurt::Frost, 0.0, 0.1, [0.5, 0.5, 0.3, 0.0], 1.3),
        How::Acid => w(0.25, Hurt::Acid, 0.012, 0.0, [0.6, 0.6, 0.1, 0.0], 0.5),
        How::Plasma => w(0.35, Hurt::Scorch, 0.02, 0.2, [1.7, 1.4, 0.7, 0.4], 0.9),
        How::Beam => w(0.30, Hurt::Scorch, 0.0, 0.0, [1.3, 1.1, 0.5, 0.3], 0.6),
        How::Sonic => w(0.05, Hurt::Bruise, 0.0, 0.1, [0.7, 0.2, 0.1, 0.1], 0.4),
        How::Force => w(0.15, Hurt::Bruise, 0.0, 0.7, [0.6, 0.6, 0.1, 0.0], 0.6),
        How::Toxin => w(0.75, Hurt::Stab, 0.015, 0.0, [0.3, 0.4, 0.1, 0.0], 0.9),
        How::Blast => w(0.40, Hurt::Pellets, 0.15, 1.1, [1.3, 1.1, 0.6, 0.4], 0.8),
    }
}

/// What somebody who does not bleed has to know of it (`iron`): the share of it iron plate would stop, how it tells on a
/// head, and how dead it leaves a limb.
pub(super) fn told(how: How) -> (f32, f32, f32) {
    let w = way(how);
    (w.stop, w.vital[0], w.numb)
}

impl Body {
    pub fn has(&self, p: Part) -> bool {
        self.lost >> p as u32 & 1 == 0 || self.grafted >> p as u32 & 1 == 1
    }

    /// Take a blow. `armour` is 0 bare .. 1 plate over that part.
    #[allow(clippy::too_many_arguments)]
    pub fn strike(&mut self, part: Part, how: How, power: f32, armour: f32, med: &Constitution, r: &mut Rng) -> Blow {
        self.take(&Hit { part, how, power, cover: armour, place: None, touch: how == How::Shock }, med, r)
    }

    /// The same, where one can say exactly what struck and where.
    pub fn take(&mut self, h: &Hit, med: &Constitution, r: &mut Rng) -> Blow {
        let mut b = Blow::default();
        let (part, how) = (h.part, h.how);
        let q = way(how);
        let force = (h.power * (1.0 - q.stop * h.cover.clamp(0.0, 1.0)) * r.range(0.75, 1.25) / 62.0).max(0.02);
        let depth = force.min(1.4);
        let (bw, _, _) = part.weight();
        let kind = match how { How::Shock if h.touch => Hurt::Prongs, _ => q.hurt };
        let place = h.place.unwrap_or_else(|| [r.f32(), r.f32()]);
        let sterile = matches!(how, How::Shock | How::Fire | How::Plasma | How::Beam | How::Sonic | How::Force | How::Cold);
        let mut w = Wound {
            part, kind, depth: depth.min(1.0), bleed: q.flow * depth * bw, fester: 0.0, bound: false, sewn: false, clean: sterile, set: false, cinched: false, age: 0.0,
            u: place[0], v: place[1], seed: r.next_u64() as u32, worst: depth.min(1.0),
        };
        // what it does besides breaking the skin
        let limb = part.region().checked_sub(2);
        match how {
            How::Shock => {
                // an arm or a leg keeps most of it to itself; through the trunk it has all of them
                let k = if limb.is_some() { 0.62 } else { 1.0 };
                self.shock = (self.shock + (0.35 + h.power * 0.022) * k * (1.0 - 0.3 * h.cover)).min(1.0);
                self.wind = (self.wind - 0.5 * k).max(0.0);
                b.winded = limb.is_none();
            }
            How::Fire => self.alight = (self.alight + depth * 1.6 * (1.0 - 0.4 * h.cover)).min(1.0),
            How::Cold => {
                self.chill = (self.chill + depth * 1.5).min(1.0);
                self.heat -= depth * 0.8;
            }
            How::Acid => self.acid = (self.acid + depth * 1.3).min(1.0),
            How::Toxin => self.toxin = (self.toxin + depth * 0.55).min(0.95),
            How::Sonic => {
                self.ring = (self.ring + 0.3 + depth).min(1.0);
                self.nausea = (self.nausea + depth * 0.4).min(1.0);
            }
            How::Blast => {
                self.ring = (self.ring + 0.5 + depth).min(1.0);
                self.wind = (self.wind - 0.4).max(0.0);
                b.winded = true;
            }
            How::Plasma => self.alight = (self.alight + depth * 0.35).min(1.0),
            How::Force | How::Club | How::Crush | How::Blunt if matches!(part, Part::Belly | Part::Chest) && depth > 0.22 => {
                self.wind = (self.wind - 0.25 - depth * 0.5).max(0.0);
                b.winded = true;
            }
            _ => {}
        }
        if let Some(i) = limb {
            let n = (q.numb * (depth + if how == How::Shock { 0.25 } else { 0.0 })).min(1.0);
            self.limp[i] = (self.limp[i] + n * (1.0 - 0.4 * h.cover)).min(1.0);
            b.numbed = (self.limp[i] > 0.55).then_some(i);
        }
        // bones go under heavy blows and high-velocity rounds
        if q.bone > 0.0 && r.chance((depth * 0.9 - 0.25) * q.bone / med.bone.max(0.4)) {
            b.broke = true;
            self.wounds.push(Wound { kind: Hurt::Break, depth: (depth * 0.8).clamp(0.2, 0.9), bleed: 0.0, clean: true, ..w.clone() });
        }
        if matches!(part, Part::EyeR | Part::EyeL) && depth > 0.16 && how != How::Sonic {
            b.blinded = true;
            w.depth = w.depth.max(0.45);
        }
        // a heavy edge takes the limb off
        if how == How::Edge && part.is_limb() && depth > 0.80 && r.chance(depth - 0.55) {
            b.severed = true;
            self.sever(part);
            w.bleed = 0.34 * bw;
            w.depth = 1.0;
        }
        // what was meant for something larger goes straight through, and takes more with it than it brought
        if how == How::Heavy && depth > 0.55 && !b.severed {
            self.wounds.push(Wound { kind: Hurt::Exit, depth: (depth * 0.9).min(1.0), bleed: w.bleed * 0.8, u: through(w.u), seed: w.seed ^ 0x5EED, ..w.clone() });
        }
        // light does not stop either; it is only smaller by then
        if how == How::Beam && depth > 0.45 {
            self.wounds.push(Wound { depth: depth * 0.4, worst: depth * 0.4, u: through(w.u), seed: w.seed ^ 0xBEA7, ..w.clone() });
        }
        b.depth = w.depth;
        // the head and heart do not forgive
        let vital = depth * match part { Part::Head | Part::EyeR | Part::EyeL => q.vital[0], Part::Neck => q.vital[1], Part::Chest => q.vital[2], Part::Belly => q.vital[3], _ => 0.0 };
        self.wounds.push(w);
        if vital > 0.95 {
            self.wits = 0.0;
            self.blood = self.blood.min(0.3);
            b.killed = true;
        } else if matches!(part, Part::Head) {
            self.wits = (self.wits - depth * if how == How::Whip { 0.3 } else { 0.75 }).max(0.02);
        }
        // and there is only so much that one body can take, wherever it lands
        let much = self.harmed();
        if much > 72.0 && !b.killed {
            let over = (much - 72.0) / 40.0;
            self.shock = (self.shock + 0.12 + over * 0.45).min(1.0);
            self.wits = (self.wits - over * 0.22).max(0.02);
            if !matches!(how, How::Shock | How::Whip | How::Sonic | How::Blunt) && (much > 150.0 || r.chance(over * 0.45 - 0.30)) {
                self.wits = 0.0;
                self.blood = self.blood.min(0.32);
                b.killed = true;
            }
        }
        self.feel(med);
        b.downed = self.wits < 0.18 || self.shock > 0.85;
        b
    }

    pub fn sever(&mut self, part: Part) {
        let chain: &[Part] = match part {
            Part::UpArmR => &[Part::UpArmR, Part::ForeArmR, Part::HandR],
            Part::ForeArmR => &[Part::ForeArmR, Part::HandR],
            Part::UpArmL => &[Part::UpArmL, Part::ForeArmL, Part::HandL],
            Part::ForeArmL => &[Part::ForeArmL, Part::HandL],
            Part::ThighR => &[Part::ThighR, Part::ShinR, Part::FootR],
            Part::ShinR => &[Part::ShinR, Part::FootR],
            Part::ThighL => &[Part::ThighL, Part::ShinL, Part::FootL],
            Part::ShinL => &[Part::ShinL, Part::FootL],
            Part::HandR | Part::HandL | Part::FootR | Part::FootL => std::slice::from_ref(match part {
                Part::HandR => &Part::HandR,
                Part::HandL => &Part::HandL,
                Part::FootR => &Part::FootR,
                _ => &Part::FootL,
            }),
            _ => return,
        };
        for p in chain {
            self.lost |= 1 << *p as u32;
            self.wounds.retain(|w| w.part != *p);
        }
    }

    /// What passes off by itself, or goes on until it does. (It is all over in a few seconds, and what it does meanwhile it
    /// does in a few seconds: a night is not one long moment of being on fire.)
    fn fade(&mut self, dt: f32, r: &mut Rng) {
        let mut left = dt;
        while left > 0.0 && (self.alight > 0.0 || self.acid > 0.0) {
            let h = left.min(0.25);
            left -= h;
            self.eaten(h, r);
        }
        for l in &mut self.limp {
            *l = (*l - dt * 0.055).max(0.0);
        }
        self.ring = (self.ring - dt * 0.05).max(0.0);
        self.chill = (self.chill - dt * 0.07).max(0.0);
    }
    /// A moment of fire, and of acid.
    fn eaten(&mut self, dt: f32, r: &mut Rng) {
        if self.alight > 0.0 {
            if r.chance(dt * 1.4 * self.alight) {
                let part = [Part::Chest, Part::Belly, Part::Hips, Part::UpArmL, Part::UpArmR, Part::ForeArmL, Part::ForeArmR, Part::ThighL, Part::ThighR, Part::Neck][r.below(10) as usize];
                self.burn(part, 0.05 + 0.10 * self.alight, r);
            }
            self.alight = (self.alight - dt * 0.09).max(0.0);
        }
        if self.acid > 0.0 {
            for w in self.wounds.iter_mut().filter(|w| w.kind == Hurt::Acid) {
                w.depth = (w.depth + dt * 0.035 * self.acid).min(1.0);
            }
            self.acid = (self.acid - dt * 0.10).max(0.0);
        }
    }
    pub fn burn(&mut self, part: Part, depth: f32, r: &mut Rng) {
        self.wounds.push(Wound { part, kind: Hurt::Burn, depth, bleed: 0.0, fester: 0.0, bound: false, sewn: false, clean: false, set: false, cinched: false, age: 0.0, u: r.f32(), v: r.f32(), seed: r.next_u64() as u32, worst: depth });
    }

    fn feel(&mut self, med: &Constitution) {
        let raw: f32 = self
            .wounds
            .iter()
            .map(|w| {
                let (_, p, _) = w.part.weight();
                let fresh = 0.45 + 0.55 * (-w.age / 9.0).exp();
                let k = match w.kind { Hurt::Break => if w.set { 0.5 } else { 1.3 }, Hurt::Burn | Hurt::Scorch | Hurt::Acid => 1.3, Hurt::Shock => 0.8, Hurt::Prongs | Hurt::Welt => 1.5, Hurt::Exit => 0.6, _ => 1.0 };
                w.depth * p * fresh * k * if w.bound { 0.75 } else { 1.0 } + w.fester * 0.3
            })
            .sum();
        self.pain = (raw * med.pain * (1.0 - 0.92 * self.numb) * (1.0 - 0.3 * self.drunk)).min(2.0);
    }

    /// `effort` 0 resting .. 1 sprinting; `ambient` is what the skin feels, degrees.
    /// Returns true if this is the moment of death.
    pub fn live(&mut self, dt: f32, effort: f32, ambient: f32, med: &Constitution, r: &mut Rng) -> bool {
        let min = dt / 60.0;
        let hr = min / 60.0;
        let mut loss = 0.0;
        for w in &mut self.wounds {
            let hold = match (w.cinched, w.sewn, w.bound) { (true, ..) => 0.02, (_, true, _) => 0.04, (_, _, true) => 0.22, _ => 1.0 };
            loss += w.bleed * hold * (1.0 + effort * 0.8);
            // clotting: minutes for a scratch, never for an artery
            w.bleed = (w.bleed - 0.010 * med.clot * min * if w.bound { 2.4 } else { 1.0 }).max(0.0);
        }
        self.knit(hr, med);
        self.blood = (self.blood - loss * min + 0.0009 * min).clamp(0.0, 1.0);
        self.feel(med);
        // drugs and drink wear off
        self.drunk = (self.drunk - 0.0042 * min * med.alcohol.max(0.2)).max(0.0);
        self.numb = (self.numb - 0.005 * min).max(0.0);
        self.awake = (self.awake - 0.005 * min).max(0.0);
        self.drowsy = (self.drowsy - 0.006 * min).max(0.0);
        self.toxin = (self.toxin - 0.0035 * min * med.toxin.max(0.2)).max(0.0);
        self.shock = (self.shock - dt * 0.22).max(0.0);
        self.fade(dt, r);
        // breath
        self.wind = if effort > 0.55 { (self.wind - dt * (effort - 0.45) * 0.17 / med.lung.max(0.3)).max(0.0) } else { (self.wind + dt * 0.11 * med.heart * (1.0 - effort)).min(1.0) };
        // warmth
        let want = 36.8 + ((ambient - 17.0) * 0.07).clamp(-9.0, 5.0) + self.ill * 2.4;
        self.heat += (want - self.heat) * (min * 0.045).min(1.0);
        let septic = self.wounds.iter().map(|w| w.fester).fold(0.0f32, f32::max);
        self.ill = (self.ill + (septic - 0.45).max(0.0) * 0.02 * hr - 0.010 * hr * med.immune).clamp(0.0, 1.0);
        if self.ill <= 0.0 {
            self.illness.clear();
        } else if septic > 0.45 && self.illness.is_empty() {
            self.illness = "blood poisoning".into();
        }
        self.nausea = (self.nausea + dt * 0.02 * (self.toxin * 1.5 + (self.drunk - 0.6).max(0.0) * 2.0 + (0.7 - self.blood).max(0.0) + self.ill * 0.3) - dt * 0.012).clamp(0.0, 1.0);
        // the mind follows the blood
        let carried = ((self.blood - 0.42) / 0.40).clamp(0.0, 1.0) * self.air;
        let cold = ((self.heat - 30.0) / 4.0).clamp(0.0, 1.0);
        let hurt = 1.0 - (self.pain - 1.15).max(0.0) * 0.9;
        let clear = carried.min(cold).min(hurt.clamp(0.0, 1.0)).min(1.0 - (self.drowsy - 0.45).max(0.0) * 1.6).min(1.0 - (self.toxin - 0.6).max(0.0) * 2.0).min(1.0 - (self.drunk - 0.8).max(0.0) * 3.0).clamp(0.0, 1.0);
        let rate = if clear < self.wits { 0.5 } else { 0.05 };
        self.wits += (clear - self.wits) * (dt * rate).min(1.0);
        let gone = self.blood < 0.36 || self.toxin >= 1.0 || self.air <= 0.0 || self.heat < 27.5 || self.heat > 43.0 || (self.ill >= 0.98 && r.chance(hr * 0.4));
        if gone {
            self.wits = 0.0;
        }
        gone
    }

    /// Wounds age, fester or close over so many hours.
    pub fn knit(&mut self, hr: f32, med: &Constitution) {
        if hr <= 0.0 || self.wounds.is_empty() {
            return;
        }
        for w in &mut self.wounds {
            w.age += hr;
            if w.kind.open() && !w.clean && w.age > 1.5 {
                w.fester = (w.fester + 0.010 * hr * w.depth * (1.4 - med.immune).max(0.2) * if w.bound { 0.5 } else { 1.0 }).min(1.0);
            } else if w.clean || w.fester > 0.0 {
                w.fester = (w.fester - 0.02 * hr * med.immune).max(0.0);
            }
            let mend = match w.kind { Hurt::Break => 0.0022 * if w.set { 1.0 } else { 0.25 }, Hurt::Bruise | Hurt::Shock => 0.022, Hurt::Welt => 0.016, Hurt::Prongs => 0.009, Hurt::Graft | Hurt::Acid | Hurt::Exit => 0.006, Hurt::Frost | Hurt::Scorch => 0.007, _ => 0.010 * if w.sewn { 1.6 } else { 1.0 } };
            if w.fester < 0.35 {
                w.depth -= mend * hr;
            }
        }
        self.close();
    }
    /// The marks of what has just been done to them, for whatever they had on.
    pub fn fresh(&self) -> impl Iterator<Item = Mark> + '_ {
        self.wounds.iter().rev().take(3).filter(|w| w.age <= 0.0 && w.kind != Hurt::Break && w.kind != Hurt::Bruise).map(|w| mark_of(w, 0.0))
    }
    /// Healed wounds leave their mark.
    fn close(&mut self) {
        let scars = &mut self.scars;
        self.wounds.retain(|w| {
            if w.depth > 0.02 {
                return true;
            }
            if w.kind != Hurt::Bruise && w.kind != Hurt::Break {
                scars.push(mark_of(&Wound { bound: false, sewn: false, ..w.clone() }, 1.0));
            }
            false
        });
        // (no body shows more than so many: the small ones are lost among the others, but never the two dots of a prod)
        while scars.len() > SCARS {
            let least = (0..scars.len()).min_by(|a, b| { let v = |i: usize| scars[i].size + if scars[i].kind == MarkKind::Prongs { 9.0 } else { 0.0 }; v(*a).total_cmp(&v(*b)) }).unwrap_or(0);
            scars.remove(least);
        }
    }

    /// The whole of it as one number, a hundred for a body with nothing wrong and nought for
    /// one that is finished.
    pub fn health(&self) -> f32 {
        100.0 - self.harmed()
    }
    fn harmed(&self) -> f32 {
        let w: f32 = self.wounds.iter().map(|w| { let (_, _, vital) = w.part.weight(); w.depth * (12.0 + 38.0 * vital) }).sum();
        ((1.0 - self.blood) / 0.64 * 100.0 + w + self.toxin * 60.0 + self.ill * 40.0).max(0.0)
    }
    /// Everything wrong with them, less by the same share.
    fn ease(&mut self, k: f32) {
        self.blood = 1.0 - (1.0 - self.blood) * k;
        self.toxin *= k;
        self.ill *= k;
        for w in &mut self.wounds {
            w.depth *= k;
            w.bleed *= k;
            w.fester *= k;
        }
        self.close();
        if self.ill <= 0.01 {
            self.illness.clear();
        }
    }
    /// For those who are not allowed to die: a point of health back for every second, never
    /// below one, and never out of their senses, whatever is done to them. It hurts all the
    /// same.
    /// `was` is how they were before their body had its last few moments of bleeding and
    /// fever, so that a point a second is what it comes to after all that.
    pub fn endure(&mut self, was: f32, secs: f32) {
        let d = self.harmed();
        let to = (100.0 - was.max(1.0) - secs).clamp(0.0, 99.0);
        if d > to {
            self.ease(to / d);
        }
        // a cut that closes is gone all at once, and the last of it would come back as more than its second's worth,
        // whether it closed just now or while nobody was looking: the worst of the others keeps that much
        let over = to - self.harmed();
        if let Some(w) = self.wounds.iter_mut().max_by(|a, b| a.depth.total_cmp(&b.depth)).filter(|_| over > 0.0) {
            w.depth += over / (12.0 + 38.0 * w.part.weight().2);
        }
        self.wits = self.wits.max(0.55);
        self.shock = self.shock.min(0.6);
        self.air = self.air.max(0.7);
        self.drowsy = self.drowsy.min(0.3);
        self.heat = self.heat.clamp(33.0, 40.0);
        self.nausea = self.nausea.min(0.8);
        self.wind = self.wind.max(0.08);
    }

    pub fn conscious(&self) -> bool {
        self.wits > 0.18 && self.shock < 0.92
    }

    /// Apply something from a medicine bag. Says whether it did any good.
    pub fn treat(&mut self, d: Dose, skill: f32, mine: Option<&BloodType>, given: Option<&BloodType>) -> bool {
        let worst = |ws: &mut Vec<Wound>, f: &dyn Fn(&Wound) -> f32| -> Option<usize> {
            ws.iter().enumerate().map(|(i, w)| (i, f(w))).filter(|w| w.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|w| w.0)
        };
        let open = |w: &Wound| w.kind.open();
        match d {
            Dose::Bandage => match worst(&mut self.wounds, &|w| if !w.bound && open(w) { w.bleed + w.depth * 0.1 } else { 0.0 }) {
                Some(i) => {
                    self.wounds[i].bound = true;
                    true
                }
                None => false,
            },
            Dose::Tourniquet => match worst(&mut self.wounds, &|w| if !w.cinched && w.part.is_limb() { w.bleed } else { 0.0 }) {
                Some(i) => {
                    self.wounds[i].cinched = true;
                    true
                }
                None => false,
            },
            Dose::Suture => match worst(&mut self.wounds, &|w| if !w.sewn && open(w) && !w.kind.burnt() { w.depth } else { 0.0 }) {
                Some(i) => {
                    let w = &mut self.wounds[i];
                    w.sewn = true;
                    w.bleed *= 0.15;
                    w.fester += (0.10 - skill * 0.10).max(0.0);
                    true
                }
                None => false,
            },
            Dose::Splint => match worst(&mut self.wounds, &|w| if w.kind == Hurt::Break && !w.set { w.depth } else { 0.0 }) {
                Some(i) => {
                    self.wounds[i].set = true;
                    true
                }
                None => false,
            },
            Dose::Antiseptic => {
                let n = self.wounds.iter().filter(|w| !w.clean).count();
                self.wounds.iter_mut().for_each(|w| {
                    w.clean = true;
                    w.fester *= 0.5;
                });
                n > 0
            }
            Dose::Herb => {
                let n = self.wounds.len();
                self.wounds.iter_mut().for_each(|w| w.depth -= 0.02 + 0.03 * skill);
                self.numb = (self.numb + 0.08).min(1.0);
                n > 0
            }
            Dose::Salve => {
                let n = self.wounds.iter().filter(|w| w.kind.burnt()).count();
                self.wounds.iter_mut().filter(|w| w.kind.burnt()).for_each(|w| {
                    w.depth *= 0.7;
                    w.clean = true;
                });
                n > 0
            }
            Dose::Painkiller => {
                self.numb = (self.numb + 0.35).min(0.8);
                self.pain > 0.05
            }
            Dose::Morphine => {
                self.drowsy = (self.drowsy + 0.25 + self.numb * 0.2).min(1.0);
                self.numb = 1.0;
                true
            }
            Dose::Antibiotic => {
                self.wounds.iter_mut().for_each(|w| w.fester *= 0.2);
                self.ill *= 0.35;
                true
            }
            Dose::Antidote => {
                self.toxin *= 0.15;
                true
            }
            Dose::Stimulant => {
                self.awake = 1.0;
                self.drowsy = 0.0;
                self.wits = (self.wits + 0.4).min(1.0);
                self.wind = 1.0;
                true
            }
            Dose::Sedative => {
                self.drowsy = 1.0;
                true
            }
            Dose::Poison => {
                self.toxin = (self.toxin + 0.62).min(1.0);
                true
            }
            Dose::Blood => {
                let safe = match (mine, given) { (Some(m), Some(g)) => g.can_give(m), _ => true };
                if safe {
                    self.blood = (self.blood + 0.18).min(1.0);
                } else {
                    // the wrong blood is a poison of its own
                    self.toxin = (self.toxin + 0.55).min(1.0);
                }
                safe
            }
        }
    }

    /// 1 whole .. 0 useless, for arms or legs: `[left, right]`.
    pub fn arms(&self) -> [f32; 2] {
        [self.limb(&[Part::UpArmL, Part::ForeArmL, Part::HandL]) * (1.0 - self.limp[0]), self.limb(&[Part::UpArmR, Part::ForeArmR, Part::HandR]) * (1.0 - self.limp[1])]
    }
    /// Is there a leg that ends above the foot, with nothing in its place?
    pub fn one_legged(&self) -> bool {
        [Part::ThighL, Part::ShinL, Part::ThighR, Part::ShinR].into_iter().any(|p| (self.lost & !self.grafted) >> p as u32 & 1 == 1)
    }
    pub fn legs(&self) -> [f32; 2] {
        [self.limb(&[Part::ThighL, Part::ShinL, Part::FootL]) * (1.0 - self.limp[2]), self.limb(&[Part::ThighR, Part::ShinR, Part::FootR]) * (1.0 - self.limp[3])]
    }
    fn limb(&self, ps: &[Part]) -> f32 {
        if ps.iter().any(|p| !self.has(*p)) {
            return 0.0;
        }
        let harm: f32 = self.wounds.iter().filter(|w| ps.contains(&w.part)).map(|w| w.depth * if w.kind == Hurt::Break { if w.set { 0.7 } else { 1.5 } } else { 0.8 }).sum();
        (1.0 - harm * (1.0 - 0.5 * self.numb)).clamp(0.0, 1.0)
    }
    /// Sight in each eye: `[right, left]`.
    pub fn eyes(&self) -> [f32; 2] {
        [Part::EyeR, Part::EyeL].map(|p| {
            if self.lost >> p as u32 & 1 == 1 {
                return 0.0;
            }
            (1.0 - self.wounds.iter().filter(|w| w.part == p).map(|w| w.depth * 2.4).sum::<f32>()).clamp(0.0, 1.0)
        })
    }
    /// How badly their jaw is broken: by something heavy, from in front or from the side, on the lower half of the head. Once it has been set it keeps shut, more or less.
    pub fn jaw(&self) -> f32 {
        let low = |w: &&Wound| w.part == Part::Head && w.kind == Hurt::Break && w.v > 0.50 && !(0.32..0.68).contains(&w.u);
        self.wounds.iter().filter(low).map(|w| (w.depth * 2.2).min(1.0) * if w.set || w.bound { 0.35 } else { 1.0 }).fold(0.0, f32::max)
    }
    /// Multiplier on walking speed.
    pub fn gait(&self) -> f32 {
        let [l, r] = self.legs();
        let worst = l.min(r);
        (0.25 + 0.75 * worst) * (0.55 + 0.45 * l.max(r)) * (0.4 + 0.6 * self.wits) * (1.0 - 0.35 * (self.pain - 0.3).clamp(0.0, 1.0))
    }
    /// Harm by region for the animator: head, torso, left arm, right arm, left leg, right leg.
    pub fn harm(&self) -> [f32; 6] {
        let mut h = [0.0f32; 6];
        for w in &self.wounds {
            let r = w.part.region();
            h[r] = (h[r] + w.depth * if w.kind == Hurt::Break { 1.2 } else { 0.8 }).min(1.0);
        }
        h
    }
    pub fn bleeding(&self) -> f32 {
        self.wounds.iter().map(|w| w.bleed * if w.cinched || w.sewn { 0.03 } else if w.bound { 0.2 } else { 1.0 }).sum()
    }
    /// 0 fine .. 1 dying: how urgently someone needs help.
    pub fn plight(&self) -> f32 {
        let b = ((0.92 - self.blood) / 0.5).clamp(0.0, 1.0);
        (b + self.bleeding() * 3.0 + self.pain * 0.25 + self.ill * 0.5 + self.toxin * 0.6 + (1.0 - self.wits) * 0.5).clamp(0.0, 1.0)
    }
    pub fn marks(&self) -> Vec<Mark> {
        self.wounds.iter().filter(|w| w.kind != Hurt::Break).map(|w| mark_of(w, stage_of(w.age))).chain(self.scars.iter().copied()).collect()
    }
    /// Where on a part the latest wound sits: round it and down it, as `Wound::u` and `v` have it.
    pub fn place(&self, p: Part) -> [f32; 2] {
        self.wounds.iter().rev().find(|w| w.part == p).map_or([0.0, 0.5], |w| [w.u, w.v])
    }
    /// Changes whenever the visible body would look different. (A wound is painted over five times on its way to being a
    /// scar, and when it is dressed or sewn; nobody would see it if it were done more often.)
    pub fn look_key(&self) -> u64 {
        let mut k = self.lost as u64 ^ (self.grafted as u64) << 20;
        for w in &self.wounds {
            k = crate::rng::splitmix(k ^ w.seed as u64 ^ (w.bound as u64) << 33 ^ (w.sewn as u64) << 34 ^ ((stage_of(w.age) * 10.0) as u64) << 36 ^ ((w.depth.max(w.worst) * 6.0) as u64) << 42);
        }
        for s in &self.scars {
            k = crate::rng::splitmix(k ^ (s.seed as u64) << 1 ^ s.part as u64);
        }
        k
    }
    pub fn describe(&self) -> Vec<String> {
        let mut v: Vec<String> = Part::ALL.iter().filter(|p| self.lost >> **p as u32 & 1 == 1).map(|p| format!("missing {}{}", p.name(), if self.grafted >> *p as u32 & 1 == 1 { ", grafted" } else { "" })).collect();
        let mut w: Vec<&Wound> = self.wounds.iter().collect();
        w.sort_by(|a, b| b.depth.total_cmp(&a.depth));
        for w in w {
            let size = if w.depth > 0.7 { "grievous" } else if w.depth > 0.4 { "deep" } else if w.depth > 0.18 { "bad" } else { "slight" };
            let mut s = format!("{size} {} to the {}", w.kind.name(), w.part.name());
            if w.bleed > 0.004 && !w.bound && !w.sewn && !w.cinched { s += ", bleeding" }
            if w.fester > 0.3 { s += ", festering" }
            if w.sewn { s += ", stitched" } else if w.bound { s += ", bandaged" }
            if w.set { s += ", splinted" }
            v.push(s);
        }
        if self.blood < 0.85 { v.push(format!("{:.0}% of their blood is gone", (1.0 - self.blood) * 100.0)) }
        if !self.illness.is_empty() { v.push(self.illness.clone()) }
        if self.toxin > 0.1 { v.push("poisoned".into()) }
        if self.drunk > 0.25 { v.push(if self.drunk > 0.6 { "very drunk" } else { "drunk" }.into()) }
        v
    }
}

/// So many scars show on one body.
const SCARS: usize = 24;

/// How far a wound of so many hours is on its way to being a scar, as it is painted: in steps, fresh at nought.
fn stage_of(age: f32) -> f32 {
    ((age / 60.0 * 5.0).floor() / 5.0 * 0.875).min(0.7)
}

/// Straight through: in at the front and out behind, just as far from the middle, or in at one side and out at the other.
fn through(u: f32) -> f32 {
    let (s, c) = (u * std::f32::consts::TAU).sin_cos();
    if c.abs() >= s.abs() { (0.5 - u).rem_euclid(1.0) } else { (1.0 - u).rem_euclid(1.0) }
}

/// Struck from so far round the whole of them (as `bolts::whereabouts` has it): how far round the part itself that is.
/// The trunk is in the middle; an arm hangs at one side of it and a leg stands a little to one side, and what comes
/// from in front finds the front of them, not a corner.
pub fn round_the(p: Part, turn: f32) -> f32 {
    let r = p.region();
    if r < 2 || matches!(p, Part::HandR | Part::HandL) {
        return turn;
    }
    let side = if matches!(r, 3 | 5) { 1.0 } else { -1.0 };
    let (mid, half) = if r < 4 { (0.88, 0.17) } else { (0.40, 0.44) };
    let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
    if c.abs() < s.abs() {
        return turn;
    }
    let across = ((s / c.abs() * side - mid) / half).clamp(-0.85, 0.85) * side;
    (across.atan2(c.signum()) / std::f32::consts::TAU).rem_euclid(1.0)
}

/// Where a wound shows on the painted body: part of the layout, first row, rows.
fn mark_of(w: &Wound, heal: f32) -> Mark {
    let (part, y0, rows) = match w.part {
        Part::Head | Part::EyeR | Part::EyeL => (10u8, 1, 9),
        Part::Neck => (5, 0, 4),
        Part::Chest => (0, 1, 7),
        Part::Belly => (0, 8, 5),
        Part::Hips => (0, 14, 5),
        Part::UpArmR => (3, 1, 8),
        Part::ForeArmR => (3, 10, 9),
        Part::HandR => (8, 0, 5),
        Part::UpArmL => (4, 1, 8),
        Part::ForeArmL => (4, 10, 9),
        Part::HandL => (9, 0, 5),
        Part::ThighR => (1, 1, 11),
        Part::ShinR => (1, 14, 10),
        Part::FootR => (6, 0, 4),
        Part::ThighL => (2, 1, 11),
        Part::ShinL => (2, 14, 10),
        Part::FootL => (7, 0, 4),
    };
    let u = crate::body::paint::unwrap(crate::body::build::PART_LIST[part as usize]);
    // (all six sides of a hand are painted from the same few squares)
    let x = if matches!(w.part, Part::HandR | Part::HandL) { 4 + (w.u * 5.0) as i16 } else { crate::body::build::column(u, w.u) };
    let y = (y0 as f32 + (w.v * rows as f32).min(rows as f32 - 1.0)) as i16;
    // what has closed has drawn together a little
    let size = (0.8 + w.depth.max(w.worst) * 2.6) * if heal >= 1.0 { 0.85 } else { 1.0 };
    let kind = if w.bound && w.kind.open() { MarkKind::Bandage } else if w.sewn { MarkKind::Suture } else { w.kind.mark() };
    Mark { part, x, y, kind, size, heal, seed: w.seed }
}

#[cfg(test)]
mod tests {
    /// Struck on the chin with something heavy often enough, somebody has a broken jaw, and it hangs. On the brow or on the back of the head it does not; and once it has been seen to it is shut again.
    #[test]
    fn a_blow_to_the_chin() {
        let mut r = Rng::new(11);
        let med = crate::genome::Pheno::of(&crate::life::folk::founder(crate::civ::style::HEARTH, true, 5, &mut r)).med;
        let mut beaten = |u: f32, v: f32| {
            let mut b = Body::default();
            for _ in 0..60 { b.take(&Hit { part: Part::Head, how: How::Club, power: 60.0, cover: 0.0, place: Some([u, v]), touch: true }, &med, &mut r); }
            b
        };
        let mut b = beaten(0.04, 0.85);
        assert!(b.wounds.iter().any(|w| w.kind == Hurt::Break) && b.jaw() > 0.4, "{}", b.jaw());
        assert_eq!((beaten(0.04, 0.15).jaw(), beaten(0.5, 0.85).jaw()), (0.0, 0.0));
        for w in &mut b.wounds { w.set = true; }
        assert!((0.05..0.4).contains(&b.jaw()), "{}", b.jaw());
    }
    /// Shot, stabbed and beaten without end, somebody who may not die is hurt, stays on their
    /// feet, never comes to nothing, and is whole again at a point a second.
    #[test]
    fn some_may_not_die() {
        let mut r = Rng::new(9);
        let med = crate::genome::Pheno::of(&crate::life::folk::founder(crate::civ::style::HEARTH, true, 5, &mut r)).med;
        let mut b = Body::default();
        let mut low: f32 = 100.0;
        for i in 0..200 {
            let part = Part::ALL[i % PARTS];
            b.strike(part, [How::Gun, How::Edge, How::Point, How::Blunt][i % 4], 60.0, 0.0, &med, &mut r);
            let was = b.health();
            let _ = b.live(0.25, 1.0, 17.0, &med, &mut r);
            b.endure(was, 0.25);
            assert!(b.conscious() && b.health() >= 0.99, "blow {i}: health {}, wits {}", b.health(), b.wits);
            low = low.min(b.health());
        }
        assert!(low < 30.0, "it did them no harm at all: {low}");
        // left alone, the points come back one to the second, bleeding or not
        let mut mend = |b: &mut Body, n: i32| for _ in 0..n {
            let was = b.health();
            let _ = b.live(0.25, 0.0, 17.0, &med, &mut r);
            b.endure(was, 0.25);
        };
        let was = b.health();
        mend(&mut b, 40);
        assert!((b.health() - was - 10.0).abs() < 0.6, "{was} to {} in ten seconds", b.health());
        mend(&mut b, 500);
        assert!(b.health() > 99.5 && b.wounds.is_empty());
    }

    use super::*;
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    fn med(seed: u64) -> Constitution {
        Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(seed))).med
    }

    #[test]
    fn a_scratch_heals_and_an_artery_kills() {
        let m = med(1);
        let mut r = Rng::new(2);
        let mut b = Body::default();
        b.strike(Part::ForeArmL, How::Edge, 8.0, 0.0, &m, &mut r);
        assert!(b.pain > 0.02 && b.bleeding() > 0.0);
        for _ in 0..60 * 24 * 8 {
            assert!(!b.live(60.0, 0.0, 18.0, &m, &mut r));
        }
        assert!(b.wounds.is_empty(), "{:?}", b.wounds);
        assert!(b.blood > 0.97 && b.conscious());

        let mut b = Body::default();
        b.strike(Part::Neck, How::Edge, 46.0, 0.0, &m, &mut r);
        let mut t = 0.0;
        while !b.live(1.0, 0.0, 18.0, &m, &mut r) {
            t += 1.0;
            assert!(t < 3600.0, "should have bled out, blood {}", b.blood);
        }
        assert!(t > 20.0, "but not at once: {t}");
    }

    #[test]
    fn help_arrives_in_time() {
        let m = med(3);
        let mut r = Rng::new(9);
        let mut b = Body::default();
        b.strike(Part::ThighR, How::Gun, 60.0, 0.0, &m, &mut r);
        assert!(b.gait() < 0.7);
        for _ in 0..40 {
            b.live(1.0, 0.0, 18.0, &m, &mut r);
        }
        assert!(b.treat(Dose::Tourniquet, 0.5, None, None));
        assert!(b.treat(Dose::Antiseptic, 0.5, None, None));
        while b.treat(Dose::Suture, 0.8, None, None) {}
        b.treat(Dose::Splint, 0.8, None, None);
        for _ in 0..60 * 30 {
            assert!(!b.live(60.0, 0.0, 18.0, &m, &mut r));
        }
        assert!(b.conscious() && b.blood > 0.8);
    }

    #[test]
    fn current_drops_a_person_but_spares_them() {
        let m = med(4);
        let mut r = Rng::new(5);
        let mut b = Body::default();
        let mut down = false;
        for _ in 0..3 {
            down |= b.strike(Part::Chest, How::Shock, 16.0, 0.0, &m, &mut r).downed;
        }
        assert!(down);
        for _ in 0..200 {
            assert!(!b.live(0.1, 0.0, 18.0, &m, &mut r));
        }
        assert!(b.shock < 0.01 && b.conscious());
    }

    /// What is left of a wound is as big as the wound was, and is where it was; and the two dots of a prod stay when
    /// there is no more room for scars.
    #[test]
    fn scars_remember() {
        let m = med(6);
        let mut r = Rng::new(3);
        let mut b = Body::default();
        let hit = |part, how, power, u: f32, v| Hit { part, how, power, cover: 0.0, place: Some([u, v]), touch: true };
        b.take(&hit(Part::ForeArmL, How::Shock, 20.0, 0.75, 0.5), &m, &mut r);
        let was = b.marks()[0];
        assert!(was.kind == MarkKind::Prongs && was.part == 4 && was.y == 14, "{was:?}");
        let key = b.look_key();
        for _ in 0..24 * 40 {
            b.knit(1.0, &m);
        }
        assert!(b.wounds.is_empty() && b.look_key() != key);
        let s = b.scars[0];
        assert!(s.kind == MarkKind::Prongs && (s.x, s.y) == (was.x, was.y) && s.size > was.size * 0.8 && s.heal == 1.0, "{was:?} left {s:?}");
        for i in 0..60 {
            b.take(&hit(Part::Chest, How::Edge, 20.0 + i as f32 * 0.3, 0.1, 0.5), &m, &mut r);
            b.blood = 1.0;
            for w in &mut b.wounds {
                (w.clean, w.fester) = (true, 0.0);
            }
            b.knit(2000.0, &m);
        }
        assert!(b.scars.len() == SCARS && b.scars.iter().any(|s| s.kind == MarkKind::Prongs), "{} scars", b.scars.len());
        // an old wound without any memory of how bad it was can still be read
        let mut w = serde_json::to_value(Wound { worst: 0.4, ..b.wounds.first().cloned().unwrap_or(Wound { part: Part::Neck, kind: Hurt::Cut, depth: 0.2, bleed: 0.0, fester: 0.0, bound: false, sewn: false, clean: true, set: false, cinched: false, age: 0.0, u: 0.0, v: 0.0, seed: 1, worst: 0.0 }) }).unwrap();
        w.as_object_mut().unwrap().remove("worst");
        assert!(serde_json::from_value::<Wound>(w).is_ok());
    }

    /// In at the front is out behind; and whoever is shot at from in front is hit in the front of the arm.
    #[test]
    fn in_and_out() {
        let near = |a: f32, b: f32| { let d = (a - b).rem_euclid(1.0); d.min(1.0 - d) < 0.02 };
        assert!(near(through(0.0), 0.5) && near(through(0.06), 0.44) && near(through(0.25), 0.75) && near(through(0.75), 0.25) && near(through(0.9), 0.6));
        for p in Part::ALL {
            for (turn, face) in [(0.11f32, 0.0f32), (0.0, 0.0), (0.93, 0.0), (0.45, 0.5), (0.5, 0.5)] {
                let u = round_the(p, turn);
                let d = (u - face).rem_euclid(1.0);
                assert!(d.min(1.0 - d) < 0.125, "{p:?} from {turn}: {u}");
            }
            assert_eq!(round_the(p, 0.25), 0.25);
        }
        // the outer half of an arm is what sticks out furthest
        assert!(round_the(Part::UpArmR, 0.124) > 0.0 && round_the(Part::UpArmR, 0.124) < 0.13 && round_the(Part::UpArmL, 0.876) > 0.87);
    }

    #[test]
    fn eyes_and_limbs() {
        let m = med(6);
        let mut r = Rng::new(8);
        let mut b = Body::default();
        assert!(b.strike(Part::EyeL, How::Point, 12.0, 0.0, &m, &mut r).blinded);
        assert!(b.eyes()[1] < 0.2 && b.eyes()[0] > 0.9);
        let mut b = Body::default();
        while b.lost == 0 {
            b.strike(Part::ForeArmR, How::Edge, 80.0, 0.0, &m, &mut r);
        }
        assert_eq!(b.arms()[1], 0.0);
        assert!(!b.has(Part::HandR) && b.has(Part::UpArmR));
        assert!(b.describe().iter().any(|s| s.contains("missing")));
    }
}
