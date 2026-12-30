//! The Tuner. High in the nave, on a ring under the Pointsman's cage, hangs a chest: twenty ribs with hide between them, ten metres across, that open and shut like a bellows; the house breathes with it. Round it
//! go four arms with a baton of bone each, and beat time; and out of it look eight ear trumpets, each on a neck of its own. It has no eyes. Somebody is in there, all the same; one has never seen who. It
//! turns a trumpet to whoever is loudest, and it is never satisfied. (Run by a head, that nobody sees: it has no collar for it.)
//!
//! Its origin is the middle of its ring, on the axis of the mast; `Spec::long` is how far out the ring is (nought: as in that house). `Job::at`: what it is about, in its own room: a press, or whoever is loud.
//! `Job::much`: for so many beats it holds on.
//!
//! What it does (`Deed`): `beat`: `Serve(0)` at the end; `hold`: `Serve(1)` on the beat on which it lets go; `higher`: `Serve(2)`; `again`: `Serve(3)`, on the beat on which it begins anew.

use super::foundry::lamp_on;
use super::tower_kit::{after, beat, ease, first, next, secs};
use super::*;
use crate::arm::{Size, Tool};
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Voice, What};
use crate::stuff as S;
use glam::Quat;
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "tuner",
    name: "the Tuner",
    sort: Sort::Station,
    room: [11.0, 11.0, 5.0],
    options: &[
        Choice { id: "beat", name: "Beat time", about: "Four batons of bone, and the whole house goes by them.", takes: takes::NOTHING },
        Choice { id: "hold", name: "Hold it", about: "A raised baton, and nothing falls. For as long as those below hold their breath.", takes: takes::NOTHING },
        Choice { id: "higher", name: "A little higher", about: "It turns a trumpet to whoever is loudest. They had it a moment ago.", takes: takes::NOTHING },
        Choice { id: "again", name: "Once more", about: "Somebody has cried off the beat. That is done again, from the beginning.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [-1.6, 26.0, -14.0, 15.0],
};
use Temper::*;
use Voice::{Head, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    l(Head, "beat", Any, "And. Two. Three. Four."),
    l(Head, "beat", Exact, "One hundred and three to the minute. Not one hundred and four."),
    l(Head, "beat", Fond, "That was nearly together. I could have wept."),
    l(Head, "beat", Sour, "Who is dragging? The left wall is dragging."),
    l(Head, "hold", Any, "Hold it. Hold it. Not yet."),
    l(Head, "hold", Exact, "It falls when I say. Breathe when I say."),
    l(Head, "hold", Fond, "Listen to that. Sixty people, and not one of them breathes."),
    l(Head, "hold", Sour, "Somebody breathed."),
    l(Head, "falls", Any, "And now."),
    l(Head, "higher", Any, "A little higher. You had it a moment ago."),
    l(Head, "higher", Exact, "That was a B. I asked for a C."),
    l(Head, "higher", Fond, "Such a voice. Don't hold it back for my sake."),
    l(Head, "higher", Sour, "No. No. No."),
    l(Head, "higher", Soft, "I don't mean it unkindly. It is only that I can hear it."),
    l(Head, "higher", Keen, "There! That one! Keep that one! Everybody else be quiet!"),
    l(Head, "again", Any, "Off the beat. Once more, please, from the beginning."),
    l(Head, "again", Exact, "You were a quarter early. Whoever has him: once more."),
    l(Head, "again", Fond, "We'll take it again. It isn't a punishment. It is a rehearsal."),
    l(Head, "again", Sour, "Again."),
    l(Watcher, "hold", Any, "Don't breathe. As long as he has his arm up nothing comes down."),
    l(Watcher, "again", Any, "They're putting her back. They're putting her back to do it over."),
    l(Watcher, "higher", Warns, "Cry on the beat! If you have to, cry on the beat!"),
];

const RIBS: usize = 20;
const HORNS: usize = 8;
const BATONS: usize = 4;
/// How far out its ring is.
pub fn round_it(s: &Spec) -> f32 {
    if s.long > 0.5 { s.long } else if s.house == 1 { 3.6 } else { 5.0 }
}
/// A place on a circle about the mast: degrees from the front to its left.
fn at(deg: f32, r: f32, y: f32) -> P3 {
    let (sn, c) = deg.to_radians().sin_cos();
    [sn * r, y, -c * r]
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    let hide = if black { S::ENAMEL_RED.lit(0.55) } else { S::HIDE };
    let r = round_it(s);
    let big = r / 5.0;
    idle::build(k);
    // ------------------------------------------------------------------ the ring it goes on, hung from the cage above by eight rods; and a gallery of teeth on it, that counts
    let circle = |r: f32, y: f32, n: usize, t: f32| -> Vec<(Vec3, f32)> { (0..=n).map(|i| (Vec3::from(at(i as f32 / n as f32 * 360.0, r, y)), t)).collect() };
    k.gut(&circle(r, 0.09, 40, 0.055), 6, S::IRON);
    k.gut(&circle(r, -0.09, 40, 0.060), 6, S::STEEL);
    for i in 0..20 { k.beam(at(i as f32 * 18.0, r, -0.09), at(i as f32 * 18.0, r, 0.09), 0.05, 0.05, S::BLACK_IRON); }
    for i in 0..8 { let d = i as f32 * 45.0 + 22.5; k.tube(at(d, r, 0.10), at(d, 2.75, 1.90), 0.028, 6, S::STEEL); k.lathe(at(d, r, 0.12), [0.0, 1.0, 0.0], &[[0.09, 0.0], [0.07, 0.05], [0.03, 0.12]], 8, S::IRON); }
    k.gut(&circle(0.96, -0.25, 24, 0.060), 6, S::IRON);
    for i in 0..10 { let d = i as f32 * 36.0; k.beam(at(d, 0.96, -0.25), at(d, r - 0.05, -0.02), 0.05, 0.08, S::BLACK_IRON); }
    // ------------------------------------------------------------------ the chest: ribs that hang from the ring and close towards the mast, and on each a leaf of hide that lies over the next one's
    // (flat, like a hand that is about to close: people walk to the mast under it)
    let line: Vec<Vec3> = [[0.0f32, 0.0f32], [0.14, -0.38], [0.02, -0.78], [-0.34, -1.10], [-0.95, -1.27], [-1.75, -1.24], [-2.55, -1.02]].iter().map(|p| Vec3::new(0.0, p[1], -p[0] * big)).collect();
    for i in 0..RIBS {
        let deg = i as f32 / RIBS as f32 * 360.0;
        k.part_r(&format!("rib.{i}"), at(deg, r - 0.22 * big, -0.16), [0.0, -deg, 0.0], |k| {
            k.tube([-0.10, 0.0, 0.0], [0.10, 0.0, 0.0], 0.055, 8, S::STEEL);
            let t = [0.085f32, 0.080, 0.075, 0.070, 0.058, 0.040, 0.016];
            // (one is a length of rail: somebody has mended it with what there was)
            if i == 13 && s.variant != 2 { k.pipe(&line.iter().map(|p| (*p).into()).collect::<Vec<P3>>(), 0.050, 7, S::RUSTED); for p in [1usize, 3] { k.cube(line[p].into(), [0.17, 0.10, 0.17], S::IRON); } } else { k.gut(&line.iter().zip(t).map(|(p, t)| (*p, t * (0.8 + 0.2 * big))).collect::<Vec<_>>(), 6, bone); }
            // the leaf: from the second joint down, wide where the chest is wide
            for w in 0..5 {
                let (a, b) = (line[w], line[w + 1]);
                let wide = |p: Vec3| ((r - 0.22 * big - p.z.max(0.0) * 1.0 + (-p.z).max(0.0)).max(0.5) * TAU / RIBS as f32 * 0.60).max(0.10);
                let (wa, wb) = (wide(a), wide(b));
                let n = (b - a).cross(Vec3::X).normalize_or(Vec3::Z) * 0.02;
                k.hull([(b - Vec3::X * wb - n).into(), (b + Vec3::X * wb - n).into(), (b + Vec3::X * wb + n).into(), (b - Vec3::X * wb + n).into(), (a - Vec3::X * wa - n).into(), (a + Vec3::X * wa - n).into(), (a + Vec3::X * wa + n).into(), (a - Vec3::X * wa + n).into()], hide);
            }
            k.gut(&[(line[1] + Vec3::Z * 0.10, 0.012), (line[3] + Vec3::new(0.0, 0.10, 0.20) * big, 0.020), (line[5] + Vec3::new(0.0, 0.12, 0.05), 0.010)], 4, if black { S::SINEW_DARK } else { S::SINEW });
        });
    }
    // what burns in it: one sees it through the hide, and it goes dark when it breathes in
    for i in 0..6 { let d = i as f32 * 60.0 + 15.0; k.tube(at(d, 0.96, -0.25), at(d, 1.10, -0.87), 0.014, 5, S::IRON); }
    k.part("glow.breath", [0.0, -0.85, 0.0], |k| { k.gut(&circle(1.10, 0.0, 16, 0.045), 5, if black { S::LAMP_RED } else { S::LAMP_AMBER }); k.lamp([0.0, -0.4, -1.2], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.55, 0.22] }, 9.0); });
    k.lamp([0.0, -1.1, 1.2], if black { [1.0, 0.16, 0.08] } else { [1.0, 0.55, 0.22] }, 7.0);
    // ------------------------------------------------------------------ eight ears, each on a neck of hose; they come out between the ribs, and turn
    for i in 0..HORNS {
        let deg = 18.0 + i as f32 * 45.0;
        let e = 0.80 + 0.35 * ((i * 3) % 4) as f32 / 3.0;
        k.part_r(&format!("horn.{i}"), at(deg, r + 0.34, -0.36 - 0.20 * (i % 3) as f32), [0.0, -deg, 0.0], |k| {
            k.gut(&[(Vec3::new(0.0, 0.10, 0.52), 0.070), (Vec3::new(0.0, -0.02, 0.28), 0.060), (Vec3::ZERO, 0.075)], 7, S::HOSE);
            k.lathe([0.0; 3], [0.0, 0.0, 1.0], &[[0.06, -0.07], [0.11, -0.03], [0.11, 0.03], [0.06, 0.07]], 9, S::IRON);
            k.part(&format!("bell.{i}"), [0.0; 3], |k| {
                k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.045, 0.0], [0.055, 0.22 * e], [0.090, 0.50 * e], [0.175, 0.76 * e], [0.330, 0.94 * e], [0.415, 1.0 * e], [0.425, 1.02 * e], [0.405, 1.03 * e], [0.300, 0.95 * e], [0.140, 0.74 * e], [0.050, 0.46 * e]], 16, if i % 3 == 1 { S::COPPER } else { bright });
                k.gut(&[(Vec3::new(0.0, 0.05, -0.02), 0.020), (Vec3::new(0.0, 0.17, -0.20 * e), 0.026), (Vec3::new(0.0, 0.10, -0.44 * e), 0.016)], 5, if black { S::SINEW_DARK } else { S::SINEW });
                k.part(&format!("skin.{i}"), [0.0, 0.0, -0.62 * e], |k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.105, 0.0], [0.100, 0.012], [0.012, 0.030]], 10, S::HIDE); });
            });
        });
    }
    // ------------------------------------------------------------------ four who beat time: a carriage on the ring, a long arm, and a baton that was a thigh bone once, and is not the only one
    k.bare = true;
    for i in 0..BATONS {
        let deg = 45.0 + i as f32 * 90.0;
        let c = k.bone_r(&format!("car.{i}"), at(deg, r, 0.0), [0.0, -deg, 0.0]);
        k.on(c, |k| {
            k.cube([0.0, -0.20, 0.0], [0.62, 0.16, 0.26], S::BLACK_IRON).band(F::Sides, 0.02, 0.05, S::HAZARD);
            for x in [-0.22f32, 0.22] { for z in [-0.085f32, 0.085] { k.tube([x, -0.02, z - 0.02], [x, -0.02, z + 0.02], 0.075, 9, S::STEEL); } }
            k.arm(&format!("arm.{i}"), [0.0, -0.28, 0.0], [180.0, 0.0, 0.0], Size { upper: 0.86, fore: 0.90, heft: 0.090 }, if black { crate::arm::Make::Insect } else { crate::arm::Make::Bone }, Tool::Hand(0.27));
        });
        let t = k.arms[i].tool;
        k.on(t, |k| k.part_r(&format!("baton.{i}"), [0.0, -0.20, -0.055], [-78.0, 0.0, 0.0], |k| {
            k.gut(&[(Vec3::new(0.0, 0.34, 0.0), 0.046), (Vec3::new(0.0, 0.24, 0.0), 0.034), (Vec3::new(0.0, 0.0, 0.0), 0.024), (Vec3::new(0.0, -0.70, 0.0), 0.016), (Vec3::new(0.0, -1.18, 0.0), 0.009)], 6, if black { S::STEEL } else { S::BONE });
            k.tube([0.0, -1.16, 0.0], [0.0, -1.24, 0.0], 0.016, 6, S::LAMP_RED);
            k.lamp([0.0, -1.24, 0.0], [1.0, 0.18, 0.10], 1.6);
        }));
    }
    k.bare = false;
    // ------------------------------------------------------------------ a tuning fork as long as a man, with which it is all compared; and on the ring stands a metronome out of somebody's parlour, that nobody has stopped
    k.on(crate::kit::BASE, |k| {
        k.beam(at(0.0, r - 0.4, -0.10), at(0.0, r - 1.0, 0.32), 0.05, 0.05, S::IRON);
        k.part("fork", at(0.0, r - 1.0, 0.32), |k| { k.tube([0.0, 0.0, 0.0], [0.0, -0.30, 0.0], 0.030, 7, S::STEEL); for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(0.0, -0.30, 0.0), 0.034), (Vec3::new(0.10 * x, -0.40, 0.0), 0.034), (Vec3::new(0.12 * x, -0.60, 0.0), 0.034), (Vec3::new(0.12 * x, -1.62, 0.0), 0.036)], 6, S::BLADE); } });
        let m = at(200.0, r, 0.16);
        k.taper(m, [0.15, 0.13], [m[0], m[1] + 0.26, m[2]], [0.06, 0.05], if black { S::BLACK_IRON } else { S::HIDE.dyed(0x5C3A22, 0.7) });
        k.part("tick", [m[0], m[1] + 0.05, m[2] - 0.075], |k| { k.cube([0.0, 0.11, 0.0], [0.008, 0.24, 0.006], S::STEEL); k.cube([0.0, 0.15, 0.0], [0.030, 0.024, 0.012], bright); });
    });
    k.socket("mien", at(0.0, r + 0.6, -0.8), [0.0, 0.0, -1.0]);
}

/// Where the point of a baton is in the bar, from the middle of its place: across and up, on every quarter of it. Down, in, out, up; as everybody has it.
const FIGURE: [[f32; 2]; 4] = [[0.0, -0.62], [-0.46, -0.10], [0.52, -0.04], [0.06, 0.62]];
/// Where that is at `b` beats (0 .. 4), and how much of a stroke is in it just now.
fn figure(b: f32) -> Vec3 {
    let i = b.floor().rem_euclid(4.0) as usize;
    let u = b - b.floor();
    let (p, q) = (FIGURE[i], FIGURE[(i + 1) % 4]);
    // (it is there on the beat; springs back a little; and is on its way to the next before one has seen it)
    let k = ease((u - 0.34) / 0.66);
    let spring = (u * 7.0).sin() * (-u * 6.0).exp() * 0.16;
    Vec3::new(p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k + spring + 0.10 * (k * (1.0 - k) * 4.0), 0.0)
}
/// Where the hand of the i-th is, on its carriage, with its baton about there; and which way it points.
fn conducts(p: &mut Pose, rig: &Rig, i: usize, q: Vec3, up: f32) {
    let c = rig.bone(&format!("car.{i}"));
    let hand = Vec3::new(q.x * 0.62, -0.62 + q.y * 0.34 + 0.45 * up, -0.78 - 0.08 * q.y);
    let way = Way::With(c, Vec3::new(0.55 * q.x, -0.12 + 0.62 * q.y + 0.7 * up, -0.90).normalize());
    let at = Spot::On(c, hand);
    p.reach[rig.arm(&format!("arm.{i}"))] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.05, shake: Vec3::ZERO });
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (s, c) = (n.seed as u64, n.clock);
    let b = beat(n);
    let r = round_it(sp);
    // ---- it breathes in for four beats and out for four; and the light in it goes the other way
    let u = (b / 8.0).rem_euclid(1.0);
    let full = 0.5 - 0.5 * (u * TAU).cos();
    for i in 0..RIBS { p.turn(rig.bone(&format!("rib.{i}")), Vec3::X, -7.0 + 12.5 * full + 0.8 * stir(c * 0.4 + i as f32 * 0.9, s ^ i as u64)); }
    let glow = lamp_on(rig, "glow.breath");
    p.lamp[glow] *= 1.15 - 0.85 * full;
    if let Some(l) = p.lamp.get_mut(glow + 1) { *l *= 1.10 - 0.80 * full; }
    // ---- the ears: two of them listen to whoever has come, the others to the hall
    let near = since(n.clocks.near.max(n.clocks.stare), 1.0, 2.0);
    for i in 0..HORNS {
        let deg = 18.0 + i as f32 * 45.0;
        let to = Vec3::new(26.0 * stir(c * 0.11, s ^ (30 + i as u64)), -7.0 + 14.0 * stir(c * 0.09, s ^ (40 + i as u64)), 0.0);
        let (mut y, mut x) = (to.x, to.y);
        if let Some(e) = n.eyes { if i % 4 == 0 { let from = Vec3::from(at(deg, r + 0.34, -0.56)); let l = Quat::from_rotation_y(deg.to_radians()) * (e - from); let q = super::matron_kit::towards(Vec3::ZERO, l); y += (q[0].clamp(-70.0, 70.0) - y) * near; x += (q[1].clamp(-72.0, 30.0) - x) * near; } }
        p.turn[rig.bone(&format!("bell.{i}")) as usize] = Quat::from_rotation_y(y.to_radians()) * Quat::from_rotation_x(x.to_radians());
        p.slide(rig.bone(&format!("skin.{i}")), Vec3::NEG_Z * 0.012 * stir(c * 6.0, s ^ (50 + i as u64)));
    }
    // ---- four batons, one figure; and the whole ring of them goes round, once in ninety-six beats
    let around = (b / 96.0).rem_euclid(1.0) * 360.0;
    for i in 0..BATONS {
        let car = rig.bone(&format!("car.{i}"));
        let deg = 45.0 + i as f32 * 90.0;
        let (a, z) = (Vec3::from(at(deg, r, 0.0)), Vec3::from(at(deg + around, r, 0.0)));
        p.slide(car, z - a);
        p.turn(car, Vec3::Y, -around);
        let late = 0.03 * i as f32;
        conducts(p, rig, i, figure((b - late).rem_euclid(4.0)), 0.0);
    }
    let k = b.floor();
    p.turn(rig.bone("tick"), Vec3::Z, 24.0 * if (k as i64) % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - 2.0 * ease((b - k - 0.1) / 0.9)));
    p.turn(rig.bone("fork"), Vec3::X, 1.0 * stir(c * 0.3, s ^ 60) + 0.35 * after(b - k, 1.0) * (c * 90.0).sin());
}

fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let r = round_it(sp);
    let to = if j.at.y > -3.0 { Vec3::new(-6.0, -18.0, -8.0) } else { j.at };
    // (which of the ears is nearest to it, and which arm)
    let deg = to.x.atan2(-to.z).to_degrees();
    let near = |n: usize, from: f32| (0..n).min_by(|a, b| { let d = |i: usize| ((from + i as f32 * 360.0 / n as f32 - deg + 540.0).rem_euclid(360.0) - 180.0).abs(); d(*a).total_cmp(&d(*b)) }).unwrap_or(0);
    let ear = near(HORNS, 18.0);
    let arms: Vec<usize> = (0..BATONS).map(|i| rig.arm(&format!("arm.{i}"))).collect();
    let listens = |s: &mut Score, i: usize, t: f32, long: f32| {
        let d = 18.0 + i as f32 * 45.0;
        let from = Vec3::from(at(d, r + 0.34, -0.56));
        let l = Quat::from_rotation_y(d.to_radians()) * (to - from);
        let q = super::matron_kit::towards(Vec3::ZERO, l);
        let b = rig.bone(&format!("bell.{i}"));
        s.over_from(b, t, long);
        s.go(b, Dof::RY, t, long, q[0].clamp(-100.0, 100.0), Ease::Soft);
        s.go(b, Dof::RX, t, long, q[1].clamp(-86.0, 40.0), Ease::Soft);
    };
    let raised = |s: &mut Score, i: usize, t: f32, long: f32, up: f32, e: Ease| {
        let c = rig.bone(&format!("car.{i}"));
        let mut h = s.hand_at(arms[i], t);
        s.point(&h, Way::With(c, Vec3::new(0.0, -0.25 + 1.0 * up, -0.80).normalize()), long);
        s.to(&mut h, Spot::on(c, [0.0, -0.62 + 0.52 * up, -0.80]), long, e);
        h.t
    };
    match j.option {
        1 => {
            // ---- four arms go up, and stay. It breathes in, and does not breathe out
            s.say(0.6, Voice::Head, "hold");
            for i in 0..BATONS { raised(&mut s, i, 0.15 * i as f32, 1.6, 1.0, Ease::Soft); }
            for i in 0..HORNS { if i == ear || i % 2 == 0 { listens(&mut s, i, 0.4 + 0.1 * i as f32, 1.4); } }
            for i in 0..RIBS { let b = rig.bone(&format!("rib.{i}")); s.over_from(b, 0.3, 1.6); s.go(b, Dof::RX, 0.3, 2.2, 7.0, Ease::Soft); }
            let glow = lamp_on(rig, "glow.breath");
            s.lamp(glow, 0.5, 2.0, 0.25);
            s.say(secs(4.0), Voice::Watcher, "hold");
            let held = secs(if j.much > 0.5 { j.much } else { 12.0 });
            // (a baton trembles, and is quiet again)
            let t = next(j, 2.4 + held, 4.0, 0.0);
            for i in 0..BATONS { let h = s.hand_at(arms[i], t - secs(3.0)); s.shake(&h, 0.8, 0.05, 6.0); }
            s.cue(t - 1.0, What::Dread(0.8));
            s.say(t - 0.7, Voice::Head, "falls");
            for (i, a) in arms.iter().enumerate() { let c = rig.bone(&format!("car.{i}")); let mut h = s.hand_at(*a, t - 0.42); s.point(&h, Way::With(c, Vec3::new(0.0, -0.52, -0.85).normalize()), 0.42); s.to(&mut h, Spot::on(c, [0.0, -0.96, -0.86]), 0.42, Ease::In); }
            for i in 0..RIBS { let b = rig.bone(&format!("rib.{i}")); s.go(b, Dof::RX, t - 0.05, 0.35, -9.0, Ease::In); }
            s.lamp(glow, t, 0.1, 1.5);
            s.deed(t + 0.01, Deed::Serve(1));
            s.sound(t, "arm.mill.breath", Spot::at([0.0, -0.9, 0.0]), 1.0, 0.6);
            s.end(t + secs(3.0));
        }
        2 => {
            // ---- one ear comes down after somebody, and one baton shows them how much is missing
            for i in 0..HORNS { if i == ear || (i + 1) % HORNS == ear || (i + HORNS - 1) % HORNS == ear { listens(&mut s, i, 0.2 + if i == ear { 0.0 } else { 0.5 }, 1.2); } }
            let h = rig.bone(&format!("horn.{ear}"));
            s.go(h, Dof::Z, 0.4, 1.4, -0.45, Ease::Stalk);
            s.go(h, Dof::Y, 0.4, 1.4, -0.30, Ease::Stalk);
            s.say(secs(2.0), Voice::Head, "higher");
            let i = near(BATONS, 45.0);
            let c = rig.bone(&format!("car.{i}"));
            let mut a = s.hand_at(arms[i], secs(1.0));
            for (k, up) in [0.05f32, 0.30, 0.52, 0.70].into_iter().enumerate() { a.t = secs(2.0 + 1.5 * k as f32); s.point(&a, Way::With(c, Vec3::new(0.0, -0.10 + 0.5 * up, -0.95).normalize()), 0.35); s.to(&mut a, Spot::on(c, [0.0, -0.80 + 0.75 * up, -0.95]), 0.35, Ease::Snap); s.sound(a.t, "arm.mill.tick", Spot::on(c, [0.0, -1.0, -1.3]), 0.5, 1.0 + 0.12 * k as f32); }
            s.say(secs(5.0), Voice::Watcher, "higher");
            let t = next(j, secs(9.0), 1.0, 0.0);
            s.deed(t, Deed::Serve(2));
            s.go(h, Dof::Z, t + 0.4, 1.6, 0.0, Ease::Soft);
            s.go(h, Dof::Y, t + 0.4, 1.6, 0.0, Ease::Soft);
            s.end(t + secs(3.0));
        }
        3 => {
            // ---- it raps on the ring, three times; everything stops; and from the beginning
            let t = next(j, secs(2.0), 1.0, 0.0);
            let i = near(BATONS, 45.0);
            let c = rig.bone(&format!("car.{i}"));
            for k in 0..BATONS { if k != i { raised(&mut s, k, 0.2 + 0.1 * k as f32, 0.9, 0.12, Ease::Soft); } }
            let mut h = s.hand_at(arms[i], t - 1.2);
            let over = Spot::on(c, [0.75, -0.55, -0.85]);
            s.point(&h, Way::With(c, Vec3::new(0.55, 0.35, 0.60).normalize()), 0.9);
            s.to(&mut h, over, 1.0, Ease::Soft);
            for k in 0..3 { let q = t + secs(0.5 * k as f32); h.t = q - 0.16; s.to(&mut h, over.off([0.0, 0.16, 0.05]), 0.16, Ease::Hit); s.sound(q, "arm.mill.tap", Spot::on(c, [0.8, 0.0, -0.1]), 0.9, 0.9); s.to(&mut h, over, 0.18, Ease::Out); }
            for i in 0..HORNS { if i == ear || i % 2 == 1 { listens(&mut s, i, t + 0.2, 0.7); } }
            s.say(t + secs(1.6), Voice::Head, "again");
            s.point(&h, Way::With(c, Vec3::new(0.0, -0.35, -0.95).normalize()), 0.7);
            s.to(&mut h, Spot::on(c, [0.0, -0.60, -1.10]), 0.8, Ease::Soft);
            s.wait(&mut h, secs(3.0));
            s.say(t + secs(4.0), Voice::Watcher, "again");
            let b = next(j, t + secs(6.0), 4.0, 0.0);
            for (i, a) in arms.iter().enumerate() { let c = rig.bone(&format!("car.{i}")); let mut h = s.hand_at(*a, b - 0.7); s.point(&h, Way::With(c, Vec3::new(0.0, 0.2, -0.9).normalize()), 0.35); s.to(&mut h, Spot::on(c, [0.0, -0.36, -0.95]), 0.35, Ease::Out); s.point(&h, Way::With(c, Vec3::new(0.0, -0.52, -0.85).normalize()), 0.35); s.to(&mut h, Spot::on(c, [0.0, -0.96, -0.86]), 0.35, Ease::In); }
            s.deed(b + 0.01, Deed::Serve(3));
            s.end(b + secs(2.0));
        }
        _ => {
            s.say(secs(4.0), Voice::Head, "beat");
            let t = secs(16.0);
            s.deed(t - 0.1, Deed::Serve(0));
            s.end(t);
        }
    }
    let _ = (first(j), S::ALL.len());
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the first beat of a bar all four of them are down, whatever bar it is; and nobody's baton comes near the mast.
    #[test]
    fn the_batons_are_down_on_the_first_beat() {
        for house in [0u8, 1] {
            let sp = Spec { house, ..Default::default() };
            let rig = MAKE.bones(&sp);
            for bar in [0u32, 7, 23] {
                let tip = |b: f64| -> Vec<Vec3> {
                    let mut p = rig.still();
                    habit(&rig, &sp, &mut p, &Now { clock: b as f32, beat: b + 1e-3, ..Default::default() });
                    let f = rig.solve(&p, &[]);
                    (0..BATONS).map(|i| f.bones[rig.bone(&format!("baton.{i}")) as usize].transform_point3(Vec3::new(0.0, -1.2, 0.0))).collect()
                };
                let (down, up) = (tip(bar as f64 * 4.0 + 0.12), tip(bar as f64 * 4.0 + 3.05));
                for i in 0..BATONS { assert!(down[i].y < up[i].y - 0.8, "{house} {bar} {i}: {:?} {:?}", down[i], up[i]); assert!(down[i].x.hypot(down[i].z) > 1.6); }
            }
        }
    }
}
