//! The fortune box. A pulpit the colour of old blood, and two hands that hold it from behind as one holds somebody's head: the fingers go round it, and the thumbs come up over the
//! table. They shut her eyes for her. Behind her stands a wheel with nine plates of enamel, like the glory behind a saint; a needle takes one down and lays it on her forehead, and she
//! says what is on it. There is a ninth. It is black.
//!
//! What the numbers of a job mean: `much` which plate, 1 to 8 (`tell`, `small`). Serve(0) is the second at which it is said.

use super::head_till::{aims, backbone, bare_arm, dress, fine, hoop, Aim, Dress, Palm};
use super::throat::{self, with_shared, Limb, Manner, Mood, Throat};
use super::*;
use crate::body::J;
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::Weave;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Voice, What};
use crate::stuff as S;
use glam::Quat;

pub const MAKE: Make = Make {
    id: "fortune",
    name: "fortune box",
    sort: Sort::Head,
    room: [0.875, 0.78, 2.156],
    options: with_shared![
        Choice { id: "tell", name: "A coin", about: "Thumbs on her eyes, a plate on her forehead, and a card.", takes: takes::HEAD },
        Choice { id: "ninth", name: "The ninth", about: "It sticks. Once in thirty times it does not.", takes: takes::HEAD },
        Choice { id: "broke", name: "No coin", about: "She looks at the slot, and then at you.", takes: takes::HEAD },
        Choice { id: "stuck", name: "The coin sticks", about: "A thumb is sent down after it.", takes: takes::HEAD },
        Choice { id: "small", name: "For a child", about: "She shuts her eyes herself.", takes: takes::HEAD },
        Choice { id: "empty", name: "Nobody in it", about: "The thumbs close over nothing.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.12, 20.0, 5.0, 3.1],
};
/// The end of the neck: `berths::seat_at` has the same.
const NECK: P3 = [0.0, 1.031, 0.019];
const TABLE: f32 = 0.885;
/// The axle of the wheel, and how far out on it the plates sit.
const AXLE: P3 = [0.0, 1.375, 0.285];
const OUT: f32 = 0.372;
/// Where the thumbs come up through the table (the first at her right hand, +x), how high their shoulder is, and how long they are.
const ROOT: P3 = [0.335, TABLE, 0.020];
const LIFT: f32 = 0.045;
const LONG: [f32; 2] = [0.365, 0.355];
/// From the wrist to the pad of a thumb.
const PAD: f32 = 0.066;
/// Where the needle hangs from.
const OVER: P3 = [0.0, 2.060, 0.045];
const THUMBS: [&str; 2] = ["tip.thumb0", "tip.thumb1"];
const PLATES: [&str; 9] = ["tip.plate1", "tip.plate2", "tip.plate3", "tip.plate4", "tip.plate5", "tip.plate6", "tip.plate7", "tip.plate8", "tip.plate9"];

/// What is on the plates: a boat; an eye with a tear; a ring with a gap; a door; a sun; a head on a stand; a mouth; scales.
const SIGNS: [[&str; 11]; 8] = [
    [".....#.....", ".....##....", ".....###...", ".....####..", ".....#####.", ".....#.....", "#....#....#", ".#########.", "..#######..", "...........", "##.##.##.##"],
    ["...........", "...#####...", ".##.....##.", "#...###...#", "#..#####..#", "#...###...#", ".##.....##.", "...#####...", "......#....", ".....###...", "......#...."],
    ["...####....", "..#....#...", ".#......#..", ".#......#..", ".#.........", ".#.....#...", "..#...#....", "...###.....", ".........#.", "........###", ".........#."],
    ["..#######..", "..#.....#..", "..#.....#..", "..#.....#..", "..#.....#..", "..#...#.#..", "..#.....#..", "..#.....#..", "..#.....#..", "..#######..", "###########"],
    [".....#.....", ".#...#...#.", "..#.....#..", "....###....", "...#####...", "##.#####.##", "...#####...", "....###....", "..#.....#..", ".#...#...#.", ".....#....."],
    ["....###....", "...#####...", "...#.#.#...", "...#####...", "....###....", ".....#.....", ".....#.....", "...#####...", "....###....", "....###....", "..#######.."],
    ["...........", "..#######..", ".#.#.#.#.#.", "#..#.#.#..#", "#.........#", "#.........#", "#..#.#.#..#", ".#.#.#.#.#.", "..#######..", "...........", "..........."],
    [".....#.....", ".#########.", ".#...#...#.", "#.#..#..#.#", "#.#..#..#.#", "###..#..###", ".#...#...#.", ".....#.....", ".....#.....", "....###....", "..#######.."],
];

fn build(k: &mut Bench, s: &Spec) {
    let d = dress(s);
    let black = s.house == 1;
    let blood = S::ENAMEL_RED.rust(if d.poor { 0.34 } else { 0.10 }, 6.0).lit(if black { 0.62 } else { 0.92 });
    // ---- a plinth, and a pulpit in folds, like cloth that has been cast
    k.taper([0.0, 0.0, 0.02], [0.84, 0.72], [0.0, 0.065, 0.02], [0.76, 0.64], d.iron);
    let size = |y: f32| -> [f32; 2] { let q = [(0.05, [0.350, 0.292]), (0.30, [0.285, 0.238]), (0.52, [0.272, 0.226]), (0.76, [0.330, 0.276]), (0.86, [0.372, 0.312])]; let i = (0..3).rfind(|i| y >= q[*i].0).unwrap_or(0).max(if y >= q[3].0 { 3 } else { 0 }); let u = ((y - q[i].0) / (q[i + 1].0 - q[i].0)).clamp(0.0, 1.0); [0, 1].map(|c| q[i].1[c] + (q[i + 1].1[c] - q[i].1[c]) * u) };
    let ring = |y: f32| -> Vec<Vec3> { let [w, z] = size(y); (0..28).map(|i| { let a = (i as f32 + 0.5) / 28.0 * std::f32::consts::TAU; let r = if i % 2 == 0 { 1.0 } else { 0.905 }; Vec3::new(a.sin() * w * r, y, 0.02 - a.cos() * z * r) }).collect() };
    k.skin(&[ring(0.05), ring(0.30), ring(0.52), ring(0.76), ring(0.86)], [false, false], blood);
    // ---- two hands hold it from behind
    for q in [-1.0f32, 1.0] {
        for i in 0..4 {
            let y0 = 0.705 - 0.122 * i as f32 - if q > 0.0 { 0.0 } else { 0.060 };
            let thick = [0.96f32, 1.0, 0.94, 0.80][i];
            let p = |deg: f32, up: f32, r: f32| { let a = deg.to_radians(); let y = y0 + up; let [w, z] = size(y); (Vec3::new(q * a.sin() * (w + 0.012), y, 0.02 - a.cos() * (z + 0.012)), r * thick) };
            let end = [9.0f32, 4.0, 7.0, 14.0][i];
            k.gut(&[p(168.0, 0.020, 0.024), p(140.0, 0.034, 0.033), p(110.0, 0.026, 0.0225), p(83.0, 0.012, 0.0300), p(60.0, 0.0, 0.0205), p(end + 28.0, -0.008, 0.0265), p(end + 11.0, -0.012, 0.0185), p(end, -0.013, 0.0080)], 6, d.bone);
        }
        // the back of that hand, and what it comes from
        k.gut(&[(Vec3::new(q * 0.02, 0.10, 0.335), 0.030), (Vec3::new(q * 0.05, 0.34, 0.325), 0.034), (Vec3::new(q * 0.075, 0.52, 0.305), 0.056), (Vec3::new(q * 0.10, 0.70, 0.320), 0.046), (Vec3::new(q * 0.20, 0.800, 0.290), 0.034), (Vec3::new(q * 0.315, 0.850, 0.120), 0.030)], 6, d.bone);
    }
    // ---- the table, a mouth in its edge
    k.turned([0.0, TABLE - 0.021, 0.0], [90.0, 0.0, 0.0], |k| {
        k.plate([0.0, TABLE - 0.021, 0.0], &[[-0.425, 0.28], [-0.33, 0.375], [0.33, 0.375], [0.425, 0.28], [0.425, -0.24], [0.31, -0.385], [-0.31, -0.385], [-0.425, -0.24]], 0.042, d.trim).clad(F::Skin, d.trim);
    });
    k.cube([0.0, TABLE - 0.021, -0.388], [0.200, 0.036, 0.016], d.iron);
    k.cube([0.0, TABLE - 0.021, -0.3935], [0.160, 0.012, 0.010], S::OIL);
    k.part("card", [0.0, TABLE - 0.021, -0.290], |k| card(k, &d));
    // ---- what the coin goes down
    let gullet = k.part("gullet", [-0.290, TABLE, -0.215], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.046, -0.002], [0.042, 0.012], [0.032, 0.016]], 8, d.trim);
        k.ring([0.0; 3], 5, 0.030, |k, _| { k.gut(&[(Vec3::new(0.0, 0.006, 0.0), 0.0034), (Vec3::new(0.0, 0.118, 0.002), 0.0030), (Vec3::new(0.0, 0.148, -0.024), 0.0038)], 4, S::GLASS.lit(1.5)); });
        for (y, r) in [(0.044f32, 0.029f32), (0.082, 0.029), (0.120, 0.032), (0.148, 0.055)] { hoop(k, [0.0, y, 0.0], r, 0.0044, d.trim); }
    });
    k.on(gullet, |k| for n in ["coin", "coin.b"] { k.part(n, [0.0, 0.022, 0.0], |k| { k.tube([0.0, -0.004, 0.0], [0.0, 0.004, 0.0], 0.0225, 9, S::BRASS.rust(0.0, 4.0)); }); });
    // ---- behind her: a bone that holds the wheel, bends over it, and has a lamp and a needle at its end
    k.gut(&[(Vec3::new(0.0, 0.80, 0.338), 0.044), (Vec3::new(0.0, 1.06, 0.362), 0.027), (Vec3::new(0.0, 1.30, 0.366), 0.030), (Vec3::new(0.0, 1.375, 0.366), 0.044), (Vec3::new(0.0, 1.45, 0.366), 0.030), (Vec3::new(0.0, 1.62, 0.366), 0.024)], 7, d.bone);
    backbone(k, &[([0.0, 1.60, 0.366], 0.086), ([0.0, 1.80, 0.350], 0.082), ([0.0, 1.98, 0.240], 0.076), ([0.0, 2.075, 0.050], 0.066), ([0.0, 2.060, -0.090], 0.048)], [0.0, 0.3, 1.0], d.bone, S::SINEW_DARK);
    k.gut(&[(Vec3::new(0.0, 2.050, -0.100), 0.012), (Vec3::new(0.0, 2.030, -0.170), 0.008), (Vec3::new(0.0, 1.985, -0.195), 0.007)], 5, d.trim);
    k.lathe([0.0, 1.992, -0.195], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.024, 0.014], [0.030, 0.030]], 7, d.trim);
    k.lathe([0.0, 1.966, -0.195], [0.0, -1.0, 0.0], &[[0.016, 0.0], [0.020, 0.012], [0.011, 0.028]], 6, d.lamp.lit(1.15));
    k.lamp([0.0, 1.93, -0.215], d.rgb, 1.7);
    // ---- the wheel: hub, nine fingers, a hoop, nine plates; and on every plate a light of its own, but for the last
    let wheel = k.part("wheel", AXLE, |k| {
        k.lathe([0.0, 0.0, 0.050], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.030, 0.040], [0.078, 0.050], [0.084, 0.066], [0.050, 0.076], [0.026, 0.094], [0.010, 0.100]], 9, d.trim);
        for i in 0..9 { k.turned([0.0; 3], [0.0, 0.0, i as f32 * 40.0 + 20.0], |k| { k.gut(&[(Vec3::new(0.0, 0.060, 0.0), 0.0135), (Vec3::new(0.0, 0.140, 0.0), 0.0085), (Vec3::new(0.0, 0.185, 0.0), 0.0115), (Vec3::new(0.0, 0.265, 0.0), 0.0070), (Vec3::new(0.0, 0.310, 0.0), 0.0095), (Vec3::new(0.0, 0.400, -0.004), 0.0030)], 5, d.bone); }); }
        k.gut(&(0..=18).map(|i| { let a = (i as f32 * 20.0).to_radians(); (Vec3::new(a.sin() * 0.292, a.cos() * 0.292, 0.006), 0.0085) }).collect::<Vec<_>>(), 5, d.trim);
        for i in 0..9 { k.turned([0.0; 3], [0.0, 0.0, i as f32 * 40.0], |k| { k.tube([0.0, OUT - 0.055, 0.010], [0.0, OUT - 0.055, -0.020], 0.007, 5, S::STEEL); }); }
    });
    for (i, n) in PLATES.into_iter().enumerate() {
        let a = (i as f32 * 40.0).to_radians();
        // (so that a plate that stands uppermost stands upright)
        k.on(wheel, |k| k.part_r(n, [-a.sin() * OUT, a.cos() * OUT, -0.014], [0.0, 0.0, i as f32 * 40.0], |k| {
            let tin = d.poor && i == 2;
            let m = if i == 8 { S::BLACK_IRON.rust(0.0, 4.0).lit(0.55) } else if tin { S::PLATE_RUST } else if black { S::SHELL.lit(0.62).rust(0.04, 4.0) } else { S::ENAMEL.rust(0.05, 4.0) };
            let leaf: Vec<[f32; 2]> = [[-0.030, -0.080], [0.030, -0.080], [0.064, -0.028], [0.066, 0.030], [0.040, 0.068], [0.0, 0.086], [-0.040, 0.068], [-0.066, 0.030], [-0.064, -0.028]].to_vec();
            k.plate([0.0, 0.0, 0.0], &leaf, 0.008, if i == 8 { S::OIL } else { blood });
            fine(k, 4.0, |k| {
                let inner: Vec<[f32; 2]> = leaf.iter().map(|p| [p[0] * 4.0 * 0.86, p[1] * 4.0 * 0.86]).collect();
                k.plate([0.0, 0.0, -0.018], &inner, 0.012, if i == 8 { m } else { S::ENAMEL.weave(Weave::Cast).lit(if black { 0.62 } else if tin { 0.5 } else { 1.10 }).rust(0.0, 4.0).grain(0.35).edge(0.0).run(0.0) }).draw(F::Front, |t, _| {
                    if i == 8 { return; }
                    let (x0, y0) = ((t.w - 11) / 2, (t.h - 11) / 2 + 1);
                    // (whoever stands before it has her left hand at their right: it is written from there)
                    for (y, row) in SIGNS[i].iter().enumerate() { for (x, c) in row.bytes().enumerate() { if c == b'#' { t.put(t.w - 1 - (x0 + x as i32), y0 + y as i32, [84, 22, 18, 255]); } } }
                });
            });
            k.lathe([0.0, 0.074, -0.004], [0.0, 0.0, -1.0], &[[0.0115, 0.0], [0.0125, 0.008], [0.0060, 0.017]], 6, if i == 8 { S::OIL } else { d.lamp });
            if i < 8 { k.lamp([0.0, 0.07, -0.04], d.rgb, 0.34); }
        }));
    }
    // ---- the needle
    let a = bare_arm(k, "tip.needle", OVER, [180.0, 0.0, 0.0], [0.365, 0.350, 0.075], 0.035, (Vec3::new(0.0, 0.300, 0.185), Vec3::new(0.0, 0.93, 0.35).normalize()));
    k.arms[a].bend = -1.0;
    let (foot, upper, fore, wrist, tool) = { let a = &k.arms[a]; (a.foot, a.upper, a.fore, a.wrist, a.tool) };
    k.on(foot, |k| { k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.034, 0.018], [0.022, 0.044], [0.018, 0.060]], 7, d.trim); });
    k.on(upper, |k| { k.tube([-0.020, 0.0, 0.0], [0.020, 0.0, 0.0], 0.013, 6, S::STEEL); k.gut(&[(Vec3::ZERO, 0.0115), (Vec3::new(0.0, 0.06, 0.003), 0.0085), (Vec3::new(0.0, 0.24, 0.003), 0.0065), (Vec3::new(0.0, 0.362, 0.0), 0.0115)], 5, d.bone); });
    k.on(fore, |k| { k.tube([-0.018, 0.0, 0.0], [0.018, 0.0, 0.0], 0.0135, 6, d.trim); k.gut(&[(Vec3::ZERO, 0.010), (Vec3::new(0.0, 0.10, -0.002), 0.0062), (Vec3::new(0.0, 0.27, 0.0), 0.0048), (Vec3::new(0.0, 0.346, 0.0), 0.0085)], 5, d.bone); k.gut(&[(Vec3::new(0.006, 0.02, 0.008), 0.002), (Vec3::new(0.008, 0.17, 0.012), 0.0032), (Vec3::new(0.003, 0.33, 0.006), 0.002)], 4, d.gut); });
    k.on(wrist, |k| { k.lathe([0.0, 0.010, 0.0], [0.0, -1.0, 0.0], &[[0.007, 0.0], [0.012, 0.006], [0.012, 0.014], [0.007, 0.020]], 6, S::STEEL); });
    k.on(tool, |k| { k.gut(&[(Vec3::ZERO, 0.0065), (Vec3::new(0.0, -0.030, 0.0), 0.0045), (Vec3::new(0.0, -0.062, 0.0), 0.0032), (Vec3::new(0.0, -0.080, 0.0), 0.0012)], 5, S::BLADE); for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(q * 0.004, -0.028, 0.0), 0.0030), (Vec3::new(q * 0.016, -0.052, 0.0), 0.0028), (Vec3::new(q * 0.006, -0.078, 0.0), 0.0014)], 4, S::STEEL); } });
    // ---- the throat
    let _ = throat::throat_in(k, 0, NECK, true, s.house);
    k.lathe([0.0, TABLE - 0.004, NECK[2]], [0.0, 1.0, 0.0], &[[0.105, 0.0], [0.100, 0.010], [0.062, 0.022]], 9, d.iron);
    // ---- and the thumbs of those two hands
    for (i, n) in THUMBS.into_iter().enumerate() {
        let q = [1.0f32, -1.0][i];
        let root = [q * ROOT[0], ROOT[1], ROOT[2]];
        let r = rests(i);
        let a = bare_arm(k, n, root, [0.0; 3], [LONG[0], LONG[1], PAD], LIFT, (r.tip - Vec3::from(root), r.way));
        let (foot, upper, fore, wrist, tool) = { let a = &k.arms[a]; (a.foot, a.upper, a.fore, a.wrist, a.tool) };
        k.on(foot, |k| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.050, 0.016], [0.032, 0.026], [0.026, 0.044]], 8, d.iron); k.gut(&[(Vec3::new(0.0, 0.0, 0.0), 0.030), (Vec3::new(0.0, 0.035, 0.0), 0.022)], 6, d.gut); });
        k.on(upper, |k| {
            k.tube([-0.025, 0.0, 0.0], [0.025, 0.0, 0.0], 0.0155, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.0180), (Vec3::new(0.0, 0.05, 0.002), 0.0135), (Vec3::new(0.0, 0.18, 0.006), 0.0092), (Vec3::new(0.0, 0.30, 0.002), 0.0120), (Vec3::new(0.0, LONG[0] - 0.004, 0.0), 0.0190)], 6, d.bone);
            k.gut(&[(Vec3::new(0.009, 0.03, 0.011), 0.003), (Vec3::new(0.012, 0.17, 0.018), 0.0072), (Vec3::new(0.008, 0.33, 0.012), 0.003)], 4, d.gut);
        });
        k.on(fore, |k| {
            k.tube([-0.024, 0.0, 0.0], [0.024, 0.0, 0.0], 0.0175, 6, d.iron);
            k.gut(&[(Vec3::ZERO, 0.0150), (Vec3::new(0.0, 0.10, -0.004), 0.0098), (Vec3::new(0.0, 0.24, -0.002), 0.0085), (Vec3::new(0.0, LONG[1] - 0.004, 0.0), 0.0140)], 6, d.bone);
            for x in [-0.008f32, 0.008] { k.gut(&[(Vec3::new(x * 0.8, 0.02, 0.010), 0.0028), (Vec3::new(x, 0.16, 0.016), 0.0050), (Vec3::new(x * 0.6, 0.33, 0.009), 0.0024)], 4, d.gut); }
        });
        k.on(wrist, |k| { k.lathe([0.0, 0.014, 0.0], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.019, 0.008], [0.019, 0.020], [0.012, 0.028]], 7, S::STEEL); });
        k.on(tool, |k| {
            // a bone, a joint, and a pad with lines on it such as nobody has twice; on its back a nail, looked after
            k.gut(&[(Vec3::ZERO, 0.0130), (Vec3::new(0.0, -0.016, 0.0), 0.0100), (Vec3::new(0.0, -0.030, 0.0), 0.0145)], 6, d.bone);
            k.loft(&[([0.0, -0.024, 0.002], [0.026, 0.022], 2.4), ([0.0, -0.042, 0.003], [0.036, 0.029], 2.6), ([0.0, -0.066, 0.003], [0.042, 0.030], 2.6), ([0.0, -0.088, 0.001], [0.034, 0.024], 2.4), ([0.0, -0.099, -0.002], [0.016, 0.012], 2.2)], [0.0, -1.0, 0.0], 8, S::RUBBER.weave(Weave::Rings(2)).lit(1.35).polish(0.15));
            k.hull([[-0.0125, -0.058, -0.0150], [0.0125, -0.058, -0.0150], [0.0125, -0.058, -0.0095], [-0.0125, -0.058, -0.0095], [-0.0110, -0.094, -0.0130], [0.0110, -0.094, -0.0130], [0.0110, -0.094, -0.0070], [-0.0110, -0.094, -0.0070]], S::BONE.rust(0.0, 4.0).lit(1.12));
        });
    }
    k.block([0.0, 0.0, 0.02], [0.72, TABLE, 0.64]);
}
fn card(k: &mut Bench, d: &Dress) {
    let ink = [84, 22, 18, 255];
    let _ = d;
    fine(k, 4.0, |k| { k.sheet([0.24, 0.0, 0.32], [-0.48, 0.0, 0.0], [0.0, 0.0, -0.64], S::ENAMEL.weave(Weave::Cast).lit(1.15).rust(0.0, 4.0).grain(0.25).edge(0.0).run(0.0)).draw(F::Skin, |t, dice| {
        for u in 1..t.w - 1 { t.put(u, 1, ink); t.put(u, t.h - 2, ink); }
        for v in 1..t.h - 1 { t.put(1, v, ink); t.put(t.w - 2, v, ink); }
        for v in (4..t.h - 4).step_by(2) { let mut x = 3; let to = t.w - 3 - dice.int(0, 4); while x < to { let l = dice.int(1, 4); for i in 0..l { if x + i < to { t.put(x + i, v, [52, 40, 36, 255]); } } x += l + 1; } }
    }); });
}

// ------------------------------------------------------------------------------------------------ how thumbs lie, and where things are

fn side(i: usize) -> f32 {
    [1.0, -1.0][i]
}
/// What the arm of a thumb has to be told so that its pad comes to lie at `at`, the thumb pointing along `f` and its nail to `b`.
fn thumb(i: usize, at: Vec3, f: Vec3, b: Vec3) -> Aim {
    aims(Vec3::new(side(i) * ROOT[0], ROOT[1], ROOT[2]), Quat::IDENTITY, PAD, at, Vec3::new(0.0, -PAD, 0.0175), f, b)
}
/// On the brass, before her, as somebody's lie who has time.
fn rests(i: usize) -> Aim {
    let q = side(i);
    thumb(i, Vec3::new(q * 0.262, TABLE + 0.002, -0.262), Vec3::new(-q * 0.30, -0.09, -0.95), Vec3::new(q * 0.10, 1.0, -0.05))
}
/// Over the edge at both sides, as they hang when nobody is there for them.
fn hangs(i: usize) -> Aim {
    let q = side(i);
    thumb(i, Vec3::new(q * 0.448, TABLE - 0.100, -0.120), Vec3::new(q * 0.10, -0.97, -0.18), Vec3::new(q * 1.0, 0.1, -0.25))
}
/// Before her eyes: how far apart they are, how high and how far out the middle of a lid is, against the place between them; and where a plate is laid on a forehead, from the end of the neck.
struct Face { eye: Vec3, brow: Vec3, high: f32, out: f32 }
fn face_of(class: u8) -> Face {
    let (x, y, high, out, brow) = match class {
        0 => (0.058, 0.016, 0.219, -0.204, Vec3::new(0.0, 0.312, -0.226)),
        1 => (0.060, -0.004, 0.249, -0.212, Vec3::new(0.0, 0.345, -0.216)),
        3 => (0.070, 0.004, 0.242, -0.262, Vec3::new(0.0, 0.392, -0.312)),
        4 => (0.080, 0.018, 0.497, -0.188, Vec3::new(0.0, 0.592, -0.205)),
        _ => (0.077, -0.008, 0.240, -0.220, Vec3::new(0.0, 0.350, -0.312)),
    };
    Face { eye: Vec3::new(x, y, -0.008), brow, high, out }
}
/// A thumb on one of her eyes: where its arm goes, measured from between them; and how it lies there.
fn on_lid(i: usize, f: &Face, up: f32, off: f32) -> (Spot, Aim) {
    let q = side(i);
    let o = Vec3::new(q * f.eye.x, f.eye.y + up, f.eye.z - off);
    let at = Vec3::from(NECK) + Vec3::new(0.0, f.high, f.out) + o;
    let a = thumb(i, at, Vec3::new(-q * 0.52, 0.80, 0.16), Vec3::new(q * 0.22, -0.05, -1.0));
    (Spot::Of(0, J::Face, o + a.tip - at), a)
}
/// The same turn, as near as may be to the one it has.
fn near(r: f32, was: f32) -> f32 {
    r + ((was - r) / 360.0).round() * 360.0
}
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
fn hump(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    soft((x - a) / (b - a)) * soft((d - x) / (d - c))
}
/// Which plate stands uppermost when nobody has asked, and how far it has got to the next: it creeps on, one a minute; at the ninth it shudders, and goes back the way it came.
fn creeps(c: f32) -> f32 {
    const EACH: f32 = 52.0;
    let u = (c / EACH).rem_euclid(16.0);
    let (n, x) = (u.floor(), u.fract());
    let go = soft((x - 0.82) / 0.18);
    if n < 7.0 { n + go } else if n < 8.0 {
        // half way to the ninth; and no further
        let y = (x - 0.72) / 0.28;
        7.0 + if y <= 0.0 { 0.0 } else { 0.46 * soft(y * 2.6) * (1.0 - soft((y - 0.72) / 0.28)) + 0.05 * (y * 60.0).sin() * hump(y, 0.36, 0.40, 0.66, 0.74) }
    } else { 7.0 - (n - 8.0) * 0.875 - go * 0.875 }
}

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    throat::alive(rig, p, n, 0);
    let m = &n.heads[0];
    let seed = crate::dice::mix(n.seed as u64 ^ 0xF027);
    let c = n.clock + (seed % 1000) as f32 * 0.83;
    let awake = m.awake();
    let on = awake as u8 as f32;
    let (fear, quiet) = (soft((m.fear - 0.35) / 0.3) * on, soft((m.mute - 0.62) / 0.16) * on);
    let stare = since(n.clocks.stare, 0.4, 1.5) * on;
    // ---- the wheel
    let w = rig.bone("wheel");
    p.turn(w, Vec3::Z, -40.0 * creeps(c) + stir(c * 11.0, seed ^ 3) * 0.5 * fear);
    // ---- the thumbs: they lie on the brass; one of them taps when somebody comes by; and when she is put out they lie on her lids, and stay there
    let nears = n.clocks.near;
    let which = (seed >> 7) as usize & 1;
    let f = face_of(m.class);
    for i in 0..2 {
        let q = side(i);
        let mut a = rests(i);
        let c = c + i as f32 * 7.3;
        let tap = |x: f32| { let u = x.rem_euclid(1.0); if u < 0.45 { soft(u / 0.45) } else if u < 0.62 { 1.0 - (u - 0.45) / 0.17 } else { 0.0 } };
        let idle = tap(c * 1.5) * soft((stir(c * 0.13, seed ^ (20 + i as u64)) - 0.45) * 4.0) * (1.0 - quiet);
        let greet = if i == which && nears >= 0.0 { hump(nears, 0.1, 0.4, 2.2, 2.9) * tap(nears * 2.1) } else { 0.0 };
        a.tip += Vec3::Y * 0.024 * (idle.max(greet) * on);
        // looked at, they draw in beneath her chin; afraid, they are nearer still, and tremble
        let near_her = (stare * 0.75).max(fear);
        a.tip = a.tip.lerp(a.tip + Vec3::new(-q * 0.095, 0.0, 0.060), near_her);
        a.tip += Vec3::new(stir(c * 0.5, seed ^ (30 + i as u64)), 0.0, stir(c * 0.4, seed ^ (40 + i as u64))) * 0.003 * on;
        if fear > 0.0 { a.tip += Vec3::new(stir(c * 12.0, seed ^ (50 + i as u64)), stir(c * 13.0, seed ^ (52 + i as u64)).abs(), stir(c * 11.0, seed ^ (54 + i as u64))) * 0.0035 * fear; }
        let (at, way, roll) = if m.there && !m.on { let (s, l) = on_lid(i, &f, 0.0, 0.0); (s, l.way, near(l.roll, a.roll)) } else if !m.there { let h = hangs(i); (Spot::At(h.tip + Vec3::X * stir(c * 0.3, seed ^ 60) * 0.004), h.way, near(h.roll, a.roll)) } else { (Spot::At(a.tip), a.way, a.roll) };
        let way = Way::Dir(way);
        p.reach[rig.arm(THUMBS[i])] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    }
    // ---- the needle hangs over all of it, and goes to and fro a little, as one goes along a line with a finger
    let a = rig.arm("tip.needle");
    let look = Vec3::new(stir(c * 0.17, seed ^ 70) * 0.10, stir(c * 0.21, seed ^ 71) * 0.03, stir(c * 0.13, seed ^ 72) * 0.05) * on;
    let at = Spot::At(Vec3::from(OVER) + Vec3::new(0.0, -0.300, -0.185) + look);
    let way = Way::Dir(Vec3::new(look.x * 2.0, -0.93, -0.35));
    p.reach[a] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    // ---- the lights: a little by day; at night they go round
    let night = soft(n.clocks.night * 2.0);
    for (l, lamp) in rig.lamps.iter().enumerate() {
        let Some(i) = PLATES.iter().position(|n| rig.bone(n) == lamp.bone) else { if lamp.bone == crate::kit::BASE { p.lamp[l] = (0.45 + 0.55 * night) * if awake { 1.0 } else { 0.4 }; } continue };
        let round = { let u = (c * 0.55 - i as f32 / 8.0).rem_euclid(1.0); 0.18 + 0.95 * hump(u, 0.0, 0.10, 0.12, 0.42) };
        p.lamp[l] = (0.34 * (1.0 - night) + round * night) * if awake { 1.0 - 0.45 * quiet } else { 0.12 } * if fear > 0.3 && stir(c * 9.0, seed ^ (80 + i as u64)) > 0.7 { 0.3 } else { 1.0 };
    }
    // ---- whoever says nothing any more lets a card stand in the slot
    let card = rig.bone("card");
    p.slide(card, Vec3::NEG_Z * 0.045 * quiet);
    for n in ["coin", "coin.b"] { p.grow[rig.bone(n) as usize] = Vec3::splat(GONE); }
}

// ------------------------------------------------------------------------------------------------ what it does with it

#[derive(Clone, Copy)]
struct Thumb { p: Palm, i: usize, roll: f32 }
struct Box_<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Throat,
    m: Manner,
    k: f32,
    f: Face,
    wheel: Id,
    plates: [Id; 9],
    lamps: [Option<usize>; 9],
    card: Id,
    gullet: Id,
    coins: [Id; 2],
    needle: usize,
    /// how the wheel stands, in degrees, once everything that has been said of it is done
    turned: f32,
}
impl<'a> Box_<'a> {
    fn of(rig: &'a Rig, j: &'a Job, k: f32) -> Box_<'a> {
        let mind = throat::mind(j);
        let plates = PLATES.map(|n| rig.bone(n));
        Box_ { rig, j, q: Throat::of(rig, 0), m: Manner::of(&mind), k, f: face_of(mind.class), wheel: rig.bone("wheel"), lamps: plates.map(|b| rig.lamps.iter().position(|l| l.bone == b)), plates, card: rig.bone("card"), gullet: rig.bone("gullet"), coins: [rig.bone("coin"), rig.bone("coin.b")], needle: rig.arm("tip.needle"), turned: 0.0 }
    }
    fn secs(&self, v: f32) -> f32 {
        self.m.secs(v * self.k)
    }
    fn e(&self, own: Ease) -> Ease {
        match self.m.mood { Mood::Afraid => Ease::Snap, Mood::Cross => Ease::Hit, Mood::Quiet | Mood::Lost => Ease::Soft, _ => own }
    }
    fn begins(&self, s: &mut Score) {
        for b in [self.card].into_iter().chain(self.coins) { s.mine(b); }
        for b in self.coins { s.set(b, Dof::Size, -1.0); }
    }
    /// From here on the wheel and the lights do what they are told, and not what they do all day.
    fn takes_the_wheel(&self, s: &mut Score, t: f32) {
        s.over_from(self.wheel, t, 0.20);
        for l in self.lamps.into_iter().flatten() { s.lamp_from(l, t, 0.20); s.lamp(l, 0.0, 0.01, 0.45); }
    }
    fn there(&self, s: &mut Score, b: Id, t: f32, on: bool) {
        s.go(b, Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    fn user(&self, j: J) -> Spot {
        Spot::Of(throat::user(self.rig), j, Vec3::ZERO)
    }
    // ---- the thumbs
    fn thumb(&self, s: &mut Score, i: usize, t: f32) -> Thumb {
        let arm = self.rig.arm(THUMBS[i]);
        s.leaves(arm, 0.25);
        let r = rests(i);
        s.roll(&s.hand_at(arm, 0.0), r.roll, 0.0, Ease::Line);
        Thumb { p: Palm { h: s.hand_at(arm, t) }, i, roll: r.roll }
    }
    fn goes(&self, s: &mut Score, h: &mut Thumb, at: Spot, a: Aim, secs: f32, e: Ease, arc: P3) {
        h.roll = near(a.roll, h.roll);
        h.p.goes_to(s, at, Aim { roll: h.roll, ..a }, secs, e, arc);
    }
    /// It is laid on one of her eyes, and presses until that is shut.
    fn shuts_eye(&self, s: &mut Score, h: &mut Thumb, secs: f32) -> f32 {
        let (at, a) = on_lid(h.i, &self.f, 0.052, 0.012);
        let q = side(h.i);
        self.goes(s, h, at, a, secs, self.e(Ease::Stalk), [q * 0.03, 0.03, -0.09]);
        let t = h.p.h.t;
        let (at, a) = on_lid(h.i, &self.f, 0.0, 0.0);
        let down = self.secs(0.17);
        self.goes(s, h, at, a, down, Ease::Soft, [0.0; 3]);
        // (her right eye is at +x)
        let eye = 1 - h.i;
        s.lid(0, eye, t - 0.02, 0.02, Some(1.0));
        s.lid(0, eye, t, down * 0.9, Some(0.0));
        s.sound(t, "arm.mill.head.finger", at, 0.22, 0.7);
        s.go(self.q.seat, Dof::Z, t, down, 0.005, Ease::Soft);
        h.p.h.t
    }
    /// And taken off it again.
    fn frees_eye(&self, s: &mut Score, h: &mut Thumb, secs: f32) {
        let t = h.p.h.t;
        let (at, a) = on_lid(h.i, &self.f, 0.020, 0.045);
        let q = side(h.i);
        self.goes(s, h, at, a, secs * 0.35, Ease::Soft, [0.0; 3]);
        let eye = 1 - h.i;
        s.lid(0, eye, t + secs * 0.25, 0.25, Some(1.0));
        s.lid(0, eye, t + secs * 0.25 + 0.27, 0.02, None);
        s.go(self.q.seat, Dof::Z, t, 0.3, 0.0, Ease::Soft);
        let r = rests(h.i);
        self.goes(s, h, Spot::At(r.tip), r, secs * 0.65, Ease::Soft, [q * 0.05, 0.05, -0.08]);
    }
    fn goes_home(&self, s: &mut Score, h: &mut Thumb, secs: f32) {
        let r = rests(h.i);
        self.goes(s, h, Spot::At(r.tip), r, secs, Ease::Soft, [0.0, 0.05, 0.0]);
    }
    fn taps(&self, s: &mut Score, h: &mut Thumb, times: usize) {
        let r = rests(h.i);
        for _ in 0..times {
            self.goes(s, h, Spot::At(r.tip + Vec3::Y * 0.026), r, 0.11, Ease::Out, [0.0; 3]);
            self.goes(s, h, Spot::At(r.tip), r, 0.06, Ease::Hit, [0.0; 3]);
            s.sound(h.p.h.t, "arm.mill.head.knuckle", Spot::At(r.tip), 0.32 * self.m.hard, 1.15);
            let w = s.dice.range(0.05, 0.14);
            h.p.waits(s, w);
        }
    }
    // ---- the coin
    /// It falls from their hand into the gullet, and down. Says when it is through.
    fn swallows(&self, s: &mut Score, t: f32) -> f32 {
        let b = self.coins[0];
        let up = |y: f32| y - 0.022;
        s.go(b, Dof::Y, t, 0.001, up(0.215), Ease::Line);
        self.there(s, b, t + 0.001, true);
        let mut u = t + 0.002;
        for (i, (y, long)) in [(0.150f32, 0.11f32), (0.120, 0.06), (0.082, 0.055), (0.044, 0.05), (0.006, 0.05)].into_iter().enumerate() {
            u = s.go(b, Dof::Y, u, long, up(y), Ease::In);
            let v = s.dice.range(-0.010, 0.010);
            s.go(b, Dof::X, u - long, long, v, Ease::Line);
            s.sound(u, "arm.mill.head.coin", Spot::On(self.gullet, Vec3::new(0.0, y, 0.0)), 0.42 - 0.05 * i as f32, 1.45 - 0.11 * i as f32);
        }
        let round = 540.0 * s.dice.sign();
        s.go(b, Dof::RX, t, u - t, round, Ease::Line);
        self.there(s, b, u + 0.03, false);
        self.q.runs(s, u, 0.45, 0.35, false);
        u
    }
    // ---- the wheel
    /// It runs, so many times round and on to that plate (0 the first), slower and slower, and every plate that passes is heard. Says when it stands.
    fn wheels(&mut self, s: &mut Score, t: f32, long: f32, plate: usize, rounds: i32, past: f32) -> f32 {
        self.takes_the_wheel(s, t);
        let dir = if rounds < 0 { -1.0f32 } else { 1.0 };
        let to = -40.0 * plate as f32;
        let mut far = (to - self.turned).rem_euclid(360.0);
        if dir < 0.0 { far -= 360.0; }
        far += 360.0 * dir * (rounds.abs() - 1).max(0) as f32;
        let end = self.turned + far;
        let all = far + past * 40.0 * dir;
        s.go(self.wheel, Dof::RZ, t, long, self.turned + all, Ease::Out);
        let n = (all.abs() / 40.0).floor() as usize;
        for i in 1..=n {
            let y = i as f32 * 40.0 / all.abs();
            let x = 1.0 - (1.0 - y).max(0.0).powf(1.0 / 2.3);
            s.sound(t + long * x, "arm.mill.head.tick", Spot::On(self.wheel, Vec3::new(0.0, OUT, 0.0)), 0.30, 1.5 - 0.5 * y);
        }
        s.hum_to(t, long * 0.8, "arm.on.mill.head.clockwork", Spot::On(self.wheel, Vec3::ZERO), [0.35, 0.05], [1.3, 0.6]);
        let mut e = t + long;
        if past.abs() > 0.01 {
            // too far. It thinks better of it, and comes back click by click
            e = s.go(self.wheel, Dof::RZ, e + self.secs(0.16), 0.17 * past.abs().max(1.0), end, Ease::Notch(past.abs().round().max(1.0) as u8));
            for i in 0..past.abs().round().max(1.0) as usize { s.sound(e - 0.17 * i as f32, "arm.mill.head.tick", Spot::On(self.wheel, Vec3::new(0.0, OUT, 0.0)), 0.4, 0.9); }
        } else {
            // it settles, a little to and fro
            e = s.go(self.wheel, Dof::RZ, e, 0.09, end - 3.0 * dir, Ease::Soft);
            e = s.go(self.wheel, Dof::RZ, e, 0.08, end, Ease::Hit);
        }
        self.turned = end;
        s.sound(e, "arm.mill.head.plate", Spot::On(self.wheel, Vec3::new(0.0, OUT, 0.0)), 0.30, 1.2);
        for (i, l) in self.lamps.into_iter().enumerate() { if let Some(l) = l { s.lamp(l, e - 0.05, 0.12, if i == plate { 1.7 } else { 0.20 }); } }
        e
    }
    // ---- a plate, wherever it goes: in the directions of the room, upright, whichever way the wheel stands
    #[allow(clippy::too_many_arguments)]
    fn plate_to(&self, s: &mut Score, p: usize, t: f32, long: f32, at: Vec3, lean: f32, e: Ease) -> f32 {
        let round = (p as f32 * 40.0 + self.turned).to_radians();
        let from = Vec3::from(AXLE) + Quat::from_rotation_z(round) * Vec3::Y * OUT + Vec3::NEG_Z * 0.014;
        let d = Quat::from_rotation_z(-round) * (at - from);
        let b = self.plates[p];
        s.go(b, Dof::X, t, long, d.x, e);
        s.go(b, Dof::Y, t, long, d.y, e);
        s.go(b, Dof::Z, t, long, d.z, e);
        s.go(b, Dof::RX, t, long, lean, e);
        let deg = (p as f32 * 40.0 + self.turned).rem_euclid(360.0);
        s.go(b, Dof::RZ, t, long, if deg > 180.0 { 360.0 - deg } else { -deg }, e)
    }
    fn back_on(&self, s: &mut Score, p: usize, t: f32, long: f32) -> f32 {
        let b = self.plates[p];
        for d in [Dof::X, Dof::Y, Dof::Z, Dof::RX, Dof::RZ] { s.go(b, d, t, long, 0.0, Ease::Soft); }
        s.sound(t + long, "arm.mill.head.plate", Spot::On(b, Vec3::ZERO), 0.35, 1.1);
        t + long
    }
    /// Where the plate that stands uppermost is.
    fn top(&self) -> Vec3 {
        Vec3::from(AXLE) + Vec3::new(0.0, OUT, -0.014)
    }
    fn brow(&self) -> Vec3 {
        Vec3::from(NECK) + self.f.brow
    }
    fn holds(&self, p: usize) -> Spot {
        Spot::On(self.plates[p], Vec3::new(0.0, 0.080, -0.010))
    }
    /// The needle comes down behind her crown and has hold of the plate that stands there.
    fn hooks(&self, s: &mut Score, h: &mut crate::score::Hand, p: usize) {
        s.point(h, Way::dir([0.0, -0.45, 0.90]), self.secs(0.30));
        let side = s.dice.sign() * 0.10;
        s.over(h, self.holds(p).off([0.0, 0.035, -0.030]), self.secs(0.32), self.e(Ease::Stalk), [side, 0.03, 0.0]);
        if s.dice.chance(0.16) {
            // it slips off the rim, and has to feel for it
            s.to(h, self.holds(p).off([0.026, 0.006, -0.006]), 0.09, Ease::Hit);
            s.sound(h.t, "arm.mill.slip", self.holds(p), 0.3, 1.6);
            s.to(h, self.holds(p).off([-0.020, 0.030, -0.030]), 0.12, Ease::Out);
        }
        s.to(h, self.holds(p), 0.09, Ease::Hit);
        s.sound(h.t, "arm.mill.head.finger", self.holds(p), 0.4, 1.4);
        s.wait(h, 0.05);
    }
    /// It carries it over her crown, on one side or the other, to where it is wanted.
    fn over_her(&self, s: &mut Score, h: &mut crate::score::Hand, p: usize, to: Vec3) -> f32 {
        let q = s.dice.sign();
        let k = self.secs(1.0);
        let top = self.top();
        let t = self.plate_to(s, p, h.t, 0.10 * k, top + Vec3::new(0.0, 0.004, -0.045), 0.0, Ease::Out);
        let high = (self.brow().y + 0.50).max(1.93);
        let t = self.plate_to(s, p, t, 0.24 * k, Vec3::new(q * 0.150, high - 0.02, 0.080), -14.0, Ease::Soft);
        s.point(h, Way::dir([0.0, -1.0, 0.10]), 0.30 * k);
        let t = self.plate_to(s, p, t, 0.22 * k, Vec3::new(q * 0.165, high - 0.09, -0.230), 10.0, Ease::Line);
        h.t = t - 0.10 * k;
        s.point(h, Way::dir([0.0, -0.80, 0.60]), 0.30 * k);
        let t = self.plate_to(s, p, t, 0.26 * k, to, 0.0, Ease::Soft);
        h.t = t;
        t
    }
    /// And back to its place on the wheel, by the way it came.
    fn takes_back(&self, s: &mut Score, h: &mut crate::score::Hand, p: usize) -> f32 {
        let q = s.dice.sign();
        let k = self.secs(0.85);
        let high = (self.brow().y + 0.50).max(1.93);
        let from = self.brow();
        let t = self.plate_to(s, p, h.t, 0.12 * k, from + Vec3::new(0.0, 0.03, -0.06), 0.0, Ease::Out);
        let t = self.plate_to(s, p, t, 0.24 * k, Vec3::new(q * 0.165, high - 0.09, -0.230), 12.0, Ease::Soft);
        h.t = t - 0.05;
        s.point(h, Way::dir([0.0, -1.0, 0.10]), 0.22 * k);
        let t = self.plate_to(s, p, t, 0.20 * k, Vec3::new(q * 0.150, high - 0.02, 0.080), -12.0, Ease::Line);
        h.t = h.t.max(t - 0.05);
        s.point(h, Way::dir([0.0, -0.45, 0.90]), 0.22 * k);
        let t = self.plate_to(s, p, t, 0.22 * k, self.top() + Vec3::new(0.0, 0.004, -0.040), 0.0, Ease::Soft);
        let t = self.back_on(s, p, t, 0.10);
        h.t = t + 0.03;
        s.home(h, self.secs(0.45));
        t
    }
    /// Laid on her forehead: she feels it.
    fn lays(&self, s: &mut Score, h: &mut crate::score::Hand, p: usize) -> f32 {
        let t = self.plate_to(s, p, h.t, 0.10, self.brow(), 0.0, Ease::Hit);
        h.t = t;
        s.sound(t - 0.02, "arm.mill.head.plate", self.holds(p), 0.45, 0.8);
        s.cue(t, What::Dread(0.05));
        s.go(self.q.seat, Dof::RX, t - 0.02, 0.07, 3.0, Ease::Out);
        s.go(self.q.seat, Dof::RX, t + 0.07, 0.4, 0.0, Ease::Soft);
        t
    }
    /// The card comes out, under her chin; more or less straight.
    fn gives_card(&self, s: &mut Score, t: f32) -> f32 {
        let askew = s.dice.range(-13.0, 13.0);
        let n = s.dice.int(2, 4) as u8;
        let e = s.go(self.card, Dof::Z, t, self.secs(0.42), -0.165, Ease::Notch(n));
        s.go(self.card, Dof::RY, t + 0.1, self.secs(0.35), askew, Ease::Soft);
        for i in 0..n { s.sound(t + 0.13 * i as f32, "arm.mill.head.ticket", Spot::On(self.card, Vec3::NEG_Z * 0.08), 0.30, 1.0 + 0.08 * i as f32); }
        e
    }
    /// And it is taken; what is seen of the next is nothing.
    fn card_goes(&self, s: &mut Score, t: f32) {
        s.go(self.card, Dof::Z, t, 0.18, -0.30, Ease::In);
        self.there(s, self.card, t + 0.18, false);
        s.go(self.card, Dof::Z, t + 0.22, 0.01, 0.0, Ease::Line);
        s.go(self.card, Dof::RY, t + 0.22, 0.01, 0.0, Ease::Line);
        self.there(s, self.card, t + 0.26, true);
        s.sound(t + 0.05, "arm.mill.head.leaf", Spot::On(self.card, Vec3::ZERO), 0.3, 1.3);
    }
    fn lights(&self, s: &mut Score, t: f32, long: f32, to: f32) {
        for l in self.lamps.into_iter().flatten() { s.lamp(l, t, long, to); }
    }
}

/// The thumbs, for the scores that all machines have in common.
struct Pair { off: bool }
impl Limb for Pair {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let j = Job::default();
        let b = Box_::of(rig, &j, 1.0);
        for i in 0..2 {
            let arm = rig.arm(THUMBS[i]);
            let r = rests(i);
            let (at, a) = if life > 0.5 { (Spot::At(r.tip), r) } else if self.off { on_lid(i, &b.f, 0.0, 0.0) } else { let h = hangs(i); (Spot::At(h.tip), h) };
            if t <= 0.0 && long <= 0.0 {
                s.leaves(arm, 0.12);
                s.roll(&s.hand_at(arm, 0.0), r.roll, 0.0, Ease::Line);
                let mut h = Thumb { p: Palm { h: s.hand_at(arm, 0.0) }, i, roll: r.roll };
                b.goes(s, &mut h, at, a, 0.02, Ease::Line, [0.0; 3]);
                continue;
            }
            let late = 0.12 * long * i as f32;
            let mut h = Thumb { p: Palm { h: s.hand_at(arm, t + late) }, i, roll: r.roll };
            let q = side(i);
            b.goes(s, &mut h, at, a, long - late, if life > 0.5 { Ease::Soft } else { Ease::Oil }, [q * 0.05, 0.06, -0.05]);
        }
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let j = Job::default();
        let b = Box_::of(rig, &j, 1.0);
        let mut end = t;
        for k in 0..2 {
            if i % 4 == 1 && k == 1 { continue; }
            let arm = rig.arm(THUMBS[k]);
            let r = rests(k);
            let q = side(k);
            let mut h = Thumb { p: Palm { h: s.hand_at(arm, t + if i % 4 == 0 { 0.0 } else { 0.09 * k as f32 }) }, i: k, roll: r.roll };
            let (back, a0) = if self.off { on_lid(k, &b.f, 0.0, 0.0) } else { let h = hangs(k); (Spot::At(h.tip), h) };
            if self.off {
                // on her lids already: they press, or lift them, one after the other
                let up = [0.0, 0.026, -0.010, 0.018][i % 4];
                let (at, a) = on_lid(k, &b.f, up, 0.004);
                b.goes(s, &mut h, at, a, 0.18, Ease::Snap, [0.0; 3]);
                b.goes(s, &mut h, back, a0, 0.35, Ease::Soft, [0.0; 3]);
            } else {
                // together over nothing; one alone; both on the brass; each against the other
                let to = match i % 4 { 0 => Vec3::from(NECK) + Vec3::new(q * 0.10, 0.10, -0.33), 2 => Vec3::new(q * 0.262, TABLE + 0.004, -0.262), 3 => Vec3::new(q * 0.022, TABLE + 0.10, -0.330), _ => Vec3::new(q * 0.30, TABLE + 0.16, -0.24) };
                let a = thumb(k, to, Vec3::new(-q * 0.60, 0.35, -0.60), Vec3::new(q * 0.5, 0.6, -0.6));
                b.goes(s, &mut h, Spot::At(a.tip), a, 0.30, Ease::Snap, [q * 0.04, 0.05, 0.0]);
                h.p.waits(s, 0.08);
                b.goes(s, &mut h, back, a0, 0.40, Ease::In, [q * 0.04, 0.04, 0.0]);
                s.sound(h.p.h.t, "arm.mill.head.knuckle", back, 0.25, 0.8);
            }
            end = end.max(h.p.h.t);
        }
        end
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.arms[rig.arm(THUMBS[0])].tool, Vec3::new(0.0, -PAD, 0.0))
    }
    /// They are drawn off sideways, and wait with their nails to the cloth.
    fn aside(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, until: f32) {
        if !throat::awake(j) { return; }
        let b = Box_::of(rig, j, 1.0);
        for i in 0..2 {
            let arm = rig.arm(THUMBS[i]);
            let r = rests(i);
            let q = side(i);
            let mut h = Thumb { p: Palm { h: s.hand_at(arm, t + 0.08 + 0.1 * i as f32) }, i, roll: r.roll };
            let a = thumb(i, Vec3::new(q * 0.395, TABLE + 0.055, -0.235), Vec3::new(q * 0.10, -0.25, -0.96), Vec3::new(-q * 1.0, 0.35, 0.0));
            b.goes(s, &mut h, Spot::At(a.tip), a, 0.55, Ease::Soft, [0.0, 0.04, 0.0]);
            h.p.h.t = h.p.h.t.max(until - 0.55);
            b.goes_home(s, &mut h, 0.5);
        }
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let what = MAKE.options.get(j.option as usize).map_or("", |o| o.id);
    if throat::shared(&mut s, rig, spec, j, &Pair { off: matches!(what, "dark" | "wake") || matches!(what, "mend" | "wiped") && !throat::awake(j) }) { return s.done(); }
    let k = s.dice.range(0.88, 1.16);
    let mut b = Box_::of(rig, j, k);
    b.begins(&mut s);
    s.fight(0, 0.0, 0.1, 0.35);
    match what {
        "tell" => tell(&mut s, &mut b),
        "ninth" => ninth(&mut s, &mut b),
        "broke" => broke(&mut s, &mut b),
        "stuck" => stuck(&mut s, &mut b),
        "small" => small(&mut s, &mut b),
        _ => empty(&mut s, &mut b),
    }
    if matches!(what, "tell" | "ninth" | "small") {
        // (the wheel goes back to where it was going, by itself)
        let t = s.long - 0.46;
        s.hum_to(t, 0.44, "arm.on.mill.head.clockwork", Spot::On(b.wheel, Vec3::ZERO), [0.25, 0.05], [1.2, 0.7]);
        for i in 0..3 { s.sound(t + 0.08 + 0.12 * i as f32, "arm.mill.head.tick", Spot::On(b.wheel, Vec3::new(0.0, OUT, 0.0)), 0.22, 1.2 - 0.12 * i as f32); }
    }
    s.sees(0, s.long - 0.1, None);
    s.done()
}

/// A coin, two thumbs, the wheel, the needle, a plate on her forehead; she says what is on it; a card. Every plate has a way of its own.
fn tell(s: &mut Score, b: &mut Box_) {
    let plate = (b.j.much.round() as i32).clamp(1, 8) as usize - 1;
    let gullet = Spot::On(b.gullet, Vec3::Y * 0.12);
    s.sees(0, 0.0, Some(gullet));
    let down = b.swallows(s, 0.02);
    // ---- the thumbs come up: the one, and the other; or both
    let first = s.dice.below(2);
    let apart = s.dice.range(0.0, 0.30);
    let act = b.m.act(s, down * 0.5, 0.52 * b.k);
    let mut hands = [b.thumb(s, 0, 0.0), b.thumb(s, 1, 0.0)];
    let mut shut = 0.0f32;
    s.sees(0, act.t + act.long * 0.4, Some(b.user(J::Face)));
    for o in 0..2 {
        let i = if o == 0 { first } else { 1 - first };
        let h = &mut hands[i];
        h.p.h.t = act.t + apart * o as f32;
        if let Some([a, e]) = act.halts {
            // it does not want to. Half way it stops; and is taken the rest of the way
            let (at, lid) = on_lid(i, &b.f, 0.02, 0.16);
            b.goes(s, h, at, lid, (a - act.t).max(0.2), Ease::Oil, [0.0, 0.0, -0.05]);
            h.p.h.t = e;
        }
        shut = shut.max(b.shuts_eye(s, h, b.secs(0.46)));
        if b.m.tremor > 0.0 { s.shake(&h.p.h, 5.0, b.m.tremor * 0.35, 9.0); }
    }
    act.house(s, &b.q, Pair { off: false }.at(b.rig));
    // ---- the wheel
    let run = (shut - b.secs(0.25)).max(down + 0.05);
    let helped = b.m.kind() && plate != 7;
    let mut stands = if plate == 7 {
        // it was not your fault: it does not run at all. It has been on its way there, and is there when one looks
        s.over_from(b.wheel, 0.05, 1.10);
        b.turned = -40.0 * 7.0;
        s.set(b.wheel, Dof::RZ, b.turned);
        for (i, l) in b.lamps.into_iter().enumerate() { if let Some(l) = l { s.lamp_from(l, 0.05, 1.0); s.lamp(l, 0.0, 0.01, if i == 7 { 1.7 } else { 0.20 }); } }
        s.sound(1.15, "arm.mill.head.tick", Spot::On(b.wheel, Vec3::new(0.0, OUT, 0.0)), 0.4, 0.9);
        run.max(1.3) + b.secs(0.35)
    } else {
        let rounds = s.dice.int(2, 3) * if s.dice.chance(0.5) { 1 } else { -1 };
        let past = if plate == 0 { 2.0 } else if s.dice.chance(0.2) { 1.0 } else { 0.0 };
        let long = b.secs(s.dice.range(1.35, 1.80));
        let to = if helped { (plate + 7) % 8 } else { plate };
        b.wheels(s, run, long, to, if helped { rounds.abs() } else { rounds }, if helped { 0.0 } else { past })
    };
    if helped {
        // it would have been another. Somebody helps it on by one, and nobody has seen it
        let h = &mut hands[first];
        let q = side(first);
        h.p.h.t = stands - 0.25;
        let r = Vec3::from(AXLE) + Vec3::new(q * 0.350, 0.030, -0.030);
        let a = thumb(first, r, Vec3::new(-q * 0.1, 0.75, 0.65), Vec3::new(q * 1.0, 0.0, -0.3));
        b.goes(s, h, Spot::At(a.tip), a, b.secs(0.38), Ease::Stalk, [q * 0.09, 0.0, -0.05]);
        let t = h.p.h.t;
        let to = Vec3::from(AXLE) + Vec3::new(q * 0.310, 0.030 + q * 0.0 - 0.16, -0.030);
        let a = thumb(first, to, Vec3::new(-q * 0.1, 0.75, 0.65), Vec3::new(q * 1.0, 0.0, -0.3));
        let dir = if plate == 0 { 1 } else { -1 };
        let e = s.go(b.wheel, Dof::RZ, t, 0.22, { b.turned = if dir < 0 { b.turned - 40.0 } else { b.turned - 80.0 }; b.turned }, Ease::Soft);
        b.goes(s, h, Spot::At(a.tip), a, 0.22, Ease::Soft, [0.0; 3]);
        s.sound(e, "arm.mill.head.tick", Spot::On(b.wheel, Vec3::new(0.0, OUT, 0.0)), 0.35, 1.0);
        for (i, l) in b.lamps.into_iter().enumerate() { if let Some(l) = l { s.lamp(l, e, 0.12, if i == plate { 1.7 } else { 0.20 }); } }
        b.shuts_eye(s, h, b.secs(0.40));
        s.smile(0, e, 0.4, Some(0.35));
        stands = e + 0.05;
    }
    // ---- whoever has gone quiet leaves the plate where it is: there is a card, and no voice
    if b.m.is(Mood::Quiet) {
        let said = stands + b.secs(0.5);
        let e = b.gives_card(s, said - 0.2);
        s.deed(said, Deed::Serve(0));
        for h in &mut hands { h.p.h.t = e + 0.1; b.frees_eye(s, h, b.secs(0.6)); }
        b.card_goes(s, e + b.secs(0.5));
        s.end(hands[0].p.h.t.max(e + 1.0) + 0.5);
        return;
    }
    // ---- the needle takes it down
    let mut n = s.hand_at(b.needle, (stands - 0.22).max(0.1));
    s.leaves(b.needle, 0.3);
    b.hooks(s, &mut n, plate);
    let near = b.brow() + Vec3::new(0.0, 0.035, -0.065);
    let mut other = None;
    if plate == 6 {
        // two come down together; one of them is pushed back
        let o = 5usize;
        other = Some(o);
        let t = n.t;
        b.plate_to(s, o, t, 0.12, b.top() + Vec3::new(0.055, -0.020, -0.075), 0.0, Ease::Snap);
        b.plate_to(s, o, t + 0.20, b.secs(0.40), Vec3::new(0.20, 1.90, 0.02), -8.0, Ease::Soft);
        let back = t + b.secs(0.85);
        s.sound(back, "arm.mill.head.plate", Spot::On(b.plates[o], Vec3::ZERO), 0.45, 1.3);
        b.back_on(s, o, back, b.secs(0.34));
    }
    let _ = other;
    match plate {
        2 => {
            // you will lose something: it lets it fall, and has to go down after it
            b.over_her(s, &mut n, plate, near + Vec3::new(0.03, 0.05, -0.02));
            let t = n.t;
            s.to(&mut n, Spot::At(near + Vec3::new(0.03, 0.17, -0.03)), 0.08, Ease::Out);
            let floor = Vec3::new(s.dice.range(-0.05, 0.05), TABLE + 0.010, -0.315);
            let fall = (2.0 * (near.y - floor.y).max(0.05) / 9.81).sqrt();
            let e = b.plate_to(s, plate, t, fall, floor, -84.0, Ease::Drop);
            s.sound(e, "arm.mill.head.plate", Spot::At(floor), 0.85, 1.0);
            s.cue(e, What::Jolt(0.03));
            let e = b.plate_to(s, plate, e, 0.09, floor + Vec3::new(0.012, 0.022, -0.008), -70.0, Ease::Out);
            let e = b.plate_to(s, plate, e, 0.08, floor + Vec3::new(0.018, 0.0, -0.010), -87.0, Ease::Drop);
            s.sound(e, "arm.mill.head.plate", Spot::At(floor), 0.45, 1.3);
            let w = b.secs(s.dice.range(0.20, 0.5));
            s.wait(&mut n, w);
            s.point(&n, Way::dir([0.0, -0.95, 0.30]), 0.3);
            s.to(&mut n, b.holds(plate).off([0.0, 0.0, -0.05]), b.secs(0.34), Ease::Stalk);
            s.to(&mut n, b.holds(plate), 0.09, Ease::Hit);
            s.wait(&mut n, 0.06);
            let e = b.plate_to(s, plate, n.t, b.secs(0.34), near, 0.0, Ease::Soft);
            n.t = e;
        }
        3 => {
            // a door. It knocks first
            let table = Vec3::new(0.0, TABLE + 0.086, -0.345);
            b.over_her(s, &mut n, plate, table + Vec3::Y * 0.09);
            let mut t = n.t;
            for i in 0..3 {
                t = b.plate_to(s, plate, t, 0.09, table, 0.0, Ease::Hit);
                s.sound(t, "arm.mill.head.knuckle", Spot::At(table), 0.75, 0.75 + 0.03 * i as f32);
                s.cue(t, What::Jolt(0.02));
                t = b.plate_to(s, plate, t, 0.10, table + Vec3::Y * 0.05, 0.0, Ease::Out);
                t += s.dice.range(0.06, 0.18);
            }
            n.t = b.plate_to(s, plate, t, b.secs(0.26), near, 0.0, Ease::Soft);
        }
        _ => { b.over_her(s, &mut n, plate, near); }
    }
    let mut on = b.lays(s, &mut n, plate);
    if plate == 1 {
        // somebody has not forgotten: it is taken off, turned round, looked at from behind, and laid on again
        let t = b.plate_to(s, plate, on + b.secs(0.30), 0.12, near + Vec3::new(0.0, 0.01, -0.03), 0.0, Ease::Out);
        let t = s.go(b.plates[1], Dof::RY, t, b.secs(0.34), 180.0, Ease::Soft);
        let t = s.go(b.plates[1], Dof::RY, t + b.secs(0.14), b.secs(0.30), 360.0, Ease::Soft);
        n.t = t;
        on = b.lays(s, &mut n, plate);
    }
    if plate == 4 { b.lights(s, on, 0.5, 2.0); s.go(b.q.seat, Dof::RX, on + 0.2, 0.5, 5.0, Ease::Soft); }
    // ---- and she says it
    let said = on + b.secs(s.dice.range(0.35, 0.75));
    if plate == 5 {
        // where I am. No. One thumb slips, and she looks at you while she says it
        let i = 1 - first;
        let h = &mut hands[i];
        h.p.h.t = said - 0.12;
        let (at, a) = on_lid(i, &b.f, -0.062, 0.006);
        b.goes(s, h, at, a, 0.24, Ease::In, [side(i) * 0.01, 0.0, 0.0]);
        let eye = 1 - i;
        s.lid(0, eye, said - 0.06, 0.18, Some(1.05));
        s.sees(0, said - 0.1, Some(b.user(J::Face)));
        s.eyes(0, said - 0.1, Some(b.user(J::Face)));
        s.eyes(0, said + 2.0, None);
        h.p.waits(s, b.secs(0.95));
        b.shuts_eye(s, h, b.secs(0.30));
    }
    s.deed(said, Deed::Serve(0));
    if throat::awake(b.j) { s.say(said, Voice::Head, "tell"); }
    // ---- the card, and everything back
    let c = b.gives_card(s, said + b.secs(s.dice.clone().range(0.15, 0.35)));
    n.t = n.t.max(said + b.secs(0.75));
    let back = b.takes_back(s, &mut n, plate);
    let mut end = back;
    for o in 0..2 {
        let i = if o == 0 { 1 - first } else { first };
        let h = &mut hands[i];
        h.p.h.t = h.p.h.t.max(c + 0.05 + 0.14 * o as f32);
        b.frees_eye(s, h, b.secs(0.62));
        end = end.max(h.p.h.t);
    }
    if helped { s.smile(0, c + 0.5, 0.5, Some(0.0)); s.smile(0, c + 1.05, 0.02, None); }
    b.card_goes(s, c + b.secs(0.85));
    s.sees(0, c + 0.35, Some(b.user(J::Face)));
    b.lights(s, back, 0.4, 0.45);
    s.end(end.max(back + 0.45) + 0.46);
}

/// The ninth. It sticks, and shudders, and goes back, as it always does; and then it goes on by itself. The lights go out, but for one. And the thumbs open her eyes.
fn ninth(s: &mut Score, b: &mut Box_) {
    // (there is so much of it that nobody may be as slow as they would like)
    b.k *= if b.m.is(Mood::Quiet) { 0.62 } else { 0.85 };
    s.sees(0, 0.0, Some(Spot::On(b.gullet, Vec3::Y * 0.12)));
    let down = b.swallows(s, 0.02);
    let mut hands = [b.thumb(s, 0, 0.0), b.thumb(s, 1, 0.0)];
    let mut shut = 0.0f32;
    for (o, h) in hands.iter_mut().enumerate() { h.p.h.t = down * 0.5 + 0.12 * o as f32; shut = shut.max(b.shuts_eye(s, h, b.secs(0.48))); }
    let t = b.wheels(s, (shut - 0.2).max(down), b.secs(1.35), 7, -2, 0.0);
    b.lights(s, t, 0.2, 0.45);
    // ---- half way to the ninth: once, twice, three times
    let mut t = t + b.secs(0.25);
    let base = b.turned;
    let w = b.wheel;
    for i in 0..s.dice.int(1, 3) {
        let far = -40.0 * s.dice.range(0.34, 0.48);
        let e = s.go(w, Dof::RZ, t, b.secs(0.34), base + far, Ease::Oil);
        s.sound(e, "arm.mill.groan", Spot::On(w, Vec3::ZERO), 0.45 + 0.1 * i as f32, 1.2 - 0.1 * i as f32);
        let mut u = e;
        for k in 0..s.dice.int(4, 7) { u = s.go(w, Dof::RZ, u, 0.055, base + far + if k & 1 == 0 { 2.6 } else { -1.6 }, Ease::Soft); }
        for l in b.lamps.into_iter().flatten() { let v = s.dice.range(0.05, 0.5); s.lamp(l, e, 0.05, v); s.lamp(l, u, 0.05, 0.45); }
        s.go(b.plates[8], Dof::RX, e, 0.05, 5.0, Ease::Hit);
        s.go(b.plates[8], Dof::RX, u, 0.10, 0.0, Ease::Soft);
        // it goes back
        t = s.go(w, Dof::RZ, u + 0.05, b.secs(0.24), base + if i == 0 { 12.0 } else { 26.0 }, Ease::Soft);
        t = s.go(w, Dof::RZ, t, 0.12, base, Ease::Hit);
        s.sound(t, "arm.mill.head.tick", Spot::On(w, Vec3::new(0.0, OUT, 0.0)), 0.4, 0.8);
        t += b.secs(s.dice.range(0.10, 0.45));
    }
    // ---- nobody has touched it. It goes on
    let still = b.secs(s.dice.range(0.35, 0.8));
    t += still;
    let stays = s.dice.below(8);
    let long = b.secs(1.25);
    let e = s.go(w, Dof::RZ, t, long, base - 40.0, Ease::Oil);
    b.turned = base - 40.0;
    s.hum_to(t, long, "arm.on.mill.head.clockwork", Spot::On(w, Vec3::ZERO), [0.15, 0.45], [0.5, 0.4]);
    let mut order = [0usize, 1, 2, 3, 4, 5, 6, 7];
    s.dice.shuffle(&mut order);
    for (o, i) in order.into_iter().enumerate() { if let Some(l) = b.lamps[i] { let u = t + long * (0.15 + 0.10 * o as f32); if i == stays { s.lamp(l, u, 0.4, 0.8); } else { s.lamp(l, u, 0.06, 0.0); s.sound(u, "arm.mill.head.tick", Spot::On(b.plates[i], Vec3::ZERO), 0.2, 0.6); } } }
    s.sound(e, "arm.mill.head.plate", Spot::On(w, Vec3::new(0.0, OUT, 0.0)), 0.7, 0.55);
    s.cue(e, What::Dread(0.25));
    for h in &mut hands { s.shake(&s.hand_at(h.p.h.arm, t), long + 1.0, 0.0035, 10.0); }
    // ---- the needle does not want to, either
    let mut n = s.hand_at(b.needle, e + 0.05);
    s.leaves(b.needle, 0.3);
    s.point(&n, Way::dir([0.0, -0.45, 0.90]), 0.4);
    s.to(&mut n, b.holds(8).off([0.0, 0.09, -0.07]), b.secs(0.40), Ease::Stalk);
    let hold = b.secs(s.dice.range(0.2, 0.6));
    s.shake(&n, hold, 0.004, 9.0);
    s.wait(&mut n, hold);
    b.hooks(s, &mut n, 8);
    b.over_her(s, &mut n, 8, b.brow() + Vec3::new(0.0, 0.035, -0.065));
    let on = b.lays(s, &mut n, 8);
    s.cue(on, What::Dread(0.2));
    // ---- the thumbs do not press. They push up
    let lift = on + b.secs(0.30);
    for h in &mut hands {
        h.p.h.t = lift;
        let (at, a) = on_lid(h.i, &b.f, 0.066, 0.004);
        b.goes(s, h, at, a, b.secs(0.42), Ease::Oil, [0.0; 3]);
        let eye = 1 - h.i;
        s.lid(0, eye, lift + 0.03, b.secs(0.38), Some(1.2));
    }
    s.power(0, lift, 0.02, Some(1.0));
    s.power(0, lift + 0.1, 0.4, Some(1.7));
    s.eyes(0, lift, Some(b.user(J::Face)));
    s.sees(0, lift, Some(b.user(J::Face)));
    let said = lift + b.secs(0.42) + b.secs(s.dice.range(0.25, 0.7));
    s.deed(said, Deed::Serve(0));
    if throat::awake(b.j) { s.say(said, Voice::Head, "ninth"); }
    // ---- and then nobody says anything
    let hold = said + b.secs(s.dice.range(1.2, 2.2));
    n.t = hold;
    let back = b.takes_back(s, &mut n, 8);
    s.power(0, hold, 0.5, Some(1.0));
    s.power(0, hold + 0.55, 0.02, None);
    s.eyes(0, hold + 0.3, None);
    let mut end = back;
    for (o, h) in hands.iter_mut().enumerate() { h.p.h.t = hold + 0.15 + 0.2 * o as f32; b.frees_eye(s, h, b.secs(0.8)); end = end.max(h.p.h.t); }
    // the wheel is let go of, and is glad to be anywhere else
    let e = s.go(w, Dof::RZ, back + 0.05, 0.45, b.turned + 40.0, Ease::Snap);
    s.sound(e, "arm.mill.head.tick", Spot::On(w, Vec3::new(0.0, OUT, 0.0)), 0.4, 1.0);
    b.lights(s, back + 0.2, 0.8, 0.45);
    s.end(end.max(e) + 0.5);
}

/// No coin. She looks at the slot, and at you; and a thumb pushes the empty gullet an inch nearer.
fn broke(s: &mut Score, b: &mut Box_) {
    let slot = Spot::On(b.gullet, Vec3::Y * 0.13);
    let looks_first = s.dice.chance(0.6);
    s.sees(0, 0.0, Some(if looks_first { slot } else { b.user(J::Face) }));
    let t = b.secs(0.45);
    s.sees(0, t, Some(if looks_first { b.user(J::Face) } else { slot }));
    let mut h = b.thumb(s, 1, 0.0);
    let act = b.m.act(s, if s.dice.clone().chance(0.4) { 0.05 } else { b.secs(0.35) }, 0.42 * b.k);
    h.p.h.t = act.t;
    // it stands behind it
    let behind = Vec3::new(-0.285, TABLE + 0.034, -0.166);
    let a = thumb(1, behind, Vec3::new(0.15, -0.72, -0.66), Vec3::new(0.0, 0.66, 0.74));
    b.goes(s, &mut h, Spot::At(a.tip), a, act.long, if act.halts.is_some() { act.ease } else { b.e(Ease::Stalk) }, [-0.02, 0.07, 0.05]);
    act.house(s, &b.q, Spot::On(b.gullet, Vec3::Y * 0.1));
    let push = b.secs(0.30);
    let t = h.p.h.t;
    let far = s.dice.range(0.026, 0.042) * b.m.far;
    let e = s.go(b.gullet, Dof::Z, t, push, -far, if b.m.is(Mood::Cross) { Ease::Hit } else { Ease::Soft });
    b.goes(s, &mut h, Spot::At(a.tip + Vec3::NEG_Z * far), a, push, if b.m.is(Mood::Cross) { Ease::Hit } else { Ease::Soft }, [0.0; 3]);
    s.sound(t, "arm.mill.head.leaf", Spot::On(b.gullet, Vec3::ZERO), 0.35, 0.6);
    s.deed(e, Deed::Serve(0));
    if throat::awake(b.j) { s.say(e, Voice::Head, "broke"); }
    s.sees(0, e, Some(b.user(J::Face)));
    s.go(b.q.seat, Dof::RZ, e, 0.35, s.dice.clone().range(-6.0, 6.0), Ease::Soft);
    s.go(b.q.seat, Dof::RZ, e + 0.9, 0.4, 0.0, Ease::Soft);
    let wait = b.secs(s.dice.range(0.15, 0.7));
    h.p.waits(s, wait);
    // a tap against it: it is quite empty
    for _ in 0..s.dice.int(0, 2) {
        b.goes(s, &mut h, Spot::At(a.tip + Vec3::new(0.0, 0.02, 0.025 - far)), a, 0.10, Ease::Out, [0.0; 3]);
        b.goes(s, &mut h, Spot::At(a.tip + Vec3::NEG_Z * far), a, 0.06, Ease::Hit, [0.0; 3]);
        s.sound(h.p.h.t, "arm.mill.head.pane", Spot::On(b.gullet, Vec3::Y * 0.05), 0.4, 1.4);
    }
    let t = h.p.h.t;
    b.goes_home(s, &mut h, b.secs(0.5));
    if s.dice.chance(0.4) && !b.m.omits() { b.taps(s, &mut h, 2); }
    // (it is pushed back when they have gone)
    s.go(b.gullet, Dof::Z, t + 0.3, 0.6, 0.0, Ease::Soft);
    s.end(h.p.h.t.max(t + 0.95) + 0.1);
}

/// The coin sticks half way down. A thumb is sent after it.
fn stuck(s: &mut Score, b: &mut Box_) {
    let c = b.coins[0];
    let up = |y: f32| y - 0.022;
    s.go(c, Dof::Y, 0.02, 0.001, up(0.215), Ease::Line);
    b.there(s, c, 0.021, true);
    let e = s.go(c, Dof::Y, 0.03, 0.12, up(0.150), Ease::In);
    s.go(c, Dof::RX, 0.03, 0.17, 64.0, Ease::Line);
    let e = s.go(c, Dof::Y, e, 0.06, up(0.098), Ease::Hit);
    s.sound(e, "arm.mill.head.coin", Spot::On(b.gullet, Vec3::Y * 0.1), 0.5, 0.8);
    s.sees(0, 0.1, Some(Spot::On(b.gullet, Vec3::Y * 0.1)));
    let mut h = b.thumb(s, 1, 0.0);
    h.p.h.t = b.secs(s.dice.range(0.35, 0.7));
    let mouth = Vec3::new(-0.290, TABLE + 0.205, -0.215);
    let a = thumb(1, mouth, Vec3::new(0.05, -0.99, -0.08), Vec3::new(-0.6, 0.0, -0.8));
    b.goes(s, &mut h, Spot::At(a.tip), a, b.secs(0.42), b.e(Ease::Stalk), [-0.03, 0.08, 0.0]);
    let tries = s.dice.int(1, 3);
    let comes_up = s.dice.chance(0.35);
    let two = s.dice.chance(0.25);
    for i in 0..tries {
        let last = i + 1 == tries;
        let deep = Aim { tip: a.tip + Vec3::NEG_Y * (0.070 + 0.012 * i as f32), ..a };
        b.goes(s, &mut h, Spot::At(deep.tip), deep, b.secs(0.16), Ease::Hit, [0.0; 3]);
        s.sound(h.p.h.t, "arm.mill.head.coin", Spot::On(b.gullet, Vec3::Y * 0.09), 0.4, 0.75);
        // it turns there, as one tries a key
        s.roll(&h.p.h, h.roll + 38.0, 0.16, Ease::Notch(2));
        h.p.waits(s, 0.18);
        s.roll(&h.p.h, h.roll, 0.12, Ease::Soft);
        s.go(b.gullet, Dof::RZ, h.p.h.t - 0.15, 0.08, 3.0, Ease::Out);
        s.go(b.gullet, Dof::RZ, h.p.h.t - 0.05, 0.15, 0.0, Ease::Soft);
        if last && !comes_up {
            let t = h.p.h.t;
            for (k, y) in [0.082f32, 0.044, 0.006].into_iter().enumerate() { s.go(c, Dof::Y, t + 0.05 * k as f32, 0.05, up(y), Ease::In); s.sound(t + 0.05 + 0.05 * k as f32, "arm.mill.head.coin", Spot::On(b.gullet, Vec3::Y * y), 0.4, 1.3 - 0.1 * k as f32); }
            b.there(s, c, t + 0.17, false);
        }
        b.goes(s, &mut h, Spot::At(a.tip), a, b.secs(0.18), Ease::Out, [0.0; 3]);
        let w = b.secs(s.dice.range(0.05, 0.3));
        h.p.waits(s, w);
    }
    let done = h.p.h.t;
    if comes_up {
        // it has it on the end of it; and there may be another with it, that somebody else has paid
        for (k, x) in b.coins.into_iter().take(if two { 2 } else { 1 }).enumerate() {
            let out = Vec3::new(-0.085 + 0.055 * k as f32, 0.0, -0.125) ;
            let t = done - 0.25 + 0.05 * k as f32;
            if k == 1 { s.go(x, Dof::Y, t, 0.001, up(0.098), Ease::Line); b.there(s, x, t + 0.002, true); }
            let e = s.go(x, Dof::Y, t + 0.01, 0.20, up(0.200), Ease::Out);
            s.go(x, Dof::X, e, 0.20, out.x + 0.18, Ease::Line);
            s.go(x, Dof::Z, e, 0.20, out.z, Ease::Line);
            let e = s.go(x, Dof::Y, e, 0.20, up(0.006), Ease::Drop);
            s.go(x, Dof::RX, e - 0.2, 0.2, 360.0, Ease::Line);
            s.sound(e, "arm.mill.head.coin", Spot::At(Vec3::new(-0.2, TABLE, -0.34)), 0.55, 1.2 + 0.1 * k as f32);
        }
    }
    s.deed(done, Deed::Serve(0));
    if throat::awake(b.j) { s.say(done + 0.1, Voice::Head, "stuck"); }
    s.sees(0, done, Some(b.user(J::Face)));
    b.goes_home(s, &mut h, b.secs(0.5));
    let end = h.p.h.t + if comes_up { b.secs(0.5) } else { 0.0 };
    for x in b.coins { if s.now(x, Dof::Size, end) > -0.5 { b.there(s, x, end, false); } }
    s.end(end + 0.2);
}

/// For a child: only what will do nobody any harm. She shuts her eyes herself, and no thumb touches her; the lights go round; a plate is shown, and a card comes.
fn small(s: &mut Score, b: &mut Box_) {
    let plate = match b.j.much.round() as i32 { 4 => 3, 5 => 4, 1 => 0, _ => *s.dice.pick(&[0usize, 3, 4]) };
    s.sees(0, 0.0, Some(Spot::On(b.gullet, Vec3::Y * 0.12)));
    let down = b.swallows(s, 0.02);
    s.sees(0, down * 0.6, Some(b.user(J::Face)));
    for e in 0..2 { s.lid(0, e, down, 0.02, Some(1.0)); s.lid(0, e, down + 0.05 + 0.04 * e as f32, 0.28, Some(0.0)); }
    s.smile(0, down, 0.3, Some(0.45));
    // the thumbs beat time on the brass
    let mut hands = [b.thumb(s, 0, down + 0.15), b.thumb(s, 1, down + 0.32)];
    for h in &mut hands { let n = s.dice.int(2, 3) as usize; b.taps(s, h, n); }
    let rounds = if s.dice.chance(0.5) { 2 } else { -2 };
    let run = down + 0.1;
    let long = b.secs(1.15);
    let stands = b.wheels(s, run, long, plate, rounds, 0.0);
    for i in 0..18 { if let Some(l) = b.lamps[i % 8] { let t = run + 0.065 * i as f32; s.lamp(l, t, 0.05, 1.6); s.lamp(l, t + 0.10, 0.20, 0.35); } }
    if let Some(l) = b.lamps[plate] { s.lamp(l, stands, 0.2, 1.8); }
    // ---- it is only shown: held up beside her, so that one can see what is on it
    let mut n = s.hand_at(b.needle, stands - 0.2);
    s.leaves(b.needle, 0.3);
    b.hooks(s, &mut n, plate);
    let show = Vec3::from(NECK) + Vec3::new(s.dice.sign() * 0.24, b.f.high + 0.10, -0.33);
    let e = b.over_her(s, &mut n, plate, show);
    s.go(b.plates[plate], Dof::RY, e, 0.18, 14.0, Ease::Soft);
    s.go(b.plates[plate], Dof::RY, e + 0.18, 0.20, -14.0, Ease::Soft);
    s.go(b.plates[plate], Dof::RY, e + 0.38, 0.18, 0.0, Ease::Soft);
    let said = e + 0.10;
    s.deed(said, Deed::Serve(0));
    if throat::awake(b.j) { s.say(said, Voice::Head, "small"); }
    for i in 0..2 { s.lid(0, i, said - 0.1, 0.25, Some(1.0)); s.lid(0, i, said + 0.2, 0.02, None); }
    let c = b.gives_card(s, said + 0.10);
    // ---- back over her, and home
    n.t = (said + b.secs(0.75)).max(e + 0.58);
    let back = b.takes_back(s, &mut n, plate);
    b.card_goes(s, c + b.secs(0.5));
    s.smile(0, c + 0.6, 0.4, Some(0.0));
    s.smile(0, c + 1.05, 0.02, None);
    b.lights(s, back, 0.3, 0.45);
    s.end(back.max(c + 1.0) + 0.5);
}

/// Nobody. The thumbs come up, and close over nothing.
fn empty(s: &mut Score, b: &mut Box_) {
    let first = s.dice.below(2);
    let mut end = 0.0f32;
    for o in 0..2 {
        let i = if o == 0 { first } else { 1 - first };
        let q = side(i);
        let arm = b.rig.arm(THUMBS[i]);
        s.leaves(arm, 0.3);
        let r = rests(i);
        let l = hangs(i);
        s.roll(&s.hand_at(arm, 0.0), near(l.roll, r.roll), 0.0, Ease::Line);
        let mut h = Thumb { p: Palm { h: s.hand_at(arm, 0.05 + 0.12 * o as f32) }, i, roll: near(l.roll, r.roll) };
        // where her eyes were
        let at = Vec3::from(NECK) + Vec3::new(q * 0.075, 0.235, -0.215);
        let a = thumb(i, at, Vec3::new(-q * 0.52, 0.80, 0.16), Vec3::new(q * 0.22, -0.05, -1.0));
        let e = *s.dice.pick(&[Ease::Stalk, Ease::Oil, Ease::Snap]);
        let long = b.k * s.dice.range(0.50, 0.70);
        b.goes(s, &mut h, Spot::At(a.tip), a, long, e, [q * 0.03, 0.02, -0.09]);
        b.goes(s, &mut h, Spot::At(a.tip + Vec3::new(-q * 0.045, -0.01, 0.035)), a, 0.20, Ease::Soft, [0.0; 3]);
        let w = b.k * s.dice.range(0.15, 0.40);
        h.p.waits(s, w);
        if o == 0 { s.deed(h.p.h.t - 0.1, Deed::Serve(0)); }
        b.goes(s, &mut h, Spot::At(l.tip), l, b.k * 0.62, Ease::Soft, [q * 0.06, 0.06, -0.05]);
        end = end.max(h.p.h.t);
    }
    // the wheel goes on by one, and back again
    let e = s.go(b.wheel, Dof::RZ, 0.35, 0.5, -40.0, Ease::Notch(3));
    s.go(b.wheel, Dof::RZ, e + 0.25, 0.35, 0.0, Ease::Hit);
    s.end(end + 0.35);
}

/// What comes to whoever is in it, where what is said is not a matter of what is so.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "tell", temper: Temper::Any, text: "It is only what is on the plate." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Any, text: "I don't choose it. I only feel how cold it is." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Fond, text: "That's a kind one. I could tell by the weight." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Talks, text: "I say what they press on me. It is quite like thinking." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Pleads, text: "It's true. I wish that it weren't. It is always true." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Fights, text: "You have had it. Now let go of my eyes." },
    Line { who: Voice::Head, about: "tell", temper: Temper::Numb, text: "There." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Any, text: "I am to look at you while I say it. There is nothing on it." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Any, text: "That one doesn't come. It never comes." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Fond, text: "Oh, my dear. Go home. Go home now, and shut the door." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Talks, text: "It's quite black. I always thought that there would be a word on it." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Pleads, text: "Don't make me look. Please. I can see it from in here." },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Fights, text: "That's yours. That is none of mine. Take it!" },
    Line { who: Voice::Head, about: "ninth", temper: Temper::Numb, text: "Nine." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Any, text: "It needs one first. So do I." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Any, text: "I see. It won't go round for nothing." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Fond, text: "Another day, then. It will still say the same." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Talks, text: "Some of them give me a button. It goes round for a button." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Pleads, text: "Have you nothing at all? It is so quiet when it doesn't go round." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Fights, text: "No coin, no eyes. That's how it is." },
    Line { who: Voice::Head, about: "broke", temper: Temper::Numb, text: "No." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Any, text: "It goes down askew sometimes." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Any, text: "Wait. It has it. No." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Fond, text: "Don't hit it, please. It is doing what it can." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Talks, text: "I can feel it. It's just under my chin, on its edge." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Pleads, text: "Take it out. Take it out, I can taste it." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Fights, text: "Stop knocking. That's my throat." },
    Line { who: Voice::Head, about: "stuck", temper: Temper::Numb, text: "It sticks." },
    Line { who: Voice::Head, about: "small", temper: Temper::Any, text: "That's yours. There are only good ones for you." },
    Line { who: Voice::Head, about: "small", temper: Temper::Any, text: "It's a good one. It says so on the card." },
    Line { who: Voice::Head, about: "small", temper: Temper::Fond, text: "I was so hoping that you would get that one." },
    Line { who: Voice::Head, about: "small", temper: Temper::Talks, text: "I shut them myself, for you. I can, if I am let." },
    Line { who: Voice::Head, about: "small", temper: Temper::Pleads, text: "Keep it. Keep it somewhere safe. Will you?" },
    Line { who: Voice::Head, about: "small", temper: Temper::Fights, text: "Take it. And don't let anybody tell you another." },
    Line { who: Voice::Head, about: "small", temper: Temper::Numb, text: "That's good." },
];
