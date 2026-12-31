//! How a people holds itself, and how a body runs, leaps and lands that was born.
//!
//! A forager off the tide goes bent and wary, a courtier as if watched, whoever grew up in the snow a little wide, on knees that give. It is laid over whatever they do and whatever they
//! feel: a few degrees each, and it is why one knows from the far end of a street who is coming. Children have none of it yet. (What was put together moves by what it is put together out
//! of: `servo`.)

use super::affect::Affect;
use super::{ease, Drive, Stance, Style};
use crate::body::folk::cut::Custom;
use crate::body::shape::Shape;

/// Degrees, but for the last four: those are shares of what is usual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing {
    /// bent forward from the hips; the chest, sunk (or, below nought, open); the chin, down; the arms, held out from the sides
    pub lean: f32,
    pub chest: f32,
    pub head: f32,
    pub arms: f32,
    /// how far the knees give, texels
    pub knees: f32,
    /// how far the hips go out, how near one line the feet are put, how much the arms swing
    pub hips: f32,
    pub narrow: f32,
    pub swing: f32,
    /// running: 1 thrown forward with the arms left behind .. 0 driving with them
    pub light: f32,
    /// whose body it is: a woman's, a man's, and how far it is grown
    pub fem: f32,
    pub grown: f32,
    pub grow: f32,
}
impl Default for Bearing {
    fn default() -> Bearing {
        Bearing { lean: 0.0, chest: 0.0, head: 0.0, arms: 0.0, knees: 0.0, hips: 1.0, narrow: 0.0, swing: 1.0, light: 0.0, fem: 0.0, grown: 1.0, grow: 1.0 }
    }
}

/// The way of each of them.
pub fn of(s: &Shape, seed: u64) -> Bearing {
    let Some(b) = &s.born else { return Bearing::default() };
    let m = &b.stand.m;
    let q = |lean: f32, chest: f32, head: f32, arms: f32, knees: f32, hips: f32, narrow: f32, swing: f32| Bearing { lean, chest, head, arms, knees, hips, narrow, swing, ..Bearing::default() };
    let own = match Custom::of(b.custom) {
        Custom::Hearth => q(0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.4, 1.05),
        Custom::Crown => q(-1.1, -4.0, -4.0, -1.0, 0.0, 1.05, 0.75, 0.6),
        Custom::Kuro => q(1.1, 0.0, 2.3, -1.0, 0.0, 0.85, 0.6, 0.7),
        Custom::Grau => q(1.7, 1.7, 1.7, 3.0, 0.0, 0.8, 0.25, 0.9),
        Custom::Yuki => q(1.1, -1.1, 0.0, 5.0, 0.35, 0.8, 0.35, 1.0),
        Custom::Deep => q(3.4, 2.3, 1.1, 5.5, 0.35, 0.7, 0.1, 0.95),
        Custom::Salt => q(6.0, 3.4, 2.3, 3.0, 0.8, 0.7, 0.2, 0.7),
        Custom::Ossu => q(-1.1, -2.8, -2.3, 1.7, 0.0, 1.2, 0.6, 0.85),
        Custom::Stock => q(2.6, 4.0, 6.0, -2.0, 0.3, 0.6, 0.3, 0.35),
        Custom::Elder => q(-1.1, -3.4, -1.8, 1.0, 0.0, 0.8, 0.7, 0.45),
        Custom::Wild => q(1.7, 0.0, -1.0, 2.3, 0.55, 1.15, 0.6, 1.0),
        Custom::Metro | Custom::None => q(1.1, -1.1, 0.0, 0.0, 0.0, 1.0, 0.45, 1.0),
    };
    let grown = m.fem.max(m.masc);
    // (nearly every woman runs like that, and a man or a child now and then)
    let dice = crate::rng::hash01(seed, &[0xBEA2]);
    let light = if m.fem > 0.5 { if dice < 0.82 { 1.0 } else { 0.25 } } else if dice < 0.12 { 0.6 } else { 0.0 };
    Bearing { light, fem: m.fem, grown, grow: m.grow, ..own }
}

impl Bearing {
    /// Lay it over how they walk and how they feel. `still`: 1 standing about .. 0 on the move.
    pub fn lay(&self, a: &mut Affect, g: &mut Style, still: f32) {
        let k = self.grow * self.grow;
        a.curl += (self.lean * 0.7 + self.chest * 0.6) * k;
        a.open -= self.chest * k;
        a.nod += self.head * 0.8 * k;
        a.sag += self.knees * still * k;
        // (hips are wide, and the arms hang clear of them)
        a.out += (self.arms + 2.4 * self.fem) * k * (0.5 + 0.5 * still);
        // (a child goes like a child, whichever it is)
        g.sway = 0.5 + (g.sway * self.hips - 0.5) * self.grown;
        g.width = (1.0 + (g.width - 1.0) * self.grown) * (1.0 - 0.18 * self.narrow * self.fem);
        g.bounce *= 1.0 + 0.45 * (1.0 - self.grown);
        g.swing *= 1.0 + (self.swing - 1.0) * k;
    }
    /// Running as light as that: how an arm is carried, and how far they are thrown forward. `sw`: where that arm is in its swing, 1 ahead .. -1 behind.
    pub fn run(&self, run: f32, afraid: f32, sw: f32, [abd, fwd, elbow]: [f32; 3]) -> [f32; 3] {
        let k = self.flies(run, afraid);
        let to = |a: f32, b: f32| a + (b - a) * k;
        [to(abd, 19.0), to(fwd, -37.0 + 11.0 * sw), to(elbow, 16.0 + 11.0 * sw.max(0.0))]
    }
    /// (whoever runs for their life has no time for it)
    pub fn flies(&self, run: f32, afraid: f32) -> f32 {
        run * self.light * 0.9 * (1.0 - ((afraid - 0.45) / 0.25).clamp(0.0, 1.0))
    }
}

/// Coming down: the knees give, the arms go out, and they are up again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Land {
    /// how fast they were falling, metres a second, as long as they fall
    drop: f32,
    aloft: bool,
    /// how much of the landing is left in them, 0..1
    pub k: f32,
}
impl Land {
    pub fn step(&mut self, d: &Drive, dt: f32) {
        let falls = d.stance == Stance::Fall || d.stance == Stance::Stand && d.vel.y < -2.6;
        if falls {
            self.drop = self.drop.max(-d.vel.y);
        } else if std::mem::take(&mut self.aloft) && matches!(d.stance, Stance::Stand | Stance::Crouch) && self.drop > 2.6 {
            self.k = (self.drop / 11.0).clamp(0.15, 1.0);
        }
        if !falls { self.drop = 0.0; }
        self.aloft = falls;
        self.k *= (-dt * if self.k > 0.5 { 4.5 } else { 7.0 }).exp();
        if self.k < 0.01 { self.k = 0.0; }
    }
    /// At its deepest a moment after they touch the ground.
    pub fn give(&self) -> f32 {
        ease(self.k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    use crate::rng::Rng;

    fn shape(custom: u8, male: bool, age: f32) -> Shape {
        let mut l = PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(3))));
        (l.outfit.custom, l.cond.age) = (custom, age);
        build(&l).shape
    }
    /// No two peoples hold themselves alike, and children have none of it.
    #[test]
    fn one_knows_them_by_their_bearing() {
        let laid = |c: u8, age: f32| { let (mut a, mut g) = (Affect::default(), Style::default()); of(&shape(c, false, age), 5).lay(&mut a, &mut g, 1.0); [a.curl, a.open, a.nod, a.out, a.sag * 6.0, g.sway * 8.0, g.width * 8.0, g.swing * 8.0] };
        let all: Vec<[f32; 8]> = (1..=9).map(|c| laid(c, 28.0)).collect();
        for i in 0..9 { for j in 0..i { let d: f32 = all[i].iter().zip(&all[j]).map(|(a, b)| (a - b).abs()).sum(); assert!(d > 1.6, "{i} and {j}: {d}"); } }
        for c in 1..=9 { let q = laid(c, 5.0); assert!(q[..5].iter().all(|v| v.abs() < 1.0), "{c}: {q:?}"); }
        let (girl, boy) = (of(&shape(1, false, 9.0), 5), of(&shape(1, true, 9.0), 5));
        assert_eq!((girl.fem, girl.grown), (boy.fem, boy.grown), "and a girl goes no other way than a boy");
    }
    /// Whoever comes down hard goes further into their knees than whoever steps off a kerb, and is up again within a second or two.
    #[test]
    fn landing() {
        let ground = |_: f32, _: f32, _: f32| (0.0, glam::Vec3::Y);
        let deep = |v: f32| {
            let mut l = Land::default();
            let mut most = 0.0f32;
            for i in 0..150 { l.step(&Drive { vel: glam::Vec3::new(0.0, if i < 10 { -v } else { 0.0 }, 0.0), stance: if i < 10 { Stance::Fall } else { Stance::Stand }, ..Drive::still(&ground) }, 1.0 / 60.0); most = most.max(l.k); }
            assert_eq!(l.k, 0.0, "they stay down");
            most
        };
        assert!(deep(9.0) > deep(4.0) && deep(4.0) > 0.2 && deep(1.0) == 0.0);
    }
}
