//! The catalogue: every model there is, what it was drawn to look like, to be able to do, and to be like.
//!
//! Saved worlds call a model by its class and its place in that class's list, so new ones go at the end of a list and
//! none is ever taken out (`ledger`).

use super::{basic, fem, labor, misc, nan, Class};
use crate::body::shape::{Condition, Shape};
use crate::civ::style::{DEEP, GRAU, HEARTH, KURO, METRO, SALT, YUKI};
use crate::genome::{BloodType, BodyForm, Med, Pheno, Temper};
use crate::life::person::Role;

/// What a torso stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gear {
    /// hips, with a socket for a leg on either side
    Legs,
    /// the same, but it goes on all fours
    Paws,
    Tracks,
    Wheels,
    /// a skirt with everything under it: a sweeper, a vacuum cleaner
    Skirt,
    /// it hangs in the air, and hums
    Hover,
    /// there is no body
    None,
}
impl Gear {
    /// Has it sockets for legs?
    pub fn legs(self) -> bool {
        matches!(self, Gear::Legs | Gear::Paws)
    }
    /// Does it go by turning something?
    pub fn rolls(self) -> bool {
        matches!(self, Gear::Tracks | Gear::Wheels | Gear::Skirt | Gear::Hover)
    }
}

/// The outline of a body drawn by hand and not grown: cross-sections from row to row, as `Shape::moulded` takes them, and
/// the heights of its joints, all in texels of a body fifty-three high.
#[derive(Debug)]
pub struct Mould {
    pub torso: &'static [[f32; 4]],
    pub arm: &'static [[f32; 3]],
    pub leg: &'static [[f32; 5]],
    /// the head: across, up, and from front to back
    pub head: [f32; 3],
    /// where the torso begins, how high the hips, the crotch, the knee and the ankle are
    pub shoulder: f32,
    pub hip: f32,
    pub crotch: f32,
    pub knee: f32,
    pub ankle: f32,
    /// from the shoulder down: the joint, the elbow, the wrist, and how long the hand is; and how far out an arm hangs
    pub joint: f32,
    pub elbow: f32,
    pub wrist: f32,
    pub hand: f32,
    pub reach: f32,
    pub foot: [f32; 2],
    pub neck: f32,
}
/// What every made woman in the world is drawn over: a square head on a stalk of a neck, a high chest, a waist one could put
/// two hands about, hips a little wider than the head, and a polished ring in every joint.
pub static DOLL: Mould = Mould {
    torso: &[
        [0.0, 2.90, 1.90, 1.90], [0.6, 4.45, 2.24, 2.30], [1.4, 5.02, 2.72, 2.68], [2.6, 5.22, 3.42, 2.88], [3.7, 5.26, 4.12, 2.92], [4.5, 5.20, 4.46, 2.88], [5.3, 4.98, 4.34, 2.76], [6.4, 4.64, 3.72, 2.58], [7.6, 4.30, 3.18, 2.42], [8.8, 4.06, 2.84, 2.30],
        [9.9, 3.94, 2.68, 2.24], [11.2, 3.86, 2.58, 2.20], [12.5, 4.02, 2.64, 2.40], [14.0, 4.96, 2.86, 3.08], [15.6, 5.94, 3.04, 3.68], [17.0, 6.48, 3.10, 4.02], [18.2, 6.54, 3.04, 4.02], [19.2, 6.04, 2.80, 3.58], [20.0, 4.96, 2.26, 2.78],
    ],
    arm: &[[0.0, 1.35, 1.50], [1.6, 1.54, 1.68], [3.2, 1.58, 1.72], [5.5, 1.53, 1.66], [8.0, 1.41, 1.52], [9.5, 1.30, 1.38], [10.6, 1.34, 1.44], [12.2, 1.40, 1.52], [14.2, 1.34, 1.46], [16.5, 1.18, 1.30], [18.5, 1.02, 1.12], [20.0, 0.90, 1.00]],
    leg: &[
        [0.0, 2.00, 2.10, 2.50, 3.40], [1.5, 2.34, 2.40, 2.88, 3.40], [2.8, 2.60, 2.62, 3.08, 3.40], [4.2, 2.84, 2.84, 3.04, 3.38], [5.5, 2.76, 2.78, 2.84, 3.36], [7.0, 2.52, 2.58, 2.48, 3.32], [9.0, 2.16, 2.22, 2.06, 3.26], [11.0, 1.88, 1.92, 1.76, 3.20], [12.5, 1.74, 1.76, 1.64, 3.16],
        [13.6, 1.78, 1.70, 1.88, 3.14], [15.0, 2.00, 1.72, 2.32, 3.12], [16.8, 2.06, 1.64, 2.46, 3.10], [19.0, 1.80, 1.46, 2.12, 3.06], [21.5, 1.42, 1.28, 1.58, 3.02], [24.0, 1.18, 1.14, 1.26, 2.98], [26.0, 1.12, 1.10, 1.22, 2.96],
    ],
    head: [11.0, 11.75, 11.35], shoulder: 39.0, hip: 23.6, crotch: 20.6, knee: 11.4, ankle: 2.6, joint: 1.95, elbow: 10.0, wrist: 16.7, hand: 4.3, reach: 6.62, foot: [7.6, 3.0], neck: 1.20,
};

/// How a body was drawn: deviations from an ordinary grown one, as a `Pheno` has them, and a few things no gene could do.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// centimetres
    pub tall: f32,
    /// drawn over a man's proportions, or over a woman's
    pub square: bool,
    pub shoulder: f32,
    pub hip: f32,
    pub waist: f32,
    pub bust: f32,
    pub seat: f32,
    pub limb: f32,
    /// 0 starved .. 1 stout, 0 wasted .. 1 powerful
    pub fat: f32,
    pub muscle: f32,
    /// drawn by hand from the feet up, and not over an ordinary body at all
    pub mould: Option<&'static Mould>,
    /// the head against what would go with the body: across, up, and from front to back
    pub head: [f32; 3],
    /// how much of a neck can be seen under it: 0 it sits on the shoulders, as people's do; 1.5 it stands on a stalk
    pub neck: f32,
    /// torso, arms and legs: how much thicker than they would be
    pub thick: [f32; 3],
    /// and the arms how much longer, and the hands
    pub arms: f32,
    pub hands: f32,
    pub kilos: f32,
}
/// An ordinary woman's outline, for whoever only wants to change a line of it.
pub const HER: Build = Build { tall: 165.0, square: false, shoulder: 0.0, hip: 0.0, waist: 0.0, bust: 0.0, seat: 0.0, limb: 0.0, fat: 0.33, muscle: 0.40, mould: None, head: [1.0; 3], neck: 0.5, thick: [1.0; 3], arms: 1.0, hands: 1.0, kilos: 74.0 };
/// And a man's.
pub const HIM: Build = Build { tall: 176.0, square: true, kilos: 92.0, ..HER };

impl Build {
    pub fn mass(&self) -> f32 {
        self.kilos
    }
    /// The outline of a whole one, as wide and as long as this casting of it came out.
    pub fn shape(&self, size: f32, girth: f32) -> Shape {
        let p = self.pheno(size);
        let mut s = Shape::new(&p, &Condition { age: 26.0, fat: (self.fat + 0.04 * girth).clamp(0.02, 1.0), muscle: self.muscle, pregnant: 0.0 });
        if let Some(m) = self.mould {
            s = self.cast_in(s, m, girth);
        }
        s = s.girth(self.thick[0], self.thick[1], self.thick[2]);
        if self.arms != 1.0 {
            s = s.arms_long(self.arms);
        }
        s.hand_len *= self.hands;
        (s.head_w, s.head_h, s.head_d) = (s.head_w * self.head[0], s.head_h * self.head[1], s.head_d * self.head[2]);
        s.chin += self.neck * s.s;
        s.h = s.chin + s.head_h;
        s
    }
    /// Out of a mould, with a line of it changed here and there: the same deviations as an ordinary body's, taken a little
    /// more to heart.
    fn cast_in(&self, mut s: Shape, m: &Mould, girth: f32) -> Shape {
        let k = s.h / 53.0;
        s.s = k;
        let bump = |r: f32, at: f32, wide: f32| (1.0 - ((r - at) / wide).abs()).max(0.0);
        let fat = (self.fat - 0.33) * 1.1 + 0.03 * girth;
        let torso: Vec<[f32; 4]> = m.torso.iter().map(|&[r, w, f, b]| {
            let (up, mid, low) = (bump(r, 2.0, 6.0), bump(r, 11.2, 4.5), bump(r, 18.0, 5.5).max((r > 18.0) as u8 as f32));
            let wide = 1.0 + 0.045 * self.shoulder * up + (0.075 * self.waist + 0.5 * fat) * mid + (0.065 * self.hip + 0.32 * fat) * low;
            [r, w * wide, f * (1.0 + 0.4 * fat * mid) + 0.46 * self.bust * bump(r, 4.6, 3.0) + (0.5 * fat) * bump(r, 4.6, 4.0), b * (1.0 + 0.3 * fat * mid) + (0.34 * self.seat + 0.9 * fat) * low]
        }).collect();
        let arm: Vec<[f32; 3]> = m.arm.iter().map(|&[r, w, d]| { let q = 1.0 + 0.55 * fat + 0.30 * (self.muscle - 0.4) * bump(r, 3.5, 6.0); [r, w * q, d * q] }).collect();
        let out = 1.0 + 0.055 * self.hip;
        let leg: Vec<[f32; 5]> = m.leg.iter().map(|&[r, w, f, b, x]| { let q = 1.0 + (0.045 * self.hip + 0.65 * fat) * bump(r, 1.0, 11.0) + 0.35 * fat; [r, w * q, f * q, b * q, x * (1.0 + (out - 1.0) * bump(r, 0.0, 26.0)) * (1.0 + 0.5 * fat)] }).collect();
        s = s.moulded(&torso, &arm, &leg);
        // long legs and a short body, or the other way about
        let lift = 0.32 * self.limb * k;
        (s.shoulder, s.hip, s.crotch, s.knee, s.ankle) = (m.shoulder * k, m.hip * k + lift, m.crotch * k + lift, m.knee * k + 0.5 * lift, m.ankle * k);
        let long = s.shoulder - s.crotch;
        (s.waist, s.chest) = (s.shoulder - long * 11.5 / 20.0, s.shoulder - long * 5.0 / 20.0);
        (s.elbow, s.wrist, s.hand_len) = (s.shoulder - m.elbow * k, s.shoulder - m.wrist * k, m.hand * k);
        (s.shoulder_x, s.yoke) = (m.reach * (1.0 + 0.035 * self.shoulder) * k, m.joint);
        (s.foot_len, s.foot_w, s.neck_r) = (m.foot[0] * k, m.foot[1] * k, m.neck * k);
        (s.head_w, s.head_h, s.head_d) = (m.head[0] * k, m.head[1] * k, m.head[2] * k);
        s.jaw = 1.0;
        s.chin = s.shoulder;
        s
    }
    fn pheno(&self, size: f32) -> Pheno {
        Pheno {
            male: self.square, form: BodyForm::Classic, height: self.tall * (1.0 + 0.022 * size), limb: self.limb, frame: 0.0, shoulder: self.shoulder, hip: self.hip, waist: self.waist, bust: self.bust, seat: self.seat,
            fat_set: self.fat, fat_low: 0.5, muscle: self.muscle, eye_w: 0.0, eye_h: 0.0, eye_tilt: 0.0, eye_gap: 0.0, brow: 0.0, brow_arch: 0.0, nose: 0.0, lip: 0.0, jaw: 1.5, cheek: 0.0, face: 0.0, ear: 0.0, lash: 0.0,
            skin: 0.0, freckle: 0.0, eumelanin: 0.5, pheomelanin: 0.0, grey_age: 9999.0, iris_mel: 0.0, iris_yel: 0.0, hetero: false, curl: 0.5, hair_thick: 0.5, beard: 0.0, bald: 0.0,
            med: IRON, temper: Temper { open: 0.5, consc: 0.5, extra: 0.5, agree: 0.5, neuro: 0.5, novelty: 0.5, aggro: 0.5, empathy: 0.5, self_control: 0.5, bond: 0.5, chrono: 0.5, learn: 0.5, passion: 0.5 },
            graft: 0.0,
        }
    }
    /// What the rest of the world wants to know of a body: how tall, how strong. The mind is somebody else's (`code`).
    pub fn person(&self, size: f32) -> Pheno {
        self.pheno(size)
    }
}
/// The constitution of something that has none. (`Body::iron` keeps blood and fever off them; this is for whoever asks.)
pub const IRON: Med = Med { pain: 0.8, clot: 1.0, immune: 1.0, alcohol: 0.2, metab: 1.0, heart: 1.0, bone: 1.0, lung: 1.4, color_blind: false, sickle: false, toxin: 1.0, lifespan: 9999.0, fertility: 0.0, blood: BloodType { a: false, b: false, rh: false } };

/// How the second colour lies on the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Livery {
    Plain,
    /// a moulded bodice and hips, as if it had something on
    Bodice,
    /// a yoke over the shoulders, and gloves and boots to go with it
    Yoke,
    /// one broad stripe down the middle
    Racer,
    /// two narrow ones
    Piping,
    Bands,
    Chevrons,
    /// yellow and black, on whatever sticks out
    Hazard,
    /// one side one colour and the other the other
    Halves,
    Checker,
    Pinstripe,
    /// quartered discs, where a camera can see them
    Targets,
    Flames,
    Florets,
    Traces,
    Camo,
    /// boards, with the grain in them
    Timber,
    /// bare plate, and rivets
    Rivets,
    /// whatever was to hand
    Patchwork,
    /// dipped: the lower half of everything
    Dipped,
    /// awning stripes, for shops
    Awning,
}

/// Colours, all of them as they are when new.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub shell: u32,
    pub second: u32,
    pub trim: u32,
    /// what the joints are made of, and what is in the gaps
    pub joint: u32,
    pub rubber: u32,
    /// lamps, and whatever else is lit from inside
    pub glow: u32,
    pub livery: Livery,
    /// painted on the chest, small, and larger on the back
    pub badge: Badge,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    None,
    /// a number of its own, two figures
    Number,
    /// letters: at most four, capitals and figures
    Word(&'static str),
    Heart, Cross, Bolt, Cog, Leaf, Drop, Flame, Star, Moon, Fish, Cup, Book, Eye, Skull, Bird, Bun, Key, Note, Wheel, Trefoil, Anchor,
}

/// What a model is good at, set against a grown person's 1.
#[derive(Clone, Copy, Debug)]
pub struct Can {
    pub speed: f32,
    pub lift: f32,
    pub deft: f32,
    pub hit: f32,
    pub guard: f32,
    pub sight: f32,
    pub hearing: f32,
}
pub const CAN: Can = Can { speed: 1.0, lift: 1.0, deft: 1.0, hit: 1.0, guard: 0.15, sight: 1.0, hearing: 1.0 };

/// What the works meant it to be like: 0..1 with 0.5 the middle of all mankind, in the order of `Temper`. What becomes of
/// that is a matter of the boards (`code`), and now and then something quite different does.
#[derive(Clone, Copy, Debug)]
pub struct Mind {
    pub open: f32,
    pub consc: f32,
    pub extra: f32,
    pub agree: f32,
    pub neuro: f32,
    pub novelty: f32,
    pub aggro: f32,
    pub empathy: f32,
    pub self_control: f32,
    pub bond: f32,
    pub learn: f32,
    pub passion: f32,
    /// how far units of one line stray from it: 0 as like as nails .. 1 as unlike as people
    pub stray: f32,
}
pub const MIND: Mind = Mind { open: 0.5, consc: 0.6, extra: 0.5, agree: 0.55, neuro: 0.45, novelty: 0.4, aggro: 0.3, empathy: 0.5, self_control: 0.6, bond: 0.5, learn: 0.5, passion: 0.4, stray: 0.6 };

/// Whatever only the drawings of one class have to say.
#[derive(Clone, Copy, Debug)]
pub enum Art {
    Basic(&'static basic::Art),
    Fem(&'static fem::Art),
    Nan(&'static nan::Art),
    Labor(&'static labor::Art),
    Misc(&'static misc::Art),
}

#[derive(Clone, Copy)]
pub struct Model {
    /// never changes: saved worlds and tools know it by this
    pub id: &'static str,
    pub name: &'static str,
    pub maker: &'static str,
    /// what the brochure says
    pub blurb: &'static str,
    pub build: Build,
    pub paint: Paint,
    pub can: Can,
    pub mind: Mind,
    /// persona words, the likeliest first
    pub tags: &'static [&'static str],
    /// what it is usually bought for
    pub jobs: &'static [Role],
    /// whose streets it is seen in, by people; empty for everybody's
    pub homes: &'static [u8],
    pub price: f32,
    /// how common it is among its class
    pub common: f32,
    pub gear: Gear,
    /// has it sockets for arms that were ever meant to be used?
    pub arms: bool,
    /// spoken of as he, as she, or as neither
    pub voice: Voice,
    pub art: Art,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice { He, She, It }

/// The peoples who have a works of their own. Everybody else gets what these throw away.
pub const MAKERS: [u8; 2] = [METRO, KURO];
/// Whose streets they are seen in at all, and how many to a hundred people.
pub fn seen_among(culture: u8) -> f32 {
    match culture { KURO => 26.0, METRO => 17.0, DEEP => 6.0, SALT => 8.0, YUKI => 3.0, HEARTH | GRAU => 0.6, _ => 0.3 }
}

pub fn models(c: Class) -> &'static [Model] {
    match c { Class::Basic => &basic::MODELS, Class::Fembot => &fem::MODELS, Class::Nandroid => &nan::MODELS, Class::Labor => &labor::MODELS, Class::Misc => &misc::MODELS }
}
pub fn model(c: Class, i: u8) -> &'static Model {
    let v = models(c);
    &v[i as usize % v.len()]
}
pub fn by_id(id: &str) -> Option<(Class, u8)> {
    Class::ALL.into_iter().find_map(|c| models(c).iter().position(|m| m.id == id).map(|i| (c, i as u8)))
}
/// Every model of every class, as `ledger` keeps them.
pub fn list(c: Class) -> Vec<String> {
    models(c).iter().map(|m| m.id.to_string()).collect()
}
/// Those of a class that anybody can come by, with their numbers: all but what the scrap works puts together for itself (`knackers`), which is never seen in a
/// street, nor in a window.
pub fn sold(c: Class) -> impl Iterator<Item = (u8, &'static Model)> + Clone {
    models(c).iter().enumerate().filter(|(_, m)| !m.homes.contains(&labor::NOBODYS)).map(|(i, m)| (i as u8, m))
}
/// So many of a class there are that one can come upon anywhere: all but those who were made for the great works of the two capitals, and stand at the end of their lists. No heap has the head of one of them, no box of spare parts an arm.
pub fn anywhere(c: Class) -> usize {
    models(c).iter().rposition(|m| !super::staff::MAKES.contains(&m.id)).map_or(0, |i| i + 1)
}
/// Which one somebody of these people would come by.
pub fn pick(c: Class, culture: u8, r: &mut crate::rng::Rng) -> u8 {
    let w: Vec<f32> = sold(c).map(|(_, m)| m.common * if m.homes.is_empty() { 0.8 } else if m.homes.contains(&culture) { 1.6 } else { 0.12 }).collect();
    sold(c).nth(r.weighted(&w)).map_or(0, |v| v.0)
}

/// What a works will spray a part with, for money: a name, and the colour.
pub const SPRAYS: [(&str, u32); 24] = [
    ("porcelain", 0xD9D6D5), ("cream", 0xE4DCCB), ("ivory", 0xE8E2D0), ("chalk", 0xECEBE8), ("signal yellow", 0xE8B820), ("traffic orange", 0xE07028), ("fire red", 0xB83028), ("oxblood", 0x6E2228), ("rose", 0xD89AA4),
    ("plum", 0x5E3A5E), ("royal blue", 0x3A54A8), ("sky", 0x8AB4D8), ("petrol", 0x2A5E68), ("sea green", 0x5AA08E), ("bottle green", 0x2E5238), ("olive", 0x6A6E3E), ("sand", 0xC8B48A), ("chocolate", 0x5A4030), ("graphite", 0x3A3E46),
    ("pitch", 0x1E1F24), ("silver", 0xB4BAC0), ("gunmetal", 0x5E646C), ("brass", 0xB08E48), ("copper", 0xB06E48),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Fifteen at the least of every class, no two alike, and everything about them filled in.
    #[test]
    fn the_catalogue() {
        let mut ids = vec![];
        for c in Class::ALL {
            let v = models(c);
            assert!(v.len() >= 15, "{c:?}: {} models", v.len());
            for m in v {
                assert!(m.blurb.len() > 30 && !m.tags.is_empty() && !m.jobs.is_empty() && m.price > 0.0 && m.common > 0.0 && m.build.kilos > 0.5, "{}", m.id);
                assert!(m.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), "{}", m.id);
                let right = matches!((c, m.art), (Class::Basic, Art::Basic(_)) | (Class::Fembot, Art::Fem(_)) | (Class::Nandroid, Art::Nan(_)) | (Class::Labor, Art::Labor(_)) | (Class::Misc, Art::Misc(_)));
                assert!(right, "{} is drawn as something else", m.id);
                if let Badge::Word(w) = m.paint.badge {
                    assert!((1..=4).contains(&w.len()) && w.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()), "{}: {w}", m.id);
                }
                for v in [m.mind.open, m.mind.consc, m.mind.extra, m.mind.agree, m.mind.neuro, m.mind.novelty, m.mind.aggro, m.mind.empathy, m.mind.self_control, m.mind.bond, m.mind.learn, m.mind.passion, m.mind.stray] {
                    assert!((0.0..=1.0).contains(&v), "{}", m.id);
                }
                ids.push(m.id);
                // two of a class are not the same drawing in other colours
                let same = v.iter().filter(|o| o.name == m.name).count();
                assert_eq!(same, 1, "{}", m.name);
            }
        }
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(n, ids.len(), "two models go by one name");
        assert!(ids.iter().all(|i| by_id(i).is_some()));
    }

    /// Porcelain is white or cream, whoever it is.
    #[test]
    fn nandroids_are_porcelain() {
        for m in models(Class::Nandroid) {
            let [l, a, b] = crate::color::Rgb::hex(m.paint.shell).lab();
            assert!(l > 0.84 && a.hypot(b) < 0.035 && (150.0..=170.0).contains(&m.build.tall), "{}: {l} {a} {b}", m.id);
        }
    }
}
