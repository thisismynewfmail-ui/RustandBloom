//! What the great machines at the bottom of the works have in common: who or what has come; metal that runs; a crane that goes along its bridge, lets down its load and
//! has to wait until that has done swinging.

use super::*;
use crate::body::Part;
use crate::kit::{Id, F, P3};
use crate::paint::Stuff;
use crate::rig::{Cord, Join, Reach, Spot, Way};
use crate::score::{Dof, Ease};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI};

// ------------------------------------------------------------------------------------------------ who comes

/// Who or what a job is about, by what is on them and how tall they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Comes {
    /// a load, or nothing at all
    Nobody,
    /// somebody with at least one limb on them; and somebody without any
    Body,
    Trunk,
    /// a head by itself
    Head,
    /// somebody who has been pressed: half a side of the block
    Block(f32),
    /// one limb by itself
    Limb(Part),
}
pub fn comes(j: &Job) -> Comes {
    let on = |p: Part| j.has & p.bit() != 0;
    match (on(Part::Torso), on(Part::Head)) {
        // (nobody who stands is as short as a block is wide)
        (true, _) if j.tall < 1.15 => Comes::Block(j.tall * 0.5),
        (true, _) => if Part::LIMBS.into_iter().any(on) { Comes::Body } else { Comes::Trunk },
        (false, true) if j.tall < 1.15 => Comes::Block(j.tall * 0.5),
        (false, true) => Comes::Head,
        _ => Part::LIMBS.into_iter().find(|p| on(*p)).map_or(Comes::Nobody, Comes::Limb),
    }
}
/// Somebody lies on their back on something, their head where its -z is, sitting up by so many degrees (90: upright, looking along +z).
pub fn on_their_back(up: f32) -> Quat {
    Quat::from_rotation_y(PI) * Quat::from_rotation_x(FRAC_PI_2 - up.to_radians())
}

/// The lamp that is on such a part, by its number. A machine with many lamps gives each a part of its own, so that nobody has to count.
pub fn lamp_on(rig: &Rig, part: &str) -> usize {
    let b = rig.bone(part);
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or_else(|| panic!("there is no lamp on {part:?}"))
}
/// 0 .. 1, gently at both ends.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// A hump: nought, up to one at `at`, and nought again, `wide` to either side.
pub fn hump(x: f32, at: f32, wide: f32) -> f32 {
    ease(1.0 - ((x - at) / wide).abs())
}
/// An arm that nobody asks anything of is where a part is that the machine's habit moves (made with [`rest`]); a score begins there, and goes home to it.
pub fn idles(rig: &Rig, p: &mut Pose, arm: &str, rest: Id, way: Vec3, open: f32) {
    let (at, w) = (Spot::On(rest, Vec3::ZERO), Way::With(rest, way));
    p.reach[rig.arm(arm)] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open, shake: Vec3::ZERO });
}

// ------------------------------------------------------------------------------------------------ cords that are tight

/// Turned on a lathe, and open at both ends: for what nobody sees the ends of, and need not be painted.
pub fn shell(k: &mut Bench, at: P3, line: &[[f32; 2]], n: usize, m: Stuff) {
    let c = Vec3::from(at);
    let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Bench::round(c + Vec3::Y * q[1], Vec3::Y, q[0].max(0.002), n)).collect();
    k.skin(&rings, [false, false], m);
}

/// The cord that was made last is always tight: its links lie evenly between its ends, however far that is.
pub fn taut(k: &mut Bench) {
    if let Some(Join::Cord(c)) = k.joins.last_mut() { c.long = 0.0; c.live *= 0.4; }
}

/// A hose or a cable of few links that hangs slack: where it is fastened, on which part, which way it leaves.
#[allow(clippy::too_many_arguments)]
pub fn slack(k: &mut Bench, name: &str, a: (Id, P3, P3), b: (Id, P3, P3), long: f32, r: f32, n: usize, m: Stuff) {
    let l = long / n as f32;
    let one = k.cast(|k| {
        let ring = |y: f32, r: f32| Bench::round(Vec3::Y * y, Vec3::Y, r, 6);
        k.skin(&[ring(-l * 0.62, r * 0.78), ring(-l * 0.14, r), ring(l * 0.22, r), ring(l * 0.62, r * 0.78)], [false, false], m);
    });
    let links: Vec<Id> = (0..n).map(|i| { let q = k.free_bone(format!("{name}.{i}")); k.on(q, |k| k.put(&one, Affine3A::IDENTITY)); q }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (a.0, a.1.into(), a.2.into()), b: (b.0, b.1.into(), b.2.into()), long, stiff: 0.5, hang: 1.0, chain: false, live: 0.004 }));
}

// ------------------------------------------------------------------------------------------------ metal that runs

/// A stream of running metal: from where it leaves something (`name.top`, on whatever is being made) to where it comes down (`name.foot`, on the floor of the room). Nothing is
/// seen of it until it runs ([`Stream::runs`]).
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    pub first: Id,
    pub n: usize,
    pub top: Id,
    pub foot: Id,
}
/// `from` and `way`: where it leaves the part that is being made, and which way; `to`: where it comes down, in the room.
pub fn stream(k: &mut Bench, name: &str, from: P3, way: P3, to: P3, n: usize, r: f32, m: Stuff) {
    let top = k.bone(&format!("{name}.top"), from);
    let foot = k.on(crate::kit::BASE, |k| k.bone(&format!("{name}.foot"), to));
    let far = (k.rest_of(top).translation - k.rest_of(foot).translation).length();
    let l = (far / n as f32).max(0.05);
    // (broad as it leaves, and thinner the faster it falls; and never quite round)
    let one = k.cast(|k| {
        let ring = |y: f32, r: f32, t: f32| -> Vec<Vec3> { (0..7).map(|i| { let a = i as f32 / 7.0 * std::f32::consts::TAU + t; Vec3::new(a.sin() * r * (1.0 + 0.16 * (a * 2.0 + y * 9.0).sin()), y, a.cos() * r) }).collect() };
        k.skin(&[ring(-l * 0.80, r * 0.92, 0.5), ring(-l * 0.28, r * 1.05, 0.2), ring(l * 0.24, r * 0.93, -0.1), ring(l * 0.80, r * 1.04, -0.4)], [true, true], m);
    });
    let links: Vec<Id> = (0..n).map(|i| {
        let q = k.free_bone(format!("{name}.{i}"));
        let w = 1.30 - 0.45 * (i as f32 / n as f32).sqrt();
        k.on(q, |k| k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(w, 1.0, w), Quat::from_rotation_y(i as f32 * 2.1), Vec3::ZERO)));
        q
    }).collect();
    k.joins.push(Join::Cord(Cord { links, a: (top, Vec3::ZERO, way.into()), b: (foot, Vec3::ZERO, Vec3::Y), long: 0.0, stiff: 2.6, hang: 0.0, chain: false, live: 0.012 }));
}
impl Stream {
    pub fn of(rig: &Rig, name: &str, n: usize) -> Stream {
        Stream { first: rig.bone(&format!("{name}.0")), n, top: rig.bone(&format!("{name}.top")), foot: rig.bone(&format!("{name}.foot")) }
    }
    /// Nothing of it is there. Say it in the habit of whatever it belongs to, and nothing else has to be said.
    pub fn dry(&self, p: &mut Pose) {
        for i in 0..self.n { p.grow[self.first as usize + i] = Vec3::splat(GONE); }
    }
    /// It runs from `t` to `end`; what has left falls, and the end of it falls too. `high`: how far it falls. Says when the first of it is down.
    pub fn runs(&self, s: &mut Score, t: f32, end: f32, high: f32, thick: f32) -> f32 {
        let fall = |i: usize| (2.0 * high.max(0.1) * (i as f32 + 0.5) / self.n as f32 / 9.81).sqrt();
        for i in 0..self.n {
            let b = self.first + i as Id;
            s.mine(b);
            if s.now(b, Dof::Size, t) == 0.0 { s.set(b, Dof::Size, -1.0); }
            s.go(b, Dof::Wide, (t + fall(i) - 0.02).max(0.0), 0.02, thick * 0.5 - 1.0, Ease::Line);
            s.go(b, Dof::Size, t + fall(i), 0.06, 0.0, Ease::Out);
            s.go(b, Dof::Wide, t + fall(i), 0.18, thick - 1.0, Ease::Out);
            // (it is never quite as thick twice)
            let mut q = t + fall(i) + 0.3;
            while q < end { let v = thick * s.dice.range(0.80, 1.18) - 1.0; s.go(b, Dof::Wide, q, 0.3, v, Ease::Soft); q += 0.42; }
            // (and it does not stop: it thins, and tears)
            s.go(b, Dof::Wide, end - 0.12 + fall(i), 0.26, thick * 0.35 - 1.0, Ease::In);
            s.go(b, Dof::Size, end + fall(i) + 0.05 * ((i * 5) % 3) as f32, 0.14, -1.0, Ease::In);
        }
        t + fall(self.n - 1)
    }
}

// ------------------------------------------------------------------------------------------------ a crane

/// A bridge that goes along z on two rails, a crab that goes along it, and what hangs from the crab: `swing` turns about where the ropes come off, `hoist` goes up and down on them.
#[derive(Clone, Copy, Debug)]
pub struct Crane {
    pub bridge: Id,
    pub crab: Id,
    pub swing: Id,
    pub hoist: Id,
    /// how long the ropes are at rest
    pub rope: f32,
}
impl Crane {
    pub fn of(rig: &Rig) -> Crane {
        let b = |n: &str| rig.bone(n);
        let h = b("hoist");
        Crane { bridge: b("bridge"), crab: b("crab"), swing: b("swing"), hoist: h, rope: -rig.bones[h as usize].rest.translation.y }
    }
    /// Along the bridge to `x`, and the bridge to `z`, both setting out together: so many metres a second. Says when it is there.
    pub fn goes(&self, s: &mut Score, t: f32, x: f32, z: f32, speed: f32, e: Ease) -> f32 {
        let (dx, dz) = (x - s.now(self.crab, Dof::X, t), z - s.now(self.bridge, Dof::Z, t));
        let long = |d: f32| (d.abs() / speed.max(0.05) + 0.5).max(0.6);
        let (a, b) = (if dx.abs() > 0.01 { long(dx) } else { 0.0 }, if dz.abs() > 0.01 { long(dz) } else { 0.0 });
        if a > 0.0 { s.go(self.crab, Dof::X, t, a, x, e); s.hum(t, a, "arm.on.mill.crane", Spot::On(self.crab, Vec3::ZERO), 0.45, 1.0); }
        if b > 0.0 { s.go(self.bridge, Dof::Z, t, b, z, e); s.hum(t, b, "arm.on.mill.bridge", Spot::On(self.crab, Vec3::ZERO), 0.7, 0.8); }
        t + a.max(b)
    }
    /// The ropes run until what hangs on them is so many metres above (below nought: under) where it rests.
    pub fn hoists(&self, s: &mut Score, t: f32, secs: f32, y: f32, e: Ease) -> f32 {
        let up = y > s.now(self.hoist, Dof::Y, t);
        s.hum_to(t, secs, "arm.on.mill.hoistmotor", Spot::On(self.crab, Vec3::ZERO), [0.5, 0.45], if up { [0.8, 1.1] } else { [1.15, 0.9] });
        s.go(self.hoist, Dof::Y, t, secs, y, e)
    }
    /// What hangs, swings: by how the crab has been moved, and by whatever knocks against it (`kicks`: when, and how fast it is set going along x and z, in metres a second).
    /// Say it last: it reads all the moves that have been written up to `end`. `calm`: how soon it comes to rest, .1 hardly .. 1 soon.
    pub fn swings(&self, s: &mut Score, kicks: &[(f32, [f32; 2])], end: f32, calm: f32) {
        const DT: f32 = 1.0 / 60.0;
        let n = (end / DT) as usize + 1;
        let at = |s: &Score, t: f32| [s.now(self.crab, Dof::X, t), s.now(self.bridge, Dof::Z, t)];
        // (where it hangs off the plumb line, in shares of the rope, and how fast that changes)
        let (mut q, mut v) = ([0.0f32; 2], [0.0f32; 2]);
        let (mut a, mut b) = (at(s, 0.0), at(s, DT));
        let mut out = Vec::with_capacity(n / 6 + 2);
        let mut kick = 0;
        for i in 1..n {
            let t = i as f32 * DT;
            let c = at(s, t + DT);
            let long = (self.rope - s.now(self.hoist, Dof::Y, t)).max(0.8);
            while kick < kicks.len() && kicks[kick].0 <= t { for k in 0..2 { v[k] += kicks[kick].1[k] / long; } kick += 1; }
            for k in 0..2 {
                let push = ((c[k] - 2.0 * b[k] + a[k]) / (DT * DT)).clamp(-3.0, 3.0);
                v[k] += (-(9.81 * q[k] + push) / long - calm * v[k]) * DT;
                q[k] += v[k] * DT;
            }
            (a, b) = (b, c);
            if i % 6 == 0 { out.push((t, q)); }
        }
        let (mut last, mut was) = (0.0, [0.0f32; 2]);
        for (t, q) in out {
            // (along x is a turn about z, along z one about x, the other way round)
            for (d, k, sign) in [(Dof::RZ, 0, 1.0f32), (Dof::RX, 1, -1.0)] {
                let deg = q[k].clamp(-0.5, 0.5).asin().to_degrees() * sign;
                if (deg - was[k]).abs() > 0.02 || t >= end - 0.2 { s.go(self.swing, d, last, t - last, deg, Ease::Line); was[k] = deg; }
            }
            last = t;
        }
        // and at the very end it hangs still
        for d in [Dof::RZ, Dof::RX] { s.go(self.swing, d, end, 0.5, 0.0, Ease::Soft); }
    }
}
/// How high over the rails of a bridge its ropes come off the drum.
pub const DRUM: f32 = 1.20;
/// How high over the floor of the foundry the two rails lie on which its cranes run, one behind the other: under the feet of whoever comes by on the Line, and over the rim of the breaking deck.
pub fn rails(s: &Spec) -> f32 {
    if s.house == 1 { 6.4 } else { 7.4 }
}
/// How far to either side of the middle they lie. (`Spec::long` is how wide the shaft is, and there are columns in its corners.)
pub fn apart(s: &Spec) -> f32 {
    s.long.max(9.0) * 0.5 - 1.15
}
/// How far to either side a crab can go.
pub fn reach(s: &Spec) -> f32 {
    apart(s) - 1.15
}
/// The rails themselves, from one z to another, and what carries them: ribs as high as a house that stand in the floor in pairs, at these places. Whoever stands between them stands in a chest.
pub fn runway(k: &mut Bench, s: &Spec, from: f32, to: f32, ribs: &[f32]) {
    let (h, high) = (apart(s), rails(s));
    let bone = if s.house == 1 { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    k.both(|k| {
        k.beam([h + 0.07, high - 0.05, from], [h + 0.07, high - 0.05, to], 0.10, 0.10, S::STEEL);
        k.beam([h + 0.07, high - 0.27, from], [h + 0.07, high - 0.27, to], 0.22, 0.34, S::BLACK_IRON);
        for z in [from + 0.05, to - 0.05] { k.cube([h + 0.07, high + 0.10, z], [0.30, 0.42, 0.14], S::HAZARD); }
        for z in ribs {
            let z = *z;
            k.gut(&[(v(h + 0.62, 0.10, z), 0.24), (v(h + 0.70, 0.50, z), 0.15), (v(h + 0.86, high * 0.30, z + 0.03), 0.145), (v(h + 0.88, high * 0.60, z - 0.02), 0.155), (v(h + 0.62, high - 0.75, z), 0.17), (v(h + 0.10, high - 0.42, z), 0.13)], 8, bone);
            k.stand([h + 0.62, 0.0, z], [0.74, 0.12, 0.74], S::BLACK_IRON);
            // (one has cracked, and has been splinted)
            if (z * 7.0) as i32 % 3 == 0 { k.gut(&[(v(h + 1.00, high * 0.24, z), 0.05), (v(h + 1.06, high * 0.44, z), 0.055), (v(h + 1.00, high * 0.62, z), 0.045)], 6, S::STEEL); for y in [0.28f32, 0.42, 0.57] { k.tube([h + 0.87, high * y - 0.05, z], [h + 0.87, high * y + 0.05, z], 0.20, 9, S::RUSTED); } }
            k.tendons([h + 0.80, high * 0.62, z], [h + 0.07, high - 0.46, z - 0.75], [h + 0.07, high - 0.46, z + 0.75], 4, 0.032, S::SINEW_DARK);
        }
    });
}
/// The bridge and the crab of a crane on those rails: two lattice girders, a carriage at either end, an engine, a drum with a rope on it. What hangs is made by `load` on the part `hoist`, whose joint
/// rests `rest` above the floor; `cab` is made on the crab. Says which parts the ropes go between: the crab (from [`DRUM`]) and the hoist.
pub fn crane(k: &mut Bench, s: &Spec, rest: f32, wide: f32, cab: impl FnOnce(&mut Bench), load: impl FnOnce(&mut Bench)) -> (Id, Id) {
    let bone = if s.house == 1 { S::BLACK_IRON } else { S::BONE };
    let plate = if s.house == 1 { S::PLATE_DARK } else { S::PLATE_RUST };
    let (high, h) = (rails(s), apart(s));
    let bridge = k.bone("bridge", [0.0, high, 0.0]);
    k.on(bridge, |k| {
        for z in [-wide, wide] {
            k.girder([-h, 0.55, z], [h, 0.55, z], 0.62, 0.085, S::BLACK_IRON);
            // the rail on top of it
            k.beam([-h, 0.90, z], [h, 0.90, z], 0.10, 0.09, S::STEEL);
        }
        // ---- a carriage at each end, on two wheels
        k.both(|k| {
            k.cube([h - 0.12, 0.52, 0.0], [0.34, 0.42, wide * 2.0 + 1.2], S::PLATE_DARK).band(F::Sides, 0.02, 0.08, S::HAZARD);
            for z in [-wide - 0.36, wide + 0.36] { k.tube([h - 0.02, 0.24, z], [h + 0.16, 0.24, z], 0.24, 10, S::STEEL); }
            // (what the bridge is carried by has grown fast to it)
            k.tendons([h - 0.2, 0.70, 0.0], [h - 1.3, 0.88, -wide], [h - 1.3, 0.88, wide], 4, 0.035, S::SINEW_DARK);
        });
        // ---- a walk along it; nobody could stand upright there, for the Line goes by over it
        k.sheet([-h + 0.3, 0.92, wide + 0.10], [h * 2.0 - 0.6, 0.0, 0.0], [0.0, 0.0, 0.45], S::GRATE);
        k.beam([-h + 0.3, 1.22, wide + 0.53], [h - 0.3, 1.22, wide + 0.53], 0.04, 0.04, S::IRON);
        for i in 0..4 { let x = (h - 0.3) * (i as f32 / 1.5 - 1.0); k.beam([x, 0.92, wide + 0.53], [x, 1.22, wide + 0.53], 0.035, 0.035, S::IRON); }
        k.socket("rail.l", [-h - 0.07, -0.02, 0.0], [-1.0, 0.0, 0.0]);
        k.socket("rail.r", [h + 0.07, -0.02, 0.0], [1.0, 0.0, 0.0]);
    });
    let crab = k.on(bridge, |k| k.bone("crab", [0.0; 3]));
    k.on(crab, |k| {
        // ---- four wheels on the bridge, a frame, a drum
        for (x, z) in [(-0.62, -wide), (0.62, -wide), (-0.62, wide), (0.62, wide)] { k.tube([x, 1.08, z - 0.07], [x, 1.08, z + 0.07], 0.155, 9, S::STEEL); }
        for z in [-wide, wide] { k.cube([0.0, 1.16, z], [1.72, 0.22, 0.10], plate); }
        for x in [-0.74, 0.74] { k.cube([x, 1.16, 0.0], [0.16, 0.24, wide * 2.0], plate); }
        k.tube([-0.60, 1.38, 0.0], [0.60, 1.38, 0.0], 0.25, 12, S::IRON);
        k.tube([-0.40, 1.38, 0.0], [0.40, 1.38, 0.0], 0.29, 12, S::COIL.dyed(0x505050, 0.8).lit(0.6));
        for x in [-0.64, 0.64] { k.cube([x, 1.30, 0.0], [0.10, 0.44, 0.40], plate); k.gear([x * 1.14, 1.38, 0.0], [1.0, 0.0, 0.0], 0.34, 18, 0.05, 0.07, S::IRON); }
        k.cube([0.30, 1.42, wide * 0.72], [0.70, 0.30, 0.36], S::PLATE_DARK).vents(F::Sides, [0.10, 0.12], [0.03, 0.14], [0.09, 0.0], [5, 1], crate::paint::VOID);
        // ---- it is humped: there are vertebrae over the drum
        k.spine(&[[-0.95, 1.22, 0.0], [-0.50, 1.62, 0.0], [0.0, 1.74, 0.0], [0.50, 1.62, 0.0], [0.95, 1.22, 0.0]], [0.0, 1.0, 0.0], 0.24, 0.22, bone);
        k.ribs([-0.45, 1.58, 0.0], [0.45, 1.58, 0.0], [0.0, 1.0, 0.0], 4, 1.20, 0.54, 0.035, bone);
        cab(k);
        let swing = k.bone("swing", [0.0, DRUM, 0.0]);
        let hoist = k.on(swing, |k| k.bone("hoist", [0.0, rest - high - DRUM, 0.0]));
        k.on(hoist, load);
        (crab, hoist)
    })
}

// ------------------------------------------------------------------------------------------------ scrap

/// A piece of what is thrown in: wheels, pipes, plate, a lid, somebody's shin.
pub fn scrap(k: &mut Bench, i: usize) {
    match i % 9 {
        0 => k.gear([0.0; 3], [0.0, 1.0, 0.0], 0.26, 11, 0.06, 0.07, S::RUSTED),
        1 => { k.pipe(&[[-0.34, 0.0, 0.0], [0.05, 0.0, 0.0], [0.16, 0.20, 0.0]], 0.055, 7, S::COPPER_PIPE); }
        2 => { k.cube([0.0; 3], [0.46, 0.03, 0.34], S::PLATE_RUST); k.cube_r([0.20, 0.08, 0.0], [0.03, 0.18, 0.32], [0.0, 0.0, 14.0], S::PLATE_RUST); }
        3 => { k.gut(&[(Vec3::new(0.0, 0.26, 0.0), 0.055), (Vec3::new(0.0, 0.0, 0.02), 0.048), (Vec3::new(0.0, -0.22, 0.0), 0.036), (Vec3::new(0.0, -0.27, -0.06), 0.045), (Vec3::new(0.0, -0.28, -0.16), 0.022)], 6, S::SHELL); }
        4 => { k.lathe([0.0, -0.10, 0.0], [0.0, 1.0, 0.0], &[[0.18, 0.0], [0.20, 0.05], [0.20, 0.20], [0.10, 0.26]], 9, S::ENAMEL_GREEN); }
        5 => { k.beam([-0.36, 0.0, 0.0], [0.36, 0.04, 0.0], 0.07, 0.07, S::IRON); k.beam([0.1, 0.0, -0.2], [0.14, 0.02, 0.2], 0.05, 0.05, S::IRON); }
        6 => { k.coil([-0.16, 0.0, 0.0], [0.16, 0.0, 0.0], 0.11, 7); }
        7 => { k.gut(&[(Vec3::new(0.0, 0.22, 0.0), 0.042), (Vec3::new(0.0, 0.0, 0.03), 0.038), (Vec3::new(0.0, -0.18, 0.0), 0.030)], 6, S::ENAMEL_RED); k.cube([0.0, -0.23, 0.0], [0.07, 0.10, 0.04], S::RUBBER); }
        _ => { k.cube([0.0; 3], [0.30, 0.22, 0.26], S::TANK).panel(F::Sides, 0.04); }
    }
}

