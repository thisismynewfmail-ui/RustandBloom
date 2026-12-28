//! Whoever stands at the crossing and says who may go. A shin of bone in an iron boot, a chest of ribs with a lamp where the heart would be, and two arms like a mantis has: elbows higher
//! than the shoulders, and at the end of them no hands but blades, oxblood enamel with a white band. At rest both stand folded before the chest, as for prayer.
//!
//! What it has given her is those arms. She is good with them. A blade falls level before one's throat, and one waits; it folds, and the other sweeps one across. Whoever is slow has it
//! beside them all the way over, a metre off, at their own pace. And it is with them that it fetches its head: they come down, lie under her chin, carry her up, set her on the neck, and
//! feel whether she sits. When she is to go, they are the ones that lift her off. Then they stand there, held out, until it gets dark.

use super::throat::{self, Limb, Manner, Throat, OWN};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::J;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, F, P3};
use crate::rig::{Join, Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::cell::Cell;

pub const MAKE: Make = Make {
    id: "signal",
    name: "attended signal",
    sort: Sort::Head,
    room: [1.875, 0.44, 2.9],
    options: throat::with_shared![
        Choice { id: "stop", name: "Stop", about: "One blade falls, level, and stands there.", takes: takes::HEAD },
        Choice { id: "go", name: "Go", about: "It folds. The other one sweeps them over.", takes: takes::HEAD },
        Choice { id: "hold", name: "Hold", about: "Something comes on, and is met with both.", takes: takes::HEAD },
        Choice { id: "slow", name: "See somebody over", about: "Beside them, at their own pace, all the way.", takes: takes::HEAD },
        Choice { id: "hit", name: "Run into", about: "One of them comes out of its shoulder. The other one puts it back.", takes: takes::HEAD },
        Choice { id: "pull", name: "Pull the lever", about: "They hang.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "They are folded over the hollow of the neck.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.75, 24.0, 2.0, 5.4],
};

/// Where her neck ends.
const SEAT: P3 = [0.0, 2.5, 0.0];
/// Where an arm is hung in: on her right; the other the same on the other side.
const SHOULDER: P3 = [0.205, 2.245, 0.025];
/// The two links of an arm, and the blade from the wrist to its tip.
const UPPER: f32 = 0.62;
const FORE: f32 = 0.62;
const BLADE: f32 = 0.70;
/// Her left (at -x) and her right.
const ARMS: [&str; 2] = ["tip.left", "tip.right"];
const RESTS: [&str; 2] = ["rest.left", "rest.right"];
const SIDE: [f32; 2] = [-1.0, 1.0];

/// Where a blade is: its tip, and which way it points; said for her right arm. (`other` is the same for the left.)
#[derive(Clone, Copy, Debug)]
struct Pos { tip: Vec3, way: Vec3 }
const fn pos(tip: P3, way: P3) -> Pos {
    Pos { tip: Vec3::from_array(tip), way: Vec3::from_array(way) }
}
impl Pos {
    /// For whichever arm it is.
    fn of(self, i: usize) -> Pos {
        let m = Vec3::new(SIDE[i], 1.0, 1.0);
        Pos { tip: self.tip * m, way: (self.way * m).normalize_or(Vec3::NEG_Y) }
    }
    fn to(self, o: Pos, k: f32) -> Pos {
        // (it swings: the wrist goes straight and the blade turns)
        let (a, b) = (self.tip - self.way * BLADE, o.tip - o.way * BLADE);
        let way = self.way.lerp(o.way, k).normalize_or(o.way);
        Pos { tip: a.lerp(b, k) + way * BLADE, way }
    }
    fn spot(self) -> Spot { Spot::At(self.tip) }
}
/// Folded before the chest, elbows up beside her face and the blades hanging; crossed before the chin; before the face.
const FOLD: Pos = pos([0.098, 1.690, -0.455], [-0.100, -0.985, -0.140]);
const CROSS: Pos = pos([-0.150, 2.480, -0.430], [-0.560, 0.820, -0.110]);
const HIDES: Pos = pos([0.060, 2.930, -0.420], [-0.080, 0.990, -0.060]);
/// Laid down on the bar, for the night.
const LAID: Pos = pos([1.020, 1.235, -0.085], [0.998, -0.050, 0.010]);
/// Dead: hanging from the shoulders.
const HANG: Pos = pos([0.300, 0.410, -0.050], [0.020, -0.999, -0.020]);
/// Held out side by side at the height of one's breast, as if there were still somebody on them.
const TRAY: Pos = pos([-0.055, 1.440, -0.640], [-0.965, 0.0, -0.260]);
/// And folded over the hollow, like something dead on its back.
const DEAD: Pos = pos([-0.085, 2.150, -0.470], [-0.460, -0.790, -0.400]);
/// Laid over one another on the breast, like the hands of somebody who has been laid out.
const CLASP: Pos = pos([-0.150, 1.560, -0.400], [-0.560, -0.820, -0.060]);
/// Level, out over the road; and held out to whoever may go.
const LEVEL: Pos = pos([1.880, 2.190, -0.200], [0.995, -0.020, -0.090]);
const ASKS: Pos = pos([1.350, 1.700, -0.800], [0.800, -0.320, -0.500]);
/// Out, all the way, for nobody.
const STRETCH: Pos = pos([1.560, 3.020, -0.380], [0.780, 0.600, -0.180]);

// ------------------------------------------------------------------------------------------------ how it is made

fn build(k: &mut Bench, s: &Spec) {
    let (black, worn) = (s.house == 1, s.variant == 1);
    let clean = throat::clean;
    let iron = clean(S::BLACK_IRON, if worn { 0.22 } else { 0.06 });
    let bone = if black { clean(S::BLACK_IRON, 0.04) } else { S::BONE };
    let rib = if black { S::STEEL } else { S::BONE };
    let sinew = if black { S::SINEW_DARK } else { S::SINEW };
    // ---- an iron boot, bolted down
    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.215, 0.0], [0.210, 0.035], [0.150, 0.062], [0.112, 0.120], [0.104, 0.215], [0.118, 0.235], [0.086, 0.262]], 10, iron);
    k.ring([0.0, 0.040, 0.0], 5, 0.176, |k, _| k.bolt([0.0; 3], [0.0, 1.0, 0.0], 0.020, S::STEEL));
    // ---- two bones, as a shin has them: three-cornered, wide at both ends
    k.loft(&[([0.0, 0.20, 0.0], [0.150, 0.130], 2.2), ([0.0, 0.34, 0.0], [0.108, 0.100], 2.0), ([0.0, 0.82, -0.004], [0.088, 0.100], 1.8), ([0.0, 1.34, -0.006], [0.100, 0.112], 1.8), ([0.0, 1.62, 0.0], [0.150, 0.132], 2.2), ([0.0, 1.78, 0.0], [0.205, 0.150], 2.6)], [0.0, 1.0, 0.0], 6, bone);
    k.gut(&[(Vec3::new(0.072, 0.21, 0.035), 0.030), (Vec3::new(0.090, 0.42, 0.045), 0.017), (Vec3::new(0.098, 1.02, 0.040), 0.015), (Vec3::new(0.088, 1.48, 0.036), 0.020), (Vec3::new(0.070, 1.66, 0.028), 0.032)], 5, bone);
    // what keeps it upright
    k.both(|k| { k.gut(&[(Vec3::new(0.110, 1.84, -0.050), 0.011), (Vec3::new(0.092, 1.30, -0.066), 0.021), (Vec3::new(0.104, 0.60, -0.058), 0.012), (Vec3::new(0.098, 0.225, -0.040), 0.008)], 5, sinew); });
    k.gut(&[(Vec3::new(-0.020, 1.86, 0.110), 0.014), (Vec3::new(-0.050, 1.20, 0.086), 0.026), (Vec3::new(-0.034, 0.24, 0.086), 0.009)], 5, sinew);
    if worn { k.tube([0.0, 0.98, -0.004], [0.0, 1.13, -0.004], 0.066, 7, S::HIDE); k.gut(&[(Vec3::new(-0.02, 1.02, -0.066), 0.012), (Vec3::new(-0.10, 0.96, -0.080), 0.009), (Vec3::new(-0.125, 0.86, -0.070), 0.004)], 4, S::HIDE); }
    // ---- a bar across, that the blades lie on by night
    k.gut(&[(Vec3::new(-0.90, 1.235, -0.105), 0.010), (Vec3::new(-0.86, 1.185, -0.095), 0.017), (Vec3::new(-0.30, 1.165, -0.080), 0.019), (Vec3::new(0.0, 1.165, -0.070), 0.024), (Vec3::new(0.30, 1.165, -0.080), 0.019), (Vec3::new(0.86, 1.185, -0.095), 0.017), (Vec3::new(0.90, 1.235, -0.105), 0.010)], 6, iron);
    k.lathe([0.0, 1.13, 0.0], [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.082, 0.012], [0.082, 0.060], [0.070, 0.072]], 8, S::STEEL);
    k.both(|k| { k.tube([0.55, 1.176, -0.086], [0.70, 1.180, -0.090], 0.030, 6, S::RUBBER); });
    // ---- a chest; and a spine up the back of it
    k.loft(&[([0.0, 1.76, 0.0], [0.150, 0.130], 2.4), ([0.0, 1.90, 0.0], [0.300, 0.235], 2.6), ([0.0, 2.10, 0.0], [0.410, 0.290], 2.8), ([0.0, 2.27, 0.0], [0.390, 0.250], 2.6), ([0.0, 2.365, 0.0], [0.170, 0.160], 2.2)], [0.0, 1.0, 0.0], 9, S::PLATE_DARK.rust(0.10, 6.0));
    let one = throat::vertebra(k, bone);
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let (y, z) = (1.70 + 0.715 * t, 0.118 + 0.050 * (t * 3.0).sin() - 0.050 * t * t);
        k.put(&one, Affine3A::from_scale_rotation_translation(Vec3::new(0.092, 0.080, 0.092), Quat::from_rotation_x(0.35 - 0.75 * t), Vec3::new(0.0, y, z)));
    }
    for i in 0..5 {
        let y = 1.875 + i as f32 * 0.093;
        let w = [0.170, 0.212, 0.232, 0.230, 0.200][i];
        for q in [-1.0f32, 1.0] {
            // (one of them has been broken, and mended with wire)
            if worn && i == 2 && q < 0.0 { k.gut(&[(Vec3::new(0.0, y + 0.02, 0.150), 0.013), (Vec3::new(q * w * 0.8, y + 0.03, 0.120), 0.012), (Vec3::new(q * w * 1.02, y + 0.005, 0.030), 0.008)], 4, rib); k.tube([q * w, y + 0.01, 0.045], [q * w * 0.6, y - 0.05, -0.155], 0.004, 4, S::COPPER); continue; }
            k.gut(&[(Vec3::new(0.0, y + 0.020, 0.150), 0.014), (Vec3::new(q * w * 0.80, y + 0.032, 0.122), 0.0135), (Vec3::new(q * w * 1.04, y + 0.004, 0.010), 0.0125), (Vec3::new(q * w * 0.88, y - 0.034, -0.120), 0.011), (Vec3::new(q * w * 0.46, y - 0.052, -0.168), 0.006)], 4, rib);
        }
    }
    // ---- where the heart would be: a lamp to each side of the road, red over green
    for (n, z, x) in [("front", -1.0f32, 0.0f32), ("back", 1.0, 0.105)] {
        for (c, y, m, rgb, a) in [("red", 2.165, S::LAMP_RED, [1.0, 0.16, 0.08], -1.0f32), ("green", 2.035, S::LAMP_GREEN, [0.25, 1.0, 0.45], 1.0)] {
            let at = [x * a, y, z * 0.128];
            k.lathe([at[0], at[1], at[2]], [0.0, 0.0, z], &[[0.060, -0.02], [0.062, 0.018], [0.056, 0.030], [0.048, 0.020]], 8, S::IRON);
            k.part(&format!("{n}.{c}"), at, |k| {
                k.lathe([0.0, 0.0, z * 0.008], [0.0, 0.0, z], &[[0.049, 0.0], [0.044, 0.014], [0.022, 0.026]], 8, m);
                k.lamp([0.0, 0.0, z * 0.09], rgb, 2.8);
            });
            // (a lid over it, for the sun)
            k.quad([Vec3::new(at[0] - 0.060, at[1] + 0.030, at[2] + z * 0.012), Vec3::new(at[0] - 0.050, at[1] + 0.052, at[2] + z * 0.062), Vec3::new(at[0] + 0.050, at[1] + 0.052, at[2] + z * 0.062), Vec3::new(at[0] + 0.060, at[1] + 0.030, at[2] + z * 0.012)], None, iron);
        }
    }
    // ---- a lever, for whoever may pull it
    k.cube([-0.110, 1.36, -0.030], [0.060, 0.14, 0.075], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.part("lever", [-0.142, 1.38, -0.030], |k| { k.tube([0.012, 0.0, 0.0], [-0.016, 0.0, 0.0], 0.016, 6, S::STEEL); k.tube([-0.008, 0.0, 0.0], [-0.012, 0.140, -0.014], 0.007, 5, S::STEEL); k.tube([-0.012, 0.128, -0.013], [-0.013, 0.170, -0.017], 0.014, 6, S::ENAMEL_RED); });
    // ---- the neck, and what sits on it
    throat::made(k, 0, SEAT, s.house, true, [true; 2]);
    // ---- where the blades are when nobody asks anything of them (that goes where the habit has it), and whatever the arms go by
    for n in RESTS { k.bone(n, [0.0; 3]); }
    k.bone("aim", [0.0; 3]);
    // ---- two arms
    k.bare = true;
    let painted = k.tiles.len();
    for (i, name) in ARMS.into_iter().enumerate() {
        let q = SIDE[i];
        let at = [q * SHOULDER[0], SHOULDER[1], SHOULDER[2]];
        // (hung in at the back of the shoulder and upwards: so the elbows stand high)
        let deg = [50.0, q * 52.0, 0.0];
        k.within(Affine3A::from_rotation_translation(crate::kit::turn(deg), at.into()), |k| { k.lathe([0.0, -0.075, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.086, 0.030], [0.094, 0.062], [0.078, 0.072]], 8, S::IRON); });
        let a = k.arm(name, at, deg, Size { upper: UPPER, fore: FORE, heft: 0.080 }, Look::Insect, Tool::Bare(0.05));
        k.shortest.push(a);
        let (tool, foot) = (k.arms[a].tool, k.arms[a].foot);
        k.on(tool, |k| {
            // a blade: straight along its back, and teeth on the other side
            let mut edge = vec![[-0.020 * q, 0.020], [0.026 * q, 0.015], [0.046 * q, -0.060], [0.066 * q, -0.200], [0.064 * q, -0.420], [0.042 * q, -0.590], [0.004 * q, -0.700]];
            edge.extend([[-0.020 * q, -0.610], [-0.034 * q, -0.480], [-0.040 * q, -0.300], [-0.034 * q, -0.120]]);
            k.plate([0.0, 0.0, 0.0], &edge, 0.014, S::ENAMEL_RED.rust(0.08, 3.0)).band(F::Front, 0.290, 0.095, S::ENAMEL.rust(0.04, 3.0)).band(F::Back, 0.290, 0.095, S::ENAMEL.rust(0.04, 3.0));
            k.gut(&[(Vec3::new(0.010 * q, 0.03, 0.0), 0.021), (Vec3::new(0.046 * q, -0.10, 0.0), 0.016), (Vec3::new(0.066 * q, -0.30, 0.0), 0.012), (Vec3::new(0.056 * q, -0.52, 0.0), 0.009), (Vec3::new(0.004 * q, -0.700, 0.0), 0.003)], 5, rib);
            for j in 0..5 { let y = -0.17 - 0.092 * j as f32; k.cone([-0.034 * q, y, 0.0], [-0.066 * q, y - 0.026, 0.0], 0.009, 0.002, 4, rib); }
        });
        k.arms[a].l3 = BLADE;
        let f = FOLD.of(i);
        let back = k.rest_of(foot).inverse();
        k.arms[a].home = (back.transform_point3(f.tip), back.transform_vector3(f.way).normalize());
        // what it hangs by when it has come out: drawn together in the shoulder, as long as it sits
        let t = throat::gut(k, if i == 0 { "sinew.left" } else { "sinew.right" }, (0, [q * 0.150, SHOULDER[1] - 0.02, SHOULDER[2]], [q, 0.2, 0.2]), (foot, [0.0, -0.010, 0.0], [0.0, -1.0, 0.0]), 0.40, 0.017, 5, 0.3, sinew);
        let _ = t;
        if let Some(Join::Cord(c)) = k.joins.last_mut() { c.long = 0.10; }
    }
    k.bare = false;
    throat::cleaned(k, painted, if worn { 0.20 } else { 0.05 });
    k.block([0.0; 3], [0.30, 1.0, 0.30]);
}

// ------------------------------------------------------------------------------------------------ what it does by itself

struct Parts { rest: [Id; 2], aim: Id, foot: [Id; 2], red: [usize; 2], green: [usize; 2], lever: Id }
fn parts(rig: &Rig) -> Parts {
    let lamp = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).expect("it has a lamp on it") };
    Parts { rest: RESTS.map(|b| rig.bone(b)), aim: rig.bone("aim"), foot: [0, 1].map(|i| rig.arms[rig.arm(ARMS[i])].foot), red: [lamp("front.red"), lamp("back.red")], green: [lamp("front.green"), lamp("back.green")], lever: rig.bone("lever") }
}
fn soft(x: f32) -> f32 {
    throat::soft(x)
}
/// Which arm it stops them with, as a rule.
fn first(seed: u32) -> usize {
    (mix(seed as u64 ^ 0x51) & 1) as usize
}
/// Folded, and the blades a hand's breadth open: she counts whoever is waiting.
fn counts(c: f32, seed: u64) -> f32 {
    let x = c * 1.05;
    let (i, u) = (x.floor(), x.fract());
    // (open, shut, open, shut; and now and then one is left out)
    if mix(seed ^ i as i64 as u64) % 7 == 0 { 0.0 } else { soft(u / 0.12) * (1.0 - soft((u - 0.42) / 0.14)) }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, now: &Now) {
    throat::alive(rig, p, now, 0);
    let q = parts(rig);
    let m = &now.heads[0];
    let (c, seed) = (throat::clock(now), now.seed as u64);
    let gone = throat::empty(now, 0);
    let awake = m.awake();
    let (near, stare) = (since(now.clocks.near, 0.9, 2.5), since(now.clocks.stare, 0.7, 1.6));
    let (fear, quiet) = (soft((m.fear - 0.45) / 0.2), soft((m.mute - 0.62) / 0.16));
    let night = soft((now.clocks.night - 0.35) / 0.3);
    let state = if awake { now.state.round() as i32 } else { 0 };
    // held out until it gets dark, when she has only just been taken off them; then folded over the hollow
    let held = if !m.there && now.clocks.empty >= 0.0 { (1.0 - night) * (1.0 - soft((now.clocks.empty - 14400.0) / 60.0)) } else { 0.0 };
    let one = first(now.seed);
    for i in 0..2 {
        let s = seed ^ (i as u64 * 7 + 5);
        let mut v = FOLD.of(i);
        if awake {
            v = v.to(LAID.of(i), night * (1.0 - 0.55 * near));
            // she counts them; and goes by the clock when she has stopped caring who it is
            let n = counts(c, seed) * near * (1.0 - night) * (1.0 - quiet);
            v.tip.x += SIDE[i] * 0.075 * n;
            v.way = (v.way + Vec3::X * SIDE[i] * 0.10 * n).normalize();
            // nobody has come for a long time: one arm goes out, all the way, and is folded again
            let every = 83.0 + (seed % 41) as f32;
            let x = (c + (seed % 97) as f32).rem_euclid(every);
            if i == ((c / every) as usize + one) % 2 { let k = soft(x / 2.6) * (1.0 - soft((x - 4.4) / 2.8)) * (1.0 - near) * (1.0 - night); v = v.to(STRETCH.of(i), k); }
            v = v.to(CROSS.of(i), stare * (1.0 - quiet) * (1.0 - fear));
            match state {
                2 if i == one => v = LEVEL.of(i),
                1 if i != one => v = ASKS.of(i),
                _ => {}
            }
            // afraid: both before her face, and the road is nobody's
            v = v.to(HIDES.of(i), fear);
            if fear > 0.0 { v.tip += Vec3::new(stir(c * 11.0, s), stir(c * 12.0, s ^ 3), stir(c * 10.0, s ^ 7)) * 0.012 * fear; }
        } else {
            v = HANG.of(i);
            v = v.to(DEAD.of(i).to(TRAY.of(i), held), gone);
        }
        // nothing of it is ever quite still
        let breathes = if awake { 1.0 } else if held > 0.5 { 0.35 } else { 0.2 };
        v.tip += Vec3::new(stir(c * 0.37, s ^ 11) * 0.010, stir(c * 0.31, s ^ 13) * 0.012 + if awake { 0.005 * (c * 1.4).sin() } else { 0.0 }, stir(c * 0.29, s ^ 17) * 0.010) * breathes;
        p.slide[q.rest[i] as usize] = v.tip;
        p.turn[q.rest[i] as usize] = Quat::from_rotation_arc(Vec3::NEG_Y, v.way);
        let a = rig.arm(ARMS[i]);
        let at = Spot::On(q.rest[i], Vec3::ZERO);
        let way = Way::With(q.rest[i], Vec3::NEG_Y);
        p.reach[a] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: flat(v, Vec3::NEG_Z), open: 0.0, shake: Vec3::ZERO });
    }
    // ---- the lamps: whoever may not go sees red. By night one is enough. A lamp that nobody minds goes out
    let (red, green) = match state { 2 => (1.0, 0.0), 1 => (0.0, 1.0), _ => (0.34 + 0.16 * (c * 1.4).sin(), 0.0) };
    let on = if awake { 1.0 - gone } else { 0.0 };
    for i in 0..2 {
        let w = if i == 1 && state == 0 { 1.0 - night } else { 1.0 };
        p.lamp[q.red[i]] *= red * on * w;
        p.lamp[q.green[i]] *= green * on * w;
    }
    // ---- she draws herself up when she is looked at, and turns a little to whoever is there
    if awake {
        if let Some(e) = now.eyes.filter(|e| e.x.hypot(e.z) > 0.4) { p.turn(rig.bone("seat0"), Vec3::Y, (-e.x).atan2(-e.z).to_degrees().clamp(-34.0, 34.0) * near * (1.0 - quiet) * 0.75); }
        p.slide(rig.bone("seat0"), Vec3::Y * 0.012 * stare);
    }
}

// ------------------------------------------------------------------------------------------------ what it is asked

/// Which roll lays the flat of a blade so that it looks along `n`, when it is there and points that way.
fn flat(at: Pos, n: Vec3) -> f32 {
    // (they are measured from the shortest way there from straight ahead: `Rig::shortest`)
    let d = at.way;
    let (f, n) = (Quat::from_rotation_arc(Vec3::NEG_Z, d) * Vec3::NEG_Y, (n - d * n.dot(d)).normalize_or(Vec3::X));
    d.dot(f.cross(n)).atan2(f.dot(n)).to_degrees()
}
/// The same angle, as many half turns on or back as bring it nearest to the other. (A blade has two sides, and they are alike.)
fn next_to(deg: f32, was: f32) -> f32 {
    deg + ((was - deg) / 180.0).round() * 180.0
}
/// A blade laid across the way to a place: before it, level, at that height, `far` from the mast; the wrist on whichever side is nearer to the shoulder.
fn across(i: usize, to: Vec3, far: f32, high: f32) -> Pos {
    let d = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::NEG_Z);
    let side = d.cross(Vec3::Y);
    let sh = Vec3::new(SHOULDER[0] * SIDE[i], SHOULDER[1], SHOULDER[2]);
    let mid = d * far + Vec3::Y * high;
    [1.0f32, -1.0].map(|s| Pos { tip: mid - side * s * BLADE * 0.5, way: -side * s }).into_iter().min_by(|a, b| { let far = |p: &Pos| { let w = p.tip - p.way * BLADE; (w - sh).length() + 0.5 * w.z.max(0.0) }; far(a).total_cmp(&far(b)) }).expect("two of them")
}
/// The arm that is on that side.
fn nearer(to: Vec3) -> usize {
    (to.x >= 0.0) as usize
}
/// No arm is longer than it is: as near to there as it comes.
fn within(i: usize, p: Pos) -> Pos {
    let sh = Vec3::new(SHOULDER[0] * SIDE[i], SHOULDER[1], SHOULDER[2]);
    let w = p.tip - p.way * BLADE;
    let far = UPPER + FORE - 0.06;
    let v = w - sh;
    if v.length() <= far { p } else { Pos { tip: sh + v.normalize() * far + p.way * BLADE, way: p.way } }
}

/// Both arms, and until when each of them is busy.
struct Blades<'a> { rig: &'a Rig, q: Parts, free: [Cell<f32>; 2], roll: [Cell<f32>; 2], /** somebody is seeing to her: there is time to lay them down somewhere */ mend: bool }
impl Blades<'_> {
    fn new<'a>(rig: &'a Rig, s: &mut Score, j: &Job) -> Blades<'a> {
        let q = parts(rig);
        let roll = [0, 1].map(|i| flat(FOLD.of(i), Vec3::NEG_Z));
        for i in 0..2 { let a = rig.arm(ARMS[i]); s.rests(a, Spot::On(q.rest[i], Vec3::ZERO), Way::With(q.rest[i], Vec3::NEG_Y)); s.rolled(a, roll[i]); }
        Blades { rig, q, free: [Cell::new(0.0), Cell::new(0.0)], roll: roll.map(Cell::new), mend: MAKE.options[j.option as usize].id == "mend" }
    }
    fn hand(&self, s: &Score, i: usize, t: f32) -> Hand {
        s.hand_at(self.rig.arm(ARMS[i]), t.max(self.free[i].get()))
    }
    /// An arm goes there, its blade turning on the way; it swings out by `arc`. Says when it is there.
    #[allow(clippy::too_many_arguments)]
    fn goes(&self, s: &mut Score, i: usize, t: f32, long: f32, to: Pos, look: Option<Vec3>, e: Ease, arc: P3) -> f32 {
        let to = within(i, to);
        let mut h = self.hand(s, i, t);
        s.point(&h, Way::Dir(to.way), long * 0.9);
        let r = next_to(flat(to, look.unwrap_or(Vec3::NEG_Z)), self.roll[i].get());
        // (and not further and further round: it has to come back to where it is by itself)
        let was = flat(FOLD.of(i), Vec3::NEG_Z);
        let r = if (r - was).abs() > 135.0 { r - 180.0 * (r - was).signum() } else { r };
        self.roll[i].set(r);
        s.roll(&h, r, long * 0.9, Ease::Soft);
        s.over(&mut h, to.spot(), long, e, arc);
        self.free[i].set(h.t);
        h.t
    }
    /// Back to where it is by itself.
    fn home(&self, s: &mut Score, i: usize, t: f32, long: f32, e: Ease) -> f32 {
        let mut h = self.hand(s, i, t);
        s.point(&h, Way::With(self.q.rest[i], Vec3::NEG_Y), long * 0.9);
        let r = flat(FOLD.of(i), Vec3::NEG_Z);
        self.roll[i].set(r);
        s.roll(&h, r, long * 0.8, Ease::Soft);
        s.over(&mut h, Spot::On(self.q.rest[i], Vec3::ZERO), long, e, [0.0, 0.0, -0.08]);
        self.free[i].set(h.t);
        h.t
    }
    /// One of them falls, swings, and hangs.
    fn drops(&self, s: &mut Score, i: usize, t: f32, long: f32) -> f32 {
        let h = HANG.of(i);
        let fall = (long * 0.55).clamp(0.42, 1.6);
        let e = self.goes(s, i, t, fall, Pos { tip: h.tip + Vec3::new(SIDE[i] * 0.04, 0.02, -0.16), way: (h.way + Vec3::new(0.0, 0.0, -0.22)).normalize() }, None, Ease::Drop, [SIDE[i] * 0.16, 0.0, -0.10]);
        self.knocks(s, i, e, 0.35, 0.7);
        let e = self.goes(s, i, e, 0.34, Pos { tip: h.tip + Vec3::new(0.0, 0.01, 0.09), way: (h.way + Vec3::new(0.0, 0.0, 0.12)).normalize() }, None, Ease::Soft, [0.0; 3]);
        self.goes(s, i, e, 0.45, h, None, Ease::Soft, [0.0; 3])
    }
    fn knocks(&self, s: &mut Score, i: usize, t: f32, loud: f32, pitch: f32) {
        s.sound(t, "arm.mill.head.blade", Spot::On(self.rig.arms[self.rig.arm(ARMS[i])].tool, Vec3::NEG_Y * 0.4), loud, pitch);
    }
    /// The lamps: red, green, or neither.
    fn shows(&self, s: &mut Score, t: f32, long: f32, red: f32, green: f32) {
        for (l, v) in self.q.red.into_iter().map(|l| (l, red)).chain(self.q.green.into_iter().map(|l| (l, green))) { s.lamp_from(l, t, long.max(0.03)); s.lamp(l, t, long, v); }
    }
}
impl Limb for Blades<'_> {
    fn lies(&self, s: &mut Score, _: &Rig, life: f32, t: f32, long: f32) -> f32 {
        // (as it is when it begins it has it by itself)
        if t <= 0.0 && long <= 0.0 { return t; }
        let mut d = s.dice.fork("lies");
        if life > 0.5 {
            let a = d.below(2);
            self.home(s, a, t, long, Ease::Soft);
            self.home(s, 1 - a, t + d.range(0.05, 0.25), long, Ease::Soft).min(t + long)
        } else {
            // they fall, one a little before the other, and swing, and hang. (Seen to, she may lay them down: both on the bar; or one, and the other hangs; or one over the other)
            let a = d.below(2);
            let how = if self.mend { d.below(4) } else { 0 };
            self.shows(s, t + 0.1, long * 0.5, 0.0, 0.0);
            for (n, i) in [a, 1 - a].into_iter().enumerate() {
                let t0 = t + n as f32 * d.range(0.06, 0.22);
                let v = match (how, n) { (1, _) | (2, 0) => LAID.of(i), (3, _) => { let v = CLASP.of(i); Pos { tip: v.tip - Vec3::Z * 0.07 * n as f32, ..v } } _ => { self.drops(s, i, t0, long); continue } };
                let e = self.goes(s, i, t0, long.max(0.7), v, None, Ease::Soft, [SIDE[i] * 0.20, 0.0, -0.14]);
                self.knocks(s, i, e, 0.3, 1.0);
            }
            t + long
        }
    }
    /// One of them falls level by itself and comes up again; or it only starts at the wrist.
    fn tries(&self, s: &mut Score, _: &Rig, t: f32, i: usize) -> f32 {
        let mut d = s.dice.fork("tries");
        let a = i % 2;
        let mut h = self.hand(s, a, t);
        let up = 0.10 + 0.20 * d.f();
        // (from wherever it hangs just now, and back)
        let was = s.told(&h);
        s.shake(&h, 0.5, 0.012, 13.0);
        s.over(&mut h, was, 0.42, Ease::Line, [SIDE[a] * 0.10, up, -0.16 - 0.1 * d.f()]);
        s.wait(&mut h, 0.05);
        self.free[a].set(h.t);
        self.knocks(s, a, t + 0.36, 0.3, 1.2);
        if i >= 2 { self.shows(s, t + 0.05, 0.03, 0.8, 0.0); self.shows(s, t + 0.16, 0.08, 0.0, if i == 3 { 0.7 } else { 0.0 }); self.shows(s, t + 0.3, 0.1, 0.0, 0.0); }
        h.t
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.arms[rig.arm(ARMS[1])].tool, Vec3::NEG_Y * 0.35)
    }
    /// They come down, lie side by side under her chin, take her out of the hands, carry her up and set her on the neck.
    fn fetches(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> Option<f32> {
        let mut d = s.dice.fork("fetches");
        let k = d.range(0.85, 1.15);
        let q = Throat::of(rig, j.place as usize);
        let who = j.place;
        let a = d.below(2);
        // ---- down, one after the other, and in from both sides
        let down = 0.74 * k;
        let mut end = t;
        for (n, i) in [a, 1 - a].into_iter().enumerate() {
            let v = TRAY.of(i);
            let wide = Pos { tip: v.tip + Vec3::new(SIDE[i] * 0.34, 0.0, 0.05), way: v.way };
            let e = self.goes(s, i, t + 0.05 + n as f32 * d.range(0.08, 0.30), down, wide, Some(Vec3::Y), Ease::Stalk, [SIDE[i] * 0.30, 0.0, -0.25]);
            end = end.max(self.goes(s, i, e, 0.30 * k, v, Some(Vec3::Y), Ease::Out, [0.0; 3]));
        }
        self.knocks(s, a, end - 0.05, 0.4, 1.3);
        // ---- she is laid on them: they give by a finger's breadth, and hold
        let on = |p: Vec3| Spot::At(p);
        let tray = Vec3::new(0.0, TRAY.tip.y + 0.030, TRAY.tip.z + 0.02);
        s.sees(who, t, Some(Spot::On(rig.arms[rig.arm(ARMS[a])].tool, Vec3::NEG_Y * 0.6)));
        s.perch(who, end - 0.10, 0.42 * k, on(tray), Quat::IDENTITY, Ease::Soft);
        let mut t = end + 0.32 * k;
        for i in 0..2 { let v = TRAY.of(i); self.goes(s, i, t, 0.13, Pos { tip: v.tip - Vec3::Y * 0.030, ..v }, Some(Vec3::Y), Ease::Out, [0.0; 3]); self.goes(s, i, t + 0.13, 0.24, v, Some(Vec3::Y), Ease::Soft, [0.0; 3]); }
        s.perch(who, t, 0.13, on(tray - Vec3::Y * 0.030), Quat::from_rotation_z(d.sign() * 0.03), Ease::Out);
        s.perch(who, t + 0.13, 0.24, on(tray), Quat::IDENTITY, Ease::Soft);
        s.sees(who, t, Some(Spot::Of(throat::user(rig), J::Face, Vec3::ZERO)));
        t += 0.38 + d.range(0.0, 0.25) * k;
        // ---- up: before the chest and past the lamp, and back over the neck
        let up = d.range(1.05, 1.40) * k;
        let over = Vec3::from(SEAT) + Vec3::Y * 0.105;
        // (straight up, or round by one side)
        let mid = Vec3::new(d.sign() * d.range(0.0, 0.20), 2.45 + d.range(-0.05, 0.05), -0.60 - d.range(0.0, 0.08));
        let lift = |s: &mut Score, t: f32, long: f32, from: Vec3, to: Vec3, e: Ease| {
            for i in 0..2 { let v = TRAY.of(i); let _ = from; self.goes(s, i, t, long, Pos { tip: to + (v.tip - tray), ..v }, Some(Vec3::Y), e, [0.0; 3]); }
            s.perch(who, t, long, on(to), Quat::IDENTITY, e);
            t + long
        };
        s.hum_to(t, up, "arm.on.mill.head.cord", q.home(), [0.15, 0.35], [0.9, 1.2]);
        t = lift(s, t, up * 0.66, tray, mid, Ease::In);
        t = lift(s, t, up * 0.42, mid, over, Ease::Out);
        // ---- it looks for the middle: a little too far to one side, and back
        let off = d.sign() * d.range(0.015, 0.035);
        t = lift(s, t, 0.20, over, over + Vec3::X * off, Ease::Soft);
        t = lift(s, t, 0.18, over, over, Ease::Soft);
        t = lift(s, t, 0.22 * k, over, over - Vec3::Y * 0.075, Ease::Oil);
        // and they draw out from under her, one a hair later
        for (n, i) in [1 - a, a].into_iter().enumerate() {
            let v = TRAY.of(i);
            let at = over - Vec3::Y * 0.075 + (v.tip - tray);
            self.goes(s, i, t + 0.04 + 0.08 * n as f32, 0.22, Pos { tip: at + Vec3::new(SIDE[i] * 0.34, -0.01, 0.0), way: v.way }, Some(Vec3::Y), Ease::Out, [0.0; 3]);
        }
        Some(t)
    }
    /// And feel whether she sits: a tap to one cheek, a tap to the other; or one is laid on the crown and presses.
    fn fastens(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let mut d = s.dice.fork("feels");
        let q = Throat::of(rig, j.place as usize);
        let high = throat::mind(j).size.y.clamp(0.36, 0.66);
        let mut t = t - 0.75;
        match d.below(3) {
            0 | 1 => {
                for (n, i) in [0usize, 1].into_iter().enumerate() {
                    let v = Pos { tip: Vec3::new(SIDE[i] * 0.245, SEAT[1] + 0.20, -0.06), way: Vec3::new(-SIDE[i] * 0.80, 0.36, -0.10).normalize() };
                    let off = Pos { tip: v.tip + Vec3::new(SIDE[i] * 0.13, 0.0, 0.0), way: v.way };
                    let e = self.goes(s, i, t + 0.22 * n as f32, 0.30, off, Some(Vec3::NEG_Z), Ease::Snap, [0.0; 3]);
                    let e = self.goes(s, i, e, 0.09, v, Some(Vec3::NEG_Z), Ease::Hit, [0.0; 3]);
                    self.knocks(s, i, e, 0.3, 1.5);
                    s.go(q.seat, Dof::RZ, e - 0.02, 0.09, SIDE[i] * 3.0, Ease::Out);
                    s.go(q.seat, Dof::RZ, e + 0.09, 0.22, 0.0, Ease::Snap);
                    self.goes(s, i, e + 0.05, 0.22, off, Some(Vec3::NEG_Z), Ease::Out, [0.0; 3]);
                }
                t + 0.95
            }
            _ => {
                let i = d.below(2);
                let v = Pos { tip: Vec3::new(-SIDE[i] * 0.16, SEAT[1] + high + 0.03, -0.04), way: Vec3::new(-SIDE[i], -0.08, -0.02).normalize() };
                let over = Pos { tip: v.tip + Vec3::Y * 0.14, way: v.way };
                let e = self.goes(s, i, t, 0.42, over, Some(Vec3::Y), Ease::Soft, [SIDE[i] * 0.10, 0.10, 0.0]);
                let e = self.goes(s, i, e, 0.24, v, Some(Vec3::Y), Ease::Oil, [0.0; 3]);
                // (it lies there a moment longer than it need)
                s.go(q.seat, Dof::Y, e, 0.16, -0.009, Ease::Oil);
                s.go(q.seat, Dof::Y, e + 0.42, 0.22, 0.0, Ease::Soft);
                self.goes(s, i, e + 0.45, 0.30, over, Some(Vec3::Y), Ease::Out, [0.0; 3]);
                t = e + 0.50;
                t
            }
        }
    }
    /// She is to go. They were hers until a moment ago; now something else has hold of them, and brings them up, stiffly, to either side of her jaw.
    fn undoes(&self, s: &mut Score, _: &Rig, _: &Job, t: f32) -> f32 {
        let mut d = s.dice.fork("undoes");
        let a = d.below(2);
        for (n, i) in [a, 1 - a].into_iter().enumerate() {
            let v = TRAY.of(i);
            let at = Vec3::from(SEAT) + Vec3::Y * 0.03 + (v.tip - Vec3::new(0.0, TRAY.tip.y + 0.030, TRAY.tip.z + 0.02));
            self.goes(s, i, t - 0.35 + 0.18 * n as f32, d.range(1.0, 1.3), Pos { tip: at + Vec3::new(SIDE[i] * 0.36, 0.0, 0.0), way: v.way }, Some(Vec3::Y), Ease::Notch(4), [SIDE[i] * 0.12, 0.0, -0.10]);
        }
        t + 0.25
    }
    /// They lift her off, and hold her out; and stay like that.
    fn gives(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> Option<f32> {
        let mut d = s.dice.fork("gives");
        let k = d.range(0.9, 1.2);
        let who = j.place;
        let tray = Vec3::new(0.0, TRAY.tip.y + 0.030, TRAY.tip.z + 0.02);
        let free = Vec3::from(SEAT) + Vec3::Y * 0.080;
        for i in 0..2 { let v = TRAY.of(i); self.goes(s, i, t - 0.10, 0.24, Pos { tip: free + (v.tip - tray), ..v }, Some(Vec3::Y), Ease::Hit, [0.0; 3]); }
        let mut t = t.max(self.free[0].get()).max(self.free[1].get()) + 0.05;
        let carry = |s: &mut Score, t: f32, long: f32, to: Vec3, e: Ease| {
            for i in 0..2 { let v = TRAY.of(i); self.goes(s, i, t, long, Pos { tip: to + (v.tip - tray), ..v }, Some(Vec3::Y), e, [0.0; 3]); }
            s.perch(who, t, long, Spot::At(to), Quat::IDENTITY, e);
            t + long
        };
        t = carry(s, t, 0.35 * k, free + Vec3::Y * 0.12, Ease::Oil);
        // (she looks back at where she was)
        s.sees(who, t, Some(Spot::At(Vec3::from(SEAT))));
        t = carry(s, t, 0.55 * k, Vec3::new(0.0, 2.42, -0.60), Ease::In);
        t = carry(s, t, 0.85 * k, tray, Ease::Soft);
        s.sees(who, t - 0.3, Some(Spot::Of(throat::user(rig), J::Face, Vec3::ZERO)));
        // ---- held out
        let (hands, turn) = throat::in_hands(rig);
        let t = t + d.range(0.10, 0.45);
        s.perch(who, t, 0.42 * k, hands, turn, Ease::Soft);
        for i in 0..2 { let v = TRAY.of(i); self.goes(s, i, t + 0.05, 0.16, Pos { tip: v.tip + Vec3::Y * 0.035, ..v }, Some(Vec3::Y), Ease::Out, [0.0; 3]); self.goes(s, i, t + 0.22, 0.4, v, Some(Vec3::Y), Ease::Soft, [0.0; 3]); self.home(s, i, t + 1.15, 0.3, Ease::Soft); }
        Some(t + 0.42 * k)
    }
    /// Somebody with a cloth has to get at her: they are held out wide; or put up on either side of her face, as if she had been told to; or laid down on the bar; or one of them goes on
    /// barring the road, and only the other is out of the way.
    fn aside(&self, s: &mut Score, _: &Rig, _: &Job, t: f32, until: f32) {
        let mut d = s.dice.fork("aside");
        let (how, a, by) = (d.below(4), d.below(2), d.range(-0.20, 0.20));
        if how == 3 { self.shows(s, t, 0.10, 1.0, 0.0); }
        for i in 0..2 {
            let v = match how {
                0 => Pos { tip: Vec3::new(SIDE[i] * 1.30, 1.55 + by, -0.10), way: Vec3::new(SIDE[i] * 0.55, -0.83, 0.0).normalize() },
                1 => Pos { tip: Vec3::new(SIDE[i] * (0.72 + by * 0.4), 3.44, -0.10), way: Vec3::new(SIDE[i] * 0.12, 0.99, -0.04).normalize() },
                2 => LAID.of(i),
                _ if i == a => LEVEL.of(i),
                _ => HANG.of(i),
            };
            self.goes(s, i, t + if i == a { 0.0 } else { 0.12 }, d.range(0.65, 0.95), v, None, Ease::Soft, [SIDE[i] * 0.14, 0.0, -0.08]);
            self.home(s, i, until - 0.9 + 0.1 * i as f32, 0.8, Ease::Soft);
        }
    }
    /// She has been taken out of it. They drop; or one of them goes after her, and shuts on nothing; or both of them come to where she was, and feel. And after that they come up by
    /// themselves, side by side, and are held out, for whoever might bring her back.
    fn bereft(&self, s: &mut Score, _: &Rig, j: &Job, t: f32) -> f32 {
        let mut d = s.dice.fork("bereft");
        let to = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
        let i = if to.x.abs() > 0.15 { nearer(j.at) } else { d.below(2) };
        // (both lamps at once, and then neither)
        self.shows(s, t, 0.04, 1.0, 1.0);
        self.shows(s, t + d.range(0.25, 0.6), 0.25, 0.0, 0.0);
        let e = match d.below(3) {
            0 => { let e = self.drops(s, i, t, 0.8); self.drops(s, 1 - i, t + d.range(0.06, 0.2), 0.8).max(e) }
            1 => {
                self.drops(s, 1 - i, t + 0.05, 0.7);
                let v = Pos { tip: Vec3::new(SHOULDER[0] * SIDE[i], SEAT[1] + 0.02, 0.0) + to * 1.66, way: (to + Vec3::Y * 0.08).normalize() };
                let e = self.goes(s, i, t + 0.08, 0.30, v, Some(Vec3::Y), Ease::Out, [0.0, 0.10, 0.0]);
                self.knocks(s, i, e, 0.5, 1.2);
                let stays = d.range(0.8, 1.4);
                let h = self.hand(s, i, e);
                s.shake(&h, stays, 0.012, 10.0);
                // (and a hand's breadth further, though there is no more of it)
                self.goes(s, i, e + 0.15, stays - 0.15, Pos { tip: v.tip + to * 0.12, way: v.way }, Some(Vec3::Y), Ease::Stalk, [0.0; 3])
            }
            _ => {
                let mut e = t;
                for (n, k) in [i, 1 - i].into_iter().enumerate() {
                    let over = Pos { tip: Vec3::new(-SIDE[k] * 0.12, SEAT[1] + 0.20 + 0.10 * n as f32, -0.12), way: Vec3::new(-SIDE[k] * 0.93, -0.30, -0.08).normalize() };
                    let mut u = self.goes(s, k, t + 0.12 + 0.12 * n as f32, 0.36, over, None, Ease::Snap, [SIDE[k] * 0.10, 0.18, -0.16]);
                    for _ in 0..2 { u = self.goes(s, k, u + d.range(0.05, 0.2), 0.16, Pos { tip: over.tip - Vec3::Y * 0.10, ..over }, None, Ease::Stalk, [0.0; 3]); self.knocks(s, k, u, 0.25, 1.3); u = self.goes(s, k, u, 0.22, over, None, Ease::Soft, [0.0; 3]); }
                    e = e.max(u);
                }
                e + d.range(0.2, 0.6)
            }
        };
        let (a, up) = (d.below(2), d.range(1.3, 1.9));
        let b = self.home(s, a, e + 0.2, up, Ease::Stalk);
        self.home(s, 1 - a, e + 0.2 + d.range(0.10, 0.45), up, Ease::Stalk).max(b)
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let b = Blades::new(rig, &mut s, j);
    if throat::shared(&mut s, rig, spec, j, &b) { return s.done(); }
    let c = Throat::of(rig, 0);
    let m = Manner::of(&throat::mind(j));
    let mut d = s.dice.fork("own");
    s.fight(0, 0.0, 0.1, if throat::awake(j) { 0.4 } else { 0.0 });
    match MAKE.options[j.option.max(OWN) as usize].id {
        "stop" => stop(&mut s, rig, &b, &c, &m, &mut d, j),
        "go" => go(&mut s, rig, &b, &c, &m, &mut d, j),
        "hold" => hold(&mut s, rig, &b, &c, &m, &mut d, j),
        "slow" => slow(&mut s, rig, &b, &c, &m, &mut d, j),
        "hit" => hit(&mut s, rig, &b, &c, &mut d, j),
        "pull" => pull(&mut s, rig, &b, &mut d),
        _ => empty(&mut s, &b, &mut d),
    }
    s.done()
}

/// She looks at whoever it is about. Whoever has given up caring goes by the clock, and looks straight ahead.
fn looks(s: &mut Score, m: &Manner, c: &Throat, t: f32, at: Spot) {
    s.sees(0, t, Some(if m.omits() { Spot::On(c.seat, Vec3::new(0.0, 0.10, -4.0)) } else { at }));
}
/// One blade falls across the way, level, a hand's breadth before whoever would have gone, and stands. Her face turns there.
fn stop(s: &mut Score, rig: &Rig, b: &Blades, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let far = j.at.x.hypot(j.at.z);
    let i = if d.chance(0.82) { nearer(j.at) } else { 1 - nearer(j.at) };
    let to = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    looks(s, m, c, 0.0, Spot::At(j.at + Vec3::Y * 0.4));
    if !m.omits() { s.heeds(c.seat, 0.05, 0.35, Some(Spot::At(j.at)), 40.0, 4.0); }
    b.shows(s, 0.28, 0.08, 1.0, 0.0);
    // ---- to whoever is near it comes down before the throat; to whoever is not it is laid out over the road
    let near = far < 3.2;
    let high = if near { d.range(1.42, 1.52) } else { 2.10 };
    let v = if near { across(i, j.at, (far - 0.50).clamp(0.56, 0.86), high) } else { Pos { tip: Vec3::new(SHOULDER[0] * SIDE[i], high, 0.0) + to * 1.86, way: to } };
    let above = near && d.chance(0.6) || !near;
    // first it is lifted: that is all the warning there is
    let up = if above { Pos { tip: v.tip * Vec3::new(0.72, 1.0, 0.72) + Vec3::Y * d.range(0.62, 0.95), way: (v.way + Vec3::Y * 0.9).normalize() } } else { Pos { tip: v.tip - v.way * 0.62 + Vec3::Y * 0.05 - to * 0.12, way: (v.way + to * 0.7).normalize() } };
    let look = Some(if near { to } else { Vec3::Y.cross(to) });
    let t = b.goes(s, i, 0.0, 0.24 / m.pace, up, look, Ease::Out, [0.0, 0.05, 0.0]);
    let a = m.act(s, t - m.waits, 0.20);
    let t = b.goes(s, i, a.t, a.long, v, look, if a.halts.is_some() { a.ease } else { Ease::Hit }, [0.0; 3]);
    a.house(s, c, Spot::On(rig.arms[rig.arm(ARMS[i])].tool, Vec3::NEG_Y * 0.3));
    b.knocks(s, i, t - 0.03, 0.8 * m.hard, 0.85);
    s.deed(t, Deed::Serve(0));
    s.cue(t, What::Jolt(0.02 * m.hard));
    // ---- it trembles after the fall, and stands
    let mut h = b.hand(s, i, t);
    s.shake(&h, 0.55, 0.016 * m.hard + m.tremor, 12.0);
    let stands = d.range(3.0, 4.0);
    if m.tells() { s.shake(&h, stands, m.tremor, 8.0); }
    s.wait(&mut h, 0.6);
    // after a while a finger's breadth nearer: somebody has shifted from one foot to the other
    if near && d.chance(0.45) && !m.omits() { let n = Pos { tip: v.tip + to * 0.045, ..v }; b.goes(s, i, t + d.range(1.0, 1.8), 0.16, n, look, Ease::Hit, [0.0; 3]); b.knocks(s, i, t + 1.6, 0.25, 1.4); }
    // ---- the other one follows, or not
    if near && d.chance(0.35) { let o = across(1 - i, j.at, (far - 0.50).clamp(0.56, 0.80), high - 0.34); let u = t + d.range(0.25, 0.7); b.goes(s, 1 - i, u, 0.5, o, Some(to), Ease::Stalk, [0.0; 3]); b.home(s, 1 - i, t + stands - 0.3, 0.6, Ease::Soft); }
    if !m.omits() && d.chance(0.3) { s.say(t + 0.5, Voice::Head, "stop"); }
    b.home(s, i, t + stands, 0.75 / m.pace, Ease::Soft);
    s.heeds(c.seat, t + stands, 0.7, None, 40.0, 4.0);
    s.end(t + stands + 0.9);
}

/// It folds; and the other sweeps them over, in strokes. The last one is held.
fn go(s: &mut Score, rig: &Rig, b: &Blades, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let i = if d.chance(0.75) { nearer(j.at) } else { 1 - nearer(j.at) };
    let to = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    let side = to.cross(Vec3::Y) * SIDE[i];
    looks(s, m, c, 0.0, Spot::At(j.at + Vec3::Y * 0.4));
    if !m.omits() { s.heeds(c.seat, 0.05, 0.4, Some(Spot::At(j.at)), 40.0, 3.0); }
    // the one that barred the way is folded first
    b.goes(s, 1 - i, 0.0, 0.45, FOLD.of(1 - i), None, Ease::Snap, [0.0, 0.0, -0.10]);
    b.shows(s, 0.30, 0.08, 0.0, 1.0);
    // ---- from where they stand, across, and on
    let strokes = if m.kind() { d.int(3, 4) } else if m.omits() { 1 } else { d.int(2, 4) };
    let from = Pos { tip: Vec3::new(SHOULDER[0] * SIDE[i], 1.72, 0.0) + to * 1.30 + side * 0.55, way: (to * 0.85 + side * 0.55 - Vec3::Y * 0.30).normalize() };
    let over = Pos { tip: Vec3::new(SHOULDER[0] * SIDE[i], 1.95, 0.0) + to * 1.05 - side * 0.60, way: (to * 0.45 - side * 0.80 - Vec3::Y * 0.10).normalize() };
    let look = Some(Vec3::Y * 0.6 + side * 0.6);
    let mut t = b.goes(s, i, 0.05, 0.40 / m.pace, from, look, m.ease, [0.0, 0.10, 0.0]);
    for n in 0..strokes {
        let far = 1.0 - 0.10 * n as f32;
        let w = d.range(0.30, 0.42) / m.pace;
        let end = Pos { tip: from.tip.lerp(over.tip, far), way: from.way.lerp(over.way, far).normalize() };
        t = b.goes(s, i, t, w, end, look, if m.is(throat::Mood::Cross) { Ease::Hit } else { Ease::Snap }, [0.0, -0.13, 0.0]);
        b.knocks(s, i, t - w * 0.5, 0.35 * m.hard, 1.1 + 0.06 * n as f32);
        if n == 0 { s.deed(t - w * 0.6, Deed::Serve(0)); }
        if n + 1 < strokes { t = b.goes(s, i, t + d.range(0.02, 0.12), d.range(0.36, 0.50) / m.pace, from, look, Ease::Soft, [0.0, 0.22, 0.0]); }
    }
    // ---- held: go on, go on
    let held = d.range(1.6, 3.2);
    let mut h = b.hand(s, i, t);
    if m.tremor > 0.0 { s.shake(&h, held, m.tremor, 9.0); }
    s.wait(&mut h, 0.1);
    if m.kind() {
        // (and a last small one, for whoever comes after)
        let e = b.goes(s, i, t + held * 0.5, 0.30, Pos { tip: over.tip + side * 0.18, way: over.way }, look, Ease::Soft, [0.0; 3]);
        b.goes(s, i, e, 0.26, over, look, Ease::Snap, [0.0; 3]);
        s.say(t + held * 0.5, Voice::Head, "go");
    }
    let _ = rig;
    b.home(s, i, t + held, 0.8 / m.pace, Ease::Soft);
    b.home(s, 1 - i, t + held + 0.1, 0.5, Ease::Soft);
    s.heeds(c.seat, t + held, 0.7, None, 40.0, 3.0);
    s.end(t + held + 0.95);
}

/// Something comes on, and does not look as if it would stop: both, one above the other, red; and she leans towards it for as long as it takes.
fn hold(s: &mut Score, rig: &Rig, b: &Blades, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let to = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    let long = d.range(3.2, 5.8);
    s.sees(0, 0.0, Some(Spot::At(j.at)));
    s.heeds(c.seat, 0.0, 0.3, Some(Spot::At(j.at)), 40.0, 9.0);
    b.shows(s, 0.22, 0.05, 1.0, 0.0);
    let a = if d.chance(0.6) { nearer(j.at) } else { 1 - nearer(j.at) };
    let (hi, lo) = (d.range(1.86, 2.00), d.range(1.46, 1.58));
    let mut ends = [0.0f32; 2];
    let mut at = [FOLD; 2];
    for (n, i) in [a, 1 - a].into_iter().enumerate() {
        let v = across(i, j.at, if n == 0 { 0.92 } else { 0.84 }, if n == 0 { hi } else { lo });
        at[i] = within(i, v);
        let up = Pos { tip: v.tip * Vec3::new(0.7, 1.0, 0.7) + Vec3::Y * 0.55, way: (v.way + Vec3::Y * 0.7).normalize() };
        let t = b.goes(s, i, 0.02 + n as f32 * d.range(0.10, 0.28), 0.22, up, Some(to), Ease::Out, [0.0; 3]);
        let t = b.goes(s, i, t, 0.18, v, Some(to), Ease::Hit, [0.0; 3]);
        b.knocks(s, i, t - 0.02, 1.0, 0.8 + 0.12 * n as f32);
        ends[n] = t;
        let h = b.hand(s, i, t);
        s.shake(&h, 0.5, 0.018, 12.0);
        if m.tells() { s.shake(&h, long, m.tremor, 9.0); }
    }
    s.deed(ends[0], Deed::Serve(0));
    s.cue(ends[1], What::Jolt(0.04));
    // ---- she leans: how far
    let lean = d.range(0.04, 0.085) * if m.tells() { -0.5 } else { 1.0 };
    s.go(c.seat, Dof::X, 0.25, 0.7, to.x * lean, Ease::Stalk);
    s.go(c.seat, Dof::Z, 0.25, 0.7, to.z * lean, Ease::Stalk);
    // ---- and they beat against each other, or they do not
    let mut t = ends[1] + d.range(0.5, 0.9);
    if d.chance(0.6) {
        while t < ends[1] + long - 0.7 {
            let h = d.range(0.13, 0.17);
            for i in 0..2 { let up = if at[i].tip.y > 1.7 { -1.0 } else { 1.0 }; b.goes(s, i, t, h, Pos { tip: at[i].tip + Vec3::Y * up * 0.155, ..at[i] }, Some(to), Ease::Hit, [0.0; 3]); }
            b.knocks(s, a, t + h - 0.02, 0.9, d.range(0.95, 1.05));
            for i in 0..2 { b.goes(s, i, t + h, 0.22, at[i], Some(to), Ease::Out, [0.0; 3]); }
            t += d.range(0.50, 0.62);
        }
    }
    let over = ends[1] + long;
    s.say(ends[1] + 0.3, Voice::Head, "hold");
    s.heeds(c.seat, over, 0.8, None, 40.0, 9.0);
    s.go(c.seat, Dof::X, over, 0.7, 0.0, Ease::Soft);
    s.go(c.seat, Dof::Z, over, 0.7, 0.0, Ease::Soft);
    let _ = rig;
    for i in 0..2 { b.home(s, i, over + 0.14 * i as f32, 0.7, Ease::Soft); }
    s.end(over + 1.0);
}

/// Somebody slow is still on the road. The green is held; and the free blade goes along beside them, a metre off, at their own pace, until they are over.
fn slow(s: &mut Score, rig: &Rig, b: &Blades, c: &Throat, m: &Manner, d: &mut Dice, j: &Job) {
    let who = |j: J, p: Vec3| Spot::Of(throat::user(rig), j, p);
    let i = nearer(j.at);
    let to = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    let sees = d.range(0.2, 0.7) / m.pace;
    let long = d.range(5.0, 7.5);
    s.sees(0, sees * 0.5, Some(who(J::Head, Vec3::ZERO)));
    s.heeds(c.seat, sees, 0.6, Some(who(J::Chest, Vec3::ZERO)), 40.0, 6.0);
    s.set(b.q.aim, Dof::RY, 0.0);
    s.heeds(b.q.aim, 0.0, 0.02, Some(who(J::Chest, Vec3::ZERO)), 170.0, 0.0);
    b.shows(s, sees, 0.1, 0.0, 1.0);
    // ---- the other one is laid out against whatever comes
    let away = 1 - i;
    b.goes(s, away, sees, 0.55, LEVEL.of(away), Some(Vec3::NEG_Z), Ease::Snap, [0.0, 0.2, -0.2]);
    b.knocks(s, away, sees + 0.5, 0.5, 0.95);
    s.deed(sees + 0.55, Deed::Serve(0));
    // ---- how near it goes: at the height of their shoulder, on a line from the mast to them; the point of it a little behind them
    let near = d.range(1.42, 1.58);
    let high = d.range(1.42, 1.62);
    let mut h = b.hand(s, i, sees + 0.10);
    let at = Spot::On(b.q.aim, Vec3::new(0.0, high, -near));
    s.point(&h, Way::With(b.q.aim, Vec3::new(-0.10 * SIDE[i], -0.22, -0.97)), 0.7);
    s.over(&mut h, at, 0.85 / m.pace, Ease::Stalk, [to.x * 0.1, 0.25, to.z * 0.1]);
    if m.tremor > 0.0 { s.shake(&h, long, m.tremor, 8.0); }
    // it goes along; and nods, step for step
    let mut n = 0;
    while h.t < sees + long {
        let w = d.range(0.42, 0.56);
        s.over(&mut h, at.off([0.0, if n % 2 == 0 { 0.022 } else { -0.012 }, if n % 5 == 4 { -0.06 } else { 0.0 }]), w, Ease::Soft, [0.0; 3]);
        n += 1;
    }
    // ---- a small stroke behind them: there. That is the kerb
    if !m.omits() {
        s.over(&mut h, at.off([0.26 * SIDE[i], 0.10, 0.12]), 0.26, Ease::Out, [0.0; 3]);
        s.over(&mut h, at.off([-0.22 * SIDE[i], -0.04, 0.0]), 0.30, Ease::Snap, [0.0, -0.05, 0.0]);
        b.knocks(s, i, h.t - 0.1, 0.25, 1.3);
        if m.kind() { s.wait(&mut h, 0.6); s.say(h.t - 0.4, Voice::Head, "slow"); }
    }
    b.free[i].set(h.t);
    let t = h.t + 0.1;
    b.home(s, i, t, 0.8, Ease::Soft);
    b.home(s, away, t + 0.2, 0.8, Ease::Soft);
    s.heeds(c.seat, t, 0.8, None, 40.0, 6.0);
    s.end(t + 1.15);
}

/// It did not stop. The blade is flung round, and the whole arm is out of its shoulder and hangs by a tendon; the lamps go mad. And after a while the other one comes, takes it, sets it
/// back in, and holds it there until it stays.
fn hit(s: &mut Score, rig: &Rig, b: &Blades, c: &Throat, d: &mut Dice, j: &Job) {
    let i = nearer(j.at);
    let o = 1 - i;
    let from = Vec3::new(j.at.x, 0.0, j.at.z).normalize_or(Vec3::NEG_Z);
    // (it came from there, and has gone on past the mast. So the arm is thrown out and round to the front, more or less: neither across her nor up over its own shoulder, for there is no
    // way for an elbow there)
    let on = (from.cross(Vec3::Y) * SIDE[i] + from * d.range(0.30, 1.05)).normalize_or(Vec3::X * SIDE[i]);
    let foot = b.q.foot[i];
    let back = rig.bones[foot as usize].rest.inverse();
    let v = LEVEL.of(i);
    // ---- the blow: .1 s
    b.goes(s, i, 0.0, 0.06, Pos { tip: v.tip + on * 0.05, way: v.way }, None, Ease::Line, [0.0; 3]);
    let t = 0.10;
    s.deed(t, Deed::Serve(0));
    s.sound(t, "arm.mill.tear", Spot::On(foot, Vec3::ZERO), 1.0, 1.1);
    b.knocks(s, i, t, 1.0, 0.6);
    s.cue(t, What::Hurt(0.35));
    s.cue(t, What::Jolt(0.25));
    s.fx(t, 0.25, Fx::Shards, Spot::On(rig.arms[rig.arm(ARMS[i])].tool, Vec3::NEG_Y * 0.4), (on + Vec3::Y * 0.4).into(), 1.2);
    s.fx(t, 0.30, Fx::Sparks, Spot::On(foot, Vec3::ZERO), (on + Vec3::Y * 0.5).into(), 0.8);
    s.fx(t, 0.4, Fx::Gush, Spot::On(foot, Vec3::ZERO), (on * 0.6 - Vec3::Y * 0.2).into(), 0.6);
    s.fx(t + 0.3, 7.0, Fx::Oil, Spot::On(foot, Vec3::ZERO), [0.0, -1.0, 0.0], 0.35);
    s.power(0, t, 0.0, Some(2.0));
    s.power(0, t + 0.25, 0.4, Some(1.0));
    s.power(0, t + 0.8, 0.02, None);
    s.say(t + 0.35, Voice::Head, "hit");
    // all of her is thrown the same way
    s.go(c.seat, Dof::RZ, t, 0.10, -on.x * 14.0, Ease::Out);
    s.go(c.seat, Dof::RX, t, 0.10, on.z * 12.0, Ease::Out);
    s.go(c.seat, Dof::RZ, t + 0.12, 0.9, 0.0, Ease::Snap);
    s.go(c.seat, Dof::RX, t + 0.12, 0.9, 0.0, Ease::Snap);
    // ---- flung round once, and down; the shoulder is a hand's breadth from where it belongs, and what it hangs by can be seen
    let out = Vec3::new(SIDE[i] * d.range(0.13, 0.19), -d.range(0.20, 0.30), d.range(-0.10, 0.06));
    let slide = |s: &mut Score, t: f32, long: f32, w: Vec3, e: Ease| { let l = back.transform_vector3(w); s.go(foot, Dof::X, t, long, l.x, e); s.go(foot, Dof::Y, t, long, l.y, e); s.go(foot, Dof::Z, t, long, l.z, e) };
    slide(s, t, 0.16, out * Vec3::new(1.3, -0.4, 1.0), Ease::Out);
    slide(s, t + 0.16, 0.45, out, Ease::Drop);
    let sh = Vec3::new(SHOULDER[0] * SIDE[i], SHOULDER[1], SHOULDER[2]);
    let e = b.goes(s, i, t, 0.20, Pos { tip: sh + on * 1.25 + Vec3::Y * 0.72, way: (on + Vec3::Y * 0.7).normalize() }, None, Ease::Out, [0.0; 3]);
    let e = b.goes(s, i, e, 0.30, Pos { tip: sh + Vec3::new(SIDE[i] * 0.55, -0.45, 0.0) + on * 0.55, way: (on * 0.3 - Vec3::Y).normalize() }, None, Ease::In, [0.0, 0.25, 0.0]);
    // it swings, less and less; the wrist is turned as no wrist is turned
    let hang = Pos { tip: sh + out + Vec3::new(SIDE[i] * 0.10, -1.60, -0.04), way: Vec3::new(SIDE[i] * d.range(-0.35, 0.35), -0.92, d.range(-0.35, 0.35)).normalize() };
    let mut e = b.goes(s, i, e, 0.45, Pos { tip: hang.tip - on * 0.30 + Vec3::Y * 0.05, way: hang.way }, None, Ease::Soft, [0.0; 3]);
    for n in 0..4 { let far = 0.22 * 0.62f32.powi(n) * if n % 2 == 0 { 1.0 } else { -1.0 }; e = b.goes(s, i, e, 0.52, Pos { tip: hang.tip + on * far + Vec3::Y * far.abs() * 0.15, way: (hang.way + on * far * 0.8).normalize() }, None, Ease::Soft, [0.0; 3]); b.knocks(s, i, e - 0.2, 0.25, 0.7); }
    // ---- the lamps
    let mut u = t;
    while u < t + 4.6 { let r = d.chance(0.5); b.shows(s, u, 0.03, if r { 1.3 } else { 0.0 }, if r { 0.0 } else { 1.2 }); u += d.range(0.06, 0.34) * (1.0 + (u - t) * 0.35); }
    b.shows(s, u, 0.4, 0.5, 0.0);
    // ---- she looks at it. Then at the other one
    let arm = Spot::On(rig.arms[rig.arm(ARMS[i])].tool, Vec3::NEG_Y * 0.2);
    s.sees(0, t + 0.9, Some(arm));
    b.goes(s, o, t + 0.05, 0.4, CROSS.of(o), None, Ease::Snap, [0.0; 3]);
    s.cue(t + 1.5, What::Dread(0.2));
    // ---- the other comes over, and takes it under the elbow
    let mut t = (t + d.range(4.2, 5.6)).max(e + 0.2);
    s.sees(0, t - 0.4, Some(Spot::On(rig.arms[rig.arm(ARMS[o])].tool, Vec3::NEG_Y * 0.4)));
    let under = |w: Vec3| { let p = sh + w + Vec3::new(SIDE[i] * 0.16, -0.17, -0.15); Pos { tip: p, way: Vec3::new(SIDE[i] * 0.90, -0.05, 0.34).normalize() } };
    t = b.goes(s, o, t, 1.05, under(out + Vec3::new(0.0, -0.10, -0.14)), Some(Vec3::Y), Ease::Stalk, [0.0, -0.10, -0.35]);
    t = b.goes(s, o, t, 0.35, under(out), Some(Vec3::Y), Ease::Soft, [0.0; 3]);
    b.knocks(s, o, t, 0.4, 1.2);
    let both = |s: &mut Score, t: f32, long: f32, w: Vec3, e: Ease| { slide(s, t, long, w, e); b.goes(s, o, t, long, under(w), Some(Vec3::Y), e, [0.0; 3]); b.goes(s, i, t, long, Pos { tip: hang.tip + (w - out), way: hang.way }, None, e, [0.0; 3]) };
    let tries = d.int(1, 3);
    for n in 0..tries {
        // up, to where it belongs; and in
        t = both(s, t, 0.75, Vec3::new(SIDE[i] * 0.075, 0.035, -0.02), Ease::Oil) + d.range(0.1, 0.4);
        s.sound(t, "arm.mill.strain", Spot::On(foot, Vec3::ZERO), 0.5, 1.3);
        if n + 1 < tries {
            t = both(s, t, 0.16, Vec3::new(SIDE[i] * 0.030, 0.0, 0.0), Ease::Hit);
            s.sound(t, "arm.mill.slip", Spot::On(foot, Vec3::ZERO), 0.7, 1.0);
            s.cue(t, What::Hurt(0.12));
            t = both(s, t + 0.05, 0.32, out * 0.75, Ease::Drop) + d.range(0.3, 0.9);
        } else {
            t = both(s, t, 0.14, Vec3::ZERO, Ease::Hit);
            s.sound(t, "arm.mill.head.knuckle", Spot::On(foot, Vec3::ZERO), 1.0, 0.7);
            s.cue(t, What::Hurt(0.25));
            s.cue(t, What::Jolt(0.05));
            s.fx(t, 0.12, Fx::Dust, Spot::On(foot, Vec3::ZERO), [0.0, 0.3, -1.0], 0.6);
            s.power(0, t, 0.0, Some(1.7));
            s.power(0, t + 0.1, 0.4, Some(1.0));
            s.power(0, t + 0.6, 0.02, None);
            for e in 0..2 { s.lid(0, e, t, 0.03, Some(0.05)); s.lid(0, e, t + 0.5, 0.3, Some(1.0)); s.lid(0, e, t + 0.9, 0.02, None); }
        }
    }
    // ---- it holds it there until it stays. How long that is, it knows from the last time
    let holds = d.range(2.6, 5.0);
    let mut u = t + 0.6;
    while u < t + holds - 0.6 { let w = d.range(0.5, 0.9); let p = under(Vec3::ZERO); b.goes(s, o, u, w, Pos { tip: p.tip + Vec3::new(0.0, d.range(0.0, 0.012), 0.0), way: p.way }, Some(Vec3::Y), Ease::Soft, [0.0; 3]); u += w + 0.1; }
    s.sees(0, t + 0.8, Some(Spot::On(foot, Vec3::ZERO)));
    // ---- it lets go, a little at a time; and the arm lifts itself, and is not quite straight
    let u = t + holds;
    let p = under(Vec3::ZERO);
    let e = b.goes(s, o, u, 0.5, Pos { tip: p.tip - Vec3::Y * 0.05, way: p.way }, Some(Vec3::Y), Ease::Stalk, [0.0; 3]);
    let near = d.range(0.2, 0.6);
    b.home(s, o, e + near, 0.9, Ease::Soft);
    let f = FOLD.of(i);
    let mut h = b.hand(s, i, e + 0.2);
    s.shake(&h, 1.6, 0.012, 9.0);
    h.t += 0.01;
    b.free[i].set(h.t);
    let e = b.goes(s, i, e + 0.25, 1.4, Pos { tip: f.tip + Vec3::new(SIDE[i] * 0.10, -0.12, 0.0), way: (f.way + Vec3::X * SIDE[i] * 0.14).normalize() }, None, Ease::Notch(5), [SIDE[i] * 0.12, 0.0, -0.15]);
    b.shows(s, e, 0.3, 0.6, 0.0);
    s.sees(0, e, None);
    let e = b.home(s, i, e + 0.5, 0.8, Ease::Soft);
    s.end(e + 0.5);
}

/// Somebody has pulled the lever: they hang.
fn pull(s: &mut Score, rig: &Rig, b: &Blades, d: &mut Dice) {
    s.go(b.q.lever, Dof::RX, 0.0, 0.22, 96.0, Ease::Hit);
    s.sound(0.2, "arm.mill.latch", Spot::On(b.q.lever, Vec3::ZERO), 0.6, 1.1);
    s.sees(0, 0.0, Some(Spot::Of(throat::user(rig), J::HandR, Vec3::ZERO)));
    let t = 0.24 + d.range(0.0, 0.2);
    b.shows(s, t, 0.12, 0.0, 0.0);
    let e = b.lies(s, rig, 0.0, t, 0.9);
    s.deed(t + 0.35, Deed::Serve(0));
    s.sees(0, e - 0.3, Some(Spot::Of(throat::user(rig), J::Face, Vec3::ZERO)));
    // after a while one of them lifts a little, to see whether it may
    let i = d.below(2);
    let v = HANG.of(i);
    let u = b.free[i].get().max(e) + d.range(0.4, 1.2);
    let u = b.goes(s, i, u, 0.5, Pos { tip: v.tip + Vec3::new(SIDE[i] * 0.08, 0.16, -0.10), way: v.way }, None, Ease::Stalk, [0.0; 3]);
    let u = b.goes(s, i, u + 0.2, 0.4, v, None, Ease::Drop, [0.0; 3]);
    for k in 0..2 { b.home(s, k, u + 0.1, 0.7, Ease::Soft); }
    s.go(b.q.lever, Dof::RX, u, 0.5, 0.0, Ease::Soft);
    s.end(u + 0.9);
}

/// Nobody is in it. They lift themselves a hand's breadth off the hollow. Then one of them feels for whoever ought to be there; or both shut from either side on a face that is not; or one goes
/// out over the road, as it always has. And they are folded again.
fn empty(s: &mut Score, b: &Blades, d: &mut Dice) {
    let i = d.below(2);
    let t = d.range(0.1, 0.35);
    for n in 0..2 {
        let v = DEAD.of(n);
        b.goes(s, n, t + 0.12 * (n != i) as i32 as f32, 0.40, Pos { tip: v.tip + Vec3::new(SIDE[n] * 0.06, 0.16, -0.05), way: v.way }, None, Ease::Stalk, [0.0; 3]);
    }
    let e = match d.below(3) {
        0 => {
            let over = Pos { tip: Vec3::new(0.0, SEAT[1] + 0.13, -0.04), way: Vec3::new(-SIDE[i] * 0.86, -0.42, -0.20).normalize() };
            let mut e = b.goes(s, i, t + 0.40, 0.30, over, None, Ease::Snap, [0.0, 0.08, 0.0]);
            s.deed(e, Deed::Serve(0));
            for n in 0..d.int(1, 3) { e = b.goes(s, i, e, 0.10, Pos { tip: over.tip - Vec3::Y * 0.10, way: over.way }, None, Ease::Hit, [0.0; 3]); b.knocks(s, i, e, 0.35, 1.3 - 0.05 * n as f32); e = b.goes(s, i, e, 0.14, over, None, Ease::Out, [0.0; 3]); }
            e
        }
        1 => {
            // where her cheeks would be; and nearer; and nearer
            let at = |n: usize, x: f32| Pos { tip: Vec3::new(SIDE[n] * x, SEAT[1] + 0.50, -0.16), way: Vec3::new(SIDE[n] * 0.10, 0.985, -0.10).normalize() };
            let mut e = t;
            for n in 0..2 { e = e.max(b.goes(s, n, t + 0.40, 0.36, at(n, 0.34), None, Ease::Snap, [SIDE[n] * 0.12, 0.0, -0.12])); }
            s.deed(e, Deed::Serve(0));
            for x in [0.22, 0.12] { let u = e + d.range(0.08, 0.24); for n in 0..2 { e = b.goes(s, n, u, 0.16, at(n, x), None, Ease::Stalk, [0.0; 3]); } b.knocks(s, i, e, 0.25, 1.4); }
            e + d.range(0.2, 0.5)
        }
        _ => {
            b.shows(s, t + 0.45, 0.06, 0.8, 0.0);
            let e = b.goes(s, i, t + 0.40, 0.42, LEVEL.of(i), None, Ease::Snap, [0.0, 0.15, -0.15]);
            b.knocks(s, i, e, 0.6, 0.9);
            s.deed(e, Deed::Serve(0));
            let e = e + d.range(0.5, 1.1);
            b.shows(s, e, 0.3, 0.0, 0.0);
            e
        }
    };
    for n in 0..2 { b.home(s, n, e + 0.10 * n as f32 + 0.1, 0.7, Ease::Drop); }
    s.end(e + 1.05);
}

/// What she says about it, besides what the crossing makes her call out.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "stop", temper: Temper::Any, text: "Not yet." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Any, text: "That's near enough. It is sharper than it looks." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Talks, text: "Wait. There is something coming. There is always something coming." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Talks, text: "I know that you are late. They all are." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Fond, text: "One moment. I should not like to have to look at that again." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Pleads, text: "Please stand still. I can't watch you and the road." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Fights, text: "Go on, then. Lean on it. See which of us gives." },
    Line { who: Voice::Head, about: "stop", temper: Temper::Numb, text: "Stop." },
    Line { who: Voice::Head, about: "go", temper: Temper::Any, text: "Now. You, and you. Go on, I have it." },
    Line { who: Voice::Head, about: "go", temper: Temper::Any, text: "Quickly, and don't run." },
    Line { who: Voice::Head, about: "go", temper: Temper::Fond, text: "Go on, my dears. I've got all of it." },
    Line { who: Voice::Head, about: "go", temper: Temper::Talks, text: "There. That's all of you. I counted." },
    Line { who: Voice::Head, about: "go", temper: Temper::Pleads, text: "Go, please, go, while it's stopped." },
    Line { who: Voice::Head, about: "go", temper: Temper::Fights, text: "What are you waiting for? I haven't got another arm." },
    Line { who: Voice::Head, about: "go", temper: Temper::Numb, text: "Go." },
    Line { who: Voice::Head, about: "hold", temper: Temper::Any, text: "It isn't slowing down." },
    Line { who: Voice::Head, about: "hold", temper: Temper::Any, text: "Stand back. I can hold it. I think that I can hold it." },
    Line { who: Voice::Head, about: "hold", temper: Temper::Pleads, text: "Look at me! Please! Look at me, and not at the road!" },
    Line { who: Voice::Head, about: "hold", temper: Temper::Fights, text: "Come on, then! Come on!" },
    Line { who: Voice::Head, about: "hold", temper: Temper::Fond, text: "Behind me. All of you, behind me." },
    Line { who: Voice::Head, about: "hold", temper: Temper::Talks, text: "It's red. It has been red for ever so long. What more can I be?" },
    Line { who: Voice::Head, about: "hold", temper: Temper::Numb, text: "Here it comes." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Any, text: "There's no hurry. I can hold this all day. I do." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Any, text: "Mind the kerb. There. You're over." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Fond, text: "Take your time. I like to see somebody walk." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Talks, text: "They can wait. That's what they have been given brakes for." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Pleads, text: "A little quicker, if you can. It gets heavy on this side." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Fights, text: "Let them hoot. Let them just try it." },
    Line { who: Voice::Head, about: "slow", temper: Temper::Numb, text: "Walk." },
    Line { who: Voice::Head, about: "hit", temper: Temper::Any, text: "It didn't stop. I had it out. They must have seen it." },
    Line { who: Voice::Head, about: "hit", temper: Temper::Any, text: "Did they get across? Did all of them get across?" },
    Line { who: Voice::Head, about: "hit", temper: Temper::Fond, text: "It's all right. The other one knows what to do. It has done it before." },
    Line { who: Voice::Head, about: "hit", temper: Temper::Talks, text: "That was mine. That was my arm. I can feel it hanging." },
    Line { who: Voice::Head, about: "hit", temper: Temper::Pleads, text: "Somebody! It's only hanging by the one! Somebody!" },
    Line { who: Voice::Head, about: "hit", temper: Temper::Fights, text: "I've got your number! I've got it, do you hear?" },
    Line { who: Voice::Head, about: "hit", temper: Temper::Numb, text: "Again." },
];
