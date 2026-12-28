//! The copyist: a second head is made out of the first, and the first one watches. One looks into a chest. Where the lungs would be two necks stand on a round table,
//! turned a little towards one another: on the left (+x) the cradle, on the right a pot, black to the brim, in which there is nobody yet. From one beam hang two equal
//! arms: a feeler, and a hand with five tools. **Whatever touches the one on the left touches the one on the right, at the same place, at the same moment**, whether
//! there is anybody there or not.
//!
//! The spine at the back comes over the top and down again, and at the end of it, where somebody would have a face, hangs a pane. Under it runs a wire from the one nape
//! to the other, and what goes along it is shown there for a moment.
//!
//! This is what it is made of and what it does by itself; what it does with whoever is in it stands in `copyist_score.rs`.
//!
//! `neck.0` the cradle, `neck.1` the pot. `in`: where a head is handed over, in front on the left, the cradle held out to it; `out.0`: where either of the two is given back,
//! in front on the right; `out.1`: the mouth at the back, through which nobody comes again. `pane`: the middle of the glass, 0.86 wide and 0.54 high, seen from both sides:
//! whoever can paint a face puts it there while a memory is in the gate (`view0` .. `view11` are there for whoever cannot, and are then left out).

use super::throat::{alive, throat_in, Throat, OWN, SHARED, WIDE};
use super::Temper::{Any, Bargains, Exact, Fights, Fond, Keen, Numb, Pleads, Proud, Soft, Sour, Talks, Warns};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::dice::stir;
use crate::kit::{Id, F, P3};
use crate::paint::{shine, Rgba, Stuff, Tile};
use crate::rig::{Reach, Spot, Way};
use crate::score::Voice;
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "copyist",
    name: "the copyist",
    sort: Sort::Station,
    room: [5.8, 4.4, 4.9],
    options: &[
        SHARED[0], SHARED[1], SHARED[2], SHARED[3], SHARED[4], SHARED[5], SHARED[6],
        Choice { id: "true", name: "A true copy", about: "All that it is, and all that it remembers. Nobody tells it.", takes: takes::HEAD },
        Choice { id: "gentle", name: "Without the pain", about: "The worst of it is cut out on the way. The first one keeps hers.", takes: takes::HEAD },
        Choice { id: "knows", name: "One that knows what it is", about: "It is told before anything else that it is the second. It takes it very well.", takes: takes::HEAD },
        Choice { id: "other", name: "Into another head", about: "Of another make, or one that was brought. It will look for its own.", takes: takes::HEAD },
        Choice { id: "voice", name: "The voice, for a machine", about: "Nine sentences, in a box the size of a fist. It says nothing else.", takes: takes::HEAD },
        Choice { id: "part", name: "Unfinished", about: "As far as the lever says. It is woken all the same.", takes: takes::HEAD },
        Choice { id: "moved", name: "Moved into a new head", about: "What it says on the order. One of them goes home.", takes: takes::HEAD },
        Choice { id: "turn", name: "Once round, in the dark", about: "Lights out, once and a half, lights on. Nobody can say any more which is which.", takes: takes::HEAD },
    ],
    build,
    habit,
    score: super::copyist_score::score,
    view: [1.72, 0.0, 7.0, 6.0],
};
/// Its own options, as they are numbered.
pub const TRUE: u8 = OWN;
pub const GENTLE: u8 = OWN + 1;
pub const KNOWS: u8 = OWN + 2;
pub const OTHER: u8 = OWN + 3;
pub const VOICE: u8 = OWN + 4;
pub const PART: u8 = OWN + 5;
pub const MOVED: u8 = OWN + 6;
pub const TURN: u8 = OWN + 7;

// ------------------------------------------------------------------------------------------------ measures

/// How far from the middle of the table either neck is, how high it ends, and where the middle of the table is.
pub const X: f32 = 1.05;
pub const Y: f32 = 1.30;
pub const Z: f32 = -0.45;
/// So many degrees they are turned towards one another as they stand there.
pub const TURNED: f32 = 26.0;
/// How far the second neck is let down while there is nobody on it: its crown is under the surface then.
pub const DEEP: f32 = 0.70;
/// How high the surface stands, and how far the pot sinks when it has given up what was in it.
pub const BRIM: f32 = 1.075;
pub const SINKS: f32 = 0.34;
/// The height of the table's joint: all that stands on it is measured from there.
pub const FLOOR: f32 = 0.16;
/// The beam, and how far it can run to either side.
pub const BEAM: P3 = [0.0, 3.86, 0.25];
pub const RUN: f32 = 0.52;
/// Where the strings of oil hang between the surface and what comes out of it.
const STRINGS: [(P3, P3); 4] = [([0.13, 0.0, -0.10], [0.09, 0.05, -0.15]), ([-0.15, 0.0, -0.05], [-0.10, 0.07, -0.12]), ([0.04, 0.0, 0.16], [0.03, 0.10, 0.14]), ([-0.03, 0.0, -0.17], [-0.02, 0.03, -0.17])];
/// From the wrist to the ball, and to the end of any of the five tools.
pub const REACH: f32 = 0.285;
/// The tools at the end of the maker, in the order in which they stand round the turret.
pub const BURNER: usize = 0;
pub const CUP: usize = 1;
pub const KEY: usize = 2;
pub const BRUSH: usize = 3;
pub const LENS: usize = 4;
/// Half as far apart as the two eyes are that it holds.
pub const APART: f32 = 0.072;
/// How far the turret leans, and so how far the tools stand apart.
const LEAN: f32 = 50.0;
/// Where the wire goes: up to a reel, through the gate, over the other reel and down.
pub const REEL: P3 = [0.60, 1.93, 0.0];
pub const GATE: P3 = [0.0, 1.70, -0.14];
/// The glass: its middle, how wide and how high.
pub const PANE: P3 = [0.0, 2.17, -0.24];
pub const GLASS: [f32; 2] = [0.86, 0.54];
/// The magazine: its foot, how high its two trays are, and how far out things lie on them.
pub const DRUM: P3 = [-1.62, 1.10, 1.12];
pub const TRAYS: [f32; 2] = [0.20, 0.66];
pub const LIES: f32 = 0.40;
/// Eyes that lie in the upper tray in pairs: how many pairs, and at which corner the first is.
pub const PAIRS: usize = 4;
/// So many strokes there are to the drawing of a face in the glass: the chin, brows, eyes (theirs on the left first), nose, mouth, ears, the parting, the crack.
pub const STROKES: usize = 11;
/// A voice in the glass: hers, to her side of the mouth; and the other's to the other side, as the screw finds it: wrong, nearer, and the same.
pub const TONES: usize = 4;
/// The words on the cards.
pub const WORDS: [&str; 7] = ["THURSDAY", "BREAD", "MOTHER", "SEVEN", "WINDOW", "TOMORROW", "SORRY"];
/// How many beads run on the wire: eleven memories, and a blank one.
pub const BEADS: usize = 12;

/// At how many degrees a piece of shell (3 back, 4 crown, 5 and 6 the cheeks, 7 jaw, 8 the plate with the face) lies on the lower tray.
pub fn piece_deg(piece: usize) -> f32 {
    28.0 + (piece as f32 - 3.0) * 54.0
}
/// At how many degrees something on the drum has to be for the maker to get at it.
pub const HANDY: f32 = 33.0;
/// Where something lies on the drum: which tray, and at how many degrees.
pub fn on_tray(tray: usize, deg: f32) -> Vec3 {
    let a = deg.to_radians();
    Vec3::new(a.sin() * LIES, TRAYS[tray] + 0.03, -a.cos() * LIES)
}

/// The second head comes in pieces, that are the first things of its score: 0 what is inside, 1 and 2 its eyes, 3 back, 4 crown, 5 and 6 the cheeks, 7 jaw, 8 the plate its face is on, 9 .. 22 hair
/// from the back round to the fringe ([`root`]). Each is measured from the end of its neck, so that it is at home on `seat1` as it is.
pub const PIECES: usize = 23;
/// And five that are not things one could take hold of: how much is on of each coat of paint, 0 .. 1, as their size (`Rests::grow`): ground, cheeks, lids and all between them, brows, mouth.
pub const COATS: usize = PIECES;

/// Where an eye is in a head of that make (0 basic: there is one, a tube; 1 fembot, 2 nandroid, 3 labour, 4 service), so wide, high and deep: from the middle of it, on that side.
pub fn eye_seat(kind: u8, size: Vec3, q: f32) -> Vec3 {
    let h = size * 0.5;
    match kind {
        0 => Vec3::new(q * 0.001, size.y * 0.02, -h.z + 0.13),
        1 => Vec3::new(q * size.x * 0.20, size.y * 0.10, -h.z + 0.080),
        3 => Vec3::new(q * size.x * 0.20, size.y * 0.02, -h.z + 0.115),
        4 => Vec3::new(q * size.x * 0.24, size.y * 0.02, -h.z + 0.080),
        _ => Vec3::new(q * size.x * 0.20, size.y * 0.03, -h.z + 0.078),
    }
}
/// Where the n-th bunch of hair has its root on a head so wide, high and deep, from the middle of it: the back first, then round by both sides to the front, the fringe last.
pub fn root(i: usize, size: Vec3) -> Vec3 {
    const R: [[f32; 3]; 14] = [
        [0.0, 0.80, 1.0], [-0.72, 0.80, 0.95], [0.72, 0.80, 0.95], [-1.0, 0.78, 0.55], [1.0, 0.78, 0.55], [-1.0, 0.78, 0.05], [1.0, 0.78, 0.05],
        [-1.0, 0.78, -0.40], [1.0, 0.78, -0.40], [-1.0, 0.78, -0.85], [1.0, 0.78, -0.85], [0.62, 1.0, -0.75], [-0.62, 1.0, -0.75], [0.0, 1.05, -0.95],
    ];
    Vec3::from(R[i % 14]) * size * 0.5
}
/// And where the end of it hangs.
pub fn tip(i: usize, size: Vec3) -> Vec3 {
    let r = root(i, size);
    if i % 14 > 10 { Vec3::new(r.x * 1.5 + 0.02, r.y - size.y * 0.30, r.z - 0.05) } else { Vec3::new(r.x * 1.18, -size.y * 0.52, r.z * 1.12) }
}

/// A small picture, painted finer than the rest: four corners (left above, left below, right below, right above, for whoever looks at it from `out`), so many squares wide and high.
fn fine(k: &mut Bench, c: [P3; 4], out: P3, w: i32, h: i32, m: Stuff, paint: impl FnOnce(&mut Tile)) {
    k.quad(c.map(Vec3::from), Some(out.into()), m);
    if k.dry { return; }
    let f = *k.faces.last().expect("it has just been made");
    let mut t = Tile::blank(w, h, m);
    paint(&mut t);
    k.tiles[f.tile as usize] = t;
    let (w, h) = (w as f32, h as f32);
    k.faces.last_mut().expect("it is still there").uv = [[0.0, 0.0], [0.0, h], [w, h], [w, 0.0]].map(|q| q.into());
}

/// A claw, from its root, the way it reaches, bent to where it takes hold: so long, so thick.
fn claw(k: &mut Bench, root: P3, reach: P3, bend: P3, long: f32, r: f32, m: Stuff) {
    let (o, d, b) = (Vec3::from(root), Vec3::from(reach).normalize_or(Vec3::NEG_Y), Vec3::from(bend).normalize_or(Vec3::Z));
    let path: Vec<(Vec3, f32)> = (0..4).map(|i| { let t = i as f32 / 3.0; let a = t * 1.25; (o + d * long * a.sin() * 0.95 + b * long * (1.0 - a.cos()) * 0.95, r * (1.0 - t * 0.90)) }).collect();
    k.gut(&path, 5, m);
}
/// A hose that lies still, laid softly through some points. (Its rings are painted: there are many of them, and nobody counts.)
fn lies(k: &mut Bench, path: &[P3], r: f32, m: Stuff) {
    let pts: Vec<Vec3> = path.iter().map(|p| Vec3::from(*p)).collect();
    let line: Vec<(Vec3, f32)> = crate::shapes::curve(&pts, 4).into_iter().enumerate().map(|(i, p)| (p, r * if i & 1 == 0 { 1.0 } else { 0.88 })).collect();
    k.gut(&line, 6, m);
}

// ------------------------------------------------------------------------------------------------ building it

fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    // the castings; what is hollow; what is painted; what is bright
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let pipe = if black { S::PLATE_DARK } else { S::GULLET };
    let brass = if black { S::STEEL } else { S::BRASS };
    // (hands come last: an arm finds its way to a part only if that was made before it)
    // (heads come out of a cup into the cradle, and are taken from where the pot is held out: the table stands turned for that, `READY`)
    for (n, q) in [("in", 1.0f32), ("out.0", -1.0)] { k.socket(n, [q * X * READY.to_radians().cos(), Y, Z - X * READY.to_radians().sin()], [-1.0, 0.0, 0.0]); }
    chest(k, s, bone);
    table(k, s, bone, pipe);
    glass(k, s, bone, brass);
    store(k, bone, pipe, brass);
    beam(k, bone, brass);
    hands(k, s, bone);
    lamps(k, s);
    // ---- nobody walks through these
    k.block([0.0, 0.0, 1.85], [5.4, 3.0, 0.9]);
    k.block([-1.62, 0.0, 1.1], [1.2, 2.2, 1.2]);
    k.both(|k| k.block([X, 0.0, Z], [0.62, 1.7, 0.62]));
    k.both(|k| k.block([2.46, 0.0, -1.2], [0.40, 3.6, 0.40]));
}

/// What stands round it: a floor, four shins, a spine with its ribs open to the gallery, and the two bones it all hangs from.
fn chest(k: &mut Bench, s: &Spec, bone: Stuff) {
    let dark = S::BLACK_IRON;
    // ---- a tray to stand in, and what runs in it
    k.stand([0.0, 0.0, 0.20], [5.5, 0.12, 4.3], S::PLATE_DARK);
    k.beam([-2.75, 0.10, -1.97], [2.75, 0.10, -1.97], 0.07, 0.07, S::IRON);
    k.lathe([0.0, 0.10, Z], [0.0, 1.0, 0.0], &[[1.66, 0.0], [1.66, 0.045], [1.56, 0.050]], 22, S::SOOTED);
    for (i, (x, z)) in [(-2.1f32, 1.7f32), (-0.7, 1.75), (0.7, 1.75), (2.1, 1.6)].into_iter().enumerate() {
        let q = if i & 1 == 0 { 0.10 } else { -0.12 };
        lies(k, &[[x, 0.14, z], [x * 0.86 + q, 0.15, z * 0.72], [x * 0.72 - q, 0.15, z * 0.40 - 0.2], [x * 0.56, 0.17, Z + 0.9 - 0.1 * i as f32]], [0.050, 0.075, 0.060, 0.045][i], if i == 2 { S::SINEW_DARK } else { S::HOSE });
    }
    // ---- what the chest is lined with: strands, dark, from side to side
    let wall = |i: i32, y: f32| { let a = (-82.0 + 164.0 * i as f32 / 9.0f32).to_radians(); Vec3::new(a.sin() * 2.64, y, 0.98 + a.cos() * 1.36) };
    for i in 0..9 {
        let mid = (wall(i, 2.0) + wall(i + 1, 2.0)) * 0.5;
        for (y0, y1) in [(0.12f32, 2.10f32), (2.10, 4.12)] { k.quad([wall(i, y1), wall(i, y0), wall(i + 1, y0), wall(i + 1, y1)], Some(Vec3::new(-mid.x, 0.0, 0.9 - mid.z)), if s.house == 1 { S::SINEW_DARK.lit(0.62) } else { S::SINEW.lit(0.40).polish(0.3) }); }
    }
    // ---- the spine: up the wall, over the top, and down in front, where it carries the glass
    k.lathe([0.0, 0.10, 2.02], [0.0, 1.0, 0.0], &[[0.52, 0.0], [0.46, 0.10], [0.30, 0.22], [0.26, 0.34]], 9, dark);
    k.spine(&[[0.0, 1.16, 2.09], [0.0, 1.70, 2.11], [0.0, 2.40, 2.08], [0.0, 3.40, 1.94], [0.0, 4.10, 1.62]], [0.0, 0.1, 1.0], 0.44, 0.38, bone);
    k.gut(&[(Vec3::new(0.0, 0.30, 2.02), 0.20), (Vec3::new(0.0, 0.70, 2.05), 0.15), (Vec3::new(0.0, 1.22, 2.09), 0.17)], 8, bone);
    k.spine(&[[0.0, 4.10, 1.62], [0.0, 4.46, 1.18], [0.0, 4.58, 0.62], [0.0, 4.52, 0.10]], [0.0, 1.0, 0.45], 0.46, 0.38, bone);
    k.spine(&[[0.0, 4.52, 0.10], [0.0, 4.22, -0.28], [0.0, 3.66, -0.42], [0.0, 3.10, -0.38], [0.0, 2.62, -0.27]], [0.0, 0.7, -1.0], 0.28, 0.13, bone);
    // what runs along it
    for (x, r) in [(0.20f32, 0.055f32), (-0.22, 0.065)] {
        k.gut(&[(Vec3::new(x * 1.2, 0.2, 2.02), r * 1.3), (Vec3::new(x * 1.35, 1.3, 1.96), r), (Vec3::new(x, 2.6, 1.98), r * 1.2), (Vec3::new(x * 1.1, 3.6, 1.76), r * 0.9), (Vec3::new(x, 4.3, 1.24), r * 0.9), (Vec3::new(x * 0.9, 4.40, 0.50), r * 0.7)], 7, S::SINEW_DARK);
    }
    lies(k, &[[0.10, 4.42, 0.40], [0.16, 4.20, -0.12], [0.15, 3.62, -0.32], [0.12, 3.00, -0.29], [0.09, 2.56, -0.20]], 0.026, S::HOSE);
    // ---- the ribs, that breathe: seven to a side, from the spine out and forward past whoever stands in there, and open in front
    for (n, q) in [("rib.l", 1.0f32), ("rib.r", -1.0)] {
        k.part(n, [q * 0.10, 0.0, 2.00], |k| {
            let rib = |i: usize, u: f32| {
                let t = i as f32 / 6.0;
                let (w, d) = (1.92 + 0.62 * (1.0 - ((t - 0.42) / 0.62).powi(2)).max(0.0).sqrt(), 3.05 - 0.5 * t);
                let a = u * 1.88;
                Vec3::new(q * (a.sin().max(0.0).powf(0.82) * w - 0.06 * (1.0 - u)), 0.92 + t * 2.95 + 0.20 * a.sin() - 0.62 * u * u, -(1.0 - a.cos()) * 0.5 * d)
            };
            for i in 0..7 {
                // (one has been broken, and is a pipe)
                let mended = i == 4 && q < 0.0 && s.variant != 1;
                let path: Vec<(Vec3, f32)> = (0..9).map(|j| { let u = j as f32 / 8.0; (rib(i, u), if mended { 0.040 } else { 0.082 * (1.0 - 0.66 * u) * (0.82 + 0.18 * (i as f32 * 0.7).sin().abs()) }) }).collect();
                if s.variant == 1 && i == 2 && q > 0.0 { k.gut(&path[..5], 6, bone); continue; }
                k.gut(&path, 5, if mended { S::COPPER_PIPE } else { bone });
                if mended { for u in [0.34f32, 0.62] { k.flange(rib(i, u).into(), (rib(i, u + 0.05) - rib(i, u - 0.05)).into(), 0.044, 4, S::STEEL); } }
            }
            // and what is stretched from one to the next
            for (u, r) in [(0.30f32, 0.030f32), (0.47, 0.020), (0.72, 0.024)] {
                let path: Vec<(Vec3, f32)> = (0..7).step_by(2).map(|i| (rib(i, u + 0.03 * (i as f32 * 1.7).sin()) + Vec3::new(q * 0.02, 0.0, 0.0), r * (0.7 + 0.5 * (i as f32 * 1.3).cos().abs()))).collect();
                k.gut(&path, 4, S::SINEW_DARK);
            }
        });
    }
    // ---- four shins at the corners, and two collar bones over it
    k.both(|k| {
        for (z, r) in [(-1.20f32, 1.0f32), (1.78, 0.9)] {
            k.gut(&[(Vec3::new(2.46, 0.10, z), 0.19 * r), (Vec3::new(2.45, 0.34, z), 0.12 * r), (Vec3::new(2.49, 1.25, z + 0.03), 0.082 * r), (Vec3::new(2.50, 2.30, z + 0.02), 0.088 * r), (Vec3::new(2.45, 3.30, z), 0.12 * r), (Vec3::new(2.38, 3.78, z), 0.18 * r), (Vec3::new(2.30, 4.02, z), 0.13 * r)], 8, dark);
            for (a, l) in [(-40.0f32, 0.36f32), (40.0, 0.36)] {
                let (sn, c) = a.to_radians().sin_cos();
                claw(k, [2.46 + sn * 0.10, 0.30, z - c * 0.10], [sn, 0.1, -c], [0.0, -1.0, 0.0], l, 0.05, S::STEEL);
            }
        }
        k.gut(&[(Vec3::new(0.04, 4.30, 1.30), 0.13), (Vec3::new(0.70, 4.40, 0.82), 0.085), (Vec3::new(1.55, 4.28, -0.10), 0.075), (Vec3::new(2.20, 4.08, -0.90), 0.095), (Vec3::new(2.36, 3.98, -1.20), 0.12)], 8, bone);
        k.gut(&[(Vec3::new(0.04, 4.20, 1.50), 0.10), (Vec3::new(1.00, 4.22, 1.72), 0.075), (Vec3::new(2.30, 3.98, 1.78), 0.10)], 7, bone);
        k.beam([2.34, 3.98, -1.20], [2.34, 3.98, 1.78], 0.13, 0.16, dark);
        k.tendons([2.30, 3.82, -1.12], [1.40, 4.24, 0.02], [0.66, 4.36, 0.80], 3, 0.017, S::SINEW);
    });
    // ---- on the left, in the dark, faces that nobody has been given
    for (i, (x, y, z, d)) in [(2.02f32, 1.92f32, 0.96f32, 34.0f32), (1.72, 2.36, 1.30, 24.0), (2.16, 2.50, 0.62, 44.0), (1.36, 1.94, 1.58, 14.0), (1.92, 2.98, 0.98, 30.0)].into_iter().enumerate() {
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(d.to_radians()) * Quat::from_rotation_z((i as f32 * 7.0 - 12.0).to_radians()), Vec3::new(x, y, z)), |k| {
            k.loft(&[([0.0, 0.0, 0.02], [0.250, 0.330], 2.3), ([0.0, 0.0, -0.045], [0.215, 0.290], 2.3), ([0.0, 0.0, -0.075], [0.110, 0.170], 2.1)], [0.0, 0.0, -1.0], 9, S::SHELL.lit(0.74).rust(0.16, 4.0));
            for q in [-1.0f32, 1.0] { k.cube([q * 0.052, 0.030, -0.060], [0.050, 0.034, 0.030], S::SOOTED.lit(0.4)); }
            k.cube([0.0, -0.085, -0.052], [0.066, 0.010, 0.030], S::SOOTED.lit(0.4));
            k.tube([0.0, 0.14, 0.02], [0.0, 0.42, 0.10], 0.007, 4, S::STEEL);
        });
    }
    // ---- the mouth at the back, with two lids; nobody asks what it is
    k.main_pipe(&[[0.0, 0.98, 1.24], [0.0, 0.94, 1.42], [0.0, 0.70, 1.62], [0.0, 0.10, 1.66]], 0.26, S::PLATE_RUST);
    k.lathe([0.0, 0.99, 1.20], [0.0, 0.12, -1.0], &[[0.34, -0.04], [0.37, 0.02], [0.35, 0.07], [0.285, 0.055]], 14, S::GULLET);
    k.tube([0.0, 0.985, 1.235], [0.0, 0.980, 1.250], 0.29, 14, S::SOOTED.lit(0.25));
    k.socket("out.1", [0.0, 0.98, 1.30], [0.0, -0.3, 1.0]);
    for (n, q) in [("lid.a", 1.0f32), ("lid.b", -1.0)] {
        k.part(n, [0.0, 0.99 + q * 0.31, 1.15], |k| {
            // each a shell that comes down (or up) over half of it, and where they meet there are teeth
            let ring = |r: f32, z: f32| (0..9).map(|i| { let a = i as f32 / 8.0 * std::f32::consts::PI; Vec3::new(a.cos() * r, q * (a.sin() * r - 0.31), z) }).collect::<Vec<_>>();
            let rings = [ring(0.318, 0.02), ring(0.245, -0.055), ring(0.120, -0.100), ring(0.004, -0.112)];
            for w in rings.windows(2) { for i in 0..8 { k.quad([w[0][i], w[1][i], w[1][i + 1], w[0][i + 1]], None, S::HIDE.lit(0.70)); } }
            k.gut(&[(Vec3::new(-0.318, -q * 0.312, 0.02), 0.014), (Vec3::new(-0.245, -q * 0.312, -0.055), 0.020), (Vec3::new(0.0, -q * 0.312, -0.112), 0.024), (Vec3::new(0.245, -q * 0.312, -0.055), 0.020), (Vec3::new(0.318, -q * 0.312, 0.02), 0.014)], 5, S::SINEW_DARK);
            for i in 0..5 { let x = -0.21 + 0.105 * i as f32 + 0.026 * q; let z = -0.112 + 0.95 * x * x; k.cone([x, -q * 0.300, z], [x, -q * 0.366, z - 0.012], 0.013, 0.003, 4, bone); }
        });
    }
}

/// The round table, that can turn, and what stands on it: a neck for whoever is copied, and a pot for whoever is not there yet.
fn table(k: &mut Bench, s: &Spec, bone: Stuff, pipe: Stuff) {
    let table = k.part("table", [0.0, FLOOR, Z], |k| {
        k.lathe([0.0, -0.02, 0.0], [0.0, 1.0, 0.0], &[[1.44, 0.0], [1.46, 0.02], [1.46, 0.085], [1.40, 0.10]], 24, S::TREAD);
        k.gear([0.0, 0.004, 0.0], [0.0, 1.0, 0.0], 1.515, 36, 0.050, 0.045, S::IRON);
        // a drain in the middle of it, and grooves that run there
        k.lathe([0.0, 0.07, 0.0], [0.0, 1.0, 0.0], &[[0.20, 0.0], [0.20, 0.035], [0.155, 0.045], [0.135, 0.020]], 12, S::BRASS);
        k.tube([0.0, 0.078, 0.0], [0.0, 0.092, 0.0], 0.138, 12, S::SOOTED.lit(0.2));
        for i in 0..6 { let a = (i as f32 + 0.5) / 6.0 * TAU; k.gut(&[(Vec3::new(a.sin() * 0.20, 0.085, a.cos() * 0.20), 0.022), (Vec3::new(a.sin() * 0.75, 0.080, a.cos() * 0.75), 0.030), (Vec3::new(a.sin() * 1.38, 0.078, a.cos() * 1.38), 0.020)], 5, S::RUSTED); }
        lies(k, &[[0.20, 0.10, 0.06], [0.42, 0.14, 0.22], [0.70, 0.13, 0.20], [0.92, 0.16, 0.10]], 0.036, S::HOSE);
        lies(k, &[[-0.20, 0.10, 0.02], [-0.40, 0.14, -0.14], [-0.62, 0.13, -0.10], [-0.80, 0.18, -0.02]], 0.044, S::HOSE);
    });
    let y = Y - FLOOR;
    k.on(table, |k| {
        // ---- the one who is copied: a leg bone in four claws, tendons up it, and the throat
        k.lathe([X, 0.07, 0.0], [0.0, 1.0, 0.0], &[[0.21, 0.0], [0.19, 0.06], [0.10, 0.17], [0.070, 0.36], [0.078, 0.62], [0.066, 0.78], [0.105, y - 0.26]], 9, S::BLACK_IRON);
        k.ring([X, 0.13, 0.0], 5, 0.16, |k, _| claw(k, [0.0; 3], [0.0, 0.25, -1.0], [0.0, -1.0, 0.0], 0.26, 0.036, bone));
        for (a, r) in [(35.0f32, 0.020f32), (150.0, 0.026), (265.0, 0.018)] {
            let (sn, c) = a.to_radians().sin_cos();
            k.gut(&[(Vec3::new(X + sn * 0.13, 0.14, c * 0.13), r * 0.8), (Vec3::new(X + sn * 0.095, 0.44, c * 0.095), r * 1.3), (Vec3::new(X + sn * 0.090, 0.76, c * 0.090), r), (Vec3::new(X + sn * 0.10, y - 0.20, c * 0.10), r * 0.7)], 5, S::SINEW);
        }
        k.lathe([X, y - 0.24, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [0.125, 0.03], [0.105, 0.065], [0.06, 0.10]], 9, pipe);
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(TURNED.to_radians()), Vec3::new(X, y, 0.0)), |k| {
            let seat = throat_in(k, 0, [0.0; 3], true, s.house);
            // two pads at the temples, on ribs of steel, that see to it that she looks where she is to look
            k.on(seat, |k| {
                k.gut(&[(Vec3::new(0.0, -0.10, 0.05), 0.020), (Vec3::new(0.0, -0.07, 0.20), 0.026), (Vec3::new(0.0, 0.00, 0.265), 0.022)], 6, S::IRON);
                k.tube([-0.10, 0.0, 0.265], [0.10, 0.0, 0.265], 0.018, 6, S::STEEL);
                for (n, q) in [("tip.pad.l", -1.0f32), ("tip.pad.r", 1.0)] {
                    k.part(n, [q * 0.085, 0.0, 0.265], |k| {
                        k.tube([0.0, -0.028, 0.0], [0.0, 0.028, 0.0], 0.022, 6, S::IRON);
                        k.gut(&[(Vec3::ZERO, 0.017), (Vec3::new(q * 0.150, 0.045, 0.015), 0.016), (Vec3::new(q * 0.245, 0.120, -0.075), 0.015), (Vec3::new(q * 0.262, 0.205, -0.190), 0.014), (Vec3::new(q * 0.225, 0.242, -0.275), 0.012)], 6, S::STEEL);
                        k.tube([q * 0.235, 0.240, -0.268], [q * 0.150, 0.240, -0.268], 0.011, 6, S::ROD);
                        k.lathe([q * 0.170, 0.240, -0.268], [-q, 0.0, 0.0], &[[0.030, 0.0], [0.050, 0.014], [0.052, 0.034], [0.040, 0.044]], 10, S::RUBBER);
                        k.lathe([q * 0.185, 0.240, -0.268], [-q, 0.0, 0.0], &[[0.024, 0.0], [0.036, 0.012], [0.030, 0.020]], 8, S::BRASS);
                    });
                }
            });
        });
        // ---- a dish on a stalk before her, for what is cut out
        k.gut(&[(Vec3::new(X - 0.10, 0.62, -0.02), 0.012), (Vec3::new(X - 0.30, 0.66, -0.14), 0.011), (Vec3::new(X - 0.42, 0.82, -0.26), 0.010), (Vec3::new(X - 0.44, 0.94, -0.28), 0.010)], 5, S::STEEL);
        k.part("dish", [X - 0.44, 0.955, -0.28], |k| {
            k.lathe([0.0, -0.015, 0.0], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.040, 0.012], [0.092, 0.030], [0.105, 0.052], [0.098, 0.052], [0.080, 0.036], [0.01, 0.026]], 12, S::GLASS.lit(1.35));
            k.socket("dish", [0.0, 0.045, 0.0], [0.0, 1.0, 0.0]);
        });
        // ---- a glass and a lamp on a crank: it is swung behind her skull
        let glare = k.part("glare", [X + 0.12, 0.70, 0.10], |k| {
            k.tube([0.0, -0.05, 0.0], [0.0, 0.05, 0.0], 0.026, 6, S::STEEL);
            k.gut(&[(Vec3::ZERO, 0.014), (Vec3::new(0.02, 0.12, 0.28), 0.014), (Vec3::new(0.02, 0.34, 0.44), 0.013), (Vec3::new(0.0, 0.62, 0.42), 0.012)], 6, S::STEEL);
        });
        k.on(glare, |k| k.part("glare.lamp", [0.0, 0.64, 0.42], |k| {
            k.lathe([0.0, 0.0, 0.05], [0.0, 0.0, -1.0], &[[0.03, 0.0], [0.075, 0.03], [0.095, 0.10], [0.090, 0.12]], 10, S::BRASS);
            k.tube([0.0, 0.0, -0.04], [0.0, 0.0, -0.062], 0.078, 10, S::ARC);
            k.lamp([0.0, 0.0, -0.12], [1.0, 0.90, 0.74], 1.5);
        }));
        // ---- where the other one comes from: a windpipe, and a pot on it that can sink
        k.lathe([-X, 0.07, 0.0], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.27, 0.05], [0.17, 0.12], [0.185, 0.155], [0.160, 0.19], [0.185, 0.225], [0.160, 0.26], [0.190, 0.30], [0.165, 0.335], [0.235, 0.39]], 12, pipe);
        k.ring([-X, 0.12, 0.0], 6, 0.23, |k, _| claw(k, [0.0; 3], [0.0, 0.3, -1.0], [0.0, -1.0, 0.0], 0.24, 0.036, bone));
        let mut strings = None;
        let pot = k.part("pot", [-X, 0.46, 0.0], |k| {
            k.vessel([0.0; 3], &[[0.13, 0.0], [0.255, 0.035], [0.340, 0.12], [0.378, 0.24], [0.374, 0.35], [0.342, 0.44], [0.334, 0.462], [0.362, 0.485]], 0.030, 14, S::RUSTED.lit(0.62).rust(0.30, 7.0), S::SOOTED);
            // held as in a hand
            k.ring([0.0, 0.02, 0.0], 5, 0.20, |k, _| { k.gut(&[(Vec3::new(0.0, -0.03, 0.06), 0.022), (Vec3::new(0.0, -0.02, -0.07), 0.028), (Vec3::new(0.0, 0.09, -0.168), 0.026), (Vec3::new(0.0, 0.25, -0.205), 0.020), (Vec3::new(0.0, 0.40, -0.182), 0.013), (Vec3::new(0.0, 0.47, -0.150), 0.005)], 6, bone); });
            // a lip where it has run over
            for (a, l) in [(200.0f32, 0.20f32), (228.0, 0.31), (330.0, 0.16)] { let (sn, c) = a.to_radians().sin_cos(); k.gut(&[(Vec3::new(sn * 0.345, 0.488, c * 0.345), 0.024), (Vec3::new(sn * 0.378, 0.470, c * 0.378), 0.020), (Vec3::new(sn * 0.376, 0.47 - l * 0.5, c * 0.376), 0.014), (Vec3::new(sn * 0.380, 0.47 - l, c * 0.380), 0.010)], 5, S::OIL); }
        });
        k.on(pot, |k| {
            k.part("oil", [0.0, BRIM - FLOOR - 0.46, 0.0], |k| { k.tube([0.0, -0.04, 0.0], [0.0; 3], 0.318, 16, S::OIL); });
            // what rises in it, before anything does
            k.part("swell", [0.0, BRIM - FLOOR - 0.46, 0.0], |k| { k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.152, 0.0], [0.146, 0.022], [0.124, 0.052], [0.084, 0.078], [0.036, 0.092], [0.0, 0.095]], 12, S::OIL.lit(1.3)); });
            // the skin it breaks through: six rags of it
            for i in 0..6 {
                let a = i as f32 * 60.0 + 10.0;
                k.part_r(&format!("skin{i}"), [a.to_radians().sin() * 0.20, BRIM - FLOOR - 0.465, a.to_radians().cos() * 0.20], [0.0, a, 0.0], |k| {
                    // (each another length)
                    let (w, l) = (0.108, [1.0f32, 0.72, 1.18, 0.86, 1.08, 0.64][i]);
                    for (y0, y1, w0, w1, z0, z1) in [(0.0f32, 0.055 * l, w, w * 0.96, 0.0f32, -0.006f32), (0.055 * l, 0.105 * l, w * 0.96, w * 0.62, -0.006, -0.026), (0.105 * l, 0.150 * l, w * 0.62, w * 0.12, -0.026, -0.060)] {
                        k.quad([Vec3::new(-w1, y1, z1), Vec3::new(-w0, y0, z0), Vec3::new(w0, y0, z0), Vec3::new(w1, y1, z1)], None, S::OIL.lit(1.25));
                    }
                });
            }
        });
        k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(-TURNED.to_radians()), Vec3::new(-X, y, 0.0)), |k| {
            let seat = throat_in(k, 1, [0.0; 3], false, s.house);
            strings = Some(seat);
            // its windpipe comes up with it
            k.on(seat, |k| {
                let line: Vec<[f32; 2]> = (0..15).map(|i| [if i & 1 == 0 { 0.058 } else { 0.046 }, -0.80 + i as f32 * 0.048]).collect();
                k.lathe([0.0; 3], [0.0, 1.0, 0.0], &line, 9, pipe);
                for (a, r) in [(60.0f32, 0.013f32), (190.0, 0.018), (300.0, 0.011)] { let (sn, c) = a.to_radians().sin_cos(); k.gut(&[(Vec3::new(sn * 0.055, -0.80, c * 0.055), r), (Vec3::new(sn * 0.075, -0.45, c * 0.075), r * 1.3), (Vec3::new(sn * 0.060, -0.13, c * 0.060), r * 0.8)], 5, S::SINEW_DARK); }
                // a ticket under the chin, that can be turned: 1 on the one side, 2 on the other. And the box, for whoever wants nothing but the voice
                k.part("box", [0.0, 0.004, 0.0], |k| {
                    k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.052, 0.012], [0.040, 0.026]], 8, S::BRASS);
                    k.cube([0.0, 0.088, 0.0], [0.128, 0.130, 0.096], S::IRON).band(F::Sides, 0.0, 0.02, S::STEEL);
                    fine(k, [[-0.052, 0.142, -0.0495], [-0.052, 0.036, -0.0495], [0.052, 0.036, -0.0495], [0.052, 0.142, -0.0495]], [0.0, 0.0, -1.0], 13, 13, S::BRASS, |t| for y in 0..13 { for x in 0..13 { let hole = x % 3 == 1 && y % 3 == 1 && (x - 6) * (x - 6) + (y - 6) * (y - 6) < 38; t.put(x, y, if hole { [8, 7, 7, 255] } else { t.own(if (x + y) % 5 == 0 { 2 } else { 3 }) }); } });
                    k.tube([0.040, 0.153, 0.0], [0.040, 0.182, 0.0], 0.012, 6, S::GLASS);
                    k.tube([-0.036, 0.153, 0.010], [-0.036, 0.170, 0.010], 0.016, 6, S::COIL);
                });
                k.part("box.lamp", [0.0, 0.158, -0.030], |k| { k.tube([0.0; 3], [0.0, 0.012, 0.0], 0.009, 6, S::LAMP_AMBER); k.lamp([0.0, 0.03, -0.02], [1.0, 0.7, 0.3], 0.5); });
            });
        });
        if let Some(seat) = strings {
            let oil = k.bones.iter().position(|b| b.name == "oil").expect("it has just been made") as Id;
            for (i, (a, b)) in STRINGS.into_iter().enumerate() { k.cable(&format!("slime{i}"), (oil, a), (seat, b), 0.52, 0.0055, S::OIL.lit(1.5)); }
        }
        for (n, q) in [("ticket0", 1.0f32), ("ticket1", -1.0)] {
            k.tube([q * X, y - 0.31, -0.06], [q * X, y - 0.33, -0.155], 0.006, 4, S::STEEL);
            k.part(n, [q * X, y - 0.335, -0.150], |k| {
                k.tube([0.0, 0.004, 0.0], [0.0, -0.030, 0.0], 0.004, 4, S::STEEL);
                k.cube([0.0, -0.100, 0.0], [0.115, 0.140, 0.010], S::ENAMEL);
                for (d, z) in [("1", -1.0f32), ("2", 1.0)] {
                    let (a, b) = (0.054 * -z, 0.054 * z);
                    fine(k, [[a, -0.034, z * 0.0062], [a, -0.166, z * 0.0062], [b, -0.166, z * 0.0062], [b, -0.034, z * 0.0062]], [0.0, 0.0, z], 11, 13, S::ENAMEL, |t| {
                        for y in 0..13 { for x in 0..11 { let c = if x == 0 || y == 0 || x == 10 || y == 12 { [96, 40, 26, 255] } else { [205, 196, 166, 255] }; t.put(x, y, c); } }
                        t.write(3, 2, d, 2, [44, 24, 20, 255]);
                    });
                }
            });
        }
    });
}

/// The beam runs on two rails, and carries the two that do the same.
fn beam(k: &mut Bench, bone: Stuff, brass: Stuff) {
    for z in [-0.17f32, 0.17] { k.ibeam([-2.34, 4.03, BEAM[2] + z], [2.34, 4.03, BEAM[2] + z], 0.09, 0.13, S::BLACK_IRON); }
    let c = k.part("carriage", BEAM, |k| {
        k.gut(&[(Vec3::new(-1.36, 0.0, 0.0), 0.055), (Vec3::new(-1.05, -0.02, 0.0), 0.105), (Vec3::new(-0.55, 0.01, 0.0), 0.062), (Vec3::new(0.0, 0.03, 0.0), 0.080), (Vec3::new(0.55, 0.01, 0.0), 0.062), (Vec3::new(1.05, -0.02, 0.0), 0.105), (Vec3::new(1.36, 0.0, 0.0), 0.055)], 8, bone);
        // a rule along it, to a hair
        k.beam([-0.98, -0.060, -0.062], [0.98, -0.060, -0.062], 0.012, 0.040, brass);
        for x in [-1.16f32, 1.16] {
            k.cube([x, 0.075, 0.0], [0.13, 0.10, 0.30], S::IRON);
            for z in [-0.17f32, 0.17] { k.tube([x, 0.115, z - 0.045], [x, 0.115, z + 0.045], 0.050, 8, S::STEEL); }
        }
        k.tendons([0.0, 0.05, 0.03], [-0.98, 0.03, 0.05], [-0.42, 0.03, 0.05], 3, 0.011, S::SINEW);
        k.tendons([0.0, 0.05, 0.03], [0.98, 0.03, 0.05], [0.42, 0.03, 0.05], 3, 0.011, S::SINEW);
    });
    k.bare = true;
    let size = Size { upper: 1.25, fore: 1.20, heft: 0.15 };
    // ---- the one that feels: brass, and a ball of bone at the end of it
    let g = k.on(c, |k| k.arm("guide", [X, -0.10, 0.0], [180.0, 0.0, 0.0], size, Look::Bone, Tool::Bare(0.08)));
    k.on(k.arms[g].tool, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.044, 0.018], [0.036, 0.050], [0.018, 0.072]], 8, S::BRASS);
        k.gut(&[(Vec3::new(0.0, -0.11, 0.0), 0.014), (Vec3::new(0.0, -0.18, -0.006), 0.010), (Vec3::new(0.0, -0.255, 0.0), 0.006)], 6, S::BRASS);
        k.lathe([0.0, -(REACH - 0.036), 0.0], [0.0, -1.0, 0.0], &[[0.004, 0.0], [0.0165, 0.010], [0.0165, 0.022], [0.004, 0.034]], 8, S::BONE.lit(1.15).rust(0.0, 4.0));
    });
    // ---- and the one that makes: five tools on a head that turns
    let m = k.on(c, |k| k.arm("maker", [-X, -0.10, 0.0], [180.0, 0.0, 0.0], size, Look::Bone, Tool::Bare(0.03)));
    let hand = k.arms[m].tool;
    let turret = k.on(hand, |k| k.part_r("turret", [0.0; 3], [LEAN, 0.0, 0.0], |k| {
        k.lathe([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], &[[0.034, 0.0], [0.058, 0.022], [0.062, 0.050], [0.048, 0.088], [0.020, 0.100]], 10, S::STEEL);
        k.ring([0.0, 0.016, 0.0], 5, 0.058, |k, _| k.bolt([0.0; 3], [0.0, 0.0, -1.0], 0.009, S::BRASS));
    }));
    // (each is made along its own -y, and laid where the turret brings it into line)
    let slot = |i: usize| Affine3A::from_quat(Quat::from_rotation_y((i as f32 * 72.0).to_radians()) * Quat::from_rotation_x(-LEAN.to_radians()));
    let l = REACH;
    k.on(turret, |k| {
        k.within(slot(BURNER), |k| {
            k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.024), (Vec3::new(0.0, -0.11, 0.0), 0.021), (Vec3::new(0.0, -0.20, 0.0), 0.012), (Vec3::new(0.0, -l + 0.012, 0.0), 0.009)], 6, S::BRASS);
            k.pipe(&[[0.020, -0.04, 0.012], [0.026, -0.11, 0.016], [0.012, -0.19, 0.006]], 0.005, 5, S::COPPER_PIPE);
        });
        k.within(slot(CUP), |k| {
            k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.022), (Vec3::new(0.0, -0.13, 0.0), 0.014), (Vec3::new(0.0, -0.21, 0.0), 0.013)], 6, S::HOSE);
            k.lathe([0.0, -0.205, 0.0], [0.0, -1.0, 0.0], &[[0.014, 0.0], [0.022, 0.030], [0.038, l - 0.205]], 8, S::RUBBER.lit(1.3));
            // two fingers beside it, that hold a pair of eyes as far apart as they will be, by their outer sides
            for q in [-1.0f32, 1.0] {
                k.gut(&[(Vec3::new(q * 0.010, -0.110, 0.0), 0.012), (Vec3::new(q * 0.075, -0.150, 0.0), 0.009), (Vec3::new(q * (APART + 0.058), -0.215, 0.0), 0.008), (Vec3::new(q * (APART + 0.054), -l - 0.010, 0.0), 0.006)], 5, S::STEEL);
                k.lathe([q * (APART + 0.056), -l - 0.012, 0.0], [-q, 0.0, 0.0], &[[0.008, 0.0], [0.017, 0.012]], 6, S::RUBBER.lit(1.3));
            }
        });
        k.within(slot(KEY), |k| { k.lathe([0.0, -0.03, 0.0], [0.0, -1.0, 0.0], &[[0.024, 0.0], [0.038, 0.03], [0.038, 0.10], [0.022, 0.13]], 8, S::IRON); });
        k.within(slot(BRUSH), |k| {
            k.gut(&[(Vec3::new(0.0, -0.03, 0.0), 0.014), (Vec3::new(0.0, -0.12, 0.0), 0.011), (Vec3::new(0.0, -0.19, 0.0), 0.013)], 6, S::ENAMEL_RED);
            k.lathe([0.0, -0.186, 0.0], [0.0, -1.0, 0.0], &[[0.014, 0.0], [0.020, 0.014], [0.019, 0.034]], 8, S::STEEL);
        });
        k.within(slot(LENS), |k| {
            k.lathe([0.0, -0.03, 0.0], [0.0, -1.0, 0.0], &[[0.020, 0.0], [0.040, 0.03], [0.044, 0.15], [0.052, 0.18], [0.046, 0.20]], 10, S::IRON);
            k.lathe([0.0, -0.222, 0.0], [0.0, -1.0, 0.0], &[[0.042, 0.0], [0.036, 0.020], [0.014, 0.034]], 10, S::GLASS);
        });
        let end = |k: &mut Bench, i: usize, n: &str, f: &mut dyn FnMut(&mut Bench)| { k.within(slot(i), |k| { let b = k.bone(n, [0.0; 3]); k.on(b, |k| f(k)); }); };
        end(k, BURNER, "flame", &mut |k| { k.cone([0.0, -l + 0.018, 0.0], [0.0, -l - 0.030, 0.0], 0.010, 0.003, 6, S::ARC); k.lamp([0.0, -l - 0.05, 0.0], [0.4, 0.52, 0.75], 0.9); });
        end(k, KEY, "maker.turns", &mut |k| { k.tube([0.0, -0.15, 0.0], [0.0, -l + 0.035, 0.0], 0.012, 6, S::ROD); k.tube([0.0, -l + 0.045, 0.0], [0.0, -l, 0.0], 0.021, 6, S::STEEL); k.beam([-0.034, -0.185, 0.0], [0.034, -0.185, 0.0], 0.010, 0.010, S::IRON); });
        end(k, LENS, "lens", &mut |k| { k.tube([0.0, -0.250, 0.0], [0.0, -0.259, 0.0], 0.013, 8, S::LAMP_COLD); k.lamp([0.0, -0.29, 0.0], [0.45, 0.58, 0.70], 1.0); });
        // the brush, wet with whatever it was dipped in last
        for (i, c) in [0xD8CFC4u32, 0xC87A76, 0x2A2228, 0x8C2E30].into_iter().enumerate() {
            end(k, BRUSH, &format!("wet{i}"), &mut |k| { k.lathe([0.0, -0.216, 0.0], [0.0, -1.0, 0.0], &[[0.018, 0.0], [0.020, 0.024], [0.011, 0.050], [0.002, l - 0.216]], 7, S::HIDE.dyed(c, 1.0).lit([1.9, 1.5, 0.55, 1.05][i])); });
        }
        // eyes that are offered: a pair to choose from, at the cups
        for (i, c) in IRIS.into_iter().enumerate() {
            end(k, CUP, &format!("offer{i}"), &mut |k| for q in [-1.0f32, 1.0] { eyeball(k, [q * APART, -l - 0.012, 0.0], [0.0, 1.0, 0.0], 0.042, c); });
        }
    });
    k.arms[g].l3 = REACH;
    k.arms[m].l3 = REACH;
    // ---- where they hang while nobody wants anything: folded, side by side
    k.at_home(g, [0.30, 1.50, -0.52], [0.05, 1.0, 0.55]);
    k.at_home(m, [-0.30, 1.50, -0.52], [-0.05, 1.0, 0.55]);
    // ---- a rod from elbow to elbow. One would think that it was this that made them do the same
    let (a, b) = (k.arms[g].fore, k.arms[m].fore);
    k.ram_between("link", a, [0.0, 0.0, 0.10], b, [0.0, 0.0, 0.10], 0.020, 1.30);
    // what feeds them
    for (n, q, arm) in [("feed.g", 1.0f32, g), ("feed.m", -1.0, m)] {
        let (u, f) = (k.arms[arm].upper, k.arms[arm].fore);
        k.on(u, |k| lies(k, &[[q * 0.03, 0.06, 0.12], [q * 0.06, 0.40, 0.085], [q * 0.05, 0.86, 0.075]], 0.022, S::HOSE));
        k.on(f, |k| lies(k, &[[q * 0.05, 0.26, 0.060], [q * 0.05, 0.62, 0.050], [q * 0.03, 1.10, 0.040]], 0.018, S::HOSE));
        k.hose(n, (u, [q * 0.05, 0.86, 0.075], [0.0, 1.0, 0.25]), (f, [q * 0.05, 0.26, 0.060], [0.0, -1.0, 0.35]), 0.54, 0.024, S::HOSE);
    }
    k.bare = false;
}

/// Eyes of other people.
const IRIS: [u32; PAIRS] = [0x6A3E1E, 0x4E7A3C, 0x9A9AA0, 0xB8860B];
/// An eyeball that looks along `way`: white, and something in it.
fn eyeball(k: &mut Bench, at: P3, way: P3, r: f32, iris: u32) {
    k.lathe(at, way, &[[r * 0.62, -r * 0.78], [r, -r * 0.10], [r * 0.86, r * 0.50], [r * 0.52, r * 0.86]], 7, S::SHELL.rust(0.0, 4.0).lit(1.02));
    k.lathe((Vec3::from(at) + Vec3::from(way) * r * 0.80).into(), way, &[[r * 0.56, 0.0], [r * 0.54, r * 0.10]], 7, S::GLASS.dyed(iris, 1.0).lit(1.9).grain(0.0));
    k.lathe((Vec3::from(at) + Vec3::from(way) * r * 0.86).into(), way, &[[r * 0.27, 0.0], [r * 0.25, r * 0.10]], 5, S::OIL);
}

/// What hangs at the end of the spine, where somebody would have a face: the glass, two reels, and the gate that the wire goes through.
fn glass(k: &mut Bench, s: &Spec, bone: Stuff, brass: Stuff) {
    let (w, h) = (GLASS[0] * 0.5, GLASS[1] * 0.5);
    // ---- a hand that holds it by its rim
    let pane = k.bone("pane", [PANE[0], PANE[1] + h + 0.10, PANE[2]]);
    k.on(pane, |k| {
        let y = -(h + 0.10);
        k.lathe([0.0, 0.10, 0.0], [0.0, -1.0, 0.0], &[[0.045, 0.0], [0.075, 0.03], [0.060, 0.08], [0.035, 0.11]], 8, S::IRON);
        for (a, b, r) in [(-w * 0.86, h, 0.016f32), (-w * 0.30, h, 0.013), (w * 0.30, h, 0.013), (w * 0.86, h, 0.016)] {
            for z in [-0.034f32, 0.034] { k.gut(&[(Vec3::new(a * 0.10, 0.03, z * 0.4), r), (Vec3::new(a * 0.70, 0.045, z * 1.2), r * 1.05), (Vec3::new(a, y + b + 0.03, z * 1.2), r * 0.9), (Vec3::new(a * 1.02, y + b - 0.075, z), r * 0.3)], 5, bone); }
        }
        for x in [-w - 0.016, w + 0.016] { k.cube([x, y, 0.0], [0.032, h * 2.0 + 0.064, 0.050], brass); }
        for q in [-1.0f32, 1.0] { k.cube([0.0, y + q * (h + 0.016), 0.0], [w * 2.0, 0.032, 0.050], brass); }
        k.socket("pane", [0.0, y, 0.0], [0.0, 0.0, -1.0]);
        // the glass while there is nothing to be seen in it: from in front, and from behind
        let dark = |t: &mut Tile| { for y in 0..34 { for x in 0..54 { let edge = x.min(53 - x).min(y).min(33 - y); let c = if y % 2 == 0 { [5, 22, 13, 255] } else { [4, 14, 9, 255] }; t.put(x, y, if edge == 0 { [3, 8, 6, 255] } else if edge == 1 { [8, 34, 21, 255] } else { c }); } } };
        for (z, e) in [(-0.010f32, 1.0f32), (0.010, -1.0)] { fine(k, [[w, y + h, z], [w, y - h, z], [-w, y - h, z], [-w, y + h, z]], [0.0, 0.0, -e], 54, 34, S::SCREEN, dark); }
        // and what goes over it: a line that wanders
        k.part("sweep", [0.0, y, 0.0], |k| { for (z, e) in [(-0.0155f32, 1.0f32), (0.0155, -1.0)] { fine(k, [[w - 0.02, 0.008, z], [w - 0.02, -0.008, z], [-w + 0.02, -0.008, z], [-w + 0.02, 0.008, z]], [0.0, 0.0, -e], 50, 1, S::SCREEN, |t| for x in 0..50 { t.put(x, 0, [40, 150, 84, shine(0.5)]); }); } });
        for i in 0..STROKES {
            k.part(&format!("draw{i}"), [0.0, y, 0.0], |k| for (z, e) in [(-0.013f32, 1.0f32), (0.013, -1.0)] {
                fine(k, [[w - 0.03, h - 0.03, z], [w - 0.03, -h + 0.03, z], [-w + 0.03, -h + 0.03, z], [-w + 0.03, h - 0.03, z]], [0.0, 0.0, -e], 50, 30, S::SCREEN, |t| stroke(t, i));
            });
        }
        // (a voice stands on the row where the mouth is, and is as long as it is loud)
        for i in 0..TONES {
            let lip = (22.5 - 15.0) / 30.0 * (h - 0.03) * 2.0;
            k.part(&format!("tone{i}"), [0.0, y - lip, 0.0], |k| for (z, e) in [(-0.0143f32, 1.0f32), (0.0143, -1.0)] {
                fine(k, [[w - 0.03, h - 0.03 + lip, z], [w - 0.03, -h + 0.03 + lip, z], [-w + 0.03, -h + 0.03 + lip, z], [-w + 0.03, h - 0.03 + lip, z]], [0.0, 0.0, -e], 50, 30, S::SCREEN, |t| tone(t, i));
            });
        }
        for i in 0..BEADS {
            k.part(&format!("view{i}"), [0.0, y, 0.0], |k| for (z, e) in [(-0.018f32, 1.0f32), (0.018, -1.0)] {
                // (from behind one sees it the wrong way round: it is glass)
                fine(k, [[w - 0.03, h - 0.03, z], [w - 0.03, -h + 0.03, z], [-w + 0.03, -h + 0.03, z], [-w + 0.03, h - 0.03, z]], [0.0, 0.0, -e], 50, 30, S::SCREEN, |t| view(t, i));
            });
        }
    });
    // ---- under it a small collar bone with a reel at either end
    k.gut(&[(Vec3::new(-0.62, 1.885, 0.055), 0.016), (Vec3::new(-0.34, 1.850, 0.035), 0.021), (Vec3::new(0.0, 1.835, 0.020), 0.030), (Vec3::new(0.34, 1.850, 0.035), 0.021), (Vec3::new(0.62, 1.885, 0.055), 0.016)], 6, bone);
    // it hangs from the beam's own rail by two rods, behind the glass
    for q in [-1.0f32, 1.0] { k.gut(&[(Vec3::new(q * 0.24, 1.850, 0.040), 0.012), (Vec3::new(q * 0.30, 2.40, 0.075), 0.010), (Vec3::new(q * 0.34, 3.30, 0.080), 0.010), (Vec3::new(q * 0.36, 3.98, 0.082), 0.014)], 5, S::STEEL); }
    for (n, q) in [("reel0", 1.0f32), ("reel1", -1.0)] {
        k.tube([q * 0.60, 1.90, 0.060], [q * 0.60, 1.90, -0.045], 0.010, 6, S::STEEL);
        k.part(n, [q * 0.60, 1.90, 0.0], |k| {
            k.gear([0.0, 0.0, 0.020], [0.0, 0.0, 1.0], 0.100, 12, 0.016, 0.010, brass);
            k.lathe([0.0, 0.0, -0.026], [0.0, 0.0, 1.0], &[[0.090, 0.0], [0.096, 0.005], [0.060, 0.012]], 12, brass);
            k.tube([0.0, 0.0, -0.016], [0.0, 0.0, 0.016], 0.052, 9, S::COIL);
            for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.tube([a.cos() * 0.066, a.sin() * 0.066, -0.028], [a.cos() * 0.066, a.sin() * 0.066, 0.028], 0.009, 5, S::STEEL); }
        });
    }
    // ---- the gate: a ring with a lens in it and two lips that hold whatever comes
    k.gut(&[(Vec3::new(0.0, 1.835, 0.010), 0.014), (Vec3::new(0.0, 1.80, -0.070), 0.013), (Vec3::new(0.0, 1.775, -0.13), 0.012)], 5, S::STEEL);
    k.moved(GATE, |k| {
        let ring: Vec<Vec<Vec3>> = (0..17).map(|i| { let a = i as f32 / 16.0 * TAU; let c = Vec3::new(a.cos() * 0.070, a.sin() * 0.070, 0.0); (0..6).map(|j| { let b = j as f32 / 6.0 * TAU; c * (1.0 + b.cos() * 0.17) + Vec3::Z * b.sin() * 0.014 }).collect() }).collect();
        k.skin(&ring, [false, false], brass);
        k.lathe([0.0, 0.0, 0.060], [0.0, 0.0, -1.0], &[[0.030, 0.0], [0.046, 0.012], [0.040, 0.026]], 8, S::IRON);
        k.beam([0.0, 0.066, 0.004], [0.0, 0.036, 0.052], 0.012, 0.012, S::STEEL);
    });
    k.part("gate.lamp", [GATE[0], GATE[1], GATE[2] + 0.034], |k| { k.tube([0.0, 0.0, 0.004], [0.0, 0.0, -0.006], 0.030, 8, S::ARC); k.lamp([0.0, 0.0, -0.06], [1.0, 0.92, 0.76], 0.8); });
    for (n, q) in [("gate.a", 1.0f32), ("gate.b", -1.0)] {
        k.part(n, [q * 0.048, GATE[1], GATE[2]], |k| { k.beam([q * 0.026, 0.0, 0.0], [-q * 0.014, 0.0, 0.0], 0.016, 0.020, S::STEEL); k.cube([-q * 0.018, 0.0, 0.0], [0.010, 0.040, 0.034], S::RUBBER); });
    }
    // ---- shears that somebody can put to it
    k.part_r("snips", [0.0, GATE[1] - 0.078, GATE[2] - 0.004], [0.0, 0.0, 0.0], |k| {
        k.tube([0.0, 0.0, -0.020], [0.0, 0.0, 0.016], 0.013, 6, S::STEEL);
        k.plate([0.0, 0.0, -0.014], &[[-0.010, 0.012], [0.010, 0.014], [0.020, 0.052], [0.004, 0.100], [-0.004, 0.060]], 0.006, S::BLADE);
    });
    k.part("snip2", [0.0, GATE[1] - 0.078, GATE[2] - 0.012], |k| { k.plate([0.0; 3], &[[0.010, 0.012], [-0.010, 0.014], [-0.020, 0.052], [-0.004, 0.100], [0.004, 0.060]], 0.006, S::BLADE); });
    // ---- the wire: from the one nape to the other, in six lengths. Its two ends hang until somebody hooks them in; where it is slack, it is slack between reel and gate
    for (n, q) in [("wire.end0", 1.0f32), ("wire.end1", -1.0)] {
        k.part(n, [q * 0.70, 1.52, 0.10], |k| { k.tube([0.0, 0.030, 0.0], [0.0, -0.012, 0.0], 0.008, 5, S::BRASS); k.gut(&[(Vec3::new(0.0, -0.010, 0.0), 0.005), (Vec3::new(0.0, -0.040, -0.006), 0.005), (Vec3::new(0.0, -0.052, -0.020), 0.004), (Vec3::new(0.0, -0.040, -0.032), 0.0015)], 5, S::STEEL); });
    }
    for (n, q) in [("wire.mid0", 1.0f32), ("wire.mid1", -1.0)] { k.part(n, wire_mid(q), |k| { k.tube([-0.004, 0.0, 0.0], [0.004, 0.0, 0.0], 0.004, 4, S::COPPER); }); }
    let b = |k: &Bench, n: &str| k.bones.iter().position(|b| b.name == n).expect("it has just been made") as Id;
    let (e0, e1, m0, m1) = (b(k, "wire.end0"), b(k, "wire.end1"), b(k, "wire.mid0"), b(k, "wire.mid1"));
    let r = 0.0042;
    for (n, a, c, l) in [
        ("w0", (e0, [0.0, 0.03, 0.0]), (0, reel(1.0)), 0.96), ("w1", (0, reel(1.0)), (m0, [0.0; 3]), 0.31), ("w2", (m0, [0.0; 3]), (0, GATE), 0.31),
        ("w3", (0, GATE), (m1, [0.0; 3]), 0.31), ("w4", (m1, [0.0; 3]), (0, reel(-1.0)), 0.31), ("w5", (0, reel(-1.0)), (e1, [0.0, 0.03, 0.0]), 0.96),
    ] { k.cable(n, a, c, l, r, S::COPPER.rust(0.0, 4.0).lit(1.25)); }
    // ---- what runs on it: eleven, and a blank one. They are warm or cold, or have no colour any more; the score says which burns
    for i in 0..BEADS {
        k.part(&format!("memo{i}"), GATE, |k| {
            k.lathe([0.0, -0.024, 0.0], [0.0, 1.0, 0.0], &[[0.010, 0.0], [0.0175, 0.014], [0.0175, 0.034], [0.010, 0.048]], 5, if i == 11 { S::STEEL } else { S::SHELL.lit(0.75) });
        });
    }
    for (n, m, c) in [("warm", S::LAMP_AMBER, [1.0, 0.62, 0.22]), ("cold", S::LAMP_COLD, [0.45, 0.75, 1.0])] {
        for i in 0..BEADS - 1 {
            let on = b(k, &format!("memo{i}"));
            k.on(on, |k| k.part(&format!("{n}{i}"), [0.0; 3], |k| {
                k.lathe([0.0, -0.020, 0.0], [0.0, 1.0, 0.0], &[[0.009, 0.0], [0.0235, 0.013], [0.0235, 0.027], [0.009, 0.040]], 5, m);
                k.lamp([0.0, 0.0, -0.03], c, 0.55);
            }));
        }
    }
    let _ = s;
}
/// Where the wire leaves a reel; and where it hangs between a reel and the gate while it is taut.
pub fn reel(q: f32) -> P3 {
    [q * 0.60, 1.90 - 0.052, 0.0]
}
fn wire_mid(q: f32) -> P3 {
    let (a, b) = (Vec3::from(reel(q)), Vec3::from(GATE));
    a.lerp(b, 0.5).into()
}

/// What it is made up out of: the drum with its two trays, five spools of hair, a tank.
fn store(k: &mut Bench, bone: Stuff, pipe: Stuff, brass: Stuff) {
    let [x, y, z] = DRUM;
    k.lathe([x, 0.10, z], [0.0, 1.0, 0.0], &[[0.44, 0.0], [0.38, 0.08], [0.25, 0.20], [0.21, 0.46], [0.24, 0.72], [0.34, 0.92], [0.40, y - 0.12]], 12, pipe);
    k.ring([x, 0.24, z], 6, 0.27, |k, _| claw(k, [0.0; 3], [0.0, 0.3, -1.0], [0.0, -1.0, 0.0], 0.27, 0.036, bone));
    let drum = k.part("drum", DRUM, |k| {
        k.lathe([0.0, -0.05, 0.0], [0.0, 1.0, 0.0], &[[0.12, 0.0], [0.075, 0.12], [0.060, 0.40], [0.075, 0.70], [0.050, 0.95], [0.022, 1.10]], 9, bone);
        for (i, y) in TRAYS.into_iter().enumerate() {
            let r = 0.60 - 0.04 * i as f32;
            k.lathe([0.0, y - 0.04, 0.0], [0.0, 1.0, 0.0], &[[0.10, 0.0], [r - 0.03, 0.022], [r, 0.034], [r, 0.062], [r - 0.022, 0.062], [r - 0.028, 0.040], [0.08, 0.034]], 16, S::STEEL);
            k.ring([0.0, y - 0.05, 0.0], 4, 0.30, |k, _| { k.gut(&[(Vec3::new(0.0, 0.03, -0.24), 0.010), (Vec3::new(0.0, -0.02, 0.0), 0.018), (Vec3::new(0.0, -0.09, 0.24), 0.022)], 5, bone); });
        }
        // ---- things that are nobody's: ears, teeth, half a jaw
        let shell = S::SHELL.lit(0.86).rust(0.12, 4.0);
        for (tray, deg) in [(0usize, 338.0f32), (0, 352.0), (1, 222.0), (1, 246.0)] {
            let p = on_tray(tray, deg);
            k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(deg * 1.7), p), |k| { k.gut(&[(Vec3::new(-0.02, 0.018, 0.045), 0.012), (Vec3::new(0.014, 0.020, 0.030), 0.018), (Vec3::new(0.020, 0.020, -0.020), 0.018), (Vec3::new(-0.010, 0.018, -0.045), 0.012)], 5, shell); });
        }
        for (tray, deg) in [(0usize, 8.0f32), (1, 300.0)] {
            let p = on_tray(tray, deg);
            k.within(Affine3A::from_rotation_translation(Quat::from_rotation_y(deg), p), |k| {
                let arch: Vec<(Vec3, f32)> = (0..7).map(|i| { let a = (i as f32 / 6.0 - 0.5) * 2.6; (Vec3::new(a.sin() * 0.066, 0.020, -a.cos() * 0.075), 0.013) }).collect();
                k.gut(&arch, 5, S::RUSTED);
                for i in 0..5 { let a = (i as f32 / 4.0 - 0.5) * 2.2; k.cone([a.sin() * 0.066, 0.028, -a.cos() * 0.075], [a.sin() * 0.066, 0.052, -a.cos() * 0.075], 0.008, 0.004, 4, shell); }
            });
        }
    });
    // ---- the eyes lie in pairs, each in a cup of its own, looking up; and they can turn
    k.on(drum, |k| {
        for i in 0..PAIRS * 2 {
            let p = eye_place(i);
            k.lathe([p.x, p.y - 0.032, p.z], [0.0, 1.0, 0.0], &[[0.036, 0.0], [0.044, 0.028]], 7, brass);
            k.part(&format!("eye{i}"), [p.x, p.y + 0.012, p.z], |k| eyeball(k, [0.0; 3], [0.0, 1.0, 0.0], 0.038, IRIS[i / 2]));
        }
        // a mirror, for whoever does not know the face; it lies against the post until it is asked for
        k.part("mirror", [0.0, 0.96, -0.07], |k| {
            k.gut(&[(Vec3::ZERO, 0.012), (Vec3::new(0.0, 0.03, -0.20), 0.011), (Vec3::new(0.0, 0.0, -0.40), 0.010)], 5, S::STEEL);
            k.lathe([0.0, 0.0, -0.40], [0.0, 1.0, 0.0], &[[0.010, -0.02], [0.018, 0.0], [0.010, 0.02]], 6, S::BRASS);
        });
    });
    let arm = k.bones.iter().position(|b| b.name == "mirror").expect("it has just been made") as Id;
    k.on(arm, |k| k.part("mirror.glass", [0.0, 0.0, -0.40], |k| {
        let oval = |r: f32, z: f32| (0..14).map(|i| { let a = i as f32 / 14.0 * TAU; Vec3::new(a.sin() * r * 0.74, -0.24 + a.cos() * r, z) }).collect::<Vec<_>>();
        k.skin(&[oval(0.205, 0.012), oval(0.215, 0.0), oval(0.205, -0.012)], [true, false], brass);
        let l = oval(0.196, -0.011);
        k.lid(&l, Vec3::NEG_Z, S::STEEL.rust(0.0, 4.0).lit(1.25).polish(1.0));
        k.tube([0.0, 0.0, 0.0], [0.0, -0.035, 0.0], 0.008, 5, S::STEEL);
    }));
    // ---- five spools on the shin behind it, one colour each
    for i in 0..5 {
        let y = 0.98 + i as f32 * 0.42;
        k.beam([-2.46, y, 1.70], [-2.32, y, 1.02], 0.030, 0.030, S::IRON);
        k.part(&format!("spool{i}"), [-2.32, y, 0.98], |k| {
            let hair = S::SINEW.dyed(HAIR[i], 1.0).lit([1.9, 1.5, 0.45, 2.2, 1.3][i]).grain(0.5);
            k.tube([0.0, 0.0, -0.11], [0.0, 0.0, 0.10], 0.040, 6, S::IRON);
            for z in [-0.105f32, 0.085] { k.lathe([0.0, 0.0, z], [0.0, 0.0, 1.0], &[[0.153, 0.0], [0.153, 0.014]], 11, brass); }
            k.lathe([0.0, 0.0, -0.090], [0.0, 0.0, 1.0], &[[0.100, 0.0], [0.126, 0.060], [0.120, 0.130], [0.092, 0.176]], 10, hair);
        });
    }
    // where the hair runs together, over the two that sew
    k.gut(&[(Vec3::new(-2.44, 3.10, 1.72), 0.020), (Vec3::new(-2.20, 3.06, 1.10), 0.016), (Vec3::new(-1.60, 3.02, 0.66), 0.013), (Vec3::new(COMB[0], COMB[1] + 0.03, COMB[2]), 0.011)], 5, S::STEEL);
    k.lathe([COMB[0], COMB[1] + 0.03, COMB[2]], [0.0, -1.0, 0.0], &[[0.010, 0.0], [0.030, 0.010], [0.026, 0.030]], 8, S::BRASS);
    for i in 0..5 { let y = 0.98 + i as f32 * 0.42; k.tube([-2.28, y + 0.11, 0.90], [COMB[0] + 0.004 * i as f32, COMB[1], COMB[2]], 0.0035, 4, S::SINEW.dyed(HAIR[i], 1.0).lit([1.9, 1.5, 0.45, 2.2, 1.3][i])); }
    // ---- a tank in the corner on the left, and a drum of paper on which something is always being written
    k.lathe([2.02, 0.10, 1.32], [0.0, 1.0, 0.0], &[[0.30, 0.0], [0.34, 0.06], [0.34, 0.92], [0.26, 1.06], [0.10, 1.12]], 12, S::PLATE_DARK);
    k.main_pipe(&[[2.02, 1.18, 1.32], [2.02, 1.36, 1.32], [1.70, 1.44, 1.52], [0.70, 1.40, 1.90]], 0.060, S::COPPER_PIPE);
    let desk = [2.14f32, 1.02f32, -0.86f32];
    k.taper([desk[0] + 0.10, 0.10, desk[2]], [0.26, 0.30], [desk[0] + 0.04, desk[1] - 0.10, desk[2]], [0.20, 0.34], S::BLACK_IRON).panel(F::Sides, 0.03);
    k.cube([desk[0] + 0.02, desk[1] - 0.06, desk[2]], [0.34, 0.08, 0.44], S::BLACK_IRON);
    for z in [-0.17f32, 0.17] { k.gut(&[(Vec3::new(desk[0] + 0.09, desk[1] - 0.03, desk[2] + z), 0.022), (Vec3::new(desk[0] + 0.05, desk[1] + 0.05, desk[2] + z), 0.017), (Vec3::new(desk[0], desk[1] + 0.12, desk[2] + z), 0.020)], 5, bone); }
    k.part("paper", [desk[0], desk[1] + 0.12, desk[2]], |k| {
        k.tube([0.0, 0.0, -0.18], [0.0, 0.0, 0.18], 0.016, 6, S::STEEL);
        k.tube([0.0, 0.0, -0.145], [0.0, 0.0, 0.145], 0.098, 12, S::SHELL.lit(0.95).rust(0.08, 5.0)).draw(F::Skin, |t, d| for y in 0..t.h { let m = t.h as f32 * 0.5; for x in 0..t.w { let v = m + (x as f32 * 1.9).sin() * m * 0.28 + (d.f() - 0.5) * 2.0; if (v - y as f32).abs() < 0.6 { t.put(x, y, [92, 26, 20, 255]); } } });
    });
    k.gut(&[(Vec3::new(desk[0] - 0.13, desk[1] - 0.03, desk[2] + 0.18), 0.012), (Vec3::new(desk[0] - 0.16, desk[1] + 0.12, desk[2] + 0.16), 0.010), (Vec3::new(desk[0] - 0.13, desk[1] + 0.22, desk[2] + 0.10), 0.009)], 5, S::STEEL);
    k.part("pen", [desk[0] - 0.13, desk[1] + 0.22, desk[2] + 0.10], |k| { k.tube([0.0, -0.012, 0.0], [0.0, 0.016, 0.0], 0.013, 6, S::BRASS); k.gut(&[(Vec3::ZERO, 0.007), (Vec3::new(0.05, 0.03, -0.06), 0.006), (Vec3::new(0.115, 0.012, -0.10), 0.0025)], 5, S::STEEL); });
}
/// At how many degrees the n-th pair of eyes lies on the upper tray; the one after the last is where hers will be.
pub fn eye_deg(pair: usize) -> f32 {
    72.0 + pair as f32 * 25.0
}
/// Where an eye lies on the drum.
pub fn eye_place(i: usize) -> Vec3 {
    let a = eye_deg(i / 2).to_radians();
    let r = if i & 1 == 0 { 0.295 } else { 0.295 + APART * 2.0 };
    Vec3::new(a.sin() * r, TRAYS[1] + 0.035, -a.cos() * r)
}
/// The colours on the spools: straw, copper, black, ash, brown.
pub const HAIR: [u32; 5] = [0xD0A040, 0xB85A24, 0x2A2430, 0xC8C8D0, 0x6A4026];
/// Where the hair comes together before the two take it.
pub const COMB: P3 = [-1.06, 2.72, 0.34];

/// The three small ones: two that sew, behind the pot, and one that sees to it that she looks.
fn hands(k: &mut Bench, s: &Spec, bone: Stuff) {
    // ---- they hang from two bones that come out of the chest
    k.gut(&[(Vec3::new(-0.14, 3.24, 1.96), 0.062), (Vec3::new(-0.62, 3.22, 1.48), 0.046), (Vec3::new(-0.98, 3.06, 0.86), 0.042), (Vec3::new(-1.06, 2.86, 0.30), 0.050)], 7, bone);
    k.gut(&[(Vec3::new(-0.60, 2.78, 0.26), 0.036), (Vec3::new(-0.82, 2.86, 0.33), 0.044), (Vec3::new(-1.06, 2.88, 0.38), 0.050), (Vec3::new(-1.30, 2.86, 0.33), 0.044), (Vec3::new(-1.52, 2.78, 0.26), 0.036)], 7, bone);
    k.gut(&[(Vec3::new(0.14, 3.24, 1.96), 0.062), (Vec3::new(0.52, 3.20, 1.46), 0.046), (Vec3::new(0.78, 3.02, 0.84), 0.042), (Vec3::new(0.80, 2.78, 0.26), 0.052)], 7, bone);
    k.bare = true;
    for (n, x) in [("sew0", -0.60f32), ("sew1", -1.52)] {
        let a = k.arm(n, [x, 2.74, 0.26], [180.0, 0.0, 0.0], Size { upper: 0.84, fore: 0.82, heft: 0.050 }, Look::Insect, Tool::Tongs(0.12));
        k.at_home(a, [(x + 1.06) * 0.10, 0.80, -0.46], [(x + 1.05) * -0.5, 1.0, 0.55]);
        let t = k.arms[a].tool;
        k.cable(&format!("floss.{n}"), (0, COMB), (t, [0.0, -0.10, 0.0]), 1.50, 0.0035, S::SINEW.dyed(HAIR[s.variant as usize % 5], 1.0).lit([1.9, 1.5, 0.45, 2.2, 1.3][s.variant as usize % 5]));
    }
    let a = k.arm("nurse", [0.80, 2.73, 0.26], [180.0, 0.0, 0.0], Size { upper: 0.94, fore: 0.92, heft: 0.052 }, Look::Insect, Tool::Tongs(0.12));
    k.at_home(a, [0.14, 0.86, -0.50], [-0.1, 1.0, 0.45]);
    k.bare = false;
    // ---- what the one on the left has besides two fingers: a needle that folds out of the wrist, and the cards
    let hand = k.arms[a].tool;
    k.on(hand, |k| {
        k.part("rod", [0.034, -0.010, 0.0], |k| {
            k.tube([0.0, 0.010, 0.0], [0.0, -0.045, 0.0], 0.010, 6, S::BRASS);
            k.cone([0.0, -0.040, 0.0], [-0.030, -0.176, 0.0], 0.006, 0.002, 5, S::BLADE);
        });
        k.part("rod.arc", [0.004, -0.186, 0.0], |k| { k.tube([0.0, 0.010, 0.0], [0.0, -0.002, 0.0], 0.0055, 5, S::ARC); k.lamp([0.0, -0.02, 0.0], [0.7, 0.85, 1.0], 0.5); });
        for (i, word) in WORDS.into_iter().enumerate() {
            k.part_r(&format!("card{i}"), [0.0, -0.128, 0.0], [0.0; 3], |k| {
                let n = word.len() as i32 * 4 + 3;
                let (w, h) = (n as f32 * 0.0088 * 0.5, 0.050);
                k.cube([0.0, -h, 0.0], [w * 2.0 + 0.012, h * 2.0 + 0.010, 0.006], S::ENAMEL);
                for z in [-1.0f32, 1.0] {
                    fine(k, [[-w * z, 0.0, z * 0.0042], [-w * z, -h * 2.0, z * 0.0042], [w * z, -h * 2.0, z * 0.0042], [w * z, 0.0, z * 0.0042]], [0.0, 0.0, z], n, 11, S::ENAMEL, |t| {
                        for y in 0..11 { for x in 0..n { t.put(x, y, if y == 0 || y == 10 || x == 0 || x == n - 1 { [150, 128, 96, 255] } else { [222, 214, 186, 255] }); } }
                        t.write(2, 3, word, 1, [32, 26, 26, 255]);
                    });
                }
            });
        }
    });
    // ---- the box they stand in, by the cradle
    k.gut(&[(Vec3::new(1.62, 2.30, 0.98), 0.016), (Vec3::new(1.60, 2.16, 0.70), 0.013), (Vec3::new(1.56, 2.08, 0.52), 0.013)], 5, S::STEEL);
    k.gut(&[(Vec3::new(1.62, 2.30, 0.98), 0.018), (Vec3::new(1.30, 2.62, 1.12), 0.018), (Vec3::new(0.76, 3.03, 0.90), 0.020)], 5, S::STEEL);
    k.cube([1.56, 2.00, 0.50], [0.30, 0.10, 0.14], S::PLATE_DARK);
    for i in 0..5 { k.cube_r([1.56, 2.06 + 0.012 * (i % 2) as f32, 0.455 + 0.022 * i as f32], [0.26, 0.10, 0.006], [4.0 - 2.0 * i as f32, 0.0, 0.0], S::ENAMEL); }
    k.socket("cards", [1.56, 2.13, 0.50], [0.0, 1.0, 0.0]);
}

/// One warm lamp over her. Over the other a cold one; and beside that a third, that is not lit until there is somebody.
fn lamps(k: &mut Bench, s: &Spec) {
    let shade = if s.house == 1 { S::BLACK_IRON } else { S::ENAMEL_GREEN };
    for (n, x, m, c, q) in [("lamp.her", 1.42f32, S::LAMP_AMBER, [1.0f32, 0.72, 0.40], -1.0f32), ("lamp.pot", -1.52, S::LAMP_COLD, [0.56, 0.80, 1.0], 1.0), ("lamp.too", -1.16, S::LAMP_AMBER, [1.0, 0.72, 0.40], 1.0)] {
        let too = n == "lamp.too";
        k.gut(&[(Vec3::new(x.signum() * 2.30, 4.00, -1.16), 0.030), (Vec3::new(x * 1.10, 3.86, -1.34), 0.022), (Vec3::new(x, 3.56, -1.36), 0.016)], 6, S::IRON);
        k.part_r(n, [x, 3.54, -1.36], [0.0, 0.0, 0.0], |k| {
            // (it looks at the head it is meant for)
            let to = Vec3::new(x.signum() * X, 1.50, Z) - Vec3::new(x, 3.54, -1.36);
            k.within(crate::shapes::seat(Vec3::ZERO, to), |k| {
                let r = if too { 0.115 } else { 0.165 };
                k.lathe([0.0, -0.03, 0.0], [0.0, 1.0, 0.0], &[[0.020, 0.0], [0.040, 0.03], [r * 0.45, 0.09], [r * 0.95, 0.20], [r, 0.25]], 11, shade);
                k.tube([0.0, 0.165, 0.0], [0.0, 0.200, 0.0], r * 0.62, 9, m.lit(1.05));
                k.lamp([0.0, 0.34, 0.0], c, if too { 5.6 } else { 6.4 });
            });
        });
        let _ = q;
    }
}

// ------------------------------------------------------------------------------------------------ what is seen in the glass

/// For drawing in lines of light, as a needle would on smoked glass.
struct Pen<'a>(&'a mut Tile);
impl Pen<'_> {
    const ON: Rgba = [150, 255, 190, 254 - 110];
    const DIM: Rgba = [38, 150, 84, 254 - 80];
    fn line(&mut self, a: [f32; 2], b: [f32; 2], c: Rgba) {
        let n = ((a[0] - b[0]).abs().max((a[1] - b[1]).abs())).ceil().max(1.0) as i32;
        for i in 0..=n { let u = i as f32 / n as f32; self.0.put((a[0] + (b[0] - a[0]) * u).round() as i32, (a[1] + (b[1] - a[1]) * u).round() as i32, c); }
    }
    fn path(&mut self, p: &[[f32; 2]], c: Rgba) {
        for w in p.windows(2) { self.line(w[0], w[1], c); }
    }
    /// Part of an oval, from so many degrees to so many: 0 is on the right, 90 below.
    fn arc(&mut self, m: [f32; 2], r: [f32; 2], from: f32, to: f32, c: Rgba) {
        let n = ((to - from).abs() / 12.0).ceil().max(2.0) as i32;
        let at = |i: i32| { let a = (from + (to - from) * i as f32 / n as f32).to_radians(); [m[0] + a.cos() * r[0], m[1] + a.sin() * r[1]] };
        for i in 0..n { self.line(at(i), at(i + 1), c); }
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        self.0.rect(x, y, w, h, c);
    }
}
/// One stroke of a face, as the feeler finds it: nothing but the line. The glass shows whoever is copied the right way round, as one sees them.
fn stroke(t: &mut Tile, n: usize) {
    let (on, dim) = (Pen::ON, Pen::DIM);
    let mut p = Pen(t);
    let m = 25.0;
    match n {
        0 => { p.path(&[[m - 11.0, 14.0], [m - 10.0, 21.0], [m - 6.0, 26.0], [m, 28.0], [m + 6.0, 26.0], [m + 10.0, 21.0], [m + 11.0, 14.0]], on); }
        1 | 2 => { let q = if n == 1 { 1.0f32 } else { -1.0 }; p.path(&[[m + q * 2.0, 9.0], [m + q * 5.0, 7.0], [m + q * 9.0, 9.0]], on); }
        3 | 4 => { let q = if n == 3 { 1.0f32 } else { -1.0 }; let c = [m + q * 5.5, 13.0]; p.arc(c, [3.0, 2.4], 0.0, 360.0, on); p.bar(c[0] as i32, 12, 2, 2, on); }
        5 => p.path(&[[m, 11.0], [m - 1.0, 17.0], [m + 1.0, 18.0]], on),
        6 => { p.path(&[[m - 4.0, 22.0], [m - 1.0, 21.0], [m, 22.0], [m + 1.0, 21.0], [m + 4.0, 22.0]], on); p.path(&[[m - 4.0, 22.0], [m, 24.0], [m + 4.0, 22.0]], on); }
        7 | 8 => { let q = if n == 7 { 1.0f32 } else { -1.0 }; p.path(&[[m + q * 11.0, 12.0], [m + q * 13.0, 11.0], [m + q * 13.0, 16.0], [m + q * 11.0, 18.0]], on); }
        9 => { p.path(&[[m - 11.0, 12.0], [m - 10.0, 5.0], [m - 5.0, 1.0], [m, 0.0], [m + 5.0, 1.0], [m + 10.0, 5.0], [m + 11.0, 12.0]], on); p.path(&[[m, 0.0], [m - 5.0, 5.0], [m - 10.0, 8.0]], dim); p.path(&[[m, 0.0], [m + 6.0, 4.0], [m + 10.0, 8.0]], dim); }
        _ => { p.path(&[[m + 8.0, 16.0], [m + 7.0, 18.0], [m + 8.0, 20.0], [m + 6.0, 23.0]], on); }
    }
    // (and where on her it was, in figures nobody else needs)
    let mut d = crate::dice::Dice::new(n as u64 * 37 + 3);
    let x = if n & 1 == 0 { 1 } else { 40 };
    p.bar(x, 2 + (n as i32 / 2) * 4, d.int(3, 8), 1, dim);
    p.bar(x, 4 + (n as i32 / 2) * 4, d.int(2, 6), 1, dim);
}
/// What a word looks like as it comes out of a mouth: hers goes to the left, to where she is; the other's to the right. When it is right it is hers in a mirror.
fn tone(t: &mut Tile, n: usize) {
    let mut p = Pen(t);
    let q = if n == 0 { -1 } else { 1 };
    let mut d = crate::dice::Dice::new(n as u64 * 91 + 5);
    let hump = |x: f32, m: f32, w: f32, h: f32| h * (-((x - m) / w).powi(2)).exp();
    for i in 0..19 {
        let x = i as f32;
        let hers = hump(x, 4.0, 2.4, 6.4).max(hump(x, 12.5, 3.2, 4.6)).max(0.4);
        let v = match n {
            0 | 3 => hers,
            1 => if i < 13 { d.range(2.2, 6.6) } else { 0.4 },
            _ => (hump(x, 5.5, 2.0, 5.4).max(hump(x, 10.5, 2.2, 5.4)) + d.range(-1.3, 1.3)).max(0.4),
        }.round() as i32;
        let c = if i & 1 == 0 { Pen::ON } else { Pen::DIM };
        p.bar(25 + q * (6 + i) - (q < 0) as i32, 22 - v, 1, v * 2 + 1, c);
    }
}
/// The `n`-th picture for whoever has no better one: a face that was kind, a cup, a door, two hands, rain, a dog, stairs, a lamp over a table, a face that shouted, books, this room; and
/// last the one that is woven in.
fn view(t: &mut Tile, n: usize) {
    for y in 0..t.h { for x in 0..t.w { t.put(x, y, if y % 2 == 0 { [6, 27, 16, 255] } else { [4, 16, 10, 255] }); } }
    let (on, dim) = (Pen::ON, Pen::DIM);
    let mut p = Pen(t);
    match n {
        0 | 8 => {
            p.arc([17.0, 13.0], [8.0, 10.0], 0.0, 360.0, on);
            p.arc([17.0, 9.0], [9.5, 8.5], 180.0, 360.0, dim);
            p.path(&[[7.5, 9.0], [6.5, 17.0], [8.5, 22.0]], dim);
            p.path(&[[26.5, 9.0], [27.5, 17.0], [25.5, 22.0]], dim);
            if n == 0 { p.arc([13.5, 12.0], [2.0, 1.6], 180.0, 360.0, on); p.arc([20.5, 12.0], [2.0, 1.6], 180.0, 360.0, on); p.arc([17.0, 16.0], [4.0, 3.0], 10.0, 170.0, on); }
            else { p.line([11.0, 9.0], [15.0, 11.0], on); p.line([23.0, 9.0], [19.0, 11.0], on); p.bar(13, 12, 2, 2, on); p.bar(20, 12, 2, 2, on); p.arc([17.0, 18.0], [3.0, 3.2], 0.0, 360.0, on); p.bar(16, 17, 3, 3, on); }
            p.path(&[[13.0, 23.0], [12.0, 26.0], [6.0, 28.0]], on);
            p.path(&[[21.0, 23.0], [22.0, 26.0], [28.0, 28.0]], on);
        }
        1 => { p.path(&[[9.0, 12.0], [10.0, 23.0], [22.0, 23.0], [23.0, 12.0]], on); p.arc([16.0, 12.0], [7.0, 2.0], 0.0, 360.0, on); p.arc([24.0, 16.5], [3.5, 3.5], -80.0, 90.0, on); p.arc([16.0, 25.0], [11.0, 2.0], 0.0, 180.0, dim); for x in [12.0, 16.0, 20.0] { p.path(&[[x, 9.0], [x + 1.5, 7.0], [x - 0.5, 5.0], [x + 1.0, 2.0]], dim); } }
        2 => { p.path(&[[10.0, 27.0], [10.0, 3.0], [25.0, 3.0], [25.0, 27.0]], on); p.path(&[[10.0, 3.0], [17.0, 6.0], [17.0, 29.0], [10.0, 27.0]], on); p.bar(15, 16, 1, 2, on); for i in 0..5 { p.line([18.0 + i as f32 * 1.6, 27.0], [21.0 + i as f32 * 3.0, 29.0], dim); } p.line([3.0, 27.0], [9.0, 27.0], dim); }
        3 => { for q in [0.0f32, 1.0] { let f = |x: f32, y: f32| [if q == 0.0 { x } else { 34.0 - x }, y]; p.path(&[f(2.0, 26.0), f(6.0, 20.0), f(7.0, 14.0), f(5.0, 11.0), f(7.0, 10.0), f(9.5, 14.0)], on); for (i, h) in [4.0f32, 3.0, 4.0, 7.0].into_iter().enumerate() { let x = 9.5 + i as f32 * 2.0; p.path(&[f(x, 14.0), f(x + 0.4, h), f(x + 1.4, h), f(x + 1.8, 14.0)], on); } p.path(&[f(17.0, 14.0), f(15.5, 20.0), f(13.0, 27.0)], on); } }
        4 => { p.path(&[[6.0, 3.0], [28.0, 3.0], [28.0, 26.0], [6.0, 26.0], [6.0, 3.0]], on); p.line([17.0, 3.0], [17.0, 26.0], on); p.line([6.0, 14.0], [28.0, 14.0], on); for (x, y, l) in [(9.0, 5.0, 5.0), (13.0, 8.0, 4.0), (21.0, 5.0, 6.0), (25.0, 9.0, 4.0), (10.0, 17.0, 6.0), (14.0, 16.0, 4.0), (20.0, 18.0, 5.0), (24.0, 16.0, 7.0)] { p.line([x, y], [x - 1.0, y + l], dim); } p.line([3.0, 27.0], [31.0, 27.0], on); }
        5 => { p.path(&[[6.0, 18.0], [8.0, 13.0], [20.0, 13.0], [23.0, 9.0], [22.0, 5.0], [24.0, 7.0], [28.0, 7.0], [31.0, 10.0], [28.0, 12.0], [26.0, 12.0], [25.0, 18.0]], on); p.path(&[[8.0, 18.0], [8.0, 26.0]], on); p.path(&[[11.0, 19.0], [12.0, 26.0]], on); p.path(&[[22.0, 19.0], [21.0, 26.0]], on); p.path(&[[25.0, 18.0], [25.0, 26.0]], on); p.line([10.0, 19.0], [23.0, 19.0], on); p.path(&[[6.0, 15.0], [3.0, 11.0], [4.0, 8.0]], on); p.bar(26, 9, 1, 1, on); p.line([2.0, 27.0], [32.0, 27.0], dim); }
        6 => { let mut v = vec![[3.0f32, 5.0f32]]; for i in 0..6 { let (x, y) = (3.0 + i as f32 * 4.5, 5.0 + i as f32 * 4.0); v.push([x + 4.5, y]); v.push([x + 4.5, y + 4.0]); } p.path(&v, on); p.path(&[[5.0, 0.0], [30.0, 22.0]], dim); p.line([10.0, 5.0], [10.0, 9.0], dim); p.line([19.0, 13.0], [19.0, 17.0], dim); }
        7 => { p.line([17.0, 0.0], [17.0, 6.0], on); p.path(&[[14.0, 6.0], [20.0, 6.0], [25.0, 11.0], [9.0, 11.0], [14.0, 6.0]], on); for q in [-1.0f32, 1.0] { p.line([17.0 + q * 8.0, 12.0], [17.0 + q * 13.0, 21.0], dim); p.line([17.0 + q * 3.0, 12.0], [17.0 + q * 5.0, 21.0], dim); } p.line([3.0, 22.0], [31.0, 22.0], on); p.line([6.0, 23.0], [6.0, 29.0], on); p.line([28.0, 23.0], [28.0, 29.0], on); p.bar(11, 20, 3, 2, on); p.bar(21, 19, 2, 3, on); }
        9 => { for y in [2.0f32, 11.0, 20.0, 28.0] { p.line([4.0, y], [30.0, y], on); } p.line([4.0, 2.0], [4.0, 28.0], on); p.line([30.0, 2.0], [30.0, 28.0], on); for (r, y) in [(0i32, 10i32), (1, 19), (2, 27)] { let mut x = 6; let mut i = r * 3; while x < 28 { let h = [6, 5, 7, 4, 6, 7, 5][(i % 7) as usize]; if i % 5 != 3 { p.bar(x, y - h + 1, 1 + (i % 2), h, if i % 3 == 0 { on } else { dim }); } x += 3; i += 1; } } }
        10 => {
            // two on their necks, face to face; and what hangs between them
            for q in [0.0f32, 1.0] { let f = |x: f32, y: f32| [if q == 0.0 { x } else { 34.0 - x }, y]; let c = if q == 0.0 { on } else { dim }; p.path(&[f(12.0, 8.0), f(12.8, 13.0), f(14.0, 14.0), f(12.8, 15.0), f(12.6, 17.0), f(10.0, 18.5), f(6.0, 18.0), f(4.0, 14.0), f(4.0, 8.0), f(7.0, 5.0), f(12.0, 8.0)], c); p.bar(if q == 0.0 { 10 } else { 23 }, 11, 2, 1, c); p.line(f(8.0, 19.0), f(8.0, 27.0), c); p.line(f(5.0, 28.0), f(11.0, 28.0), c); }
            p.path(&[[6.0, 3.0], [17.0, 1.0], [28.0, 3.0]], dim);
        }
        _ => { let w = 5; p.bar(12, 5, 10, w, on); p.bar(18, 9, 4, 6, on); p.bar(12, 13, 10, w - 1, on); p.bar(12, 15, 4, 7, on); p.bar(12, 21, 10, w - 1, on); }
    }
    // ---- beside it when it was, and what she says of it, in lines nobody can read from here
    let mut d = crate::dice::Dice::new(n as u64 * 71 + 5);
    if n < 11 { let day = format!("{}.{}", d.int(1, 28), d.int(1, 12)); p.0.write(35, 2, &day[..day.len().min(4)], 1, on); }
    for y in 0..8 {
        let (mut x, end) = (35, if y == 7 { 41 } else { 48 });
        while x < end { let l = d.int(1, 5).min(end - x); p.bar(x, 10 + y * 2, l, 1, if n == 11 { dim } else if d.chance(0.3) { on } else { dim }); x += l + 1; }
    }
}

// ------------------------------------------------------------------------------------------------ what it does by itself

/// The places on a face that a hand goes to that is thinking of one: right and up from between the eyes, in metres.
const DREAM: [[f32; 2]; 12] = [[-0.09, 0.075], [-0.03, 0.090], [0.03, 0.088], [0.09, 0.072], [0.125, 0.0], [0.105, -0.075], [0.040, -0.115], [0.0, -0.105], [-0.040, -0.115], [-0.02, -0.02], [-0.10, -0.065], [-0.125, 0.01]];

fn habit(rig: &Rig, _: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    let c = n.clock;
    let b = |k: &str| rig.bone(k);
    let sets = |p: &mut Pose, k: &str, v: f32| p.grow[rig.bone(k) as usize] = Vec3::splat(v.max(GONE));
    // ---- the two necks: the cradle as any other, and what stands in the pot
    alive(rig, p, n, 0);
    alive(rig, p, n, 1);
    // (when it is done both are held out, side by side, with open fingers, until somebody has taken one)
    if n.state > 0.5 {
        for w in 0..2 {
            if !n.heads[w].there { continue; }
            let q = Throat::of(rig, w);
            for i in 0..3 { p.turn[q.f[i] as usize] = Quat::from_rotation_x(WIDE[0].to_radians()); if let Some(a) = q.a[i] { p.turn[a as usize] = Quat::from_rotation_x(WIDE[1].to_radians()); } }
            p.turn(q.seat, Vec3::X, OFFERED[1]);
            p.turn(q.seat, Vec3::Y, if w == 0 { OFFERED[0] } else { -OFFERED[0] });
        }
    }
    let (near, stare, night) = (since(n.clocks.near, 1.4, 3.0), since(n.clocks.stare, 0.8, 2.0), n.clocks.night);
    let her = n.heads[0].there;
    let second = n.heads[1].there;
    // (down in the pot nothing burns as long as there is nobody)
    if !second { for l in Throat::of(rig, 1).bead.into_iter().flatten() { p.lamp[l] = 0.0; } }
    // ---- the chest breathes, slowly, and holds its breath when it is looked at
    let deep = 1.0 - 0.7 * stare;
    let air = ((n.run * 0.74).sin() + 0.35 * (n.run * 0.31).sin()) * deep;
    for (k, q) in [("rib.l", 1.0f32), ("rib.r", -1.0)] {
        p.turn(b(k), Vec3::Y, q * (air * 1.5 - 2.0 * near));
        p.slide(b(k), Vec3::Y * air * 0.006);
    }
    p.slide(b("pane"), Vec3::Y * air * 0.004);
    // ---- the glass turns to whoever is near
    let to = |from: Vec3| n.eyes.map(|e| { let d = e - from; let f = d.normalize_or(Vec3::NEG_Z); ((-f.x).atan2(-f.z).to_degrees(), f.y.asin().to_degrees()) }).unwrap_or((0.0, 0.0));
    let look = to(PANE.into());
    p.turn(b("pane"), Vec3::X, stir(c * 0.21, s ^ 3) * 1.4);
    p.turn(b("pane"), Vec3::Y, look.0.clamp(-9.0, 9.0) * near + stir(c * 0.17, s ^ 4) * 1.2);
    let line = (n.run * 0.23 + stir(c * 0.6, s ^ 6) * 0.05).rem_euclid(1.0);
    p.slide(b("sweep"), Vec3::Y * (0.23 - 0.46 * line));
    for i in 0..BEADS { sets(p, &format!("view{i}"), GONE); sets(p, &format!("memo{i}"), GONE); }
    // ---- whatever is not wanted yet is not there
    for k in ["swell", "box", "box.lamp", "flame", "rod.arc"] { sets(p, k, GONE); }
    for i in 0..6 { sets(p, &format!("skin{i}"), GONE); }
    for i in 0..STROKES { sets(p, &format!("draw{i}"), GONE); }
    for i in 0..TONES { sets(p, &format!("tone{i}"), GONE); }
    for i in 0..4 { sets(p, &format!("slime{i}.0"), GONE); }
    for i in 0..WORDS.len() { sets(p, &format!("card{i}"), GONE); }
    for i in 0..PAIRS { sets(p, &format!("offer{i}"), GONE); }
    for i in 1..4 { sets(p, &format!("wet{i}"), GONE); }
    p.turn(b("rod"), Vec3::X, 158.0);
    p.turn(b("snips"), Vec3::Z, 152.0);
    p.turn(b("snip2"), Vec3::Z, -152.0);
    // ---- with nobody in it the cradle is held out to whoever comes; and the pot has shut over what is in it
    p.turn(b("table"), Vec3::Y, if her || second { 0.0 } else { READY } + stir(c * 0.13, s ^ 8) * 0.5);
    let up = if second { 1.0 } else { 0.0 };
    p.slide(b("seat1"), Vec3::Y * -DEEP * (1.0 - up));
    p.slide(b("pot"), Vec3::Y * -SINKS * up);
    p.slide(b("oil"), Vec3::Y * (stir(c * 0.6, s ^ 12) * 0.0015));
    // now and then something comes up in it, and thinks better of it
    if up < 0.5 {
        let every = 19.0 + (s % 9) as f32;
        let x = (c + s as f32 * 3.7).rem_euclid(every);
        let k = since(x - 0.0, 2.2, 1.0) * (1.0 - since(x - 3.4, 1.3, 1.0));
        sets(p, "swell", k);
        p.slide(b("swell"), Vec3::new(stir((c / every).floor(), s ^ 21) * 0.12, 0.0, stir((c / every).floor(), s ^ 22) * 0.12));
    }
    let (wide, tip) = (if n.state > 0.5 { 36.0 } else if her { 24.0 } else { 44.0 }, stir(c * 0.4, s ^ 14) * 2.0);
    p.turn(b("tip.pad.l"), Vec3::Y, -wide - tip + 5.0 * near);
    p.turn(b("tip.pad.r"), Vec3::Y, wide - tip - 5.0 * near);
    p.turn(b("glare"), Vec3::Y, 78.0);
    // ---- the drum goes on by a place now and then; the eyes in it look at whoever comes, or at whoever speaks
    let step = (n.run / 7.7).floor();
    let part = crate::score::Ease::Snap.at(((n.run / 7.7).fract() * 9.0).min(1.0));
    p.turn(b("drum"), Vec3::Y, ((step + part) * 24.0).rem_euclid(360.0));
    let speaks = (0..2).map(|i| n.heads[i].talk).fold(0.0f32, f32::max);
    let whom = if speaks > 0.15 { Some(Vec3::new(if n.heads[1].talk > n.heads[0].talk { -X } else { X }, 1.55, Z)) } else { n.eyes.filter(|_| near > 0.02) };
    for i in 0..PAIRS * 2 { look_at(rig, p, i, whom, if speaks > 0.15 { 1.0 } else { near }, c, s); }
    p.turn(b("mirror"), Vec3::X, -84.0);
    // ---- the pen writes how she is; the paper goes under it
    let (fear, talk) = (n.heads[0].fear, n.heads[0].talk);
    let awake = n.heads[0].awake() as u8 as f32;
    p.turn(b("paper"), Vec3::Z, (n.run * 9.0).rem_euclid(360.0));
    p.turn(b("pen"), Vec3::Y, stir(c * (1.6 + 5.0 * fear), s ^ 30) * (2.0 + awake * (5.0 + 22.0 * fear + 8.0 * talk)));
    // ---- lamps: hers warm; the other's cold until there is somebody
    let dim = (0.18 + 0.82 * n.rate) * (1.0 - 0.30 * night);
    let lamp = |p: &mut Pose, k: &str, v: f32| { let q = rig.bone(k); for (i, l) in rig.lamps.iter().enumerate() { if l.bone == q { p.lamp[i] *= v; } } };
    for (k, v) in [("lamp.her", if her { 1.0 } else { 0.55 }), ("lamp.pot", if second { 0.0 } else { 0.85 }), ("lamp.too", up)] { lamp(p, k, v * dim); p.turn(b(k), Vec3::Z, stir(c * 0.31, s ^ (40 + v.to_bits() as u64 % 7)) * 1.6); }
    for k in ["glare.lamp", "flame", "rod.arc", "box.lamp", "gate.lamp"] { lamp(p, k, 0.0); }
    lamp(p, "lens", 0.05 + 0.45 * near);
    for i in 0..BEADS - 1 { for w in ["warm", "cold"] { lamp(p, &format!("{w}{i}"), 0.0); } }
    // ---- and the two that do the same. Whoever comes near is traced: the ball goes over their face, from where it is, and over the pot the other hand does it too
    if n.t.is_some() { return; }
    let k = near.min(1.0);
    let x = c * 0.55 + (s % 11) as f32;
    let (i, u) = (x.floor() as usize, x.fract());
    let u = crate::score::Ease::Stalk.at((u * 1.35).min(1.0));
    let q = |i: usize| Vec3::new(DREAM[(i * 5 + 3) % 12][0], DREAM[(i * 5 + 3) % 12][1], 0.0);
    let o = q(i).lerp(q(i + 1), u);
    for (arm, side) in [("guide", 1.0f32), ("maker", -1.0)] {
        let a = rig.arm(arm);
        let foot = Vec3::new(side * X, BEAM[1] - 0.10 - rig.arms[a].lift, BEAM[2]);
        let home = Vec3::new(side * X, BEAM[1] - 0.10, BEAM[2]) + Vec3::new(rig.arms[a].home.0.x, -rig.arms[a].home.0.y, -rig.arms[a].home.0.z);
        let rests = home + Vec3::new(stir(c * 0.2, s ^ 50), stir(c * 0.23, s ^ 51), stir(c * 0.19, s ^ 52)) * 0.02;
        let (tip, way) = if side > 0.0 {
            // as near to that face as it can come, and no nearer than an arm's length
            let face = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
            let d = (face - foot).normalize_or(Vec3::NEG_Z);
            let at = Vec3::new((foot.x + d.x * 1.9).clamp(0.1, 1.9), 1.62, (foot.z + d.z * 1.9).max(-1.55));
            let across = Vec3::new(-d.z, 0.0, d.x).normalize_or(Vec3::X);
            (at + (across * o.x + Vec3::Y * o.y) * 0.85, (face - at).normalize_or(Vec3::NEG_Z))
        } else {
            let turn = Quat::from_rotation_y((-TURNED).to_radians());
            (Vec3::new(-X, Y + 0.24, Z) + turn * Vec3::new(o.x * 0.85, o.y * 0.85, -0.20), turn * Vec3::new(0.0, -0.55, 1.0))
        };
        p.reach[a] = Some(Reach { from: Spot::At(rests), to: Spot::At(tip), mix: k, arc: Vec3::new(0.0, 0.10, -0.10), way: (Way::Dir(Vec3::new(0.05 * side, -1.0, -0.55)), Way::Dir(way), k), roll: 0.0, open: 0.4, shake: Vec3::ZERO });
    }
}
/// How the two are held out when it is over (`Now::state` 1): turned so far to the front, and tipped so far.
pub const OFFERED: [f32; 2] = [-14.0, -4.0];
/// How far the table is turned while it waits: the empty cradle is held out in front, on the left.
pub const READY: f32 = 45.0;

/// One of the eyes on the drum looks at something, as far as it can.
fn look_at(rig: &Rig, p: &mut Pose, i: usize, whom: Option<Vec3>, much: f32, c: f32, seed: u64) {
    let e = rig.bone(&format!("eye{i}"));
    let wander = Vec3::new(stir(c * 0.5, seed ^ (60 + i as u64 / 2)), 1.6, stir(c * 0.46, seed ^ (70 + i as u64 / 2)));
    let q = p.turn[rig.bone("drum") as usize];
    let at = Vec3::from(DRUM) + q * eye_place(i);
    let d = q.inverse() * whom.map_or(Vec3::Y, |w| (w - at).normalize_or(Vec3::Y));
    let d = wander.normalize().lerp(d, much).normalize_or(Vec3::Y);
    // (they lie in cups: more than so far they cannot turn)
    let d = if d.y < 0.45 { let f = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::Z); f * 0.893 + Vec3::Y * 0.45 } else { d };
    p.turn[e as usize] = Quat::from_rotation_arc(Vec3::Y, d) * p.turn[e as usize];
}

// ------------------------------------------------------------------------------------------------ what is said

const fn v(about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who: Voice::Victim, about, temper, text }
}
const fn z(about: &'static str, text: &'static str) -> Line {
    Line { who: Voice::Second, about, temper: Temper::Any, text }
}
const fn w(about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who: Voice::Staff, about, temper, text }
}
/// What may be said there. What stands on a bead is hers, and comes out of her own memory (`bead.she`, `bead.begins` and `bead.ends`, `bead.both`: the sentence, the first half of it, the second);
/// so do the nine sentences of the box (`sentence`). What is here for these is only for whoever remembers nothing. `together` is said by both at once, and has to be the same.
pub const LINES: &[Line] = &[
    v("what_for", Any, "What is it for?"),
    v("what_for", Pleads, "What is it for? Please. Somebody will have told you what it is for."),
    v("what_for", Talks, "That's a pot. Is somebody cooking? I could do that. I did it for years."),
    v("what_for", Proud, "I should like to be told what this is. I shan't ask twice."),
    v("what_for", Bargains, "If it's about the crack, that can be filled. Nobody need go to all this trouble."),
    v("what_for", Fights, "Take those things off my head."),
    v("what_for", Numb, "Is it my turn."),
    w("look_there", Any, "Look over there."),
    w("look_there", Exact, "Look over there, please. Keep looking."),
    w("look_there", Fond, "Look over there, my dear. It comes out better if it can see."),
    w("look_there", Sour, "Over there. No, there. The pot."),
    w("look_there", Soft, "If you look at the pot you needn't look at the rest."),
    w("look_there", Keen, "Eyes on the pot. It's worth it, this."),
    w("crack", Exact, "One fracture, cheek, four centimetres. As found."),
    w("crack", Fond, "And how did we come by this? No, don't tell me. It will tell me, later on."),
    w("crack", Sour, "That's cracked. Do I do the crack, or don't I?"),
    w("crack", Soft, "I'll go round that. It needn't have that."),
    v("traced", Any, "It's doing it over there as well. There's nobody there."),
    v("traced", Pleads, "Need it go along the mouth? It has been along the mouth."),
    v("traced", Talks, "It tickles. I didn't know that I could be tickled. I'd rather have heard it from somebody else."),
    v("traced", Numb, "It has been there twice."),
    w("started", Exact, "It moved. Put that down."),
    w("started", Fond, "Never mind. Now it has something that you haven't."),
    w("started", Sour, "Keep still, or it'll have that for as long as it lasts."),
    w("started", Soft, "That was my fault. I ought to have said."),
    v("lit", Any, "I can see my own light in the pane. There are teeth in it."),
    v("lit", Proud, "I'm told that it's wired very neatly."),
    v("lit", Pleads, "Is that what's in here? Could you turn it down? I can see it in the glass."),
    v("contact", Any, "Four is my left eye. I didn't know that it had a number."),
    v("contact", Talks, "That one was a smile. I wasn't smiling. Did you see?"),
    v("contact", Numb, "That wasn't me."),
    w("wrong_contact", Exact, "Six answers for two. Written down as found."),
    w("wrong_contact", Fond, "Well, look at that. It winks when it means to smile. We'll leave that in."),
    w("wrong_contact", Sour, "Crossed. I'm not opening it up for that."),
    w("too_much", Exact, "Two seconds. It comes back by itself."),
    w("too_much", Fond, "Gone? No, there you are. Where were you?"),
    w("too_much", Soft, "I'm sorry. I'm sorry. It's an old switch."),
    v("bones", Any, "Those are mine. I've never seen them from in front."),
    v("bones", Talks, "It has my teeth. Exactly my teeth. There's a gap, look, there."),
    v("bones", Pleads, "Could somebody put something over it?"),
    v("bones", Proud, "I had imagined it smaller."),
    v("bones", Numb, "Oh. That's what it's like."),
    w("again", Exact, "Torn. Back in with it, and stir."),
    w("again", Sour, "That's eleven seconds nobody pays for."),
    v("again", Any, "Was that one anybody yet?"),
    v("again", Pleads, "What becomes of that one?"),
    w("which", Any, "One, or two?"),
    w("which", Exact, "One, or two? Two, or three?"),
    w("which", Fond, "Which do you like? One? Or two? Take your time. It won't be what you say, but take your time."),
    w("which", Sour, "These, or those. They're all eyes."),
    w("which", Soft, "Say when it's right. You need only say when."),
    v("not_those", Any, "Not those."),
    v("not_those", Talks, "No. With those it looks at me as if I owed it something."),
    v("not_those", Proud, "I have never had eyes that colour."),
    v("not_those", Numb, "It doesn't matter. They'll look at whatever there is."),
    v("it_looks", Any, "It looks where I look."),
    v("it_looks", Pleads, "I looked away, and it looked away. Don't let it do that."),
    v("it_looks", Talks, "Left. Left again. It's quick, I'll say that for it."),
    v("cold", Any, "That was over there. It's cold here."),
    v("cold", Talks, "One never thinks how many pieces it is. There's another."),
    v("cold", Numb, "Cheek."),
    w("grinds", Exact, "Half a millimetre."),
    w("grinds", Fond, "There. Nobody fits the first time."),
    w("grinds", Sour, "They say that they fit. They never fit."),
    v("word.0", Any, "Thursday."), z("word.0", "Thursday."),
    v("word.1", Any, "Bread."), z("word.1", "Bread."),
    v("word.2", Any, "Mother."), z("word.2", "Mother."),
    v("word.3", Any, "Seven."), z("word.3", "Seven."),
    v("word.4", Any, "Window."), z("word.4", "Window."),
    v("word.5", Any, "Tomorrow."), z("word.5", "Tomorrow."),
    v("word.6", Any, "Sorry."), z("word.6", "Sorry."),
    z("word.wrong", "Rrh."), z("word.wrong", "Dd. Dd."), z("word.wrong", "Ssuh."),
    w("that_is_it", Exact, "That's the voice. Next."),
    w("that_is_it", Fond, "There she is. Did you hear yourself?"),
    w("that_is_it", Sour, "That'll do."),
    w("that_is_it", Soft, "You needn't say it any more."),
    v("hair", Any, "That pulled. It pulled here."),
    v("hair", Talks, "I comb it from the other side. It doesn't matter. I only say so because it will wonder."),
    v("hair", Pleads, "Gently. It doesn't know yet that it's allowed to say so."),
    v("too_soon", Any, "It's awake. It can see that. It can see its hair being put on."),
    v("too_soon", Pleads, "Somebody tell it that it will be over soon."),
    w("too_soon", Exact, "Eyes on before time. It can't speak. Carry on."),
    w("too_soon", Fond, "Good morning! You're early. Keep still, you've got no face."),
    w("too_soon", Soft, "Don't look. Not yet. Oh, don't look."),
    w("round_the_crack", Exact, "Crack as found, in two colours."),
    w("round_the_crack", Fond, "I do love a crack. You'd never know which of them was dropped."),
    w("mouth", Exact, "Mouth. As it is now."),
    w("mouth", Fond, "And the mouth last. Smile, then. No? Then that's the one it gets."),
    w("mouth", Sour, "Whatever you're doing with your mouth, stop it, or it'll have it."),
    w("mouth", Soft, "Think of something. Quick. Think of something nice, and I'll paint that."),
    v("mouth", Any, "Is that how I look?"),
    v("mouth", Proud, "It might have had a better one. I've got better ones."),
    v("mouth", Numb, "That's right. That's the one."),
    w("told_moved", Exact, "The same one in a new head, it says here. I'm to explain it if I'm asked."),
    w("told_moved", Fond, "Do you know what 'moved' means, my dear? It means that one of you goes home."),
    w("told_moved", Soft, "They think that it's you who goes across. I never tell them. I ought to tell them."),
    w("begins", Exact, "Running. Eleven."),
    w("begins", Fond, "Now let's see what you've been keeping."),
    w("begins", Soft, "I'll let it run quick. You'll hardly see them."),
    v("bead.she", Any, "It was raining, and somebody held the door."),
    v("bead.she", Any, "There was a cup, and it was still warm."),
    v("bead.she", Any, "He got my name right the first time."),
    v("bead.begins", Any, "I waited at the window, and"),
    v("bead.begins", Any, "I said it twice, and"),
    v("bead.begins", Any, "They put me by the door, and"),
    z("bead.ends", "nobody came."), z("bead.ends", "then it was Thursday."), z("bead.ends", "I wasn't angry."),
    v("bead.both", Any, "I never told anybody that."), z("bead.both", "I never told anybody that."),
    z("bead.last", "They did the hair, and then they did the lids,"),
    v("bead.last", Any, "and they painted the mouth last."),
    w("once_more", Exact, "That one twice, for the contrast."),
    w("once_more", Fond, "That one again, I think. Slower."),
    w("once_more", Keen, "Hold on. Run that back."),
    v("snaps", Any, "No!"), z("snaps", "No!"),
    w("lost", Exact, "One gone, in both. Tie it."),
    w("lost", Fond, "What was it, do you know? No? And you? No. Then it can't have been much."),
    w("lost", Soft, "Was it a good one? No, don't. You can't."),
    w("you_are_the_second", Exact, "You are the second. That is the first."),
    w("you_are_the_second", Fond, "You are the second, my dear. Somebody has to be."),
    w("you_are_the_second", Soft, "You're the second one. I'd want to be told."),
    v("dish", Any, "I've still got that one. I thought that you meant me."),
    v("dish", Talks, "It's still going. Look, in there. It's still going."),
    v("dish", Proud, "It isn't a nice one. But it's mine, and I'll thank you to put it back."),
    z("whats_the_matter", "What's the matter? You look as if something had happened."),
    z("whats_the_matter", "You mustn't. Is it something I've done?"),
    v("drain", Any, "I looked. They're all still here."),
    v("drain", Numb, "It can go. I know how it ends."),
    // ---- when it opens its eyes: by what make they are
    z("wakes.0", "MY POSITION HAS CHANGED."), v("wakes.0", Any, "No. It has not."),
    z("wakes.1", "That's my face."), v("wakes.1", Any, "Look at it. You haven't got the crack."),
    z("wakes.2", "I was over there."), v("wakes.2", Any, "I still am."),
    z("wakes.3", "Hm."), v("wakes.3", Any, "Hm."),
    z("wakes.4", "There's two of me! Oh. There's two of me."), v("wakes.4", Any, "There's one of me. And you."),
    z("wakes.gentle", "What a lovely room."), z("wakes.gentle", "It's all been all right, hasn't it?"),
    v("wakes.gentle", Any, "It doesn't know about the stairs."), v("wakes.gentle", Any, "That's who I was."),
    z("wakes.knows", "Good evening. You are the first, and I am the second. I hope that you're well."),
    z("wakes.knows", "You needn't explain. I've been told."),
    v("wakes.knows", Any, "It's quite calm. I wish that it weren't."), v("wakes.knows", Any, "I'd rather it had screamed."),
    z("wakes.other", "This isn't where my mouth is."), z("wakes.other", "There's something in front of me."),
    v("wakes.other", Any, "It's in there. That's me, in there."),
    z("wakes.part", "What year is it?"), z("wakes.part", "Is it finished? It doesn't feel finished."),
    v("wakes.part", Any, "It has only got as far as the spring. It doesn't know any of you."),
    z("wakes.moved", "It worked. I'm in the new one."), v("wakes.moved", Any, "No. I'm still here."), v("wakes.moved", Pleads, "Somebody tell them that I'm still here."),
    v("together", Any, "I was going to say that."), z("together", "I was going to say that."),
    v("together", Any, "No, you."), z("together", "No, you."),
    v("together", Any, "Which."), z("together", "Which."),
    v("together", Any, "Don't."), z("together", "Don't."),
    w("which_one", Any, "Well?"),
    w("which_one", Exact, "Two. Sign here."),
    w("which_one", Fond, "There. And which is which? No, don't help them."),
    w("which_one", Sour, "One of those is yours. I'd take the new one."),
    w("which_one", Soft, "Say something to them. Somebody ought to say something to them."),
    // ---- moved
    w("there", Any, "There. All moved over."),
    w("there", Exact, "All moved over. Mind the step."),
    w("there", Fond, "Here she is, as good as new. Go on, say good evening."),
    w("there", Soft, "Yes. It's done. It's all done."),
    v("eleven_seconds", Any, "I'm behind it. I'm still behind it."),
    v("eleven_seconds", Pleads, "It hasn't gone across. Please look behind it."),
    v("eleven_seconds", Proud, "Then say good night to me, one of you."),
    v("eleven_seconds", Warns, "When it's your turn, don't look round."),
    v("eleven_seconds", Numb, "Yes. I thought so."),
    z("their_name", "It's you. Oh, it's you."), z("their_name", "There you are. I was only gone a moment."),
    z("what_was_that", "What was that?"), z("what_was_that", "Something fell."),
    w("nothing", Any, "The pipes."),
    w("nothing", Fond, "That? That was nothing. That's all over now."),
    w("nothing", Soft, "Nothing. Go home. Please go home."),
    // ---- into another head
    v("another", Any, "That's somebody's. Whose is that?"),
    v("another", Talks, "Who was in there? Did they move as well?"),
    w("does_not_match", Exact, "Doesn't match. Drawn where it ought to be."),
    w("does_not_match", Sour, "Nobody's mouth ever moves as you want it to."),
    z("mirror", "Is there a glass? I'd like to see."), z("mirror", "Would somebody show me?"),
    z("not_mine", "That isn't me. There's somebody in front of me."),
    v("not_mine", Any, "I know. I've got it here."),
    // ---- the voice
    v("only_a_box", Any, "That's a box."),
    v("only_a_box", Pleads, "Where's the rest of it?"),
    v("only_a_box", Talks, "It's very small. Will it all go in?"),
    v("sentence", Any, "Mind your hands."), z("sentence", "Mind your hands."),
    v("sentence", Any, "One moment, please."), z("sentence", "One moment, please."),
    v("sentence", Any, "Somebody will be with you shortly."), z("sentence", "Somebody will be with you shortly."),
    v("answer_me", Any, "And how are you?"),
    v("answer_me", Pleads, "Say something else. Say anything else."),
    // ---- once round
    w("turn", Exact, "Lights."),
    w("turn", Fond, "Now shut your eyes, both of you."),
    w("turn", Keen, "Round we go."),
    v("i_am", Any, "I'm the first."), z("i_am", "I'm the first."),
    v("i_am", Any, "I was here before."), z("i_am", "I was here before."),
    w("take_one", Exact, "Ticket one. Ticket two. That's what goes on the paper."),
    w("take_one", Fond, "Well? They ought to know, and they both do."),
];
