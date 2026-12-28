//! A wall of figures, lit from behind, in three leaves like an altar: seven rows of wheels for seven floors, and to every floor what came in, what is due, and what has gone out. Before it, on a
//! brass rail, a head on a neck as long as a man, with a cage of ribs under it and two thin hands: the Clerk, who has never been wrong. Voices come up through five windpipes, slips come down
//! through a brass one, and by the pay window stands a frame on whose wires eyes are pushed to and fro, one for each. (-7, records; runs it: a head)
//!
//! Nobody is in it, and nobody leaves by it: whoever is spoken of hangs somewhere below. A row is dark when there is nothing more to be said about that floor; that is how somebody is looked for.
//!
//! `find`: `place` is the floor on which they are (0 the street, then -7, -14, -21, -28, -40, -47), `kind` 0 they are there, 1 they are in several places, 2 it is too late, 3 there is nobody of
//! that name. `quota`: `much` how much, `kind` 1 less of it, otherwise more. `appeal`: `kind` 1 it is granted. `stop`: `place` the floor, `kind` 1 it goes on again.
//! `Now::state`, and `Job::many`: which floors stand still, a bit each, the street first: on the wall their blinds are down, and so are their levers.

use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::{mix, stir};
use crate::kit::{Cast, Id, F, P3};
use crate::paint::{Rgba, Stuff};
use crate::phrases::Hands;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::shapes::{along, curve};
use crate::stuff as S;
use glam::{Affine3A, Quat};

pub const MAKE: Make = Make {
    id: "tally",
    name: "the counting-house",
    sort: Sort::Station,
    room: [6.4, 5.2, 5.6],
    options: &[
        Choice { id: "find", name: "Find somebody", about: "A name or a lot: where, in what state, what next, and what it costs.", takes: takes::NOTHING },
        Choice { id: "close", name: "Close the books", about: "Kilos in against kilos out. What is missing is made up.", takes: takes::NOTHING },
        Choice { id: "quota", name: "What is due", about: "More to the shift, or less.", takes: takes::NOTHING },
        Choice { id: "appeal", name: "Form 9", about: "An objection, in triplicate. They are heard by wire from where they hang.", takes: takes::NOTHING },
        Choice { id: "hooter", name: "The hooter", about: "The shift is over, or it begins.", takes: takes::NOTHING },
        Choice { id: "stop", name: "Stop a floor", about: "One floor stands still.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [1.2, 12.0, 4.0, 8.6],
};

/// Seven rows, one to a floor, of three times four wheels.
const ROWS: usize = 7;
const COLS: usize = 12;
const FLOORS: [&str; ROWS] = ["0", "7", "14", "21", "28", "40", "47"];
/// A wheel: so large, so wide; and so far it is to the next, to the side and down.
const BIG: f32 = 0.165;
const WIDE: f32 = 0.355;
const STEP: [f32; 2] = [0.42, 0.40];
const TOP: f32 = 4.02;
/// Five figures to a wheel: a fifth of a turn is one more. All of them have a nought, and it looks out when nothing has been turned.
const FIFTH: f32 = 72.0;
const FIGS: [[u8; 5]; 4] = [*b"01234", *b"05678", *b"09147", *b"02638"];
/// The leaves of the wall: where the middle of each is, and how far it is turned towards whoever reads.
const LEAVES: [(f32, f32, f32); 3] = [(1.78, 1.572, 24.0), (0.0, 1.95, 0.0), (-1.78, 1.572, -24.0)];
/// A blind for each row: it falls over it when there is nothing more to be said about that floor.
const BLIND: [&str; ROWS] = ["blind0", "blind1", "blind2", "blind3", "blind4", "blind5", "blind6"];
const LEVER: [&str; ROWS] = ["lever0", "lever1", "lever2", "lever3", "lever4", "lever5", "lever6"];
const LIDS: [&str; 5] = ["lid0", "lid1", "lid2", "lid3", "lid4"];
const GULPS: [&str; 5] = ["gulp0", "gulp1", "gulp2", "gulp3", "gulp4"];
const EYES: [&str; 9] = ["eye0", "eye1", "eye2", "eye3", "eye4", "eye5", "eye6", "eye7", "eye8"];
const BARS: [&str; 5] = ["type0", "type1", "type2", "type3", "type4"];
const DRAWERS: [&str; 4] = ["drawer0", "drawer1", "drawer2", "drawer3"];
const FORMS: [&str; 3] = ["form.w", "form.y", "form.p"];
/// The rail on which the Clerk goes along, and how far the neck reaches.
const RAIL: f32 = 0.82;
const NECK: f32 = 2.0;
/// Where things are on the desk.
const DESK: f32 = 0.97;
const POST: P3 = [-1.36, 1.66, 0.20];
const TYPER: P3 = [0.40, 1.20, -0.02];
const HOOK: [P3; 2] = [[-0.68, 1.37, -0.12], [-0.92, 1.37, -0.12]];
const PADS: [P3; 2] = [[-0.60, 0.99, 0.13], [-0.86, 0.99, 0.13]];
const PULL: P3 = [-1.74, 1.98, 0.40];

fn leaf(l: usize) -> Affine3A {
    let (x, z, deg) = LEAVES[l];
    Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), Vec3::new(x, 0.0, z))
}
fn row(r: usize) -> f32 { TOP - STEP[1] * r as f32 }
/// The middle of a wheel, counted from the reader's left; and which way it looks.
fn wheel_at(r: usize, c: usize) -> (Vec3, Vec3) {
    let x = leaf(c / 4);
    (x.transform_point3(Vec3::new((1.5 - (c % 4) as f32) * STEP[0], row(r), 0.0)), x.transform_vector3(Vec3::NEG_Z))
}
/// A drawer full of cards, in the foot of the outer leaves.
fn drawer_at(i: usize) -> (Vec3, f32) {
    let l = if i < 2 { 0 } else { 2 };
    (leaf(l).transform_point3(Vec3::new(if i % 2 == 0 { 0.43 } else { -0.43 }, 1.13, -0.03)), LEAVES[l].2)
}
/// A speaking tube: where it goes up, and where its mouth is.
fn pipe_at(i: usize) -> (Vec3, Vec3) {
    let x = 2.28 + 0.19 * i as f32;
    let z = [0.62, 0.50, 0.42, 0.50, 0.62][i];
    (Vec3::new(x, 2.10, z), Vec3::new(x - 0.10, if i % 2 == 0 { 1.44 } else { 1.62 }, z - 0.46))
}

/// Signs round a wheel, `size` dots to a dot, upright for whoever reads them from the front; the first of them looks out as it is made.
fn rim(k: &mut Bench, r: f32, wide: f32, sides: usize, signs: &[u8], size: i32, m: Stuff, ink: Rgba) {
    let first = 180.0 / signs.len() as f32 + 180.0 / sides as f32 - 180.0;
    k.turned([0.0; 3], [first, 0.0, 0.0], |k| {
        k.tube([-wide * 0.5, 0.0, 0.0], [wide * 0.5, 0.0, 0.0], r, sides, m).draw(F::Skin, |t, _| {
            let one = t.w / signs.len() as i32;
            for (f, c) in signs.iter().enumerate() {
                let mut q = crate::paint::Tile::blank(3, 5, t.stuff);
                q.write(0, 0, &(*c as char).to_string(), 1, ink);
                for y in 0..5 * size { for x in 0..3 * size {
                    let p = q.get(x / size, y / size);
                    if p[3] > 0 { t.put(f as i32 * one + (one - 5 * size) / 2 + y, (t.h - 3 * size + 1) / 2 + x, p); }
                } }
                for v in 0..t.h { t.lift(f as i32 * one, v, -1.8); }
            }
        });
    });
}
/// Rings upon rings, from here to there: what a voice comes up through.
fn windpipe(k: &mut Bench, path: &[Vec3], r: f32, step: f32, m: Stuff) {
    let pts = curve(path, 5);
    let long: f32 = pts.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let n = (long / step).round().max(3.0) as usize;
    let line: Vec<(Vec3, f32)> = (0..=n).map(|i| (along(&pts, long * i as f32 / n as f32).0, if i % 2 == 0 { r } else { r * 0.72 })).collect();
    k.gut(&line, 6, m);
}
/// Paper, with something on it that one could read.
fn paper(k: &mut Bench, w: f32, h: f32, c: u32) {
    k.cube([0.0, 0.0, 0.0], [w, h, 0.005], S::SHELL.dyed(c, 0.92).rust(0.02, 3.0)).draw(F::Sides, |t, d| {
        for v in (1..t.h - 1).step_by(2) { for u in 1..d.int(t.w / 2, t.w.max(3) - 1) { t.lift(u, v, -3.0); } }
    });
}

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let (brass, plate, lamp) = if black { (S::STEEL, S::PLATE_DARK, S::LAMP_RED.lit(0.60)) } else { (S::BRASS, S::PLATE_RUST, S::LAMP_AMBER.lit(0.72)) };
    let gullet = if black { S::HOSE } else { S::GULLET };
    let sign = |k: &mut Bench, at: P3, size: P3, text: &str| {
        let ink: Rgba = if black { [220, 46, 30, 255] } else { [36, 26, 20, 255] };
        k.cube(at, size, if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.05, 4.0) }).draw(F::Front, |t, _| { let w = text.len() as i32 * 4 - 1; t.write((t.w - w) / 2, (t.h - 5) / 2, text, 1, ink); });
    };
    idle::build(k);
    k.stand([0.0, 0.0, 0.75], [6.3, 0.045, 3.5], S::TREAD).band(F::Sides, 0.0, 0.03, S::STEEL);

    // ---- the wall: three leaves; what one sees first of all is the light between the figures
    k.lamp([0.0, 3.05, -0.20], if black { [0.45, 0.62, 0.85] } else { [0.95, 0.72, 0.40] }, 3.4);
    k.lamp([0.0, 1.45, 1.25], if black { [0.90, 0.14, 0.07] } else { [1.0, 0.60, 0.26] }, 4.0);
    for l in 0..3 {
        k.within(leaf(l), |k| {
            k.cube([0.0, 2.82, 0.30], [1.90, 2.98, 0.05], S::PLATE_DARK);
            k.both(|k| { k.cube([0.925, 2.72, 0.04], [0.075, 3.24, 0.26], plate); });
            for i in 0..=ROWS { let y = TOP + STEP[1] * (0.5 - i as f32); k.cube([0.0, y, -0.150], [1.80, 0.020, 0.024], brass); }
            for r in 0..ROWS { k.tube([-0.90, row(r), 0.0], [0.90, row(r), 0.0], 0.020, 5, S::ROD); }
            // (between the wheels it has grown shut: a finger for each gap, with a knuckle at every row)
            for x in [-0.42f32, 0.0, 0.42] {
                let v: Vec<(Vec3, f32)> = (0..15).map(|i| (Vec3::new(x, TOP + STEP[1] * 0.5 - STEP[1] * 0.5 * i as f32, -0.165 - if i % 2 == 0 { 0.010 } else { 0.0 }), if i % 2 == 0 { 0.026 } else { 0.013 })).collect();
                k.gut(&v, 5, bone);
            }
            sign(k, [0.0, 4.40, -0.10], [0.62, 0.24, 0.04], ["IN", "DUE", "OUT"][l]);
            k.both(|k| { k.beam([0.24, 4.40, -0.09], [0.24, 4.28, 0.29], 0.025, 0.025, S::IRON); });
            k.cube([0.0, 0.52, 0.16], [1.86, 1.04, 0.30], S::PLATE_DARK).panel(F::Front, 0.10);
            k.cube([0.0, 1.20, 0.27], [1.80, 0.40, 0.07], S::BLACK_IRON);
        });
    }
    k.within(leaf(2), |k| for (r, f) in FLOORS.iter().enumerate() { sign(k, [-1.10, row(r), -0.02], [0.27, 0.21, 0.03], f); });
    k.block([1.78, 0.0, 1.57], [1.9, 4.3, 1.0]);
    k.block([0.0, 0.0, 1.95], [1.9, 4.3, 0.6]);
    k.block([-1.78, 0.0, 1.57], [1.9, 4.3, 1.0]);
    for (r, name) in BLIND.iter().enumerate() {
        for l in 0..3 { k.within(leaf(l), |k| { k.cube([0.0, row(r), 0.225], [1.77, 0.384, 0.02], lamp); }); }
        k.part(name, [0.0, row(r) + STEP[1] * 0.5 - 0.012, 0.0], |k| for l in 0..3 { k.within(leaf(l), |k| { k.cube([0.0, -0.190, -0.186], [1.775, 0.380, 0.012], S::SOOTED); k.cube([0.0, -0.372, -0.196], [1.775, 0.022, 0.018], brass); k.cube([0.0, -0.366, -0.212], [0.16, 0.012, 0.020], brass); }); });
    }
    let (card, ink, red): (Stuff, Rgba, Rgba) = if black { (S::PLATE_DARK, [206, 204, 192, 255], [232, 60, 40, 255]) } else { (S::ENAMEL.rust(0.07, 4.0), [28, 22, 18, 255], [146, 26, 18, 255]) };
    let wheels: Vec<Cast> = (0..8).map(|i| k.cast(|k| rim(k, BIG, WIDE, 10, &FIGS[i % 4], 1, card, if i < 4 { ink } else { red }))).collect();
    for r in 0..ROWS { for c in 0..COLS {
        let (at, _) = wheel_at(r, c);
        k.part_r(&format!("d{r}.{c}"), at.into(), [0.0, LEAVES[c / 4].2, 0.0], |k| k.put(&wheels[c % 4 + if c >= 8 { 4 } else { 0 }], Affine3A::IDENTITY));
    } }
    // ---- one wheel by itself, with letters: what somebody is
    k.part("letter", [0.0, 1.16, 1.66], |k| rim(k, 0.255, 0.42, 12, b"ABCX", 2, card, ink));
    k.both(|k| { k.taper([0.27, 0.70, 1.66], [0.05, 0.36], [0.27, 1.26, 1.66], [0.05, 0.12], plate); });
    k.tube([-0.31, 1.16, 1.66], [0.31, 1.16, 1.66], 0.026, 6, S::ROD);
    for (i, n) in DRAWERS.iter().enumerate() {
        let (at, deg) = drawer_at(i);
        k.part_r(n, at.into(), [0.0, deg, 0.0], |k| {
            k.cube([0.0, 0.0, -0.10], [0.80, 0.29, 0.030], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Front, 0.035);
            k.cube([0.0, -0.13, 0.10], [0.74, 0.02, 0.40], S::IRON);
            k.both(|k| { k.cube([0.36, -0.06, 0.10], [0.02, 0.16, 0.40], S::IRON); });
            k.gut(&[(Vec3::new(-0.09, -0.02, -0.115), 0.010), (Vec3::new(-0.05, -0.05, -0.150), 0.014), (Vec3::new(0.05, -0.05, -0.150), 0.014), (Vec3::new(0.09, -0.02, -0.115), 0.010)], 5, brass);
            for q in 0..5 { let d = k.dice.range(-0.012, 0.022); k.cube_r([0.0, 0.0 + d, -0.02 + 0.07 * q as f32], [0.64, 0.23, 0.014], [-8.0, 0.0, 0.0], S::SHELL.dyed(if q % 2 == 0 { 0xE6DCC2 } else { 0xCDBE9C }, 0.9)); }
        });
    }

    // ---- two spines hold it, and bend over whoever works there; from them ribs, like the vault of a chapel
    k.both(|k| {
        k.spine(&[[0.99, 0.05, 1.86], [0.97, 1.6, 1.62], [0.96, 3.2, 1.64], [0.94, 4.40, 1.46], [0.86, 4.98, 0.92], [0.76, 5.06, 0.25], [0.62, 4.74, -0.42]], [0.0, 0.0, 1.0], 0.40, 0.26, bone);
        for (i, (x, y, z)) in [(0.88f32, 4.90f32, 1.02f32), (0.82, 5.03, 0.58), (0.74, 5.03, 0.14), (0.65, 4.82, -0.30)].into_iter().enumerate() {
            let f = [1.0f32, 0.97, 0.90, 0.78][i];
            k.gut(&[(Vec3::new(x, y, z), 0.046), (Vec3::new(1.55 * f, y + 0.13, z - 0.02), 0.040), (Vec3::new(2.32 * f, y - 0.13, z - 0.06), 0.034), (Vec3::new(2.80 * f, y - 0.70, z - 0.08), 0.026), (Vec3::new(2.86 * f, y - 1.18 * f, z - 0.04), 0.009)], 6, bone);
        }
        k.gut(&[(Vec3::new(0.99, 0.0, 1.86), 0.24), (Vec3::new(0.99, 0.16, 1.84), 0.15)], 8, bone);
    });
    k.gut(&[(Vec3::new(-0.76, 5.04, 0.25), 0.030), (Vec3::new(0.0, 4.96, 0.20), 0.042), (Vec3::new(0.76, 5.04, 0.25), 0.030)], 6, bone);
    // ---- from the cross-piece a lamp with a green shade
    k.pipe(&[[0.0, 4.96, 0.20], [0.03, 4.2, 0.02], [0.0, 3.40, -0.20]], 0.014, 5, S::RUBBER);
    k.lathe([0.0, 3.40, -0.20], [0.0, -1.0, 0.0], &[[0.035, -0.03], [0.06, 0.02], [0.20, 0.13], [0.235, 0.20]], 12, if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    k.lathe([0.0, 3.22, -0.20], [0.0, -1.0, 0.0], &[[0.05, 0.0], [0.075, 0.05], [0.04, 0.09]], 8, if black { S::LAMP_COLD.lit(0.8) } else { S::LAMP_AMBER.lit(0.9) });

    // ---- over it all the dial of an old lift: a finger that shows the floor
    let ring: Vec<[f32; 2]> = (0..=12).map(|i| { let a = (i as f32 / 12.0 * 200.0 - 10.0).to_radians(); [a.cos() * 0.66, a.sin() * 0.66] }).collect();
    k.plate([0.0, 4.58, 1.66], &ring, 0.05, if black { S::PLATE_DARK } else { S::ENAMEL });
    for (i, f) in FLOORS.iter().enumerate() {
        let a = (-75.0 + 25.0 * i as f32).to_radians();
        sign(k, [-a.sin() * 0.53, 4.58 + a.cos() * 0.53, 1.62], [if f.len() > 1 { 0.225 } else { 0.14 }, 0.165, 0.02], f);
    }
    k.part("arrow", [0.0, 4.58, 1.585], |k| { k.gut(&[(Vec3::new(0.0, -0.10, 0.0), 0.020), (Vec3::ZERO, 0.045), (Vec3::new(0.0, 0.16, -0.01), 0.022), (Vec3::new(0.0, 0.20, -0.01), 0.030), (Vec3::new(0.0, 0.40, 0.0), 0.007)], 6, S::ENAMEL_RED); });

    // ---- five windpipes, from below up through the ceiling, each with a mouth of brass and a flap of hide over it
    for i in 0..5 {
        let (up, m) = pipe_at(i);
        windpipe(k, &[m + Vec3::new(0.02, -0.02, 0.05), m + Vec3::new(0.05, -0.09, 0.22), Vec3::new(up.x, m.y + 0.06, up.z - 0.04), Vec3::new(up.x, 2.10, up.z), Vec3::new(up.x, 3.7, up.z), Vec3::new(up.x, 5.40, up.z)], 0.072, 0.155, gullet);
        for y in [2.02f32, 2.95, 4.05] { k.tube([up.x, y, up.z], [up.x, y + 0.045, up.z], 0.092, 8, if i % 2 == 0 { bone } else { brass }); }
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(27f32.to_radians()) * Quat::from_rotation_x(-83f32.to_radians()), m), |k| { k.vessel([0.0; 3], &[[0.045, -0.07], [0.068, 0.0], [0.115, 0.065], [0.132, 0.085]], 0.012, 9, brass, S::OIL); });
    }
    k.beam([2.10, 3.30, 0.74], [3.20, 3.30, 0.74], 0.09, 0.05, plate);
    k.beam([2.60, 3.30, 0.74], [2.42, 3.30, 1.25], 0.07, 0.05, plate);
    for (i, n) in LIDS.iter().enumerate() {
        let (_, m) = pipe_at(i);
        let q = Quat::from_rotation_y(27f32.to_radians()) * Quat::from_rotation_x(-83f32.to_radians());
        let at = m + q * Vec3::new(0.0, 0.092, 0.135);
        k.part_r(n, at.into(), [-83.0, 27.0, 0.0], |k| {
            k.tube([-0.05, 0.0, 0.0], [0.05, 0.0, 0.0], 0.013, 6, S::STEEL);
            k.tube([0.0, 0.0, -0.130], [0.0, 0.016, -0.130], 0.122, 9, S::HIDE);
            k.tube([0.0, 0.014, -0.130], [0.0, 0.030, -0.130], 0.030, 6, brass);
        });
    }
    for (i, n) in GULPS.iter().enumerate() {
        let (up, _) = pipe_at(i);
        k.part(n, up.into(), |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.055, -0.25], [0.105, -0.10], [0.128, 0.0], [0.105, 0.10], [0.055, 0.25]], 8, gullet); });
    }

    // ---- the desk
    k.cube([0.05, 0.945, 0.06], [3.50, 0.05, 0.84], S::HIDE);
    k.cube([0.05, 0.930, -0.375], [3.56, 0.080, 0.035], brass);
    k.cube([0.05, 0.47, -0.31], [3.40, 0.86, 0.05], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN }).panel(F::Front, 0.10);
    sign(k, [0.05, 0.62, -0.345], [1.30, 0.26, 0.03], "ENQUIRIES");
    for x in [-1.62f32, 1.72] {
        k.cube([x, 0.47, 0.06], [0.07, 0.86, 0.70], plate);
        k.gut(&[(Vec3::new(x, 0.0, -0.40), 0.085), (Vec3::new(x, 0.10, -0.37), 0.050), (Vec3::new(x, 0.50, -0.35), 0.036), (Vec3::new(x, 0.88, -0.37), 0.065)], 7, bone);
    }
    k.block([0.05, 0.0, 0.05], [3.5, 1.0, 0.8]);
    k.cube([-0.10, 0.974, 0.08], [0.56, 0.008, 0.40], if black { S::PLATE_DARK } else { S::ENAMEL_GREEN });
    // a bell, a spike with what has been dealt with, two pads, and a gallows for two stamps
    k.lathe([-0.36, DESK, -0.20], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.070, 0.015], [0.030, 0.022]], 9, S::BLACK_IRON);
    k.part("bell", [-0.36, DESK + 0.03, -0.20], |k| { k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.068, 0.0], [0.062, 0.030], [0.034, 0.052], [0.012, 0.056], [0.012, 0.078]], 9, brass); });
    k.cone([-0.12, DESK, -0.22], [-0.12, DESK + 0.22, -0.22], 0.008, 0.002, 4, S::STEEL);
    for i in 0..5 { let d = k.dice.range(-30.0, 30.0); k.cube_r([-0.12, DESK + 0.010 + 0.014 * i as f32, -0.22], [0.15, 0.006, 0.11], [k.dice.clone().range(-5.0, 5.0), d, 0.0], S::SHELL.dyed([0xE8E0CE, 0xDCB040, 0xE09A98][i % 3], 0.9)); }
    for (i, [x, y, z]) in PADS.into_iter().enumerate() {
        k.cube([x, y - 0.008, z], [0.19, 0.026, 0.13], S::BLACK_IRON);
        k.cube([x, y + 0.008, z], [0.16, 0.012, 0.10], if i == 0 { S::ENAMEL_RED } else { S::OIL });
        k.cube_r([x, y + 0.055, z - 0.085], [0.19, 0.012, 0.13], [72.0, 0.0, 0.0], S::BLACK_IRON);
    }
    k.tube([-0.80, DESK, -0.20], [-0.80, 1.56, -0.20], 0.016, 6, brass);
    k.gut(&[(Vec3::new(-0.64, 1.53, -0.13), 0.010), (Vec3::new(-0.72, 1.575, -0.16), 0.016), (Vec3::new(-0.80, 1.56, -0.20), 0.022), (Vec3::new(-0.88, 1.575, -0.16), 0.016), (Vec3::new(-0.96, 1.53, -0.13), 0.010)], 5, bone);
    for h in HOOK { k.gut(&[(Vec3::new(h[0], 1.545, -0.14), 0.007), (Vec3::new(h[0], 1.50, -0.115), 0.007), (Vec3::new(h[0], 1.485, -0.135), 0.004)], 4, S::STEEL); }
    // ---- what types: keys, a roller, and five bars that are fingers
    let [tx, ty, tz] = TYPER;
    k.loft(&[([tx, DESK, tz + 0.12], [0.50, 0.40], 5.0), ([tx, DESK + 0.07, tz + 0.12], [0.50, 0.40], 5.0), ([tx, DESK + 0.15, tz + 0.06], [0.42, 0.22], 4.0)], [0.0, 1.0, 0.0], 10, S::BLACK_IRON);
    for i in 0..3 { k.cube_r([tx, DESK + 0.085 + 0.022 * i as f32, tz + 0.29 - 0.05 * i as f32], [0.38, 0.016, 0.034], [14.0, 0.0, 0.0], S::BONE).draw(F::Top, |t, _| for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -3.5); } }); }
    k.part("carriage", TYPER, |k| {
        k.tube([-0.26, 0.0, 0.0], [0.26, 0.0, 0.0], 0.036, 8, S::RUBBER);
        for x in [-0.29f32, 0.29] { k.tube([x - 0.025, 0.0, 0.0], [x + 0.025, 0.0, 0.0], 0.030, 7, brass); }
        k.beam([-0.24, 0.055, 0.035], [0.24, 0.055, 0.035], 0.010, 0.020, brass);
    });
    for (i, n) in BARS.iter().enumerate() {
        k.part_r(n, [tx - 0.075 + 0.0375 * i as f32, DESK + 0.155, tz + 0.14], [0.0, -14.0 + 7.0 * i as f32, 0.0], |k| {
            k.gut(&[(Vec3::ZERO, 0.011), (Vec3::new(0.0, 0.012, 0.060), 0.007), (Vec3::new(0.0, 0.006, 0.072), 0.011), (Vec3::new(0.0, 0.010, 0.128), 0.007), (Vec3::new(0.0, -0.004, 0.158), 0.010)], 5, bone);
        });
    }
    // ---- the frame with the wires, and an eye for each of those who are owed
    for x in [0.94f32, 1.46] { k.tube([x, DESK, -0.12], [x, 1.52, -0.12], 0.018, 6, brass); }
    for y in [1.00f32, 1.52] { k.tube([0.93, y, -0.12], [1.47, y, -0.12], 0.016, 6, brass); }
    for i in 0..3 { let y = 1.12 + 0.145 * i as f32; k.tube([0.94, y, -0.12], [1.46, y, -0.12], 0.005, 4, S::STEEL); }
    for (i, n) in EYES.iter().enumerate() {
        let (w, q) = (i / 3, i % 3);
        let x = [[1.39f32, 1.27, 1.03], [1.39, 1.13, 1.01], [1.37, 1.25, 1.13]][w][q];
        k.part(n, [x, 1.12 + 0.145 * w as f32, -0.12], |k| {
            k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.018, -0.052], [0.046, -0.030], [0.056, 0.004], [0.026, 0.048]], 7, S::SHELL.rust(0.02, 3.0).run(0.1));
            k.tube([0.0, 0.0, -0.046], [0.0, 0.0, -0.053], 0.026, 8, [S::LAMP_COLD, S::LAMP_GREEN, S::LAMP_AMBER, S::LAMP_COLD, S::LAMP_RED][i % 5].lit(0.42));
            k.tube([0.0, 0.0, -0.050], [0.0, 0.0, -0.057], 0.012, 6, S::OIL);
        });
    }
    // ---- a strip of paper, out of a slot in the front of the desk: that is where one gets what one gets
    k.cube([1.36, 0.80, -0.345], [0.20, 0.050, 0.030], brass);
    k.part("strip", [1.36, 0.785, -0.370], |k| k.moved([0.0, -0.32, 0.0], |k| paper(k, 0.115, 0.64, 0xEFE6D0)));
    // ---- slips come down by themselves, in a case of brass
    k.gut(&[(Vec3::new(-1.50, 0.05, 0.58), 0.10), (Vec3::new(-1.50, 0.90, 0.58), 0.085), (Vec3::new(-1.50, 0.97, 0.58), 0.115), (Vec3::new(-1.50, 1.04, 0.58), 0.085), (Vec3::new(-1.50, 1.60, 0.57), 0.085), (Vec3::new(-1.48, 1.84, 0.51), 0.092), (Vec3::new(-1.44, 1.96, 0.40), 0.092), (Vec3::new(-1.39, 1.94, 0.27), 0.094), (Vec3::new(POST[0], 1.82, POST[2]), 0.096), (Vec3::new(POST[0], 1.56, POST[2]), 0.096), (Vec3::new(POST[0], 1.53, POST[2]), 0.118), (Vec3::new(POST[0], 1.49, POST[2]), 0.118)], 9, brass);
    for (y, z, d) in [(1.30f32, 0.58f32, 0.0f32), (1.62, 0.57, 0.0)] { k.tube([-1.50, y, z + d], [-1.50, y + 0.05, z + d], 0.105, 9, bone); }
    k.vessel([POST[0], DESK, POST[2]], &[[0.060, 0.0], [0.135, 0.02], [0.160, 0.12]], 0.014, 9, S::HIDE, S::HIDE);
    let capsule = k.part("capsule", POST, |k| {
        k.tube([0.0, -0.11, 0.0], [0.0, 0.10, 0.0], 0.060, 8, brass);
        for y in [-0.115f32, 0.075] { k.tube([0.0, y, 0.0], [0.0, y + 0.030, 0.0], 0.074, 8, S::HIDE); }
    });
    k.on(capsule, |k| k.part("cap", [0.0, 0.105, 0.055], |k| { k.tube([0.0, 0.0, -0.055], [0.0, 0.030, -0.055], 0.066, 8, S::STEEL); }));
    // ---- seven levers, like those of a signal box
    k.stand([-2.50, 0.0, 0.34], [0.94, 1.02, 0.36], plate).panel(F::Front, 0.08).band(F::Sides, 0.94, 0.08, S::STEEL);
    k.block([-2.50, 0.0, 0.34], [1.0, 1.1, 0.5]);
    sign(k, [-2.50, 0.62, 0.145], [0.90, 0.24, 0.025], "FLOORS");
    for (i, n) in LEVER.iter().enumerate() {
        let x = -2.11 - 0.13 * i as f32;
        k.cube([x, 1.025, 0.34], [0.045, 0.012, 0.26], S::BLACK_IRON);
        k.part(n, [x, 0.98, 0.34], |k| {
            k.beam([0.0, 0.0, 0.0], [0.0, 0.36, 0.0], 0.022, 0.034, S::STEEL);
            k.gut(&[(Vec3::new(0.0, 0.34, 0.0), 0.014), (Vec3::new(0.0, 0.39, 0.0), 0.024), (Vec3::new(0.0, 0.46, 0.0), 0.019), (Vec3::new(0.0, 0.51, 0.0), 0.026), (Vec3::new(0.0, 0.53, 0.0), 0.012)], 6, bone);
            k.cube([0.0, 0.255, -0.022], [0.050, 0.075, 0.010], if i == 0 { S::ENAMEL_GREEN } else if i > 4 { S::ENAMEL_RED } else { S::ENAMEL });
        });
    }
    // ---- the hooter: two trumpets, a flap, a rope with a knot in it that many hands have made black
    for (at, f) in [([-2.18f32, 4.30, 0.52], 1.0f32), ([-2.62, 4.02, 0.60], 0.68)] {
        k.within(Affine3A::from_scale_rotation_translation(Vec3::splat(f), Quat::from_rotation_y(21f32.to_radians()) * Quat::from_rotation_x(-81f32.to_radians()), at.into()), |k| {
            k.vessel([0.0; 3], &[[0.040, -0.20], [0.052, 0.10], [0.085, 0.34], [0.150, 0.52], [0.290, 0.66]], 0.016, 11, if black { S::BLACK_IRON } else { S::BRASS }, S::OIL);
            k.tube([0.0, 0.05, 0.0], [0.0, 0.10, 0.0], 0.085, 8, bone);
        });
    }
    k.part_r("flap", [-2.40, 4.66, -0.115], [-81.0, 21.0, 0.0], |k| { k.tube([-0.10, 0.0, 0.0], [0.10, 0.0, 0.0], 0.016, 6, S::STEEL); k.tube([0.0, 0.0, -0.285], [0.0, 0.022, -0.285], 0.270, 11, S::HIDE); k.tube([0.0, 0.02, -0.285], [0.0, 0.04, -0.285], 0.050, 7, brass); });
    windpipe(k, &[Vec3::new(-2.13, 4.27, 0.74), Vec3::new(-2.20, 4.10, 1.05), Vec3::new(-2.90, 3.90, 1.12), Vec3::new(-3.06, 3.0, 1.06), Vec3::new(-3.06, 0.05, 1.02)], 0.055, 0.17, gullet);
    let pull = k.part("pull", PULL, |k| {
        k.gut(&[(Vec3::new(0.0, 0.16, 0.0), 0.014), (Vec3::new(0.0, 0.09, 0.0), 0.036), (Vec3::new(0.0, 0.04, 0.0), 0.020), (Vec3::new(0.0, 0.0, 0.0), 0.040), (Vec3::new(0.0, -0.06, 0.0), 0.022), (Vec3::new(0.0, -0.16, 0.0), 0.030)], 6, S::HIDE);
        for i in 0..4 { let a = i as f32 * 1.6; k.cone([a.cos() * 0.014, -0.14, a.sin() * 0.014], [a.cos() * 0.030, -0.27, a.sin() * 0.030], 0.012, 0.004, 4, S::HIDE); }
    });
    k.pipe(&[[-2.13, 4.22, 0.70], [-1.86, 4.40, 0.56], [PULL[0], 4.36, PULL[2]]], 0.020, 5, S::IRON);
    throat::gut(k, "rope", (0, [PULL[0], 4.36, PULL[2]], [0.0, -1.0, 0.0]), (pull, [0.0, 0.15, 0.0], [0.0, 1.0, 0.0]), 2.27, 0.016, 7, 0.2, S::HIDE);

    // ---- whoever keeps the books: a cage of ribs on two wheels, a collar, a neck, sleeves with guards on them
    for y in [0.60f32, 0.985] { k.tube([-2.30, y, RAIL], [2.05, y, RAIL], 0.026, 7, brass); }
    for x in [-2.30f32, -0.85, 0.60, 2.05] { k.beam([x, 0.0, RAIL + 0.05], [x, 1.0, RAIL + 0.05], 0.05, 0.05, plate); }
    let cart = k.part("cart", [0.0, 0.0, RAIL], |k| {
        k.both(|k| { k.tube([0.13, 1.035, -0.026], [0.13, 1.035, 0.026], 0.055, 9, brass); k.gut(&[(Vec3::new(0.13, 1.035, 0.03), 0.026), (Vec3::new(0.09, 0.80, 0.07), 0.020), (Vec3::new(0.11, 0.60, 0.03), 0.030)], 6, bone); });
        k.spine(&[[0.0, 0.74, 0.10], [0.0, 1.05, 0.13], [0.0, 1.38, 0.05]], [0.0, 0.0, 1.0], 0.15, 0.13, bone);
        k.ribs([0.0, 1.36, 0.06], [0.0, 1.05, 0.10], [0.0, 0.0, 1.0], 5, 0.33, 0.24, 0.016, bone);
        // (something in there breathes, though there is nobody to breathe for)
        k.gut(&[(Vec3::new(-0.27, 1.37, 0.0), 0.030), (Vec3::new(-0.13, 1.41, 0.02), 0.040), (Vec3::new(0.0, 1.39, 0.03), 0.055), (Vec3::new(0.13, 1.41, 0.02), 0.040), (Vec3::new(0.27, 1.37, 0.0), 0.030)], 6, bone);
    });
    k.on(cart, |k| k.part("lung", [0.0, 1.18, -0.02], |k| { k.loft(&[([0.0, -0.15, 0.0], [0.10, 0.10], 2.2), ([0.0, -0.07, 0.0], [0.23, 0.17], 2.4), ([0.0, 0.07, 0.0], [0.24, 0.17], 2.4), ([0.0, 0.15, 0.0], [0.10, 0.10], 2.2)], [0.0, 1.0, 0.0], 9, gullet); }));
    k.bare = true;
    let neck = k.on(cart, |k| k.arm("neck", [0.0, 1.40, 0.04], [0.0; 3], Size { upper: NECK * 0.5, fore: NECK * 0.5, heft: 0.125 }, Look::Spine, Tool::Bare(0.06)));
    k.at_home(neck, [0.0, 0.82, -0.86], [0.0, 1.0, -0.10]);
    let thin = if black { Look::Insect } else { Look::Bone };
    let right = k.on(cart, |k| k.arm("right", [0.24, 1.30, -0.01], [0.0; 3], Size { upper: 0.64, fore: 0.62, heft: 0.074 }, thin, Tool::Hand(0.185)));
    k.at_home(right, [0.12, -0.31, -0.62], [0.0, -1.0, -0.45]);
    let left = k.on(cart, |k| k.arm("left", [-0.24, 1.30, -0.01], [0.0; 3], Size { upper: 0.64, fore: 0.62, heft: 0.074 }, thin, Tool::Tongs(0.17)));
    k.at_home(left, [-0.14, -0.30, -0.58], [0.0, -1.0, -0.45]);
    k.bare = false;
    let find = |k: &Bench, n: &str| k.bones.iter().position(|b| b.name == n).expect("just made") as Id;
    for n in ["right.fore", "left.fore"] {
        let b = find(k, n);
        k.on(b, |k| { k.loft(&[([0.0, 0.10, 0.0], [0.125, 0.125], 2.4), ([0.0, 0.16, 0.0], [0.150, 0.145], 2.4), ([0.0, 0.42, 0.0], [0.115, 0.115], 2.4), ([0.0, 0.50, 0.0], [0.090, 0.090], 2.2)], [0.0, 1.0, 0.0], 8, S::HOSE); k.tube([0.0, 0.50, 0.0], [0.0, 0.545, 0.0], 0.056, 8, if black { S::STEEL } else { S::SHELL }); });
    }
    let tool = find(k, "neck.tool");
    let poll = k.on(tool, |k| k.bone_r("poll", [0.0, -0.06, 0.0], [0.0, 0.0, 180.0]));
    k.on(poll, |k| {
        // (a collar, starched, and a stud in it: one is in an office)
        k.lathe([0.0, -0.20, 0.0], [0.0, 1.0, 0.0], &[[0.075, 0.0], [0.105, 0.012], [0.112, 0.060], [0.098, 0.064], [0.070, 0.02]], 10, if black { S::PLATE_DARK } else { S::SHELL.rust(0.02, 3.0) });
        k.tube([0.0, -0.17, -0.100], [0.0, -0.17, -0.118], 0.012, 5, brass);
        throat::throat_in(k, 0, [0.0; 3], true, s.house);
    });
    // ---- what the hands take up. It is made last, for a hand can only carry what is made after it
    for (i, (n, at)) in [("stamp.no", HOOK[0]), ("stamp.yes", HOOK[1])].into_iter().enumerate() {
        k.part(n, at, |k| {
            k.gut(&[(Vec3::new(0.0, 0.135, 0.0), 0.008), (Vec3::new(0.0, 0.105, 0.0), 0.024), (Vec3::new(0.0, 0.050, 0.0), 0.014), (Vec3::new(0.0, -0.040, 0.0), 0.015), (Vec3::new(0.0, -0.075, 0.0), 0.030)], 6, bone);
            k.cube([0.0, -0.095, 0.0], [0.155, 0.040, 0.095], if i == 0 { S::HIDE } else { S::ENAMEL });
            k.cube([0.0, -0.123, 0.0], [0.145, 0.020, 0.085], if i == 0 { S::ENAMEL_RED } else { S::RUBBER });
        });
    }
    k.part("wrap", HOOK[1], |k| { k.cube([0.0, -0.100, 0.0], [0.172, 0.078, 0.112], S::SHELL.dyed(0xC9B68E, 0.95).rust(0.03, 3.0)); k.cube([0.0, -0.100, 0.0], [0.180, 0.012, 0.120], S::HIDE); k.cube([0.0, -0.100, 0.0], [0.014, 0.086, 0.120], S::HIDE); });
    k.part("slip", [POST[0], 1.12, POST[2]], |k| paper(k, 0.155, 0.22, 0xEFE8DC));
    let (at, _) = drawer_at(0);
    k.part("card", at.into(), |k| {
        paper(k, 0.30, 0.20, 0xE0D3B0);
        // (a picture of them, taken from the front)
        for z in [-0.0035f32, 0.0035] { k.cube([0.085, 0.015, z], [0.095, 0.125, 0.004], S::OIL); k.cube([0.085, 0.022, z * 1.6], [0.045, 0.055, 0.004], S::SHELL); }
        k.cube([0.0, 0.092, 0.0], [0.30, 0.016, 0.010], S::ENAMEL_RED);
    });
    for (i, (n, c)) in FORMS.iter().zip([0xEFE8DCu32, 0xDCB040, 0xE09A98]).enumerate() { k.part(n, [tx, ty + 0.18, tz - 0.02 - 0.007 * i as f32], |k| paper(k, 0.22, 0.31, c)); }

    // ---- what differs from house to house: one has been mended, in the other things have been left
    if s.variant == 1 {
        // one leaf has been hit by something, and is held with straps; a rib is a length of pipe
        k.within(leaf(0), |k| { for y in [1.86f32, 3.02] { k.cube_r([0.20, y, -0.19], [1.55, 0.06, 0.012], [0.0, 0.0, 7.0], S::STEEL); } k.cube([0.62, 3.62, -0.185], [0.46, 0.44, 0.02], S::PLATE_RUST).panel(F::Front, 0.04); });
        k.pipe(&[[-0.80, 5.02, 0.36], [-1.60, 5.16, 0.36], [-2.30, 4.92, 0.33], [-2.74, 4.30, 0.31]], 0.030, 6, S::COPPER_PIPE);
        for (x, y) in [(2.28f32, 2.60f32), (2.66, 3.60)] { k.tube([x, y, if x < 2.5 { 0.62 } else { 0.42 }], [x, y + 0.22, if x < 2.5 { 0.62 } else { 0.42 }], 0.090, 7, S::WEBBING); }
    }
    if s.variant == 2 {
        // slips on a string from rib to rib, like washing: whoever is written there has not been collected
        for (i, x) in [-2.0f32, -1.72, -1.46, -1.22, 1.30, 1.55, 1.82].into_iter().enumerate() { let y = 4.62 - 0.10 * (1.0 - ((x.abs() - 1.6) / 0.5).powi(2)).max(0.0); k.cube_r([x, y - 0.10, -0.28], [0.14, 0.20, 0.005], [k.dice.clone().range(-12.0, 12.0), 0.0, k.dice.clone().range(-9.0, 9.0)], S::SHELL.dyed([0xEFE8DC, 0xDCB040, 0xE09A98][i % 3], 0.9)); }
        for w in [[[-2.18f32, 4.62f32, -0.28f32], [-1.62, 4.50, -0.28], [-1.05, 4.64, -0.28]], [[1.05, 4.64, -0.28], [1.60, 4.50, -0.28], [2.10, 4.60, -0.28]]] { k.pipe(&w, 0.006, 4, S::HIDE); }
        k.lathe([-2.02, 1.50, 0.34], [0.0, 1.0, 0.0], &[[0.13, 0.0], [0.13, 0.012], [0.075, 0.016], [0.070, 0.10], [0.03, 0.115]], 10, S::HOSE);
    }
}

/// How the works counts while nobody asks: each row by itself, and where the units come round the next wheel is taken along.
fn counts(rig: &Rig, p: &mut Pose, n: &Now) {
    let first = rig.bone("d0.0");
    let stands = n.state.max(0.0) as u32;
    // (in a job it stands as it stood when the job began; and when that is over it catches up)
    let run = n.run - n.t.unwrap_or(0.0);
    let after = if n.t.is_none() && n.clocks.empty >= 0.0 { (1.0 - n.clocks.empty / 1.3).max(0.0).powi(2) * 15.0 } else { 0.0 };
    for r in 0..ROWS { for l in 0..3 {
        let q = mix(n.seed as u64 ^ ((r * 3 + l) as u64) << 9);
        let (own, from) = ((q % 1000) as f32 / 1000.0, (q >> 12) as f32 % 3000.0);
        let rate = [0.85f32, 0.13, 0.55][l] * (0.45 + own);
        let x = if stands >> r & 1 == 1 { from.floor() } else { run * rate + from };
        let (whole, part) = (x.floor(), x - x.floor());
        let w = (rate * 0.34).min(0.9);
        let (mut unit, mut carried) = (1.0f32, true);
        for d in 0..4 {
            let on = (whole / unit).floor();
            let u = if carried { ((part - 1.0 + w * (1.0 - 0.2 * d as f32)) / (w * 0.4)).clamp(0.0, 1.0) } else { 0.0 };
            p.turn(first + (r * COLS + l * 4 + 3 - d) as Id, Vec3::X, (on.rem_euclid(5.0) + u * u * (3.0 - 2.0 * u) + after * (1.0 + 0.1 * d as f32)).rem_euclid(5.0) * FIFTH);
            carried = carried && on.rem_euclid(5.0) == 4.0;
            unit *= 5.0;
        }
    } }
}
fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let (c, free) = (n.clock, idle(n));
    idle::knows(rig, p, n, [[-2.0, 1.30, -1.02], [1.9, 2.35, -0.50]]);
    idle::acts(rig, spec, p, n, "tally", 14.0, &|s, _| passes_time(s, rig));
    if n.t.is_none() { idle::notices(rig, spec, p, n, "tally", &|s| notices(s, rig)); }
    throat::alive(rig, p, n, 0);
    let near = since(n.clocks.near, 0.9, 1.6) * free;
    // ---- it slides along till it is opposite whoever stands there, and goes on being opposite
    let cart = rig.bone("cart") as usize;
    let you = n.eyes.unwrap_or(Vec3::new(0.0, 1.62, -4.4));
    p.slide[cart] = p.slide[cart] * free * (1.0 - near) + Vec3::X * you.x.clamp(-1.9, 1.7) * near;
    p.grow[rig.bone("lung") as usize] *= Vec3::new(1.0, 1.0, 1.0) * (1.0 + 0.09 * (c * 1.7).sin() + 0.05 * near);
    counts(rig, p, n);
    let stands = n.state.max(0.0) as u32;
    for r in 0..ROWS {
        p.grow[rig.bone(BLIND[r]) as usize].y = if stands >> r & 1 == 1 { 1.0 } else { GONE };
        p.turn(rig.bone(LEVER[r]), Vec3::X, if stands >> r & 1 == 1 { 34.0 } else { 0.0 } + 0.5 * stir(c * 3.0, s ^ r as u64));
    }
    p.lamp[1] *= 0.92 + 0.10 * stir(c * 2.3, s ^ 21);
    // ---- the finger over it goes from floor to floor, and stays where something happens
    let (i, u) = ((c / 6.5).floor(), since((c / 6.5).fract() * 6.5, 1.1, 1.0));
    let floor = |i: f32| -75.0 + 25.0 * (mix(s ^ (i as i64 as u64) << 5) % ROWS as u64) as f32;
    p.turn(rig.bone("arrow"), Vec3::Z, floor(i - 1.0) + (floor(i) - floor(i - 1.0)) * u + 1.6 * stir(c * 5.0, s ^ 23));
    // ---- something goes down one of the pipes, now and then, and the flap at the end of it falls to
    for i in 0..5 {
        let every = 17.0 + 4.0 * i as f32;
        let x = (c + 6.1 * i as f32 + (s % 23) as f32).rem_euclid(every);
        let (lid, gulp) = (rig.bone(LIDS[i]), rig.bone(GULPS[i]));
        let down = (1.0 - x / 1.25).clamp(0.0, 1.0);
        p.slide(gulp, Vec3::Y * 3.05 * down * free);
        p.grow[gulp as usize] = Vec3::splat(0.5 + 0.5 * free * if x < 1.25 { 1.0 } else { since(1.45 - x, 0.2, 0.2) });
        let puff = since(x - 1.2, 0.12, 0.1) * since(1.9 - x, 0.25, 0.1);
        p.turn(lid, Vec3::X, free * (46.0 * puff + 7.0 * (stir(c * 1.1 + i as f32 * 3.3, s ^ 25) - 0.35).max(0.0)));
    }
    // ---- the eyes on the wires look about, each for itself; and all of them at whoever comes
    for (i, name) in EYES.iter().enumerate() {
        let b = rig.bone(name);
        let v = you - Vec3::from(rig.bones[b as usize].rest.translation);
        let q = s ^ (i as u64) << 8;
        let (yaw, pitch) = ((-v.x).atan2(-v.z).to_degrees(), v.y.atan2(v.x.hypot(v.z)).to_degrees());
        let seen = near * since(n.clocks.near - 0.35 - 0.16 * i as f32, 0.12, 0.3);
        let about = |k: f32, z: u64| { let x = c * k + i as f32 * 1.9; let (a, u) = (x.floor(), (x.fract() * 6.0).min(1.0)); let h = |a: f32| ((mix(q ^ z ^ (a as i64 as u64) << 3) % 200) as f32 / 100.0 - 1.0) * 34.0; h(a - 1.0) + (h(a) - h(a - 1.0)) * u };
        p.turn(b, Vec3::X, about(0.41, 1) * 0.6 * (1.0 - seen) + pitch * seen);
        p.turn(b, Vec3::Y, about(0.41, 2) * (1.0 - seen) + yaw * seen);
    }
    p.slide(rig.bone("pull"), Vec3::new(0.020 * stir(c * 0.6, s ^ 27), 0.0, 0.026 * stir(c * 0.5, s ^ 29)));
    // ---- and one gets a number, in case
    let strip = rig.bone("strip") as usize;
    if n.t.is_none() {
        p.grow[strip].y = (since(n.clocks.near - 4.4, 1.5, 0.3) * near).max(GONE);
        for b in ["slip", "card", FORMS[0], FORMS[1], FORMS[2]] { p.grow[rig.bone(b) as usize] = Vec3::splat(GONE); }
    }
}

/// Whoever keeps the books, and all that they have in their hands: a neck and two arms on one cart, each with a time of its own.
struct Clerk<'a> { rig: &'a Rig, m: Hands, cruel: f32, cart: Id, seat: Id, wheel: Id, neck: Hand, right: Hand, left: Hand, /** where the cart is; and whether it looks at the wall */ x: f32, back: bool }
impl<'a> Clerk<'a> {
    fn new(rig: &'a Rig, s: &mut Score, cruel: f32, t: f32) -> Clerk<'a> {
        let worn = s.dice.range(0.05, 0.4);
        Clerk { rig, m: Hands::new(cruel, worn, 1.0), cruel, cart: rig.bone("cart"), seat: rig.bone("seat0"), wheel: rig.bone("d0.0"), neck: s.hand_at(rig.arm("neck"), t), right: s.hand_at(rig.arm("right"), t), left: s.hand_at(rig.arm("left"), t), x: 0.0, back: false }
    }
    fn b(&self, n: &str) -> Id { self.rig.bone(n) }
    fn d(&self, r: usize, c: usize) -> Id { self.wheel + (r * COLS + c) as Id }
    fn you(&self) -> Spot { Spot::on(self.rig.bone("you"), [0.0; 3]) }
    /// A place that goes along with the cart: said as if the cart stood in the middle.
    fn by(&self, p: P3) -> Spot { Spot::on(self.cart, [p[0], p[1], p[2] - RAIL]) }
    /// Along the rail.
    fn goes(&mut self, s: &mut Score, t: f32, secs: f32, x: f32, e: Ease) -> f32 {
        if (x - self.x).abs() < 0.02 { return t; }
        s.hum(t, secs, "arm.on.mill.rollers", self.by([0.0, 1.0, RAIL]), 0.35, 1.3);
        let t = s.go(self.cart, Dof::X, t, secs, x, e);
        s.sound(t, "arm.mill.carrier_stop", self.by([0.0, 1.0, RAIL]), 0.35, 1.2);
        self.x = x;
        t
    }
    fn heeds(&self, s: &mut Score, t: f32, at: Option<Spot>) { s.heeds(self.seat, t, 0.35, at, 82.0, 4.0); }
    /// A place beside the cart, wherever that is going to stand.
    fn near(&self, p: P3) -> P3 { [p[0] + self.x, p[1], p[2]] }
    /// The end of the neck goes there, and the face looks at that, up or down as well. The way from the desk to the wall leads round by the side.
    #[allow(clippy::too_many_arguments)]
    fn looks(&mut self, s: &mut Score, t: f32, secs: f32, tip: P3, at: Spot, back: bool, e: Ease) -> f32 {
        self.neck.t = t.max(self.neck.t);
        let t = self.neck.t;
        let side = if s.dice.chance(0.5) { 1.0 } else { -1.0 };
        let arc = if back != self.back { [side * 0.72, 0.16, 0.0] } else { [0.0, 0.06, 0.0] };
        self.back = back;
        let eye = match at { Spot::At(p) => p, Spot::On(b, p) if b == self.cart => p + Vec3::new(self.x, 0.0, RAIL), _ => Vec3::new(self.x * 0.5, 1.62, -3.0) };
        let d = eye - (Vec3::from(tip) + Vec3::Y * 0.24);
        let far = Vec3::new(d.x, 0.0, d.z);
        let nod = far.normalize_or(Vec3::NEG_Z) * (-d.y / far.length().max(0.15)).clamp(-0.42, 0.70);
        s.point(&self.neck, Way::dir([nod.x, 1.0, nod.z]), secs * 0.9);
        let tip = self.by([tip[0] - self.x, tip[1], tip[2]]);
        s.over(&mut self.neck, tip, secs, e, arc);
        self.heeds(s, t + secs * 0.35, Some(at));
        self.neck.t
    }
    /// The nose at a wheel of the wall, so far off.
    #[allow(clippy::too_many_arguments)]
    fn reads(&mut self, s: &mut Score, t: f32, secs: f32, r: usize, c: usize, off: f32, e: Ease) -> f32 {
        let (p, way) = wheel_at(r, c);
        let at = p + way * BIG;
        let mut tip = at + way * (off + 0.22) - Vec3::Y * 0.24;
        // (as high as the neck goes, and never over its own foot)
        tip.y = tip.y.min(3.05);
        tip.z = tip.z.max(RAIL + 0.32);
        self.looks(s, t, secs, tip.into(), Spot::At(at), true, e)
    }
    /// Along a whole row, from the side on which the cart stands: whoever stands before the desk sees it do so.
    fn glances(&mut self, s: &mut Score, t: f32, secs: f32, r: usize, e: Ease) -> f32 {
        let left = self.x > 0.0;
        let (p, way) = wheel_at(r, if left { 10 } else { 1 });
        let tip = [self.x - if left { 0.95 } else { -0.95 }, (row(r) - 0.20).min(3.0), RAIL + 0.34];
        self.looks(s, t, secs, tip, Spot::At(p + way * BIG), true, e)
    }
    /// An ear at a pipe, and the eyes on whoever stands there.
    fn hears(&mut self, s: &mut Score, t: f32, secs: f32, pipe: usize, e: Ease) -> f32 {
        let m = pipe_at(pipe).1;
        self.looks(s, t, secs, [m.x - 0.40, m.y - 0.22, m.z - 0.10], self.you(), false, e)
    }
    /// The mouth at it.
    fn tells(&mut self, s: &mut Score, t: f32, secs: f32, pipe: usize, e: Ease) -> f32 {
        let m = pipe_at(pipe).1;
        self.looks(s, t, secs, [m.x - 0.44, m.y - 0.22, m.z - 0.16], Spot::At(m), false, e)
    }
    /// Bowed over the desk.
    fn bows(&mut self, s: &mut Score, t: f32, secs: f32, over: P3, high: f32) -> f32 {
        let tip = self.near([(over[0] - self.x).clamp(-0.5, 0.5) * 0.6, 1.58 + high, 0.42]);
        self.looks(s, t, secs, tip, Spot::at(over), false, Ease::Soft)
    }
    /// Up, and out over the desk, to whoever stands before it.
    fn faces(&mut self, s: &mut Score, t: f32, secs: f32, out: f32, e: Ease) -> f32 {
        let tip = self.near([0.0, 1.98 - 0.42 * out, 0.02 - 0.85 * out]);
        self.looks(s, t, secs, tip, self.you(), false, e)
    }
    /// All the wheels of these rows run from `t` on, each until its own time; and stand, as they should, with a figure to the front. `left`: they fall silent from the reader's left.
    fn run(&self, s: &mut Score, t: f32, rows: &[(usize, f32)], one: f32, left: bool) {
        for (r, until) in rows { for c in 0..COLS {
            let b = self.d(*r, c);
            let k = if left { c } else { COLS - 1 - c } as f32;
            let end = until + one * k;
            let was = s.now(b, Dof::RX, t);
            let fast = s.dice.range(1.5, 2.3);
            let to = was + FIFTH * ((end - t) * fast * 5.0).round().max(2.0);
            s.go(b, Dof::RX, t, 0.30, was + FIFTH * 0.8, Ease::In);
            s.go(b, Dof::RX, t + 0.30, (end - t - 0.30).max(0.1), to + 7.0, Ease::Line);
            s.go(b, Dof::RX, end.max(t + 0.4), 0.10, to, Ease::Out);
        } }
    }
    fn silent(&self, s: &mut Score, r: usize, t: f32) {
        s.sound(t, "arm.mill.carry", Spot::At(wheel_at(r, 6).0), 0.7, 0.86 + 0.05 * r as f32);
    }
    /// The blind comes down over a row; goes up again.
    fn dark(&self, s: &mut Score, r: usize, t: f32) {
        s.go(self.b(BLIND[r]), Dof::Long, t, 0.20, 0.0, Ease::Hit);
        s.sound(t + 0.16, "arm.mill.flapdown", Spot::At(wheel_at(r, 5).0), 0.6, 1.1 - 0.04 * r as f32);
    }
    fn lit(&self, s: &mut Score, r: usize, t: f32) {
        s.go(self.b(BLIND[r]), Dof::Long, t, 0.26, -1.0, Ease::Soft);
        s.sound(t, "arm.mill.wind", Spot::At(wheel_at(r, 5).0), 0.4, 1.1 + 0.04 * r as f32);
    }
    /// It comes loose, and is caught again.
    fn blinks(&self, s: &mut Score, r: usize, t: f32, deep: f32) -> f32 {
        let b = self.b(BLIND[r]);
        s.go(b, Dof::Long, t, 0.07, -1.0 + deep, Ease::In);
        s.sound(t + 0.05, "arm.mill.snick", Spot::At(wheel_at(r, 5).0), 0.5, 1.0);
        s.go(b, Dof::Long, t + 0.10, 0.10, -1.0, Ease::Snap)
    }
    /// A pipe: its flap is lifted; something goes down in it, or comes up. Says when it has gone through.
    fn lifts(&self, s: &mut Score, i: usize, t: f32) { s.go(self.b(LIDS[i]), Dof::RX, t, 0.22, 78.0, Ease::Snap); s.sound(t + 0.05, "arm.mill.lid", Spot::At(pipe_at(i).1), 0.5, 1.2); }
    fn drops(&self, s: &mut Score, i: usize, t: f32) { s.go(self.b(LIDS[i]), Dof::RX, t, 0.16, 0.0, Ease::Hit); s.sound(t + 0.14, "arm.mill.lid", Spot::At(pipe_at(i).1), 0.6, 0.9); }
    fn gulp(&self, s: &mut Score, i: usize, t: f32, comes: bool) -> f32 {
        let g = self.b(GULPS[i]);
        s.mine(g);
        if s.now(g, Dof::Size, t) == 0.0 { s.set(g, Dof::Size, -0.5); }
        let (a, b) = if comes { (3.05, 0.0) } else { (0.0, 3.05) };
        s.go(g, Dof::Y, t - 0.02, 0.01, a, Ease::Line);
        s.go(g, Dof::Size, t, 0.12, 0.0, Ease::Out);
        let e = s.go(g, Dof::Y, t + 0.05, 0.62, b, if comes { Ease::In } else { Ease::Soft });
        s.go(g, Dof::Size, e, 0.16, -0.5, Ease::Soft);
        s.sound(t + 0.05, "arm.mill.swallow", Spot::At(pipe_at(i).0 + Vec3::Y * 1.2), 0.6, if comes { 1.0 } else { 1.25 });
        e
    }
    /// Somebody speaks at the other end: the flap trembles.
    fn speaks(&self, s: &mut Score, i: usize, t: f32, secs: f32) -> f32 {
        let (lid, at) = (self.b(LIDS[i]), Spot::At(pipe_at(i).1));
        s.hum(t, secs, "arm.on.mill.whisper", at, 0.7, 1.0);
        let mut q = t;
        while q < t + secs { let long = s.dice.range(0.07, 0.20); let v = 78.0 - s.dice.range(2.0, 20.0); q = s.go(lid, Dof::RX, q, long, v, Ease::Soft); }
        s.fx(t, secs, Fx::Dust, at, [-0.4, 0.1, -0.9], 0.12);
        t + secs
    }
    /// A part goes along with a hand, for as long as both are told to be in the same places.
    #[allow(clippy::too_many_arguments)]
    fn takes_it(&mut self, s: &mut Score, left: bool, b: Id, to: Spot, turn: Quat, grip: P3, secs: f32, e: Ease) -> f32 {
        let h = if left { &mut self.left } else { &mut self.right };
        s.rides(self.rig, b, h.t, secs, to, turn, e, [0.0, 0.05, 0.0]);
        s.over(h, to.off(grip), secs, e, [0.0, 0.05, 0.0]);
        h.t
    }
    /// Everything as it is when nobody asks for anything.
    fn rests(&mut self, s: &mut Score, t: f32) -> f32 {
        for h in [&mut self.neck, &mut self.right, &mut self.left] { h.t = h.t.max(t); s.home(h, 1.0); }
        self.heeds(s, t + 0.2, None);
        self.goes(s, t, 1.0, 0.0, Ease::Soft).max(t + 1.0)
    }
    /// Fingers on the desk, from the little one to the first.
    fn drums_fingers(&self, s: &mut Score, t: f32, times: i32) -> f32 {
        let mut t = t;
        for _ in 0..times {
            for i in 0..4 {
                let f = self.b(["right.f3", "right.f2", "right.f1", "right.f0"][i]);
                s.go(f, Dof::RX, t + 0.07 * i as f32, 0.09, -24.0, Ease::Out);
                s.go(f, Dof::RX, t + 0.07 * i as f32 + 0.10, 0.06, 0.0, Ease::Hit);
                s.sound(t + 0.07 * i as f32 + 0.15, "arm.mill.tap", self.by([0.36, DESK, 0.2]), 0.18, 1.5 + 0.1 * i as f32);
            }
            t += 0.62 * s.dice.range(0.9, 1.3);
        }
        t
    }
    /// The stamp in the right hand: from its hook, on to a pad, and down on paper.
    fn stamp_to(&mut self, s: &mut Score, b: Id, to: P3, secs: f32, e: Ease) -> f32 {
        let q = Quat::from_rotation_y(0.0);
        self.takes_it(s, false, b, Spot::at([to[0], to[1] + 0.135, to[2]]), q, [0.0, 0.10, 0.02], secs, e)
    }
}
/// What the Clerk does as long as nobody asks for anything: there is always something that does not agree.
fn passes_time(s: &mut Score, rig: &Rig) {
    let mut c = Clerk::new(rig, s, 0.4, 0.4);
    match s.dice.below(6) {
        0 => {
            // yesterday is counted over again: nose to the wheels, a finger that goes along
            let x = *s.dice.pick(&[-1.1f32, 0.0, 1.0]);
            let (r, from) = (s.dice.int(5, 6) as usize, if x < -0.5 { 8 } else if x > 0.5 { 0 } else { 4 });
            // (its arm sits on the one side of it)
            c.goes(s, 0.3, 1.2, if x == 0.0 { -0.24 } else { x }, Ease::Soft);
            c.right.t = 1.2;
            c.reads(s, 1.0, 1.4, r, from, 0.30, Ease::Soft);
            for i in 0..4 {
                let (p, way) = wheel_at(r, from + i);
                s.point(&c.right, Way::dir([way.x * -1.0, 0.1, way.z * -1.0]), 0.5);
                s.to(&mut c.right, Spot::At(p + way * (BIG + 0.03)), if i == 0 { 1.2 } else { 0.45 }, Ease::Soft);
                s.sound(c.right.t, "arm.mill.tick", Spot::At(p), 0.3, 1.2);
                s.wait(&mut c.right, 0.5);
                if i > 0 { let t = c.right.t - 0.9; c.reads(s, t, 0.5, r, from + i, 0.28, Ease::Soft); }
            }
            c.rests(s, 9.5);
        }
        1 => {
            // something is written down, and read again, and something is added to it
            c.bows(s, 0.6, 1.2, [-0.05, DESK, 0.05], 0.04);
            s.point(&c.right, Way::dir([-0.2, -1.0, -0.3]), 0.5);
            for i in 0..3 {
                s.to(&mut c.right, Spot::at([0.10, DESK + 0.02, -0.02 + 0.05 * i as f32]), 0.6, Ease::Soft);
                s.hum(c.right.t, 1.1, "arm.on.mill.pen", Spot::at([0.0, DESK, 0.0]), 0.5, 1.0);
                for q in 1..7 { let (dx, dz) = (0.10 - 0.045 * q as f32, 0.012 * if q % 2 == 0 { 1.0 } else { -1.0 }); s.to(&mut c.right, Spot::at([dx, DESK + 0.015, -0.02 + 0.05 * i as f32 + dz]), 0.18, Ease::Line); }
            }
            c.heeds(s, 7.0, Some(Spot::at([2.0, 2.0, -3.0])));
            c.rests(s, 9.0);
        }
        2 => {
            // dust is blown off a wheel; it looks whether that has changed anything
            let (r, q) = (s.dice.int(1, 5) as usize, s.dice.int(3, 8) as usize);
            let (p, way) = wheel_at(r, q);
            c.goes(s, 0.3, 1.0, p.x.clamp(-1.4, 1.4) * 0.8, Ease::Soft);
            let t = c.reads(s, 0.8, 1.4, r, q, 0.26, Ease::Stalk);
            for i in 0..2 { let t = t + 0.6 + 1.1 * i as f32; s.sound(t, "arm.mill.breath", Spot::At(p), 0.5, 1.5); s.fx(t + 0.1, 0.5, Fx::Dust, Spot::At(p + way * (BIG + 0.05)), [way.x, 0.35, way.z], 0.5); }
            c.reads(s, t + 2.6, 0.8, r, q, 0.62, Ease::Soft);
            c.rests(s, 8.0);
        }
        3 => {
            // it listens at one of the pipes, and does not say anything
            let i = s.dice.below(4);
            c.goes(s, 0.3, 1.2, 1.55, Ease::Soft);
            c.hears(s, 0.9, 1.3, i, Ease::Stalk);
            c.lifts(s, i, 2.4);
            let g = c.gulp(s, i, 3.0, true);
            c.speaks(s, i, g, 3.2);
            c.drops(s, i, g + 4.2);
            c.heeds(s, g + 3.4, Some(Spot::at([-2.0, 1.2, -4.0])));
            c.rests(s, g + 4.6);
        }
        4 => {
            // a pile is dealt with: always with the same one
            let no = c.b("stamp.no");
            c.goes(s, 0.2, 0.9, -0.42, Ease::Soft);
            c.bows(s, 0.6, 1.0, [-0.25, DESK, 0.05], 0.10);
            c.right.t = 0.8;
            s.to(&mut c.right, Spot::at([HOOK[0][0], HOOK[0][1] + 0.10, HOOK[0][2] + 0.02]), 0.8, Ease::Soft);
            for i in 0..4 {
                c.stamp_to(s, no, PADS[0], 0.42, Ease::Hit);
                s.sound(c.right.t - 0.03, "arm.mill.press", Spot::at(PADS[0]), 0.4, 1.3);
                c.stamp_to(s, no, [-0.16, 1.14, 0.06], 0.36, Ease::Soft);
                c.stamp_to(s, no, [-0.16, DESK + 0.012, 0.06], 0.14, Ease::Hit);
                s.sound(c.right.t, "arm.mill.stampdown", Spot::at([-0.16, DESK, 0.06]), 0.45, 1.15 - 0.03 * i as f32);
                c.stamp_to(s, no, [-0.24, 1.12, 0.08], 0.22, Ease::Out);
            }
            let t = c.right.t;
            s.returns(rig, no, t, 0.6, Ease::Soft, [0.0, 0.1, 0.0]);
            s.to(&mut c.right, Spot::at([HOOK[0][0], HOOK[0][1] + 0.10, HOOK[0][2] + 0.02]), 0.6, Ease::Soft);
            c.rests(s, t + 0.7);
        }
        _ => {
            // it waits: that can be heard. One of the eyes is pushed over to the others
            let e = c.drums_fingers(s, 1.0, 4);
            c.heeds(s, 1.2, Some(Spot::at([-2.6, 1.9, -3.2])));
            c.heeds(s, 3.4, Some(Spot::at([2.4, 1.7, -3.0])));
            c.goes(s, e, 0.9, 0.85, Ease::Soft);
            let w = s.dice.below(3);
            let (bead, y) = (c.b(EYES[w * 3 + 2]), 1.12 + 0.145 * w as f32);
            c.right.t = e + 0.3;
            s.point(&c.right, Way::dir([0.2, -0.3, -1.0]), 0.5);
            s.to(&mut c.right, Spot::at([0.92, y, -0.05]), 0.8, Ease::Soft);
            let t = c.right.t;
            s.to(&mut c.right, Spot::at([1.04, y, -0.05]), 0.25, Ease::Out);
            s.go(bead, Dof::X, t + 0.02, 0.25, 0.10, Ease::Out);
            s.sound(t + 0.2, "arm.mill.bead", Spot::at([1.1, y, -0.12]), 0.5, 1.0);
            s.go(bead, Dof::X, t + 3.4, 0.5, 0.0, Ease::Soft);
            c.rests(s, t + 0.6);
        }
    }
}
/// Somebody stands before the desk. It comes over it until its face is before theirs, takes them down in writing, and gives them a number. In case.
fn notices(s: &mut Score, rig: &Rig) {
    let mut c = Clerk::new(rig, s, 0.4, 0.3);
    let you = |d: P3| Spot::on(rig.bone("you.near"), d);
    let face = c.you();
    s.point(&c.neck, Way::dir([0.0, 1.0, -0.22]), 0.8);
    { let at = c.by([0.0, 2.02, -0.10]); s.to(&mut c.neck, at, 0.9, Ease::Snap) }
    c.heeds(s, 0.2, Some(face));
    s.wait(&mut c.neck, 0.5);
    s.to(&mut c.neck, you([0.0, -0.24, 0.34]), 1.8, Ease::Stalk);
    s.point(&c.right, Way::dir([-0.2, -1.0, -0.3]), 0.5);
    for i in 0..3 {
        // (it writes without looking at what it writes)
        { let at = c.by([0.12, DESK + 0.02, 0.04]); s.to(&mut c.right, at, 0.5, Ease::Soft) }
        s.hum(c.right.t, 1.2, "arm.on.mill.pen", c.by([0.0, DESK, 0.0]), 0.45, 1.05);
        for q in 1..8 { { let at = c.by([0.12 - 0.04 * q as f32, DESK + 0.015, 0.04 + 0.014 * if q % 2 == 0 { 1.0 } else { -1.0 }]); s.to(&mut c.right, at, 0.16, Ease::Line) } }
        s.wait(&mut c.right, 0.4);
        // it looks at the one side of the face, and at the other
        s.wait(&mut c.neck, 0.7);
        s.to(&mut c.neck, you([if i % 2 == 0 { 0.20 } else { -0.20 }, -0.20, 0.36]), 0.7, Ease::Soft);
        if i == 1 { s.hum(4.4, 1.4, "arm.on.mill.ticker", Spot::at([1.36, 0.8, -0.3]), 0.5, 1.0); s.sound(6.0, "arm.mill.tear", Spot::at([1.36, 0.7, -0.35]), 0.4, 1.3); }
    }
    s.wait(&mut c.neck, 0.6);
    s.to(&mut c.neck, you([0.0, -0.24, 0.40]), 0.8, Ease::Soft);
    let t = c.right.t;
    { let at = c.by([0.36, DESK + 0.02, 0.16]); s.to(&mut c.right, at, 0.5, Ease::Soft) }
    c.drums_fingers(s, t + 0.7, 5);
    s.wait(&mut c.neck, 4.0);
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut c = Clerk::new(rig, &mut s, j.cruel, 0.05);
    for b in ["slip", "card"].into_iter().chain(FORMS) { s.shown(rig.bone(b), 0.0, 0.0, false); }
    let strip = rig.bone("strip");
    s.set(strip, Dof::Long, -1.0);
    for l in LIDS { s.mine(rig.bone(l)); }
    for r in 0..ROWS { let b = rig.bone(BLIND[r]); s.mine(b); s.set(b, Dof::Long, if j.many >> r & 1 == 1 { 0.0 } else { -1.0 }); }
    let end = match j.option {
        1 => close(&mut s, &mut c, j),
        2 => quota(&mut s, &mut c, j),
        3 => appeal(&mut s, &mut c, j),
        4 => hooter(&mut s, &mut c, j),
        5 => stop(&mut s, &mut c, j),
        _ => find(&mut s, &mut c, j),
    };
    // (at the end all of it runs on, to where it would be if nobody had asked)
    if j.option != 1 { for r in 0..ROWS { if j.option == 5 && r == (j.place as usize).min(ROWS - 1) { continue; } for q in 0..COLS { let b = c.d(r, q); let was = s.now(b, Dof::RX, end - 0.45); let n = s.dice.int(5, 9) as f32; s.go(b, Dof::RX, end - 0.45, 0.45, was + FIFTH * n, Ease::Drop); } } }
    s.end(end);
    s.done()
}

/// Somebody is looked for. All floors run; one after another falls silent and goes dark; and on the one that stays, twelve wheels stop, one by one.
fn find(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let rig = c.rig;
    let floor = (j.place as usize).min(ROWS - 1);
    let (slip, card, capsule, cap) = (c.b("slip"), c.b("card"), c.b("capsule"), c.b("cap"));
    let slow = 0.85 + 0.5 * j.cruel;
    // ---- the slip comes down, is taken out, and read: sometimes twice, and once from the back
    s.say(0.1, Voice::Head, "name");
    c.goes(s, 0.0, 0.75, -0.98, Ease::Soft);
    let post = Spot::at([POST[0], 1.10, POST[2]]);
    s.sound(0.15, "arm.mill.tube", Spot::at([-1.5, 0.6, 0.58]), 0.8, 1.0);
    let e = s.go(capsule, Dof::Y, 0.60, 0.25, -0.56, Ease::In);
    s.sound(e, "arm.mill.port", post, 0.7, 0.9);
    s.go(capsule, Dof::Y, e, 0.09, -0.51, Ease::Out);
    s.go(capsule, Dof::Y, e + 0.09, 0.08, -0.56, Ease::In);
    let tip = c.near([-0.22, 1.86, 0.30]);
    c.looks(s, 0.2, 0.7, tip, post, false, Ease::Snap);
    s.point(&c.left, Way::dir([-0.4, -1.0, -0.2]), 0.4);
    s.open(&c.left, 0.8, 0.3, Ease::Soft);
    s.to(&mut c.left, post.off([0.02, 0.22, 0.02]), 0.85, Ease::Snap);
    s.to(&mut c.left, post.off([0.0, 0.14, 0.0]), 0.16, Ease::Oil);
    s.go(cap, Dof::RX, c.left.t, 0.18, 105.0, Ease::Snap);
    s.sound(c.left.t, "arm.mill.clip", post, 0.5, 1.4);
    s.shown(slip, c.left.t + 0.05, 0.02, true);
    s.rides(rig, slip, 0.0, 0.0, post, Quat::IDENTITY, Ease::Line, [0.0; 3]);
    s.wait(&mut c.left, 0.1);
    // (held up before its face: whoever stands there sees the back of it, and two eyes over the edge)
    let held = c.by([-0.02, 1.86, 0.02]);
    let flat = Quat::from_rotation_x(-0.35);
    c.takes_it(s, true, slip, held, flat, [-0.05, -0.10, 0.03], 0.55, Ease::Soft);
    let t = c.goes(s, c.left.t - 0.4, 0.7, 0.0, Ease::Soft);
    let tip = c.near([0.0, 1.78, 0.42]);
    let mut t = c.looks(s, c.left.t - 0.5, 0.6, tip, held, false, Ease::Soft).max(t);
    let twice = s.dice.chance(0.45);
    for i in 0..if twice { 2 } else { 1 } {
        for (dx, dy) in [(0.07f32, 0.05f32), (-0.07, 0.05), (0.07, -0.02), (-0.05, -0.03)] { c.heeds(s, t, Some(held.off([dx * 2.2, dy, 0.0]))); t += 0.24; }
        if twice && i == 0 {
            s.say(t, Voice::Head, "again");
            s.sound(t + 0.1, "arm.mill.leaf", held, 0.4, 1.2);
            t = s.rides(rig, slip, t + 0.05, 0.35, held, flat * Quat::from_rotation_y(std::f32::consts::PI), Ease::Soft, [0.0; 3]) + 0.1;
        }
    }
    // ---- the bell, and all of them run
    let bell = Spot::at([-0.36, DESK + 0.115, -0.20]);
    c.right.t = t - 0.45;
    s.point(&c.right, Way::dir([-0.3, -1.0, -0.3]), 0.3);
    s.to(&mut c.right, bell.off([0.0, 0.16, 0.05]), 0.4, Ease::Soft);
    s.to(&mut c.right, bell, 0.09, Ease::Hit);
    let t0 = c.right.t;
    s.go(c.b("bell"), Dof::Y, t0, 0.04, -0.012, Ease::Out);
    s.go(c.b("bell"), Dof::Y, t0 + 0.06, 0.10, 0.0, Ease::Out);
    s.sound(t0, "arm.mill.bell_one", bell, 0.9, 1.0);
    s.say(t0 + 0.3, Voice::Head, "runs");
    s.wait(&mut c.right, 0.15);
    { let at = c.by([0.36, DESK + 0.03, 0.16]); s.to(&mut c.right, at, 0.6, Ease::Soft) }
    let from = if s.dice.chance(0.5) { 0.66 } else { -0.66 };
    c.goes(s, t0 + 0.2, 0.8, from, Ease::Soft);
    // in what order they give up: from the street down, from the fire up, or however it comes
    let mut order: Vec<usize> = (0..ROWS).filter(|r| *r != floor).collect();
    match s.dice.below(4) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    let keep = if j.kind == 1 { 2 } else { 0 };
    let asks = s.dice.int(1, 2) as usize;
    let asked: Vec<usize> = { let mut v: Vec<usize> = (1..order.len() - keep).collect(); s.dice.shuffle(&mut v); v.truncate(asks); v };
    let (mut q, mut stops) = (t0 + 1.5, vec![]);
    for (i, r) in order.iter().enumerate() {
        if i >= order.len() - keep { break; }
        if asked.contains(&i) {
            // ---- a voice is wanted: along to the pipes, the flap up, and wait for what comes
            let pipe = s.dice.below(4);
            c.goes(s, q - 0.5, 0.85, 1.42, Ease::Soft);
            c.tells(s, q - 0.45, 0.85, pipe, Ease::Soft);
            c.lifts(s, pipe, q + 0.15);
            s.say(q + 0.35, Voice::Head, "asked");
            let up = c.gulp(s, pipe, q + 0.75, false);
            // (sometimes one waits. Then one hears the house)
            let wait = s.dice.range(0.25, 0.7) * slow;
            c.hears(s, up - 0.3, 0.45, pipe, Ease::Soft);
            let down = c.gulp(s, pipe, up + wait, true);
            let e = c.speaks(s, pipe, down, 0.8);
            c.drops(s, pipe, e + 0.1);
            q = e + 0.25;
            c.goes(s, q, 0.6, 0.62, Ease::Soft);
        }
        stops.push((*r, q));
        c.silent(s, *r, q);
        c.dark(s, *r, q + 0.50);
        c.glances(s, q - 0.35, 0.42, *r, Ease::Snap);
        q += s.dice.range(0.52, 0.95) * (1.0 - 0.05 * i as f32) * slow;
    }
    // ---- the row that stays: wheel after wheel, and the last of them thinks about it
    let last = q + 0.45;
    let gap = 0.17 * slow;
    for r in order.iter().skip(order.len() - keep) { stops.push((*r, last + 0.4)); }
    c.run(s, t0 + 0.05, &stops, 0.045, s.dice.clone().chance(0.7));
    c.run(s, t0 + 0.05, &[(floor, last)], gap, true);
    s.hum(t0, last - t0, "arm.on.mill.drums", Spot::at([0.0, 2.8, 1.7]), 0.8, 1.15);
    s.lamp(1, t0 + 1.2, last - t0 - 1.2, 0.30);
    for k in 0..COLS { s.sound(last + gap * k as f32 + 0.08, "arm.mill.tick", Spot::At(wheel_at(floor, k).0), 0.5 + 0.03 * k as f32, 0.8 + 0.03 * k as f32); }
    // (from the left to the right, as one reads: it goes along with them, wheel by wheel)
    c.goes(s, last - 0.6, 0.65, 1.55, Ease::Soft);
    c.glances(s, last - 0.5, 0.6, floor, Ease::Stalk);
    c.goes(s, last + 0.15, gap * 11.0, 0.10, Ease::Oil);
    s.wait(&mut c.neck, gap * 10.0);
    let b = c.d(floor, 11);
    let end = last + gap * 11.0 + 0.10;
    let was = s.now(b, Dof::RX, end + 0.05);
    let over = end + 0.35 * slow;
    s.go(b, Dof::RX, over, 0.30, was + FIFTH, Ease::Stalk);
    s.sound(over + 0.28, "arm.mill.tick", Spot::At(wheel_at(floor, 11).0), 0.6, 1.0);
    let mut t = s.go(b, Dof::RX, over + 0.55, 0.22, was, Ease::Snap);
    s.sound(t, "arm.mill.index", Spot::At(wheel_at(floor, 11).0), 0.8, 0.8);
    // ---- the finger over it all goes to the floor
    let arrow = c.b("arrow");
    s.mine(arrow);
    s.set(arrow, Dof::RZ, -75.0);
    for (i, r) in order.iter().enumerate().take(4) { s.go(arrow, Dof::RZ, t0 + 0.3 + 0.9 * i as f32, 0.6, -75.0 + 25.0 * *r as f32, Ease::Snap); }
    s.go(arrow, Dof::RZ, end - 0.2, 0.7, -75.0 + 25.0 * floor as f32, Ease::Snap);
    s.sound(end + 0.4, "arm.mill.semaphore", Spot::at([0.0, 4.6, 1.6]), 0.5, 1.2);
    let about = match j.kind { 1 => "several", 2 => "late", 3 => "none", _ => "found" };
    if j.kind == 1 {
        // (it will not stay on one: they are in several places)
        for (i, r) in order.iter().skip(order.len() - keep).chain([&floor]).cycle().take(7).enumerate() { s.go(arrow, Dof::RZ, t + 0.2 + 0.45 * i as f32, 0.30, -75.0 + 25.0 * *r as f32, Ease::Snap); s.sound(t + 0.45 + 0.45 * i as f32, "arm.mill.tick", Spot::at([0.0, 4.6, 1.6]), 0.4, 1.0); }
    }
    if j.kind >= 2 {
        // ---- too late, or nobody: the last row goes back to noughts, and then the blind comes down over it as well, tooth by tooth
        t += 0.35 * slow;
        for q in 0..COLS { let b = c.d(floor, q); let v = s.now(b, Dof::RX, t); s.go(b, Dof::RX, t + 0.05 * q as f32, 1.0, v - FIFTH * 5.0, Ease::Oil); }
        s.sound(t + 0.1, "arm.mill.reverse", Spot::At(wheel_at(floor, 6).0), 0.8, 0.8);
        s.go(c.b(BLIND[floor]), Dof::Long, t + 0.9, 1.1, 0.0, Ease::Notch(4));
        for i in 0..4 { s.sound(t + 1.02 + 0.275 * i as f32, "arm.mill.ratchet", Spot::At(wheel_at(floor, 6).0), 0.4, 0.9 - 0.05 * i as f32); }
        s.sound(t + 1.98, "arm.mill.flapdown", Spot::At(wheel_at(floor, 6).0), 0.8, 0.8);
        s.lamp(1, t + 0.9, 1.1, 0.05);
        if j.kind == 2 { s.go(arrow, Dof::RZ, t + 0.8, 1.6, 82.0, Ease::Oil); }
        // (and for a while there is only the lamp over the desk)
        t += 2.1 + s.dice.range(0.3, 0.8) * slow;
        s.say(t, Voice::Head, about);
        c.goes(s, t - 0.6, 0.8, 0.0, Ease::Soft);
        t = c.faces(s, t - 0.5, 1.1, 0.75, Ease::Stalk) + 1.2;
        if j.kind == 3 {
            // ---- nobody of that name. It writes the name down. In case
            s.rides(rig, slip, t - 0.8, 0.5, Spot::at([0.04, DESK + 0.012, 0.06]), Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), Ease::Soft, [0.0; 3]);
            c.right.t = c.right.t.max(t - 0.4);
            s.point(&c.right, Way::dir([-0.2, -1.0, -0.3]), 0.3);
            s.to(&mut c.right, Spot::at([0.14, DESK + 0.02, 0.06]), 0.4, Ease::Soft);
            s.hum(c.right.t, 1.1, "arm.on.mill.pen", Spot::at([0.05, DESK, 0.06]), 0.6, 0.95);
            for q in 1..8 { s.to(&mut c.right, Spot::at([0.14 - 0.035 * q as f32, DESK + 0.015, 0.06 + 0.012 * if q % 2 == 0 { 1.0 } else { -1.0 }]), 0.15, Ease::Line); }
            t = c.right.t;
        }
    } else {
        // ---- a drawer comes out by itself, and in it a card stands up
        let d = if floor % 2 == 0 { 2 } else { 3 };
        let (at, deg) = drawer_at(d);
        let drawer = c.b(DRAWERS[d]);
        let o = s.go(drawer, Dof::Z, t + 0.05, 0.32, -0.42, Ease::Hit);
        s.sound(t + 0.1, "arm.mill.drawer", Spot::At(at), 0.8, 1.0);
        let turn = Quat::from_rotation_y(deg.to_radians());
        let stands = |y: f32| Spot::on(drawer, [0.12, y, 0.12]);
        s.rides(rig, card, 0.0, 0.0, stands(0.0), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(card, o - 0.05, 0.01, true);
        let up = s.rides(rig, card, o + 0.10, 0.22, stands(0.26), Quat::IDENTITY, Ease::Snap, [0.0; 3]);
        s.sound(o + 0.12, "arm.mill.index", Spot::At(at), 0.6, 1.2);
        let there = at + turn * Vec3::new(0.12, 0.26, 0.12 - 0.42);
        c.looks(s, o - 0.2, 0.6, (Vec3::new(there.x + 0.12, 1.62, RAIL + 0.28)).into(), Spot::At(there), true, Ease::Snap);
        // (and it goes over to it, as far as its arm is too short)
        c.goes(s, o - 0.35, 0.65, (there.x + 0.92).min(0.0), Ease::Soft);
        c.right.t = c.right.t.max(o - 0.35);
        s.point(&c.right, Way::dir([-0.3, -0.7, 1.0]), 0.4);
        s.open(&c.right, 0.8, 0.3, Ease::Soft);
        s.over(&mut c.right, Spot::At(there + Vec3::new(0.06, 0.12, -0.03)), 0.70, Ease::Snap, [0.45, 0.2, 0.0]);
        c.right.t = c.right.t.max(up);
        s.open(&c.right, 0.15, 0.15, Ease::Soft);
        s.wait(&mut c.right, 0.12);
        // ---- held beside the slip: is it the same one?
        let mine = c.by([-0.20, 1.80, 0.00]);
        let hers = c.by([0.21, 1.82, 0.00]);
        s.point(&c.right, Way::dir([-0.4, 0.1, -1.0]), 0.6);
        s.go(drawer, Dof::Z, c.right.t + 0.3, 0.5, 0.0, Ease::Soft);
        s.sound(c.right.t + 0.75, "arm.mill.drawer", Spot::At(at), 0.5, 0.8);
        c.goes(s, c.right.t, 0.75, 0.0, Ease::Soft);
        s.rides(rig, card, c.right.t, 0.75, hers, flat, Ease::Soft, [0.55, 0.15, 0.0]);
        s.over(&mut c.right, hers.off([0.13, -0.06, 0.04]), 0.75, Ease::Soft, [0.55, 0.15, 0.0]);
        c.left.t = c.left.t.max(c.right.t - 0.5);
        c.takes_it(s, true, slip, mine, flat, [-0.05, -0.10, 0.03], 0.4, Ease::Soft);
        let tip = c.near([0.0, 1.76, 0.44]);
        let mut e = c.looks(s, c.right.t - 0.7, 0.7, tip, hers, false, Ease::Soft);
        for i in 0..2 + (j.cruel * 3.0) as i32 { c.heeds(s, e, Some(if i % 2 == 0 { mine } else { hers })); e += 0.42; }
        // ---- and turned round, so that one can see it
        s.sound(e, "arm.mill.leaf", hers, 0.5, 1.0);
        s.rides(rig, card, e, 0.45, hers.off([-0.10, 0.02, -0.30]), Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-0.12), Ease::Soft, [0.0; 3]);
        c.right.t = c.right.t.max(e);
        s.to(&mut c.right, hers.off([0.04, -0.06, -0.24]), 0.45, Ease::Soft);
        s.say(e + 0.3, Voice::Head, about);
        t = c.faces(s, e, 0.9, 0.55, Ease::Soft) + 1.0;
    }
    s.deed(t - 0.6, Deed::Serve(0));
    // ---- what it costs comes out in front, on paper; and the slip goes on the spike with the others
    s.hum(t - 0.4, 1.1, "arm.on.mill.ticker", Spot::at([1.36, 0.8, -0.3]), 0.6, 1.0);
    let strip = c.b("strip");
    s.go(strip, Dof::Long, t - 0.4, 1.1, 0.0, Ease::Notch(9));
    s.sound(t + 0.8, "arm.mill.tear", Spot::at([1.36, 0.7, -0.35]), 0.4, 1.2);
    if j.kind != 3 { s.say(t + 0.7, Voice::Head, "price"); }
    let spike = Spot::at([-0.12, DESK + 0.24, -0.22]);
    c.left.t = c.left.t.max(t - 0.2);
    let on = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    s.rides(rig, slip, c.left.t, 0.6, spike, on, Ease::Soft, [0.0, 0.1, 0.0]);
    s.over(&mut c.left, spike.off([-0.06, 0.03, 0.05]), 0.6, Ease::Soft, [0.0, 0.1, 0.0]);
    let e = c.left.t;
    s.rides(rig, slip, e, 0.10, Spot::at([-0.12, DESK + 0.085, -0.22]), on, Ease::Hit, [0.0; 3]);
    s.to(&mut c.left, Spot::at([-0.18, DESK + 0.12, -0.17]), 0.10, Ease::Hit);
    s.sound(e + 0.08, "arm.mill.pin", spike, 0.7, 1.1);
    s.shown(slip, e + 1.4, 0.05, false);
    // ---- the lights come on again, one after another, as if nothing had been
    let on = t + 0.5;
    let mut rows: Vec<usize> = (0..ROWS).collect();
    if s.dice.chance(0.5) { rows.reverse(); }
    for (i, r) in rows.iter().enumerate() { if j.many >> *r & 1 == 0 && (j.kind >= 2 || *r != floor && !order[order.len() - keep..].contains(r)) { c.lit(s, *r, on + 0.13 * i as f32); } }
    s.lamp(1, on, 1.0, 1.0);
    c.right.t = c.right.t.max(t + 0.3);
    let r = c.right.t;
    s.rides(rig, card, r, 0.5, Spot::on(c.cart, [0.40, 0.99 - 0.0, -0.55]), on_the_desk(), Ease::Soft, [0.0; 3]);
    s.shown(card, r + 0.75, 0.05, false);
    s.go(capsule, Dof::Y, t + 0.5, 0.4, 0.0, Ease::In);
    s.go(cap, Dof::RX, t + 0.1, 0.2, 0.0, Ease::Hit);
    s.sound(t + 0.5, "arm.mill.tube", Spot::at([-1.5, 0.9, 0.58]), 0.5, 1.2);
    s.go(strip, Dof::Long, t + 2.3, 0.2, -1.0, Ease::In);
    c.rests(s, t + 0.9).max(t + 2.5) + 0.3
}
/// Flat, as something lies.
fn on_the_desk() -> Quat { Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) }

/// What came in against what has gone out, row by row. In one row there is one too few; then somebody who was an A becomes a B.
fn close(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let slow = 0.85 + 0.45 * j.cruel;
    s.say(0.1, Voice::Head, "close");
    // (here every figure is the job's own: the two sides have to be alike)
    for r in 0..ROWS { for q in 0..COLS { s.mine(c.d(r, q)); } }
    let faulty = s.dice.int(2, 5) as usize;
    let wrong = s.dice.int(1, 3) as usize;
    let same: Vec<[usize; 4]> = (0..ROWS).map(|_| std::array::from_fn(|_| s.dice.below(5))).collect();
    let bell = Spot::at([-0.36, DESK + 0.115, -0.20]);
    s.point(&c.right, Way::dir([-0.3, -1.0, -0.3]), 0.3);
    s.to(&mut c.right, bell.off([0.0, 0.18, 0.05]), 0.6, Ease::Soft);
    s.to(&mut c.right, bell, 0.09, Ease::Hit);
    let t0 = c.right.t;
    for i in 0..2 { s.sound(t0 + 0.2 * i as f32, "arm.mill.bell_one", bell, 0.8, 1.0); }
    s.wait(&mut c.right, 0.35);
    { let at = c.by([0.30, 1.55, 0.62]); s.to(&mut c.right, at, 0.8, Ease::Soft) }
    { let at = c.by([-0.30, 1.55, 0.62]); s.to(&mut c.left, at, 1.2, Ease::Soft) }
    // ---- it turns to the wall, and looks from the one side to the other, like a pendulum that is wound too tight
    c.looks(s, t0 + 0.1, 0.9, [0.0, 2.30, 1.20], Spot::At(wheel_at(0, 2).0), true, Ease::Soft);
    let turn = |s: &mut Score, c: &Clerk, r: usize, q: usize, from: f32, end: f32, fig: usize| {
        let b = c.d(r, q);
        let was = s.now(b, Dof::RX, from);
        let turns = ((end - from) * 1.9).round().max(1.0) * 360.0;
        let to = (was / 360.0).floor() * 360.0 + turns + FIFTH * fig as f32;
        s.go(b, Dof::RX, from, (end - from).max(0.1), to + 8.0, Ease::Line);
        s.go(b, Dof::RX, end, 0.09, to, Ease::Out);
    };
    let mut q = t0 + 1.4;
    let mut pace = 0.80 * slow;
    let beads: Vec<Id> = EYES.iter().map(|e| c.b(e)).collect();
    let mut found = 0.0;
    for r in 0..ROWS {
        for i in 0..4 {
            // from the outside to the middle, on both sides at once
            let d = same[r][i];
            let other = if r == faulty && i == wrong { (d + 1) % 5 } else { d };
            turn(s, c, r, i, t0 + 0.05, q + 0.05 * i as f32, d);
            turn(s, c, r, 8 + i, t0 + 0.05, q + 0.05 * i as f32 + pace * 0.42, other);
            turn(s, c, r, 4 + i, t0 + 0.05, q + pace * 0.70 + 0.04 * i as f32, if r == faulty && i == 3 { 1 } else { 0 });
        }
        s.sound(q, "arm.mill.tick", Spot::At(wheel_at(r, 1).0), 0.6, 1.2);
        s.sound(q + pace * 0.42, "arm.mill.tick", Spot::At(wheel_at(r, 10).0), 0.6, 0.9);
        c.heeds(s, q - 0.1, Some(Spot::At(wheel_at(r, 1).0)));
        c.heeds(s, q + pace * 0.36, Some(Spot::At(wheel_at(r, 10).0)));
        if r == faulty {
            // ---- nothing clicks. It has heard it before it has seen it
            s.sound(q + pace * 0.8, "arm.mill.twang", Spot::At(wheel_at(r, 5).0), 0.8, 0.7);
            found = q + pace * 0.8;
            break;
        }
        s.sound(q + pace * 0.78, "arm.mill.index", Spot::At(wheel_at(r, 5).0), 0.7, 1.1);
        let b = beads[(r * 4 + 2) % 9];
        s.go(b, Dof::X, q + pace * 0.75, 0.16, -0.05, Ease::Hit);
        q += pace;
        pace *= 0.90;
    }
    // ---- the rows below it run on. It goes close; the blind of that row will not stay up
    s.hum(t0, found - t0, "arm.on.mill.drums", Spot::at([0.0, 2.8, 1.7]), 0.8, 1.1);
    let mut f = found + 0.1;
    for _ in 0..s.dice.int(3, 5) { let deep = s.dice.range(0.25, 0.75); f = c.blinks(s, faulty, f, deep) + s.dice.range(0.05, 0.35); }
    let near = c.reads(s, found + 0.15, 0.7, faulty, 7, 0.24, Ease::Stalk);
    s.say(near + 0.1, Voice::Head, "differs");
    // counted once more, that row alone; twice, if there is time
    let mut t = near + 0.9;
    for i in 0..1 + (j.cruel > 0.45) as usize {
        if i == 0 { s.say(t + 0.9, Voice::Head, "once_more"); }
        for q in 0..4 { let o = if q == wrong { (same[faulty][q] + 1) % 5 } else { same[faulty][q] }; turn(s, c, faulty, q, t, t + 0.75 + 0.05 * q as f32, same[faulty][q]); turn(s, c, faulty, 8 + q, t + 0.1, t + 1.0 + 0.05 * q as f32, o); }
        s.hum(t, 1.1, "arm.on.mill.drums", Spot::At(wheel_at(faulty, 5).0), 0.5, 1.2);
        s.sound(t + 1.2, "arm.mill.twang", Spot::At(wheel_at(faulty, 5).0), 0.7, 0.66 - 0.05 * i as f32);
        t += 1.35;
    }
    // ---- everything stands. It turns round; it looks whether anybody has seen it
    for r in faulty + 1..ROWS { for q in 0..COLS { let was = s.now(c.d(r, q), Dof::RX, t); s.go(c.d(r, q), Dof::RX, t, 0.1, (was / FIFTH).round() * FIFTH, Ease::Out); } }
    s.sound(t, "arm.mill.hush", Spot::at([0.0, 2.4, 1.6]), 0.6, 1.0);
    let still = 0.7 + 0.9 * s.dice.f() * slow;
    let tip = c.near([0.0, 1.95, 0.20]);
    let e = c.looks(s, t + 0.25, 0.8, tip, Spot::at([2.6, 1.7, -3.4]), false, Ease::Stalk);
    c.heeds(s, e + 0.35, Some(Spot::at([-2.6, 1.7, -3.4])));
    c.heeds(s, e + 0.35 + still * 0.6, Some(c.you()));
    let mut t = e + 0.6 + still;
    // ---- and behind its back a finger goes to the wheel with the letters
    let letter = c.b("letter");
    let at = Spot::at([0.10, 1.40, 1.50]);
    c.right.t = c.right.t.max(t - still * 0.5 - 0.4);
    s.point(&c.right, Way::dir([-0.1, -0.35, 1.0]), 0.6);
    s.open(&c.right, 0.35, 0.3, Ease::Soft);
    s.over(&mut c.right, at, 1.0 * slow, Ease::Stalk, [0.35, 0.25, 0.0]);
    t = t.max(c.right.t);
    let secs = 1.1 * slow;
    s.go(letter, Dof::RX, t, secs, 90.0, Ease::Notch(5));
    s.over(&mut c.right, Spot::at([0.10, 1.02, 1.40]), secs, Ease::Notch(5), [0.0, 0.0, -0.06]);
    for i in 0..5 { s.sound(t + secs * (i as f32 + 0.45) / 5.0, "arm.mill.ratchet", at, 0.45, 0.8); }
    s.say(t + 0.3, Voice::Head, "made_up");
    t += secs;
    // the one figure too many goes back, and the noughts are all there
    for (r, q, fig) in [(faulty, 8 + wrong, same[faulty][wrong]), (faulty, 7, 0)] {
        let b = c.d(r, q);
        let was = s.now(b, Dof::RX, t);
        let to = (was / 360.0).floor() * 360.0 + FIFTH * fig as f32;
        s.go(b, Dof::RX, t + 0.15, 0.35, if to > was { to - 360.0 } else { to }, Ease::Snap);
    }
    s.sound(t + 0.45, "arm.mill.index", Spot::At(wheel_at(faulty, 6).0), 0.8, 0.8);
    s.deed(t + 0.5, Deed::Serve(1));
    // ---- the rest of it is a formality
    let mut q = t + 0.8;
    for r in faulty + 1..ROWS {
        for i in 0..4 { for (o, fig) in [(0, same[r][i]), (4, 0), (8, same[r][i])] { turn(s, c, r, o + i, t + 0.3, q + 0.03 * i as f32, fig); } }
        s.sound(q + 0.1, "arm.mill.index", Spot::At(wheel_at(r, 5).0), 0.6, 1.1);
        q += 0.24;
    }
    s.home(&mut c.right, 0.9);
    c.faces(s, t + 0.2, 0.8, 0.45, Ease::Soft);
    s.say(q + 0.1, Voice::Head, "agrees");
    // the light goes down, floor by floor, and comes up again
    let mut e = q + 0.7;
    for r in 0..ROWS { c.dark(s, r, e); c.lit(s, r, e + 1.0); e += 0.14; }
    for b in beads.iter() { s.go(*b, Dof::X, e, 0.4, 0.0, Ease::Soft); }
    s.go(letter, Dof::RX, e + 0.2, 0.7, 0.0, Ease::Soft);
    // (and tomorrow it begins with noughts)
    for r in 0..ROWS { for q in 0..COLS { let b = c.d(r, q); let was = s.now(b, Dof::RX, e); s.go(b, Dof::RX, e + 0.08 * r as f32, 1.1, (was / 360.0).floor() * 360.0, Ease::Oil); } }
    s.sound(e, "arm.mill.spool", Spot::at([0.0, 2.8, 1.7]), 0.7, 1.0);
    c.rests(s, e + 0.4).max(e + 1.7) + 0.2
}

/// What is due: a finger pushes the figure up, or takes it back; and all five pipes are told.
fn quota(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let less = j.kind == 1;
    let up = if less { -1.0f32 } else { 1.0 };
    s.say(0.1, Voice::Head, if less { "less" } else { "more" });
    // (those that it reaches)
    let mut rows: Vec<usize> = (4..ROWS).collect();
    s.dice.shuffle(&mut rows);
    rows.truncate(s.dice.int(2, 3) as usize);
    let col = 7 - (j.much > 0.55) as usize;
    c.goes(s, 0.0, 0.5, -0.80, Ease::Soft);
    c.right.t = 0.15;
    for (i, r) in rows.iter().enumerate() {
        let (p, way) = wheel_at(*r, col);
        let on = p + way * (BIG + 0.02);
        let high = on.y.min(2.28);
        c.reads(s, c.right.t - 0.1, if i == 0 { 0.7 } else { 0.35 }, *r, col, 0.42, Ease::Snap);
        s.point(&c.right, Way::dir([0.0, if on.y > 2.6 { 0.5 } else { 0.0 }, 1.0]), 0.3);
        let from = Vec3::new(on.x + 0.02, high - 0.08 * up, on.z);
        s.over(&mut c.right, Spot::At(from), if i == 0 { 0.8 } else { 0.38 }, Ease::Snap, [0.25, 0.0, -0.10]);
        let t = c.right.t;
        let n = if j.much > 0.8 { 2.0 } else { 1.0 };
        s.go(c.d(*r, col), Dof::RX, t, 0.26, FIFTH * n * up, Ease::Snap);
        s.to(&mut c.right, Spot::At(from + Vec3::new(0.0, 0.17 * up, 0.01)), 0.24, Ease::Oil);
        s.sound(t + 0.18, "arm.mill.ratchet", Spot::At(on), 0.7, if less { 0.85 } else { 1.1 });
        s.sound(t + 0.24, "arm.mill.index", Spot::At(on), 0.6, 1.0);
        c.blinks(s, *r, t + 0.22, 0.45);
    }
    // ---- and they are told, all at once. From below something comes back; it is not an answer
    s.home(&mut c.right, 0.6);
    let t = c.right.t - 0.35;
    c.goes(s, t - 0.1, 0.7, 1.42, Ease::Soft);
    let m = pipe_at(2).1;
    c.tells(s, t, 0.7, 2, Ease::Snap);
    s.to(&mut c.left, Spot::on(c.cart, [-0.35, DESK + 0.03, -0.55]), 0.6, Ease::Soft);
    let mut order: Vec<usize> = (0..5).collect();
    s.dice.shuffle(&mut order);
    let mut last = t;
    for (i, p) in order.iter().enumerate() { let q = t + 0.45 + 0.09 * i as f32; c.lifts(s, *p, q); last = c.gulp(s, *p, q + 0.25, false); }
    s.sound(t + 0.7, "arm.mill.threebells", Spot::at([-0.36, 1.1, -0.2]), 0.6, if less { 0.9 } else { 1.1 });
    s.deed(t + 0.9, Deed::Serve(2));
    s.sound(last + 0.25, "arm.mill.far.groan", Spot::At(m), 0.6, if less { 1.2 } else { 1.0 });
    for (i, p) in order.iter().enumerate() { let q = last + 0.4 + 0.08 * i as f32; c.speaks(s, *p, last + 0.1, 0.3 + 0.08 * i as f32); c.drops(s, *p, q); }
    c.rests(s, last + 0.9) + 0.3
}

/// Form 9. They speak from where they hang; every word of it is typed; and then a stamp hangs in the air.
fn appeal(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let rig = c.rig;
    let granted = j.kind == 1;
    let slow = 0.85 + 0.4 * j.cruel;
    let forms = FORMS.map(|f| c.b(f));
    let (carriage, no, yes, wrap) = (c.b("carriage"), c.b("stamp.no"), c.b("stamp.yes"), c.b("wrap"));
    s.rides(rig, wrap, 0.0, 0.0, Spot::on(yes, [0.0; 3]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
    let [tx, ty, tz] = TYPER;
    // ---- three sheets, two carbons: knocked straight on the desk, and into the roller
    s.say(0.1, Voice::Head, "form");
    c.goes(s, 0.0, 0.7, 0.30, Ease::Soft);
    let pile = |i: usize, y: f32| Spot::at([tx - 0.02 * i as f32, 1.24 + y + 0.012 * i as f32, 0.30 - 0.006 * i as f32]);
    for (i, f) in forms.iter().enumerate() { s.rides(rig, *f, 0.0, 0.0, Spot::at([tx + 0.5, 1.06, 0.38]), on_the_desk(), Ease::Line, [0.0; 3]); s.shown(*f, 0.25, 0.02, true); s.rides(rig, *f, 0.30, 0.6, pile(i, 0.12), Quat::from_rotation_x(-0.2), Ease::Soft, [0.0, 0.15, 0.0]); }
    let tip = c.near([0.04, 1.82, 0.52]);
    c.looks(s, 0.1, 0.7, tip, pile(0, 0.0), false, Ease::Soft);
    s.point(&c.right, Way::dir([-1.0, -0.2, -0.3]), 0.3);
    s.point(&c.left, Way::dir([1.0, -0.2, -0.3]), 0.3);
    c.right.t = 0.2; c.left.t = 0.2;
    s.to(&mut c.right, pile(0, 0.12).off([0.13, 0.0, 0.02]), 0.65, Ease::Soft);
    s.to(&mut c.left, pile(0, 0.12).off([-0.14, 0.0, 0.02]), 0.65, Ease::Soft);
    let mut t = c.right.t;
    for q in 0..2 {
        for (i, f) in forms.iter().enumerate() { s.rides(rig, *f, t, 0.10, pile(i, -0.075), Quat::from_rotation_x(-0.2), Ease::Hit, [0.0; 3]); s.rides(rig, *f, t + 0.12, 0.16, pile(i, 0.04), Quat::from_rotation_x(-0.2), Ease::Out, [0.0; 3]); }
        for h in [&mut c.right, &mut c.left] { let x = if h.arm == rig.arm("right") { 0.13 } else { -0.14 }; s.to(h, pile(0, -0.075).off([x, 0.0, 0.02]), 0.10, Ease::Hit); s.wait(h, 0.02); s.to(h, pile(0, 0.04).off([x, 0.0, 0.02]), 0.16, Ease::Out); }
        s.sound(t + 0.09, "arm.mill.paper", pile(0, -0.1), 0.6, 1.0 + 0.1 * q as f32);
        t = c.right.t;
    }
    let sheet = |i: usize, up: f32| Spot::on(carriage, [0.0, up, -0.030 - 0.007 * i as f32]);
    let lean = Quat::from_rotation_x(0.16);
    for (i, f) in forms.iter().enumerate() { s.rides(rig, *f, t, 0.40, sheet(i, 0.24), lean, Ease::Soft, [0.0, 0.10, 0.0]); s.rides(rig, *f, t + 0.42, 0.5, sheet(i, 0.02), lean, Ease::Notch(6), [0.0; 3]); }
    s.sound(t + 0.45, "arm.mill.platen", Spot::at(TYPER), 0.7, 1.0);
    s.to(&mut c.right, Spot::at([tx + 0.32, ty + 0.03, tz + 0.05]), 0.45, Ease::Soft);
    s.to(&mut c.left, Spot::at([tx - 0.16, ty + 0.02, tz + 0.30]), 0.6, Ease::Soft);
    t += 0.95;
    // ---- a flap goes up: somebody breathes at the other end
    let pipe = s.dice.below(4);
    let m = pipe_at(pipe).1;
    let mouth = Spot::At(m);
    c.lifts(s, pipe, t);
    s.deed(t + 0.2, Deed::Ask);
    let mut t = c.gulp(s, pipe, t + 0.35, true) + 0.1;
    let lines = s.dice.int(4, 5);
    let topics = ["appeal", "years", "speaks", "please", "please"];
    let keys = |i: usize| Spot::at([tx - 0.12 + 0.06 * i as f32, DESK + 0.135, tz + 0.28]);
    s.point(&c.right, Way::dir([-0.1, -1.0, -0.35]), 0.4);
    s.point(&c.left, Way::dir([0.1, -1.0, -0.35]), 0.4);
    s.hum(t, 0.5, "arm.on.mill.wires", mouth, 0.5, 1.0);
    for l in 0..lines {
        // it listens with its head on one side, and types what it has heard
        let words = 1.6 + s.dice.range(0.0, 0.8);
        s.say(t, Voice::Victim, topics[l as usize % topics.len()]);
        c.speaks(s, pipe, t, words);
        c.heeds(s, t - 0.2, Some(mouth));
        let begin = t + 0.7;
        let tip = c.near([0.04, 1.80, 0.50]);
        c.looks(s, begin + 0.5, 0.5, tip, Spot::at([tx, ty + 0.06, tz]), false, Ease::Soft);
        let n = s.dice.int(13, 18);
        let mut q = begin;
        for i in 0..n {
            let (bar, h) = (s.dice.below(5), if i % 2 == 0 { &mut c.right } else { &mut c.left });
            h.t = h.t.max(q - 0.13);
            s.to(h, keys(if i % 2 == 0 { bar } else { 4 - bar }), 0.12, Ease::Hit);
            s.to(h, keys(if i % 2 == 0 { bar } else { 4 - bar }).off([0.0, 0.05, 0.0]), 0.08, Ease::Out);
            let b = c.b(BARS[bar]);
            s.go(b, Dof::RX, q - 0.02, 0.06, -140.0, Ease::In);
            s.go(b, Dof::RX, q + 0.05, 0.10, 0.0, Ease::Soft);
            s.sound(q + 0.04, "arm.mill.type", Spot::at(TYPER), 0.55, s.dice.clone().range(0.92, 1.08));
            s.go(carriage, Dof::X, q + 0.05, 0.05, -0.17 + 0.34 * (i + 1) as f32 / n as f32, Ease::Out);
            q += if s.dice.chance(0.18) { 0.34 } else { 0.125 } * s.dice.range(0.9, 1.2);
        }
        // ---- the bell; the carriage back, and a line up. Something has not been understood
        s.sound(q + 0.02, "arm.mill.bell_line", Spot::at(TYPER), 0.6, 1.0);
        c.right.t = c.right.t.max(q);
        s.to(&mut c.right, Spot::at([tx + 0.17 + 0.32, ty + 0.03, tz + 0.05]), 0.20, Ease::Soft);
        let back = c.right.t;
        s.go(carriage, Dof::X, back, 0.26, -0.17, Ease::Hit);
        s.to(&mut c.right, Spot::at([tx - 0.17 + 0.32, ty + 0.03, tz + 0.05]), 0.26, Ease::Hit);
        s.sound(back + 0.05, "arm.mill.ratchet", Spot::at(TYPER), 0.6, 1.3);
        for (i, f) in forms.iter().enumerate() { s.rides(rig, *f, back + 0.05, 0.15, sheet(i, 0.02 + 0.035 * (l + 1) as f32), lean, Ease::Hit, [0.0; 3]); }
        t = back + 0.35;
        if l + 1 < lines && s.dice.chance(0.45) {
            s.sound(t - 0.2, "arm.mill.crackle", mouth, 0.6, 1.0);
            s.say(t, Voice::Head, *s.dice.clone().pick(&["slowly", "spell"]));
            let tip = c.near([0.42, 1.80, 0.10]);
            c.looks(s, t - 0.1, 0.45, tip, mouth, false, Ease::Snap);
            t += 1.2 * slow;
        }
        if l == 1 {
            // ---- how long have they served? It asks the wall, not them
            let r = (j.place as usize).clamp(1, ROWS - 1);
            c.run(s, t, &[(r, t + 1.0)], 0.05, true);
            s.hum(t, 1.5, "arm.on.mill.drums", Spot::At(wheel_at(r, 6).0), 0.6, 1.2);
            c.silent(s, r, t + 1.0);
            c.reads(s, t - 0.05, 0.8, r, 4, 0.5, Ease::Snap);
            s.say(t + 1.3, Voice::Head, "noted");
            t += 2.0;
        }
    }
    // ---- out of the roller, and dealt: one for the house, one for the wall, one for whoever is meant
    let tip = c.near([-0.02, 1.82, 0.46]);
    c.looks(s, t, 0.6, tip, Spot::at([0.0, DESK, 0.0]), false, Ease::Soft);
    let at = |i: usize| Spot::at([0.02 - 0.27 * i as f32, DESK + 0.012 + 0.002 * i as f32, 0.10 - 0.03 * (i % 2) as f32]);
    c.goes(s, t + 0.2, 0.8, -0.30, Ease::Soft);
    s.sound(t + 0.1, "arm.mill.carbon", Spot::at(TYPER), 0.7, 1.0);
    c.right.t = c.right.t.max(t);
    s.to(&mut c.right, Spot::at([tx + 0.06, ty + 0.34, tz]), 0.35, Ease::Soft);
    let mut q = c.right.t;
    for (i, f) in forms.iter().enumerate() {
        s.rides(rig, *f, q, 0.12, Spot::at([tx, ty + 0.42, tz]), Quat::from_rotation_x(0.1), Ease::Hit, [0.0; 3]);
        q = s.rides(rig, *f, q + 0.12, 0.38, at(i), on_the_desk() * Quat::from_rotation_z(0.05 * (i as f32 - 1.0)), Ease::Soft, [0.0, 0.12, 0.0]);
        c.right.t = c.right.t.max(q - 0.5);
        s.to(&mut c.right, Spot::at([tx + 0.05, ty + 0.42, tz]), 0.10, Ease::Soft);
        s.over(&mut c.right, at(i).off([0.08, 0.05, 0.03]), 0.38, Ease::Soft, [0.0, 0.12, 0.0]);
        s.sound(q, "arm.mill.leaf", at(i), 0.5, 1.0);
    }
    let t = q + 0.1;
    // ---- the stamp. The hand goes to the one it always goes to
    s.point(&c.right, Way::dir([-0.1, -1.0, -0.25]), 0.4);
    s.open(&c.right, 0.8, 0.3, Ease::Soft);
    let grip = |h: P3| Spot::at([h[0], h[1] + 0.10, h[2] + 0.02]);
    s.to(&mut c.right, grip(HOOK[0]), 0.7, Ease::Soft);
    let which = if granted {
        // ... and stops; hangs there; goes on to the other. Its paper has never been off
        let long = 0.5 + 0.7 * s.dice.f() * slow;
        s.wait(&mut c.right, long);
        c.heeds(s, c.right.t - 0.3, Some(Spot::at(HOOK[1])));
        s.over(&mut c.right, grip(HOOK[1]), 0.6, Ease::Stalk, [0.0, 0.0, 0.10]);
        yes
    } else { no };
    s.open(&c.right, 0.12, 0.18, Ease::Hit);
    s.wait(&mut c.right, 0.15);
    s.sound(c.right.t, "arm.mill.unhook", Spot::at(HOOK[granted as usize]), 0.5, 1.2);
    if granted {
        c.stamp_to(s, yes, [-0.45, 1.28, 0.16], 0.6, Ease::Soft);
        c.left.t = c.left.t.max(c.right.t - 0.6);
        let paper = Spot::at([-0.45, 1.28 + 0.03, 0.16]);
        s.point(&c.left, Way::dir([0.8, 0.2, -0.4]), 0.3);
        s.open(&c.left, 0.5, 0.2, Ease::Soft);
        s.to(&mut c.left, paper.off([-0.08, 0.0, 0.0]), 0.7, Ease::Soft);
        s.open(&c.left, 0.05, 0.12, Ease::Hit);
        s.wait(&mut c.left, 0.2);
        c.right.t = c.right.t.max(c.left.t + 0.25);
        // ---- torn off: once it holds
        s.to(&mut c.left, paper.off([-0.13, 0.03, 0.02]), 0.18, Ease::Hit);
        s.sound(c.left.t - 0.1, "arm.mill.paper", paper, 0.6, 1.3);
        s.wait(&mut c.left, 0.25);
        let e = c.left.t;
        s.sound(e, "arm.mill.tear", paper, 0.9, 1.0);
        s.rides(rig, wrap, e, 0.22, Spot::at([-0.74, 1.50, 0.22]), Quat::from_rotation_z(0.7), Ease::Out, [0.0; 3]);
        s.to(&mut c.left, Spot::at([-0.74, 1.42, 0.22]), 0.22, Ease::Out);
        s.open(&c.left, 0.9, 0.1, Ease::Out);
        let f = s.rides(rig, wrap, e + 0.35, 0.75, Spot::at([-0.95, 0.16, -0.62]), Quat::from_rotation_z(2.6) * Quat::from_rotation_x(0.8), Ease::Drop, [-0.10, 0.16, -0.10]);
        s.sound(f, "arm.mill.rustle", Spot::at([-0.95, 0.1, -0.62]), 0.4, 1.0);
        s.shown(wrap, f + 2.5, 0.3, false);
    }
    // ---- to the one pad; stops over it; and to the other
    let (first, then) = if s.dice.chance(0.5) { (0, 1) } else { (1, 0) };
    let over = |p: P3| [p[0], p[1] + 0.12, p[2]];
    c.stamp_to(s, which, over(PADS[first]), 0.6, Ease::Soft);
    c.heeds(s, c.right.t, Some(Spot::at(PADS[then])));
    let long = 0.35 + 0.8 * s.dice.f() * slow;
    s.wait(&mut c.right, long);
    c.stamp_to(s, which, over(PADS[then]), 0.45, Ease::Soft);
    for _ in 0..2 { c.stamp_to(s, which, PADS[then], 0.12, Ease::Hit); s.sound(c.right.t, "arm.mill.press", Spot::at(PADS[then]), 0.5, 1.2); c.stamp_to(s, which, [PADS[then][0], PADS[then][1] + 0.07, PADS[then][2]], 0.16, Ease::Out); }
    // ---- and over the paper it stays. Down there nobody breathes
    let high = |i: usize, y: f32| [0.02 - 0.27 * i as f32, DESK + y, 0.10 - 0.03 * (i % 2) as f32];
    c.stamp_to(s, which, high(0, 0.34), 0.7, Ease::Soft);
    let hang = 0.7 + 1.0 * s.dice.f() + 1.8 * j.cruel;
    s.shake(&c.right, hang, 0.004, 9.0);
    c.heeds(s, c.right.t + 0.2, Some(mouth));
    c.heeds(s, c.right.t + hang * 0.65, Some(Spot::at([0.0, DESK, 0.1])));
    s.hum(c.right.t, hang, "arm.on.mill.breath", mouth, 0.5, 1.3);
    s.wait(&mut c.right, hang);
    for i in 0..3 {
        c.stamp_to(s, which, high(i, 0.36), if i == 0 { 0.12 } else { 0.26 }, Ease::Soft);
        c.stamp_to(s, which, high(i, 0.018), 0.10, Ease::Hit);
        let t = c.right.t;
        s.sound(t, "arm.mill.stampdown", at(i), 1.0, 0.92 + 0.05 * i as f32);
        s.cue(t, What::Jolt(0.07));
        s.fx(t, 0.15, Fx::Dust, at(i), [0.0, 1.0, 0.0], 0.3);
        s.wait(&mut c.right, 0.10);
        c.stamp_to(s, which, high(i, 0.20), 0.16, Ease::Out);
    }
    let t = c.right.t;
    s.deed(t - 0.2, Deed::Serve(3));
    let h = HOOK[granted as usize];
    s.rides(rig, which, t, 0.7, Spot::at(h), Quat::IDENTITY, Ease::Soft, [0.0, 0.1, 0.0]);
    s.over(&mut c.right, grip(h), 0.7, Ease::Soft, [0.0, 0.1, 0.0]);
    s.open(&c.right, 0.9, 0.2, Ease::Out);
    s.home(&mut c.right, 0.8);
    let t = t + 0.65;
    // ---- it is said into the pipe; what comes back is short
    c.goes(s, t + 0.1, 0.9, 1.42, Ease::Soft);
    c.tells(s, t + 0.1, 0.9, pipe, Ease::Soft);
    c.hears(s, t + 2.2, 0.5, pipe, Ease::Soft);
    s.say(t + 0.9, Voice::Head, if granted { "granted" } else { "refused" });
    let e = c.gulp(s, pipe, t + 1.5, false);
    let e = c.gulp(s, pipe, e + 0.5 * slow, true);
    s.say(e, Voice::Victim, if granted { "is_granted" } else { "is_refused" });
    let e = c.speaks(s, pipe, e, 1.4);
    // (while they are still speaking)
    c.drops(s, pipe, e - 0.15);
    for (i, f) in forms.iter().enumerate() { let o = t + 0.9 + 0.35 * i as f32; s.rides(rig, *f, o, 0.6, [Spot::at([-0.12, DESK + 0.09, -0.22]), Spot::at([-1.35, 1.10, 0.22]), Spot::at([0.05, 0.86, -0.46])][i], on_the_desk(), Ease::Soft, [0.0, 0.2, 0.0]); s.shown(*f, e + 0.5, 0.1, false); }
    s.go(carriage, Dof::X, e, 0.6, 0.0, Ease::Soft);
    c.rests(s, e + 0.1) + 0.4
}

/// The rope is pulled: once, long, for the end; three times for the beginning. Everything on the wall stands still to listen.
fn hooter(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let begins = j.kind == 1;
    s.say(0.2, Voice::Head, if begins { "begins" } else { "over" });
    c.goes(s, 0.1, 0.9, -1.30, Ease::Soft);
    // it looks at the clock that it has in its head; then at you; then up
    let tip = c.near([0.0, 1.98, 0.10]);
    c.looks(s, 0.1, 0.8, tip, Spot::at([-2.2, 4.4, 0.3]), false, Ease::Soft);
    let rope = c.b("pull");
    let at = Spot::on(rope, [0.0, -0.02, 0.0]);
    s.point(&c.left, Way::dir([-0.5, 0.5, -0.4]), 0.5);
    s.open(&c.left, 0.8, 0.3, Ease::Soft);
    c.left.t = 0.5;
    s.to(&mut c.left, at.off([0.06, -0.06, 0.06]), 0.8, Ease::Soft);
    s.to(&mut c.left, at, 0.15, Ease::Oil);
    s.open(&c.left, 0.05, 0.15, Ease::Hit);
    let long = 0.15 + 0.5 * s.dice.f();
    s.wait(&mut c.left, long);
    let times: Vec<f32> = if begins { vec![0.7, 0.7, 1.4] } else { vec![3.0 + s.dice.range(0.0, 0.8)] };
    let flap = c.b("flap");
    let mouth = Spot::at([-2.35, 4.45, -0.15]);
    let mut t = c.left.t;
    s.deed(t + 0.2, Deed::Serve(4));
    for (i, long) in times.iter().enumerate() {
        // ---- the rope is a hand's length; whoever pulls hangs on it
        s.go(rope, Dof::Y, t, 0.16, -0.24, Ease::Hit);
        s.go(rope, Dof::Y, t + long, 0.30, 0.0, Ease::Snap);
        s.go(flap, Dof::RX, t + 0.10, 0.14, 96.0, Ease::Snap);
        let mut q = t + 0.26;
        while q < t + long { let v = 96.0 + s.dice.range(-11.0, 11.0); q = s.go(flap, Dof::RX, q, 0.06, v, Ease::Line); }
        s.go(flap, Dof::RX, t + long + 0.05, 0.20, if i + 1 < times.len() { 20.0 } else { 0.0 }, Ease::Hit);
        s.sound(t + 0.10, "arm.mill.hooter", mouth, 1.0, if begins { 1.12 } else { 0.92 });
        s.hum(t + 0.1, *long, "arm.on.mill.roar", mouth, 0.7, if begins { 1.5 } else { 1.2 });
        s.fx(t + 0.1, long + 0.2, Fx::Steam, mouth, [-0.35, 0.15, -1.0], 1.0);
        s.cue(t + 0.12, What::Jolt(0.05));
        // the light shrinks with every pull
        s.lamp(0, t + 0.05, 0.15, 0.45);
        s.lamp(1, t + 0.05, 0.15, 0.40);
        s.lamp(0, t + long, 0.4, 1.0);
        s.lamp(1, t + long, 0.4, 1.0);
        for r in 0..ROWS { for k in 0..COLS { let b = c.d(r, k); let was = s.now(b, Dof::RX, t); let e = s.dice.range(3.0, 9.0) * s.dice.sign(); s.go(b, Dof::RX, t + 0.1, 0.08, was + e, Ease::Line); s.go(b, Dof::RX, t + 0.1 + long * 0.5, 0.08, was - e, Ease::Line); s.go(b, Dof::RX, t + long, 0.12, was, Ease::Soft); } }
        t += long + 0.45;
    }
    c.left.t = c.left.t.max(t - 0.2);
    s.open(&c.left, 0.8, 0.2, Ease::Out);
    s.wait(&mut c.left, 0.15);
    // ---- and it listens to how the house takes it
    let tip = c.near([0.10, 1.86, 0.02]);
    c.looks(s, t - 0.3, 0.7, tip, Spot::at([2.4, 0.6, -2.6]), false, Ease::Soft);
    s.sound(t + 0.2, "arm.mill.far.door", Spot::at([2.6, 1.5, 0.2]), 0.8, 1.0);
    s.sound(t + 0.8, if begins { "arm.mill.far.chain" } else { "arm.mill.far.groan" }, Spot::at([2.6, 1.5, 0.2]), 0.8, 1.0);
    // the floors report: one lid after another
    for i in 0..5 { let q = t + 0.5 + 0.2 * i as f32; s.go(c.b(LIDS[i]), Dof::RX, q, 0.12, 60.0, Ease::Snap); c.drops(s, i, q + 0.3); }
    for r in 0..ROWS { let q = t + 0.5 + 0.13 * r as f32; if begins { c.dark(s, r, q); c.lit(s, r, q + 0.25); } else { c.blinks(s, r, q, 0.8); } }
    { let at = c.by([0.36, DESK + 0.03, 0.16]); s.to(&mut c.right, at, 0.5, Ease::Soft) }
    c.rests(s, t + 1.4) + 0.3
}

/// One lever, and a floor stands. Its row on the wall has gone dark before the lever has stopped trembling.
fn stop(s: &mut Score, c: &mut Clerk, j: &Job) -> f32 {
    let r = (j.place as usize).min(ROWS - 1);
    let on = j.kind == 1;
    let (lever, blind) = (c.b(LEVER[r]), c.b(BLIND[r]));
    s.mine(lever);
    s.set(lever, Dof::RX, if on { 34.0 } else { 0.0 });
    s.set(blind, Dof::Long, if on { 0.0 } else { -1.0 });
    let x = -2.11 - 0.13 * r as f32;
    c.goes(s, 0.0, 0.62, (x + 0.55).max(-1.95), Ease::Snap);
    let grip = Spot::on(lever, [0.0, 0.50, 0.03]);
    s.point(&c.left, Way::dir([-0.3, -1.0, -0.4]), 0.3);
    s.open(&c.left, 0.9, 0.2, Ease::Soft);
    c.left.t = 0.05;
    let tip = c.near([-0.12, 1.86, 0.22]);
    c.looks(s, 0.05, 0.55, tip, Spot::at([x, 1.35, 0.34]), false, Ease::Snap);
    { let at = c.by([0.36, DESK + 0.03, 0.16]); s.to(&mut c.right, at, 0.5, Ease::Soft) }
    s.to(&mut c.left, grip.off([0.0, 0.10, 0.02]), 0.55, Ease::Snap);
    s.to(&mut c.left, grip, 0.12, Ease::Oil);
    s.open(&c.left, 0.05, 0.10, Ease::Hit);
    s.wait(&mut c.left, 0.08);
    let t = c.left.t;
    let e = s.go(lever, Dof::RX, t, 0.20, if on { 0.0 } else { 34.0 }, Ease::Hit);
    s.to(&mut c.left, grip, 0.22, Ease::Line);
    s.sound(t, "arm.mill.unlatch", grip, 0.7, 1.0);
    s.sound(e, if on { "arm.mill.breaker_on" } else { "arm.mill.breaker_off" }, grip, 1.0, 1.0);
    s.cue(e, What::Jolt(0.04));
    s.fx(e, 0.18, Fx::Crackle, Spot::at([x, 1.05, 0.34]), [0.0, 1.0, 0.0], 0.4);
    s.deed(e, Deed::Serve(5));
    s.say(e + 0.15, Voice::Head, if on { "goes_on" } else { "stops" });
    if on {
        for (q, long, v) in [(0.10, 0.12, -0.55), (0.24, 0.08, -0.35), (0.36, 0.20, -1.0)] { s.go(blind, Dof::Long, e + q, long, v, Ease::Soft); }
        s.sound(e + 0.1, "arm.mill.wind", Spot::At(wheel_at(r, 5).0), 0.6, 1.0);
        c.run(s, e + 0.1, &[(r, e + 0.9)], 0.02, true);
        c.silent(s, r, e + 0.8);
    } else {
        // (the wheels of that row run down, each as far as it still has it in it)
        c.dark(s, r, e + 0.03);
        for q in 0..COLS { let b = c.d(r, q); let far = s.dice.int(2, 5) as f32; s.go(b, Dof::RX, e, 0.5 + 0.12 * far, FIFTH * far, Ease::Out); }
        s.sound(e + 0.25, "arm.mill.stop", Spot::At(wheel_at(r, 6).0), 0.7, 1.0);
    }
    s.open(&c.left, 0.9, 0.12, Ease::Out);
    let tip = c.near([0.0, 1.96, 0.04]);
    c.looks(s, e + 0.1, 0.45, tip, c.you(), false, Ease::Snap);
    c.rests(s, e + 0.75) + 0.1
}

/// What is said there. Whoever keeps the books is polite to figures, and to people as if they were figures.
pub const LINES: &[Line] = &[
    Line { who: Voice::Head, about: "name", temper: Temper::Any, text: "The name, please. Slowly. One letter after another." },
    Line { who: Voice::Head, about: "name", temper: Temper::Exact, text: "Name. Day of delivery. What they were to you. In that order." },
    Line { who: Voice::Head, about: "name", temper: Temper::Fond, text: "You are looking for somebody. Of course you are. Write it down here, as nicely as you can." },
    Line { who: Voice::Head, about: "name", temper: Temper::Sour, text: "Another one who wants to know. Name." },
    Line { who: Voice::Head, about: "again", temper: Temper::Any, text: "Is that an N or an H? I ask because we have both, and one of them is finished." },
    Line { who: Voice::Head, about: "again", temper: Temper::Soft, text: "Your hand is shaking. Never mind. I can read it." },
    Line { who: Voice::Head, about: "runs", temper: Temper::Any, text: "One moment. It is only seven floors." },
    Line { who: Voice::Head, about: "runs", temper: Temper::Exact, text: "Every light that goes out is a floor where they are not. Watch the lights." },
    Line { who: Voice::Head, about: "asked", temper: Temper::Any, text: "Records. Have you got this one with you? ... No, look. Turn the face to the lamp." },
    Line { who: Voice::Head, about: "asked", temper: Temper::Sour, text: "Records. I can hear that you are busy. Is this one still with you?" },
    Line { who: Voice::Head, about: "found", temper: Temper::Any, text: "There. The floor that is still lit. Awake, it says, and complete, up to a point." },
    Line { who: Voice::Head, about: "found", temper: Temper::Exact, text: "Found. Entered at ten past nine, next due in the hour. You may still be in time." },
    Line { who: Voice::Head, about: "found", temper: Temper::Fond, text: "Here we are. A good picture, isn't it? They all look up when the flash goes." },
    Line { who: Voice::Head, about: "several", temper: Temper::Any, text: "In three places. I can tell you where the head is. That is the part people mean." },
    Line { who: Voice::Head, about: "late", temper: Temper::Any, text: "I am sorry. The line was closed at ten past four. It comes to thirty-one kilos. It agrees." },
    Line { who: Voice::Head, about: "late", temper: Temper::Soft, text: "No. This afternoon. If you had come before the hooter... but one always thinks that." },
    Line { who: Voice::Head, about: "none", temper: Temper::Any, text: "We have nobody of that name. I'll write it down all the same. In case." },
    Line { who: Voice::Head, about: "none", temper: Temper::Exact, text: "Nobody. But the name is with us now, and we never strike one out." },
    Line { who: Voice::Head, about: "price", temper: Temper::Any, text: "What it costs is on the strip. After the hooter it costs something else." },
    Line { who: Voice::Head, about: "close", temper: Temper::Any, text: "We are closing the books. Kilos in, kilos out. Nobody goes before it agrees." },
    Line { who: Voice::Head, about: "close", temper: Temper::Fond, text: "This is the best hour of the day. Everything comes to nothing. Listen." },
    Line { who: Voice::Head, about: "differs", temper: Temper::Any, text: "One. There is one too few. There is never one too few." },
    Line { who: Voice::Head, about: "once_more", temper: Temper::Any, text: "Once more. It will have been the wheel." },
    Line { who: Voice::Head, about: "made_up", temper: Temper::Any, text: "The next one on the rail was an A. Now it is a B. So. Nobody is missing." },
    Line { who: Voice::Head, about: "made_up", temper: Temper::Soft, text: "Somebody will be a B who was an A. They won't be told. It would only upset them." },
    Line { who: Voice::Head, about: "agrees", temper: Temper::Any, text: "It agrees. It has agreed every night for nineteen years." },
    Line { who: Voice::Head, about: "more", temper: Temper::Any, text: "More is due tonight. Would you tell them below? They take it better from a pipe." },
    Line { who: Voice::Head, about: "more", temper: Temper::Exact, text: "Due: up. It is a figure. It has nothing against anybody." },
    Line { who: Voice::Head, about: "less", temper: Temper::Any, text: "A little less is due. Those who hang longest may thank whoever that was." },
    Line { who: Voice::Head, about: "form", temper: Temper::Any, text: "Form nine, in triplicate. You may object now. Speak clearly; it has a long way to come." },
    Line { who: Voice::Head, about: "slowly", temper: Temper::Any, text: "Slower, please. I have lost a word. You said that you had never what?" },
    Line { who: Voice::Head, about: "slowly", temper: Temper::Exact, text: "Not so close to the pipe. Crying does not come out on the third copy." },
    Line { who: Voice::Head, about: "spell", temper: Temper::Any, text: "Would you spell that? No, the other word. The one you keep saying." },
    Line { who: Voice::Head, about: "noted", temper: Temper::Any, text: "Eleven years of service. That is noted. It is not a reason, but it is noted." },
    Line { who: Voice::Head, about: "refused", temper: Temper::Any, text: "Refused. You may object to that as well. It is the same form." },
    Line { who: Voice::Head, about: "refused", temper: Temper::Soft, text: "It has been refused. I typed all of it. I want you to know that I typed all of it." },
    Line { who: Voice::Head, about: "granted", temper: Temper::Any, text: "Granted. For two days. I had to take the paper off the stamp." },
    Line { who: Voice::Head, about: "over", temper: Temper::Any, text: "It is time. Whatever you have in your hands, put it down where you found it." },
    Line { who: Voice::Head, about: "begins", temper: Temper::Any, text: "It is time. Good morning to all floors. We begin with those who are left over." },
    Line { who: Voice::Head, about: "stops", temper: Temper::Any, text: "That floor stands still. Whoever was in the middle of something stays in the middle of it." },
    Line { who: Voice::Head, about: "goes_on", temper: Temper::Any, text: "And on again. Nobody has missed anything." },
    Line { who: Voice::Victim, about: "appeal", temper: Temper::Any, text: "Hello? Is somebody there? I want to say that it's a mistake. I was only brought in to be cleaned." },
    Line { who: Voice::Victim, about: "appeal", temper: Temper::Proud, text: "I object. I am told that one can. Then I object. Have you written that down?" },
    Line { who: Voice::Victim, about: "appeal", temper: Temper::Pleads, text: "Please, are you a person? It doesn't matter. Please listen, whatever you are." },
    Line { who: Voice::Victim, about: "years", temper: Temper::Any, text: "I've worked every day. I can work now. If somebody lets my arms down I can show you." },
    Line { who: Voice::Victim, about: "years", temper: Temper::Bargains, text: "I'd do nights. I'd do anybody's nights. I don't need to be let out, only down." },
    Line { who: Voice::Victim, about: "speaks", temper: Temper::Any, text: "There's a child who thinks I'm coming back on Thursday. I said Thursday. It's written on the door." },
    Line { who: Voice::Victim, about: "speaks", temper: Temper::Warns, text: "There are nineteen of us on this rail. I'm to say all the names. Have you got enough paper?" },
    Line { who: Voice::Victim, about: "please", temper: Temper::Any, text: "I don't know what else to say. What do the others say? What did they say when it worked?" },
    Line { who: Voice::Victim, about: "please", temper: Temper::Numb, text: "That's all. It isn't much, is it. I thought it would be more when I got to say it." },
    Line { who: Voice::Victim, about: "is_refused", temper: Temper::Any, text: "Thank you. Thank you for writing it down." },
    Line { who: Voice::Victim, about: "is_refused", temper: Temper::Fights, text: "Then come down here and say it! Come down here and say it to my face!" },
    Line { who: Voice::Victim, about: "is_granted", temper: Temper::Any, text: "Would you say that again? Only the one word. I'd like the others to hear it." },
];
