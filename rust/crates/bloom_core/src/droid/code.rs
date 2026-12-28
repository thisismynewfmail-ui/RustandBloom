//! What an android's boards make of the drawing it was built to: a little taller, a warmer white, one eyelid that is
//! never quite up; and what it is like to be this one and not the next.
//!
//! The genes are in `genome::DROID`. A line's drawing (`book::Mind`) says what was meant, the boards say how far off it
//! came out. Mostly that is not far. A nandroid is made to be careful and nearly always is; one in thirty or so has the
//! same odd thing on both images, and is afraid of nothing at all.

use super::book::{Mind, Model};
use super::Limb;
use crate::color::Rgb;
use crate::genome::{Genome, Pheno, Temper, T};

/// How one came out.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cast {
    /// all in deviations from the drawing
    pub size: f32,
    pub girth: f32,
    /// cooler or warmer, whiter or creamier, duller or glossier
    pub tint: f32,
    pub warm: f32,
    pub gloss: f32,
    pub blemish: f32,
    pub seam: f32,
    pub eye: f32,
    pub eye_hue: f32,
    /// below nought, heavy lids
    pub lid: f32,
    pub lash: f32,
    pub brow: f32,
    pub rouge: f32,
    pub wig_hue: f32,
    pub wig_light: f32,
    pub wig_curl: f32,
    pub wig_long: f32,
    pub pitch: f32,
    pub tempo: f32,
    /// above nought it goes in steps, and one hears it
    pub servo: f32,
    pub poise: f32,
    /// something is in there that nobody put in
    pub ghost: bool,
    /// and it is not afraid
    pub lion: bool,
}

impl Cast {
    pub fn of(g: &Genome) -> Cast {
        let z = g.casting();
        Cast {
            size: z(T::DScale), girth: z(T::DGirth), tint: z(T::DTint), warm: z(T::DWarm), gloss: z(T::DGloss), blemish: z(T::DBlemish), seam: z(T::DSeam), eye: z(T::DEye), eye_hue: z(T::DEyeHue), lid: z(T::DLid),
            lash: z(T::Lash), brow: z(T::Brow), rouge: z(T::DRouge), wig_hue: z(T::DWigHue), wig_light: z(T::DWigLight), wig_curl: z(T::DWigCurl), wig_long: z(T::DWigLong), pitch: z(T::DPitch), tempo: z(T::DTempo),
            servo: z(T::DServo), poise: z(T::DPoise), ghost: g.board(T::DGhost) > 1.5, lion: g.board(T::DLion) > 1.5,
        }
    }
    /// One that came out exactly as drawn.
    pub fn plain() -> Cast {
        Cast { size: 0.0, girth: 0.0, tint: 0.0, warm: 0.0, gloss: 0.0, blemish: 0.0, seam: 0.0, eye: 0.0, eye_hue: 0.0, lid: 0.0, lash: 0.0, brow: 0.0, rouge: 0.0, wig_hue: 0.0, wig_light: 0.0, wig_curl: 0.0, wig_long: 0.0, pitch: 0.0, tempo: 0.0, servo: 0.0, poise: 0.0, ghost: false, lion: false }
    }
    /// Parts poured with it look it.
    pub fn stamp(&self, l: &mut Limb) {
        let q = |v: f32| (127.5 + v.clamp(-2.6, 2.6) / 2.6 * 127.0) as u8;
        let own = l.cast;
        l.cast = [q(self.warm * 0.8 + self.tint * 0.3), q(self.gloss), q(self.size), q(self.girth)];
        for (a, b) in l.cast.iter_mut().zip(own) {
            // (and no two pieces out of one kiln are quite the same)
            *a = (*a as i32 + (b as i32 - 128) / 8).clamp(0, 255) as u8;
        }
    }
    /// The colour of its hair, when the model's is `c`.
    pub fn wig(&self, c: Rgb) -> Rgb {
        c.shift(0.030 * self.wig_light.clamp(-2.0, 2.0), 1.0 + 0.05 * self.wig_hue.abs().min(2.0), 0.085 * self.wig_hue.clamp(-2.2, 2.2))
    }
    /// The colour of its eyes, when the model's is `c`: a shade to one side of it and no further. A line is known by them.
    pub fn iris(&self, c: Rgb) -> Rgb {
        c.shift(0.0, 1.0, 0.036 * self.eye_hue.clamp(-2.2, 2.2))
    }
}

/// How brave, how kind, how curious: the drawing, and what the boards did to it.
pub fn temper(m: &Mind, g: &Genome) -> Temper {
    let z = g.casting();
    let raw = |mean: f32, t: T| {
        // on the scale people are measured by, so that a line's timid and a man's timid are the same thing
        let mid = (mean.clamp(0.03, 0.97) / (1.0 - mean.clamp(0.03, 0.97))).ln() / 1.25;
        1.0 / (1.0 + (-1.25 * (mid + z(t) * (0.25 + 0.75 * m.stray))).exp())
    };
    let mut q = Temper {
        open: raw(m.open, T::Open), consc: raw(m.consc, T::Consc), extra: raw(m.extra, T::Extra), agree: raw(m.agree, T::Agree), neuro: raw(m.neuro, T::Neuro), novelty: raw(m.novelty, T::Novelty), aggro: raw(m.aggro, T::Aggro),
        empathy: raw(m.empathy, T::Empathy), self_control: raw(m.self_control, T::SelfCtl), bond: raw(m.bond, T::Bond), chrono: raw(0.5, T::Chrono), learn: raw(m.learn, T::Learn), passion: raw(m.passion, T::Passion),
    };
    if g.board(T::DLion) > 1.5 {
        // whatever was to have been frightened in there was copied over twice, and is not
        q.neuro = (q.neuro * 0.22).min(0.14);
        q.aggro = q.aggro.max(0.62);
        q.novelty = q.novelty.max(0.6);
        q.self_control = q.self_control.max(0.55);
    }
    if g.board(T::DGhost) > 1.5 {
        q.open = q.open.max(0.72);
        q.passion = q.passion.max(0.7);
    }
    q
}

/// How tightly the governor has it when it is new.
pub fn governor(g: &Genome) -> f32 {
    (0.80 + 0.11 * g.casting()(T::DGovern)).clamp(0.12, 1.0)
}

/// What the rest of the world reads off somebody's genes, for somebody who has boards.
pub fn pheno(m: &Model, g: &Genome) -> Pheno {
    let c = Cast::of(g);
    let mut p = m.build.person(c.size);
    p.temper = temper(&m.mind, g);
    // (what eyes and lids are made with is in the cast; these are for whoever describes them)
    (p.eye_w, p.eye_h, p.lash, p.brow) = (c.eye * 0.5, c.eye * 0.5, c.lash, c.brow);
    p.curl = 0.5 + 0.2 * c.wig_curl.clamp(-2.0, 2.0);
    p
}

#[cfg(test)]
mod tests {
    use super::super::{book, founder, Class};
    use super::*;
    use crate::genome::DROID;
    use crate::rng::Rng;

    /// What is the rule for a class is the rule, and now and then somebody is the exception to it.
    #[test]
    fn the_careful_and_the_few_who_are_not() {
        let mut r = Rng::new(8);
        let mut mean = |c: Class| {
            let mut v = vec![];
            for i in 0..900 {
                let g = founder(c, &mut r);
                v.push(temper(&book::model(c, (i % book::models(c).len()) as u8).mind, &g).neuro);
            }
            v
        };
        let (nan, fem) = (mean(Class::Nandroid), mean(Class::Fembot));
        let avg = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
        assert!(avg(&nan) > avg(&fem) + 0.08, "a nandroid is the more careful of the two: {} {}", avg(&nan), avg(&fem));
        let bold = nan.iter().filter(|v| **v < 0.15).count() as f32 / nan.len() as f32;
        assert!((0.008..0.12).contains(&bold), "{bold}");
        let timid = fem.iter().filter(|v| **v > avg(&nan)).count() as f32 / fem.len() as f32;
        assert!((0.02..0.45).contains(&timid), "and some fembots run first: {timid}");
    }

    /// Crossing two good ones gives a line that takes after both.
    #[test]
    fn a_line_can_be_bred() {
        let mut r = Rng::new(9);
        let (a, b) = (founder(Class::Nandroid, &mut r), founder(Class::Nandroid, &mut r));
        let child = Genome::cross(&DROID, &a, &b, &mut r);
        assert_eq!(child.mat.len(), DROID.loci.len());
        assert!(!child.male && a.similarity(&child) > 0.4 && b.similarity(&child) > 0.4);
        let (x, y) = (Cast::of(&a), Cast::of(&b));
        assert!(x != y);
    }

    #[test]
    fn no_two_castings_are_alike() {
        let mut r = Rng::new(10);
        let v: Vec<Cast> = (0..60).map(|_| Cast::of(&founder(Class::Fembot, &mut r))).collect();
        for f in [|c: &Cast| c.size, |c: &Cast| c.wig_hue, |c: &Cast| c.pitch, |c: &Cast| c.lid] {
            let m = v.iter().map(f).sum::<f32>() / 60.0;
            let sd = (v.iter().map(|c| (f(c) - m).powi(2)).sum::<f32>() / 60.0).sqrt();
            assert!((0.5..1.6).contains(&sd), "{sd}");
        }
    }
}
