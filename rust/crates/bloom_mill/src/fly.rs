//! What flies about: sparks, steam, drops of oil, drops of iron. Each sets out once and is never touched again: where it is so long
//! after, how large and in what colour, follows from the few numbers it was born with ([`Born`]). So whoever draws it needs them only once
//! (the card works out the rest by itself, `mill_air.gdshaderinc`), and a picture of any moment can be made without the ones before it.
//!
//! There is one table ([`Stuff::flight`]) for the game and for the pictures of this crate, and another for what each word of a score is mixed
//! from ([`Fx::made_of`]): whoever wants a spark to live longer changes a number here and nothing else.

use crate::dice::{at, stir};
use crate::draw::Mote;
use crate::kit::across;
use crate::rig::{Rig, Spot};
use crate::score::{Emit, Fx, Score};
use glam::Vec3;

/// What there is in the air.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Stuff { Spark, Jump, Slag, Stream, Splash, Steam, Smoke, Flame, Ember, Oil, Coolant, Water, Shard, Dust, Bolt, Pool, Murk, /** a tongue as high as somebody */ Blaze }
pub const STUFFS: usize = Stuff::Blaze as usize + 1;
/// A fire of which there is so much ([`Emit::much`]) is no fire in a grate any more: it stands in a door through which one could walk, and its tongues are large and few.
pub const BLAZES: f32 = 4.0;

/// What becomes of a thing once it is on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sort {
    /// drawn out along its way; it comes off the floor twice, and then lies there
    Streak,
    /// the same, and it stays where it lands, as a blot
    Drop,
    /// it tumbles, comes off the floor, and lies
    Chip,
    /// as long as the way to the one that came after it: a row of them is one stream
    Thread,
    /// it goes nowhere: lightning, from here to there
    Rod,
    /// a breath of something: it grows, is slowed down, and hangs, under the roof if there is one
    Puff,
    /// the same, hot: white, yellow, red, gone
    Flame,
    /// it lies on the floor and spreads
    Flat,
}

/// How a kind of thing flies, and what it looks like while it does.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub sort: Sort,
    /// how fast they set out, least and most, and how wide the cone is (0 a line, 1 half a sphere)
    pub fast: [f32; 2],
    pub wide: f32,
    /// what pulls them down (metres a second, a second; steam rises), and how soon the air has stopped them
    pub fall: f32,
    pub drag: f32,
    pub life: [f32; 2],
    /// how thick at first and at last, in metres from the middle out
    pub size: [f32; 2],
    /// its colour at first and at last, for what is seen by the light that falls on it
    pub from: [f32; 3],
    pub to: [f32; 3],
    /// how hot it is at first and at last ([`GLOWS`]), for what is seen by its own; nought and nought: it does not shine
    pub hot: [f32; 2],
    /// how solid it is
    pub solid: f32,
    /// how long a streak it draws, in seconds of its way
    pub streak: f32,
    /// how much of its speed it has after it has come off the floor, upward and along
    pub keep: [f32; 2],
    /// how far it strays from its way, in metres a second
    pub stray: f32,
}
const F: Flight = Flight { sort: Sort::Streak, fast: [1.0, 3.0], wide: 0.3, fall: 9.8, drag: 0.6, life: [0.3, 0.8], size: [0.012, 0.006], from: [0.05, 0.034, 0.030], to: [0.05, 0.034, 0.030], hot: [1.0, 0.3], solid: 1.0, streak: 0.030, keep: [0.34, 0.6], stray: 0.0 };
/// What iron glows like as it cools, a step at a time: white, yellow, orange, red, a dull red, and then it only looks burnt. Everything hot in the works has its colour
/// from here. (Linear light: one is as bright as a screen can show.)
pub const GLOWS: [[f32; 3]; 8] = [[0.05, 0.034, 0.030], [0.17, 0.016, 0.006], [0.55, 0.036, 0.005], [1.20, 0.105, 0.008], [1.85, 0.235, 0.016], [2.35, 0.43, 0.038], [2.75, 0.74, 0.115], [3.10, 1.55, 0.58]];
/// And what current burns like.
pub const ARC: [f32; 3] = [2.0, 3.0, 5.2];
/// How something looks that is so hot, 0..1.
pub fn glows(h: f32) -> [f32; 3] {
    GLOWS[((h * 8.0) as usize).min(7)]
}

impl Stuff {
    pub const ALL: [Stuff; STUFFS] = [Stuff::Spark, Stuff::Jump, Stuff::Slag, Stuff::Stream, Stuff::Splash, Stuff::Steam, Stuff::Smoke, Stuff::Flame, Stuff::Ember, Stuff::Oil, Stuff::Coolant, Stuff::Water, Stuff::Shard, Stuff::Dust, Stuff::Bolt, Stuff::Pool, Stuff::Murk, Stuff::Blaze];
    pub const fn flight(self) -> Flight {
        match self {
            // a grinder's: thin, fast, gone; white to begin with
            Stuff::Spark => Flight { fast: [4.0, 10.5], wide: 0.17, drag: 1.5, life: [0.22, 0.85], size: [0.0058, 0.0034], hot: [1.0, 0.42], streak: 0.026, keep: [0.36, 0.62], ..F },
            // what jumps off a weld
            Stuff::Jump => Flight { fast: [1.0, 4.6], wide: 0.85, drag: 0.8, life: [0.14, 0.6], size: [0.0062, 0.0036], hot: [1.12, 0.36], streak: 0.022, ..F },
            // iron that has got away: it falls, jumps, lies there and goes dark
            Stuff::Slag => Flight { fast: [0.6, 3.4], wide: 0.65, drag: 0.15, life: [1.2, 3.4], size: [0.0135, 0.0105], hot: [1.0, 0.0], streak: 0.018, keep: [0.30, 0.45], ..F },
            Stuff::Stream => Flight { sort: Sort::Thread, fast: [0.65, 0.75], wide: 0.0, drag: 0.0, life: [2.2, 2.2], size: [0.062, 0.030], hot: [0.90, 0.72], streak: 0.0, keep: [0.0, 0.0], stray: 0.03, ..F },
            // where a pour goes in
            Stuff::Splash => Flight { fast: [0.9, 3.0], wide: 0.75, drag: 0.2, life: [0.35, 1.0], size: [0.0105, 0.0060], hot: [0.95, 0.38], streak: 0.020, keep: [0.25, 0.5], ..F },
            Stuff::Steam => Flight { sort: Sort::Puff, fast: [2.2, 5.6], wide: 0.20, fall: -1.15, drag: 4.2, life: [0.8, 2.6], size: [0.045, 0.34], from: [0.62, 0.60, 0.57], to: [0.42, 0.41, 0.40], hot: [0.0; 2], solid: 0.30, streak: 0.0, stray: 0.16, ..F },
            Stuff::Smoke => Flight { sort: Sort::Puff, fast: [0.3, 0.9], wide: 0.35, fall: -1.0, drag: 1.1, life: [3.0, 7.0], size: [0.10, 0.72], from: [0.085, 0.078, 0.074], to: [0.050, 0.046, 0.045], hot: [0.0; 2], solid: 0.52, streak: 0.0, stray: 0.14, ..F },
            Stuff::Flame => Flight { sort: Sort::Flame, fast: [0.8, 2.0], wide: 0.20, fall: -3.6, drag: 1.7, life: [0.22, 0.62], size: [0.100, 0.034], hot: [1.03, 0.34], solid: 0.56, streak: 0.0, stray: 0.25, ..F },
            Stuff::Blaze => Flight { sort: Sort::Flame, fast: [1.3, 3.0], wide: 0.20, fall: -4.4, drag: 1.25, life: [0.42, 0.95], size: [0.20, 0.055], hot: [1.03, 0.30], solid: 0.60, streak: 0.0, stray: 0.55, ..F },
            Stuff::Ember => Flight { fast: [0.3, 1.5], wide: 0.85, fall: -0.95, drag: 0.85, life: [1.6, 4.4], size: [0.0078, 0.0042], hot: [0.80, 0.30], streak: 0.020, stray: 0.55, ..F },
            // it drips black and leaves a pool
            Stuff::Oil => Flight { sort: Sort::Drop, fast: [0.02, 0.35], wide: 0.35, drag: 0.1, life: [1.6, 2.6], size: [0.0115, 0.0095], from: [0.030, 0.024, 0.024], to: [0.022, 0.018, 0.019], hot: [0.0; 2], streak: 0.030, keep: [0.0, 0.0], ..F },
            Stuff::Coolant => Flight { sort: Sort::Drop, fast: [0.3, 1.6], wide: 0.26, drag: 0.2, life: [1.2, 2.0], size: [0.0085, 0.0062], from: [0.50, 0.80, 0.72], to: [0.34, 0.55, 0.50], hot: [0.0; 2], streak: 0.028, keep: [0.0, 0.0], ..F },
            Stuff::Water => Flight { sort: Sort::Drop, fast: [1.6, 4.0], wide: 0.16, drag: 0.4, life: [0.5, 1.0], size: [0.0065, 0.0050], from: [0.42, 0.48, 0.52], to: [0.30, 0.35, 0.38], hot: [0.0; 2], solid: 0.8, streak: 0.030, keep: [0.0, 0.0], ..F },
            Stuff::Shard => Flight { sort: Sort::Chip, fast: [1.0, 4.6], wide: 0.62, drag: 0.25, life: [1.6, 3.6], size: [0.019, 0.015], from: [0.50, 0.48, 0.46], to: [0.40, 0.38, 0.37], hot: [0.0; 2], streak: 0.0, keep: [0.30, 0.5], ..F },
            Stuff::Dust => Flight { sort: Sort::Puff, fast: [0.4, 1.7], wide: 0.95, fall: -0.02, drag: 2.4, life: [0.9, 2.6], size: [0.045, 0.30], from: [0.30, 0.23, 0.17], to: [0.22, 0.17, 0.13], hot: [0.0; 2], solid: 0.32, streak: 0.0, stray: 0.05, ..F },
            Stuff::Bolt => Flight { sort: Sort::Rod, fast: [0.0, 0.0], wide: 1.0, fall: 0.0, drag: 0.0, life: [0.045, 0.11], size: [0.0050, 0.0030], from: ARC, to: ARC, streak: 0.0, ..F },
            Stuff::Pool => Flight { sort: Sort::Flat, fast: [0.0, 0.0], wide: 0.0, fall: 0.0, drag: 0.0, life: [70.0, 95.0], size: [0.03, 0.45], from: [0.016, 0.013, 0.014], to: [0.016, 0.013, 0.014], hot: [0.0; 2], solid: 0.96, streak: 0.0, ..F },
            // what stands under a roof all day
            Stuff::Murk => Flight { sort: Sort::Puff, fast: [0.05, 0.3], wide: 1.0, fall: -0.20, drag: 0.9, life: [16.0, 30.0], size: [1.1, 2.6], from: [0.10, 0.088, 0.080], to: [0.075, 0.066, 0.060], hot: [0.0; 2], solid: 0.20, streak: 0.0, stray: 0.22, ..F },
        }
    }
    /// It goes with the clouds, and not with the hard things.
    pub const fn soft(self) -> bool {
        matches!(self.flight().sort, Sort::Puff | Sort::Flame)
    }
}

/// What it throws upon everything round it while it lasts: its colour, how strong, how far it reaches; and how unsteadily it burns, 0..1.
#[derive(Clone, Copy, Debug)]
pub struct Shines {
    pub hue: [f32; 3],
    pub power: f32,
    pub reach: f32,
    pub flicker: f32,
}
impl Fx {
    /// What a word of the score is mixed from: how many a second of each.
    pub const fn made_of(self) -> &'static [(Stuff, f32)] {
        match self {
            Fx::Sparks => &[(Stuff::Spark, 120.0)],
            Fx::Arc => &[(Stuff::Bolt, 34.0), (Stuff::Jump, 60.0), (Stuff::Smoke, 2.5)],
            Fx::Slag => &[(Stuff::Slag, 34.0)],
            Fx::Steam => &[(Stuff::Steam, 30.0)],
            Fx::Smoke => &[(Stuff::Smoke, 5.0)],
            Fx::Fire => &[(Stuff::Flame, 52.0), (Stuff::Ember, 5.0), (Stuff::Smoke, 2.2)],
            Fx::Embers => &[(Stuff::Ember, 13.0)],
            Fx::Oil => &[(Stuff::Oil, 9.0), (Stuff::Pool, 0.0)],
            Fx::Gush => &[(Stuff::Oil, 130.0), (Stuff::Pool, 0.0)],
            Fx::Coolant => &[(Stuff::Coolant, 48.0), (Stuff::Pool, 0.0), (Stuff::Steam, 2.0)],
            Fx::Shards => &[(Stuff::Shard, 36.0), (Stuff::Dust, 5.0)],
            Fx::Dust => &[(Stuff::Dust, 22.0)],
            Fx::Pour => &[(Stuff::Stream, 40.0), (Stuff::Splash, 34.0), (Stuff::Flame, 6.0), (Stuff::Smoke, 1.5)],
            Fx::Water => &[(Stuff::Water, 95.0), (Stuff::Pool, 0.0)],
            Fx::Crackle => &[(Stuff::Bolt, 60.0), (Stuff::Jump, 9.0)],
        }
    }
    /// How many come at once when it begins, over and above what comes all the while: a valve that is opened, a vein that is cut.
    const fn burst(self) -> f32 {
        match self { Fx::Steam => 14.0, Fx::Gush => 40.0, Fx::Shards | Fx::Dust => 6.0, Fx::Arc | Fx::Crackle => 3.0, _ => 0.0 }
    }
    pub const fn shines(self) -> Option<Shines> {
        const S: Shines = Shines { hue: [1.0, 0.42, 0.10], power: 1.4, reach: 5.0, flicker: 0.45 };
        Some(match self {
            Fx::Sparks => S,
            Fx::Arc => Shines { hue: [0.46, 0.74, 1.0], power: 2.6, reach: 7.5, flicker: 0.85 },
            Fx::Slag => Shines { hue: [1.0, 0.26, 0.04], power: 0.8, reach: 4.0, flicker: 0.2 },
            Fx::Fire => Shines { hue: [1.0, 0.36, 0.07], power: 1.7, reach: 7.0, flicker: 0.4 },
            Fx::Pour => Shines { hue: [1.0, 0.38, 0.08], power: 3.2, reach: 10.0, flicker: 0.15 },
            Fx::Crackle => Shines { hue: [0.46, 0.74, 1.0], power: 0.8, reach: 3.2, flicker: 0.95 },
            _ => return None,
        })
    }
}

/// What a thing was born with: all there is to say about it, ever.
#[derive(Clone, Copy, Debug)]
pub struct Born {
    pub what: Stuff,
    /// when, on the clock of whoever asked
    pub t: f32,
    pub at: Vec3,
    /// metres a second; of what goes nowhere, how far it reaches
    pub vel: Vec3,
    pub life: f32,
    pub size: [f32; 2],
    pub fall: f32,
    pub drag: f32,
    /// so long after that it touches the floor, or the roof
    pub hit: f32,
    /// which one it is, 0..1
    pub seed: f32,
}

/// Where a born thing is at some age, and what one sees of it.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub p: Vec3,
    /// the other end of it: where it was a moment ago
    pub q: Vec3,
    pub r: f32,
    /// how high it is for its width: what lies on the floor is flat
    pub flat: f32,
    pub c: [f32; 3],
    pub a: f32,
}

impl Born {
    /// So far it has gone, along the way it set out and down: (how much of its speed counts, how much of its fall).
    fn gone(&self, a: f32) -> (f32, f32) {
        let k = self.drag;
        if k > 0.02 { let e = (1.0 - (-k * a).exp()) / k; (e, (a - e) / k) } else { (a, a * a * 0.5) }
    }
    fn free(&self, a: f32) -> Vec3 {
        let (e, g) = self.gone(a);
        self.at + self.vel * e - Vec3::Y * self.fall * g
    }
    fn speed(&self, a: f32) -> Vec3 {
        self.vel * (-self.drag * a).exp() - Vec3::Y * self.fall * self.gone(a).0
    }
    /// How long it is on its way down to `y` (or up to it, if it rises); as long as it lives, if it never gets there.
    fn reaches(&self, y: f32) -> f32 {
        let down = if self.fall > 0.0 { 1.0 } else { -1.0 };
        let over = |a: f32| (self.free(a).y - y) * down;
        if over(self.life) >= 0.0 { return self.life; }
        // (first up, perhaps, and then down)
        let mut lo = 0.0;
        if self.vel.y * down > 0.0 && self.fall != 0.0 {
            let v = self.vel.y / self.fall;
            lo = if self.drag > 0.02 { (1.0 + self.drag * v).max(1.0).ln() / self.drag } else { v };
        }
        let mut lo = lo.min(self.life);
        if over(lo) <= 0.0 { return lo; }
        let mut hi = self.life;
        for _ in 0..14 {
            let m = (lo + hi) * 0.5;
            if over(m) > 0.0 { lo = m } else { hi = m }
        }
        hi
    }
    /// Where it is so long after it was born. (`mill_air.gdshaderinc` has the same, word for word.)
    pub fn place(&self, a: f32) -> (Vec3, bool) {
        let f = self.what.flight();
        let mut p = self.free(a.min(self.hit));
        let s = a - self.hit;
        if matches!(f.sort, Sort::Puff | Sort::Flame) {
            // it strays, and under a roof it creeps along it
            let turn = self.seed * 40.0;
            let go = f.stray * (a + 0.35 * a * a).min(a * 1.6);
            p.x += (turn + a * 1.7).sin() * go * 0.6 + (turn * 1.7 + a * 0.6).sin() * go * 0.4;
            p.z += (turn * 2.3 + a * 1.5).sin() * go * 0.6 + (turn * 0.7 + a * 0.7).sin() * go * 0.4;
            if s > 0.0 {
                let out = 1.5 * (1.0 - (-s * 0.45).exp()) * (f.stray * 4.0).min(1.0);
                p.x += turn.cos() * out;
                p.z += turn.sin() * out;
            }
            return (p, s > 0.0);
        }
        if f.stray > 0.0 {
            let turn = self.seed * 40.0;
            let go = f.stray * a / (1.0 + a * 0.5);
            p += Vec3::new((turn + a * 2.9).sin(), 0.4 * (turn * 1.3 + a * 2.1).sin(), (turn * 2.1 + a * 2.5).sin()) * go * 0.35;
        }
        if s <= 0.0 || f.keep[0] <= 0.0 { return (p, s > 0.0); }
        // it comes off the floor twice, and then it lies there
        let v = self.speed(self.hit);
        let g = self.fall.max(1.0);
        let (mut up, mut along, mut s) = (v.y.abs() * f.keep[0], Vec3::new(v.x, 0.0, v.z) * f.keep[1], s);
        for _ in 0..2 {
            let long = 2.0 * up / g;
            if s < long { return (p + along * s + Vec3::Y * (up * s - 0.5 * g * s * s), false); }
            p += along * long;
            s -= long;
            up *= f.keep[0];
            along *= f.keep[1];
        }
        (p + along * 0.12 * (1.0 - (-s * 8.0).exp()), true)
    }
    /// What one sees of it so long after it was born, or nothing.
    pub fn seen(&self, a: f32) -> Option<Seen> {
        if a < 0.0 || a >= self.life { return None; }
        let f = self.what.flight();
        let u = a / self.life;
        let grown = |k: f32| self.size[0] + (self.size[1] - self.size[0]) * k;
        // its own light, or the colour it is seen in
        let cools = |k: f32| f.hot[0] + (f.hot[1] - f.hot[0]) * k;
        let mix = |k: f32| { let h = cools(k); if f.hot[0] <= 0.0 { [0, 1, 2].map(|i| f.from[i] + (f.to[i] - f.from[i]) * k) } else if h > 1.04 { ARC.map(|c| c * 0.7) } else { glows(h) } };
        Some(match f.sort {
            Sort::Thread => {
                // from where it is to where the next one is
                let step = self.size[1];
                if a > self.hit + step { return None; }
                let (p, q) = (self.place(a.min(self.hit)).0, self.place((a - step).max(0.0)).0);
                let v = self.speed(a.min(self.hit)).length().max(0.1);
                let r = self.size[0] * (self.vel.length().max(0.2) / v).sqrt();
                let k = (self.seed * 7.0).fract() * 0.3;
                Seen { p, q, r, flat: 1.0, c: mix((a / self.hit.max(0.1) + k).min(1.0)), a: 1.0 }
            }
            Sort::Rod => Seen { p: self.at, q: self.at + self.vel, r: grown(u), flat: 1.0, c: ARC.map(|c| c * (1.0 - 0.5 * u)), a: 1.0 },
            Sort::Puff => {
                // (it is there at once, and goes little by little)
                let (p, _) = self.place(a);
                let thick = f.solid * (u * 14.0).min(1.0) * (1.0 - u).powf(0.9);
                Seen { p, q: p, r: grown(u.powf(0.55)), flat: 1.0, c: mix(u), a: thick }
            }
            Sort::Flame => {
                let (p, _) = self.place(a);
                // (no tongue is as hot as the next: the heart of it is where many are)
                Seen { p, q: p, r: grown(u.powf(0.8)) * (0.55 + (u * 9.0).min(1.0) * 0.45), flat: 1.0, c: mix((u + (self.seed * 7.0).fract() * 0.4).min(1.0)), a: f.solid }
            }
            Sort::Flat => Seen { p: self.at, q: self.at, r: self.size[1], flat: 0.0, c: f.from, a: f.solid },
            Sort::Streak | Sort::Drop | Sort::Chip => {
                let (p, lies) = self.place(a);
                let q = if f.streak > 0.0 && !lies { self.place((a - f.streak).max(0.0)).0 } else { p };
                let left = ((1.0 - u) * 5.0).min(1.0);
                let r = grown(u) * left;
                if lies && f.sort == Sort::Drop { return Some(Seen { p, q: p, r: r * 2.1, flat: 0.18, c: mix(1.0), a: f.solid }); }
                Seen { p, q, r, flat: if lies { 0.7 } else { 1.0 }, c: mix(u), a: f.solid }
            }
        })
    }
}
/// Where a spot was at some moment, and which way its own directions lay then: the place, and the way turned by them.
pub type Place<'a> = &'a mut dyn FnMut(Spot, Vec3, f32) -> (Vec3, Vec3);
/// How high the floor is under a place, and the roof over it.
pub type Ground<'a> = &'a mut dyn FnMut(Vec3) -> (f32, f32);

/// How many have set out so long after it began, at `rate` a second and `burst` of them at once.
fn count(rate: f32, burst: f32, s: f32) -> f32 {
    rate * s + burst * (1.0 - (-s * 14.0).exp())
}
/// Whatever sets out from one emitter between two moments (seconds of its score): the same however the time is cut up. `share`: only so many of them,
/// 0..1, for whoever is far off; which ones does not change from one look to the next.
#[allow(clippy::too_many_arguments)]
pub fn births(e: &Emit, n: u64, t0: f32, t1: f32, share: f32, place: Place, ground: Ground, out: &mut Vec<Born>) {
    // (what begins just then belongs to the time before `t1`, and not to that after `t0`)
    if t1 < e.t || t0 >= e.t + e.long { return; }
    let (a, b) = ((t0 - e.t).max(0.0), (t1 - e.t).min(e.long));
    let much = e.much.max(0.05);
    // (more of a cloud is larger clouds, and more of a stream is a thicker one)
    let (many, large) = (much, much.sqrt());
    for (m, (what, rate)) in e.what.made_of().iter().enumerate() {
        // (a quarter as many tongues, and each of them much larger)
        let (what, rate) = if *what == Stuff::Flame && much >= BLAZES { (&Stuff::Blaze, rate * 0.12) } else { (what, *rate) };
        let (f, own) = (what.flight(), n.wrapping_mul(31) ^ (m as u64) << 40);
        if *what == Stuff::Pool {
            // one to an emitter: it begins where the first drop lands, and spreads for as long as there is any
            if t0 < e.t && t1 >= e.t { if let Some(p) = pool(e, own, place, ground) { out.push(p); } }
            continue;
        }
        // (a large fire has more tongues, and longer ones)
        let rate = rate * match f.sort { Sort::Flame => large.min(3.6), Sort::Puff | Sort::Thread => large.min(1.6), _ => many };
        let burst = if m == 0 { e.what.burst() * large } else { 0.0 };
        let (first, last) = (if t0 < e.t { 0.0 } else { count(rate, burst, a).floor() + 1.0 }, count(rate, burst, b));
        let mut i = first as i32;
        while i as f32 <= last {
            let k = i;
            i += 1;
            if share < 1.0 && f.sort != Sort::Thread && at(k, 9, own ^ 0x51AB) >= share { continue; }
            // (when exactly: between the two moments, where the count passes it)
            let (mut lo, mut hi) = (a, b);
            for _ in 0..if burst > 0.0 { 10 } else { 0 } { let mid = (lo + hi) * 0.5; if count(rate, burst, mid) < k as f32 { lo = mid } else { hi = mid } }
            let s = if burst > 0.0 { hi } else { (k as f32 / rate).clamp(a, b) };
            let born = e.t + s;
            let (p, w) = place(e.at, e.way, born);
            one(e, *what, &f, large, rate, p, w, born, k, own, ground, out);
        }
    }
}
/// One of them.
#[allow(clippy::too_many_arguments)]
fn one(e: &Emit, what: Stuff, f: &Flight, large: f32, rate: f32, p: Vec3, w: Vec3, born: f32, i: i32, own: u64, ground: Ground, out: &mut Vec<Born>) {
    let r = |k: i32| at(i, k, own ^ 0x77C1);
    let range = |v: [f32; 2], k: i32| v[0] + (v[1] - v[0]) * r(k);
    let (x, y, d) = across(w);
    let aside = |k: i32, s: f32| { let a = r(k) * std::f32::consts::TAU; (x * a.cos() + y * a.sin()) * s };
    let mut q = Born { what, t: born, at: p, vel: Vec3::ZERO, life: range(f.life, 1), size: f.size, fall: f.fall, drag: f.drag, hit: 0.0, seed: r(5) * 0.999 };
    if f.sort == Sort::Rod {
        // current: along, aside, along again, as far as it gets
        let far = if e.what == Fx::Arc { 0.10 } else { 0.24 } * large;
        let mut a = p + aside(2, far * 0.4 * r(6));
        for k in 0..3 {
            let to = a + (d * (r(20 + k) * 1.6 - 0.5) + aside(30 + k, 1.0)).normalize_or(d) * far * (0.25 + 0.5 * r(40 + k));
            out.push(Born { at: a, vel: to - a, seed: (q.seed + k as f32 * 0.31).fract(), hit: q.life, size: f.size.map(|s| s * (0.7 + 0.6 * r(50 + k))), ..q });
            a = to;
        }
        return;
    }
    let lean = aside(2, r(3).sqrt() * f.wide);
    q.vel = (d + lean).normalize_or(d) * range(f.fast, 4) * large.clamp(0.7, 1.35);
    // (a small fire comes out of a nozzle, a large one has a bed)
    if e.what == Fx::Fire && large > 1.3 { q.at += aside(21, r(22).sqrt() * (large - 1.3) * 0.26); }
    match f.sort {
        Sort::Flame => { q.size = f.size.map(|s| s * large.powf(1.1) * (0.5 + 1.0 * r(6))); q.life *= large.max(1.0).powf(0.7); q.vel *= large.clamp(1.0, 2.6).sqrt(); }
        Sort::Puff => q.size = f.size.map(|s| s * large * (0.75 + 0.5 * r(6))),
        // (what it is called after that is how long it is until the next one: `Born::seen`)
        Sort::Thread => { q.size = [f.size[0] * large, 1.0 / rate]; q.vel = d * f.fast[0] + Vec3::NEG_Y * 0.05; }
        _ => q.size = f.size.map(|s| s * (0.7 + 0.6 * r(6))),
    }
    let (floor, roof) = ground(p);
    if what == Stuff::Splash || e.what == Fx::Pour && f.sort != Sort::Thread {
        // these come from where the stream goes in, and not from the lip
        let s = Stuff::Stream.flight();
        let mut m = Born { what: Stuff::Stream, vel: d * s.fast[0] + Vec3::NEG_Y * 0.05, fall: s.fall, drag: s.drag, life: s.life[0], ..q };
        m.hit = m.reaches(floor);
        q.at = m.free(m.hit) + Vec3::Y * 0.02 + Vec3::new(r(11) - 0.5, 0.0, r(12) - 0.5) * 0.14 * large;
        q.t += m.hit;
        q.vel = (Vec3::Y + Vec3::new(r(13) - 0.5, 0.0, r(14) - 0.5) * 2.0 * f.wide).normalize() * range(f.fast, 4);
    }
    q.hit = if q.fall > 0.0 { q.reaches(floor.min(q.at.y - 0.004) + q.size[1] * 0.6) } else { q.reaches(roof.max(q.at.y + 0.05) - q.size[1] * 0.7) };
    if f.sort == Sort::Thread { q.life = q.hit + 1.0 / rate; }
    out.push(q);
}
/// The pool under something that drips: where, how large in the end, how long it grows. (`drag` says how many seconds that takes.)
fn pool(e: &Emit, own: u64, place: Place, ground: Ground) -> Option<Born> {
    let (stuff, rate) = e.what.made_of()[0];
    let f = stuff.flight();
    let (p, w) = place(e.at, e.way, e.t);
    let (floor, _) = ground(p);
    if p.y - floor > 9.0 { return None; }
    let mut q = Born { what: stuff, t: e.t, at: p, vel: across(w).2 * (f.fast[0] + f.fast[1]) * 0.5, life: 3.0, size: f.size, fall: f.fall, drag: f.drag, hit: 0.0, seed: at(0, 1, own) * 0.999 };
    q.hit = q.reaches(floor);
    let drops = rate * e.much * e.long + e.what.burst();
    let g = Stuff::Pool.flight();
    let wide = (0.055 * drops.sqrt()).clamp(0.05, 0.75);
    let at_ = q.free(q.hit);
    // which of them it is stands where other things have their fall: 0 oil, 1 coolant, 2 water
    let kind = match stuff { Stuff::Coolant => 1.0, Stuff::Water => 2.0, _ => 0.0 };
    Some(Born { what: Stuff::Pool, t: e.t + q.hit, at: Vec3::new(at_.x, floor, at_.z), vel: Vec3::ZERO, life: e.long + g.life[0] * (0.4 + 0.6 * wide), size: [g.size[0], wide], fall: kind, drag: e.long.max(0.4), hit: 1e3, ..q })
}

/// How large a pool is so long after it began.
pub fn spread(b: &Born, a: f32) -> f32 {
    let grown = (a / b.drag).clamp(0.0, 1.0).sqrt();
    let dries = ((b.life - a) / 14.0).clamp(0.0, 1.0);
    (b.size[0] + (b.size[1] - b.size[0]) * grown) * (0.35 + 0.65 * dries)
}

/// Everything that sets out between two moments of a score, all of its emitters together.
pub fn from_score(s: &Score, t0: f32, t1: f32, share: f32, place: Place, ground: Ground, out: &mut Vec<Born>) {
    for (n, e) in s.fx.iter().enumerate() {
        if t1 >= e.t && t0 <= e.t + e.long { births(e, n as u64 * 7919 + 1, t0, t1, share, place, ground, out); }
    }
}

/// The rhythm of a leak: it hisses and holds its breath, drips and stops, and never twice the same; fire and smoke go on. On a clock: when the breath began that
/// it is drawing now or has just drawn, how long that is, how strong; or nothing, for a while.
pub fn breath(what: Fx, own: u64, clock: f32) -> Option<(f32, f32, f32)> {
    // how long one round of it takes, how much of that it breathes, and how strongly
    let (round, on, much) = match what { Fx::Fire | Fx::Smoke => (8.0, 1.0, 1.0), Fx::Embers => (6.0, 0.9, 0.5), Fx::Oil | Fx::Coolant | Fx::Water => (5.5, 0.75, 0.30), Fx::Steam => (4.6, 0.30, 0.45), Fx::Crackle | Fx::Arc => (3.1, 0.10, 0.6), _ => (4.0, 0.14, 0.5) };
    let off = at(3, 1, own);
    let n = (clock / round + off).floor();
    let r = |k: i32| at(n as i32, k, own ^ 0x1EA7);
    let from = (n - off) * round;
    if on >= 1.0 { return Some((from, round, much * (0.8 + 0.4 * r(5)))); }
    if r(3) < 0.25 { return None; }
    let long = round * on * (0.4 + 1.2 * r(2));
    Some((from + (round - long).max(0.0) * r(4), long, much * (0.6 + 0.8 * r(5))))
}
/// What a machine lets go by itself, whether anybody is in it or not: wherever it has a place called `air.<what>`, with or without something behind it
/// (`air.steam`, `air.oil.2`): `steam smoke fire embers oil coolant water dust sparks crackle slag`. `clock` is one that stands still when the machine does.
pub fn leaks(rig: &Rig, seed: u64, clock: f32, out: &mut Vec<Emit>) {
    for (i, s) in rig.sockets.iter().enumerate() {
        let Some(name) = s.name.strip_prefix("air.") else { continue };
        let what = match name.split('.').next().unwrap_or("") {
            "steam" => Fx::Steam, "smoke" => Fx::Smoke, "fire" => Fx::Fire, "embers" => Fx::Embers, "oil" => Fx::Oil, "coolant" => Fx::Coolant, "water" => Fx::Water, "dust" => Fx::Dust, "sparks" => Fx::Sparks, "crackle" => Fx::Crackle, "slag" => Fx::Slag,
            _ => continue,
        };
        if let Some((t, long, much)) = breath(what, seed ^ (i as u64) << 20, clock) { out.push(Emit { t, long, what, at: Spot::On(s.bone, s.at), way: s.way, much }); }
    }
}

/// Everything a score has in the air at a moment: for pictures.
pub fn all(s: &Score, t: f32, place: Place) -> Vec<Mote> {
    let mut v = vec![];
    // (nothing that is still about sets out longer ago than that; pools are older)
    from_score(s, (t - 7.5).max(-1.0), t, 1.0, place, &mut |_| (0.0, 1e3), &mut v);
    let mut old = vec![];
    for (n, e) in s.fx.iter().enumerate().filter(|(_, e)| e.t < t - 7.5) {
        let own = (n as u64 * 7919 + 1).wrapping_mul(31) ^ 1 << 40;
        if e.what.made_of().get(1).is_some_and(|m| m.0 == Stuff::Pool) { old.extend(pool(e, own, place, &mut |_| (0.0, 1e3))); }
    }
    v.extend(old);
    shown(&v, t)
}
/// What one sees of all these at a moment.
pub fn shown(v: &[Born], t: f32) -> Vec<Mote> {
    v.iter().filter_map(|b| {
        let a = t - b.t;
        let s = b.seen(a)?;
        let f = b.what.flight();
        let r = if f.sort == Sort::Flat { spread(b, a) } else { s.r };
        let c = if f.sort == Sort::Flat { match b.fall as i32 { 1 => [0.10, 0.17, 0.15], 2 => [0.03, 0.033, 0.036], _ => s.c } } else { s.c };
        Some(Mote { p: s.p, q: s.q, r, c, a: s.a, flat: s.flat, shine: (f.hot[0] > 0.0) as u8 as f32, sort: f.sort, seed: b.seed, turn: b.seed * 40.0 + a * if b.seed > 0.5 { 0.6 } else { -0.6 } })
    }).collect()
}
/// What lights up everything round it at a moment: where, its colour, how strong, how far. It wavers, unless it is not to (`calm`).
pub fn glims(s: &Score, t: f32, calm: bool, place: Place) -> Vec<(Vec3, [f32; 3], f32, f32)> {
    s.fx.iter().enumerate().filter(|(_, e)| t >= e.t && t < e.t + e.long).filter_map(|(n, e)| {
        let q = e.what.shines()?;
        let edge = ((t - e.t) * 9.0).min((e.t + e.long - t) * 5.0).clamp(0.0, 1.0);
        let k = if calm { 1.0 - q.flicker * 0.4 } else { 1.0 - q.flicker * (0.5 + 0.5 * stir(t * 17.0, n as u64)) };
        let (p, w) = place(e.at, e.way, t);
        Some((p + across(w).2 * 0.08, q.hue, q.power * k * edge * e.much.clamp(0.2, 2.5).sqrt(), q.reach * e.much.clamp(0.5, 2.0).powf(0.25)))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emit(what: Fx) -> Emit {
        Emit { t: 1.0, long: 2.0, what, at: Spot::At(Vec3::new(0.0, 2.0, 0.0)), way: Vec3::new(0.3, 0.2, -1.0).normalize(), much: 1.0 }
    }
    const EVERY: [Fx; 15] = [Fx::Sparks, Fx::Arc, Fx::Slag, Fx::Steam, Fx::Smoke, Fx::Fire, Fx::Embers, Fx::Oil, Fx::Gush, Fx::Coolant, Fx::Shards, Fx::Dust, Fx::Pour, Fx::Water, Fx::Crackle];
    fn run(e: &Emit, steps: usize, share: f32) -> Vec<Born> {
        let mut v = vec![];
        for i in 0..steps {
            let (a, b) = (4.0 * i as f32 / steps as f32, 4.0 * (i + 1) as f32 / steps as f32);
            births(e, 5, a, b, share, &mut |s, w, _| (match s { Spot::At(p) => p, _ => Vec3::ZERO }, w), &mut |_| (0.0, 6.0), &mut v);
        }
        v
    }

    /// A large fire has more tongues than a small one, and longer ones; and never so many that there would be no room on the card for anything else.
    #[test]
    fn a_large_fire_has_more_tongues() {
        let alive = |much: f32| {
            let e = Emit { t: -20.0, long: 60.0, what: Fx::Fire, at: Spot::At(Vec3::Y), way: Vec3::Y, much };
            let mut v = vec![];
            births(&e, 1, 5.0, 10.0, 1.0, &mut |_, w, _| (Vec3::Y, w), &mut |_| (0.0, 1e3), &mut v);
            let f: Vec<_> = v.iter().filter(|b| b.what == Stuff::Flame && b.t + b.life > 10.0).collect();
            (f.len(), f.iter().map(|b| b.size[0]).sum::<f32>() / f.len() as f32)
        };
        let (small, large) = (alive(1.0), alive(12.0));
        assert!(large.0 > small.0 * 3 && large.0 < 280 && large.1 > small.1 * 2.0, "{small:?} {large:?}");
    }
    /// One frame or a hundred: as many set out, at the same moments, the same way.
    #[test]
    fn it_does_not_matter_how_time_is_cut_up() {
        for w in EVERY {
            let (a, b) = (run(&emit(w), 1, 1.0), run(&emit(w), 97, 1.0));
            assert_eq!(a.len(), b.len(), "{w:?}");
            let key = |v: &Vec<Born>| { let mut k: Vec<(i32, i32)> = v.iter().map(|q| ((q.t * 100.0).round() as i32, (q.seed * 1e4) as i32)).collect(); k.sort(); k };
            let (a, b) = (key(&a), key(&b));
            assert!(a.iter().zip(&b).filter(|(x, y)| (x.0 - y.0).abs() > 2).count() * 50 <= a.len(), "{w:?}: {:?} {:?}", &a[..4.min(a.len())], &b[..4.min(b.len())]);
        }
    }
    /// Whatever falls ends up on the floor and not in it, and whatever rises stays under the roof.
    #[test]
    fn nothing_goes_through_the_floor_or_the_roof() {
        for w in EVERY {
            for b in run(&emit(w), 40, 1.0) {
                for k in 0..60 {
                    let Some(s) = b.seen(b.life * k as f32 / 60.0) else { continue };
                    assert!(s.p.y > -0.02 && s.p.y < 6.2 && s.p.is_finite(), "{w:?} {:?} is at {} after {:.2} s", b.what, s.p, b.life * k as f32 / 60.0);
                }
            }
        }
    }
    /// A pour is one stream: where a piece of it ends the next one begins, from the lip to the floor.
    #[test]
    fn a_pour_hangs_together() {
        let v: Vec<Born> = run(&emit(Fx::Pour), 50, 1.0).into_iter().filter(|b| b.what == Stuff::Stream).collect();
        let mut s: Vec<Seen> = v.iter().filter_map(|b| b.seen(2.0 - b.t)).collect();
        s.sort_by(|a, b| b.p.y.total_cmp(&a.p.y));
        assert!(s.len() > 12 && s[0].q.y > 1.9 && s.last().is_some_and(|l| l.p.y < 0.1), "{}", s.len());
        for w in s.windows(2) { assert!((w[0].p - w[1].q).length() < 0.05, "a gap at {}: {}", w[0].p.y, (w[0].p - w[1].q).length()); }
    }
    /// Farther off there are fewer of them, and they are some of the same.
    #[test]
    fn fewer_are_some_of_the_same() {
        let (a, b) = (run(&emit(Fx::Sparks), 30, 1.0), run(&emit(Fx::Sparks), 30, 0.4));
        assert!(b.len() * 2 < a.len() + 40 && b.len() * 4 > a.len());
        assert!(b.iter().all(|q| a.iter().any(|p| p.seed == q.seed && (p.t - q.t).abs() < 1e-3)));
    }
    /// Slag is white when it sets out and black when it has lain there.
    #[test]
    fn iron_goes_dark() {
        for b in run(&emit(Fx::Slag), 10, 1.0) {
            let (young, old) = (b.seen(0.02).unwrap().c, b.seen(b.life * 0.9).unwrap().c);
            assert!(young[0] > 2.0 && old[0] < 0.2, "{young:?} {old:?}");
        }
    }
}
