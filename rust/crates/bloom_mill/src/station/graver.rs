//! The hand that signs. The front of a house as wide as one window, and in the window, her elbows on the sill, whoever gives things their names: Godmother. Under the sill hangs a sheet with the signature of whoever has
//! ordered it. Two thin arms go out from one brass shaft, and a rod joins them at the wrist: the one goes along the signature on the sheet, and the other does the same in brass, eleven times smaller. A stamp on a long lever
//! waits beside it, like a signal that has been set.
//!
//! What is written there nobody has drawn beforehand: it comes with the job, letter by letter ([`Job::word`]), and is put together out of short straight pieces as the points go along it (`graver_letters.rs`: a hand for
//! everybody; `graver_score.rs`: what happens). So the line grows while one looks, on the sheet and in the brass, and whoever lies on the cloth reads it as it comes.

use super::cradle::{self, fine};
use super::*;
use crate::arm::{Make as Manner, Size, Tool};
use crate::dice::stir;
use crate::kit::{F, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::{Join, Reach, Spot, Way};
use crate::stuff as S;

pub const MAKE: Make = Make {
    id: "graver",
    name: "the hand that signs",
    sort: Sort::Station,
    room: [4.6, 4.6, 4.8],
    options: &[
        Choice { id: "ask", name: "What are you?", about: "Until she says it. Meanwhile the name of whoever has signed is cut beside her, and she reads it as it comes.", takes: takes::BODY },
        Choice { id: "once", name: "Only the plate", about: "For what has nobody in it, and has been ordered.", takes: takes::BODY },
        Choice { id: "name", name: "She keeps hers as well", about: "Two lines on the plate: whose it is, and who it was.", takes: takes::BODY },
        Choice { id: "number", name: "Only the number", about: "Five blows.", takes: takes::BODY },
        Choice { id: "blank", name: "Nothing engraved", about: "It is screwed on smooth: then it does not know whose it is.", takes: takes::BODY },
    ],
    build,
    habit,
    score: super::graver_score::score,
    view: [1.95, 0.0, 6.0, 5.4],
};

// ------------------------------------------------------------------------------------------------ where everything is

/// The sheet: its middle, how wide and how high, and how far its upper edge leans back, in degrees.
pub const SHEET: P3 = [0.10, 2.02, 0.86];
pub const PAPER: [f32; 2] = [1.56, 0.56];
pub const LEANS: f32 = 14.0;
/// So much of it is to be seen when it is drawn up.
pub const ROLLED: f32 = 0.06;
/// The brass: where the vice has it, how wide and how high it is, and how far it lies back.
pub const PLATE: P3 = [-0.17, 1.26, -0.20];
pub const BRASS: [f32; 2] = [0.176, 0.080];
pub const LIES: f32 = 52.0;
/// The shaft both arms go out from, and how high the feet of the two are: of the one that follows, of the one that cuts.
pub const SHAFT: [f32; 2] = [-1.46, 0.22];
pub const FEET: [f32; 2] = [2.14, 1.46];
/// The foot of the stamp's lever, how long that is, and how it stands when it waits, in degrees from lying.
pub const LEVER: P3 = [-1.62, PLATE[1] + 0.115, PLATE[2]];
pub const REACHES: f32 = PLATE[0] - LEVER[0];
pub const WAITS: f32 = 76.0;
/// Where her sill is; and where she has her head when nobody asks anything of her.
pub const SILL: P3 = [0.0, 2.62, 0.66];
pub const HEAD: P3 = [0.0, 3.02, 0.50];
/// So many pieces there are for a line on the sheet, and in the brass. How long one is as it was made, and how wide.
pub const INK: usize = 88;
pub const CUT: usize = 52;
pub const PIECE: f32 = 0.10;

struct Dress { bone: Stuff, brass: Stuff, iron: Stuff, wall: Stuff, trim: Stuff, ink: Rgba, black: bool }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 { Dress { bone: S::BLACK_IRON.rust(0.05, 5.0), brass: S::STEEL.rust(0.02, 4.0), iron: S::BLACK_IRON.rust(0.05, 7.0), wall: S::SOOTED, trim: S::BLACK_IRON.rust(0.04, 5.0), ink: [176, 26, 18, 255], black: true } }
    else { Dress { bone: S::BONE.rust(0.08, 7.0), brass: S::BRASS.rust(0.04, 4.0), iron: S::BLACK_IRON.rust(0.10, 7.0).run(0.4), wall: S::FIREBRICK.lit(0.62), trim: S::ENAMEL_GREEN.rust(0.12, 6.0), ink: [30, 28, 58, 255], black: false } }
}
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
const SHEETS: Stuff = Stuff::new([0x5A5546, 0x7C7663, 0xA09983, 0xBFB8A2, 0xD6D0BC, 0xE9E4D3], Weave::Cast).run(0.0).polish(0.02).grain(0.4).edge(0.3);
const INKY: Stuff = Stuff::new([0x0A0A16, 0x101022, 0x18182F, 0x20203C, 0x2A2A4A, 0x36365C], Weave::Cast).run(0.0).polish(0.3).grain(0.0).edge(0.0);
const REDDISH: Stuff = Stuff::new([0x3A0604, 0x580C08, 0x78120C, 0x9A1A10, 0xB82418, 0xD03424], Weave::Cast).run(0.0).polish(0.3).grain(0.0).edge(0.0);

// ------------------------------------------------------------------------------------------------ what it looks like

fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    idle::build(k);
    // (first of all, for whatever rides on it)
    cradle::build(k, s);
    k.stand([0.0, 0.0, -0.10], [4.50, 0.018, 4.40], S::PLATE_DARK.rust(0.10, 8.0));
    k.stand([0.0, 0.0, -0.90], [2.36, 0.026, 1.70], cradle::felt(w.black));
    house(k, s, &w);
    sheet(k, &w);
    vice(k, &w);
    arms(k, &w);
    stamp(k, &w);
    godmother(k, s, &w);
    // ---- one lamp, on a bracket over the window: it lights her from above, the sheet, and the brass
    let l = V(0.62, 3.94, 0.22);
    k.gut(&[(V(0.62, 4.06, 1.06), 0.026), (V(0.62, 4.14, 0.62), 0.022), (l + V(0.0, 0.10, 0.02), 0.022)], 6, w.brass);
    k.part("lamp", l.into(), |k| {
        k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, -0.10], &[[0.026, 0.0], [0.050, 0.03], [0.140, 0.10], [0.150, 0.13]], 12, if w.black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
        k.lathe([0.0, 0.0, 0.0], [0.0, -1.0, -0.10], &[[0.036, 0.0], [0.050, 0.026], [0.034, 0.058], [0.0, 0.068]], 8, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.lamp([-0.10, -0.12, -0.14], if w.black { [0.66, 0.84, 1.0] } else { [1.0, 0.80, 0.50] }, 5.2);
    });
}
/// A front with one window in it, as wide as a bed is long, and a roof of ribs; behind the panes somebody has papered a room that is no deeper than a cupboard.
fn house(k: &mut Bench, s: &Spec, w: &Dress) {
    let (hw, z) = (1.16, 1.10);
    let (a, b, c) = (0.60, SILL[1] + 0.02, 3.74);
    k.cube([0.0, b * 0.5, z + 0.09], [hw * 2.0, b, 0.18], w.wall);
    for x in [-1.0f32, 1.0] { k.cube([x * (hw + a) * 0.5, (b + 4.10) * 0.5, z + 0.09], [hw - a, 4.10 - b, 0.18], w.wall); }
    k.cube([0.0, (c + 4.10) * 0.5, z + 0.09], [a * 2.0 + 0.01, 4.10 - c, 0.18], w.wall);
    k.block([0.0, 0.0, z + 0.3], [hw * 2.0, 4.0, 0.9]);
    // (the room behind it: a lamp has been burning there for years)
    let paper = if w.black { S::ENAMEL_RED.lit(0.42) } else { S::ENAMEL.dyed(0xC08A4C, 0.62) };
    k.cube([0.0, (b + c) * 0.5, z + 0.74], [a * 2.0 + 0.30, c - b + 0.2, 0.03], paper).draw(F::Front, |t, _| { let q: Rgba = if s.house == 1 { [60, 12, 12, 255] } else { [140, 92, 46, 255] }; for y in 0..t.h { for x in 0..t.w { if (x + (y / 4) % 2 * 3) % 6 == 0 && y % 4 < 2 { t.put(x, y, q); } } } });
    for x in [-1.0f32, 1.0] { k.cube([x * (a + 0.13), (b + c) * 0.5, z + 0.46], [0.03, c - b + 0.2, 0.58], paper.lit(0.7)); }
    k.cube([0.0, c + 0.09, z + 0.46], [a * 2.0 + 0.30, 0.03, 0.58], paper.lit(0.6));
    k.cube([0.0, b - 0.02, z + 0.46], [a * 2.0 + 0.30, 0.03, 0.58], w.iron);
    k.cube([0.34, 3.34, z + 0.71], [0.24, 0.30, 0.02], w.brass).inlay(F::Front, 0.03, S::HIDE.lit(0.6));
    k.part("glow.room", [-0.34, 3.40, z + 0.60], |k| { k.lathe([0.0, 0.43, 0.0], [0.0, -1.0, 0.0], &[[0.006, 0.0], [0.006, 0.37], [0.060, 0.40], [0.080, 0.47]], 9, w.brass); k.lathe([0.0, -0.02, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.036, 0.03], [0.0, 0.055]], 7, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER }); });
    // ---- the frame, two casements that stand open, and the sill
    for x in [-1.0f32, 1.0] {
        k.cube([x * (a + 0.02), (b + c) * 0.5, z - 0.02], [0.07, c - b + 0.08, 0.10], w.trim);
        k.turned([x * (a + 0.05), (b + c) * 0.5, z - 0.05], [0.0, x * 62.0, 0.0], |k| {
            let wide = 0.52;
            for (p, q) in [([x * wide * 0.5, (c - b) * 0.5 - 0.03, 0.0], [wide, 0.05, 0.035]), ([x * wide * 0.5, -(c - b) * 0.5 + 0.03, 0.0], [wide, 0.05, 0.035]), ([x * wide * 0.5, 0.0, 0.0], [wide, 0.030, 0.030]), ([x * 0.025, 0.0, 0.0], [0.05, c - b, 0.035]), ([x * (wide - 0.025), 0.0, 0.0], [0.05, c - b, 0.035])] { k.cube(p, q, w.trim); }
            k.cube([x * wide * 0.5, 0.0, 0.004], [wide - 0.06, c - b - 0.06, 0.006], S::GLASS);
        });
    }
    k.cube([0.0, c + 0.02, z - 0.03], [a * 2.0 + 0.18, 0.08, 0.13], w.trim);
    k.cube([SILL[0], SILL[1] - 0.030, (SILL[2] - 0.14 + z) * 0.5], [a * 2.0 + 0.34, 0.060, z - SILL[2] + 0.14], w.trim).band(F::Front, 0.0, 0.012, w.brass);
    for x in [-0.56f32, 0.56] { k.gut(&[(V(x, SILL[1] - 0.05, SILL[2] - 0.02), 0.026), (V(x, SILL[1] - 0.20, SILL[2] + 0.14), 0.034), (V(x, SILL[1] - 0.44, z + 0.01), 0.030)], 6, w.bone); }
    // ---- four bones for corners, ribs for rafters, and a ridge
    for x in [-1.0f32, 1.0] {
        k.gut(&[(V(x * hw, 0.0, z - 0.02), 0.110), (V(x * hw, 0.14, z - 0.02), 0.070), (V(x * (hw + 0.03), 1.90, z - 0.03), 0.056), (V(x * hw, 4.02, z - 0.02), 0.080), (V(x * hw, 4.14, z - 0.02), 0.050)], 8, w.bone);
        k.lathe([x * hw, 0.0, z - 0.02], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.17, 0.04], [0.11, 0.07]], 9, w.iron);
    }
    for i in 0..6 { let q = z - 0.06 + 0.20 * i as f32; for x in [-1.0f32, 1.0] { k.gut(&[(V(0.0, 4.46, q), 0.044), (V(x * 0.62, 4.32, q), 0.034), (V(x * (hw + 0.22), 3.96, q - 0.02), 0.014)], 6, w.bone); } }
    k.tube([0.0, 4.46, z - 0.14], [0.0, 4.46, z + 1.02], 0.040, 7, w.iron);
    k.cube([0.0, 4.02, z + 0.52], [hw * 2.0, 0.04, 1.02], w.iron);
    // ---- on nails, on the wall: plates that are still smooth
    for i in 0..5 { let (x, y) = (0.98, 1.70 - 0.24 * i as f32); k.tube([x, y + 0.05, z - 0.03], [x, y + 0.05, z + 0.02], 0.006, 5, S::STEEL); k.cube_r([x, y, z - 0.016], [BRASS[0], BRASS[1], 0.006], [0.0, 0.0, 3.0 * stir(i as f32 * 2.1, 7)], w.brass.lit(1.1)); }
}
/// The sheet with the signature: it comes down out of a slot in the sill, and goes back into it.
fn sheet(k: &mut Bench, w: &Dress) {
    let c = SHEET;
    k.turned(c, [LEANS, 0.0, 0.0], |k| {
        k.cube([c[0], c[1], c[2] + 0.022], [PAPER[0] + 0.12, PAPER[1] + 0.10, 0.030], S::HIDE.weave(Weave::Brushed).lit(0.75)).band(F::Sides, 0.0, 0.05, w.brass);
        for x in [-0.42f32, 0.42] { k.beam([c[0] + x, c[1] + 0.1, c[2] + 0.03], [c[0] + x, c[1] + 0.02, c[2] + 0.24], 0.05, 0.05, w.iron); }
        k.cube([c[0], c[1] - PAPER[1] * 0.5 - 0.045, c[2] - 0.012], [PAPER[0] + 0.12, 0.030, 0.060], w.brass);
    });
    // (it hangs from its upper edge, and is rolled up from below)
    let top = V(c[0], c[1], c[2]) + glam::Quat::from_rotation_x(LEANS.to_radians()) * V(0.0, PAPER[1] * 0.5, 0.0);
    let b = k.part_r("paper", top.into(), [LEANS, 0.0, 0.0], |k| {
        k.cube([0.0, -PAPER[1] * 0.5, 0.0], [PAPER[0], PAPER[1], 0.004], if w.black { S::BLACK_IRON.rust(0.0, 3.0).run(0.0).lit(0.8) } else { SHEETS }).draw(F::Front, |t, d| {
            // (what it is that one signs there nobody has ever read: four lines of it, a line to sign on, and a seal)
            let g: Rgba = if w.black { [96, 98, 106, 255] } else { [140, 134, 118, 255] };
            for r in 0..3 { let mut x = 2; while x < t.w - 3 { let l = d.int(1, 4); for i in 0..l { t.put(x + i, 1 + r * 2, g); } x += l + 1; } }
            for x in 2..t.w - 9 { t.put(x, t.h - 4, g); }
            for y in -2..=2i32 { for x in -2..=2i32 { if x * x + y * y < 6 { t.put(t.w - 5 + x, t.h - 5 + y, [150, 26, 20, 255]); } } }
        });
    });
    k.on(b, |k| for i in 0..INK { k.part(&format!("ink{i}"), [0.0, 0.0, -0.0045], |k| { k.quad([V(-0.0048, 0.0, 0.0), V(-0.0048, PIECE, 0.0), V(0.0048, PIECE, 0.0), V(0.0048, 0.0, 0.0)], Some(Vec3::NEG_Z), if w.black { REDDISH } else { INKY }); }); });
}
/// The vice, on a bone of its own behind the table: it can lay the brass flat for the stamp, and tip it over to whoever is to have it.
fn vice(k: &mut Bench, w: &Dress) {
    let p = PLATE;
    k.lathe([p[0], 0.0, 0.10], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.16, 0.035], [0.07, 0.065]], 10, w.iron);
    k.gut(&[(V(p[0], 0.04, 0.10), 0.052), (V(p[0] + 0.02, 0.62, 0.10), 0.034), (V(p[0], p[1] - 0.16, 0.02), 0.036), (V(p[0], p[1] - 0.075, p[2] + 0.03), 0.046)], 8, w.bone);
    k.block([p[0], 0.0, 0.10], [0.26, 1.2, 0.26]);
    let b = k.part_r("vice", [p[0], p[1] - 0.03, p[2]], [LIES, 0.0, 0.0], |k| {
        k.lathe([-0.06, 0.0, 0.024], [1.0, 0.0, 0.0], &[[0.034, 0.0], [0.034, 0.12]], 9, w.iron);
        k.cube([0.0, 0.006, 0.020], [BRASS[0] + 0.070, 0.110, 0.026], w.iron);
        for x in [-1.0f32, 1.0] { k.cube([x * (BRASS[0] * 0.5 + 0.018), 0.006, 0.002], [0.024, 0.070, 0.022], S::STEEL); k.lathe([x * (BRASS[0] * 0.5 + 0.030), 0.006, 0.002], [x, 0.0, 0.0], &[[0.008, 0.0], [0.008, 0.030], [0.018, 0.034], [0.018, 0.046]], 7, w.brass); }
    });
    let q = k.on(b, |k| k.part("plate", [0.0, 0.006, -0.004], |k| {
        k.cube([0.0, 0.0, 0.0], [BRASS[0], BRASS[1], 0.006], S::BRASS.rust(0.0, 3.0).run(0.0).lit(1.12)).band(F::Sides, 0.0, 9.0, S::BRASS.lit(0.8));
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { k.lathe([x * (BRASS[0] * 0.5 - 0.009), y * (BRASS[1] * 0.5 - 0.009), -0.003], [0.0, 0.0, -1.0], &[[0.0040, 0.0], [0.0034, 0.0016]], 6, S::OIL); }
    }));
    k.on(q, |k| {
        for i in 0..CUT { k.part(&format!("cut{i}"), [0.0, 0.0, -0.0036], |k| { k.quad([V(-0.0010, 0.0, 0.0), V(-0.0010, PIECE * 0.2, 0.0), V(0.0010, PIECE * 0.2, 0.0), V(0.0010, 0.0, 0.0)], Some(Vec3::NEG_Z), S::OIL.lit(0.6)); }); }
        // what the stamp leaves: a ring, and a number in it that is hers from then on
        k.part("struck", [BRASS[0] * 0.5 - 0.026, -BRASS[1] * 0.5 + 0.022, -0.0036], |k| fine(k, [V(-0.017, 0.017, 0.0), V(-0.017, -0.017, 0.0), V(0.017, -0.017, 0.0), V(0.017, 0.017, 0.0)], Vec3::NEG_Z, 14, 14, S::BRASS, |t| {
            for y in 0..t.h { for x in 0..t.w { let (a, b) = (x as f32 - 6.5, y as f32 - 6.5); let r = a.hypot(b); t.put(x, y, if (5.0..6.7).contains(&r) || r < 1.6 || (r < 4.6 && (x + y) % 3 == 0) { [44, 32, 14, 255] } else { [196, 152, 70, 255] }); } }
        }));
    });
}
/// Two thin arms on one shaft; the one is all bone, the other has a point of steel; and from the wrist of the one to the wrist of the other goes a rod that can be drawn out.
fn arms(k: &mut Bench, w: &Dress) {
    let [x, z] = SHAFT;
    k.lathe([x, 0.0, z], [0.0, 1.0, 0.0], &[[0.21, 0.0], [0.21, 0.04], [0.09, 0.09]], 12, w.iron);
    k.tube([x, 0.05, z], [x, FEET[0] + 0.12, z], 0.034, 9, w.brass);
    k.lathe([x, FEET[0] + 0.12, z], [0.0, 1.0, 0.0], &[[0.034, 0.0], [0.050, 0.02], [0.040, 0.06], [0.0, 0.08]], 9, w.brass);
    k.block([x, 0.0, z], [0.30, 2.0, 0.30]);
    let mut wrists = vec![];
    for (n, y, size, out) in [("follows", FEET[0], Size { upper: 1.18, fore: 1.14, heft: 0.074 }, 0.20f32), ("cuts", FEET[1], Size { upper: 0.98, fore: 0.94, heft: 0.064 }, 0.17)] {
        // (a bracket on the shaft, and on that its foot)
        k.lathe([x, y - 0.10, z], [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.058, 0.02], [0.058, 0.08], [0.052, 0.10]], 10, w.iron);
        k.beam([x, y - 0.05, z], [x + out, y - 0.05, z], 0.05, 0.05, w.iron);
        let a = k.arm(n, [x + out, y - 0.02, z], [0.0; 3], size, if w.black { Manner::Mill } else { Manner::Bone }, Tool::Needle(if n == "cuts" { 0.13 } else { 0.17 }));
        wrists.push(k.arms[a].wrist);
    }
    let (a, b) = (wrists[0], wrists[1]);
    let barrel = k.free_bone("rod.a".into());
    k.on(barrel, |k| { k.tube([0.0, 0.03, 0.0], [0.0, 0.92, 0.0], 0.0125, 7, w.brass); k.lathe([0.0, 0.90, 0.0], [0.0, 1.0, 0.0], &[[0.0125, 0.0], [0.020, 0.006], [0.020, 0.028], [0.010, 0.034]], 8, S::STEEL); k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.024, 0.012], [0.024, 0.036], [0.012, 0.050]], 8, S::STEEL); });
    let rod = k.free_bone("rod.b".into());
    k.on(rod, |k| { k.tube([0.0, 0.02, 0.0], [0.0, 0.98, 0.0], 0.0078, 6, S::STEEL); k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.022, 0.012], [0.022, 0.034], [0.008, 0.046]], 8, S::STEEL); });
    k.joins.push(Join::Ram { barrel, rod, a: (a, V(0.0, 0.0, 0.03)), b: (b, V(0.0, 0.0, 0.03)) });
}
/// The stamp, on a lever as long as a leg, on a post of its own.
fn stamp(k: &mut Bench, w: &Dress) {
    let p = LEVER;
    k.lathe([p[0], 0.0, p[2]], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.17, 0.04], [0.07, 0.08]], 10, w.iron);
    k.gut(&[(V(p[0], 0.05, p[2]), 0.060), (V(p[0] - 0.02, 0.70, p[2]), 0.042), (V(p[0], p[1] - 0.07, p[2]), 0.062)], 8, w.bone);
    k.block([p[0], 0.0, p[2]], [0.24, 1.3, 0.24]);
    for z in [-0.045f32, 0.045] { k.cube([p[0], p[1] - 0.01, p[2] + z], [0.09, 0.17, 0.020], w.iron); }
    k.tube([p[0], p[1], p[2] - 0.075], [p[0], p[1], p[2] + 0.075], 0.017, 8, S::STEEL);
    k.part("lever", p, |k| {
        k.gut(&[(V(-0.22, 0.012, 0.0), 0.036), (V(0.0, 0.0, 0.0), 0.034), (V(REACHES * 0.5, 0.034, 0.0), 0.026), (V(REACHES - 0.05, 0.010, 0.0), 0.034)], 8, w.bone);
        // (what balances it, and what falls)
        k.lathe([-0.20, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.092, 0.012], [0.092, 0.088], [0.05, 0.10]], 10, w.iron);
        k.cube([REACHES, 0.0, 0.0], [0.115, 0.105, 0.115], w.iron).band(F::Sides, 0.0, 0.03, w.brass);
        k.lathe([REACHES, -0.050, 0.0], [0.0, -1.0, 0.0], &[[0.050, 0.0], [0.042, 0.018], [0.030, 0.040], [0.030, 0.052]], 10, S::STEEL);
        k.lathe([REACHES, 0.052, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.018, 0.02], [0.034, 0.07], [0.020, 0.10], [0.0, 0.11]], 9, S::HIDE.lit(0.9));
    });
}
/// Whoever leans in the window. Two elbows on the sill, one of them with a patch on it; her hands are laid one over the other under her chin.
fn godmother(k: &mut Bench, s: &Spec, w: &Dress) {
    for x in [-1.0f32, 1.0] {
        let elbow = V(x * 0.40, SILL[1] + 0.030, SILL[2] + 0.02);
        // (what goes back into the room: up to a shoulder that one never sees)
        k.gut(&[(elbow, 0.036), (V(x * 0.41, 2.80, 0.98), 0.044), (V(x * 0.40, 3.04, 1.38), 0.050)], 7, w.bone);
        k.lathe([elbow.x, elbow.y - 0.034, elbow.z], [0.0, 1.0, 0.0], &[[0.0, 0.0], [0.040, 0.008], [0.052, 0.034], [0.044, 0.066]], 9, w.bone);
        if x > 0.0 { k.loft(&[([elbow.x + 0.002, elbow.y + 0.004, elbow.z + 0.026], [0.110, 0.100], 2.4), ([elbow.x + 0.004, elbow.y + 0.066, elbow.z + 0.078], [0.112, 0.104], 2.4)], [0.0, 0.7, 0.6], 8, Stuff::new([0x1A1712, 0x2A251E, 0x3D362C, 0x534A3D, 0x6B6151, 0x877C69], Weave::Cast).polish(0.03).edge(0.5)); for i in 0..4 { let a = i as f32 * 1.57; k.cube([elbow.x + a.cos() * 0.052, elbow.y + 0.040, elbow.z + 0.045 + a.sin() * 0.048], [0.007, 0.022, 0.007], S::HIDE.lit(1.6)); } }
        let b = k.bone(if x < 0.0 { "fore.r" } else { "fore.l" }, elbow.into());
        k.on(b, |k| {
            // from the elbow up and in, to a hand
            let end = V(-x * 0.27, 0.150 + if x > 0.0 { 0.030 } else { 0.0 }, -0.10 + if x > 0.0 { -0.016 } else { 0.012 });
            k.gut(&[(V(0.0, 0.010, 0.0), 0.034), (end * 0.42 + V(0.0, 0.010, -0.012), 0.023), (end * 0.85, 0.021), (end, 0.028)], 7, w.bone);
            k.gut(&[(end * 0.2 + V(0.0, -0.020, 0.010), 0.006), (end * 0.55 + V(0.0, -0.018, 0.016), 0.014), (end * 0.95 + V(0.0, -0.012, 0.008), 0.005)], 5, S::SINEW);
            for i in 0..4 { let q = V(-x * 0.030, 0.008, -0.030 + 0.020 * i as f32); k.gut(&[(end + q * 0.6, 0.011), (end + q + V(-x * 0.045, 0.002, -0.004), 0.010), (end + q + V(-x * 0.092, -0.014, -0.004), 0.008)], 5, w.bone); }
        });
    }
    // ---- a cup of tea, that has gone cold, and a card that can be put up
    k.lathe([-0.62, SILL[1] + 0.002, SILL[2] - 0.02], [0.0, 1.0, 0.0], &[[0.048, 0.0], [0.050, 0.006], [0.020, 0.010], [0.026, 0.014], [0.036, 0.054], [0.032, 0.054], [0.024, 0.020]], 11, S::ENAMEL.rust(0.0, 3.0));
    k.part("card", [0.46, SILL[1] + 0.004, SILL[2] - 0.075], |k| {
        k.cube([0.0, 0.085, 0.0], [0.30, 0.17, 0.006], if w.black { S::BLACK_IRON.rust(0.0, 3.0).lit(1.2) } else { SHEETS });
        fine(k, [V(-0.146, 0.166, -0.0035), V(-0.146, 0.004, -0.0035), V(0.146, 0.004, -0.0035), V(0.146, 0.166, -0.0035)], Vec3::NEG_Z, 46, 26, SHEETS, |t| {
            let (p, i): (Rgba, Rgba) = if s.house == 1 { ([22, 23, 28, 255], [190, 32, 24, 255]) } else { ([226, 220, 204, 255], w.ink) };
            for y in 0..t.h { for x in 0..t.w { t.put(x, y, p); } }
            t.write(8, 5, "WHAT ARE", 1, i);
            t.write(15, 14, "YOU?", 1, i);
        });
    });
    // ---- the neck, out of the room behind her, and whoever she is
    let n = k.arm("neck", [0.0, 2.80, 1.52], [-62.0, 0.0, 0.0], Size { upper: 0.84, fore: 0.84, heft: 0.140 }, Manner::Spine, Tool::Bare(0.10));
    k.shortest.push(n);
    let tool = k.arms[n].tool;
    let bone = w.bone;
    k.on(tool, |k| {
        let q = k.bone_r("collar", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
        k.on(q, |k| { k.gut(&[(V(0.0, -0.21, 0.0), 0.046), (V(0.0, -0.14, 0.0), 0.050)], 7, bone); throat::made(k, 0, [0.0; 3], s.house, true, [true, false]); });
    });
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// What she looks at when nobody asks anything of her.
pub const GAZE: P3 = [0.2, 1.4, -4.6];
/// Where the two points are when they have nothing to do: before the sheet, over the brass; and which way they point.
pub const POINTS: [P3; 2] = [[-0.86, 1.92, 0.40], [-0.42, 1.44, -0.14]];
pub const WAYS: [P3; 2] = [[0.30, -0.35, 0.88], [0.34, -0.93, 0.10]];
const REHEARSAL: f32 = cradle::beats(12.0);

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let (c, seed) = (n.clock, n.seed as u64);
    throat::alive(rig, p, n, 0);
    idle::knows(rig, p, n, [[-0.7, 2.4, -0.5], [0.7, 3.3, 0.5]]);
    cradle::habit(rig, p, n);
    let b = |x: &str| rig.bone(x);
    for i in 0..INK { p.grow[b(&format!("ink{i}")) as usize] = Vec3::splat(GONE); }
    for i in 0..CUT { p.grow[b(&format!("cut{i}")) as usize] = Vec3::splat(GONE); }
    p.grow[b("struck") as usize] = Vec3::splat(GONE);
    p.grow[b("paper") as usize] = V(1.0, ROLLED, 1.0);
    p.turn(b("lever"), Vec3::Z, WAITS + stir(c * 0.4, seed ^ 2) * 0.5);
    p.turn(b("lamp"), Vec3::X, stir(c * 0.5, seed ^ 3) * 1.4);
    let l = rig.lamps.iter().position(|l| l.bone == b("lamp")).unwrap_or(0);
    p.lamp[l] = 0.93 + 0.07 * stir(c * 2.2, seed ^ 4);
    // (in the black house nobody asks aloud; the card lies on its face until it is wanted. In the other it always does)
    p.turn(b("card"), Vec3::X, -88.0);
    // ---- her hands: one finger's breadth up and down, as with somebody who listens
    p.turn(b("fore.l"), Vec3::X, stir(c * 0.19, seed ^ 5) * 2.2);
    p.turn(b("fore.r"), Vec3::X, stir(c * 0.17, seed ^ 6) * 2.0);
    let near = since(n.clocks.near, 1.2, 2.0) * idle(n);
    let q = V(stir(c * 0.23, seed ^ 11) * 0.07, stir(c * 0.29, seed ^ 12) * 0.04, stir(c * 0.19, seed ^ 13) * 0.05);
    let you = n.eyes.unwrap_or(V(0.0, 1.6, -4.0));
    let at = Vec3::from(HEAD) + q;
    let at = at + (V(you.x.clamp(-0.5, 0.5) * 0.6, 2.86, 0.22) - at) * near;
    let (up, roll) = super::pickup::looks(at, (Vec3::from(GAZE) + q * 9.0).lerp(you, near), 0.6);
    let (s, w) = (Spot::At(at - up * 0.06), Way::Dir(up));
    p.reach[rig.arm("neck")] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    // ---- the two points: they go to and fro together, a little, as if they had thought of something
    let o = V(stir(c * 0.21, seed ^ 21) * 0.05, stir(c * 0.27, seed ^ 22) * 0.04, 0.0);
    for (i, n) in ["follows", "cuts"].into_iter().enumerate() {
        let (s, w) = (Spot::At(Vec3::from(POINTS[i]) + o * [1.0, 0.25][i]), Way::Dir(Vec3::from(WAYS[i]).normalize()));
        p.reach[rig.arm(n)] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    }
    if idle(n) > 0.0 { idle::acts(rig, sp, p, n, MAKE.id, REHEARSAL, &|s, i| super::graver_score::rehearses(s, rig, i)); }
}
#[path = "graver_says.rs"]
mod says;
pub use says::LINES;
