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
use crate::rig::{Spot, Way};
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
/// Where the third copy goes: in there.
const MOUTH: P3 = [0.36, 1.06, -0.925];
/// Where the lamp stands on the desk, and how long its shade is.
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
    k.within(x, |k| { desk(k, s, &z); registrar(k, s, &z); typewriter(k, s, &z); lamp(k, s, &z); });
    chair(k, s, &z);
    copies(k, &z);
    k.block([DESK[0] - 0.1, 0.0, DESK[2]], [1.7, 1.2, 1.9]);
    k.block([(WALL[0] + WALL[0] - CELL[0] * CELLS[0] as f32) * 0.5, 0.0, 2.45], [CELL[0] * CELLS[0] as f32, 5.0, 0.6]);
    k.block([ASIDE, 0.0, dock::DOCK[2]], [0.6, 0.9, 0.6]);
    let slot = there([MOUTH[0], 0.70, -1.10]);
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
    // ---- a brass mouth at its edge, for whatever is not wanted: two combs in it that go against each other, and what comes out below hangs down before the desk, in ribbons
    let m = MOUTH;
    k.stand([m[0], 0.94, m[2]], [0.36, m[1] - 0.94, 0.17], z.brass).inlay(F::Top, 0.045, S::OIL.polish(0.1));
    for (n, dz) in [("teeth.a", -0.034f32), ("teeth.b", 0.034)] { k.part(n, [m[0], m[1] + 0.004, m[2] + dz], |k| { k.teeth([-0.135, 0.0, 0.0], [0.135, 0.0, 0.0], [0.0, 0.25, if dz < 0.0 { 1.0 } else { -1.0 }], 12, 0.034, S::STEEL); }); }
    k.funnel([m[0], 0.44, -1.17], [0.44, 0.26], [m[0], 0.08, -1.17], [0.32, 0.18], S::GRILLE, S::GRILLE);
    for i in 0..9 { let a = i as f32 * 1.7; k.cube_r([m[0] + a.cos() * 0.10, 0.17 + 0.030 * i as f32, -1.17 + a.sin() * 0.05], [0.012, 0.010, 0.20], [a * 40.0, a * 90.0, 20.0], if i % 3 == 0 { S::ENAMEL_RED.lit(1.8) } else { z.paper }); }
    k.beam([m[0], 0.40, -1.05], [m[0], 0.72, -1.05], 0.05, 0.02, S::IRON);
    k.cube([m[0], 0.88, -1.062], [0.34, 0.10, 0.03], z.brass);
    k.part_r("strips", [m[0], 0.85, -1.085], [180.0, 0.0, 0.0], |k| { for i in 0..8 { let x = -0.125 + 0.036 * i as f32; let l = 0.27 + 0.05 * ((i * 5) % 4) as f32; k.gut(&[(Vec3::new(x, 0.0, 0.0), 0.007), (Vec3::new(x + 0.012, l * 0.5, 0.014 * ((i % 3) as f32 - 1.0)), 0.007), (Vec3::new(x - 0.006, l, 0.01), 0.005)], 4, S::ENAMEL_RED.dyed(0xE8A0A0, 0.7).lit(2.0)); } });
    // ---- on the left a drum with three needles, that draw whatever it is that they draw
    for x in [0.62f32, 1.06] { k.stand([x, 0.94, -0.80], [0.035, 0.24, 0.16], z.brass); }
    k.part("drum", [0.84, 1.09, -0.80], |k| { k.tube([-0.205, 0.0, 0.0], [0.205, 0.0, 0.0], 0.110, 12, z.paper).draw(F::Skin, |t, d| { for n in 0..3 { let mut x = t.h * (1 + n * 2) / 6; for u in 0..t.w { t.put(u, x, [50, 46, 60, 255]); if d.chance(0.5) { x = (x + d.int(-1, 1)).clamp(1, t.h - 2); } } } }); k.tube([-0.26, 0.0, 0.0], [0.26, 0.0, 0.0], 0.016, 6, S::STEEL); });
    k.tube([0.62, 1.19, -0.64], [1.06, 1.19, -0.64], 0.009, 5, z.brass);
    for (i, x) in [0.71f32, 0.84, 0.97].into_iter().enumerate() { k.part(NEEDLE[i], [x, 1.19, -0.64], |k| { k.beam([0.0, 0.0, 0.0], [0.0, 0.012, -0.135], 0.010, 0.008, S::STEEL); k.cone([0.0, 0.012, -0.135], [0.0, -0.012, -0.150], 0.007, 0.002, 4, S::BLADE); k.tube([0.0, 0.0, -0.012], [0.0, 0.0, 0.020], 0.018, 6, z.brass); }); }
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

/// The lamp: a foot as heavy as an anvil, two long bones, and a shade. It goes where it likes.
fn lamp(k: &mut Bench, s: &Spec, z: &Dress) {
    k.lathe([STANDS[0], STANDS[1] - 0.02, STANDS[2]], [0.0, 1.0, 0.0], &[[0.16, 0.0], [0.15, 0.035], [0.06, 0.06], [0.045, 0.09]], 10, z.iron);
    let a = k.arm("lamp", [STANDS[0], STANDS[1] + 0.06, STANDS[2]], [0.0, 30.0, 0.0], Size { upper: 1.16, fore: 1.12, heft: 0.066 }, Look::Insect, Tool::Bare(SHADE));
    let (tool, upper) = (k.arms[a].tool, k.arms[a].upper);
    // (two springs along the first of the bones, that hold it up against its own weight)
    k.on(upper, |k| for x in [-0.040f32, 0.040] { for i in 0..9 { let y = 0.16 + 0.040 * i as f32; k.tube([x, y, -0.050], [x, y + 0.022, -0.050], 0.017, 5, S::STEEL); } k.tube([x, 0.05, -0.050], [x, 0.62, -0.050], 0.006, 4, S::STEEL); });
    k.on(tool, |k| {
        k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.046, 0.03], [0.046, 0.08], [0.075, 0.11], [0.190, 0.23], [0.205, 0.300]], 11, if s.house == 1 { S::PLATE_DARK.polish(0.8) } else { S::ENAMEL_GREEN.lit(1.15).polish(0.8) });
        k.lathe([0.0, -SHADE + 0.045, 0.0], [0.0, 1.0, 0.0], &[[0.196, 0.0], [0.180, 0.055], [0.070, 0.165], [0.020, 0.18]], 11, S::SHELL.lit(1.05).glow(0.5));
        k.lathe([0.0, -0.09, 0.0], [0.0, -1.0, 0.0], &[[0.026, 0.0], [0.030, 0.04], [0.056, 0.09], [0.046, 0.13], [0.012, 0.15]], 8, z.bulb);
        k.lamp([0.0, -0.34, 0.0], z.light, 3.4);
    });
    let q = crate::kit::turn([0.0, 30.0, 0.0]).inverse();
    k.at_home(a, (q * Vec3::new(0.62, 0.62, 0.12)).into(), (q * Vec3::new(0.25, -1.0, 0.10).normalize()).into());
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
        k.part_r(COPY[i], at.into(), [0.0, YAW, 0.0], |k| { k.cube([0.0; 3], [0.215, 0.006, 0.30], m).draw(F::Ends, |t, d| for v in (1..t.h - 1).step_by(2) { let e = d.int(t.w / 2, t.w - 1); for u in 1..e { t.put(u, v, [96, 82, 84, 255]); } }); });
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// Its parts, by number.
#[derive(Clone, Copy)]
struct Office {
    drawer: [Id; 13], flap: [Id; 16], bead: [Id; 9], bar: [Id; BARS], carriage: Id, sheet: Id, chest: Id, registrar: Id, needle: [Id; 3], drum: Id, stamp: [Id; 4], teeth: [Id; 2], lid: Id, capsule: Id, strips: Id,
    pane: usize, shade: Id, sleeve: Id, hat: Id, lamp: usize, light: usize, at: Id, to: Id, a: usize, b: usize, far: Id, end: Id, thing: [Id; 5], copy: [Id; 3], chair: Id, you: Id, near: Id,
}
impl Office {
    fn of(rig: &Rig) -> Office {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        Office {
            drawer: DRAWER.map(b), flap: FLAP.map(b), bead: BEAD.map(b), bar: BAR.map(b), carriage: b("carriage"), sheet: b("sheet"), chest: b("chest"), registrar: b("registrar"), needle: NEEDLE.map(b), drum: b("drum"), stamp: STAMP.map(b), teeth: [b("teeth.a"), b("teeth.b")],
            lid: b("lid"), capsule: b("capsule"), strips: b("strips"), pane: l("pane"), shade: b("shade"), sleeve: b("shade.arm"), hat: b("shade.hat"), lamp: rig.arm("lamp"), light: l("lamp.tool"), at: b("lamp.at"), to: b("lamp.to"), a: rig.arm("left"), b: rig.arm("right"), far: b("long.box"), end: b("long.end"),
            thing: THING.map(b), copy: COPY.map(b), chair: b("chair"), you: b("you"), near: b("you.near"),
        }
    }
}
/// Somewhere between two places, begun and ended gently.
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// How far the Registrar has to turn its head, and how far down it looks, to look at a place in the room.
fn faces(to: Vec3) -> [f32; 2] {
    let d = to - there([0.0, 2.35, -0.10]);
    let yaw = ((-d.x).atan2(-d.z).to_degrees() - YAW + 180.0).rem_euclid(360.0) - 180.0;
    [yaw.clamp(-62.0, 62.0), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-42.0, 24.0)]
}
/// So far the shadow behind the door has sunk into its chair.
const SITS: f32 = -0.34;

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.0, 1.4, -2.25], [1.5, 2.3, -1.75]]);
    throat::alive(rig, p, n, 0);
    let q = Office::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let own = idle(n);
    let near = since(n.clocks.near.max(n.clocks.stare), 0.7, 1.4) * own;
    let m = &n.heads[0];
    let rest = |b: Id| Vec3::from(rig.bones[b as usize].rest.translation);
    let free = n.t.is_none();
    // ---- a drawer opens, thinks about it, and thinks better of it; somewhere, now and then, and never two
    for (i, b) in q.drawer.into_iter().enumerate() {
        let every = 33.0 + (mix(i as u64 ^ sd) % 29) as f32;
        let t = c + (mix(i as u64 * 7 + 3) % 61) as f32;
        let x = t.rem_euclid(every);
        let far = 0.08 + 0.26 * (mix((t / every) as u64 ^ (i as u64) << 9) % 100) as f32 / 100.0;
        let z = far * soft(x / 1.6) * (1.0 - soft((x - 2.9) / 0.22)) * own;
        // (somebody has come: all of them move a little, as people do who have been talking about one)
        let stirs = 0.035 * near * soft(1.0 - ((n.clocks.near - 0.08 * i as f32) / 0.8 - 1.0).abs());
        p.slide(b, Vec3::NEG_Z * (z + stirs));
    }
    p.grow[q.far as usize].y *= 0.004;
    if free {
        for b in q.thing.into_iter().chain(q.bead).chain(q.copy).chain([q.strips]) { p.grow[b as usize] = Vec3::splat(GONE); }
        p.grow[q.capsule as usize] = Vec3::splat(GONE);
    }
    // ---- the board says who is next. Whoever comes is asked for their name
    let asks = (since(n.clocks.near.max(n.clocks.stare) - 0.35, 0.05, 0.4) > 0.5 && own > 0.5) as usize;
    for (i, b) in q.flap.into_iter().enumerate() { if i != asks { p.grow[b as usize] = Vec3::splat(GONE); } }
    if asks == 1 { p.turn(q.flap[1], Vec3::X, 80.0 * (1.0 - Ease::Hit.at((n.clocks.near.max(n.clocks.stare) - 0.38) / 0.22))); }
    // ---- its ribs lie open like a fan, and breathe; and sometimes a word writes itself, that was said there once
    let every = 11.0 + (sd % 4) as f32;
    let (word, x) = ((c / every) as u64, c.rem_euclid(every));
    let letters = 4 + (mix(word ^ sd) % 5) as i32;
    for (i, b) in q.bar.into_iter().enumerate() {
        let mut k = 0.0f32;
        for l in 0..letters { if (mix(word * 31 + l as u64) % BARS as u64) as usize == i { let u = (x - 1.0 - 0.19 * l as f32) / 0.17; if (0.0..1.0).contains(&u) { k = k.max(if u < 0.28 { u / 0.28 } else { 1.0 - (u - 0.28) / 0.72 }); } } }
        // (it types your name, before you have said it)
        if near > 0.5 && n.clocks.near > 1.2 { let u = ((n.clocks.near - 1.2) - 0.13 * ((i * 5) % BARS) as f32) / 0.15; if (0.0..1.0).contains(&u) { k = k.max(if u < 0.28 { u / 0.28 } else { 1.0 - (u - 0.28) / 0.72 }); } }
        p.turn(b, Vec3::X, 2.6 * (c * 1.4 - i as f32 * 0.35).sin() - 9.0 * near + stroke(i) * k * own);
    }
    p.slide(q.carriage, Vec3::X * (0.12 * stir(c * 0.09, sd ^ 11) - 0.05 * soft((x - 1.0) / 1.4)) * own);
    p.grow[q.sheet as usize].y *= 0.72 + 0.03 * stir(c * 0.2, sd ^ 12);
    let breath = (c * 1.4).sin();
    p.grow[q.chest as usize] *= Vec3::new(1.0 + 0.018 * breath, 1.0, 1.0 + 0.028 * breath);
    // ---- the needles draw, though nobody says anything; three little teeth
    for (i, b) in q.needle.into_iter().enumerate() { p.turn(b, Vec3::Y, 5.0 * stir(c * (1.6 + 0.3 * i as f32), sd ^ (20 + i as u64)) + 2.0 * stir(c * 9.0, sd ^ (30 + i as u64)) * (0.4 + m.fear) + 11.0 * near * stir(c * 6.0, sd ^ (40 + i as u64))); }
    p.turn(q.drum, Vec3::X, -(n.run * 13.0).rem_euclid(360.0));
    let bites = { let x = (c + 9.0).rem_euclid(37.0); if x < 0.9 { (x * 34.0).sin().abs() * 0.010 } else { 0.0 } };
    for (i, b) in q.teeth.into_iter().enumerate() { p.slide(b, Vec3::Z * if i == 0 { bites } else { -bites } * own); }
    // ---- it looks at its work; up, if somebody is there; and when it is afraid, at the drawers
    let looks = |at: Vec3| faces(at);
    let work = [6.0 * stir(c * 0.23, sd ^ 51), -31.0 + 4.0 * stir(c * 0.31, sd ^ 52)];
    let you = looks(n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0)));
    let up = near.max(0.7 * own * soft(stir(c * 0.11, sd ^ 53) * 3.0 - 1.0));
    let (yaw, pitch) = (work[0] + (you[0] - work[0]) * up, work[1] + (you[1] - work[1]) * up);
    p.turn(q.registrar, Vec3::X, pitch);
    p.turn(q.registrar, Vec3::Y, yaw);
    p.turn(q.registrar, Vec3::Z, 5.0 * near * (c * 0.7).sin() + 3.0 * stir(c * 0.17, sd ^ 54));
    // ---- the lamp goes round the room by itself: over the sheet, to a drawer that has moved, to the door; it bends down to the chair. And then it has seen you
    let g = c / 4.6 + sd as f32 * 0.37;
    let place = |i: i64| -> (Vec3, Vec3) {
        [(there([0.05, 1.98, -0.95]), there([0.0, 1.30, -0.55])), (Vec3::new(-0.55, 1.95, 0.55), Vec3::new(-0.9, 1.9, 2.2)), (Vec3::new(0.10, 1.35, -0.95), Vec3::new(ASIDE, 0.50, -0.75)), (Vec3::new(-0.2, 2.05, -0.2), Vec3::new(2.5, 1.6, 2.1)), (there([0.60, 1.75, -1.05]), there([0.84, 1.10, -0.75])), (Vec3::new(-0.85, 2.05, -1.55), Vec3::new(1.4, 2.4, -2.6)), (there([-0.70, 1.65, -1.15]), there([-0.60, 0.95, -0.85]))][(mix(i as u64 ^ sd << 7) % 7) as usize]
    };
    let (a, b) = (place(g.floor() as i64 - 1), place(g.floor() as i64));
    let k = soft(g.fract() * 4.6 / 1.7);
    let sway = Vec3::new(stir(c * 0.6, sd ^ 61), stir(c * 0.5, sd ^ 62), stir(c * 0.55, sd ^ 63)) * 0.035;
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
    let at = a.0.lerp(b.0, k) + Vec3::Y * 0.22 * (k * PI).sin() + sway;
    let to = a.1.lerp(b.1, k);
    let (at, to) = (at.lerp(rest(q.near) + p.slide[q.near as usize] + Vec3::new(-0.25, 0.10, 0.35) + sway, near), to.lerp(eyes, near));
    p.slide(q.at, at - rest(q.at));
    p.slide(q.to, to - rest(q.to));
    let (s, w) = (Spot::On(q.at, Vec3::ZERO), Way::To(Spot::On(q.to, Vec3::ZERO)));
    p.reach[q.lamp] = Some(crate::rig::Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    p.lamp[q.light] = 0.86 + 0.05 * stir(c * 2.0, sd ^ 64) + 0.35 * near;
    // ---- behind the pane somebody sits, and turns over a page
    p.lamp[q.pane] = 0.34 + 0.05 * stir(c * 0.8, sd ^ 71);
    let page = { let x = (c + 4.0).rem_euclid(21.0); if x < 1.4 { (x / 1.4 * PI).sin() } else { 0.0 } };
    p.slide(q.shade, Vec3::new(0.03 * stir(c * 0.2, sd ^ 72), SITS + 0.012 * (c * 1.1).sin(), 0.0));
    p.turn(q.shade, Vec3::Z, 3.0 * stir(c * 0.15, sd ^ 73));
    p.turn(q.sleeve, Vec3::Z, -24.0 - 46.0 * page);
    dock::habit(rig, p, n);
    // ---- and its hands
    idle::acts(rig, sp, p, n, "interview", 13.0, &|s, i| act(s, rig, i));
    if free { idle::notices(rig, sp, p, n, "interview", &|s| notice(s, rig)); }
}

/// What hands do on a desk.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let q = Office::of(rig);
    let (mut a, mut b) = (s.hand_at(q.a, 0.4), s.hand_at(q.b, 0.6));
    match (i + s.dice.below(2) as u64) % 4 {
        // ---- one finger after another, and again: it waits
        0 => for _ in 0..s.dice.int(3, 6) { for v in [0.55f32, 0.15] { s.open(&b, v, 0.12, Ease::Hit); s.wait(&mut b, 0.16); s.sound(b.t, "arm.mill.finger", Spot::At(there([-0.66, 0.96, -0.6])), 0.18, 1.0 + 0.1 * v); } let w = s.dice.range(0.3, 1.1); s.wait(&mut b, w); },
        // ---- the stamps are not quite in line
        1 => {
            let n = s.dice.below(4);
            let at = there([-0.40 - 0.13 * n as f32, 1.07, -0.86]);
            s.point(&b, Way::Dir(there([0.0, -1.0, -0.35]) - Vec3::from(DESK)), 0.5);
            s.open(&b, 0.6, 0.4, Ease::Soft);
            s.to(&mut b, Spot::At(at + Vec3::Y * 0.10), 0.9, Ease::Soft);
            s.to(&mut b, Spot::At(at), 0.35, Ease::Oil);
            s.open(&b, 0.15, 0.2, Ease::Soft);
            s.wait(&mut b, 0.25);
            let d = s.dice.range(-14.0, 14.0);
            s.go(q.stamp[n], Dof::RY, b.t, 0.4, d, Ease::Soft);
            s.go(q.stamp[n], Dof::RY, b.t + 0.7, 0.4, 0.0, Ease::Soft);
            s.roll(&b, d, 0.4, Ease::Soft);
            s.wait(&mut b, 0.7);
            s.roll(&b, 0.0, 0.4, Ease::Soft);
            s.wait(&mut b, 0.6);
            s.open(&b, 0.6, 0.2, Ease::Out);
            s.to(&mut b, Spot::At(at + Vec3::Y * 0.10), 0.4, Ease::Soft);
            s.home(&mut b, 0.9);
        }
        // ---- it folds them; and unfolds them
        2 => {
            for (h, x) in [(&mut a, 1.0f32), (&mut b, -1.0)] { s.point(h, Way::Dir(there([-x * 0.9, -0.35, -0.25]) - Vec3::from(DESK)), 0.9); s.open(h, 0.35, 0.6, Ease::Soft); s.to(h, Spot::At(there([x * 0.075, 1.075 + 0.02 * x, -0.93])), 1.4, Ease::Soft); s.open(h, 0.08, 0.5, Ease::Soft); s.wait(h, 5.0); s.open(h, 0.4, 0.4, Ease::Soft); s.home(h, 1.3); }
        }
        // ---- it takes the sheet by its corner, draws it straight, and reads what is on it. It has been read before
        _ => {
            let at = there([0.16, 1.62, -0.50]);
            s.point(&a, Way::Dir(there([-0.45, 0.25, -0.75]) - Vec3::from(DESK)), 0.7);
            s.open(&a, 0.6, 0.4, Ease::Soft);
            s.to(&mut a, Spot::At(at + there([0.16, 0.0, 0.14]) - Vec3::from(DESK)), 1.0, Ease::Soft);
            s.to(&mut a, Spot::At(at), 0.35, Ease::Oil);
            s.open(&a, 0.10, 0.2, Ease::Soft);
            s.sound(a.t, "arm.mill.rustle", Spot::At(at), 0.25, 1.1);
            for _ in 0..3 { let d = [s.dice.range(-0.03, 0.03), s.dice.range(-0.01, 0.03), 0.0]; s.to(&mut a, Spot::At(at).off(d), 0.7, Ease::Soft); let w = s.dice.range(0.4, 1.1); s.wait(&mut a, w); }
            s.open(&a, 0.6, 0.2, Ease::Out);
            s.home(&mut a, 1.2);
        }
    }
}
/// Somebody has come. It holds out a hand towards the chair.
fn notice(s: &mut Score, rig: &Rig) {
    let q = Office::of(rig);
    let mut b = s.hand_at(q.b, 0.4);
    let mut a = s.hand_at(q.a, 1.0);
    let way = |p: P3| Way::Dir(there(p) - Vec3::from(DESK));
    s.point(&b, way([0.62, 0.02, -0.80]), 0.7);
    s.open(&b, 0.85, 0.5, Ease::Soft);
    s.to(&mut b, Spot::At(there([-0.42, 1.36, -1.02])), 1.1, Ease::Soft);
    s.roll(&b, 140.0, 0.9, Ease::Soft);
    s.wait(&mut b, 1.6);
    for _ in 0..2 { s.to(&mut b, Spot::At(there([-0.42, 1.33, -1.05])), 0.3, Ease::Soft); s.to(&mut b, Spot::At(there([-0.42, 1.37, -1.01])), 0.4, Ease::Soft); s.wait(&mut b, 0.9); }
    // (and takes up the sheet meanwhile)
    s.point(&a, way([-0.45, 0.25, -0.75]), 0.6);
    s.to(&mut a, Spot::At(there([0.19, 1.60, -0.48])), 1.0, Ease::Soft);
    s.open(&a, 0.10, 0.2, Ease::Soft);
    s.wait(&mut a, 3.0);
    let end = b.t.max(a.t) + 3.0;
    s.end(end);
}

// ------------------------------------------------------------------------------------------------ what is asked

/// One who asks, and one who is asked.
struct Interview<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Office,
    d: dock::Dock,
    c: f32,
    /// how much larger than most they are; how long everything takes
    k: f32,
    slow: f32,
    lamp: Hand,
    a: Hand,
    b: Hand,
    t: f32,
    wakes: bool,
    /// which question stands on the board; where the roller is, and how many lines there are on the sheet
    asked: usize,
    col: f32,
    lines: f32,
    /// nothing of it is ever written: the ribbon is dry, and nobody says so
    dry: bool,
    looks: Vec<(f32, Spot)>,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    if j.has == 0 { s.end(1.0); return s.done(); }
    let q = Office::of(rig);
    let c = j.cruel.clamp(0.0, 1.0);
    let slow = s.dice.range(0.90, 1.10) * (0.84 + 0.36 * c);
    let mut o = Interview { rig, j, q, d: dock::Dock::of(rig), c, k: (j.tall / 1.65).clamp(0.6, 2.0), slow, lamp: s.hand(q.lamp), a: s.hand(q.a), b: s.hand(q.b), t: 0.0, wakes: j.awake && j.has & Part::Head.bit() != 0, asked: 0, col: 0.20, lines: 0.0, dry: false, looks: vec![] };
    o.dry = c < 0.35 && s.dice.chance(0.4);
    o.begins(&mut s);
    match j.option { 0 => o.particulars(&mut s), 1 => o.who_else(&mut s), 2 => o.skills(&mut s), 3 => o.sane(&mut s), _ => o.statement(&mut s) }
    let end = o.leaves(&mut s);
    let mut v = std::mem::take(&mut o.looks);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (t, at) in v { s.sees(0, t.max(0.0), Some(at)); }
    s.long = end;
    s.done()
}

impl Interview<'_> {
    // ------------------------------------------------------------- where everybody is

    /// Where their face is once they hang before the desk.
    fn face(&self) -> Vec3 {
        let deg = LOOKS.to_radians();
        let seat = 1.42 - (self.k - 1.0) * 0.26 + (dock::DROP - self.drop());
        Vec3::new(ASIDE, seat, dock::DOCK[2]) + Quat::from_rotation_y(deg) * Vec3::new(0.0, 0.678, -0.165) * self.k
    }
    /// So far they are let down: until their feet are over the chair, whatever their size.
    fn drop(&self) -> f32 {
        dock::DROP.min(3.19 - (self.k - 1.0) * 0.26 - 0.77 * self.k - 0.12)
    }
    /// A place before their face: so far off, so many degrees round to the gallery from the way they look, so many up.
    fn before(&self, far: f32, round: f32, up: f32) -> Vec3 {
        let (a, b) = ((LOOKS - round).to_radians(), up.to_radians());
        self.face() + Vec3::new(-a.sin() * b.cos(), b.sin(), -a.cos() * b.cos()) * far
    }
    fn look(&mut self, t: f32, at: Spot) {
        if self.wakes { self.looks.push((t, at)); }
    }
    fn shade(&self) -> Spot { Spot::On(self.rig.arms[self.q.lamp].tool, Vec3::NEG_Y * 0.1) }
    fn eyes(&self) -> Spot { Spot::On(self.q.registrar, Vec3::new(0.0, 0.34, -0.25)) }
    fn you(&self) -> Spot { Spot::On(self.q.you, Vec3::ZERO) }
    fn way(&self, p: P3) -> Way { Way::Dir(there(p) - Vec3::from(DESK)) }

    // ------------------------------------------------------------- what the room does

    /// The lamp goes there with its mouth and shines on something.
    fn shines(&mut self, s: &mut Score, t: f32, at: Vec3, to: Way, secs: f32, e: Ease) {
        let mut h = self.lamp;
        h.t = h.t.max(t);
        s.point(&h, to, secs * 0.7);
        s.to(&mut h, Spot::At(at), secs * self.slow, e);
        self.lamp = h;
    }
    fn on_them(&self) -> Way {
        Way::To(Spot::At(self.face()))
    }
    /// The board turns over: another question.
    fn asks(&mut self, s: &mut Score, t: f32, n: usize) -> f32 {
        let (was, now) = (self.q.flap[self.asked], self.q.flap[n]);
        if n == self.asked {
            // (the same again)
            s.go(now, Dof::RX, t, 0.10, 34.0, Ease::Out);
            let e = s.go(now, Dof::RX, t + 0.10, 0.14, 0.0, Ease::Hit);
            s.sound(e - 0.03, "arm.mill.flapdown", Spot::On(now, Vec3::ZERO), 0.5, 0.95);
            return e;
        }
        s.go(was, Dof::RX, t, 0.14, 88.0, Ease::In);
        s.go(was, Dof::Size, t + 0.14, 0.01, -1.0, Ease::Line);
        s.go(now, Dof::RX, t + 0.05, 0.01, 88.0, Ease::Line);
        s.go(now, Dof::Size, t + 0.12, 0.01, 0.0, Ease::Line);
        let e = s.go(now, Dof::RX, t + 0.14, 0.18, 0.0, Ease::Hit);
        s.sound(e - 0.04, "arm.mill.flapdown", Spot::On(now, Vec3::ZERO), 0.6, 0.85);
        self.asked = n;
        e
    }
    /// The Registrar turns its head to something in the room.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, to: Vec3) {
        let [yaw, pitch] = faces(to);
        s.go(self.q.registrar, Dof::RY, t, secs, yaw, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t, secs, pitch, Ease::Soft);
    }
    fn at_work(&self, s: &mut Score, t: f32) {
        s.go(self.q.registrar, Dof::RY, t, 0.5, 0.0, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t, 0.5, -30.0, Ease::Soft);
    }
    /// It types, so long and so many letters a second. One rib after another strikes, and at the end of a line the roller runs home. Says when it has done.
    fn types(&mut self, s: &mut Score, t: f32, secs: f32, rate: f32, loud: f32) -> f32 {
        let (mut t, end) = (t, t + secs);
        let mut last = [usize::MAX; 2];
        let mut n = 0;
        let platen = Spot::On(self.q.carriage, Vec3::ZERO);
        while t < end {
            let mut i = s.dice.below(BARS);
            while last.contains(&i) { i = s.dice.below(BARS); }
            last = [last[1], i];
            self.strikes(s, i, t, 1.0);
            if n % 2 == 0 { s.sound(t + 0.045, "arm.mill.type", platen, loud * s.dice.range(0.8, 1.1), 0.92 + 0.02 * (i % 9) as f32); }
            self.col -= 0.011;
            if n % 3 == 2 { s.go(self.q.carriage, Dof::X, t + 0.05, 0.05, self.col, Ease::Hit); }
            if self.col < -0.20 { t = self.home(s, t + 0.10); }
            // (it stops now and then, to think of a word)
            t += s.dice.range(0.75, 1.3) / rate * if s.dice.chance(0.07) { 4.0 } else { 1.0 };
            n += 1;
        }
        t
    }
    /// A rib comes over, strikes, and goes back.
    fn strikes(&self, s: &mut Score, i: usize, t: f32, k: f32) {
        s.go(self.q.bar[i], Dof::RX, t, 0.045, stroke(i) * k, Ease::Hit);
        s.go(self.q.bar[i], Dof::RX, t + 0.055, 0.11, 0.0, Ease::Out);
    }
    /// The roller runs back to where a line begins; the sheet goes on by one.
    fn home(&mut self, s: &mut Score, t: f32) -> f32 {
        self.col = 0.20;
        self.lines += 1.0;
        let e = s.go(self.q.carriage, Dof::X, t, 0.26, self.col, Ease::Hit);
        s.go(self.q.sheet, Dof::Long, t + 0.10, 0.16, (-0.90 + 0.13 * self.lines).min(0.35), Ease::Hit);
        s.sound(t, "arm.mill.home", Spot::On(self.q.carriage, Vec3::ZERO), 0.5, 1.0);
        e + 0.05
    }
    /// The needles: so long, so far out, so fast.
    fn draws(&self, s: &mut Score, t: f32, secs: f32, wide: f32, rate: f32) {
        for (i, b) in self.q.needle.into_iter().enumerate() {
            let mut q = t + 0.02 * i as f32;
            let mut x = 1.0;
            while q < t + secs { let long = s.dice.range(0.7, 1.3) / rate; let v = x * wide * s.dice.range(0.35, 1.0); q = s.go(b, Dof::RY, q, long, v, Ease::Line); x = -x; }
            s.go(b, Dof::RY, q, 0.2, 0.0, Ease::Soft);
        }
        s.hum(t, secs, "arm.on.mill.needles", Spot::On(self.q.needle[1], Vec3::ZERO), 0.25 + wide * 0.02, 0.9 + rate * 0.02);
    }
    /// They say something, and it goes on so long.
    fn says(&self, s: &mut Score, t: f32, about: &'static str, secs: f32, loud: f32) {
        s.say(t, Voice::Victim, about);
        if !self.wakes { return; }
        let mut q = t;
        while q < t + secs { let v = loud * s.dice.range(0.30, 1.0); s.lips(0, q, 0.08, Some(v)); q += s.dice.range(0.10, 0.19); }
        s.lips(0, t + secs, 0.12, Some(0.0));
        s.lips(0, t + secs + 0.15, 0.0, None);
    }
    /// A drawer comes out so far, or goes in again.
    fn drawer(&self, s: &mut Score, n: usize, t: f32, secs: f32, far: f32) -> f32 {
        let e = s.go(self.q.drawer[n], Dof::Z, t, secs, -far, if far > 0.0 { Ease::Oil } else { Ease::Hit });
        s.sound(if far > 0.0 { t } else { e - 0.02 }, "arm.mill.drawer", Spot::On(self.q.drawer[n], Vec3::ZERO), if far > 0.0 { 0.35 } else { 0.6 }, 0.9 + 0.02 * n as f32);
        e
    }
    /// The long one comes out of the wall, past the side of their head, until its end is before their eyes; or it goes so far back.
    fn comes_out(&self, s: &mut Score, t: f32, secs: f32, share: f32, e: Ease) -> f32 {
        s.go(self.q.far, Dof::Long, t, secs, share - 0.996, e);
        let e = s.go(self.q.end, Dof::Z, t, secs, -COMES * share, e);
        s.hum_to(t, secs, "arm.on.mill.rollers", Spot::On(self.q.end, Vec3::ZERO), [0.4, 0.5], [0.8, 1.0]);
        s.sound(e - 0.02, "arm.mill.carrier_stop", Spot::On(self.q.end, Vec3::ZERO), 0.35, 1.2);
        e
    }
    fn lies(&self, s: &mut Score, n: usize, t: f32, yes: bool) {
        s.go(self.q.thing[n], Dof::Size, t, 0.02, if yes { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// The left of its hands draws the sheet out of the roller. From then on it has it.
    fn takes_sheet(&mut self, s: &mut Score, t: f32, copy: usize) -> f32 {
        let (q, rig) = (self.q, self.rig);
        let mut h = self.a;
        h.t = h.t.max(t);
        let top = Spot::On(q.carriage, there([0.10, 0.34, 0.02]) - Vec3::from(DESK));
        s.point(&h, self.way([-0.45, -0.10, -0.80]), 0.5);
        s.open(&h, 0.6, 0.3, Ease::Soft);
        let at = Vec3::new(0.10, 1.55, -0.50);
        s.to(&mut h, Spot::At(there([at.x + 0.12, at.y + 0.05, at.z + 0.18])), 0.55 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(there(at.into())), 0.25, Ease::Oil);
        s.open(&h, 0.06, 0.14, Ease::Hit);
        s.wait(&mut h, 0.16);
        let _ = top;
        s.sound(h.t, "arm.mill.strip", Spot::At(there(at.into())), 0.5, 1.0);
        s.go(q.sheet, Dof::Long, h.t, 0.12, -0.97, Ease::Hit);
        self.lines = 0.0;
        let c = q.copy[copy];
        s.rides(rig, c, h.t - 0.01, 0.02, Spot::On(rig.arms[q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Line, [0.0; 3]);
        s.go(c, Dof::Size, h.t, 0.02, 0.0, Ease::Line);
        s.to(&mut h, Spot::At(there([at.x + 0.10, at.y + 0.30, at.z + 0.06])), 0.30, Ease::Out);
        self.a = h;
        h.t
    }
    /// It is rolled up, put into the brass mouth; and gone.
    fn up_the_tube(&mut self, s: &mut Score, copy: usize) -> f32 {
        let (q, mut h) = (self.q, self.a);
        let mouth = there([1.02, 1.36, -0.20]);
        s.go(q.lid, Dof::RX, h.t, 0.4, 84.0, Ease::Soft);
        s.point(&h, Way::Dir(Vec3::NEG_Y), 0.5);
        s.to(&mut h, Spot::At(mouth + Vec3::Y * 0.34), 0.60 * self.slow, Ease::Soft);
        let c = q.copy[copy];
        s.go(c, Dof::Size, h.t - 0.25, 0.25, -1.0, Ease::Soft);
        s.set(q.capsule, Dof::Size, -1.0);
        s.go(q.capsule, Dof::Y, 0.0, 0.01, 0.26, Ease::Line);
        s.go(q.capsule, Dof::Size, h.t - 0.15, 0.15, 0.0, Ease::Soft);
        s.go(q.capsule, Dof::Y, h.t, 0.30, 0.02, Ease::Drop);
        s.open(&h, 0.8, 0.2, Ease::Out);
        s.wait(&mut h, 0.3);
        s.go(q.lid, Dof::RX, h.t, 0.22, 0.0, Ease::Hit);
        s.sound(h.t + 0.20, "arm.mill.lid", Spot::At(mouth), 0.5, 1.2);
        // (for a moment nothing happens)
        let t = h.t + 0.55;
        s.sound(t, "arm.mill.tube", Spot::At(mouth), 0.8, 1.0);
        s.go(q.capsule, Dof::Y, t, 0.42, 1.36, Ease::In);
        s.go(q.capsule, Dof::Size, t + 0.42, 0.02, -1.0, Ease::Line);
        s.go(q.registrar, Dof::RX, t, 0.35, 14.0, Ease::Soft);
        s.home(&mut h, 1.0);
        self.a = h;
        t + 0.42
    }
    /// Behind the pane a light goes on. Somebody gets up, takes down a hat, puts on a coat; and goes.
    fn puts_a_coat_on(&mut self, s: &mut Score, t: f32) -> f32 {
        let q = self.q;
        let door = Spot::at([2.5, 1.7, 2.1]);
        s.sound(t, "arm.mill.bell_one", door, 0.6, 1.1);
        for (dt, v) in [(0.0, 0.9f32), (0.07, 0.2), (0.14, 1.25)] { s.lamp(q.pane, t + dt, 0.03, v); }
        self.look(t + 0.35, door);
        let t = t + 0.8;
        s.go(q.shade, Dof::Y, t, 0.9, 0.0, Ease::Soft);
        s.go(q.shade, Dof::RZ, t, 0.5, 5.0, Ease::Soft);
        s.go(q.shade, Dof::RZ, t + 0.5, 0.5, 0.0, Ease::Soft);
        // the hat
        s.go(q.sleeve, Dof::RZ, t + 0.9, 0.7, 168.0, Ease::Soft);
        let u = t + 1.75;
        s.go(q.hat, Dof::X, u, 0.7, -0.235, Ease::Soft);
        s.go(q.hat, Dof::Y, u, 0.35, 0.05, Ease::Out);
        s.go(q.hat, Dof::Y, u + 0.35, 0.35, -0.075, Ease::In);
        s.go(q.sleeve, Dof::RZ, u + 0.1, 0.7, 205.0, Ease::Soft);
        s.go(q.sleeve, Dof::RZ, u + 0.9, 0.6, 20.0, Ease::Soft);
        // the coat: one shoulder, the other; and it is somebody larger
        let v = u + 1.6;
        for (n, w) in [(0usize, 0.10f32), (1, 0.20)] { let t = v + 0.55 * n as f32; s.go(q.shade, Dof::RZ, t, 0.25, if n == 0 { 7.0 } else { -7.0 }, Ease::Soft); s.go(q.shade, Dof::RZ, t + 0.25, 0.3, 0.0, Ease::Soft); s.go(q.shade, Dof::Wide, t, 0.5, w, Ease::Soft); }
        s.sound(v, "arm.mill.felt", door, 0.3, 0.7);
        // it turns, and is gone
        let w = v + 1.35;
        s.go(q.shade, Dof::Wide, w, 0.4, -0.45, Ease::Soft);
        s.go(q.hat, Dof::Wide, w, 0.4, -0.35, Ease::Soft);
        s.go(q.shade, Dof::X, w + 0.1, 0.8, 0.40, Ease::In);
        s.go(q.hat, Dof::X, w + 0.1, 0.8, 0.165, Ease::In);
        for b in [q.shade, q.hat] { s.go(b, Dof::Size, w + 0.85, 0.05, -1.0, Ease::Line); }
        s.lamp(q.pane, w + 0.8, 0.10, 0.10);
        s.sound(w + 0.9, "arm.mill.door", door, 0.6, 0.9);
        for n in 0..6 { s.sound(w + 1.3 + 0.52 * n as f32, "arm.mill.sole", Spot::at([2.8 + 0.5 * n as f32, 0.2, 2.8 + 0.3 * n as f32]), 0.45 - 0.06 * n as f32, 0.9 + 0.05 * (n % 2) as f32); }
        w + 1.0
    }

    // ------------------------------------------------------------- how it begins

    /// They come in and see a desk. They are turned to it and let down, until their feet are a hand's breadth above a chair; and then they are asked to sit.
    fn begins(&mut self, s: &mut Score) {
        let (q, rig, j, c, k) = (self.q, self.rig, self.j, self.c, self.slow);
        for b in q.thing.into_iter().chain(q.bead).chain(q.copy).chain([q.capsule, q.strips]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
        for b in q.flap { s.mine(b); s.set(b, Dof::Size, -1.0); }
        s.set(q.flap[0], Dof::Size, 0.0);
        for b in [q.sheet, q.far, q.end, q.shade, q.sleeve, q.registrar] { s.mine(b); }
        s.set(q.sheet, Dof::Long, -0.28);
        s.set(q.far, Dof::Long, -0.996);
        s.set(q.shade, Dof::Y, SITS);
        s.set(q.sleeve, Dof::RZ, -24.0);
        s.set(q.registrar, Dof::RX, -31.0);
        s.set(q.carriage, Dof::X, 0.0);
        let t = self.d.comes(s, rig, j);
        // ---- it is still busy with the one before
        let r = s.dice.range(0.8, 1.4);
        let e = self.types(s, r, (t - r - 1.4).max(0.6), 7.0, 0.35);
        s.go(q.sheet, Dof::Long, e + 0.1, 0.10, -0.97, Ease::Hit);
        s.sound(e + 0.1, "arm.mill.strip", Spot::On(q.carriage, Vec3::ZERO), 0.4, 1.0);
        let mut x = e + 0.7;
        for v in [-0.95f32, -0.92, -0.90] { x = s.go(q.sheet, Dof::Long, x, 0.10, v, Ease::Hit) + 0.12; s.sound(x - 0.14, "arm.mill.ratchet", Spot::On(q.carriage, Vec3::ZERO), 0.3, 1.2); }
        s.go(q.carriage, Dof::X, x, 0.3, 0.20, Ease::Soft);
        (self.col, self.lines) = (0.20, 0.0);
        self.look(0.0, Spot::On(q.flap[0], Vec3::ZERO));
        self.look(t * 0.45, self.eyes());
        self.look(t * 0.8, Spot::On(q.carriage, Vec3::ZERO));
        // ---- they are turned to it, and let down
        let t0 = t + s.dice.range(0.05, 0.5) * k;
        let b = self.d.lowers(s, t0, 2.1 * k, self.drop());
        s.go(self.d.frame, Dof::RY, t + 0.2, 1.5 * k, LOOKS, Ease::Soft);
        s.go(self.d.frame, Dof::X, t + 0.2, 1.5 * k, ASIDE, Ease::Soft);
        // ---- it looks up, once: from their feet to their face; and holds out a hand
        self.turns(s, t0 + 0.4, 0.7 * k, Vec3::new(ASIDE, 0.6, dock::DOCK[2]));
        self.turns(s, t0 + 0.4 + 1.0 * k, 0.8 * k, self.face());
        let mut h = s.hand_at(q.b, t0 + 0.6);
        s.point(&h, self.way([0.62, -0.05, -0.80]), 0.7);
        s.open(&h, 0.85, 0.5, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.34, 1.34, -1.00])), 0.9 * k, Ease::Soft);
        s.roll(&h, 140.0, 0.7, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.32, 1.27, -1.04])), 0.35, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.34, 1.32, -1.00])), 0.35, Ease::Soft);
        s.wait(&mut h, 0.5 * k);
        s.roll(&h, 0.0, 0.6, Ease::Soft);
        s.home(&mut h, 0.9);
        self.b = h;
        s.say(b - 0.4, Voice::Head, "sit");
        self.look(t0 + 0.3, self.eyes());
        let seat = Spot::On(q.chair, Vec3::new(0.0, 0.5, 0.0));
        self.look(b - 0.1, seat);
        // (they feel for it with their feet)
        for i in 0..2 { s.fight(0, b + 0.1 + 0.5 * i as f32, 0.2, 0.45); s.fight(0, b + 0.35 + 0.5 * i as f32, 0.2, 0.12); }
        self.look(b + 0.9, self.eyes());
        self.at_work(s, b + 0.8);
        self.t = b + if c > 0.5 { 1.5 } else { 0.7 } * k;
    }
    /// It is written, stamped and put away. The board says who is next, and it is not they any more.
    fn leaves(&mut self, s: &mut Score) -> f32 {
        let q = self.q;
        let mut t = self.t;
        self.lamp.t = self.lamp.t.max(t - 0.2);
        s.lamp(q.light, t, 0.25, 0.85);
        let mut h = self.lamp;
        s.home(&mut h, 1.5);
        for x in [self.a, self.b] { let mut x = x; x.t = x.t.max(t - 0.6); if s.now(q.lid, Dof::RX, x.t) < 1.0 { s.home(&mut x, 0.9); } }
        self.at_work(s, t + 0.3);
        t = self.asks(s, t + 0.2, 0);
        s.say(t + 0.1, Voice::Head, "next");
        for (i, b) in q.bead.into_iter().enumerate() { if s.now(b, Dof::Size, t) > -0.5 { s.go(b, Dof::Size, t + 0.05 * i as f32, 0.05, -1.0, Ease::Line); } }
        for e in 0..2 { s.lid(0, e, t, 0.4, None); }
        self.look(t - 0.1, Spot::On(q.flap[0], Vec3::ZERO));
        self.look(t + 1.1, self.eyes());
        self.look(t + 2.2, Spot::at([-4.0, 2.4, -1.0]));
        s.fight(0, t, 0.4, 0.15);
        s.go(self.d.frame, Dof::X, t + 0.3, 1.6, 0.0, Ease::Soft);
        // ---- whoever went out with a hat on is somebody else when they come in again, and sits down
        if s.now(q.shade, Dof::Size, t) < -0.5 {
            for b in [q.shade, q.hat] { s.go(b, Dof::Size, t + 0.6, 0.05, 0.0, Ease::Line); s.go(b, Dof::Wide, t + 0.9, 0.5, 0.0, Ease::Soft); }
            s.lamp(q.pane, t + 0.7, 0.3, 1.0);
            s.go(q.shade, Dof::X, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.hat, Dof::X, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.hat, Dof::Y, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.shade, Dof::Y, t + 1.7, 0.6, SITS, Ease::Soft);
            s.go(q.sleeve, Dof::RZ, t + 1.7, 0.6, -24.0, Ease::Soft);
        }
        s.go(q.carriage, Dof::X, t + 0.8, 0.5, 0.0, Ease::Soft);
        s.go(q.sheet, Dof::Long, t + 0.8, 0.9, -0.28, Ease::Notch(4));
        self.d.goes(s, t + 0.25)
    }
    /// The bulb is turned up, or down. Whoever it shines on screws up their eyes.
    fn glares(&mut self, s: &mut Score, t: f32, v: f32) {
        s.lamp(self.q.light, t, 0.05, v);
        s.sound(t, "arm.mill.switch", self.shade(), 0.45, 1.2);
        if !self.wakes || v < 1.2 { return; }
        for e in 0..2 { s.lid(0, e, t + 0.06, 0.09, Some(0.42)); s.lid(0, e, t + 0.7, 0.6, Some(0.72)); s.lid(0, e, t + 1.6, 0.6, None); }
    }
    fn bead(&self, s: &mut Score, i: usize, t: f32, on: bool) {
        s.go(self.q.bead[i], Dof::Size, t, 0.03, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// It nods, as people do who have not listened.
    fn nods(&self, s: &mut Score, t: f32, deg: f32) {
        let was = s.now(self.q.registrar, Dof::RX, t);
        s.go(self.q.registrar, Dof::RX, t, 0.22, was - deg, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t + 0.22, 0.34, was, Ease::Soft);
    }
    /// They shake their head: no. No, that is not how it was.
    fn no(&mut self, t: f32, times: usize) {
        let (a, b) = (self.before(1.0, 42.0, 0.0), self.before(1.0, -38.0, 0.0));
        for i in 0..times { self.look(t + 0.26 * i as f32, Spot::At(if i % 2 == 0 { a } else { b })); }
        self.look(t + 0.26 * times as f32, self.eyes());
    }
    /// They pull at what holds them, for so long; and have tried it.
    fn pulls(&self, s: &mut Score, t: f32, secs: f32, much: f32) {
        s.fight(0, t, 0.15, much);
        s.fight(0, t + secs, 0.5, 0.12);
        for i in 0..2 { s.fist(0, i, t, 0.12, Some(1.0)); s.fist(0, i, t + secs + 0.2, 0.5, Some(0.25)); s.fist(0, i, t + secs + 1.2, 0.1, None); }
        s.sound(t + 0.1, "arm.mill.strap", Spot::On(self.d.swing, Vec3::ZERO), 0.35, 0.9);
    }
    /// What it has in its left hand is laid on the desk, where the others lie.
    fn lays_down(&mut self, s: &mut Score, copy: usize) -> f32 {
        let mut h = self.a;
        s.point(&h, self.way([-0.35, -0.75, -0.55]), 0.4);
        s.to(&mut h, Spot::At(self.lies_at(copy) + Vec3::Y * 0.05 + (there([0.10, 0.0, 0.10]) - Vec3::from(DESK))), 0.55 * self.slow, Ease::Soft);
        s.returns(self.rig, self.q.copy[copy], h.t - 0.10, 0.12, Ease::Soft, [0.0; 3]);
        s.open(&h, 0.7, 0.18, Ease::Out);
        s.wait(&mut h, 0.12);
        s.sound(h.t, "arm.mill.paper", Spot::At(self.lies_at(copy)), 0.35, 1.0);
        self.a = h;
        h.t
    }
    fn lies_at(&self, copy: usize) -> Vec3 {
        self.rig.bones[self.q.copy[copy] as usize].rest.translation.into()
    }
    /// A hand takes it up again from there.
    fn takes_up(&mut self, s: &mut Score, copy: usize, t: f32) {
        let mut h = self.a;
        h.t = h.t.max(t);
        let at = self.lies_at(copy) + (there([0.10, 0.03, 0.10]) - Vec3::from(DESK));
        s.point(&h, self.way([-0.35, -0.75, -0.55]), 0.4);
        s.open(&h, 0.6, 0.3, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.12), 0.45 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(at), 0.18, Ease::Oil);
        s.open(&h, 0.06, 0.12, Ease::Hit);
        s.rides(self.rig, self.q.copy[copy], h.t, 0.10, Spot::On(self.rig.arms[self.q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Soft, [0.0; 3]);
        s.sound(h.t, "arm.mill.rustle", Spot::At(at), 0.35, 1.1);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.28), 0.30, Ease::Out);
        self.a = h;
    }
    /// White: a drawer behind it opens, before it has reached for it. It is put away there, and the drawer shuts by itself.
    fn files(&mut self, s: &mut Score, copy: usize) -> f32 {
        const N: usize = 10;
        let q = self.q;
        let mut h = self.a;
        let c = cell(OPENS[N][0], OPENS[N][1]);
        self.drawer(s, N, h.t, 0.5, 0.42);
        self.turns(s, h.t + 0.1, 0.5, c);
        s.point(&h, Way::Dir(Vec3::new(-0.10, -0.75, 0.65)), 0.6);
        s.to(&mut h, Spot::At(c + Vec3::new(0.05, 0.52, -0.34)), 0.75 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(c + Vec3::new(0.05, 0.30, -0.30)), 0.30, Ease::Oil);
        s.open(&h, 0.7, 0.15, Ease::Out);
        s.go(q.copy[copy], Dof::Size, h.t + 0.02, 0.10, -1.0, Ease::Line);
        s.sound(h.t, "arm.mill.leaf", Spot::At(c), 0.4, 1.0);
        s.to(&mut h, Spot::At(c + Vec3::new(0.10, 0.50, -0.55)), 0.35, Ease::Out);
        let e = self.drawer(s, N, h.t - 0.05, 0.20, 0.0);
        s.returns(self.rig, q.copy[copy], h.t + 0.3, 0.05, Ease::Line, [0.0; 3]);
        s.cue(e, What::Jolt(0.04));
        s.home(&mut h, 0.9);
        self.a = h;
        self.at_work(s, e + 0.1);
        e
    }
    /// Pink: into the brass mouth at the edge of the desk. One hears it.
    fn feeds(&mut self, s: &mut Score, copy: usize) -> f32 {
        let q = self.q;
        let mut h = self.a;
        let m = there(MOUTH);
        s.point(&h, Way::Dir(Vec3::NEG_Y), 0.4);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.46), 0.55 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.36), 0.30, Ease::Oil);
        // it has it by the edge; and draws
        let long = 1.5 * self.slow;
        let c = q.copy[copy];
        let down = Quat::from_rotation_y(YAW.to_radians()) * Quat::from_rotation_x(PI * 0.5);
        s.rides(self.rig, c, h.t, 0.08, Spot::At(m + Vec3::Y * 0.17), down, Ease::Soft, [0.0; 3]);
        s.open(&h, 0.8, 0.2, Ease::Out);
        s.rides(self.rig, c, h.t + 0.10, long, Spot::At(m - Vec3::Y * 0.18), down, Ease::Notch(7), [0.0; 3]);
        s.go(c, Dof::Size, h.t + long, 0.08, -1.0, Ease::Line);
        s.hum_to(h.t + 0.05, long + 0.2, "arm.on.mill.screws", Spot::At(m), [0.8, 0.5], [1.5, 1.2]);
        s.sound(h.t + 0.05, "arm.mill.chew", Spot::At(m), 0.7, 1.5);
        let mut t = h.t;
        while t < h.t + long + 0.2 { for (i, b) in q.teeth.into_iter().enumerate() { s.go(b, Dof::Z, t, 0.05, if i == 0 { 0.012 } else { -0.012 }, Ease::Line); s.go(b, Dof::Z, t + 0.05, 0.06, 0.0, Ease::Line); } t += 0.13; }
        s.set(q.strips, Dof::Long, -0.95);
        s.go(q.strips, Dof::Size, h.t + 0.25, 0.02, 0.0, Ease::Line);
        s.go(q.strips, Dof::Long, h.t + 0.25, long, 0.0, Ease::Notch(7));
        s.go(q.strips, Dof::Y, h.t + 0.3 + long, 0.35, -0.42, Ease::In);
        s.go(q.strips, Dof::Size, h.t + 0.62 + long, 0.03, -1.0, Ease::Line);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.62), 0.4, Ease::Out);
        s.returns(self.rig, c, h.t + long, 0.02, Ease::Line, [0.0; 3]);
        s.wait(&mut h, (long - 0.4).max(0.1));
        self.a = h;
        h.t
    }
    /// A stamp is taken from its row, wetted, and brought down on whatever lies there.
    fn stamps(&mut self, s: &mut Score, t: f32, n: usize, copy: usize) -> f32 {
        let (q, rig) = (self.q, self.rig);
        let mut h = self.b;
        h.t = h.t.max(t);
        let b = q.stamp[n];
        let at: Vec3 = rig.bones[b as usize].rest.translation.into();
        let (pad, on) = (there([-0.60, 0.965, -0.70]), self.lies_at(copy));
        let k = self.slow;
        s.point(&h, self.way([0.05, -1.0, -0.20]), 0.5);
        s.open(&h, 0.55, 0.4, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.30), 0.55 * k, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.11), 0.22, Ease::Oil);
        s.open(&h, 0.10, 0.12, Ease::Hit);
        s.wait(&mut h, 0.10);
        let tool = rig.arms[q.b].tool;
        let l = rig.arms[q.b].l3;
        // (it stands upright in the hand, whichever way that is turned)
        s.rides(rig, b, h.t, 0.03, Spot::On(tool, Vec3::new(0.0, -l - 0.10, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.to(&mut h, Spot::At(pad + Vec3::Y * 0.26), 0.35 * k, Ease::Soft);
        for _ in 0..2 { s.to(&mut h, Spot::At(pad + Vec3::Y * 0.125), 0.10, Ease::Hit); s.sound(h.t, "arm.mill.press", Spot::At(pad), 0.3, 1.4); s.to(&mut h, Spot::At(pad + Vec3::Y * 0.20), 0.12, Ease::Out); }
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.42), 0.45 * k, Ease::Soft);
        s.wait(&mut h, 0.25 + 0.9 * self.c);
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.115), 0.09, Ease::Hit);
        let e = h.t;
        s.sound(e - 0.02, "arm.mill.stamp", Spot::At(on), 0.9, 1.1);
        s.cue(e, What::Jolt(0.05));
        s.wait(&mut h, 0.18);
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.30), 0.30, Ease::Out);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.26), 0.45 * k, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.11), 0.22, Ease::Oil);
        s.returns(rig, b, h.t, 0.05, Ease::Line, [0.0; 3]);
        s.open(&h, 0.6, 0.15, Ease::Out);
        s.wait(&mut h, 0.08);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.30), 0.25, Ease::Out);
        s.home(&mut h, 0.8);
        self.b = h;
        e
    }

    // ------------------------------------------------------------- what is asked

    /// Name. Number. Last address. It writes as fast as they speak; and when they have done, it goes on writing.
    fn particulars(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        let (near, up) = (self.before(0.86 - 0.14 * c, 34.0, 12.0), self.on_them());
        self.shines(s, t - 0.5, near, up, 1.0, Ease::Soft);
        let l = self.lamp.t;
        self.glares(s, l - 0.1, 1.55);
        self.look(l, self.shade());
        self.look(l + 0.9, self.eyes());
        // ---- your name
        t = self.asks(s, t, 1);
        s.say(t, Voice::Head, "name");
        // (one who takes its time over it looks at them, and writes all the same)
        if c > 0.45 { self.turns(s, t, 0.6, self.face()); }
        t += s.dice.range(0.8, 1.3) * k;
        s.deed(t, Deed::Ask);
        let d = s.dice.range(1.3, 1.9);
        self.says(s, t, "name", d, 0.75);
        self.draws(s, t, d, 6.0, 6.0);
        let e = self.types(s, t + 0.10, d, 9.0, 0.5);
        // ---- and before they have said all of it the next one falls
        t = self.asks(s, e - 0.15 + 0.7 * c, 2);
        s.say(t, Voice::Head, "address");
        self.look(t - 0.1, Spot::On(q.flap[2], Vec3::ZERO));
        t = (t + 0.6 * k).max(e + 0.1);
        s.deed(t, Deed::Ask);
        // the drawer it belongs in has opened. There is a card in it already
        let n = [2usize, 5, 7][s.dice.below(3)];
        self.drawer(s, n, t + 0.7, 0.9, 0.36);
        let d = s.dice.range(2.0, 2.8);
        self.says(s, t, "address", d, 0.8);
        self.look(t + 0.2, self.eyes());
        self.look(t + 1.2, Spot::On(q.drawer[n], Vec3::new(0.0, 0.1, 0.25)));
        self.draws(s, t, d + 0.4, 8.0, 7.0);
        // ---- they have said it. It goes on
        let more = 2.2 + 3.6 * c;
        let e = self.types(s, t + 0.10, d + more, 11.0, 0.55);
        let u = t + d;
        self.look(u + 0.3, self.eyes());
        self.look(u + 1.0, Spot::On(q.sheet, Vec3::ZERO));
        s.say(u + 1.2, Voice::Victim, "more");
        s.cue(u + 1.2, What::Dread(0.35));
        if c > 0.45 {
            // (its hands lie on the desk, and it looks at them)
            self.look(u + 2.4, Spot::At(there([0.42, 0.98, -0.62])));
            self.look(u + 3.3, self.eyes());
            self.shines(s, u + 1.6, self.before(0.52, 20.0, 4.0), self.on_them(), 2.4, Ease::Oil);
            self.pulls(s, u + 3.4, 0.9, 0.6);
        }
        // ---- out with it, down with it; and the board turns over four times, and comes to a stop at none of them
        self.takes_sheet(s, e + 0.15, 0);
        let laid = self.lays_down(s, 0);
        let n = { let g = self.j.grade as usize; if s.dice.chance(0.3) { s.dice.below(4) } else { [3, 1, 1, 0, 2, 0][g.min(5)] } };
        let hit = self.stamps(s, laid - 0.7, n, 0);
        let mut x = laid - 0.5;
        let mut i = s.dice.below(4);
        while x < hit - 0.35 { x = self.asks(s, x, 12 + i % 4) + if c > 0.45 { 0.34 } else { 0.12 }; i += 1; }
        self.look(laid - 0.4, Spot::On(q.flap[12], Vec3::ZERO));
        self.look(hit - 0.3, Spot::On(q.stamp[n], Vec3::ZERO));
        s.say(hit + 0.25, Voice::Victim, "which");
        self.takes_up(s, 0, hit + 0.4);
        let e = self.files(s, 0);
        self.drawer(s, [2usize, 5, 7][0], e, 0.0, 0.0);
        for n in [2usize, 5, 7] { if s.now(q.drawer[n], Dof::Z, e) < -0.1 { self.drawer(s, n, e + 0.1, 0.18, 0.0); } }
        s.deed(e, Deed::Serve(0));
        self.look(e, self.eyes());
        self.t = e + 0.5 * k;
    }
}
impl Interview<'_> {
    /// Who else is at home. They say nobody. Then a drawer comes out of the wall, as long as it has to be, with something in it that they know.
    fn who_else(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        // ---- the lamp minds the paper. It is not about them
        self.shines(s, t - 0.6, there([0.22, 1.92, -1.02]), Way::To(Spot::At(there([0.0, 1.30, -0.55]))), 1.0, Ease::Soft);
        t = self.asks(s, t, 3);
        s.say(t, Voice::Head, "else");
        self.turns(s, t, 0.6 * k, self.face());
        t += s.dice.range(1.0, 1.6) * k;
        s.deed(t, Deed::Ask);
        let d = s.dice.range(0.7, 1.1);
        self.look(t - 0.4, self.eyes());
        self.says(s, t, "nobody", d, 0.55);
        // (they have looked away while they said it)
        self.look(t + 0.35, Spot::On(self.d.piece, Vec3::new(-0.6, -2.4, -2.0)));
        self.look(t + 1.3, self.eyes());
        // ---- and the needles go from one edge of the paper to the other
        self.draws(s, t + 0.10, d + 0.7, 21.0, 12.0);
        t += d + 0.5;
        let needles = there([0.86, 1.10, -0.76]);
        self.turns(s, t, 0.5, needles);
        self.look(t + 0.5, Spot::At(needles));
        t += 0.9 * k;
        self.turns(s, t, 0.8 * k, self.face());
        self.shines(s, t, self.before(0.92, 38.0, 20.0), self.on_them(), 1.5, if c > 0.5 { Ease::Stalk } else { Ease::Soft });
        self.look(t + 0.7, self.shade());
        t = self.lamp.t;
        // ---- it does not call them liars. A drawer opens
        let mut what = [0usize, 1, 2, 3];
        for i in (1..4).rev() { let j = s.dice.below(i + 1); what.swap(i, j); }
        let n = 1 + (c * 2.3) as usize;
        let tray = Spot::On(q.end, Vec3::new(0.0, 0.10, 0.16));
        let over = Vec3::new(FAR[0] - 0.22, FAR[1] + 0.62, FAR[2] - COMES - 0.05);
        for (i, w) in what.into_iter().take(n).enumerate() {
            self.lies(s, w, t, true);
            let secs = [1.7f32, 1.0, 1.0][i] * k;
            self.look(t + 0.25, Spot::On(q.end, Vec3::ZERO));
            self.shines(s, t + secs * 0.5, over, Way::To(Spot::At(Vec3::new(FAR[0], FAR[1] + 0.05, FAR[2] - COMES + 0.16))), 0.9, Ease::Soft);
            let e = self.comes_out(s, t, secs, 1.0, if i == 0 { Ease::Stalk } else { Ease::Oil });
            self.look(e - 0.1, tray);
            s.cue(e + 0.2, What::Dread(0.45 + 0.15 * i as f32));
            s.say(e + 0.45, Voice::Victim, if i == 0 { "know" } else { "hers" });
            if i == 0 { self.pulls(s, e + 0.3, 0.8, 0.75); } else { for h in 0..2 { s.fist(0, h, e + 0.2, 0.2, Some(1.0)); s.fist(0, h, e + 1.6, 0.6, Some(0.3)); s.fist(0, h, e + 2.4, 0.1, None); } }
            for l in 0..2 { s.lid(0, l, e + 0.05, 0.12, Some(1.15)); s.lid(0, l, e + 1.3, 0.7, None); }
            t = e + s.dice.range(1.3, 1.9) + 0.9 * c;
            if i + 1 < n {
                // (it goes in again with it. They look after it)
                t = self.comes_out(s, t, 0.7, 0.0, Ease::In);
                self.lies(s, w, t, false);
                s.sound(t, "arm.mill.drawer", Spot::On(q.end, Vec3::ZERO), 0.6, 0.8);
                t += 0.35;
            }
        }
        let last = what[n - 1];
        // ---- where to
        t = self.asks(s, t, 4);
        s.say(t, Voice::Head, "where");
        self.look(t + 0.1, self.eyes());
        t += 0.9 * k;
        s.deed(t, Deed::Ask);
        // ---- they keep their mouth shut. It has time. One finger after another
        let wait = 1.6 + 3.4 * c;
        let mut h = s.hand_at(q.b, t);
        while h.t < t + wait { for v in [0.6f32, 0.15] { s.open(&h, v, 0.11, Ease::Hit); s.wait(&mut h, 0.15); s.sound(h.t, "arm.mill.finger", Spot::At(there([-0.42, 0.96, -0.62])), 0.25, 1.0 + 0.15 * v); } let w = s.dice.range(0.10, 0.55); s.wait(&mut h, w); }
        self.b = h;
        self.look(t + 0.5, tray);
        self.look(t + 1.1 + c, self.shade());
        self.look(t + 1.7 + 2.0 * c, tray);
        if self.wakes { s.smile(0, t, 0.3, Some(-0.7)); s.smile(0, t + wait + 1.0, 0.5, None); }
        t += wait;
        let tells = s.dice.chance(0.30 + 0.30 * c);
        if tells {
            // ---- quietly; and it writes it down at once, and does not look up
            self.look(t, self.eyes());
            self.says(s, t + 0.2, "tell", 1.3, 0.28);
            self.look(t + 1.6, tray);
            t = self.types(s, t + 0.5, 1.5, 10.0, 0.5);
        } else {
            // ---- they have looked at the door. Only just; and it has turned its head to the door as well
            let door = Vec3::new(2.4, 1.6, 2.1);
            self.look(t, Spot::At(door));
            self.look(t + 0.55, self.eyes());
            self.turns(s, t + 0.5, 0.45 * k, door);
            self.shines(s, t + 0.5, Vec3::new(-0.35, 2.25, -0.10), Way::To(Spot::At(door)), 0.8, Ease::Soft);
            self.turns(s, t + 1.7 * k, 0.45 * k, self.face());
            s.say(t + 2.0 * k, Voice::Head, "thanks");
            s.cue(t + 2.0 * k, What::Dread(0.6));
            self.look(t + 1.8 * k, tray);
            self.at_work(s, t + 2.8 * k);
            t = self.types(s, t + 2.9 * k, 1.3, 10.0, 0.5);
        }
        // ---- a yellow one. It is rolled up, put into the brass mouth; and gone
        self.takes_sheet(s, t + 0.15, 1);
        self.comes_out(s, t + 0.9, 1.1, 0.0, Ease::Soft);
        self.lies(s, last, t + 2.0, false);
        self.look(t + 0.3, Spot::On(q.copy[1], Vec3::ZERO));
        let up = self.up_the_tube(s, 1);
        self.look(up - 0.45, Spot::On(q.lid, Vec3::ZERO));
        self.look(up - 0.1, Spot::at([-0.9, 3.8, 1.9]));
        s.sound(up + 0.5, "arm.mill.tube", Spot::at([1.6, 4.6, 2.3]), 0.5, 0.8);
        // ---- and behind the pane somebody puts a coat on
        let out = self.puts_a_coat_on(s, up + 0.9);
        s.say(up + 2.2, Voice::Victim, "coat");
        s.cue(up + 2.4, What::Dread(0.8));
        self.shines(s, up + 0.8, Vec3::new(-0.35, 2.30, -0.30), Way::To(Spot::at([2.5, 1.7, 2.1])), 1.0, Ease::Soft);
        self.pulls(s, up + 3.0, 2.2, 0.95);
        s.deed(up + 1.0, Deed::Serve(1));
        self.look(out - 0.4, self.eyes());
        self.look(out + 0.7, Spot::at([2.5, 1.7, 2.1]));
        if c > 0.5 { self.turns(s, up + 1.2, 0.8, self.face()); self.nods(s, out - 0.6, 9.0); }
        self.t = (out + 0.2 + 0.8 * c).max(self.a.t - 0.4);
    }

    /// A sum, seven figures backwards, a song. For the sum they are given a hand, to count on.
    fn skills(&mut self, s: &mut Score) {
        let (q, c, k, rig) = (self.q, self.c, self.slow, self.rig);
        let mut t = self.t;
        self.shines(s, t - 0.5, self.before(0.95, 36.0, 26.0), self.on_them(), 1.0, Ease::Soft);
        let l = self.lamp.t;
        s.lamp(q.light, l - 0.2, 0.2, 1.15);
        // ---- twice seventeen
        t = self.asks(s, t, 6);
        s.say(t, Voice::Head, "sum");
        self.look(t - 0.1, Spot::On(q.flap[6], Vec3::ZERO));
        self.look(t + 0.9, self.eyes());
        t += 0.8 * k;
        s.deed(t, Deed::Ask);
        let side = s.dice.below(2);
        let (w, cuff) = if side == 0 { (J::WristL, self.d.cuffs[0]) } else { (J::WristR, self.d.cuffs[1]) };
        let free = self.j.has & (if side == 0 { Part::ArmL } else { Part::ArmR }).bit() != 0;
        if free {
            // (a small kindness: one of their hands is let go. They hold it before their eyes, as if they had not seen it for a long time)
            self.d.lets_go(s, w, t);
            s.pin(0, w, t + 0.05, 0.10, Spot::On(cuff, Vec3::ZERO), 0.0, Ease::Out);
            let x = Spot::At(self.before(0.36 * self.k, if side == 0 { -12.0 } else { 20.0 }, -14.0));
            s.pin(0, w, t + 0.35, 0.65 * k, x, 0.85, Ease::Soft);
            let up = Spot::At(self.before(0.34 * self.k, if side == 0 { -10.0 } else { 18.0 }, 2.0));
            self.look(t + 0.5, up);
            let mut u = t + 1.15 * k;
            for i in 0..s.dice.int(3, 5) { s.fist(0, side, u, 0.10, Some(1.0)); s.fist(0, side, u + 0.22, 0.10, Some(0.0)); s.lips(0, u, 0.06, Some(0.35)); s.lips(0, u + 0.14, 0.08, Some(0.0)); u += [0.50, 0.44, 0.55, 0.42, 0.50][i as usize % 5] * (0.8 + 0.4 * c); }
            s.lips(0, u, 0.0, None);
            t = u;
            self.look(t, self.eyes());
            self.says(s, t, "sum", 0.6, 0.6);
            t += 0.75;
            // (one could do a good deal with a hand)
            self.look(t + 0.1, Spot::On(self.d.cuffs[1 - side], Vec3::ZERO));
            let y = Spot::On(self.d.cuffs[1 - side], Vec3::new(if side == 0 { 0.16 } else { -0.16 }, 0.02, -0.06));
            s.pin(0, w, t + 0.1, 0.55 * k, y, 0.8, Ease::Soft);
            let more = 0.25 + 0.7 * c;
            for i in 0..3 { s.fist(0, side, t + 0.7 * k + 0.2 * i as f32, 0.1, Some(if i % 2 == 0 { 1.0 } else { 0.4 })); }
            t += 0.65 * k + more;
            // and it goes back to where it was, faster than they can think of it
            s.pin(0, w, t, 0.26, Spot::On(cuff, Vec3::ZERO), 1.0, Ease::Snap);
            s.sound(t + 0.22, "arm.mill.cuff", Spot::On(cuff, Vec3::ZERO), 0.7, 1.0);
            s.cue(t + 0.24, What::Hurt(0.12));
            s.fist(0, side, t + 0.26, 0.05, Some(0.0));
            s.fist(0, side, t + 0.8, 0.3, None);
            self.look(t + 0.2, Spot::On(cuff, Vec3::ZERO));
            self.look(t + 1.0, self.eyes());
        } else {
            // (it has let go of a hand that is not there)
            self.d.lets_go(s, w, t);
            self.look(t + 0.5, Spot::On(cuff, Vec3::ZERO));
            self.look(t + 1.5, self.eyes());
            self.says(s, t + 1.9, "sum", 0.6, 0.6);
            t += 2.7;
        }
        t = self.types(s, t + 0.25, 0.28, 8.0, 0.55);
        // ---- seven figures. The beads count along; and back
        t = self.asks(s, t + 0.25, 7);
        s.say(t, Voice::Head, "figures");
        self.look(t, Spot::On(q.flap[7], Vec3::ZERO));
        t += 0.9 * k;
        let rounds = 1 + (c * 1.9 + s.dice.unit() * 0.5) as usize;
        for r in 0..rounds {
            for i in 0..7 { self.bead(s, 1 + i, t, true); self.strikes(s, s.dice.clone().below(BARS), t, 1.0); s.sound(t + 0.04, "arm.mill.type", Spot::On(q.carriage, Vec3::ZERO), 0.5, 0.9 + 0.03 * ((i * 5) % 7) as f32); let v = s.dice.range(0.24, 0.32); s.dice.below(3); t += v; }
            self.look(t - 0.6, self.eyes());
            t += 0.35;
            if r == 0 { s.deed(t, Deed::Ask); s.say(t, Voice::Victim, "figures"); }
            let last = r + 1 == rounds;
            let gets = if last { if c < 0.4 { s.dice.int(4, 7) } else { 7 } } else { s.dice.int(2, 4) };
            // (they look at nothing at all while they do it)
            self.look(t + 0.2, Spot::At(self.before(1.2, 10.0, 34.0)));
            for i in 0..gets { let v = 0.34 + 0.05 * i as f32 + 0.22 * r as f32; s.lips(0, t, 0.06, Some(0.7)); s.lips(0, t + 0.15, 0.08, Some(0.0)); self.bead(s, 7 - i as usize, t + 0.12, false); s.go(q.needle[(i % 3) as usize], Dof::RY, t, 0.05, 9.0, Ease::Hit); s.go(q.needle[(i % 3) as usize], Dof::RY, t + 0.06, 0.12, 0.0, Ease::Soft); t += v; }
            s.lips(0, t, 0.0, None);
            if gets < 7 {
                // ---- they have lost it. Nobody says anything
                self.look(t + 0.1, self.eyes());
                for h in 0..2 { s.fist(0, h, t, 0.25, Some(0.9)); s.fist(0, h, t + 1.4, 0.4, None); }
                t += 0.9 + 1.3 * c;
                if !last { for i in 0..7 { self.bead(s, 1 + i, t, false); } s.sound(t, "arm.mill.snick", Spot::On(q.flap[7], Vec3::ZERO), 0.5, 0.8); s.say(t + 0.1, Voice::Head, "again"); t += 0.7; }
                else { for i in 0..7 { if s.now(q.bead[1 + i], Dof::Size, t) > -0.5 { self.bead(s, 1 + i, t + 0.03 * i as f32, false); } } }
            }
        }
        t = self.types(s, t + 0.2, 0.7, 10.0, 0.5);
        // ---- a song
        t = self.asks(s, t + 0.2, 8);
        s.say(t + 0.05, Voice::Head, "song");
        self.look(t, Spot::On(q.flap[8], Vec3::ZERO));
        self.look(t + 1.0, self.eyes());
        s.deed(t + 0.8 * k, Deed::Ask);
        // its hands lie down in one another, the lamp steps back
        for (n, x) in [(q.a, 1.0f32), (q.b, -1.0)] {
            let mut h = s.hand_at(n, (t + 0.5).max(if n == q.a { self.a.t } else { self.b.t }));
            s.point(&h, self.way([-x * 0.9, -0.35, -0.25]), 0.7);
            s.open(&h, 0.35, 0.5, Ease::Soft);
            s.to(&mut h, Spot::At(there([x * 0.075, 1.055 + 0.02 * x, -0.80])), 1.0, Ease::Soft);
            s.open(&h, 0.08, 0.4, Ease::Soft);
            if n == q.a { self.a = h } else { self.b = h }
        }
        self.shines(s, t + 0.6, self.before(1.25, 52.0, 24.0), self.on_them(), 1.6, Ease::Soft);
        s.lamp(q.light, t + 0.6, 1.4, 0.72);
        t += (1.5 + 1.2 * c) * k;
        let long = s.dice.range(6.2, 8.0) + 3.0 * c;
        let from = t;
        s.say(from, Voice::Victim, "song");
        s.hum_to(from + 0.2, long - 0.2, "arm.on.mill.song", Spot::Limb(J::Neck, Vec3::new(0.0, 0.2, -0.2)), [0.35, 0.6], [1.02, 1.0]);
        let beat = s.dice.range(0.50, 0.62);
        let mut u = from + 0.2;
        let mut i = 0;
        while u < from + long - 0.2 { let v = s.dice.range(0.4, 0.95) * if i % 8 == 7 { 0.15 } else { 1.0 }; s.lips(0, u, 0.12, Some(v)); s.lips(0, u + beat * 0.62, 0.12, Some(v * 0.35)); u += beat; i += 1; }
        // (first as one sings before somebody. Then as one sings)
        self.look(from + 1.2, Spot::At(self.before(1.6, 60.0, 6.0)));
        self.look(from + 3.4, Spot::At(self.before(1.6, 30.0, 22.0)));
        for e in 0..2 { s.lid(0, e, from + 2.6, 0.9, Some(0.18)); }
        for h in 0..2 { s.fist(0, h, from + 1.4, 1.0, Some(0.15)); }
        s.fight(0, from + 0.6, 1.0, 0.0);
        // ---- it listens; everything does. All the drawers open by a finger's breadth, those nearest to them first
        let mut near: Vec<(usize, f32)> = (0..13).map(|n| (n, cell(OPENS[n][0], OPENS[n][1]).distance(Vec3::new(ASIDE, 2.1, WALL[2])))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (i, (n, _)) in near.iter().enumerate() { let v = s.dice.range(0.07, 0.15); s.go(q.drawer[*n], Dof::Z, from + 1.0 + 0.24 * i as f32, 1.3, -v, Ease::Soft); }
        self.turns(s, from + 0.8, 1.2, self.face() + Vec3::Y * 0.10);
        let mut u = from + 1.6;
        let mut x = 1.0;
        while u < from + long - 1.0 { u = s.go(q.registrar, Dof::RZ, u, beat * 4.0, 7.0 * x, Ease::Soft); x = -x; }
        self.draws(s, from + 0.6, long - 0.8, 5.0, 1.0 / beat);
        s.go(q.shade, Dof::RZ, from + 1.8, 1.4, 9.0, Ease::Soft);
        s.go(q.shade, Dof::Y, from + 1.8, 1.4, SITS + 0.07, Ease::Soft);
        // ---- and in the middle of a line it has heard enough
        t = from + long;
        s.sound(t, "arm.mill.home", Spot::On(q.carriage, Vec3::ZERO), 0.8, 1.0);
        s.lips(0, t, 0.05, Some(0.0));
        s.lips(0, t + 1.2, 0.0, None);
        for n in 0..13 { s.go(q.drawer[n], Dof::Z, t + 0.02, 0.09, 0.0, Ease::Hit); }
        s.sound(t + 0.09, "arm.mill.drawer", Spot::On(q.drawer[6], Vec3::ZERO), 1.0, 0.7);
        s.sound(t + 0.10, "arm.mill.slot", Spot::On(q.drawer[2], Vec3::ZERO), 0.9, 0.6);
        s.cue(t + 0.10, What::Jolt(0.22));
        s.cue(t + 0.12, What::Dread(0.4));
        s.go(q.registrar, Dof::RZ, t, 0.12, 0.0, Ease::Hit);
        self.at_work(s, t + 0.05);
        s.go(q.shade, Dof::RZ, t, 0.2, 0.0, Ease::Hit);
        s.go(q.shade, Dof::Y, t, 0.3, SITS, Ease::Hit);
        for e in 0..2 { s.lid(0, e, t + 0.03, 0.05, Some(1.2)); s.lid(0, e, t + 0.9, 0.5, None); }
        for h in 0..2 { s.fist(0, h, t, 0.06, Some(1.0)); s.fist(0, h, t + 1.0, 0.4, None); }
        s.fight(0, t, 0.06, 0.6);
        s.fight(0, t + 0.5, 0.6, 0.1);
        self.look(t + 0.05, self.eyes());
        s.lamp(q.light, t, 0.05, 1.3);
        s.say(t + 0.7, Voice::Head, "enough");
        for h in [&mut self.a, &mut self.b] { h.t = h.t.max(t + 0.1); }
        let (mut a, mut b) = (self.a, self.b);
        s.home(&mut a, 0.4);
        s.home(&mut b, 0.4);
        (self.a, self.b) = (a, b);
        t = self.types(s, t + 0.8 + 0.5 * c, 0.42, 9.0, 0.6);
        s.deed(t + 0.2, Deed::Serve(2));
        self.takes_sheet(s, t + 0.2, 0);
        self.t = (self.files(s, 0) + 0.2).max(t);
        let _ = rig;
    }
}
impl Interview<'_> {
    /// One question. The board falls again and it is the same one; a bead is lit, the lamp has come nearer by so much; and there is one more line on the sheet, of the same length.
    fn sane(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        // (whoever is in a hurry asks five times, and writes the other four down by itself. Nine lines have to be on it)
        let real = if c < 0.35 { 5 } else { 9 };
        // how far off the lamp is, how far round, how far up, each time
        let far = |i: usize| 1.28 - (1.28 - 0.30) * (i as f32 / (real - 1) as f32).powf(1.15);
        let side = s.dice.sign();
        let round = |i: usize| 24.0 + 16.0 * side * (1.0 - i as f32 / 8.0) - 14.0 * (i as f32 / 8.0);
        let up = |i: usize| 30.0 - 26.0 * i as f32 / (real - 1) as f32;
        let kind = c > 0.55 && s.dice.chance(0.75);
        self.shines(s, t - 0.6, self.before(far(0), round(0), up(0)), self.on_them(), 1.0, Ease::Soft);
        let l = self.lamp.t;
        self.glares(s, l - 0.1, 1.3);
        let mut turn = 0;
        for i in 0..real {
            // ---- the same again
            t = self.asks(s, t, 9);
            if i > 0 {
                let e = if i % 3 == 0 { Ease::Snap } else { Ease::Hit };
                self.shines(s, t, self.before(far(i), round(i), up(i)), self.on_them(), 0.34, e);
                s.sound(t + 0.02, "arm.mill.pawl", self.shade(), 0.35 + 0.05 * i as f32, 0.9 + 0.05 * i as f32);
                s.lamp(q.light, t + 0.1, 0.1, 1.3 + 0.07 * i as f32);
            }
            self.bead(s, i, t, true);
            s.sound(t, "arm.mill.tick", Spot::On(q.bead[i], Vec3::ZERO), 0.5, 1.0);
            if i == 0 { s.say(t, Voice::Head, "who"); } else if i % 3 == 2 && i + 1 < real { s.say(t, Voice::Head, "again"); }
            if [0, 2, 4, 6].contains(&i) { s.deed(t + 0.4, Deed::Ask); }
            // ---- and the answer. It is the same as well; only they say it otherwise each time
            let (wait, d, loud) = match i { 0 => (0.7, 1.0, 0.7), 1 => (0.35, 0.9, 0.75), 2 => (0.6, 1.1, 0.6), 3 => (0.9, 1.0, 0.7), 4 => (0.3, 0.8, 0.95), 5 => (0.25, 1.3, 1.0), 6 => (1.5, 1.2, 0.35), 7 => (1.0, 0.0, 0.0), _ => (1.7, 1.0, 0.18) };
            let u = t + wait * k;
            let last = i + 1 == real;
            if last {
                // ---- it has time. It has its hands in its lap. And then the answer is another
                let long = 1.2 + 2.6 * c;
                self.look(t + 0.2, self.shade());
                for e in 0..2 { s.lid(0, e, t + 0.4, 0.8, Some(0.5)); }
                s.fight(0, t + 0.3, 0.8, 0.0);
                let u = u + long;
                self.says(s, u, "another", 1.1, 0.22);
                s.cue(u, What::Dread(0.7));
                t = u + 1.3;
            } else if d > 0.0 {
                self.says(s, u, ["same", "same", "same.b", "same.b", "same.b", "same.c", "same.c"][i.min(6)], d, loud);
                self.look(u - 0.1, if i < 5 { self.eyes() } else { self.shade() });
                if i == 5 { self.pulls(s, u, 0.9, 0.95); s.cue(u, What::Dread(0.5)); }
                if i == 3 || i == 4 { self.no(u + d * 0.7, 3); }
                t = u + d;
            } else {
                // (nothing. They look past it, to you)
                self.look(t + 0.4, self.you());
                self.look(t + 2.2 * k, self.shade());
                t = u + 1.0 + 0.8 * c;
            }
            // ---- a line, no longer and no shorter than the others
            let e = self.types(s, t - 0.35 * d, 0.62, 10.0, 0.5);
            t = self.home(s, e.max(t) + 0.02);
            self.draws(s, t - 0.9, 0.7, 4.0 + 2.2 * i as f32, 8.0);
            t += [0.5, 0.2, 0.7, 0.25, 0.1, 0.6, 0.5, 0.3, 0.2][i] * k * s.dice.range(0.7, 1.3) + 0.35 * c;
            // ---- that was all. Thank you. They breathe out; they are drawn up by a hand's breadth; and then it has forgotten one thing
            if kind && i == 4 && turn == 0 {
                turn = 1;
                t = self.asks(s, t + 0.2, 0);
                s.say(t, Voice::Head, "all");
                self.shines(s, t, self.before(1.45, 58.0, 30.0), Way::To(Spot::At(there([0.0, 1.3, -0.5]))), 1.1, Ease::Soft);
                s.lamp(q.light, t + 0.1, 0.5, 0.6);
                self.look(t + 0.3, Spot::On(q.flap[0], Vec3::ZERO));
                self.look(t + 1.4, Spot::at([-4.0, 2.4, -1.2]));
                for h in 0..2 { s.fist(0, h, t + 0.5, 0.5, Some(0.0)); s.fist(0, h, t + 3.4, 0.2, None); }
                s.fight(0, t + 0.4, 0.5, 0.0);
                if self.wakes { s.smile(0, t + 0.9, 0.7, Some(0.45)); }
                for (n, b) in q.bead.into_iter().enumerate().take(5) { s.go(b, Dof::Size, t + 0.12 * n as f32, 0.04, -1.0, Ease::Line); }
                let y = self.drop();
                let e = self.d.lowers(s, t + 1.1, 1.3 * k, y - 0.34);
                // (now)
                let e = e + 0.5 + 0.5 * c;
                self.d.lowers(s, e, 0.35, y);
                s.cue(e + 0.33, What::Jolt(0.12));
                s.cue(e + 0.10, What::Dread(0.8));
                if self.wakes { s.smile(0, e, 0.12, None); }
                self.look(e + 0.1, Spot::On(q.flap[9], Vec3::ZERO));
                for (n, b) in q.bead.into_iter().enumerate().take(5) { s.go(b, Dof::Size, e + 0.05 * n as f32, 0.02, 0.0, Ease::Line); }
                t = e;
            }
        }
        for i in real..9 {
            // (the rest it can do alone)
            self.bead(s, i, t, true);
            s.sound(t, "arm.mill.tick", Spot::On(q.bead[i], Vec3::ZERO), 0.5, 1.0);
            let e = self.types(s, t, 0.42, 15.0, 0.6);
            t = self.home(s, e) + 0.04;
        }
        if real < 9 { self.look(t - 1.8, Spot::On(q.sheet, Vec3::ZERO)); }
        // ---- the lamp goes out. For a moment there is nothing but the pane, and nine beads. It says that this is correct
        s.lamp(q.light, t + 0.3, 0.04, 0.0);
        s.sound(t + 0.3, "arm.mill.switch", self.shade(), 0.7, 0.8);
        self.look(t + 0.7, Spot::On(q.sheet, Vec3::ZERO));
        s.say(t + 0.9, Voice::Head, "right");
        self.turns(s, t + 0.6, 0.6, self.face());
        self.nods(s, t + 1.4, 10.0);
        for e in 0..2 { s.lid(0, e, t + 0.4, 0.5, None); }
        s.deed(t + 1.2, Deed::Serve(3));
        let end = t + 1.7 + 1.4 * c;
        self.shines(s, end - 0.4, self.before(1.4, 60.0, 34.0), Way::To(Spot::At(there([0.0, 1.3, -0.5]))), 0.8, Ease::Soft);
        s.lamp(q.light, end, 0.10, 0.9);
        self.takes_sheet(s, end - 0.2, 0);
        self.t = (self.files(s, 0) + 0.1).max(end);
    }

    /// All that they have to say. It lets them talk, and types; nobody has listened to them for so long. Then it is read back to them.
    fn statement(&mut self, s: &mut Score) {
        let (q, c, k, rig) = (self.q, self.c, self.slow, self.rig);
        let mut t = self.t;
        self.shines(s, t - 0.5, self.before(1.22, 40.0, 24.0), self.on_them(), 1.1, Ease::Soft);
        let l = self.lamp.t;
        s.lamp(q.light, l - 0.4, 0.5, 0.95);
        t = self.asks(s, t, 10);
        s.say(t, Voice::Head, "go");
        self.turns(s, t, 0.6, self.face());
        t += s.dice.range(0.9, 1.5) * k;
        s.deed(t, Deed::Ask);
        // ---- haltingly; then faster; then all at once
        let parts = if c < 0.35 { 2 } else { 3 };
        for i in 0..parts {
            let d = [2.2, 3.2, 3.8][i] * s.dice.range(0.9, 1.15);
            self.says(s, t, ["begins", "speaks", "speaks.b"][i], d, 0.55 + 0.15 * i as f32);
            self.look(t, self.eyes());
            self.look(t + d * 0.45, Spot::At(self.before(1.3, [26.0, -20.0, 40.0][i], [16.0, 8.0, -6.0][i])));
            self.look(t + d * 0.75, self.eyes());
            for h in 0..2 { let u = t + d * s.dice.range(0.1, 0.5); s.fist(0, h, u, 0.25, Some(0.0)); s.fist(0, h, u + 0.6, 0.2, Some(0.7)); s.fist(0, h, u + 0.9, 0.3, Some(0.1)); s.fist(0, h, u + 1.6, 0.2, None); }
            self.draws(s, t, d, 5.0 + 2.0 * i as f32, 7.0);
            // (it looks up now and then, and nods in the right places)
            if i == 0 { self.at_work(s, t + 0.3); }
            let e = self.types(s, t + 0.12, d, 8.0 + 2.0 * i as f32, 0.45);
            let e = self.home(s, e);
            if i > 0 { self.home(s, e + 0.1); }
            self.nods(s, t + d * 0.6, 12.0);
            t = t + d + [0.9, 0.5, 0.4][i] * k;
            t = t.max(e);
        }
        if self.wakes { s.smile(0, t - 1.0, 0.8, Some(0.30)); s.smile(0, t + 2.6, 0.5, None); }
        s.fight(0, t - 1.0, 0.8, 0.0);
        for h in 0..2 { s.fist(0, h, t - 0.2, 0.6, Some(0.05)); s.fist(0, h, t + 2.6, 0.1, None); }
        // ---- it is read back to them. They speak along with it, without a sound; and then they do not
        self.takes_sheet(s, t + 0.1, 0);
        let mut h = self.a;
        s.point(&h, self.way([-0.35, 0.30, -0.80]), 0.5);
        s.to(&mut h, Spot::At(there([0.20, 1.86, -0.68])), 0.7 * k, Ease::Soft);
        self.a = h;
        t = h.t;
        let sheet = Spot::On(q.copy[0], Vec3::ZERO);
        self.shines(s, t - 0.5, there([-0.10, 2.36, -0.95]), Way::To(sheet), 0.8, Ease::Soft);
        s.go(q.registrar, Dof::RX, t - 0.2, 0.5, -14.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t - 0.2, 0.5, 16.0, Ease::Soft);
        s.say(t + 0.3, Voice::Head, "read");
        self.look(t, sheet);
        let along = 2.0 + 0.6 * c;
        let mut u = t + 0.4;
        while u < t + along { let v = s.dice.range(0.15, 0.42); s.lips(0, u, 0.09, Some(v)); u += s.dice.range(0.13, 0.22); }
        s.lips(0, t + along, 0.10, Some(0.0));
        s.lips(0, t + along + 0.9, 0.0, None);
        t += along;
        s.cue(t + 0.2, What::Dread(0.6));
        for e in 0..2 { s.lid(0, e, t + 0.1, 0.15, Some(1.12)); s.lid(0, e, t + 1.5, 0.5, None); }
        self.look(t + 0.5, self.eyes());
        s.say(t + 0.9, Voice::Victim, "not");
        self.no(t + 1.0, 4);
        self.pulls(s, t + 1.0, 1.0, 0.7);
        // ---- it looks at them over the edge of the sheet; and at the sheet; it goes by the sheet
        self.turns(s, t + 1.3, 0.5, self.face());
        s.go(q.registrar, Dof::RX, t + 2.2 * k, 0.4, -14.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t + 2.2 * k, 0.4, 16.0, Ease::Soft);
        t += 2.9 * k;
        // ---- sign here
        let a = self.asks(s, t, 11);
        s.say(a, Voice::Head, "sign");
        s.deed(a + 0.2, Deed::Ask);
        self.lies(s, 4, a, true);
        let e = self.comes_out(s, a + 0.1, 1.3 * k, 1.0, Ease::Oil);
        let tray = Vec3::new(FAR[0], FAR[1] + 0.09, FAR[2] - COMES + 0.14);
        self.look(e - 0.3, Spot::At(tray));
        self.shines(s, e - 0.7, tray + Vec3::new(-0.20, 0.62, -0.10), Way::To(Spot::At(tray)), 0.9, Ease::Soft);
        let side = if self.j.has & Part::ArmL.bit() != 0 && s.dice.chance(0.5) || self.j.has & Part::ArmR.bit() == 0 { 0usize } else { 1 };
        let hand = self.j.has & [Part::ArmL, Part::ArmR][side].bit() != 0;
        let (w, cuff) = ([J::WristL, J::WristR][side], self.d.cuffs[side]);
        t = e + 0.2;
        let signs = hand && self.wakes && s.dice.chance(0.62);
        if hand {
            self.d.lets_go(s, w, t);
            s.pin(0, w, t + 0.05, 0.10, Spot::On(cuff, Vec3::ZERO), 0.0, Ease::Out);
            // (as far as it reaches, over the paper)
            let over = |x: f32, y: f32, z: f32| Spot::At(tray + Vec3::new(0.19 + x, 0.10 + y, z));
            s.pin(0, w, t + 0.35, 0.7 * k, over(0.0, 0.10, 0.0), 0.9, Ease::Soft);
            s.fist(0, side, t + 0.5, 0.4, Some(0.65));
            t += 1.05 * k + 0.5 + 1.2 * c;
            if signs {
                s.pin(0, w, t, 0.25, over(-0.02, 0.0, -0.05), 1.0, Ease::Soft);
                t += 0.27;
                for i in 0..6 { let z = -0.05 + 0.020 * i as f32; s.pin(0, w, t, 0.10, over(-0.02 + if i % 2 == 0 { 0.022 } else { -0.010 }, 0.0, z), 1.0, Ease::Soft); t += s.dice.range(0.10, 0.17); }
                s.sound(t - 0.6, "arm.mill.pen", Spot::At(tray), 0.6, 1.0);
                t += 0.25;
            } else {
                // ---- no. They draw it back, and shut it, and hold it to themselves
                s.pin(0, w, t, 0.35, Spot::At(self.before(0.20 * self.k, if side == 0 { -34.0 } else { 40.0 }, -46.0)), 0.9, Ease::Hit);
                s.fist(0, side, t, 0.2, Some(1.0));
                self.no(t + 0.1, 3);
                t += 1.4 + 0.8 * c;
            }
            s.pin(0, w, t, 0.26, Spot::On(cuff, Vec3::ZERO), 1.0, Ease::Snap);
            s.sound(t + 0.22, "arm.mill.cuff", Spot::On(cuff, Vec3::ZERO), 0.7, 1.0);
            s.cue(t + 0.24, What::Hurt(0.10));
            s.fist(0, side, t + 0.8, 0.3, None);
        } else { t += 1.2 + 1.2 * c; }
        if !signs {
            // ---- it writes something at the foot of it. It is their name
            self.look(t + 0.5, self.eyes());
            s.say(t + 0.4, Voice::Head, "signed");
            self.strikes(s, 3, t + 0.2, 1.0);
            let e = self.types(s, t + 0.35, 0.7, 9.0, 0.6);
            t = t.max(e - 0.5);
        }
        self.comes_out(s, t + 0.3, 0.9 * k, 0.0, Ease::Soft);
        self.lies(s, 4, t + 0.3 + 0.9 * k, false);
        // ---- in triplicate. White: into a drawer. Yellow: up. Pink: one hears where that goes
        self.a.t = self.a.t.max(t);
        self.look(t + 0.4, Spot::On(q.copy[0], Vec3::ZERO));
        self.files(s, 0);
        for i in 1..3 { s.go(q.copy[i], Dof::Size, t, 0.02, 0.0, Ease::Line); }
        let x = self.a.t;
        self.takes_up(s, 1, x - 0.5);
        self.look(x, Spot::On(q.copy[1], Vec3::ZERO));
        self.up_the_tube(s, 1);
        let x = self.a.t;
        self.takes_up(s, 2, x - 0.5);
        self.look(x, Spot::On(q.copy[2], Vec3::ZERO));
        let y = self.a.t;
        self.shines(s, y - 0.3, there([0.05, 1.86, -1.25]), Way::To(Spot::At(there(MOUTH))), 0.8, Ease::Soft);
        let e = self.feeds(s, 2);
        s.say(y + 1.2, Voice::Victim, "pink");
        s.cue(y + 1.0, What::Dread(0.5));
        s.deed(e - 0.3, Deed::Serve(4));
        self.look(e + 0.2, self.eyes());
        self.t = e + 0.2 + 0.6 * c;
        let _ = rig;
    }
}
