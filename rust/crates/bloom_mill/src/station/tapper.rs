//! The Tapper. As large as a cat, and it goes on the rail of those who hang there, between one frame and the next: four wheels, a neck that it lets down as far as somebody's ears, and at the end of that an
//! ear of brass, a lamp under a hood and a hammer as long as a finger. It taps the iron beside each ear, twice, and listens. Whoever answers is passed. Whoever does not is given a third one, harder, and the
//! lamp. There is nobody in it. It only wants to know that there is somebody in you.
//!
//! Its origin is the rail, and it looks (-z) at whoever it is about just now. Nobody pulls a lever for it: how far it has got with them is said in every picture ([`Tap`]), out of the beat of the house and
//! whether they have answered ([`round`]); so nothing of it is saved, and it stands where it stands for everybody who looks (`works_staff.rs` in the bridge).

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::rig::{Reach, Spot, Way};
use crate::score::Ease;
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "tapper",
    name: "the Tapper",
    sort: Sort::Carrier,
    room: [1.0, 1.0, 1.4],
    options: &[
        Choice { id: "tap", name: "Tap", about: "Twice beside each ear. Whoever answers is passed.", takes: takes::BODY },
        Choice { id: "third", name: "And a third one", about: "Nobody has answered.", takes: takes::BODY },
    ],
    build,
    habit,
    score,
    view: [-0.9, 38.0, 6.0, 3.0],
};

/// Beside whose ear it taps: the cuff of the frame they hang in, to either side of the middle, under the rail, and how far before their face that is.
pub const IRON: P3 = [0.38, -1.10, 0.05];
/// So far before it the frame hangs that it taps at: half the way from one to the next.
pub const FAR: f32 = 0.95;
/// Where its skull is when it goes from one to the next, and when it has let itself down.
const TUCKED: P3 = [0.0, -0.40, -0.05];
const DOWN: P3 = [0.0, -0.98, -0.30];
/// So many bones in its neck.
const BONES: usize = 9;
/// So much larger its head is than it was drawn at first: one has to know it for an ear from the other end of the hall.
const HEAD: f32 = 1.55;
fn grown(k: &mut Bench, f: impl FnOnce(&mut Bench)) {
    k.within(glam::Affine3A::from_scale(Vec3::splat(HEAD)), f);
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON.lit(1.2) } else { S::BONE };
    let bright = if black { S::STEEL } else { S::BRASS };
    // ------------------------------------------------------------------ on the rail: two cheeks, four wheels, and between them a drum for the neck
    k.both(|k| {
        k.hull([[0.095, -0.13, -0.20], [0.125, -0.13, -0.20], [0.125, -0.13, 0.20], [0.095, -0.13, 0.20], [0.095, 0.045, -0.15], [0.120, 0.045, -0.15], [0.120, 0.045, 0.15], [0.095, 0.045, 0.15]], S::IRON);
        k.rivets([0.126, -0.10, -0.15], [0.126, -0.10, 0.15], [1.0, 0.0, 0.0], 4, 0.012, S::STEEL);
    });
    for (i, (x, z)) in [(-0.075f32, -0.13f32), (0.075, -0.13), (-0.075, 0.13), (0.075, 0.13)].into_iter().enumerate() {
        k.part(&format!("wheel{i}"), [x, 0.0, z], |k| { k.tube([-0.020, 0.0, 0.0], [0.020, 0.0, 0.0], 0.054, 8, S::STEEL); k.beam([0.0, -0.045, 0.0], [0.0, 0.045, 0.0], 0.044, 0.014, S::IRON); });
    }
    // its back, that is arched: ribs over the drum, and a spur on each
    k.cube([0.0, -0.155, 0.0], [0.21, 0.06, 0.36], S::BLACK_IRON);
    k.tube([-0.085, -0.215, 0.05], [0.085, -0.215, 0.05], 0.062, 10, bright);
    for x in [-0.092f32, 0.092] { k.tube([x - 0.006, -0.215, 0.05], [x + 0.006, -0.215, 0.05], 0.082, 10, S::IRON); }
    for i in 0..5 {
        let z = -0.17 + 0.085 * i as f32;
        k.both(|k| { k.gut(&[(Vec3::new(0.105, -0.12, z), 0.016), (Vec3::new(0.150, -0.20, z), 0.015), (Vec3::new(0.128, -0.29, z + 0.01), 0.012), (Vec3::new(0.060, -0.335, z + 0.02), 0.005)], 5, bone); });
    }
    k.gut(&[(Vec3::new(0.0, -0.16, 0.19), 0.030), (Vec3::new(0.0, -0.21, 0.26), 0.022), (Vec3::new(0.02, -0.33, 0.29), 0.016), (Vec3::new(0.05, -0.42, 0.25), 0.007)], 6, bone);
    // what it counts: a little wheel of figures, as conductors have them. It has the number of those who have not answered
    k.cube([0.155, -0.075, 0.02], [0.05, 0.075, 0.13], bright).panel(F::R, 0.02);
    k.part("count", [0.183, -0.075, 0.02], |k| { k.tube([-0.004, 0.0, 0.0], [0.006, 0.0, 0.0], 0.030, 10, S::ENAMEL); k.cube([0.008, 0.012, 0.0], [0.004, 0.014, 0.008], S::BLACK_IRON); });
    k.hose_still(&[[-0.10, -0.10, -0.16], [-0.17, -0.18, -0.14], [-0.15, -0.28, -0.02], [-0.06, -0.24, 0.06]], 0.014, S::HOSE);
    // ------------------------------------------------------------------ the skull: small, bare, and half of it is ear
    let skull = k.part("skull", TUCKED, |k| grown(k, |k| {
        k.loft(&[([0.0, 0.075, 0.03], [0.070, 0.070], 2.4), ([0.0, 0.030, 0.015], [0.130, 0.130], 2.4), ([0.0, -0.030, -0.005], [0.135, 0.150], 2.6), ([0.0, -0.085, -0.035], [0.085, 0.110], 2.4)], [0.0, 1.0, 0.0], 8, bone);
        // (what it hears runs up to it over the back of the head)
        k.pipe(&[[0.055, 0.055, 0.045], [0.050, 0.110, 0.055], [0.010, 0.120, 0.035]], 0.010, 5, S::COPPER_PIPE);
        k.tube([-0.080, -0.005, 0.0], [-0.050, -0.005, 0.0], 0.030, 8, S::STEEL);
        // three feelers, by which it knows how far off somebody is
        for (a, b) in [([-0.05f32, -0.05f32, -0.05f32], [-0.23f32, -0.13f32, -0.20f32]), ([0.02, -0.08, -0.07], [0.03, -0.25, -0.24]), ([0.06, -0.03, -0.05], [0.21, -0.16, -0.17])] { k.gut(&[(a.into(), 0.0030), ((Vec3::from(a) + Vec3::from(b)) * 0.5 + Vec3::Y * 0.025, 0.0022), (b.into(), 0.0014)], 4, S::STEEL); }
    }));
    // the ear: it turns, and looks for where the breath is
    k.on(skull, |k| k.part("ear", [0.070, 0.085, -0.015], |k| grown(k, |k| {
        k.tube([0.0, -0.045, 0.0], [0.0, 0.012, 0.0], 0.020, 7, S::STEEL);
        if black {
            // (three leaves of black lacquer, red within)
            for (i, deg) in [0.0f32, 62.0, -62.0].into_iter().enumerate() {
                k.turned([0.0, 0.02, 0.0], [0.0, 0.0, deg], |k| { k.loft(&[([0.0, 0.010, 0.012], [0.030, 0.020], 2.2), ([0.0, 0.090, -0.040], [0.115, 0.018], 2.4), ([0.0, 0.180, -0.090], [0.120, 0.012], 2.6), ([0.0, 0.235, -0.105 - 0.01 * i as f32], [0.030, 0.008], 2.2)], [0.0, 1.0, -0.45], 8, S::BLACK_IRON.lit(0.55)); k.loft(&[([0.0, 0.040, -0.018], [0.040, 0.012], 2.2), ([0.0, 0.095, -0.054], [0.082, 0.010], 2.4), ([0.0, 0.172, -0.098], [0.080, 0.008], 2.6)], [0.0, 1.0, -0.45], 7, S::ENAMEL_RED); });
            }
        } else {
            k.lathe([0.0, 0.015, 0.045], [0.0, 0.22, -1.0], &[[0.020, 0.0], [0.024, 0.05], [0.042, 0.10], [0.090, 0.155], [0.150, 0.185], [0.158, 0.192], [0.150, 0.196], [0.082, 0.158], [0.030, 0.105]], 14, bright);
            k.gut(&[(Vec3::new(0.0, 0.015, 0.050), 0.021), (Vec3::new(0.0, -0.005, 0.090), 0.018), (Vec3::new(-0.010, -0.050, 0.095), 0.013), (Vec3::new(-0.020, -0.080, 0.055), 0.008)], 6, bright);
        }
        // the skin of a drum, deep in there; it trembles when somebody breathes
        k.part("drum", [0.0, 0.043, -0.068], |k| { k.lathe([0.0; 3], [0.0, 0.22, -1.0], &[[0.030, 0.0], [0.030, 0.004], [0.004, 0.010]], 9, S::HIDE); });
    })));
    // the lamp, under a hood like a miner's
    k.on(skull, |k| k.part("glow.lamp", [-0.093, 0.015, -0.116], |k| grown(k, |k| {
        k.lathe([0.0, 0.0, 0.035], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.045, 0.012], [0.052, 0.040], [0.052, 0.052]], 9, S::BLACK_IRON);
        k.lathe([0.0, 0.0, -0.006], [0.0, 0.0, -1.0], &[[0.042, 0.0], [0.040, 0.012], [0.022, 0.022]], 9, if black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.loft(&[([0.0, 0.056, 0.020], [0.120, 0.010], 2.6), ([0.0, 0.066, -0.030], [0.126, 0.010], 2.6), ([0.0, 0.052, -0.075], [0.100, 0.008], 2.4)], [0.0, 0.0, -1.0], 8, if black { S::PLATE_DARK } else { S::ENAMEL });
        k.lamp([0.0, 0.0, -0.08], if black { [0.66, 0.84, 1.0] } else { [1.0, 0.72, 0.38] }, 2.6);
    })));
    // the hammer: three bones over its brow, as an insect lifts a leg
    k.bare = true;
    let a = k.on(skull, |k| k.arm("hammer", [0.0, 0.105, 0.055], [0.0, 0.0, 0.0], Size { upper: 0.42, fore: 0.44, heft: 0.028 }, if black { Look::Insect } else { Look::Bone }, Tool::Bare(0.050)));
    k.bare = false;
    k.at_home(a, [0.0, 0.14, -0.30], [0.0, -1.0, -0.2]);
    let t = k.arms[a].tool;
    k.on(t, |k| { k.tube([0.0, -0.042, -0.050], [0.0, -0.042, 0.044], 0.019, 8, S::STEEL); k.tube([0.0, -0.042, -0.060], [0.0, -0.042, -0.046], 0.025, 8, bright); k.cone([0.0, -0.042, 0.042], [0.0, -0.042, 0.078], 0.017, 0.005, 6, S::STEEL); });
    // ------------------------------------------------------------------ the neck: out of the drum, bone by bone
    let one = super::throat::vertebra(k, bone);
    let links = (0..BONES).map(|i| {
        let b = k.free_bone(format!("neck.{i}"));
        let w = 0.066 - 0.018 * i as f32 / BONES as f32;
        k.on(b, |k| { k.put(&one, glam::Affine3A::from_scale_rotation_translation(Vec3::new(w, 0.085, w), Quat::from_rotation_y(std::f32::consts::PI), Vec3::ZERO)); k.tube([0.0, -0.052, 0.0], [0.0, 0.052, 0.0], 0.0085, 5, S::SINEW_DARK); });
        b
    }).collect();
    k.joins.push(crate::rig::Join::Cord(crate::rig::Cord { links, a: (crate::kit::BASE, Vec3::new(0.0, -0.215, 0.0), Vec3::new(0.0, -1.0, -0.2)), b: (skull, Vec3::new(0.0, 0.110, 0.055), Vec3::new(0.0, 1.0, 0.35)), long: 0.095 * BONES as f32, stiff: 2.4, hang: 0.0, chain: false, live: 0.0 }));
}

/// How far it has got with somebody.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tap {
    /// 0 it is on its way .. 1 it has let itself down beside their ears
    pub down: f32,
    /// to which side its skull is (+1: towards +x, their left as they look at it), and how far it has bent towards them, metres
    pub side: f32,
    pub near: f32,
    /// the hammer: on which side, and how far it is off the iron, metres; the rest of the time it has it over its brow
    pub hit: Option<(f32, f32)>,
    /// where the ear is turned: about y, about x, degrees
    pub ear: [f32; 2],
    /// how brightly the lamp burns, 0 .. 1.4
    pub lamp: f32,
    /// it nods, 0 .. 1: that will do
    pub nods: f32,
    /// how far it has rolled, metres; what time it is; how many it has written down
    pub run: f32,
    pub clock: f32,
    pub count: u32,
}
/// One beat of the house, seconds.
const BEAT: f32 = 1.165;
fn s01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// When it taps, in beats since it has come to somebody: twice on the one side, twice on the other; and once more, if it has had no answer.
pub const TAPS: [(f32, f32, f32); 5] = [(1.0, -1.0, 0.6), (1.5, -1.0, 0.6), (2.5, 1.0, 0.6), (3.0, 1.0, 0.6), (7.0, 0.0, 1.0)];
/// So long it is about somebody who answers, and about somebody who does not: beats.
pub const PASSES: f32 = 6.0;
pub const STAYS: f32 = 10.0;
/// What it does `b` beats after it has come to somebody who has answered on that beat (nought: with whatever it was, a word, a knock, a breath), or has not. `seed`: whose turn it is, so that no two are alike.
pub fn round(b: f32, seed: u64, answers: Option<f32>, clock: f32) -> Tap {
    let first = if crate::dice::at(1, 7, seed) < 0.5 { -1.0 } else { 1.0 };
    let answered = answers.filter(|a| b >= *a && *a < 6.4);
    let end = if answers.is_some_and(|a| a < 6.4) { PASSES.max(answers.unwrap_or(0.0) + 1.6) } else { STAYS };
    let down = s01(b / 0.8) * (1.0 - s01((b - end + 0.9) / 0.9));
    let third = answers.is_none_or(|a| a >= 6.4);
    // ---- between two taps on one side the skull stays; from the one side to the other it goes across under their eyes
    let side = first * (-s01((b - 0.2) / 0.6) + 2.0 * s01((b - 1.75) / 0.6) - s01((b - 3.4) / 0.7)) + if third { first * 0.9 * (s01((b - 6.2) / 0.5) - s01((b - 8.2) / 0.7)) } else { 0.0 };
    let mut hit = None;
    for (n, (at, s, loud)) in TAPS.into_iter().enumerate() {
        if n == 4 && !third { continue; }
        let s = if n == 4 { first } else { s * -first * -1.0 };
        let u = b - at;
        // (lifted, and let fall; the harder one is lifted higher, and longer: one sees it coming)
        let long = if n == 4 { 0.9 } else { 0.42 };
        if u > -long && u < 0.34 { let up = 0.10 + 0.16 * (loud - 0.6) / 0.4; let off = if u < 0.0 { up * s01((u + long) / (long * 0.55)) * (1.0 - ((u + long * 0.32) / (long * 0.32)).clamp(0.0, 1.0).powi(2)) } else { 0.035 * s01(u / 0.12) }; hit = Some((s, off)); }
    }
    let listens = s01((b - 3.4) / 0.6);
    let nods = answered.map_or(0.0, |a| { let u = b - a - 0.25; if u > 0.0 { (u * 5.0).sin().max(0.0) * (1.0 - s01(u / 1.2)) } else { 0.0 } });
    // (it cannot make out where that comes from, and turns after it; and when it has heard something it holds quite still)
    let seeks = listens * (1.0 - answered.map_or(0.0, |a| s01((b - a) / 0.2)));
    let ear = [seeks * 34.0 * stir(clock * 0.9, seed ^ 3) - 26.0 * side, seeks * 12.0 * stir(clock * 0.7, seed ^ 4)];
    let near = 0.12 * listens * (1.0 - s01((b - end + 1.0) / 0.6)) + if third { 0.10 * s01((b - 7.2) / 0.6) * (1.0 - s01((b - end + 1.0) / 0.6)) } else { 0.0 };
    let lamp = 0.45 + 0.35 * down + if third { 0.6 * s01((b - 7.0) / 0.1) * (1.0 - s01((b - end + 0.8) / 0.5)) } else { 0.0 } - 0.5 * answered.map_or(0.0, |a| s01((b - a) / 0.3) * (1.0 - s01((b - a - 0.7) / 0.5)));
    Tap { down, side, near, hit, ear, lamp, nods, run: 0.0, clock, count: 0 }
}

/// It stands so.
pub fn taps(rig: &Rig, p: &mut Pose, q: &Tap) {
    let b = |n: &str| rig.bone(n);
    let c = q.clock;
    // ---- the skull hangs at the end of its neck; it is never quite still
    let at = Vec3::from(TUCKED).lerp(DOWN.into(), q.down) + Vec3::new(0.17 * q.side * q.down, 0.0, -q.near) + Vec3::new(stir(c * 0.8, 5), stir(c * 0.7, 6), stir(c * 0.6, 7)) * 0.012;
    p.slide(b("skull"), at - Vec3::from(TUCKED));
    p.turn(b("skull"), Vec3::Y, -20.0 * q.side * q.down + 5.0 * stir(c * 0.5, 8));
    p.turn(b("skull"), Vec3::X, 12.0 * (1.0 - q.down) - 16.0 * q.nods - 6.0 * q.near / 0.22);
    p.turn(b("skull"), Vec3::Z, 9.0 * stir(c * 0.33, 9) * q.down);
    p.turn(b("ear"), Vec3::Y, q.ear[0]);
    p.turn(b("ear"), Vec3::X, q.ear[1]);
    p.slide(b("drum"), Vec3::NEG_Z * 0.004 * stir(c * 7.0, 11) * q.down);
    if let Some(l) = rig.lamps.iter().position(|l| l.bone == b("glow.lamp")) { p.lamp[l] = q.lamp * (0.95 + 0.05 * stir(c * 5.0, 12)); }
    // ---- its neck comes off the drum as far as it is wanted
    if let Some(k) = rig.joins.iter().position(|j| matches!(j, crate::rig::Join::Cord(_))) { p.cords[k].long = Some(0.0); }
    // ---- the hammer: over its brow, or at the iron
    let arm = rig.arm("hammer");
    let to = match q.hit {
        Some((s, off)) => {
            let iron = Vec3::new(s * IRON[0], IRON[1], -FAR + IRON[2]);
            // (from its own side of it, and a little from above: a blow with a turn of the wrist in it)
            Some((iron + Vec3::new(-s * 0.075, 0.0, 0.02) + Vec3::new(-s * 0.35, 0.62, 0.70).normalize() * off, Vec3::new(s * 0.55, -0.72, -0.42), -s * 62.0))
        }
        None => None,
    };
    if let Some((tip, way, roll)) = to {
        let at = Spot::At(tip);
        p.reach[arm] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (Way::Dir(way), Way::Dir(way), 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    }
    for i in 0..4 { p.turn(b(["wheel0", "wheel1", "wheel2", "wheel3"][i]), Vec3::X, -(q.run / 0.054).to_degrees().rem_euclid(360.0)); }
    p.turn(b("count"), Vec3::X, -36.0 * (q.count % 10) as f32);
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    // (for whoever tries it out: `state` over .5, and nobody answers)
    let none = n.state > 0.5;
    let long = if none { STAYS } else { PASSES };
    let b = n.t.unwrap_or(n.clock % (long * BEAT)) / BEAT;
    let q = round(b, n.seed as u64, (!none).then_some(4.4), n.clock);
    taps(rig, p, &Tap { run: n.run * 0.2, ..q });
}
/// Somebody hangs there, as they hang in a frame before it: for trying it out.
fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let at = |p: P3| Spot::at([p[0], p[1], p[2] - FAR]);
    let up = (j.tall / 1.65 - 1.0) * 0.26;
    let turn = Quat::from_rotation_y(std::f32::consts::PI);
    s.seat(0, 0.0, 0.0, at([0.0, -super::hanger::SEAT - up, 0.0]), turn, Ease::Line);
    // (they look the other way than the rig does: their left is on its right)
    s.pin(0, J::WristL, 0.0, 0.0, at([IRON[0], IRON[1], IRON[2]]), 1.0, Ease::Line);
    s.pin(0, J::WristR, 0.0, 0.0, at([-IRON[0], IRON[1], IRON[2]]), 1.0, Ease::Line);
    s.pin(0, J::AnkleL, 0.0, 0.0, at([super::hanger::ANKLE, -2.40, -0.10]), 0.7, Ease::Line);
    s.pin(0, J::AnkleR, 0.0, 0.0, at([-super::hanger::ANKLE, -2.40, -0.10]), 0.7, Ease::Line);
    s.sees(0, 0.0, Some(Spot::on(rig.bone("glow.lamp"), [0.0; 3])));
    for (n, (b, side, loud)) in TAPS.into_iter().enumerate() {
        if n == 4 && j.option == 0 { continue; }
        s.sound(b * BEAT, "arm.mill.tick", Spot::at([side * IRON[0], IRON[1], -FAR]), loud, 1.0);
    }
    s.end(if j.option == 1 { STAYS } else { PASSES } * BEAT);
    s.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twice on the one side and twice on the other, and each time the hammer is on the iron, on the beat; and whoever answers is spared the fifth.
    #[test]
    fn it_taps_twice_beside_each_ear_and_whoever_answers_is_passed() {
        let sp = Spec::default();
        let rig = MAKE.bones(&sp);
        for seed in 0..6u64 {
            for (answers, taps_) in [(Some(4.4f32), 4usize), (None, 5)] {
                let mut sides = vec![];
                for (n, (b, _, _)) in TAPS.iter().enumerate() {
                    let q = round(*b, seed, answers, 3.0);
                    let Some((side, off)) = q.hit else { assert!(n == 4 && answers.is_some()); continue };
                    assert!(off < 0.002, "{n}: {off}");
                    sides.push(side);
                    let mut p = rig.still();
                    taps(&rig, &mut p, &q);
                    let f = rig.solve(&p, &[]);
                    let tip = f.bones[rig.arms[0].tool as usize].transform_point3(Vec3::new(0.0, -0.05, 0.0));
                    let iron = Vec3::new(side * IRON[0], IRON[1], -FAR + IRON[2]);
                    assert!(tip.distance(iron) < 0.12, "{n}: {tip:?} and the iron is at {iron:?}");
                }
                assert_eq!(sides.len(), taps_);
                assert!(sides[0] == sides[1] && sides[2] == sides[3] && sides[0] != sides[2], "{sides:?}");
            }
        }
    }
    /// It never comes nearer to a face than somebody's forearm is long, whatever it does.
    #[test]
    fn it_keeps_away_from_their_face() {
        let rig = MAKE.bones(&Spec::default());
        let face = Vec3::new(0.0, -1.18, -FAR + 0.18);
        for seed in 0..5u64 {
            for i in 0..200 {
                let b = i as f32 * 0.05;
                let mut p = rig.still();
                taps(&rig, &mut p, &round(b, seed, None, b * 1.1));
                let f = rig.solve(&p, &[]);
                for n in ["skull", "ear", "glow.lamp"] { let d = Vec3::from(f.bones[rig.bone(n) as usize].translation).distance(face); assert!(d > 0.27, "{n} is {d:.2} off at {b:.2}"); }
            }
        }
    }
}
