//! The interview. A wall of drawers up to the roof, all of them shut but one; over it a board on which the question stands; and behind a desk, with a typewriter for a chest, somebody whose
//! ribs are the types. It wears a green shade over its eyes. There is a chair before the desk, and whoever is asked in is let down to a hand's breadth above it, and asked to sit. A lamp on
//! a long neck does the rest. (-7 or -28; runs it: head, the Registrar)
//!
//! `out.0`: the rail; `out.1`: the third copy, into the slot. `neck.0`: the Registrar. They look at the desk: whoever stands to the right of it has their face, and whoever stands to the left
//! their back, and past it the drawers and two small lights.

use super::*;
use crate::body::{Part, J};
use crate::dice::{mix, stir};
use crate::kit::{Id, F, P3};
use crate::arm::{Make as Look, Size, Tool};
use crate::paint::{shine, Stuff, Tile, Weave};
use crate::rig::{Arm, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Mat3, Quat};
use std::f32::consts::{PI, TAU};

pub const MAKE: Make = Make {
    id: "interview",
    name: "the interview",
    sort: Sort::Station,
    room: [6.4, 5.0, 5.8],
    options: &[
        Choice { id: "particulars", name: "Particulars", about: "Name, number, last address, as fast as they speak.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "else", name: "Who else", about: "Who else is at home, who ran, where to.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "skills", name: "What can it do", about: "A sum, seven figures backwards, a song.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "sane", name: "The same question", about: "One question, nine times, until the answer is another.", takes: takes::BODY | takes::TRUNK },
        Choice { id: "statement", name: "A statement", about: "All they have to say, in triplicate, read back to them.", takes: takes::BODY | takes::TRUNK },
    ],
    build,
    habit,
    score,
    view: [2.05, -16.0, 5.0, 7.8],
};
pub const LINES: &[Line] = &[];

/// Where the desk stands, and which way whoever sits behind it looks: half to the gallery, half to whoever hangs there.
const DESK: P3 = [-1.74, 0.0, 0.42];
const YAW: f32 = -50.0;
/// A place on the desk, in the room.
fn there(p: P3) -> Vec3 {
    Quat::from_rotation_y(YAW.to_radians()) * Vec3::from(p) + Vec3::from(DESK)
}
/// How far to the side of the dock they are drawn, so that there is room for a desk; and which way they look then.
const ASIDE: f32 = 0.46;
const LOOKS: f32 = 82.0;
/// The wall: where its drawers begin, from the left of whoever stands before it down; how large each is; how many.
const WALL: P3 = [1.80, 4.46, 2.16];
const CELL: [f32; 2] = [0.4375, 0.34375];
const CELLS: [i32; 2] = [11, 12];
/// Those of them that open: which column, which row.
const OPENS: [[i32; 2]; 13] = [[0, 3], [1, 6], [2, 4], [2, 8], [3, 2], [4, 7], [5, 5], [6, 3], [7, 6], [8, 2], [8, 8], [9, 4], [10, 6]];
const DRAWER: [&str; 13] = ["drawer0", "drawer1", "drawer2", "drawer3", "drawer4", "drawer5", "drawer6", "drawer7", "drawer8", "drawer9", "drawer10", "drawer11", "drawer12"];
/// The one that comes right out to them: where it is in the wall, and how far that is.
const FAR: P3 = [-0.26, 1.86, WALL[2]];
const COMES: f32 = 2.92;
/// Where the types strike, on the desk.
const NIP: P3 = [0.0, 1.27, -0.47];
const BARS: usize = 14;
const BAR: [&str; BARS] = ["type0", "type1", "type2", "type3", "type4", "type5", "type6", "type7", "type8", "type9", "type10", "type11", "type12", "type13"];
/// The neck of the lamp, and where it stands.
const GOOSE: f32 = 2.35;
const STANDS: P3 = [-0.90, 0.95, -0.80];
const SHADE: f32 = 0.27;
/// What can stand on the board.
const ASK: [&str; 16] = ["NEXT", "NAME?", "ADDRESS?", "WHO ELSE?", "WHERE TO?", "WHOSE IS IT", "TWICE 17?", "BACKWARDS", "A SONG", "WHO ARE YOU", "GO ON", "SIGN HERE", "SHELF", "FITTING", "STAFF", "FIRE"];
const FLAP: [&str; 16] = ["ask0", "ask1", "ask2", "ask3", "ask4", "ask5", "ask6", "ask7", "ask8", "ask9", "ask10", "ask11", "ask12", "ask13", "ask14", "ask15"];
/// What lies in the long drawer.
const THING: [&str; 5] = ["thing.glove", "thing.glasses", "thing.key", "thing.picture", "thing.form"];
const COPY: [&str; 3] = ["copy.white", "copy.yellow", "copy.pink"];
const BEAD: [&str; 9] = ["bead.a", "bead.b", "bead.c", "bead.d", "bead.e", "bead.f", "bead.g", "bead.h", "bead.i"];

struct Dress { bone: Stuff, brass: Stuff, tin: Stuff, paper: Stuff, iron: Stuff, hide: Stuff, light: [f32; 3], bulb: Stuff, letters: [u8; 4], ink: u32 }
fn dress(s: &Spec) -> Dress {
    let black = s.house == 1;
    Dress {
        bone: if black { S::BLACK_IRON.polish(0.6) } else { S::BONE },
        brass: if black { S::STEEL } else { S::BRASS },
        tin: if black { S::PLATE_DARK.weave(Weave::Enamel).polish(0.6) } else { S::ENAMEL_GREEN },
        paper: S::SHELL.into(S::BONE.ramp, 0.16, 8.0).run(0.05).polish(0.05),
        iron: S::BLACK_IRON.polish(0.6).rust(0.08, 6.0),
        hide: if black { S::RUBBER } else { S::HIDE.dyed(0x4A2A20, 0.6) },
        light: if black { [0.78, 0.92, 1.10] } else { [1.25, 1.02, 0.62] },
        bulb: if black { S::LAMP_COLD.lit(1.2) } else { S::LAMP_AMBER.dyed(0xFFF2D0, 0.7).lit(1.25) },
        letters: if black { [190, 226, 255, shine(0.75)] } else { [255, 186, 74, shine(0.75)] },
        ink: if black { 0x8FB0C4 } else { 0xD8C890 },
    }
}

fn build(k: &mut Bench, s: &Spec) {
    let z = dress(s);
    idle::build(k);
    k.bone("lamp.at", [0.0, 1.5, -1.4]);
    k.bone("lamp.to", [0.0, 1.5, -0.8]);
    wall(k, s, &z);
    board(k, &z);
    door(k, s, &z);
    let x = Affine3A::from_rotation_translation(Quat::from_rotation_y(YAW.to_radians()), DESK.into());
    k.within(x, |k| { desk(k, s, &z); registrar(k, s, &z); typewriter(k, s, &z); goose(k, s, &z); });
    chair(k, s, &z);
    copies(k, &z);
    k.block([DESK[0] - 0.1, 0.0, DESK[2]], [1.7, 1.2, 1.9]);
    k.block([(WALL[0] + WALL[0] - CELL[0] * CELLS[0] as f32) * 0.5, 0.0, 2.45], [CELL[0] * CELLS[0] as f32, 5.0, 0.6]);
    k.block([ASIDE, 0.0, dock::DOCK[2]], [0.6, 0.9, 0.6]);
    let slot = there([0.52, 0.66, -1.06]);
    let way = Quat::from_rotation_y(YAW.to_radians()) * Vec3::Z;
    k.socket("out.1", slot.into(), way.into());
    dock::build(k, s);
}

// ------------------------------------------------------------------------------------------------ the wall

fn cell(i: i32, j: i32) -> Vec3 {
    Vec3::new(WALL[0] - CELL[0] * (i as f32 + 0.5), WALL[1] - CELL[1] * (j as f32 + 0.5), WALL[2])
}
/// Eleven drawers beside one another and twelve over one another, painted on; those that open stand out from it by a finger. Bones run up between them.
fn wall(k: &mut Bench, s: &Spec, z: &Dress) {
    let (w, h) = (CELL[0] * CELLS[0] as f32, CELL[1] * CELLS[1] as f32);
    let (x, y) = (WALL[0] - w * 0.5, WALL[1] - h * 0.5);
    let label = if s.house == 1 { [120, 140, 150, 255] } else { [206, 196, 160, 255] };
    let pull = if s.house == 1 { [150, 156, 162, 255] } else { [186, 146, 70, 255] };
    k.cube([x, y, WALL[2] + 0.14], [w, h, 0.28], z.tin.rust(0.10, 7.0)).draw(F::Front, |t, d| for j in 0..CELLS[1] { for i in 0..CELLS[0] {
        // (the front is painted from its left, and that is where they are counted from)
        let (u, v) = (i * 14, j * 11);
        for n in 0..14 { t.lift(u + n, v, 1.6); t.put(u + n, v + 10, [14, 16, 14, 255]); }
        for n in 0..11 { t.put(u + 13, v + n, [14, 16, 14, 255]); t.lift(u, v + n, 0.8); }
        // one is missing, and there is something in the dark behind it
        if d.chance(0.035) { t.rect(u + 1, v + 1, 12, 9, [8, 8, 9, 255]); continue; }
        t.rect(u + 4, v + 3, 5, 2, if d.chance(0.06) { [150, 40, 28, 255] } else { label });
        t.rect(u + 5, v + 6, 3, 1, pull);
        t.lift(u + 6, v + 6, 1.5);
        t.rect(u + 5, v + 7, 3, 1, [18, 18, 16, 255]);
    } });
    k.stand([x, 0.0, WALL[2] + 0.12], [w + 0.10, WALL[1] - h + 0.02, 0.36], S::PLATE_DARK);
    // ---- what holds it: four long bones, and a backbone along the top, that looks down
    for (n, i) in [0.0f32, 3.0, 8.0, 11.0].into_iter().enumerate() {
        let q = WALL[0] - CELL[0] * i;
        let r = [0.085, 0.052, 0.056, 0.090][n];
        k.gut(&[(Vec3::new(q, 0.02, WALL[2] - 0.05), r * 1.9), (Vec3::new(q, 0.45, WALL[2] - 0.04), r), (Vec3::new(q, 2.3, WALL[2] - 0.035), r * 0.72), (Vec3::new(q, 4.1, WALL[2] - 0.07), r * 1.05), (Vec3::new(q, 4.62, WALL[2] - 0.20), r * 1.7)], 7, if s.variant == 1 && n == 2 { S::RUSTED } else { z.bone });
    }
    k.spine(&[[WALL[0] + 0.25, 4.62, WALL[2] - 0.10], [x + 0.6, 4.80, WALL[2] - 0.16], [x - 0.9, 4.80, WALL[2] - 0.16], [WALL[0] - w - 0.20, 4.60, WALL[2] - 0.10]], [0.0, 0.7, -0.7], 0.34, 0.30, z.bone);
    // ---- the drawers that open. There are cards in all of them, one behind the other, and most have a corner turned down
    for (n, [i, j]) in OPENS.into_iter().enumerate() {
        let c = cell(i, j);
        k.part(DRAWER[n], [c.x, c.y, c.z - 0.012], |k| {
            k.cube([0.0, 0.0, 0.0], [CELL[0] - 0.035, CELL[1] - 0.035, 0.028], z.tin).panel(F::Front, 0.02);
            k.cube([0.0, 0.055, -0.018], [0.16, 0.070, 0.012], z.brass);
            k.cube([0.0, 0.055, -0.025], [0.125, 0.042, 0.008], if n % 5 == 2 { S::ENAMEL_RED } else { z.paper });
            k.gut(&[(Vec3::new(-0.055, -0.035, -0.010), 0.011), (Vec3::new(-0.035, -0.060, -0.045), 0.013), (Vec3::new(0.035, -0.060, -0.045), 0.013), (Vec3::new(0.055, -0.035, -0.010), 0.011)], 5, z.brass);
            k.cube([0.0, -0.03, 0.27], [CELL[0] - 0.09, 0.215, 0.52], z.tin.lit(0.7)).clad(F::Top, S::OIL.polish(0.1));
            for q in 0..5 { let deg = if q == n % 5 { -26.0 } else { -7.0 }; k.cube_r([0.012 * ((q * 3 + n) % 3) as f32 - 0.012, 0.085 + if q == n % 5 { 0.035 } else { 0.0 }, 0.08 + 0.095 * q as f32], [CELL[0] - 0.13, 0.075, 0.012], [deg, 0.0, 0.0], z.paper); }
        });
    }
    // ---- the one that comes right out: a box as long as it has to be, and at its end a tray lined with felt
    k.part_r("long.box", [FAR[0], FAR[1] - 0.05, FAR[2] - 0.01], [-90.0, 0.0, 0.0], |k| { k.stand([0.0, 0.0, 0.0], [0.335, COMES, 0.165], z.tin.lit(0.85)).draw(F::Back, |t, d| for v in 0..t.h { let c = match (v + d.int(0, 1)) % 4 { 0 => [214, 206, 182, 255], 1 => [168, 158, 130, 255], _ => [28, 26, 24, 255] }; for u in 1..t.w - 1 { t.put(u, v, c); } }); });
    let end = k.part("long.end", FAR, |k| {
        k.cube([0.0, -0.045, 0.0], [0.395, 0.29, 0.030], z.tin).panel(F::Front, 0.02);
        k.cube([0.0, 0.0, -0.020], [0.16, 0.060, 0.012], z.brass);
        k.stand([0.0, 0.045, 0.16], [0.36, 0.030, 0.30], z.brass).inlay(F::Top, 0.03, S::HIDE.dyed(0x243C2C, 0.9).lit(0.7));
    });
    k.on(end, |k| things(k, z));
}
/// Whose they were is written on the back.
fn things(k: &mut Bench, z: &Dress) {
    let at = [0.0f32, 0.080, 0.16];
    k.part(THING[0], at, |k| {
        let m = S::HIDE.lit(1.45);
        k.loft(&[([0.0, 0.0, 0.13], [0.115, 0.050], 2.6), ([0.0, 0.02, 0.05], [0.125, 0.062], 2.6), ([0.0, 0.045, -0.03], [0.140, 0.060], 2.8)], [0.0, 0.2, -1.0], 8, m);
        for i in 0..4 { let x = -0.052 + 0.035 * i as f32; k.gut(&[(Vec3::new(x, 0.045, -0.03), 0.018), (Vec3::new(x * 1.15, 0.075, -0.09), 0.016), (Vec3::new(x * 1.2, 0.060 + 0.012 * (i % 2) as f32, -0.145), 0.012)], 5, m); }
        k.gut(&[(Vec3::new(0.055, 0.02, 0.03), 0.019), (Vec3::new(0.105, 0.045, -0.02), 0.015)], 5, m);
        k.cube([-0.02, 0.055, 0.06], [0.05, 0.02, 0.05], S::ENAMEL_RED.lit(1.3));
    });
    k.part(THING[1], at, |k| {
        for x in [-0.062f32, 0.062] {
            let p: Vec<P3> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; [x + a.cos() * 0.048, 0.055 + a.sin() * 0.042, -0.04] }).collect();
            k.pipe(&p, 0.0065, 4, S::STEEL);
            k.beam([x * 1.75, 0.065, -0.04], [x * 1.65, 0.030, 0.12], 0.008, 0.008, S::STEEL);
        }
        k.beam([-0.016, 0.062, -0.04], [0.016, 0.062, -0.04], 0.010, 0.010, S::STEEL);
        // (one of the glasses is still in it)
        k.lathe([0.062, 0.055, -0.043], [0.0, 0.0, 1.0], &[[0.043, 0.0], [0.040, 0.006]], 10, S::GLASS.lit(1.8));
    });
    k.part(THING[2], at, |k| {
        let p: Vec<P3> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; [-0.075 + a.cos() * 0.036, 0.022, a.sin() * 0.036] }).collect();
        k.pipe(&p, 0.010, 4, z.brass);
        k.tube([-0.040, 0.022, 0.0], [0.105, 0.022, 0.0], 0.010, 5, z.brass);
        for x in [0.070f32, 0.095] { k.cube([x, 0.022, 0.026], [0.014, 0.012, 0.045], z.brass); }
        k.cube_r([-0.120, 0.010, 0.075], [0.075, 0.008, 0.050], [0.0, 30.0, 0.0], z.paper);
    });
    // ---- a picture, that stands: two of them on a step, squinting
    k.part(THING[3], at, |k| {
        k.cube_r([0.0, 0.105, 0.02], [0.22, 0.25, 0.014], [-14.0, 0.0, 0.0], S::SHELL.lit(0.95).rust(0.0, 4.0)).draw(F::Front, |t, _| {
            let (dim, mid, pale) = ([92, 82, 66, 255], [140, 126, 100, 255], [196, 184, 156, 255]);
            t.rect(1, 1, t.w - 2, t.h - 2, mid);
            t.rect(1, t.h - 3, t.w - 2, 2, dim);
            for (x, h) in [(2, 4), (4, 5)] { t.rect(x, t.h - 2 - h, 1, h - 1, dim); t.put(x, t.h - 2 - h, pale); }
        });
        k.beam([0.0, 0.02, 0.10], [0.0, 0.16, 0.05], 0.02, 0.012, S::IRON);
    });
    k.part(THING[4], at, |k| {
        k.cube([0.0, 0.004, -0.01], [0.24, 0.008, 0.30], z.paper).draw(F::Top, |t, _| for v in (1..t.h - 1).step_by(2) { for u in 1..t.w - 1 - (v % 3) { t.put(u, v, [120, 112, 100, 255]); } });
        k.tube([0.145, 0.014, -0.10], [0.145, 0.014, 0.08], 0.009, 5, z.iron);
    });
}

/// The board: a black box with one line in it, and that is the question. Nine beads along its lower edge.
fn board(k: &mut Bench, z: &Dress) {
    let at = [0.02f32, 3.62f32, WALL[2] - 0.30];
    k.cube([at[0], at[1], at[2] + 0.09], [3.06, 0.58, 0.12], z.iron).panel(F::Front, 0.03);
    for x in [-1.40f32, 1.40] { k.gut(&[(Vec3::new(at[0] + x, at[1] + 0.20, at[2] + 0.12), 0.040), (Vec3::new(at[0] + x, at[1] + 0.52, at[2] + 0.20), 0.034), (Vec3::new(at[0] + x * 0.96, 4.72, WALL[2] - 0.14), 0.046)], 6, z.bone); }
    for (n, w) in ASK.into_iter().enumerate() {
        k.part(FLAP[n], [at[0], at[1] + 0.19, at[2] + 0.024 - 0.0006 * n as f32], |k| { k.cube([0.0, -0.18, 0.0], [2.86, 0.38, 0.010], S::OIL.polish(0.2)).draw(F::Front, |t, _| t.write((t.w - w.chars().count() as i32 * 8 + 2) / 2, (t.h - 10) / 2, w, 2, z.letters)); });
    }
    for (i, b) in BEAD.into_iter().enumerate() { k.part(b, [at[0] + 0.60 - 0.15 * i as f32, at[1] - 0.245, at[2] + 0.020], |k| { k.cube([0.0; 3], [0.055, 0.038, 0.030], z.bulb); }); }
}

/// A door in the corner with a pane that one cannot see through. There is somebody behind it, who sits and waits until something comes up the tube.
fn door(k: &mut Bench, s: &Spec, z: &Dress) {
    let (x, f) = (2.56f32, WALL[2]);
    for dx in [-0.42f32, 0.42] { k.cube([x + dx, 1.16, f - 0.02], [0.18, 2.32, 0.14], z.tin); }
    k.cube([x, 2.34, f - 0.02], [1.02, 0.18, 0.14], z.tin);
    k.cube([x, 0.52, f - 0.015], [0.68, 1.04, 0.12], z.tin).panel(F::Front, 0.05);
    k.cube([x, 0.86, f - 0.080], [0.42, 0.13, 0.014], z.brass).sign(F::Front, "OUT", 1, 0x1C1410);
    k.gut(&[(Vec3::new(x + 0.27, 1.00, f - 0.07), 0.018), (Vec3::new(x + 0.27, 1.01, f - 0.13), 0.026), (Vec3::new(x + 0.19, 1.01, f - 0.13), 0.018)], 6, z.brass);
    k.part("pane", [x, 1.64, f + 0.065], |k| { k.cube([0.0, 0.0, 0.0], [0.70, 1.26, 0.02], if s.house == 1 { S::LAMP_COLD.lit(0.92).polish(0.8) } else { S::LAMP_AMBER.dyed(0xE8DCA8, 0.75).lit(1.05).polish(0.8) }); k.lamp([0.0, 0.1, -0.55], if s.house == 1 { [0.45, 0.65, 0.85] } else { [0.85, 0.70, 0.42] }, 2.6); });
    let dark = S::OIL.lit(0.7).polish(0.0);
    // (a shadow is flat: a head, shoulders, and an arm that takes a hat from its nail)
    let sh = k.part("shade", [x + 0.02, 1.06, f + 0.040], |k| { k.plate([0.0, 0.0, 0.0], &[[-0.20, 0.0], [0.20, 0.0], [0.215, 0.26], [0.17, 0.38], [0.055, 0.44], [0.050, 0.50], [0.092, 0.56], [0.098, 0.66], [0.050, 0.74], [-0.050, 0.74], [-0.098, 0.66], [-0.092, 0.56], [-0.050, 0.50], [-0.055, 0.44], [-0.17, 0.38], [-0.215, 0.26]], 0.006, dark); });
    k.on(sh, |k| {
        k.part("shade.arm", [0.175, 0.34, -0.004], |k| { k.plate([0.0, -0.17, 0.0], &[[-0.045, 0.19], [0.045, 0.19], [0.050, -0.14], [0.030, -0.22], [-0.030, -0.22], [-0.042, -0.14]], 0.006, dark); });
    });
    k.part("shade.hat", [x - 0.22, 2.02, f + 0.032], |k| { k.plate([0.0, 0.0, 0.0], &[[-0.165, 0.0], [0.165, 0.0], [0.155, 0.030], [0.100, 0.042], [0.088, 0.135], [-0.075, 0.150], [-0.100, 0.042], [-0.155, 0.030]], 0.006, dark); });
}

// ------------------------------------------------------------------------------------------------ the desk, and who sits behind it (measured from its middle, its front at -z)

fn desk(k: &mut Bench, s: &Spec, z: &Dress) {
    k.cube([0.0, 0.905, -0.52], [2.20, 0.07, 1.06], z.tin).inlay(F::Top, 0.09, z.hide).band(F::Sides, 0.0, 0.035, z.brass);
    for x in [-0.78f32, 0.78] {
        k.stand([x, 0.10, -0.52], [0.52, 0.78, 0.92], z.tin).draw(F::Front, |t, _| for i in 0..3 { let v = 2 + i * 8; t.rect(2, v, t.w - 4, 6, [30, 40, 32, 255]); t.rect(3, v + 1, t.w - 6, 4, t.own(3)); t.rect(t.w / 2 - 1, v + 2, 3, 1, [186, 146, 70, 255]); });
        for (dx, dz) in [(-0.20f32, -0.92f32), (0.20, -0.92), (-0.20, -0.12), (0.20, -0.12)] { k.talon([x + dx, 0.16, dz], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], 0.17, 0.045, z.bone); }
    }
    k.cube([0.0, 0.62, -0.10], [1.10, 0.52, 0.04], z.tin.lit(0.8));
    // ---- the slot under its edge, with teeth in it that are no longer than those of a comb, and a basket below
    k.cube([0.52, 0.80, -1.075], [0.42, 0.13, 0.05], z.brass);
    k.cube([0.52, 0.80, -1.102], [0.31, 0.030, 0.012], S::OIL.polish(0.1));
    for (n, y) in [("teeth.a", 0.822f32), ("teeth.b", 0.778)] { k.part(n, [0.52, y, -1.100], |k| { let up = if n == "teeth.a" { -1.0 } else { 1.0 }; k.teeth([-0.150, 0.0, 0.0], [0.150, 0.0, 0.0], [0.0, up, 0.0], 13, 0.018, S::STEEL); }); }
    k.funnel([0.52, 0.44, -1.17], [0.44, 0.26], [0.52, 0.08, -1.17], [0.32, 0.18], S::GRILLE, S::GRILLE);
    for i in 0..9 { let a = i as f32 * 1.7; k.cube_r([0.52 + a.cos() * 0.10, 0.17 + 0.030 * i as f32, -1.17 + a.sin() * 0.05], [0.012, 0.010, 0.20], [a * 40.0, a * 90.0, 20.0], if i % 3 == 0 { S::ENAMEL_RED.lit(1.8) } else { z.paper }); }
    k.beam([0.52, 0.40, -1.05], [0.52, 0.72, -1.05], 0.05, 0.02, S::IRON);
    // ---- on the left a drum with three needles, that draw whatever it is that they draw
    for x in [0.50f32, 0.98] { k.stand([x, 0.94, -0.80], [0.035, 0.24, 0.16], z.brass); }
    k.part("drum", [0.74, 1.09, -0.80], |k| { k.tube([-0.205, 0.0, 0.0], [0.205, 0.0, 0.0], 0.110, 12, z.paper).draw(F::Skin, |t, d| { for n in 0..3 { let mut x = t.h * (1 + n * 2) / 6; for u in 0..t.w { t.put(u, x, [50, 46, 60, 255]); if d.chance(0.5) { x = (x + d.int(-1, 1)).clamp(1, t.h - 2); } } } }); k.tube([-0.26, 0.0, 0.0], [0.26, 0.0, 0.0], 0.016, 6, S::STEEL); });
    k.tube([0.50, 1.19, -0.64], [0.98, 1.19, -0.64], 0.009, 5, z.brass);
    for (i, x) in [0.61f32, 0.74, 0.87].into_iter().enumerate() { k.part(NEEDLE[i], [x, 1.19, -0.64], |k| { k.beam([0.0, 0.0, 0.0], [0.0, 0.012, -0.135], 0.010, 0.008, S::STEEL); k.cone([0.0, 0.012, -0.135], [0.0, -0.012, -0.150], 0.007, 0.002, 4, S::BLADE); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.020], 0.018, 6, z.brass); }); }
    // ---- on the right four stamps in a row, with a pad
    for (i, c) in [0x4C6755u32, 0x957634, 0x5A6E88, 0x9C2A1C].into_iter().enumerate() { k.part(STAMP[i], [-0.40 - 0.13 * i as f32, 0.945, -0.86], |k| { k.cube([0.0, 0.020, 0.0], [0.090, 0.040, 0.070], S::RUBBER.dyed(c, 1.0).lit(1.5)); k.lathe([0.0, 0.040, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.012, 0.030], [0.026, 0.075], [0.022, 0.100], [0.0, 0.112]], 7, S::HIDE.lit(1.6)); }); }
    k.stand([-0.60, 0.940, -0.70], [0.56, 0.030, 0.13], S::ENAMEL_RED.lit(0.8));
    // ---- and a brass mouth with a lid, from which a tube goes up along the wall, glass as far as one looks
    k.lathe([1.02, 0.92, -0.20], [0.0, 1.0, 0.0], &[[0.100, 0.0], [0.085, 0.05], [0.070, 0.10], [0.070, 0.34], [0.088, 0.36], [0.088, 0.40]], 9, z.brass);
    k.part("lid", [1.02, 1.33, -0.115], |k| { k.lathe([0.0, 0.0, -0.085], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.090, 0.015], [0.030, 0.035]], 9, z.brass); });
    for (y0, y1) in [(1.40f32, 1.43f32), (1.98, 2.01), (2.56, 2.60)] { k.tube([1.02, y0, -0.20], [1.02, y1, -0.20], 0.082, 9, z.brass); }
    for a in 0..3 { let a = a as f32 * 2.1 + 0.5; k.tube([1.02 + a.cos() * 0.072, 1.41, -0.20 + a.sin() * 0.072], [1.02 + a.cos() * 0.072, 2.58, -0.20 + a.sin() * 0.072], 0.010, 4, z.brass); }
    let (a, b) = (Vec3::new(1.02, 2.58, -0.20), Quat::from_rotation_y(-YAW.to_radians()));
    let to = |p: P3| -> P3 { (b * (Vec3::from(p) - Vec3::from(DESK))).into() };
    let up = [a.into(), [1.02, 2.95, -0.20], to([-0.90, 3.35, 1.72]), to([-1.75, 3.95, 1.86]), to([-2.10, 4.75, 1.88]), to([-2.10, 5.70, 1.88])];
    k.pipe(&up, 0.070, 8, if s.house == 1 { S::HOSE } else { S::GULLET });
    k.part("capsule", [1.02, 1.30, -0.20], |k| { k.lathe([0.0, -0.09, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.052, 0.02], [0.052, 0.16], [0.030, 0.18]], 8, z.brass); k.tube([0.0, -0.05, 0.0], [0.0, 0.05, 0.0], 0.0555, 8, z.paper); });
}
const NEEDLE: [&str; 3] = ["needle0", "needle1", "needle2"];
const STAMP: [&str; 4] = ["stamp0", "stamp1", "stamp2", "stamp3"];

/// The Registrar: a backbone that has bent over its work for so long that it has stayed so, a few ribs, two arms with sleeves on them, and a head under a green shade.
fn registrar(k: &mut Bench, s: &Spec, z: &Dress) {
    k.lathe([0.0, 0.0, 0.44], [0.0, 1.0, 0.0], &[[0.34, 0.0], [0.30, 0.05], [0.10, 0.10], [0.075, 0.52], [0.26, 0.58], [0.28, 0.66]], 9, S::BLACK_IRON);
    k.spine(&[[0.0, 0.62, 0.44], [0.0, 1.15, 0.54], [0.0, 1.62, 0.48], [0.0, 1.92, 0.26], [0.0, 2.02, 0.04]], [0.0, 0.1, 1.0], 0.30, 0.17, z.bone);
    k.part("chest", [0.0, 1.20, 0.46], |k| {
        k.ribs([0.0, -0.10, 0.02], [0.0, 0.52, 0.02], [0.0, 0.0, 1.0], 5, 0.78, 0.50, 0.032, z.bone);
        k.both(|k| { k.gut(&[(Vec3::new(0.03, 0.60, 0.02), 0.045), (Vec3::new(0.24, 0.66, -0.06), 0.038), (Vec3::new(0.44, 0.58, -0.22), 0.050)], 6, z.bone); });
    });
    // ---- the head, on a neck that comes forward
    let r = k.part("registrar", [0.0, 2.02, 0.02], |k| { throat::throat_in(k, 0, [0.0, 0.10, -0.10], true, s.house); });
    k.on(r, |k| {
        // the shade over its eyes, on two wires
        k.part("visor", [0.0, 0.43, -0.20], |k| {
            let m = Stuff::new([0x06140C, 0x0C2A18, 0x15502C, 0x238046, 0x4CB870, 0xA8F0BC], Weave::Cast).polish(1.0).run(0.0).glow(0.22).grain(0.3);
            for i in 0..6 { let a = |i: usize| (-62.0 + 20.7 * i as f32).to_radians(); let (p, q) = (a(i), a(i + 1)); let v = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, 0.17 - a.cos() * r); k.quad([v(p, 0.215, 0.015), v(p, 0.375, -0.075), v(q, 0.375, -0.075), v(q, 0.215, 0.015)], None, m); }
        });
        for x in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(x * 0.14, 0.02, 0.06), 0.008), (Vec3::new(x * 0.27, 0.22, 0.04), 0.008), (Vec3::new(x * 0.215, 0.445, -0.02), 0.008), (Vec3::new(x * 0.19, 0.445, -0.13), 0.006)], 4, z.brass); }
    });
    // ---- its arms. The shoulders look out to the side
    k.bare = true;
    for (n, x) in [("left", 1.0f32), ("right", -1.0)] {
        let a = k.arm(n, [x * 0.44, 1.76, 0.22], [0.0, 0.0, -90.0 * x], Size { upper: 0.70, fore: 0.66, heft: 0.080 }, Look::Bone, Tool::Hand(0.205));
        let q = crate::kit::turn([0.0, 0.0, -90.0 * x]).inverse();
        let (p, d) = (Vec3::new(x * 0.40 - x * 0.44, 0.99 - 1.76, -0.62 - 0.22), Vec3::new(-x * 0.10, -0.72, -0.72));
        k.at_home(a, (q * p).into(), (q * d.normalize()).into());
        // a sleeve of black sateen over each, against the ink
        let fore = k.arms[a].fore;
        k.on(fore, |k| { k.lathe([0.0, 0.10, 0.0], [0.0, 1.0, 0.0], &[[0.045, 0.0], [0.066, 0.015], [0.070, 0.14], [0.056, 0.30], [0.050, 0.335], [0.040, 0.345]], 7, S::RUBBER.lit(1.2)); });
    }
    k.bare = false;
}

/// As large as a stove. The roller goes to and fro; what strikes it are ribs, each with a letter at its end. They stand up round it like the feathers of something.
fn typewriter(k: &mut Bench, s: &Spec, z: &Dress) {
    k.taper([0.0, 0.94, -0.46], [1.04, 0.56], [0.0, 1.12, -0.42], [0.92, 0.42], z.iron).band(F::Sides, 0.03, 0.03, z.brass).stencil(F::Front, [0.28, 0.07], "REGISTER", 1, z.ink);
    k.both(|k| { k.taper([0.48, 0.94, -0.46], [0.07, 0.52], [0.48, 1.25, -0.44], [0.05, 0.26], z.iron); });
    k.tube([-0.70, 1.225, -0.40], [0.70, 1.225, -0.40], 0.012, 6, S::STEEL);
    let car = k.part("carriage", [0.0, 1.245, -0.535], |k| {
        k.tube([-0.46, 0.0, 0.0], [0.46, 0.0, 0.0], 0.052, 10, S::RUBBER.lit(1.2));
        for x in [-0.49f32, 0.49] { k.tube([x - 0.03, 0.0, 0.0], [x + 0.03, 0.0, 0.0], 0.068, 9, z.brass); }
        k.beam([-0.46, -0.045, 0.07], [0.46, -0.045, 0.07], 0.05, 0.03, S::STEEL);
        k.gut(&[(Vec3::new(0.50, 0.02, 0.0), 0.010), (Vec3::new(0.60, 0.10, -0.06), 0.009), (Vec3::new(0.64, 0.12, -0.12), 0.016)], 5, S::STEEL);
    });
    k.on(car, |k| {
        // the sheet: it grows
        k.part_r("sheet", [0.0, 0.050, 0.012], [-9.0, 0.0, 0.0], |k| {
            let lines = |t: &mut Tile, d: &mut crate::dice::Dice| for v in (1..t.h - 1).step_by(2) { let e = d.int(t.w / 2, t.w - 2); for u in 1..e { if d.chance(0.82) { t.put(u, v, [92, 86, 88, 255]); } } };
            k.sheet([-0.17, 0.30, 0.0], [0.34, 0.0, 0.0], [0.0, -0.32, 0.0], z.paper).draw(F::Skin, lines);
            k.sheet([-0.17, 0.52, 0.10], [0.34, 0.0, 0.0], [0.0, -0.22, -0.10], z.paper).draw(F::Skin, lines);
        });
    });
    // ---- the ribs. Each turns about its own root until its end is where the letter has to be
    for (i, name) in BAR.into_iter().enumerate() {
        let a = (i as f32 - (BARS as f32 - 1.0) * 0.5) / (BARS as f32 - 1.0) * 2.0 * 1.28;
        let root = Vec3::new(a.sin() * 0.36, 1.13 + 0.05 * a.cos(), -0.13 + 0.10 * a.cos());
        let l = root.distance(NIP.into());
        let r = Vec3::new(a.sin() * 0.95, 0.40 + 0.72 * a.cos(), 0.30 - 0.10 * a.cos()).normalize();
        let g = (Vec3::from(NIP) - root).normalize();
        let x = r.cross(g).normalize_or(Vec3::X);
        let m = Mat3::from_cols(x, r, x.cross(r));
        let was = k.within(Affine3A::from_mat3_translation(m, root), |k| k.bone(name, [0.0; 3]));
        k.on(was, |k| {
            // (it bows out: a rib)
            k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(0.0, l * 0.35, -0.045), 0.015), (Vec3::new(0.0, l * 0.72, -0.035), 0.012), (Vec3::new(0.0, l, 0.0), 0.008)], 5, z.bone);
            k.cube([0.0, l - 0.004, 0.010], [0.030, 0.034, 0.026], S::STEEL);
        });
        k.tube((root - x * 0.022).into(), (root + x * 0.022).into(), 0.017, 5, S::STEEL);
    }
    k.gut(&(0..=8).map(|i| { let a = (i as f32 / 8.0 * 2.0 - 1.0) * 1.34; (Vec3::new(a.sin() * 0.36, 1.115 + 0.05 * a.cos(), -0.12 + 0.10 * a.cos()), 0.026) }).collect::<Vec<_>>(), 6, S::IRON);
    let _ = s;
}
/// How far a rib has to turn to strike, in degrees.
fn stroke(i: usize) -> f32 {
    let a = (i as f32 - (BARS as f32 - 1.0) * 0.5) / (BARS as f32 - 1.0) * 2.0 * 1.28;
    let root = Vec3::new(a.sin() * 0.36, 1.13 + 0.05 * a.cos(), -0.13 + 0.10 * a.cos());
    let r = Vec3::new(a.sin() * 0.95, 0.40 + 0.72 * a.cos(), 0.30 - 0.10 * a.cos()).normalize();
    r.dot((Vec3::from(NIP) - root).normalize()).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The lamp. Its neck is as long as the desk is, twice over; it goes where it likes.
fn goose(k: &mut Bench, s: &Spec, z: &Dress) {
    k.lathe([STANDS[0], STANDS[1] - 0.02, STANDS[2]], [0.0, 1.0, 0.0], &[[0.15, 0.0], [0.14, 0.025], [0.05, 0.05], [0.035, 0.09]], 10, z.brass);
    let foot = k.bone("lamp.foot", [STANDS[0], STANDS[1] + 0.06, STANDS[2]]);
    let part = |k: &mut Bench, on: Id, what: &str| k.on(on, |k| k.bone(what, [0.0; 3]));
    let upper = part(k, foot, "lamp.upper");
    let fore = part(k, upper, "lamp.fore");
    let wrist = part(k, fore, "lamp.wrist");
    let tool = part(k, wrist, "lamp.tool");
    k.strand("goose", (foot, [0.0; 3], [0.0, 1.0, 0.0]), (tool, [0.0, 0.03, 0.0], [0.0, 1.0, 0.0]), GOOSE, 24, 0.026, 6, true, [1.0, 0.10, 0.004], z.brass);
    k.on(tool, |k| {
        k.lathe([0.0, 0.05, 0.0], [0.0, -1.0, 0.0], &[[0.028, 0.0], [0.046, 0.03], [0.046, 0.09], [0.075, 0.12], [0.190, 0.25], [0.205, 0.315]], 11, if s.house == 1 { S::PLATE_DARK.polish(0.8) } else { S::ENAMEL_GREEN.lit(1.15).polish(0.8) });
        k.lathe([0.0, -0.255, 0.0], [0.0, 1.0, 0.0], &[[0.196, 0.0], [0.180, 0.055], [0.070, 0.185], [0.020, 0.20]], 11, S::SHELL.lit(1.05).glow(0.5));
        k.lathe([0.0, -0.10, 0.0], [0.0, -1.0, 0.0], &[[0.026, 0.0], [0.030, 0.04], [0.056, 0.09], [0.046, 0.13], [0.012, 0.15]], 8, z.bulb);
        k.lamp([0.0, -0.34, 0.0], z.light, 3.4);
    });
    k.arms.push(Arm { name: "lamp".into(), foot, upper, fore, wrist, tool, lift: 0.0, lead: 0.0, l1: GOOSE * 0.5, l2: GOOSE * 0.5, l3: SHADE, bend: 1.0, fingers: vec![], home: (Vec3::new(0.62, 0.40, 0.18), Vec3::new(0.25, -1.0, 0.10).normalize()), free: true });
}

/// A chair for whoever is asked. Its seat is as good as new.
fn chair(k: &mut Bench, s: &Spec, z: &Dress) {
    k.part_r("chair", [ASIDE + 0.02, 0.0, dock::DOCK[2]], [0.0, 90.0 - 8.0, 0.0], |k| {
        let wood = if s.house == 1 { S::IRON } else { S::HIDE.lit(1.25) };
        for (x, d) in [(-0.19f32, -0.18f32), (0.19, -0.18), (-0.18, 0.19), (0.18, 0.19)] { k.beam([x * 1.12, 0.0, d * 1.12], [x, 0.44, d], 0.040, 0.040, wood); }
        k.cube([0.0, 0.455, 0.0], [0.45, 0.045, 0.43], wood).inlay(F::Top, 0.045, z.hide);
        for x in [-0.17f32, 0.17] { k.gut(&[(Vec3::new(x, 0.46, 0.20), 0.020), (Vec3::new(x * 1.05, 0.75, 0.25), 0.018), (Vec3::new(x, 1.00, 0.30), 0.016)], 5, wood); }
        for y in [0.70f32, 0.84, 0.97] { k.gut(&[(Vec3::new(-0.18, y, 0.24 + (y - 0.70) * 0.18), 0.013), (Vec3::new(0.0, y + 0.01, 0.275 + (y - 0.70) * 0.18), 0.016), (Vec3::new(0.18, y, 0.24 + (y - 0.70) * 0.18), 0.013)], 5, z.bone); }
    });
}
/// White, yellow, pink. They lie on the desk under everything else until there is something on them.
fn copies(k: &mut Bench, z: &Dress) {
    for (i, m) in [z.paper, S::WARNING.lit(1.35).rust(0.0, 4.0).polish(0.0), S::ENAMEL_RED.dyed(0xE8A0A0, 0.7).lit(2.0).rust(0.0, 4.0).polish(0.0)].into_iter().enumerate() {
        let at = there([-0.05 + 0.02 * i as f32, 0.948 + 0.004 * i as f32, -0.86]);
        k.part(COPY[i], at.into(), |k| { k.cube([0.0; 3], [0.215, 0.006, 0.30], m).draw(F::Ends, |t, d| for v in (1..t.h - 1).step_by(2) { let e = d.int(t.w / 2, t.w - 1); for u in 1..e { t.put(u, v, [96, 82, 84, 255]); } }); });
    }
}
