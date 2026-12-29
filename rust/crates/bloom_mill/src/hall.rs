//! The light and the air of the works: what the shaders of the game do with them (`godot/shaders/hearth.gdshaderinc`, `mill_haze.gdshader`), in the same words
//! and with the same numbers, so that a picture made here is lit as the machine will be, and nobody tunes to a light that will not be there.
//!
//! Three things make it. Lamps and fires that are blocks flood their light from cell to cell, a level less for every metre round every corner: it lies
//! the same on every side of a thing, and never moves. Up to four *hearths* ([`Hearth`]) are fires that live: they light what looks at them, waver, blaze up when
//! something is poured and sink when a door shuts, and what the flood brought from them wavers with them. And the air is full of soot, which shines round every
//! hearth and takes away whatever is behind it ([`Haze`]).

use crate::dice::stir;
use glam::Vec3;

/// The colour of a furnace, near by and far off: the red carries farther.
pub const NEAR: [f32; 3] = [1.0, 0.50, 0.15];
pub const AFAR: [f32; 3] = [1.0, 0.33, 0.032];

/// So many of them are felt at a time: four in a house of a town, and eight in a great hall.
pub const FIRES: usize = 8;
/// A fire that the whole hall answers to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hearth {
    pub at: Vec3,
    /// how far it is felt, in metres
    pub reach: f32,
    /// 1 a furnace mouth that a man could walk into
    pub power: f32,
    /// how far its door stands open, 0..1
    pub open: f32,
    /// how much is being poured in front of it just now, 0..1
    pub pour: f32,
    pub seed: u32,
}
impl Default for Hearth {
    fn default() -> Hearth {
        Hearth { at: Vec3::ZERO, reach: 34.0, power: 1.0, open: 1.0, pour: 0.0, seed: 1 }
    }
}
impl Hearth {
    /// How much of its light there is just now: 1 as the hall was flooded with, .22 with the door shut, 1.35 with metal running. `calm`: it does not waver.
    pub fn gain(&self, clock: f32, calm: bool) -> f32 {
        let s = self.seed as u64;
        let waver = if calm { 0.0 } else { stir(clock * 2.6, s) * 0.075 + stir(clock * 6.3, s ^ 91) * 0.045 + stir(clock * 0.45, s ^ 17) * 0.05 };
        // (the whole house breathes with one beat: the blowers)
        let beat = if calm { 0.0 } else { (clock * std::f32::consts::TAU / 1.1).sin() * 0.018 };
        ((0.94 + waver + beat) * (0.22 + 0.78 * self.open) + 0.40 * self.pour * (1.0 + waver)).max(0.0)
    }
}

impl Hearth {
    /// The same in one of the great houses, where the blowers go on the beat of the house (`pulse.rs`) and are as large as a room: with every beat a push, and all fires at once. `beat`: how many there have been, with
    /// what is left over of the last.
    pub fn blown(&self, clock: f32, beat: f64, calm: bool) -> f32 {
        let s = self.seed as u64;
        let waver = if calm { 0.0 } else { stir(clock * 2.6, s) * 0.075 + stir(clock * 6.3, s ^ 91) * 0.045 + stir(clock * 0.45, s ^ 17) * 0.05 };
        // (it is in the fire a moment after it has been heard, and dies away before the next)
        let u = (beat - 0.12).rem_euclid(1.0) as f32;
        let push = if calm { 0.0 } else { 0.105 * (u * 9.0).min(1.0) * (-u * 3.2).exp() - 0.028 };
        ((0.94 + waver * 0.8 + push) * (0.22 + 0.78 * self.open) + 0.40 * self.pour * (1.0 + waver)).max(0.0)
    }
}

/// What the air of a hall is full of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Haze {
    /// where the hall is: only in there
    pub lo: Vec3,
    pub hi: Vec3,
    /// how much of it to the metre
    pub thick: f32,
    /// and how much more under the roof, and how deep that hangs down
    pub roof: f32,
    pub hangs: f32,
    /// what colour it is where no fire is near
    pub hue: [f32; 3],
    /// how brightly it shines round a hearth
    pub glow: f32,
}
impl Default for Haze {
    fn default() -> Haze {
        Haze { lo: Vec3::splat(-1e3), hi: Vec3::splat(1e3), thick: 0.016, roof: 0.0, hangs: 5.0, hue: [0.020, 0.0066, 0.0007], glow: 10.0 }
    }
}

/// What the light of a whole house is like, in numbers. A house with floors has two things a single hall has not: a shaft, in which the smoke of the fires stands and is lit by them from below, so that one
/// sees on every floor what burns at the bottom; and walls that have been drawn for a town where it is day. In there one sees by lamps, by that shaft, and by nothing else; and no eye ever gets used
/// to it. Every one of these numbers can be tried out while one stands in the house: [`Dusk::knob`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dusk {
    /// lamps that are blocks flood their light from cell to cell: so much of that counts in here, and so much sooner it is dark (1: as everywhere else)
    pub flood: f32,
    pub steep: f32,
    /// how much of it has the colour of the house, and which that is
    pub own: f32,
    pub hue: [f32; 3],
    /// what there is where no lamp is at all, as a level of the flood: one sees one's feet
    pub feet: f32,
    /// the light out of the shaft: how strong it is at the bottom, after how many metres upward there is a third of it left, and how brightly the smoke in it shines, to the metre
    pub shaft: f32,
    pub climbs: f32,
    pub column: f32,
    /// how strong its fires are
    pub fire: f32,
    /// how strong its own lamps are, and what one sees of their cones; lamps on machines, and their haloes; what flashes
    pub lamp: f32,
    pub cone: f32,
    pub small: f32,
    pub halo: f32,
    pub flash: f32,
    /// how thick the soot is where it is thickest, and up in the house; and what colour it is where nothing shines on it
    pub soot: f32,
    pub upstairs: f32,
    pub haze: [f32; 3],
    /// how far the eye is open: it stays like that
    pub eye: f32,
    /// how many embers go up the shaft, to the second
    pub embers: f32,
    /// a great house has more: how much farther than in a shaft its fires are seen from beside the hall, metres; how thick the bank of smoke is that hangs half way up; and how much the smoke over the fires takes
    /// away of what is behind it, to the metre (in a shaft that is written in the shader)
    pub reaches: f32,
    pub bank: f32,
    pub hides: f32,
    /// how wet its floors are, how many embers go up through all of it (a share of nine hundred), and how brightly the light stands in the air that comes in through its windows
    pub wet: f32,
    pub swarm: f32,
    pub rays: f32,
    /// and how strong its one great lamp is, that throws whoever goes by before it on a wall
    pub shade: f32,
}
impl Default for Dusk {
    fn default() -> Dusk {
        Dusk::METRO
    }
}
impl Dusk {
    /// The municipal house: amber and rust, as if it had been standing in a grate for a hundred years.
    pub const METRO: Dusk = Dusk {
        flood: 0.50, steep: 1.50, own: 0.80, hue: [1.0, 0.50, 0.17], feet: 0.045, shaft: 0.95, climbs: 18.0, column: 0.022, fire: 1.0, lamp: 5.2, cone: 1.8, small: 1.0, halo: 1.0, flash: 1.0,
        soot: 1.0, upstairs: 0.62, haze: [0.020, 0.0066, 0.0007], eye: 1.20, embers: 11.0, reaches: 0.0, bank: 0.0, hides: 0.034, wet: 0.0, swarm: 0.0, rays: 0.0, shade: 0.0,
    };
    /// The black one: carbide, and blood; and a good deal less of either.
    pub const KURO: Dusk = Dusk {
        flood: 0.80, steep: 1.65, own: 0.85, hue: [0.86, 0.90, 1.0], feet: 0.12, shaft: 0.72, climbs: 15.0, column: 0.018, fire: 0.85, lamp: 9.0, cone: 2.0, small: 1.2, halo: 0.9, flash: 1.0,
        soot: 1.0, upstairs: 0.55, haze: [0.0088, 0.0024, 0.0018], eye: 1.15, embers: 7.0, reaches: 0.0, bank: 0.0, hides: 0.034, wet: 0.0, swarm: 0.0, rays: 0.0, shade: 0.0,
    };
    /// The great works of Meridian: one hall, three times as wide as that shaft and twice as high, with eight fires in it. What glowed over ten metres would be a wall of orange over sixty: so there the smoke is black, and
    /// seen only where a lamp or a fire stands in it, and what lies between two lights is dark. Distance ends in black. Lamps keep a colour of their own, for its left wall is amber and its right one white.
    pub const MERIDIAN: Dusk = Dusk { flood: 1.2, steep: 0.8, wet: 0.85, swarm: 1.0, rays: 1.0, own: 0.35, feet: 0.005, shaft: 0.50, climbs: 28.0, column: 0.0002, haze: [0.0016, 0.0006, 0.0002], soot: 0.875, upstairs: 1.0, embers: 0.0, reaches: 4.5, bank: 0.4, hides: 0.008, shade: 12.0, ..Dusk::METRO };
    /// And that of Kurogane.
    pub const KUROGANE: Dusk = Dusk { flood: 1.1, steep: 0.8, wet: 1.0, swarm: 0.7, rays: 1.0, own: 0.45, feet: 0.006, shaft: 0.42, climbs: 24.0, column: 0.0002, haze: [0.0010, 0.0004, 0.0004], soot: 0.875, upstairs: 1.0, embers: 0.0, reaches: 4.5, bank: 0.4, hides: 0.008, shade: 12.0, ..Dusk::KURO };
    /// By the number of the house: 0 and 1 in a town, 2 and 3 the great ones.
    pub fn of(house: u8) -> Dusk {
        match house { 0 => Dusk::METRO, 1 => Dusk::KURO, h if h & 1 == 0 => Dusk::MERIDIAN, _ => Dusk::KUROGANE }
    }
    /// One of them, by its name.
    pub fn knob(&mut self, name: &str) -> Option<&mut f32> {
        Some(match name {
            "flood" => &mut self.flood, "steep" => &mut self.steep, "own" => &mut self.own, "red" => &mut self.hue[0], "green" => &mut self.hue[1], "blue" => &mut self.hue[2], "feet" => &mut self.feet,
            "shaft" => &mut self.shaft, "climbs" => &mut self.climbs, "column" => &mut self.column, "fire" => &mut self.fire, "lamp" => &mut self.lamp, "cone" => &mut self.cone, "small" => &mut self.small, "halo" => &mut self.halo,
            "flash" => &mut self.flash, "soot" => &mut self.soot, "upstairs" => &mut self.upstairs, "eye" => &mut self.eye, "embers" => &mut self.embers, "reaches" => &mut self.reaches, "bank" => &mut self.bank, "wet" => &mut self.wet, "swarm" => &mut self.swarm, "rays" => &mut self.rays, "hides" => &mut self.hides, "haze" => &mut self.haze[0], "shade" => &mut self.shade,
            _ => return None,
        })
    }
}

/// Levels fall off by one a metre; the eye wants something nearer to what a lamp does. (`light.gdshaderinc`)
pub fn lamp_light(l: f32) -> f32 {
    l / (3.4 - 2.4 * l)
}
/// What a face has of the light of its cell by which way it looks: up, before, beside, down.
pub fn face(n: Vec3) -> f32 {
    let a = n * n;
    a.x * 0.74 + a.z * 0.87 + a.y * if n.y > 0.0 { 1.0 } else { 0.52 }
}
/// The light of a cell on a face, where there is no sky.
pub fn light_on(cell: [f32; 3], n: Vec3) -> [f32; 3] {
    let f = face(n);
    let dark = [0.0095, 0.0098, 0.0115];
    [0, 1, 2].map(|i| lamp_light(cell[i]) * (0.74 + 0.26 * f) * 1.05 + dark[i] * f)
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The flood of a cell near hearths, as much of it as there is just now. (Only what is warm wavers; a cold lamp beside it does not.)
pub fn kindle(l: [f32; 3], w: Vec3, fires: &[(Hearth, f32)]) -> [f32; 3] {
    let mut g = 1.0;
    for (h, gain) in fires.iter().take(FIRES) {
        let k = 1.0 - smooth(h.reach * 0.25, h.reach * 0.6, h.at.distance(w));
        g *= 1.0 + (gain - 1.0) * k;
    }
    let warm = ((l[0] - l[2]) * 3.0).clamp(0.0, 1.0);
    l.map(|v| (v * (1.0 + (g - 1.0) * warm)).min(1.2))
}
/// What the hearths throw on a face that looks that way: more on whatever is turned to them, and a little round the corner.
pub fn fire_on(w: Vec3, n: Vec3, fires: &[(Hearth, f32)]) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for (h, gain) in fires.iter().take(FIRES) {
        let d = h.at - w;
        let r = d.length();
        let k = (1.0 - r / h.reach).max(0.0);
        let side = n.dot(d / r.max(0.05));
        let much = h.power * gain * k * k / (0.35 + 0.16 * r) * (side.max(0.0) * 0.88 + 0.12 * (1.0 + side.min(0.0)));
        let far = (r / h.reach * 1.6).min(1.0);
        for i in 0..3 { sum[i] += much * (NEAR[i] + (AFAR[i] - NEAR[i]) * far); }
    }
    sum
}
/// The glint of them on something polished (0..1), for whoever looks along `look`: in three steps, as everything here is painted, and which step a square of the
/// paint takes is a matter of how it lies (`grain`, 0..1, one to a square): or there would be a ring on every floor.
pub fn glint(w: Vec3, n: Vec3, look: Vec3, polish: f32, grain: f32, fires: &[(Hearth, f32)]) -> [f32; 3] {
    let mut sum = [0.0; 3];
    if polish < 0.3 { return sum; }
    let back = look - n * 2.0 * look.dot(n);
    for (h, gain) in fires.iter().take(FIRES) {
        let d = h.at - w;
        let r = d.length();
        let k = (1.0 - r / h.reach).max(0.0);
        let s = back.dot(d / r.max(0.05)).max(0.0).powf(10.0 + 34.0 * polish);
        let s = ((s * 3.0 + 0.9 * grain).floor() / 3.0) * polish * polish * h.power * gain * k * 1.1;
        for i in 0..3 { sum[i] += s * (NEAR[i] + (AFAR[i] - NEAR[i]) * 0.3); }
    }
    sum
}

/// So far off haze begins, in metres.
pub const CLEAR: f32 = 3.0;
/// So much of a line from `p` along `d` lies between two corners: from where, to where.
pub fn inside(p: Vec3, d: Vec3, lo: Vec3, hi: Vec3, far: f32) -> (f32, f32) {
    let inv = d.map(|v| 1.0 / if v.abs() < 1e-5 { 1e-5 } else { v });
    let (a, b) = ((lo - p) * inv, (hi - p) * inv);
    let (near, end) = (a.min(b).max_element().max(0.0), a.max(b).min_element().min(far));
    (near, end.max(near))
}
/// What the air does to something of the colour `c` that is `far` away, seen from `eye` along `d`.
pub fn through(c: [f32; 3], eye: Vec3, d: Vec3, far: f32, fires: &[(Hearth, f32)], z: &Haze) -> [f32; 3] {
    let (a, b) = inside(eye, d, z.lo, z.hi, far);
    // (right before one's face there is nothing to be seen of it)
    let a = a.max(CLEAR);
    if b <= a { return c; }
    let mut thick = z.thick * (b - a);
    if z.roof > 0.0 {
        let (p, q) = inside(eye, d, Vec3::new(z.lo.x, z.hi.y - z.hangs, z.lo.z), z.hi, far);
        thick += z.roof * (q - p.max(CLEAR)).max(0.0);
    }
    let left = (-thick).exp();
    let mut sum = [0, 1, 2].map(|i| c[i] * left + z.hue[i] * (1.0 - left));
    // round every fire it shines: as much as there is of the light all along the line, which one can work out
    for (h, gain) in fires.iter().take(FIRES) {
        let t0 = (h.at - eye).dot(d);
        let off2 = (eye + d * t0 - h.at).length_squared();
        let near = (off2 + 0.5 + 0.5 * h.power).sqrt();
        let k = (1.0 - off2.sqrt() / h.reach).max(0.0);
        let along = (((b - t0) / near).atan() - ((a - t0) / near).atan()) / near;
        let much = z.glow * z.thick * h.power * gain * along * k * k * k * (-z.thick * (t0.clamp(a, b) - a)).exp();
        let far = (near / h.reach * 2.4).min(1.0);
        for i in 0..3 { sum[i] += much * (NEAR[i] + (AFAR[i] - NEAR[i]) * far); }
    }
    sum
}

/// A lamp in air that is full of soot: where, which way it shines, its colour, how strong, how far one sees of that, and how wide it is (the cosine of half its cone;
/// -1 all round).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    pub at: Vec3,
    pub way: Vec3,
    pub hue: [f32; 3],
    pub power: f32,
    pub reach: f32,
    pub wide: f32,
}
impl Cone {
    /// Round a lamp that sits on a machine and is felt so far: a halo no larger than a head, or nobody could see what it is there to show.
    pub fn small(at: Vec3, hue: [f32; 3], reach: f32) -> Cone {
        Cone { at, way: Vec3::NEG_Y, hue, power: 0.20, reach: (reach * 0.35).min(1.8), wide: -1.0 }
    }
    /// What one sees of it on a line from `eye` along `d` that ends after `far` metres, where there is so much soot to the metre: the same sum as round a fire
    /// ([`through`]), and the cone by which side of the lamp the line goes past it. (`mill_halo.gdshader`)
    pub fn seen(&self, eye: Vec3, d: Vec3, far: f32, thick: f32) -> [f32; 3] {
        let h = self.at - eye;
        let t0 = h.dot(d);
        let off2 = (h.length_squared() - t0 * t0).max(0.0);
        let off = off2.sqrt();
        let (a, b) = ((t0 - self.reach).max(0.3), (t0 + self.reach).min(far));
        if b <= a || off >= self.reach { return [0.0; 3]; }
        let near = (off2 + 0.012).sqrt();
        let along = (((b - t0) / near).atan() - ((a - t0) / near).atan()) / near;
        let cone = if self.wide > -0.99 {
            let past = eye + d * t0.clamp(a, b) - self.at;
            let c = smooth(self.wide - 0.10, self.wide + 0.16, past.dot(self.way) / past.length().max(1e-3));
            c + (1.0 - c) * (-off * 9.0).exp() + 0.06
        } else { 1.0 };
        let k = 1.0 - off / self.reach;
        self.hue.map(|v| v * self.power * thick * 9.0 * along * k * k * cone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In a great house the blowers go on the beat, all of them on the same one: with it every fire gives more, before the next it gives less, and over a minute it is as bright as those of a town.
    #[test]
    fn a_great_house_breathes_on_its_beat() {
        let (a, b) = (Hearth { seed: 1, ..Default::default() }, Hearth { seed: 7, ..Default::default() });
        for h in [a, b] {
            let mean = |u: f64| (0..60).map(|i| h.blown((i as f64 * 1.165) as f32, i as f64 + u, false)).sum::<f32>() / 60.0;
            assert!(mean(0.24) > mean(0.05) + 0.05, "{} and {}", mean(0.24), mean(0.05));
            let all = |f: &dyn Fn(f32) -> f32| (0..6000).map(|i| f(i as f32 * 0.01)).sum::<f32>() / 6000.0;
            let (new, old) = (all(&|t| h.blown(t, t as f64 / 1.165, false)), all(&|t| h.gain(t, false)));
            assert!((new / old - 1.0).abs() < 0.04, "{new} and {old}");
        }
        assert_eq!(a.blown(3.0, 0.2, true), a.blown(9.0, 7.9, true), "whoever cannot bear flicker sees none");
    }
    /// Under a lamp that hangs in soot there is a cone of light, over it next to nothing; and a wall before it hides it.
    #[test]
    fn a_lamp_in_soot_has_a_cone() {
        let c = Cone { at: Vec3::new(0.0, 6.0, 0.0), way: Vec3::NEG_Y, hue: [1.0, 0.7, 0.3], power: 1.0, reach: 6.0, wide: 0.55 };
        let see = |y: f32, far: f32| { let eye = Vec3::new(0.0, 3.0, -9.0); c.seen(eye, (Vec3::new(0.0, y, 0.0) - eye).normalize(), far, 0.016)[0] };
        assert!(see(4.5, 30.0) > 0.05 && see(4.5, 30.0) > see(7.5, 30.0) * 6.0, "{} {}", see(4.5, 30.0), see(7.5, 30.0));
        assert_eq!(see(4.5, 2.0), 0.0);
    }

    /// It wavers, but nobody would call it a lamp that is broken; with the door shut there is a quarter of it left; whoever cannot bear flicker sees none.
    #[test]
    fn a_hearth_breathes() {
        let h = Hearth::default();
        let v: Vec<f32> = (0..600).map(|i| h.gain(i as f32 / 60.0, false)).collect();
        let (lo, hi) = v.iter().fold((9.0f32, 0.0f32), |b, g| (b.0.min(*g), b.1.max(*g)));
        assert!(lo > 0.74 && hi < 1.12 && hi - lo > 0.08, "{lo} .. {hi}");
        assert!(v.windows(2).all(|w| (w[0] - w[1]).abs() < 0.03));
        assert!((0..60).all(|i| h.gain(i as f32, true) == h.gain(0.0, true)));
        assert!(Hearth { open: 0.0, ..h }.gain(3.0, false) < 0.3 && Hearth { pour: 1.0, ..h }.gain(3.0, false) > 1.15);
    }
    /// The side that looks at the fire is lit, the other is not black; and beyond its reach there is nothing.
    #[test]
    fn a_fire_lights_what_looks_at_it() {
        let f = [(Hearth { at: Vec3::new(8.0, 2.0, 0.0), reach: 30.0, ..Default::default() }, 1.0)];
        let (a, b) = (fire_on(Vec3::Y, Vec3::X, &f)[0], fire_on(Vec3::Y, Vec3::NEG_X, &f)[0]);
        assert!(a > 0.2 && a > b * 6.0 && b >= 0.0, "{a} {b}");
        assert_eq!(fire_on(Vec3::X * -60.0, Vec3::X, &f), [0.0; 3]);
    }
    /// The shaders of the game have the same numbers as the pictures of this crate. (In a copy of the crate that stands by itself there is nothing to compare.)
    #[test]
    fn the_game_has_the_same_fire() {
        let read = |n: &str| std::fs::read_to_string(format!("{}/../../../godot/shaders/{n}", env!("CARGO_MANIFEST_DIR"))).ok();
        let Some(h) = read("hearth.gdshaderinc") else { return };
        // every number after a word, as far as the line goes
        let after = |s: &str, w: &str| -> Vec<f32> {
            let l = s.lines().find(|l| l.contains(w)).unwrap_or_else(|| panic!("nobody says {w:?}"));
            l[l.find(w).unwrap() + w.len()..].split(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|w| w.contains('.')).filter_map(|w| w.parse().ok()).collect()
        };
        assert_eq!(after(&h, "FIRE_NEAR = vec3"), NEAR);
        assert_eq!(after(&h, "FIRE_AFAR = vec3"), AFAR);
        assert_eq!(after(&h, "GLOWS[8] = "), crate::fly::GLOWS.concat());
        let Some(z) = read("mill_haze.gdshader") else { return };
        let d = Haze::default();
        assert_eq!(after(&z, "uniform vec3 hue = vec3"), d.hue);
        assert_eq!(after(&z, "uniform vec4 air = vec4")[1..3], [d.hangs, d.glow]);
        assert_eq!(after(&z, "CLEAR = "), [CLEAR]);
    }
    /// A great house looks like the town house of its people, and has the air of a hall: nobody who asks for a number gets the brown one for the black.
    #[test]
    fn a_great_house_has_the_colours_of_its_people() {
        for (n, town) in [(2u8, 0u8), (3, 1)] {
            let (g, t) = (Dusk::of(n), Dusk::of(town));
            assert_eq!((g.hue, g.fire, g.lamp), (t.hue, t.fire, t.lamp));
            assert!(g.haze.iter().zip(t.haze).all(|(a, b)| *a < b * 0.35), "distance ends in black");
            // (`lamp_light` has no end at 1.4: a lamp may not be brighter than that in the cell it hangs in, or what is beside it turns green)
            assert!(g.flood < 1.3 && t.flood < 1.3);
            assert!(g.column < t.column * 0.5 && g.hides < t.hides && g.climbs > t.climbs && g.bank > 0.0 && t.bank == 0.0 && t.reaches == 0.0);
        }
        assert_ne!(Dusk::of(2).hue, Dusk::of(3).hue);
    }
    /// Outside the hall there is no haze in the way, and through all of it one sees less than half.
    #[test]
    fn the_haze_keeps_to_the_hall() {
        let z = Haze { lo: Vec3::new(-10.0, 0.0, -10.0), hi: Vec3::new(10.0, 18.0, 10.0), thick: 0.05, ..Default::default() };
        let white = [1.0; 3];
        assert_eq!(through(white, Vec3::new(-30.0, 2.0, 30.0), Vec3::X, 60.0, &[], &z), white);
        assert!(through(white, Vec3::new(-9.0, 2.0, 0.0), Vec3::X, 19.0, &[], &z)[2] < 0.6);
    }
}
