//! A person's measures, out of their genes, their years, and what they have made of themselves.
//!
//! They are counted in the squares an ordinary player skin is drawn in: a head is eight of them each way, and a grown body four heads high. A block of a figure: a square head, narrow
//! shoulders, slight arms that hang a little out from the sides, a short trunk drawn in at the waist, hips and thighs that carry the weight of it, and long straight legs. Within that
//! everybody is themselves. Each gene moves the measure it is named for, one way, and by enough to be seen.
//!
//! There are five cuts of a body (`genome::BodyForm`), and they are inherited. A child has a child's body, whatever its genes will make of it: a large head, short limbs, straight sides,
//! and the same for girls and for boys. That holds until they are eighteen; what makes a grown body of it comes after that, in a year and a half.

use crate::body::shape::Condition;
use crate::genome::{BodyForm, Pheno};

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// From nought to one between two places, easily.
pub fn between(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Chest: wide, deep; waist; hips; how far the seat stands out; an arm; a thigh, a knee, a calf, an ankle.
type Cut = [f32; 13];
/// A grown woman's, in each of the five.
const HERS: [(BodyForm, Cut); 5] = [
    (BodyForm::Classic, [5.9, 3.4, 5.5, 3.2, 8.0, 3.9, 0.6, 2.4, 3.0, 3.95, 3.25, 3.25, 3.1]),
    (BodyForm::Slim, [5.4, 3.2, 5.0, 2.9, 7.8, 3.75, 0.7, 1.95, 2.7, 3.85, 3.05, 3.05, 2.9]),
    (BodyForm::Narrow, [5.1, 3.0, 4.6, 2.7, 7.1, 3.4, 0.5, 1.8, 2.5, 3.5, 2.8, 2.8, 2.65]),
    (BodyForm::Full, [5.3, 3.2, 4.8, 2.9, 8.35, 3.9, 0.95, 1.9, 2.65, 4.15, 3.1, 3.1, 2.95]),
    (BodyForm::Broad, [6.7, 4.0, 6.5, 3.8, 8.8, 4.5, 0.7, 2.9, 3.4, 4.4, 3.7, 3.7, 3.5]),
];
/// And a man's.
const HIS: [(BodyForm, Cut); 5] = [
    (BodyForm::Classic, [7.0, 3.7, 6.3, 3.5, 6.6, 3.7, 0.3, 2.65, 3.3, 3.35, 3.1, 3.15, 3.0]),
    (BodyForm::Slim, [6.4, 3.5, 5.8, 3.2, 6.1, 3.4, 0.26, 2.3, 3.0, 3.1, 2.9, 2.95, 2.85]),
    (BodyForm::Narrow, [5.8, 3.2, 5.2, 2.9, 5.6, 3.1, 0.2, 2.0, 2.7, 2.8, 2.6, 2.6, 2.5]),
    (BodyForm::Full, [6.1, 3.4, 5.4, 3.1, 6.4, 3.6, 0.45, 2.15, 2.9, 3.25, 2.95, 2.95, 2.8]),
    (BodyForm::Broad, [7.8, 4.4, 7.3, 4.2, 7.4, 4.3, 0.42, 3.2, 3.8, 3.75, 3.5, 3.5, 3.4]),
];
/// A small child's; and what every child has grown to on the day it is no longer one.
const SMALL: Cut = [5.6, 3.5, 5.5, 3.4, 5.8, 3.5, 0.14, 2.5, 2.9, 2.85, 2.7, 2.7, 2.65];
const TALL: Cut = [5.9, 3.4, 5.8, 3.3, 5.95, 3.4, 0.16, 2.25, 2.85, 2.95, 2.85, 2.85, 2.75];

#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    pub age: f32,
    pub male: bool,
    pub form: BodyForm,
    /// how far along the way to their full size, 0..1; and how far that body has become a woman's, or a man's. Nobody under eighteen has anything of either
    pub grow: f32,
    pub fem: f32,
    pub masc: f32,
    /// 0 until sixty .. 1 at ninety
    pub old: f32,
    /// flesh over what is usual (or under it), what of that is over it, and how strong they are, -1.5..1.5
    pub fat: f32,
    pub soft: f32,
    pub build: f32,
    pub chest_w: f32,
    pub chest_d: f32,
    pub chest_h: f32,
    pub waist_w: f32,
    pub waist_d: f32,
    pub waist_h: f32,
    pub hips_w: f32,
    pub hips_d: f32,
    pub hips_h: f32,
    /// how far the seat stands out behind, and what there is of a bust, of a man's chest, and of a belly in front
    pub rear: f32,
    pub bust: f32,
    pub pec: f32,
    pub belly: f32,
    pub arm_w: f32,
    pub arm_d: f32,
    pub upper: f32,
    pub lower: f32,
    pub leg_w: f32,
    pub leg_d: f32,
    pub knee_w: f32,
    pub shin_w: f32,
    pub ankle_w: f32,
    pub thigh: f32,
    pub shin: f32,
    /// from the middle to where a leg hangs, and how far in under that the knee stands
    pub leg_x: f32,
    pub knee_x: f32,
    pub neck_h: f32,
    pub neck_w: f32,
    pub head_w: f32,
    pub cheek_w: f32,
    pub chin_w: f32,
    pub chin_z: f32,
    pub foot: f32,
}

impl Measure {
    pub fn of(p: &Pheno, c: &Condition) -> Measure {
        let age = c.age.max(0.0);
        let grow = (age / 18.0).clamp(0.0, 1.0).powf(0.85);
        let ripe = between(18.0, 19.5, age);
        let (fem, masc) = if p.male { (0.0, ripe) } else { (ripe, 0.0) };
        let old = ((age - 58.0) / 30.0).clamp(0.0, 1.0);
        // (a gene is so many standard deviations, and the tables are for a little more than half of one)
        let g = |z: f32, lo: f32, hi: f32| (z * 0.62).clamp(lo, hi);
        let (hips, waist, thigh, shoulders, seat) = (g(p.hip, -1.2, 1.9), g(-p.waist, -1.2, 1.7), g(p.more.thigh, -1.2, 1.6), g(p.shoulder, -1.4, 1.6), g(p.seat, -1.2, 1.6));
        let fat = ((c.fat - 0.35) * 0.55).clamp(-0.21, 0.36);
        let (soft, lean) = (fat.max(0.0), (-fat).max(0.0));
        let build = ((c.muscle - 0.4) * 2.6 + 0.25 * p.frame).clamp(-1.5, 1.5);

        // ---- a child's body, whoever it is
        const MORE: Cut = [1.6, 2.0, 2.4, 2.6, 2.4, 2.0, 0.3, 1.2, 1.2, 1.4, 0.9, 0.9, 0.5];
        const LESS: Cut = [0.8, 0.6, 0.9, 0.6, 0.9, 0.4, 0.1, 0.35, 0.4, 0.5, 0.3, 0.3, 0.15];
        let young: Cut = std::array::from_fn(|i| lerp(SMALL[i], TALL[i], grow) + soft * MORE[i] - lean * LESS[i]);

        // ---- a grown one
        let own = |t: &[(BodyForm, Cut); 5]| t.iter().find(|f| f.0 == p.form).unwrap_or(&t[0]).1;
        let man = p.male;
        let [mut cw, mut cd, mut ww, mut wd, mut hw, mut hd, mut rear, mut aw, mut ad, mut th, mut kn, mut cf, mut an] = if man { own(&HIS) } else { own(&HERS) };
        let by = |his: f32, hers: f32| if man { his } else { hers };
        cw += shoulders * by(0.42, 0.24) + build * by(0.3, 0.1) + soft * 2.4 - lean * 1.1;
        cd += build * by(0.18, 0.04) + soft * 3.0 - lean * 0.8;
        ww += -waist * 0.27 + soft * 5.0 - lean * 1.3 + build * 0.1;
        wd += -waist * 0.12 + soft * 5.8 - lean * 0.8;
        // (what lies low on some lies there more than on others)
        let low = 0.6 + 0.8 * p.fat_low;
        hw += soft * 3.4 * low - lean * 0.9;
        hd += hips * by(0.05, 0.1) + soft * 2.8 * low - lean * 0.5;
        rear += hips * 0.13 + thigh * 0.06 + seat * by(0.07, 0.16) + soft * 0.6 * low - lean * 0.35 + build.max(0.0) * 0.06;
        aw += soft * 1.9 - lean * 0.45 + build * by(0.2, 0.06);
        ad += soft * 1.8 - lean * 0.6 + build * by(0.16, 0.05);
        th += thigh * 0.21 + soft * 2.3 * low - lean * 0.75 + build * 0.06;
        kn += thigh * 0.05 + soft * 1.2 - lean * 0.38;
        cf += soft * 1.3 - lean * 0.38 + build * 0.07;
        an += soft * 0.65 - lean * 0.18;
        // the waist is never drawn in further than ribs will go; and the old lose the shape of it, and some of the flesh
        ww = ww.max(cw * 0.66);
        ww = lerp(ww, ww.max(cw * 0.86), old * 0.6);
        aw -= old * 0.18;
        th -= old * 0.22;
        rear *= 1.0 - old * 0.5;
        let grown: Cut = [cw, cd, ww, wd, hw, hd, rear.max(0.05), aw, ad, th, kn, cf, an];
        [cw, cd, ww, wd, hw, hd, rear, aw, ad, th, kn, cf, an] = std::array::from_fn(|i| lerp(young[i], grown[i], ripe));

        // ---- how long all of it is
        let long = lerp(1.0, match p.form { BodyForm::Broad => 0.95, BodyForm::Narrow => 1.05, _ => 1.0 }, ripe);
        let legs = lerp(5.9, lerp(14.0, by(14.0, 14.2), ripe), grow) * long * (1.0 + g(p.limb, -1.5, 1.5) * 0.04 * grow);
        let trunk = lerp(6.9, lerp(9.8, by(10.2, 9.5), ripe), grow);
        let arm = lerp(0.66, 1.0, grow) * long * lerp(1.0, by(1.05, 1.0), ripe);
        let neck = g(p.more.neck, -1.5, 1.5);
        let neck_h = lerp(0.12, lerp(0.34, by(0.42, 0.34), ripe), grow) * (1.0 + neck * 0.8 * grow).max(0.2);
        let neck_w = lerp(2.9, lerp(2.9, by(3.7, 2.9), ripe), grow) + build * 0.12 * masc + soft * 1.3 - neck * 0.08;
        let gap = fem * (match p.form { BodyForm::Narrow => 0.46, BodyForm::Full => 0.1, _ => 0.24 } - soft * 1.6 - thigh * 0.12).clamp(0.02, 0.6) + (1.0 - fem) * 0.06;
        // (as wide as the legs under them, at the least, and then what the gene makes of it)
        hw = hw.max(th * 2.0 + gap - 0.5 * fem - 0.24 * masc) + hips * by(0.2, 0.34) * ripe;
        let bust = fem * (0.95 + g(p.bust, -1.5, 1.7) * 0.32 + soft * 0.6 - if p.form == BodyForm::Narrow { 0.2 } else { 0.0 }).clamp(0.35, 1.55);
        // a child that is coming: from the third month one sees it
        let due = if ripe > 0.0 { between(0.18, 1.0, c.pregnant) * 3.1 } else { 0.0 };
        let head_w = 8.0 * (1.0 + g(p.face, -1.5, 1.5) * 0.024);
        let man_or = |a: f32, b: f32| lerp(0.0, by(a, b), ripe);
        Measure {
            age, male: man, form: p.form, grow, fem, masc, old, fat, soft, build,
            chest_w: cw, chest_d: cd, chest_h: 0.53 * trunk, waist_w: ww, waist_d: wd, waist_h: 0.18 * trunk, hips_w: hw, hips_d: hd, hips_h: 0.29 * trunk,
            rear, bust, pec: masc * (0.14 + build * 0.13 + soft * 0.5).clamp(0.04, 0.6),
            belly: soft * lerp(2.0, by(2.76, 1.92), ripe) + old * 0.12 + (1.0 - grow) * 0.22 + due,
            arm_w: aw, arm_d: ad, upper: 5.0 * arm, lower: 4.6 * arm,
            leg_w: th, leg_d: th * 0.98, knee_w: kn, shin_w: cf, ankle_w: an, thigh: legs * 0.46, shin: legs * 0.54,
            // (the leg narrows on its outer side: the knees stand in under the hips)
            leg_x: th / 2.0 + gap / 2.0, knee_x: -(th - kn).max(0.0) * 0.31,
            neck_h, neck_w, head_w, cheek_w: head_w * (1.0 + g(p.cheek, -1.5, 1.5) * 0.012),
            chin_w: (head_w * 0.985 + g(p.jaw, -1.5, 1.5) * 0.24 * lerp(0.4, 1.0, grow) + soft * 0.5 + man_or(0.05, -0.03)).clamp(6.9, 8.5),
            chin_z: g(p.more.chin, -1.5, 1.5) * 0.16 * grow + man_or(0.05, 0.0),
            foot: lerp(3.3, lerp(4.3, by(4.6, 4.2), ripe), grow) + (an - 3.1) * 0.6,
        }
    }
    pub fn leg(&self) -> f32 {
        self.thigh + self.shin
    }
    pub fn trunk(&self) -> f32 {
        self.chest_h + self.waist_h + self.hips_h
    }
    /// All of them, from the soles to the crown.
    pub fn total(&self) -> f32 {
        self.leg() + self.trunk() + self.neck_h + 8.0
    }
    /// A foot: where the heel ends, the ball and the toes, how high it is at the instep and at the toes, how wide.
    pub fn foot(&self) -> Foot {
        let (l, b, k) = (self.foot, self.ankle_w * 0.55, lerp(0.8, 1.0, self.grow));
        Foot { heel: b, ball: b - l * 0.7, toe: b - l, high: 1.25 * k, low: 1.05 * k, wide: self.ankle_w * 1.02 }
    }
    /// How far up a hand turns on its arm, how long it is from there to the fingers, and they to their tips, and its size. (It is the arm's own end, until it closes on something.)
    pub fn hand(&self) -> Hand {
        use super::rings::{FINGERS, WRIST};
        let u = self.lower / 6.0;
        Hand { at: -(WRIST - 6.0) * u, palm: (FINGERS - WRIST) * u, first: (11.4 - FINGERS) * u, last: 0.6 * u, wide: self.arm_w * 0.92, deep: self.arm_d * 0.92 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub heel: f32,
    pub ball: f32,
    pub toe: f32,
    pub high: f32,
    pub low: f32,
    pub wide: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub at: f32,
    pub palm: f32,
    pub first: f32,
    pub last: f32,
    pub wide: f32,
    pub deep: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::{Genome, Population, HUMAN};
    use crate::rng::Rng;

    fn someone(male: bool, seed: u64) -> Pheno {
        Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(seed)))
    }

    /// Each gene moves the measure it is named for, one way and by enough to be seen, and hardly anything else.
    #[test]
    fn a_gene_does_what_it_is_named_for() {
        let c = Condition { age: 27.0, fat: 0.35, muscle: 0.4, pregnant: 0.0 };
        type Set = fn(&mut Pheno, f32);
        type Get = fn(&Measure) -> f32;
        let all: [(&str, Set, Get, f32); 10] = [
            ("shoulders", |p, v| p.shoulder = v, |m| m.chest_w, 0.5), ("a waist", |p, v| p.waist = v, |m| m.waist_w, 0.4), ("hips", |p, v| p.hip = v, |m| m.hips_w, 0.4), ("a seat", |p, v| p.seat = v, |m| m.rear, 0.15),
            ("thighs", |p, v| p.more.thigh = v, |m| m.leg_w, 0.35), ("a neck", |p, v| p.more.neck = v, |m| m.neck_h, 0.2), ("legs", |p, v| p.limb = v, |m| m.leg(), 1.0), ("a face", |p, v| p.face = v, |m| m.head_w, 0.35),
            ("a jaw", |p, v| p.jaw = v, |m| m.chin_w, 0.3), ("a chin", |p, v| p.more.chin = v, |m| m.chin_z, 0.25),
        ];
        for (male, seed) in [(false, 3), (true, 4), (false, 9)] {
            for (what, set, get, least) in all {
                let at = |v: f32| { let mut p = someone(male, seed); (p.hip, p.more.thigh) = (0.0, 0.0); set(&mut p, v); get(&Measure::of(&p, &c)) };
                assert!(at(1.8) - at(-1.8) > least * if male && what == "hips" { 0.6 } else if male && what == "a seat" { 0.4 } else { 1.0 }, "{what}: {} and {}", at(-1.8), at(1.8));
            }
        }
        let bust = |v: f32| Measure::of(&Pheno { bust: v, ..someone(false, 5) }, &c).bust;
        assert!(bust(1.8) - bust(-1.8) > 0.4);
    }

    /// Boys and girls have one and the same body until they are eighteen, and none of what their genes will make of it shows before.
    #[test]
    fn a_child_has_the_body_of_a_child() {
        for seed in 0..40 {
            let (girl, boy) = (someone(false, seed), someone(true, seed + 100));
            for age in [0.4, 3.0, 7.0, 11.0, 14.0, 16.0, 17.95] {
                for p in [&girl, &boy] {
                    let m = Measure::of(p, &Condition { age, fat: 0.35, muscle: 0.4, pregnant: 1.0 });
                    assert!(m.bust == 0.0 && m.pec == 0.0 && m.fem == 0.0 && m.masc == 0.0 && m.rear < 0.17, "{age}: {m:?}");
                    assert!(m.hips_w / m.waist_w < 1.08 && m.chest_w / m.waist_w < 1.05, "straight sides at {age}");
                    let q = Measure::of(&boy, &Condition { age, fat: 0.35, muscle: 0.4, pregnant: 0.0 });
                    assert!((m.hips_w - q.hips_w).abs() < 1e-4 && (m.leg_w - q.leg_w).abs() < 1e-4 && (m.trunk() - q.trunk()).abs() < 1e-4);
                }
            }
            let baby = Measure::of(&girl, &Condition { age: 0.5, fat: 0.35, muscle: 0.4, pregnant: 0.0 });
            let grown = Measure::of(&girl, &Condition { age: 25.0, fat: 0.35, muscle: 0.4, pregnant: 0.0 });
            assert!(8.0 / baby.total() > 0.35 && (3.6..4.4).contains(&(grown.total() / 8.0)), "heads: {} and {}", baby.total() / 8.0, grown.total() / 8.0);
        }
    }

    /// How grown women are built was looked at and chosen, line by line: a narrow waist, wide hips over full thighs, straight legs and a trunk that is short. It is not to be changed back in
    /// passing, whatever else is changed here. And each of the five cuts can be told from the others.
    #[test]
    fn grown_people_have_the_bodies_they_were_given() {
        let c = Condition { age: 26.0, fat: 0.35, muscle: 0.4, pregnant: 0.0 };
        let plain = |male: bool, form: BodyForm| Pheno { form, limb: 0.0, hip: 0.0, waist: 0.0, bust: 0.0, seat: 0.0, shoulder: 0.0, frame: 0.0, face: 0.0, jaw: 0.0, more: Default::default(), ..someone(male, 21) };
        for form in BodyForm::ALL {
            let (she, he) = (Measure::of(&plain(false, form), &c), Measure::of(&plain(true, form), &c));
            assert!(she.hips_w > she.waist_w * 1.30 && she.hips_w > she.chest_w * 1.25 && she.leg_w > she.knee_w * 1.15 && she.rear >= 0.5, "{form:?}: {she:?}");
            assert!(he.chest_w > he.waist_w && he.hips_w < he.chest_w * 1.06 && he.hips_w < she.hips_w, "{form:?}: {he:?}");
            assert!((0.42..0.47).contains(&(she.leg() / she.total())), "legs: {}", she.leg() / she.total());
        }
        let of = |f: BodyForm| Measure::of(&plain(false, f), &c);
        assert!(of(BodyForm::Full).hips_w > of(BodyForm::Slim).hips_w + 0.4 && of(BodyForm::Narrow).hips_w < of(BodyForm::Slim).hips_w - 0.4 && of(BodyForm::Broad).chest_w > of(BodyForm::Classic).chest_w + 0.5);
        // a child that is coming is seen in front, and from a certain month
        let with = |v: f32| Measure::of(&plain(false, BodyForm::Slim), &Condition { pregnant: v, ..c }).belly;
        assert!(with(0.1) < 0.05 && with(0.5) > 0.4 && with(1.0) > 2.5);
    }
}
