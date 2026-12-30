//! The little doors. What has been made of somebody lies behind one of them until it is fetched: a wall of twenty-four, enamel, each with a number and a lamp; a counter before it; at one end a shop window with stands,
//! hooks and shelves, for whatever nobody has asked for. Over the top of the wall leans she who knows where everybody is, as one leans over a fence: ribs, a neck that comes down as far as one's face, and one long arm in a
//! white glove. In her ribs turns a wheel of cards, and on every card is half a ticket.
//!
//! She once kept a wall of heads, and knew every face on it. Now she hands them over the counter, one at a time, against the other half.
//!
//! What it does for whom, in order: `over`, one's half is laid to hers, and a door opens; `show`, the same without the ticket, and then the door shuts again; `wrong`, `late`, `lost`; and `back`, by which somebody is taken
//! out of a thing. `Job::kind`: what it is ([`cradle::WARES`]); `Job::place`: where it is ([`place`]); `Job::asked`: how it was asked, in the works, when it came to that; `Job::mind`: how whoever is in it feels about
//! whoever has come (`glad`); `Job::many`: [`with`].
//!
//! The tables of the house stop beside it, at the end where the licence hangs: on the left of the one house, on the right of the other. So all of it is the other way round in the black one ([`side`]).

use super::cradle::{self, beats, fine};
use super::customer_hands::{self as gloves, held, Glove, Held, Size, Stretch};
use super::porter_hands as hands;
use super::*;
use crate::body::Gait;
use crate::dice::{mix, stir};
use crate::kit::{Id, F, P3};
use crate::paint::{Rgba, Stuff, Weave};
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAKE: Make = Make {
    id: "pickup",
    name: "the little doors",
    sort: Sort::Station,
    room: [9.0, 4.6, 5.6],
    options: &[
        Choice { id: "over", name: "Hand it over", about: "One's half of the ticket is laid to the other. They fit; and a door opens that has that number.", takes: takes::NOTHING },
        Choice { id: "show", name: "Only look", about: "The door opens, and shuts again.", takes: takes::NOTHING },
        Choice { id: "wrong", name: "Not that half", about: "That is half of something else.", takes: takes::NOTHING },
        Choice { id: "late", name: "You are late", about: "It is not behind its door any more. It stands in the window until four.", takes: takes::NOTHING },
        Choice { id: "lost", name: "No half at all", about: "Then it is asked itself whether that is the one. Everybody in the hall hears what it says.", takes: takes::NOTHING },
        Choice { id: "back", name: "Take her out of it", about: "It is laid on a tray, and a door opens that has no number.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.1, 0.0, 5.0, 9.4],
};
/// What else there is to be known of a job: bits of `Job::many`.
pub mod with {
    /// it has only just come, and is taken off its table and put behind its door (`show`)
    pub const COMES: u32 = 1;
    /// and it is taken out from behind its door, or out of the window, and goes back to a table (`show`)
    pub const GOES: u32 = 2;
}

// ------------------------------------------------------------------------------------------------ where everything is

/// At which end the tables stop: 1 at the left hand of whoever stands before it, -1 at the right.
pub fn side(s: &Spec) -> f32 {
    if s.house == 1 { 1.0 } else { -1.0 }
}
/// The doors: so many across and so many down, from the middle of one to the next; the middle of all of them (across, for the side at +x), and of the uppermost row; and how far in front they are.
pub const COLS: usize = 6;
pub const ROWS: usize = 4;
const STEP: [f32; 2] = [0.66, 0.62];
const DOORS: P3 = [1.30, 2.86, 0.72];
/// One of them: how wide and how high; how far it opens; and how deep the box behind it is.
const DOOR: [f32; 2] = [0.55, 0.50];
const OPEN: f32 = -108.0;
const DEEP: f32 = 1.12;
/// The one that is a letter-box, and nobody has ever changed that.
const LETTERS: usize = 15;
/// The window: the middle of it, half as wide as it is; the stands in it, their size and how high; the shelves; the hooks.
const WINDOW: f32 = -2.62;
const HALF: f32 = 1.80;
const STAND: [f32; 2] = [0.54, 0.44];
const SHELF: P3 = [0.68, 0.41, 0.98];
const SHELVES: f32 = 1.16;
const HOOKS: P3 = [0.285, 3.24, -0.50];
/// The rail she runs on; where she is by herself, and how far she goes to either side.
const RAIL: P3 = [0.0, 3.76, 0.44];
const CAR: P3 = [1.30, 3.80, 0.58];
const RUNS: f32 = 3.72;
/// The counter: its middle, how long, high and deep. The board on which the halves are laid. The tray, and the door without a number behind it.
const COUNTER: P3 = [1.36, 0.0, -1.10];
const TOP: f32 = 1.03;
const BOARD: P3 = [1.08, TOP + 0.045, -1.16];
const TRAY: P3 = [3.88, 0.98, 0.18];
const BLANK: P3 = [3.88, 0.92, 0.70];
/// So wide and high it is, and so far from its middle its hinge; and how high her hand takes it.
const HATCH: [f32; 3] = [0.74, 1.76, 0.37];
const PUSH: f32 = 1.26;
/// Her shoulder, and the root of her neck, on the car; how long the arm is, over and under; and how large its glove.
const SHOULDER: P3 = [0.62, 0.46, -0.06];
const LONG: [f32; 2] = [1.92, 1.84];
const BIG: f32 = 1.62;
const NAPE: P3 = [0.0, 0.74, -0.20];
/// The wheel of cards in her ribs.
const INDEX: P3 = [0.0, 0.36, 0.14];
const CARDS: usize = 22;
/// The five tapes: where they come out.
const TAPES: P3 = [3.30, 3.40, -0.20];

/// The middle of a door, by its place: as one reads, from the left above to the right below.
pub fn door(s: &Spec, n: usize) -> Vec3 {
    let (r, c) = (n / COLS % ROWS, n % COLS);
    Vec3::new(side(s) * DOORS[0] + (2.5 - c as f32) * STEP[0], DOORS[1] - r as f32 * STEP[1], DOORS[2])
}
/// Whatever is kept there: 0 .. 23 behind the little doors, 24 .. 26 on the stands in the window, 27 .. 38 on the hooks, 39 .. 63 on the shelves. The place on which it stands, or from which it hangs (the hooks), looking to
/// -z. How it stands there, whatever it is, says [`lies`].
pub fn place(s: &Spec, n: u16) -> Affine3A {
    let (m, n) = (side(s), n as usize);
    let at = match n {
        0..=23 => door(s, n) + Vec3::new(0.0, -DOOR[1] * 0.5 + 0.025, 0.42),
        24..=26 => return Affine3A::from_rotation_translation(Quat::from_rotation_y([0.42, 0.0, -0.42][n - 24]), Vec3::new(m * WINDOW + (1.0 - (n - 24) as f32) * 1.17, STAND[1], [-0.30, -0.52, -0.30][n - 24])),
        27..=38 => Vec3::new(m * WINDOW + (5.5 - (n - 27) as f32) * HOOKS[0], HOOKS[1] - 0.06, HOOKS[2]),
        _ => { let k = (n - 39).min(24); Vec3::new(m * WINDOW + (2.0 - (k % 5) as f32) * SHELF[0], SHELVES + (4 - k / 5) as f32 * SHELF[1], SHELF[2]) }
    };
    Affine3A::from_translation(at)
}
/// How a thing of that kind is there in such a place: where its limb begins, and how that is turned.
/// Where a table hangs that has come by: the place on the floor of it, as it were, for it is on its rail, and that is higher than one can reach. Everything that lies on it is measured from there ([`gloves::on_cloth`]).
pub fn stop(s: &Spec) -> Vec3 {
    let y = cradle::GATE[1] - cradle::UNDER;
    if s.house == 1 { V(6.80, y, -0.50) } else { V(-5.80, y, -0.50) }
}
pub fn lies(s: &Spec, kind: u8, n: u16) -> Affine3A {
    let g = Glove { arm: 0, tool: 0, f: [[0; 2]; 5], big: BIG, side: 1.0 };
    let h = held(&g, kind);
    let up = Affine3A::from_quat(h.up);
    let at = place(s, n);
    match n {
        // (what is too high for a door lies on its back, its upper end to whoever opens it)
        0..=23 if h.low + h.high > DOOR[1] - 0.07 => at * Affine3A::from_translation(Vec3::new(0.0, 0.085, h.high - 0.36)) * Affine3A::from_rotation_x(-FRAC_PI_2) * up,
        // (on a hook it hangs by its upper end, whichever that is)
        27..=38 => at * Affine3A::from_translation(Vec3::NEG_Y * h.high) * up,
        _ => at * Affine3A::from_translation(Vec3::Y * h.low) * up,
    }
}

// ------------------------------------------------------------------------------------------------ what it looks like

const PAPER: Stuff = Stuff::new([0x5A5546, 0x7C7663, 0xA09983, 0xBFB8A2, 0xD6D0BC, 0xE9E4D3], Weave::Cast).run(0.0).polish(0.02).grain(0.5).edge(0.3);
const NEWS: Stuff = Stuff::new([0x4E4B42, 0x6E6A5E, 0x918C7E, 0xAEA998, 0xC4BFAE, 0xD8D4C5], Weave::Cast).run(0.0).polish(0.02).grain(0.8).edge(0.3);

struct Dress { bone: Stuff, brass: Stuff, iron: Stuff, case: Stuff, door: Stuff, ink: Rgba, black: bool }
fn dress(s: &Spec) -> Dress {
    if s.house == 1 { Dress { bone: S::BLACK_IRON.rust(0.06, 5.0), brass: S::STEEL.rust(0.03, 4.0), iron: S::BLACK_IRON.rust(0.06, 7.0), case: S::BLACK_IRON.rust(0.04, 6.0), door: S::PLATE_DARK.weave(Weave::Enamel).rust(0.06, 5.0).polish(0.5), ink: [178, 30, 20, 255], black: true } }
    else { Dress { bone: S::BONE.rust(0.08, 7.0), brass: S::BRASS.rust(0.05, 4.0), iron: S::BLACK_IRON.rust(0.10, 7.0).run(0.4), case: S::PLATE_DARK, door: S::ENAMEL.rust([0.05, 0.08, 0.06][s.variant as usize % 3], 4.0), ink: [34, 40, 38, 255], black: false } }
}
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Something written in the middle of a tile, and kept clean: numbers are there to be read.
fn wrote(t: &mut crate::paint::Tile, s: &str, size: i32, c: u32) {
    let w = s.chars().count() as i32 * 4 * size - size;
    t.stencil((t.w - w) / 2, (t.h - 5 * size) / 2, s, size, c, 0.0);
}
fn build(k: &mut Bench, s: &Spec) {
    let w = dress(s);
    let m = side(s);
    idle::build(k);
    k.stand([0.0, 0.0, 0.10], [8.90, 0.018, 4.30], S::PLATE_DARK.rust(0.08, 8.0));
    // ---- the wall the doors are in: a foot, uprights and boards, and what is behind it
    let x0 = m * DOORS[0];
    let (z, high) = (DOORS[2] + 0.03, DOORS[1] + STEP[1] * 0.5);
    let low = high - STEP[1] * ROWS as f32;
    k.stand([x0, 0.0, z + DEEP * 0.5], [4.10, low - 0.05, DEEP], w.case).band(F::Sides, 0.0, 0.10, S::HAZARD).vents(F::Front, [0.35, 0.22], [0.30, 0.035], [0.62, 0.07], [6, 3], [10, 9, 10, 255]);
    for i in 0..=COLS { k.cube([x0 + (3.0 - i as f32) * STEP[0], (low + high) * 0.5, z + DEEP * 0.5], [0.09, high - low, DEEP], w.case).band(F::Front, 0.0, 9.0, w.iron); }
    for i in 0..=ROWS { k.cube([x0, high - i as f32 * STEP[1], z + DEEP * 0.5], [4.05, 0.10, DEEP], w.case).band(F::Front, 0.0, 9.0, w.iron); }
    k.cube([x0, (low + high) * 0.5, z + DEEP + 0.03], [4.10, high - low + 0.10, 0.06], S::SOOTED);
    k.block([x0, 0.0, z + DEEP * 0.5], [4.10, high, DEEP]);
    // ---- the cornice over all of it, from end to end, and what it says; brackets, and the rail
    let top = high + 0.05;
    k.cube([0.0, top + 0.21, z + 0.14], [8.86, 0.42, 0.42], w.case).band(F::Sides, 0.36, 0.06, w.brass);
    k.cube([x0, top + 0.20, z - 0.080], [2.10, 0.42, 0.022], if w.black { S::BLACK_IRON.rust(0.0, 4.0) } else { S::ENAMEL_GREEN.rust(0.0, 4.0).run(0.0) }).draw(F::Front, |t, _| { for x in 0..t.w { for y in [0, t.h - 1] { if (x * 7 + y * 3) % 5 < 3 { t.put(x, y, [92, 46, 22, 255]); } } } }).draw(F::Front, |t, _| wrote(t, "PICK UP", 2, if w.black { 0xB41E14 } else { 0xE4D9B0 }));
    for (i, x) in [-4.10f32, -2.05, 0.0, 2.05, 4.10].into_iter().enumerate() {
        k.gut(&[(V(x, top + 0.30, z - 0.02), 0.040), (V(x, top + 0.40, z - 0.16), 0.032), (V(x, RAIL[1] - 0.02, RAIL[2]), 0.026)], 6, if i == 3 { S::COPPER_PIPE } else { w.bone });
    }
    k.tube([-4.36, RAIL[1], RAIL[2]], [4.36, RAIL[1], RAIL[2]], 0.030, 8, w.brass);
    for x in [-4.38f32, 4.38] { k.lathe([x, RAIL[1], RAIL[2]], [x.signum(), 0.0, 0.0], &[[0.034, -0.03], [0.052, 0.0], [0.052, 0.03], [0.020, 0.05]], 8, w.brass); }
    // ---- four bones that carry it, one of them no bone
    for (i, x) in [m * 4.36, m * 3.40, m * -0.80, m * -4.42].into_iter().enumerate() {
        let o = if i == 1 || i == 2 { 0.0 } else { x.signum() * 0.03 };
        k.gut(&[(V(x + o, 0.0, 0.52), 0.150), (V(x + o, 0.12, 0.52), 0.095), (V(x - o, 1.00, 0.56), 0.070), (V(x, 2.20, 0.60), 0.074), (V(x, 2.94, 0.56), 0.092), (V(x, top + 0.05, 0.60), 0.140)], 8, w.bone);
        k.lathe([x + o, 0.0, 0.52], [0.0, 1.0, 0.0], &[[0.21, 0.0], [0.21, 0.04], [0.14, 0.075]], 9, w.iron);
        if i == 2 { k.gut(&[(V(x, 1.35, 0.575), 0.088), (V(x, 1.85, 0.590), 0.090)], 8, S::COPPER_PIPE); for y in [1.40f32, 1.60, 1.80] { k.gut(&[(V(x, y - 0.018, 0.58), 0.096), (V(x, y + 0.018, 0.58), 0.096)], 8, S::HIDE); } }
    }
    doors(k, s, &w);
    window(k, s, &w, top);
    counter(k, s, &w);
    licence(k, s, &w);
    // ---- and she
    let car = k.bone("car", [m * CAR[0], CAR[1], CAR[2]]);
    k.on(car, |k| librarian(k, s, &w));
    // ---- one's own half, and hers: they were one once, and the number went right across. (After her glove, for they ride on that)
    for (n, right) in [("half.you", false), ("half.her", true)] { k.part(n, [m * BOARD[0], BOARD[1] + 0.012, BOARD[2]], |k| half(k, right, &w)); }
    k.socket("in", [if m > 0.0 { 6.8 } else { -5.8 }, dock::RAIL, -0.5], [-m, 0.0, 0.0]);
    k.socket("out.0", [if m > 0.0 { 6.8 } else { -5.8 }, dock::RAIL, -0.5], [m, 0.0, 0.0]);
    k.socket("out.1", [m * BLANK[0], 1.06, 1.6], [0.0, 0.0, 1.0]);
}

/// Twenty-four, every one with its number. Over each a little drum of four sides, on a pin: nothing there, being made, lies ready, has lain for ten days.
fn doors(k: &mut Bench, s: &Spec, w: &Dress) {
    let knob = k.cast(|k| { k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.013, -0.004], [0.012, 0.022], [0.026, 0.030], [0.029, 0.044], [0.016, 0.056]], 7, w.brass); k.cube([0.0, 0.0, 0.002], [0.060, 0.090, 0.008], w.brass); });
    let hinge = k.cast(|k| for y in [-0.16f32, 0.16] { k.tube([0.0, y - 0.035, 0.0], [0.0, y + 0.035, 0.0], 0.013, 5, S::STEEL); });
    let hood = k.cast(|k| { k.cube([0.0, 0.036, 0.004], [0.150, 0.010, 0.070], w.iron); for x in [-0.072f32, 0.072] { k.cube([x, 0.008, 0.010], [0.010, 0.064, 0.050], w.iron); } });
    for n in 0..COLS * ROWS {
        let c = door(s, n);
        k.put(&hood, Affine3A::from_translation(c + V(0.0, STEP[1] * 0.5 + 0.002, -0.030)));
        k.part(&format!("tell{n}"), (c + V(0.0, STEP[1] * 0.5, -0.040)).into(), |k| {
            // (its front, then what comes to the front when it is turned by a quarter, and by another)
            let r = 0.026;
            for (i, m) in [w.iron, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER }, S::LAMP_GREEN, S::LAMP_RED].into_iter().enumerate() {
                k.turned([0.0; 3], [-90.0 * i as f32, 0.0, 0.0], |k| { k.quad([V(0.064, r, -r), V(0.064, -r, -r), V(-0.064, -r, -r), V(-0.064, r, -r)], Some(Vec3::NEG_Z), m); });
            }
            for x in [-1.0f32, 1.0] { k.cube([x * 0.0645, 0.0, 0.0], [0.004, 0.050, 0.050], w.brass); }
        });
        k.part(&format!("door{n}"), (c + V(DOOR[0] * 0.5, 0.0, 0.0)).into(), |k| {
            let mid = [-DOOR[0] * 0.5, 0.0, 0.0];
            if n == LETTERS {
                // it was somebody's front door once, or part of it: there is a flap in it, and it is painted as people paint what they come home to
                k.cube(mid, [DOOR[0], DOOR[1], 0.030], if w.black { S::ENAMEL_RED.lit(0.7) } else { S::ENAMEL_GREEN.rust(0.10, 5.0) }).panel(F::Front, 0.06);
                k.cube([mid[0], 0.110, -0.0185], [0.300, 0.200, 0.009], if w.black { S::BLACK_IRON.rust(0.0, 4.0).lit(1.25) } else { S::ENAMEL.rust(0.0, 4.0).run(0.0) }).draw(F::Front, |t, _| wrote(t, &(n + 1).to_string(), 1, u32::from_be_bytes([0, w.ink[0], w.ink[1], w.ink[2]])));
                k.cube([mid[0], -0.10, -0.018], [0.300, 0.090, 0.012], w.brass);
                k.part("flap", [mid[0], -0.066, -0.026], |k| { k.cube([0.0, -0.032, 0.0], [0.250, 0.062, 0.008], w.brass); });
            } else {
                let ink = u32::from_be_bytes([0, w.ink[0], w.ink[1], w.ink[2]]);
                k.cube(mid, [DOOR[0], DOOR[1], 0.030], w.door).draw(F::Front, |t, _| t.frame(0, -0.8)).draw(F::Front, |t, _| t.frame(1, 0.5));
                // (a plate of enamel for the number: whoever has a ticket has to find it from the other side of the hall. What rust there is on it comes in from the screws)
                let wide = if n < 9 { 0.200 } else { 0.300 };
                k.cube([mid[0], 0.045, -0.0185], [wide, 0.230, 0.009], if w.black { S::BLACK_IRON.rust(0.0, 4.0).lit(1.25) } else { S::ENAMEL.rust(0.0, 4.0).run(0.0) }).draw(F::Front, |t, _| {
                    for (x, y) in [(0, 0), (t.w - 1, 0), (0, t.h - 1), (t.w - 1, t.h - 1)] { t.put(x, y, [104, 52, 24, 255]); }
                    wrote(t, &(n + 1).to_string(), 1, ink);
                });
                k.cube([mid[0], -0.170, -0.018], [0.130, 0.050, 0.008], w.brass);
                k.cube([mid[0], -0.170, -0.0235], [0.112, 0.034, 0.003], PAPER);
            }
            k.put(&knob, Affine3A::from_translation(V(-DOOR[0] + 0.055, -0.02, -0.018)));
            k.put(&hinge, Affine3A::from_translation(V(0.0, 0.0, -0.012)));
        });
    }
    // ---- what every box is lined with. There is one lining, and it is behind whichever door stands open
    let c = door(s, 0);
    k.part("lining", (c + V(0.0, -DOOR[1] * 0.5 + 0.006, 0.05)).into(), |k| {
        let (hw, d, h) = (DOOR[0] * 0.5 + 0.005, DEEP - 0.10, DOOR[1] + 0.008);
        let print = |t: &mut crate::paint::Tile, d: &mut crate::dice::Dice| {
            // (columns, a heading here and there, and a picture that is only grey)
            let ink: Rgba = [84, 80, 72, 255];
            for y in 1..t.h - 1 { if y % 2 == 0 { continue; } let head = d.chance(0.12); for x in 1..t.w - 1 { if x % 6 == 0 || !head && d.chance(0.25) { continue; } t.put(x, y, if head { [40, 38, 36, 255] } else { ink }); } }
        };
        k.cube([0.0, 0.004, d * 0.5], [hw * 2.0, 0.008, d], NEWS).draw(F::Top, |t, d| print(t, d));
        for x in [-1.0f32, 1.0] { k.cube([x * (hw - 0.003), h * 0.5, d * 0.5], [0.006, h, d], NEWS).draw(F::All, |t, d| print(t, d)); }
        k.cube([0.0, h * 0.5, d - 0.004], [hw * 2.0, h, 0.008], NEWS).draw(F::Front, |t, d| print(t, d));
        // (a corner of it hangs out over the edge)
        k.quad([V(0.16, 0.009, -0.06), V(0.15, -0.055, -0.075), V(-0.02, -0.045, -0.072), V(-0.05, 0.009, -0.06)], None, NEWS);
        k.lamp([0.0, h - 0.10, 0.10], if w.black { [0.55, 0.75, 1.0] } else { [1.0, 0.74, 0.42] }, 1.3);
    });
}

/// The window, for whatever nobody has asked for, or nobody has come for: a frame, a board over it, three stands that can be let down, twelve hooks, twenty-five places on shelves; a clock, a bell, a blind.
fn window(k: &mut Bench, s: &Spec, w: &Dress, top: f32) {
    let m = side(s);
    let x0 = m * WINDOW;
    let z = -1.30;
    // ---- the shelves, and what they stand against
    k.cube([x0, (top + 0.70) * 0.5, SHELF[2] + 0.30], [HALF * 2.0, top - 0.70, 0.05], if w.black { S::SOOTED } else { S::ENAMEL_GREEN.rust(0.12, 7.0).lit(0.7) });
    k.stand([x0, 0.0, SHELF[2] + 0.30], [HALF * 2.0, 0.72, 0.05], w.iron);
    for r in 0..5 { k.cube([x0, SHELVES + r as f32 * SHELF[1] - 0.014, SHELF[2] + 0.02], [HALF * 2.0 - 0.06, 0.026, 0.46], w.iron).band(F::Front, 0.0, 9.0, w.brass); }
    for i in 0..=5 { k.cube([x0 + (2.5 - i as f32) * SHELF[0], SHELVES + 0.83, SHELF[2] + 0.24], [0.030, 1.90, 0.05], w.iron); }
    // (a card at every place, and what it costs on it: nobody can read it from out here, and everybody tries)
    for i in 0..25 { let p = place(s, 39 + i).translation; k.cube([p.x - 0.18, p.y + 0.022, SHELF[2] - 0.215], [0.085, 0.050, 0.004], PAPER).draw(F::Front, |t, _| { for x in 0..t.w { t.put(x, t.h - 1, w.ink); } }); }
    k.block([x0, 0.0, SHELF[2]], [HALF * 2.0, 2.0, 0.60]);
    // ---- three drums to stand on, one behind the other two; each goes down into the floor with whoever is to get off it
    for i in 0..3 {
        let p = place(s, 24 + i).translation;
        k.lathe([p.x, 0.0, p.z], [0.0, 1.0, 0.0], &[[STAND[0] + 0.05, 0.0], [STAND[0] + 0.05, 0.022], [STAND[0] + 0.012, 0.030]], 16, w.brass);
        k.part(&format!("stand{i}"), [p.x, STAND[1], p.z], |k| {
            k.lathe([0.0, -STAND[1] - 0.03, 0.0], [0.0, 1.0, 0.0], &[[STAND[0], 0.0], [STAND[0], STAND[1] - 0.03], [STAND[0] + 0.02, STAND[1] - 0.025], [STAND[0] + 0.02, STAND[1] + 0.02], [STAND[0] - 0.02, STAND[1] + 0.03]], 16, w.iron).clad(F::Top, S::HIDE.lit(0.8));
            // (a plate with a number on it, and what it is made to say)
            k.cube([0.0, -0.13, -STAND[0] - 0.012], [0.34, 0.16, 0.012], w.door).draw(F::Front, |t, _| wrote(t, ["A", "B", "C"][i as usize], 1, 0x222826));
        });
    }
    // ---- a pole along the front with twelve hooks
    k.tube([x0 - HALF + 0.05, HOOKS[1], HOOKS[2]], [x0 + HALF - 0.05, HOOKS[1], HOOKS[2]], 0.020, 7, S::STEEL);
    for i in 0..12 { let p = place(s, 27 + i).translation; k.gut(&[(V(p.x, HOOKS[1] + 0.024, HOOKS[2]), 0.007), (V(p.x, HOOKS[1] - 0.03, HOOKS[2] + 0.020), 0.007), (V(p.x, HOOKS[1] - 0.075, HOOKS[2] + 0.006), 0.007), (V(p.x, HOOKS[1] - 0.060, HOOKS[2] - 0.030), 0.004)], 5, S::STEEL); }
    for x in [-HALF + 0.05, 0.0, HALF - 0.05] { k.gut(&[(V(x0 + x, HOOKS[1], HOOKS[2]), 0.018), (V(x0 + x, HOOKS[1] + 0.14, HOOKS[2] + 0.30), 0.022), (V(x0 + x, top - 0.02, 0.66), 0.030)], 6, w.bone); }
    // ---- the frame of it: four posts, a sill that one goes over, a board above
    for (i, x) in [-1.0f32, -0.34, 0.34, 1.0].into_iter().enumerate() { k.cube([x0 + x * (HALF + 0.03), 1.62, z], [if i % 3 == 0 { 0.090 } else { 0.045 }, 3.24, 0.070], w.iron).band(F::Front, 0.0, 9.0, if i % 3 == 0 { w.brass } else { w.iron }); }
    k.cube([x0, 0.014, z], [HALF * 2.0 + 0.10, 0.028, 0.14], w.iron).band(F::Sides, 0.0, 9.0, S::HAZARD).band(F::Top, 0.0, 9.0, S::HAZARD);
    k.cube([x0, 3.27, z + 0.02], [HALF * 2.0 + 0.15, 0.24, 0.14], w.iron);
    k.cube([x0, 3.27, z - 0.058], [2.46, 0.23, 0.014], if w.black { S::BLACK_IRON.rust(0.0, 4.0) } else { S::ENAMEL.rust(0.0, 4.0).run(0.0) }).draw(F::Front, |t, _| wrote(t, "UNTIL FOUR O'CLOCK", 1, if w.black { 0xB41E14 } else { 0x7A2018 }));
    // (and it hangs from the cornice by two straps)
    for x in [-HALF, HALF] { k.beam([x0 + x, 3.34, z + 0.05], [x0 + x, top + 0.18, 0.56], 0.05, 0.05, w.iron); }
    // ---- a clock on a bracket, that has only one thing to say; and its bell
    let c = V(x0, 3.66, z - 0.02);
    k.gut(&[(V(x0, 3.38, z + 0.03), 0.030), (V(x0, 3.42, z + 0.06), 0.026), (c + V(0.0, -0.20, 0.05), 0.032)], 6, w.bone);
    k.lathe((c + Vec3::Z * 0.06).into(), [0.0, 0.0, -1.0], &[[0.10, 0.0], [0.235, 0.012], [0.250, 0.030], [0.250, 0.075], [0.222, 0.088]], 18, w.brass);
    fine(k, [c + V(0.20, 0.20, -0.029), c + V(0.20, -0.20, -0.029), c + V(-0.20, -0.20, -0.029), c + V(-0.20, 0.20, -0.029)], Vec3::NEG_Z, 40, 40, PAPER, |t| {
        for y in 0..t.h { for x in 0..t.w { let (a, b) = (x as f32 - 19.5, y as f32 - 19.5); if a * a + b * b > 19.8 * 19.8 { t.put(x, y, [70, 56, 30, 255]); } } }
        for i in 0..12 { let a = i as f32 / 12.0 * TAU; for r in if i % 3 == 0 { 14..19 } else { 16..19 } { t.put((19.5 + a.sin() * r as f32).round() as i32, (19.5 - a.cos() * r as f32).round() as i32, if i == 4 { [170, 30, 20, 255] } else { w.ink }); } }
        // (round the four somebody has drawn a ring, in red)
        for i in 0..40 { let a = i as f32 / 40.0 * TAU; let f = 4.0f32 / 12.0 * TAU; t.put((19.5 + f.sin() * 14.5 + a.sin() * 4.2).round() as i32, (19.5 - f.cos() * 14.5 - a.cos() * 4.2).round() as i32, [170, 30, 20, 255]); }
    });
    k.part("hour", (c + V(0.0, 0.0, -0.036)).into(), |k| { k.cube([0.0, 0.045, 0.0], [0.020, 0.130, 0.004], S::BLACK_IRON); k.lathe([0.0, 0.0, 0.002], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.018, 0.006]], 7, w.brass); });
    k.part("minute", (c + V(0.0, 0.0, -0.044)).into(), |k| { k.cube([0.0, 0.070, 0.0], [0.012, 0.190, 0.004], S::BLACK_IRON); });
    k.lathe((c + V(0.0, 0.245, 0.02)).into(), [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.092, 0.012], [0.070, 0.050], [0.030, 0.072], [0.010, 0.076]], 12, w.brass);
    k.part("clapper", (c + V(0.105, 0.30, 0.02)).into(), |k| { k.gut(&[(V(0.0, -0.09, 0.0), 0.006), (V(0.0, 0.0, 0.0), 0.007)], 5, S::STEEL); k.lathe([0.0, -0.012, 0.0], [0.0, 1.0, 0.0], &[[0.010, 0.0], [0.016, 0.010], [0.010, 0.022]], 6, S::STEEL); });
    // ---- the blind, on its roller under the board
    k.part("roller", [x0, 3.10, z + 0.02], |k| { k.tube([-HALF + 0.02, 0.0, 0.0], [HALF - 0.02, 0.0, 0.0], 0.045, 9, NEWS.dyed(0x8A5030, 0.35)); });
    let blind = Stuff::new(if w.black { [0x101114, 0x18191D, 0x222328, 0x2E3036, 0x3C3E45, 0x4F525A] } else { [0x3A2412, 0x573619, 0x744A24, 0x8E5E31, 0xA87342, 0xC18C58] }, Weave::Cast).run(0.2).polish(0.02).grain(0.5);
    k.part("blind", [x0, 3.07, z + 0.055], |k| { k.cube([0.0, -1.46, 0.0], [HALF * 2.0 - 0.06, 2.92, 0.008], blind).draw(F::Front, |t, _| wrote(t, "GONE ROUND", 3, if w.black { 0xB41E14 } else { 0xE4D9B0 })); });
    k.part("hem", [x0, 3.07, z + 0.055], |k| { k.cube([0.0, -0.012, 0.0], [HALF * 2.0 - 0.04, 0.032, 0.026], w.brass); k.gut(&[(V(0.0, -0.02, 0.0), 0.006), (V(0.0, -0.14, 0.0), 0.005)], 4, S::HIDE); k.lathe([0.0, -0.13, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.022, 0.016], [0.018, 0.034], [0.006, 0.040]], 7, w.bone); });
    // ---- light on them, from above, as in every shop
    for (i, x) in [-0.62f32, 0.62].into_iter().enumerate() {
        k.part(&format!("glow{i}"), [x0 + x * HALF, 3.06, -0.98], |k| {
            k.gut(&[(V(0.0, 0.14, -0.28), 0.012), (V(0.0, 0.13, -0.10), 0.012), (V(0.0, 0.02, 0.0), 0.014)], 5, w.brass);
            k.lathe([0.0, 0.04, 0.0], [0.0, -0.8, 0.6], &[[0.020, 0.0], [0.050, 0.03], [0.085, 0.09]], 9, if w.black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
            k.lathe([0.0, 0.0, 0.03], [0.0, -0.8, 0.6], &[[0.030, 0.0], [0.040, 0.02], [0.016, 0.045]], 7, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER });
            k.lamp([0.0, -0.16, 0.16], if w.black { [0.66, 0.84, 1.0] } else { [1.0, 0.80, 0.52] }, 4.2);
        });
    }
}

/// The counter: a board of glass with a light under it, on which the halves are laid, seven pins that feel along the tear, a bell, five places for five coins.
fn counter(k: &mut Bench, s: &Spec, w: &Dress) {
    let m = side(s);
    let c = V(m * COUNTER[0], 0.0, COUNTER[2]);
    k.stand([c.x, 0.06, c.z + 0.03], [2.94, TOP - 0.11, 0.50], if w.black { S::PLATE_DARK } else { S::ENAMEL_GREEN.rust(0.12, 6.0) }).panel(F::Front, 0.07).vents(F::Back, [0.3, 0.3], [0.2, 0.04], [0.5, 0.1], [5, 3], [10, 9, 10, 255]);
    k.stand([c.x, 0.0, c.z + 0.05], [2.86, 0.07, 0.42], w.iron);
    k.cube([c.x, TOP - 0.025, c.z], [3.06, 0.050, 0.62], S::STEEL.rust(0.05, 6.0)).band(F::Sides, 0.0, 9.0, w.brass);
    // (worn hollow where people have waited)
    k.cube([c.x + m * 0.55, TOP + 0.001, c.z - 0.16], [0.62, 0.004, 0.22], S::STEEL.lit(1.25).polish(0.95));
    k.tube([c.x - 1.42, 0.16, c.z - 0.30], [c.x + 1.42, 0.16, c.z - 0.30], 0.022, 7, w.brass);
    for x in [-1.3f32, 0.0, 1.3] { k.beam([c.x + x, 0.16, c.z - 0.30], [c.x + x, 0.13, c.z - 0.20], 0.03, 0.03, w.iron); }
    k.block([c.x, 0.0, c.z], [3.06, TOP, 0.62]);
    // ---- the board
    let b = V(m * BOARD[0], BOARD[1], BOARD[2]);
    k.cube((b - Vec3::Y * 0.020).into(), [0.50, 0.050, 0.30], w.brass).inlay(F::Top, 0.045, S::OIL);
    k.part("light", (b + Vec3::Y * 0.0085).into(), |k| { k.cube([0.0; 3], [0.41, 0.004, 0.21], if w.black { S::LAMP_COLD.lit(0.8) } else { S::LAMP_AMBER.dyed(0xFFF0D0, 0.8) }); k.lamp([0.0, 0.10, -0.04], if w.black { [0.70, 0.86, 1.0] } else { [1.0, 0.86, 0.62] }, 1.6); });
    k.cube((b + Vec3::Y * 0.0065).into(), [0.42, 0.003, 0.22], PAPER.lit(0.8));
    for i in 0..PINS { k.part(&format!("feel{i}"), pin(m, i).into(), |k| { k.tube([0.0, -0.020, 0.0], [0.0, 0.004, 0.0], 0.0045, 5, S::STEEL); }); }
    // ---- a bell for whoever is in a hurry
    let q = V(c.x + m * 1.28, TOP, c.z - 0.12);
    k.lathe(q.into(), [0.0, 1.0, 0.0], &[[0.058, 0.0], [0.060, 0.012], [0.050, 0.016]], 10, w.iron);
    k.lathe((q + Vec3::Y * 0.018).into(), [0.0, 1.0, 0.0], &[[0.052, 0.0], [0.052, 0.006], [0.040, 0.030], [0.018, 0.043], [0.006, 0.046]], 12, w.brass);
    k.part("ding", (q + Vec3::Y * 0.062).into(), |k| { k.tube([0.0, -0.012, 0.0], [0.0, 0.010, 0.0], 0.005, 5, S::STEEL); k.lathe([0.0, 0.008, 0.0], [0.0, 1.0, 0.0], &[[0.009, 0.0], [0.011, 0.004], [0.005, 0.010]], 6, w.brass); });
    // ---- a slate with five hollows in it: for whoever has no half at all
    let q = V(c.x - m * 1.02, TOP + 0.008, c.z - 0.10);
    k.cube(q.into(), [0.42, 0.016, 0.11], S::OIL.lit(1.6)).band(F::Sides, 0.0, 9.0, w.brass);
    for i in 0..5 { k.lathe((q + V(0.15 - 0.075 * i as f32, 0.008, 0.0)).into(), [0.0, 1.0, 0.0], &[[0.027, 0.0], [0.027, 0.0015]], 9, S::PLATE_DARK); k.part(&format!("coin{i}"), (q + V(0.15 - 0.075 * i as f32, 0.013, 0.0)).into(), |k| { k.lathe([0.0, -0.003, 0.0], [0.0, 1.0, 0.0], &[[0.022, 0.0], [0.023, 0.002], [0.023, 0.005], [0.020, 0.007]], 10, S::BRASS.lit(1.1)); }); }
}
const PINS: usize = 7;
/// The line of the tear, from the back of the board to the front: how far to either side it goes, a share of the way along.
fn tear(u: f32) -> f32 {
    const Z: [f32; 9] = [0.004, 0.013, -0.006, 0.010, -0.013, 0.003, -0.009, 0.012, -0.002];
    let x = u.clamp(0.0, 0.999) * 8.0;
    let i = x as usize;
    Z[i] + (Z[i + 1] - Z[i]) * (x - i as f32)
}
/// Where the pins are that feel along it.
fn pin(m: f32, i: usize) -> Vec3 {
    let u = (i as f32 + 0.5) / PINS as f32;
    V(m * BOARD[0] + tear(u), BOARD[1] + 0.012, BOARD[2] + 0.055 - 0.110 * u)
}
/// Half a ticket, lying, its torn edge at nought: number, a stamp right across, and small print that goes on on the other. (`right`: the half that is on the right of whoever reads it.)
fn half(k: &mut Bench, right: bool, w: &Dress) {
    let (wide, deep) = (0.150f32, 0.055f32);
    let d = if right { -1.0 } else { 1.0 };
    // (one reads it from the front: left is at +x; what is torn off is a little more than it is wide)
    let (a, b) = if right { (0.014, -wide) } else { (wide, -0.014) };
    let c = [V(a, 0.0, deep), V(a, 0.0, -deep), V(b, 0.0, -deep), V(b, 0.0, deep)];
    fine(k, c, Vec3::Y, 82, 55, PAPER, |t| {
        let paper: [Rgba; 2] = if w.black { [[196, 192, 184, 255], [184, 180, 172, 255]] } else { [[222, 190, 170, 255], [210, 176, 156, 255]] };
        let (ink, red): (Rgba, Rgba) = ([36, 32, 34, 255], [160, 34, 26, 255]);
        let (w0, h0) = (t.w, t.h);
        let of = |x: i32| a + (b - a) * (x as f32 + 0.5) / w0 as f32;
        for y in 0..h0 { for x in 0..w0 {
            let edge = tear((y as f32 + 0.5) / h0 as f32);
            let there = (of(x) - edge) * d > 0.0;
            let near = ((of(x) - edge) * d) < 0.0026;
            t.put(x, y, if !there { crate::paint::HOLE } else if near { [238, 226, 210, 255] } else { paper[((x * 5 + y * 11) % 13 == 0) as usize] });
        } }
        // (what is on both: drawn on each as if it were whole)
        let at = |x: f32| ((x - a) / (b - a) * w0 as f32 - 0.5).round() as i32;
        let mut dot = |x: i32, y: i32, c: Rgba| if t.get(x, y)[3] > 0 { t.put(x, y, c) };
        for i in 0..150 { let q = i as f32 / 150.0 * TAU; for r in [0.030f32, 0.0285] { dot(at(q.cos() * r), h0 / 2 + (q.sin() * r / 0.110 * h0 as f32) as i32, red); } }
        for (gy, row) in ["01110", "10001", "00001", "00110", "00001", "10001", "01110"].iter().enumerate() { for (gx, ch) in row.bytes().enumerate() { if ch == b'1' { for p in 0..9 { dot(at(0.0135 - 0.0054 * gx as f32) + p % 3, h0 / 2 - 10 + gy as i32 * 3 + p / 3, ink); } } } }
        for (r, y) in [6, 9, 44, 47, 50].into_iter().enumerate() { for i in 0..70 { if i % 6 != 5 && (i + r * 7) % 17 > 1 { dot(at(d * (0.012 + 0.0019 * i as f32)), y, [ink[0] + 60, ink[1] + 56, ink[2] + 52, 255]); } } }
        for x in 0..w0 { dot(x, 1, ink); dot(x, h0 - 2, ink); }
        let far = if right { w0 - 2 } else { 1 };
        for y in 1..h0 - 1 { dot(far, y, ink); }
    });
}

/// At the end where the tables stop: the licence, in enamel; three wheels that say how many of them there are about; the door that has no number, and a tray on two rails before it. And the tapes of whoever is next door.
fn licence(k: &mut Bench, s: &Spec, w: &Dress) {
    let m = side(s);
    let x = m * BLANK[0];
    k.cube([x, 2.555, 0.86], [0.90, 1.43, 0.10], w.case).panel(F::Front, 0.05);
    for q in [-0.415f32, 0.415] { k.cube([x + q, 0.92, 0.86], [0.07, 1.84, 0.10], w.case); }
    k.block([x, 0.0, 0.86], [0.90, 3.10, 0.12]);
    // ---- what is allowed
    let c = V(x, 2.58, 0.792);
    k.cube([c.x, c.y, c.z + 0.010], [0.84, 0.70, 0.014], w.brass);
    fine(k, [c + V(0.40, 0.33, -0.002), c + V(0.40, -0.33, -0.002), c + V(-0.40, -0.33, -0.002), c + V(-0.40, 0.33, -0.002)], Vec3::NEG_Z, 80, 66, if w.black { S::BLACK_IRON.rust(0.0, 3.0) } else { S::ENAMEL.rust(0.02, 3.0) }, |t| {
        let (ground, ink, red): (Rgba, Rgba, Rgba) = if w.black { ([22, 22, 26, 255], [196, 196, 192, 255], [186, 30, 20, 255]) } else { ([222, 214, 188, 255], [36, 44, 52, 255], [140, 34, 26, 255]) };
        for y in 0..t.h { for x in 0..t.w { let e = x < 2 || y < 2 || x > t.w - 3 || y > t.h - 3; t.put(x, y, if e { ink } else { ground }); } }
        for (row, (text, c)) in [("LICENSED", ink), ("FOR 120", red), ("SPEAKING", ink), ("ARTICLES", ink)].into_iter().enumerate() { let wide = text.len() as i32 * 8 - 2; t.write((t.w - wide) / 2, 6 + row as i32 * 14, text, 2, c); }
        for x in 20..60 { if x % 5 != 4 { t.put(x, 61, ink); } }
    });
    // ---- how many there are
    k.cube([x, 1.98, 0.76], [0.42, 0.26, 0.11], w.iron).band(F::Sides, 0.0, 0.02, w.brass);
    for i in 0..3 {
        k.part(&format!("wheel{i}"), [x + 0.105 * (1.0 - i as f32), 1.98, 0.735], |k| {
            for d in 0..10 { k.turned([0.0; 3], [-36.0 * d as f32, 0.0, 0.0], |k| {
                let (r, h) = (0.0855f32, 0.0278f32);
                fine(k, [V(0.045, h, -r), V(0.045, -h, -r), V(-0.045, -h, -r), V(-0.045, h, -r)], Vec3::NEG_Z, 14, 9, PAPER, |t| { for y in 0..t.h { for x in 0..t.w { t.put(x, y, if x == 0 || x == t.w - 1 { [60, 54, 44, 255] } else { [232, 226, 208, 255] }); } } t.write(5, 2, &d.to_string(), 1, [28, 26, 26, 255]); });
            }); }
            for q in [-1.0f32, 1.0] { k.tube([q * 0.044, 0.0, 0.0], [q * 0.048, 0.0, 0.0], 0.088, 10, w.brass); }
        });
    }
    // ---- the door nobody asks about, a little higher than whoever goes through it; it opens inwards, and there it is dark
    for q in [-0.395f32, 0.395] { k.cube([x + q, 0.93, 0.80], [0.05, 1.86, 0.05], w.iron); }
    k.cube([x, 1.835, 0.80], [0.84, 0.05, 0.05], w.iron);
    for q in [-0.445f32, 0.445] { k.cube([x + q, 0.92, 1.25], [0.02, 1.88, 0.70], S::OIL); }
    k.cube([x, 0.92, 1.61], [0.90, 1.88, 0.02], S::OIL.lit(0.6));
    k.cube([x, 1.87, 1.25], [0.90, 0.02, 0.70], S::OIL);
    k.part("blank", [x + HATCH[2], BLANK[1], 0.775], |k| {
        k.cube([-HATCH[0] * 0.5, 0.0, 0.0], [HATCH[0], HATCH[1], 0.050], S::PLATE_RUST).panel(F::Front, 0.05);
        for y in [-0.62f32, 0.24, 0.66] { k.beam([-0.05, y, -0.030], [-0.69, y, -0.030], 0.030, 0.014, w.iron); }
        k.tube([-0.62, 0.08, -0.06], [-0.62, 0.24, -0.06], 0.014, 6, w.brass);
        for y in [0.08f32, 0.24] { k.tube([-0.62, y, -0.02], [-0.62, y, -0.06], 0.011, 5, w.brass); }
    });
    // (before it a tray, on a frame with wheels of its own: for what is too large for it that goes aside)
    let rails = k.bone("rails", [x, 0.0, 0.0]);
    k.on(rails, |k| {
        for q in [-0.20f32, 0.20] { k.beam([q, TRAY[1] - 0.045, 0.70], [q, TRAY[1] - 0.045, -0.16], 0.026, 0.026, S::STEEL); }
        for q in [-0.20f32, 0.20] { k.gut(&[(V(q, TRAY[1] - 0.05, -0.14), 0.022), (V(q, 0.55, -0.06), 0.017), (V(q * 1.3, 0.03, -0.10), 0.032)], 6, w.bone); }
        for q in [-0.26f32, 0.26] { k.lathe([q - 0.012, 0.028, -0.10], [1.0, 0.0, 0.0], &[[0.012, 0.0], [0.028, 0.002], [0.028, 0.022], [0.012, 0.024]], 9, S::RUBBER); }
        k.beam([-0.20, TRAY[1] - 0.045, 0.69], [0.20, TRAY[1] - 0.045, 0.69], 0.026, 0.026, S::STEEL);
        k.part("tray", [0.0, TRAY[1], TRAY[2]], |k| {
            k.cube([0.0, 0.0, 0.0], [0.54, 0.016, 0.44], S::ENAMEL.rust(0.03, 3.0));
            for (a, b, c, d) in [(0.0f32, 0.218f32, 0.54f32, 0.016f32), (0.0, -0.218, 0.54, 0.016), (0.268, 0.0, 0.016, 0.44), (-0.268, 0.0, 0.016, 0.44)] { k.cube([a, 0.016, b], [c, 0.034, d], S::ENAMEL.rust(0.10, 3.0)); }
            for x in [-0.20f32, 0.20] { for z in [-0.16f32, 0.16] { k.tube([x - 0.012, -0.018, z], [x + 0.012, -0.018, z], 0.014, 6, S::STEEL); } }
        });
    });
    // ---- what comes in from next door: five tapes over a roller, brass at their ends
    k.tube([m * (TAPES[0] - 0.10), TAPES[1], TAPES[2]], [m * (TAPES[0] + 0.62), TAPES[1], TAPES[2]], 0.030, 7, w.brass);
    k.gut(&[(V(m * (TAPES[0] + 0.62), TAPES[1], TAPES[2]), 0.030), (V(m * (TAPES[0] + 0.72), TAPES[1] + 0.06, 0.20), 0.030), (V(m * (TAPES[0] + 0.72), TAPES[1] + 0.10, 0.60), 0.045)], 6, w.bone);
    for i in 0..5 {
        let x = m * (TAPES[0] + 0.13 * i as f32);
        let (tape, end) = (Stuff::new([0x6E5A1E, 0x8E7628, 0xB09434, 0xCFB148, 0xE6CC6A, 0xF6E49A], Weave::Rings(2)).run(0.0).polish(0.1).grain(0.2).edge(0.1), hang(i));
        let q = k.part(&format!("tape{i}.end"), [x, TAPES[1] - end, TAPES[2] - 0.03], |k| { k.cube([0.0, -0.018, 0.0], [0.024, 0.040, 0.006], w.brass); });
        k.strand(&format!("tape{i}"), (0, [x, TAPES[1], TAPES[2] - 0.03], [0.0, -1.0, 0.0]), (q, [0.0; 3], [0.0, 1.0, 0.0]), end + 0.02, 4, 0.0085, 4, false, [0.2, 0.4, 0.004], tape);
    }
}
/// How far a tape hangs down by itself.
fn hang(i: usize) -> f32 {
    [1.52, 1.31, 1.74, 1.22, 1.43][i]
}

/// Whoever leans over the wall, on her car: the back of somebody, bent; four pairs of ribs, and among them a wheel of cards; a neck; one shoulder with an arm on it, and from the other hangs a lamp.
fn librarian(k: &mut Bench, s: &Spec, w: &Dress) {
    let m = side(s);
    k.cube([0.0, 0.02, 0.02], [0.92, 0.10, 0.17], w.iron).band(F::Sides, 0.0, 0.03, w.brass);
    k.beam([0.0, 0.02, 0.08], [0.0, 0.02, 0.66], 0.10, 0.08, w.iron);
    for x in [-0.36f32, 0.36] {
        k.part(if x < 0.0 { "truck0" } else { "truck1" }, [x, 0.054, RAIL[2] - CAR[2]], |k| { k.lathe([0.0, 0.0, -0.034], [0.0, 0.0, 1.0], &[[0.030, -0.01], [0.074, 0.0], [0.060, 0.016], [0.060, 0.052], [0.074, 0.068], [0.030, 0.078]], 12, S::STEEL); for i in 0..3 { let a = i as f32 / 3.0 * TAU; k.bolt([a.cos() * 0.040, a.sin() * 0.040, -0.040], [0.0, 0.0, -1.0], 0.009, w.iron); } });
        k.cube([x, 0.06, -0.085], [0.050, 0.14, 0.030], w.iron);
    }
    // ---- the back
    k.spine(&[[0.0, 0.02, 0.64], [0.0, 0.34, 0.70], [0.0, 0.68, 0.58], [0.0, 0.90, 0.30], [0.0, 0.90, 0.02], [0.0, NAPE[1] + 0.06, NAPE[2] + 0.04]], [0.0, 0.6, 1.0], 0.200, 0.165, w.bone);
    k.ribs([0.0, 0.16, 0.64], [0.0, 0.74, 0.46], [0.0, 0.1, 1.0], 4, 1.10, 0.78, 0.036, w.bone);
    // (one of them has been taken out, and a rod is there instead)
    k.gut(&[(V(-m * 0.10, 0.50, 0.58), 0.020), (V(-m * 0.55, 0.47, 0.34), 0.014), (V(-m * 0.44, 0.40, 0.00), 0.012)], 6, S::COPPER_PIPE);
    // ---- the collar bones, and what ties them to the back of the neck
    k.both(|k| {
        k.gut(&[(V(0.03, 0.73, -0.07), 0.050), (V(0.22, 0.78, -0.10), 0.036), (V(0.46, 0.68, -0.06), 0.038), (V(0.62, 0.56, -0.05), 0.066)], 7, w.bone);
        k.tendons([0.10, 0.88, 0.16], [0.30, 0.74, -0.08], [0.58, 0.60, -0.02], 3, 0.014, S::SINEW);
        k.gut(&[(V(0.60, 0.54, -0.03), 0.040), (V(0.54, 0.62, 0.30), 0.052), (V(0.36, 0.62, 0.50), 0.034), (V(0.14, 0.66, 0.58), 0.020)], 6, w.bone);
    });
    k.loft(&[([0.0, 0.74, -0.09], [0.15, 0.05], 2.4), ([0.0, 0.60, -0.15], [0.11, 0.045], 2.4), ([0.0, 0.30, -0.17], [0.13, 0.045], 2.4), ([0.0, 0.10, -0.10], [0.06, 0.035], 2.0)], [0.0, -1.0, -0.1], 8, w.bone);
    // ---- where somebody else has a heart: a wheel of cards, on a brass shaft from rib to rib
    k.tube([-0.40, INDEX[1], INDEX[2]], [0.40, INDEX[1], INDEX[2]], 0.012, 6, w.brass);
    k.part("index", INDEX, |k| {
        for x in [-0.115f32, 0.115] { k.tube([x - 0.006, 0.0, 0.0], [x + 0.006, 0.0, 0.0], 0.075, 10, w.brass); }
        let card = k.cast(|k| { k.cube([0.0, 0.0, -0.145], [0.200, 0.005, 0.130], PAPER); k.cube([0.06, 0.0, -0.216], [0.05, 0.006, 0.014], S::ENAMEL_RED); });
        for i in 0..CARDS { k.put(&card, Affine3A::from_rotation_x(i as f32 / CARDS as f32 * TAU)); }
    });
    // ---- the shoulder that has something to do
    k.lathe([m * SHOULDER[0], SHOULDER[1] + 0.13, SHOULDER[2]], [0.0, -1.0, 0.0], &[[0.045, 0.0], [0.098, 0.03], [0.098, 0.10], [0.070, 0.13]], 10, w.iron);
    let (bone, brass, iron) = (w.bone, w.brass, w.iron);
    let a = gloves::arm(k, "arm", [m * SHOULDER[0], SHOULDER[1], SHOULDER[2]], [180.0, 0.0, 0.0], LONG, BIG, m < 0.0, None, w.black, &|k, what, l| match what {
        Stretch::Over => {
            k.lathe([0.0, -0.055, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.062, 0.028], [0.066, 0.055], [0.060, 0.085], [0.034, 0.11]], 9, iron);
            k.gut(&[(V(0.0, 0.03, 0.0), 0.062), (V(0.0, 0.16, 0.004), 0.046), (V(0.006, l * 0.45, 0.022), 0.034), (V(0.0, l * 0.85, 0.006), 0.040), (V(0.0, l - 0.03, 0.0), 0.058)], 8, bone);
            for (x, z, r) in [(0.050f32, 0.030f32, 0.016f32), (-0.052, 0.022, 0.018), (0.004, -0.050, 0.014)] { k.gut(&[(V(x * 0.8, 0.06, z * 0.8), 0.006), (V(x * 1.4, l * 0.34, z * 1.4), r), (V(x, l - 0.12, z), 0.006)], 5, S::SINEW); }
            // (it was too short once, and has been let out)
            for y in [l * 0.60, l * 0.66] { k.lathe([0.004, y, 0.014], [0.0, 1.0, 0.0], &[[0.036, 0.0], [0.050, 0.008], [0.050, 0.030], [0.036, 0.040]], 9, brass); }
            k.tube([-0.070, l, 0.0], [0.070, l, 0.0], 0.034, 9, S::STEEL);
        }
        Stretch::Under => {
            for x in [-0.026f32, 0.026] { k.gut(&[(V(x * 0.8, 0.02, 0.0), 0.034), (V(x * 1.5, l * 0.26, 0.006), 0.021), (V(x * 1.4, l * 0.70, 0.0), 0.019), (V(x * 0.8, l - 0.05, 0.0), 0.028)], 7, bone); }
            for (x, z) in [(0.040f32, 0.026f32), (-0.038, 0.030), (0.0, -0.040)] { k.gut(&[(V(x, 0.07, z), 0.006), (V(x * 1.7, l * 0.30, z * 1.7), 0.018), (V(x * 0.7, l - 0.10, z * 0.7), 0.005)], 5, S::SINEW); }
            // a sleeve guard, as clerks have
            k.lathe([0.0, l - 0.44, 0.0], [0.0, 1.0, 0.0], &[[0.050, 0.0], [0.060, 0.012], [0.052, 0.30], [0.046, 0.31]], 10, S::RUBBER.lit(1.2));
            for y in [l - 0.43, l - 0.15] { k.lathe([0.0, y, 0.0], [0.0, 1.0, 0.0], &[[0.054, 0.0], [0.064, 0.005], [0.062, 0.018], [0.050, 0.022]], 10, brass); }
        }
        Stretch::Wrist => { k.lathe([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], &[[0.030, 0.0], [0.050, 0.018], [0.050, 0.066], [0.034, 0.085]], 9, brass); }
    });
    k.arms[a].bend = -1.0;
    // ---- and the one that has not: a cap of iron, and a lamp that hangs from it, over whoever stands there
    k.lathe([-m * SHOULDER[0], SHOULDER[1] + 0.13, SHOULDER[2]], [0.0, -1.0, 0.0], &[[0.045, 0.0], [0.100, 0.03], [0.092, 0.11], [0.030, 0.14]], 10, w.iron);
    k.part("lamp", [-m * SHOULDER[0], SHOULDER[1] - 0.01, SHOULDER[2]], |k| {
        k.tube([0.0; 3], [0.0, -0.70, 0.0], 0.008, 5, w.brass);
        k.lathe([0.0, -0.68, 0.0], [0.0, -1.0, 0.0], &[[0.026, 0.0], [0.055, 0.035], [0.150, 0.105], [0.158, 0.135]], 13, if w.black { S::BLACK_IRON } else { S::ENAMEL_GREEN });
        k.lathe([0.0, -0.755, 0.0], [0.0, -1.0, 0.0], &[[0.040, 0.0], [0.052, 0.030], [0.036, 0.064], [0.0, 0.076]], 8, if w.black { S::LAMP_COLD } else { S::LAMP_AMBER });
        k.lamp([0.0, -0.92, -0.06], if w.black { [0.64, 0.84, 1.0] } else { [1.0, 0.76, 0.44] }, 5.0);
    });
    // ---- the neck: as many bones as a swan has, and at the end of them whoever it is
    let n = k.arm("neck", NAPE, [-78.0, 0.0, 0.0], crate::arm::Size { upper: 1.24, fore: 1.24, heft: 0.150 }, crate::arm::Make::Spine, crate::arm::Tool::Bare(0.10));
    k.shortest.push(n);
    let tool = k.arms[n].tool;
    k.on(tool, |k| {
        // (its tool points up: so what stands on it is upside down for it)
        let q = k.bone_r("collar", [0.0, -0.16, 0.0], [0.0, 0.0, 180.0]);
        k.on(q, |k| { k.gut(&[(V(0.0, -0.21, 0.0), 0.046), (V(0.0, -0.14, 0.0), 0.050)], 7, bone); throat::throat_in(k, 0, [0.0; 3], true, s.house); });
    });
}

// ------------------------------------------------------------------------------------------------ how she holds herself

/// How a neck that comes from anywhere has to point so that the head on it is upright there, bows as much as it has to (`bows`, 0 .. 1) and looks at that; and how far round it is turned. (`Rig::shortest`)
pub fn looks(at: Vec3, to: Vec3, bows: f32) -> (Vec3, f32) {
    let f = (to - at - Vec3::Y * 0.24).normalize_or(Vec3::NEG_Z);
    let flat = f.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let nod = (-f.y).clamp(-0.35, 0.90).asin() * bows;
    let up = Vec3::Y * nod.cos() + flat * nod.sin();
    let face = -crate::rig::shortest(Vec3::ZERO, up, 0.0).transform_vector3(Vec3::Z);
    let want = (f - up * f.dot(up)).normalize_or(face);
    (up, face.cross(want).dot(up).atan2(face.dot(want)).to_degrees())
}
/// The end of her neck by itself, from the car; and what she looks at then.
const HEAD: P3 = [0.0, -0.04, -1.02];
const GAZE: P3 = [0.0, -2.0, -3.4];
/// How the arm hangs by itself: bent, the back of the glove to whoever comes, its fingers down.
fn hangs(m: f32) -> Affine3A {
    gloves::wrist([m * 0.86, -1.42, -0.50], [m * 0.10, -0.96, -0.24], [-m * 0.55, 0.0, 0.85])
}

// ------------------------------------------------------------------------------------------------ what she does by herself

const ACT: f32 = beats(12.0);
/// Before which doors she is for one of those acts, by the number it is written out of: across and down, and what she does there.
fn round(seed: u64) -> (usize, usize, usize) {
    let q = mix(seed ^ 0x51);
    ((q % 6) as usize, (q >> 8) as usize % 4, (q >> 16) as usize % 5)
}
fn before(m: f32, col: usize) -> f32 {
    m * DOORS[0] + (2.5 - col as f32) * STEP[0] - m * 0.62
}
/// What there is to be told of it: which of the lamps are amber, green, red (`Now::show` 0, 1, 2: a bit for each door, and from the 25th on nothing); and in the last how many are about that can speak, and from the 16th bit on
/// how late it is, in minutes.
fn told(n: &Now) -> ([u32; 3], u32, f32) {
    ([n.show[0], n.show[1], n.show[2]], n.show[3] & 0xFFFF, (n.show[3] >> 16) as f32)
}
fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    let m = side(sp);
    let (c, seed) = (n.clock, n.seed as u64);
    throat::alive(rig, p, n, 0);
    idle::knows(rig, p, n, [[-3.2, 1.05, -1.72], [3.2, 1.9, -1.0]]);
    let b = |x: &str| rig.bone(x);
    for x in ["lining", "half.you", "half.her", "coin0", "coin1", "coin2", "coin3", "coin4"] { p.grow[b(x) as usize] = Vec3::splat(GONE); }
    // ---- the lamps over the doors: what each of them has to say. Behind the green ones somebody hums, and the door knows it
    let (lit, about, late) = told(n);
    for i in 0..COLS * ROWS {
        let k = if lit[2] >> i & 1 == 1 { 3 } else if lit[1] >> i & 1 == 1 { 2 } else { (lit[0] >> i & 1) as usize };
        let q = b(&format!("tell{i}"));
        p.turn(q, Vec3::X, 90.0 * k as f32);
        if k > 1 {
            let hum = (stir(c * 0.21 + i as f32 * 3.7, seed ^ 90) - 0.35).max(0.0) * 1.5;
            p.turn(b(&format!("door{i}")), Vec3::Y, -0.5 * hum * (0.5 + 0.5 * (c * 7.0 + i as f32).sin()));
        }
    }
    // (somebody looks who that is)
    p.turn(b("flap"), Vec3::X, 34.0 * throat::soft((stir(c * 0.17, seed ^ 91) - 0.45) * 5.0));
    // ---- the clock, and at four the blind
    let hour = if late > 0.0 { late } else { 955.0 };
    p.turn(b("hour"), Vec3::Z, -(hour / 720.0 * 360.0).rem_euclid(360.0));
    p.turn(b("minute"), Vec3::Z, -(hour / 60.0 * 360.0).rem_euclid(360.0));
    let down = throat::soft((hour - 960.0) / 3.0) * throat::soft((1005.0 - hour) / 3.0);
    p.grow[b("blind") as usize] = Vec3::new(1.0, down.max(0.004), 1.0);
    p.slide(b("hem"), Vec3::NEG_Y * 2.92 * down.max(0.004));
    p.turn(b("roller"), Vec3::X, 2.92 * down / 0.05 * 57.3);
    p.turn(b("clapper"), Vec3::Z, 26.0 * if (959.6..960.6).contains(&hour) { (c * 34.0).sin().max(0.0) } else { 0.0 });
    for i in 0..2 { let l = lamp(rig, &format!("glow{i}")); p.lamp[l] = (1.0 - 0.85 * down) * (0.94 + 0.06 * stir(c * 3.0 + i as f32, seed ^ 92)); }
    let l = lamp(rig, "light"); p.lamp[l] = 0.12;
    let l = lamp(rig, "lining"); p.lamp[l] = 0.0;
    // ---- how many there are about
    for i in 0..3 { let d = (about / [100, 10, 1][i]) % 10; p.turn(b(&format!("wheel{i}")), Vec3::X, 36.0 * d as f32); }
    // ---- she goes along the doors, as somebody does who has the night shift; and if somebody comes she is there already
    let near = since(n.clocks.near, 1.5, 2.2);
    let free = idle(n);
    let t = n.run + (n.seed % 97) as f32 * 1.7;
    let i = (t / ACT).floor() as i64;
    let u = t - i as f32 * ACT;
    let key = |i: i64| mix(n.seed as u64 ^ (i.max(0) as u64) << 17);
    let (was, is) = (before(m, round(key(i - 1)).0), before(m, round(key(i)).0));
    let far = (is - was).abs();
    let strolls = was + (is - was) * throat::soft(u / (0.9 + 0.9 * far));
    let you = n.eyes.map_or(m * CAR[0], |e| e.x.clamp(-1.2, 2.9)) ;
    let x = ((strolls + (you - strolls) * near) - m * CAR[0]) * free;
    let car = b("car");
    p.slide(car, Vec3::X * x);
    for q in ["truck0", "truck1"] { p.turn(b(q), Vec3::Z, -(x / 0.060).to_degrees()); }
    // (the wheel of cards goes a little with her)
    p.turn(b("index"), Vec3::X, x * 40.0 + stir(c * 0.13, seed ^ 93) * 30.0);
    let speed = (is - was) * throat::soft(1.0 - ((u / (0.9 + 0.9 * far)) - 0.5).abs() * 2.0) * (1.0 - near) * free;
    p.turn(b("lamp"), Vec3::Z, speed * 5.0 + stir(c * 0.6, seed ^ 94) * 1.6);
    p.turn(b("lamp"), Vec3::X, stir(c * 0.5, seed ^ 95) * 1.6);
    let l = lamp(rig, "lamp");
    p.lamp[l] = (0.86 + 0.14 * stir(c * 2.6, seed ^ 96)) * if stir(c * 6.0, seed ^ 97) > 0.94 { 0.5 } else { 1.0 };
    // ---- the tapes stir when somebody goes past
    for i in 0..5 { p.slide(b(&format!("tape{i}.end")), V(stir(c * 0.4 + i as f32, seed ^ 98) * 0.02, stir(c * 0.3 + 2.0 * i as f32, seed ^ 99) * 0.03, stir(c * 0.35 + i as f32, seed ^ 89) * 0.02)); }
    // ---- neck and arm as they hang
    let g = Glove::of(rig, "arm", BIG, m < 0.0);
    g.hangs(p, g.rest(car, Quat::IDENTITY, Affine3A::from_translation(V(stir(c * 0.31, seed ^ 31) * 0.05, stir(c * 0.27, seed ^ 32) * 0.05, stir(c * 0.23, seed ^ 33) * 0.04)) * hangs(m)), &hands::REST);
    let o = V(stir(c * 0.19, seed ^ 34) * 0.10, stir(c * 0.24, seed ^ 35) * 0.06, stir(c * 0.17, seed ^ 36) * 0.06);
    let (up, roll) = looks(Vec3::from(HEAD) + o, Vec3::from(GAZE) + o * 6.0, 0.5);
    let (at, way) = (Spot::On(car, Vec3::from(HEAD) + o - up * 0.06), Way::With(car, up));
    p.reach[rig.arm("neck")] = Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    porter_idle::plays(rig, sp, p, n, MAKE.id, ACT, &|s, i| passes_the_time(s, rig, m, round(key(i as i64))), &|s| has_seen_you(s, rig, m));
}
fn lamp(rig: &Rig, part: &str) -> usize {
    let b = rig.bone(part);
    rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0)
}

/// For what is written of her: her arm, her neck, and where she is just now.
struct Leans<'a> { rig: &'a Rig, car: Id, g: Glove, h: Hand, n: Hand, rest: (Spot, Way, f32) }
impl<'a> Leans<'a> {
    fn of(rig: &'a Rig, s: &Score, m: f32) -> Leans<'a> {
        let g = Glove::of(rig, "arm", BIG, m < 0.0);
        let car = rig.bone("car");
        Leans { rig, car, g, h: s.hand(g.arm), n: s.hand(rig.arm("neck")), rest: g.rest(car, Quat::IDENTITY, hangs(m)) }
    }
    /// Arm and neck are as the habit has them when this begins.
    fn begins(&self, s: &mut Score) {
        self.g.begins(s, self.rest, &hands::REST);
        let (up, roll) = looks(HEAD.into(), GAZE.into(), 0.5);
        s.rests(self.n.arm, Spot::On(self.car, Vec3::from(HEAD) - up * 0.06), Way::With(self.car, up));
        s.rolled(self.n.arm, roll);
    }
    /// Her head goes there (from the car), and looks at that (the same).
    fn nods(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, bows: f32, e: Ease) {
        let (up, roll) = looks(at, to, bows);
        self.bows(s, t, long, (Spot::On(self.car, at - up * 0.06), Way::With(self.car, up), roll), e);
    }
    fn bows(&mut self, s: &mut Score, t: f32, long: f32, to: (Spot, Way, f32), e: Ease) {
        self.n.t = self.n.t.max(t - long);
        let long = (t - self.n.t).max(0.15);
        s.point(&self.n, to.1, long * 0.95);
        let was = s.rolled_to(self.n.arm);
        s.roll(&self.n, was + (to.2 - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.95, Ease::Soft);
        let mut h = self.n;
        s.over(&mut h, to.0, long, e, [0.0; 3]);
        self.n = h;
    }
    fn head_home(&mut self, s: &mut Score, t: f32, long: f32) {
        self.nods(s, t + long, long, HEAD.into(), GAZE.into(), 0.5, Ease::Soft);
    }
    fn hand_home(&mut self, s: &mut Score, t: f32, long: f32) {
        let mut h = self.h;
        h.t = h.t.max(t);
        self.g.home(s, &mut h, self.rest, &hands::REST, long);
        self.h = h;
    }
    /// The glove is there at that second, its wrist like that, measured from the car: for whatever is the same wherever she is.
    fn reaches(&mut self, s: &mut Score, t: f32, long: f32, wrist: Affine3A, e: Ease) {
        let (at, way, roll) = self.g.rest(self.car, Quat::IDENTITY, wrist);
        self.h.t = self.h.t.max(t - long);
        let long = (t - self.h.t).max(0.06);
        s.point(&self.h, way, long * 0.92);
        let was = s.rolled_to(self.h.arm);
        s.roll(&self.h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.92, Ease::Soft);
        let mut h = self.h;
        s.over(&mut h, at, long, e, [0.0; 3]);
        self.h = h;
    }
}

/// What she does before a row of doors when nobody has asked for anything: she tries whether they are shut; she listens; she wipes a number; she looks something up; she turns a lamp with one finger, to see whether it still can.
fn passes_the_time(s: &mut Score, rig: &Rig, m: f32, (_, row, what): (usize, usize, usize)) {
    let mut w = Leans::of(rig, s, m);
    w.begins(s);
    // (a door as she has it before her: she stands so that it is straight under her neck)
    let at = |row: usize, o: P3| V(m * 0.62 + o[0], DOORS[1] - row as f32 * STEP[1] - CAR[1] + o[1], DOORS[2] - CAR[2] + o[2]);
    let knob = |row: usize| at(row, [-DOOR[0] * 0.5 + 0.055, -0.02, -0.06]);
    let there = beats(3.0);
    match what {
        // ---- one after another, from above: is it shut?
        0 | 1 => {
            let first = if what == 0 { 0 } else { row.min(1) };
            for (i, r) in (first..first + 3).enumerate() {
                let t = there + beats(2.4) * i as f32;
                w.nods(s, t - 0.2, 0.9, at(r, [-m * 0.10, 0.16, -0.62]), knob(r), 0.8, Ease::Soft);
                w.g.shape(s, t - 0.5, 0.3, &hands::claw(0.07), Ease::Soft);
                w.reaches(s, t, 1.0, gloves::wrist((knob(r) + V(0.0, 0.10, -0.16)).into(), [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]), Ease::Soft);
                for k in 0..2 { let q = t + 0.18 + 0.30 * k as f32; let mut h = w.h; h.t = q; s.shake(&h, 0.12, 0.012, 14.0); s.sound(q + 0.04, "arm.mill.latch", Spot::On(w.car, knob(r)), 0.22, 1.2); }
                w.h.t = t + 0.9;
            }
            w.hand_home(s, there + beats(6.9), 1.5);
            w.head_home(s, there + beats(6.6), 1.5);
        }
        // ---- somebody is talking in there. She holds her head to it; and raps, twice, with one knuckle
        2 => {
            let r = row.min(2);
            w.nods(s, there + 0.4, 1.4, at(r, [m * 0.18, 0.02, -0.34]), at(r, [-m * 0.60, -0.02, -0.02]), 0.4, Ease::Stalk);
            w.nods(s, there + beats(4.0), 0.8, at(r, [m * 0.10, 0.16, -0.58]), at(r, [0.0, 0.0, 0.0]), 0.8, Ease::Soft);
            let t = there + beats(4.0);
            w.g.shape(s, t - 0.8, 0.4, &hands::FIST, Ease::Soft);
            let raps = gloves::wrist(at(r, [-0.10, 0.12, -0.24]).into(), [0.0, -0.30, 0.95], [0.0, -0.95, -0.30]);
            w.reaches(s, t - 0.3, 1.4, raps, Ease::Soft);
            for k in 0..2 {
                let q = t + 0.30 * k as f32;
                w.reaches(s, q, 0.10, Affine3A::from_translation(V(0.0, 0.0, 0.055)) * raps, Ease::Hit);
                s.sound(q, "arm.mill.knock", Spot::On(w.car, at(r, [-0.10, 0.05, -0.03])), 0.45, 1.25);
                w.reaches(s, q + 0.16, 0.14, raps, Ease::Out);
            }
            w.hand_home(s, t + beats(1.6), 1.6);
            w.head_home(s, t + beats(2.0), 1.7);
        }
        // ---- a finger-mark on the enamel
        3 => {
            let r = row.min(2);
            w.nods(s, there, 1.2, at(r, [-m * 0.05, 0.14, -0.60]), at(r, [0.0, 0.0, -0.02]), 0.8, Ease::Soft);
            w.g.shape(s, there - 0.6, 0.4, &hands::FLAT, Ease::Soft);
            let flat = |a: f32| gloves::wrist((at(r, [0.0, 0.10, -0.052]) + V(a.cos() * 0.075, a.sin() * 0.05, 0.0)).into(), [0.0, -0.94, 0.02], [0.0, 0.0, 1.0]);
            w.reaches(s, there + 0.2, 1.3, flat(0.0), Ease::Soft);
            for k in 1..=10 { w.reaches(s, there + 0.2 + 0.30 * k as f32, 0.30, flat(k as f32 * 1.26), Ease::Line); if k % 3 == 1 { s.sound(there + 0.2 + 0.30 * k as f32, "arm.mill.wipe", Spot::On(w.car, at(r, [0.0; 3])), 0.16, 1.1); } }
            w.hand_home(s, there + 3.6, 1.5);
            w.head_home(s, there + 4.4, 1.6);
        }
        // ---- she looks somebody up, and it is as she had thought
        _ => {
            let i = rig.bone("index");
            s.go(i, Dof::RX, there - 0.6, 1.8, -360.0, Ease::Snap);
            s.sound(there - 0.5, "arm.mill.index", Spot::On(i, Vec3::ZERO), 0.35, 1.0);
            w.nods(s, there + 0.4, 1.4, V(-m * 0.06, 0.10, -0.62), V(0.0, INDEX[1] - 0.02, -0.08), 0.9, Ease::Soft);
            for k in 0..3 { let q = there + 1.5 + 0.55 * k as f32; s.go(i, Dof::RX, q, 0.16, -360.0 - 16.4 * (k + 1) as f32, Ease::Snap); s.sound(q, "arm.mill.leaf", Spot::On(i, Vec3::NEG_Z * 0.2), 0.3, 1.0 + 0.05 * k as f32); }
            // (and meanwhile, without her looking, a finger goes over the row before her, from door to door)
            let r = row.min(2);
            w.g.shape(s, there, 0.4, &hands::POINTS, Ease::Soft);
            let on = |x: f32| gloves::wrist(at(r, [x, 0.12, -0.20]).into(), [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]);
            w.reaches(s, there + 0.4, 1.4, on(m * 0.30), Ease::Soft);
            w.reaches(s, there + 2.8, 2.4, on(-m * 0.50), Ease::Oil);
            w.hand_home(s, there + 3.4, 1.5);
            w.head_home(s, there + 4.2, 1.6);
            s.go(i, Dof::RX, there + 5.0, 1.2, -360.0, Ease::Soft);
        }
    }
}
/// Somebody has come. She comes down to them, and lays her hand on the counter, open, the palm up: that is all she says. After a while the fingers ask once more.
fn has_seen_you(s: &mut Score, rig: &Rig, m: f32) {
    let mut w = Leans::of(rig, s, m);
    w.begins(s);
    w.nods(s, 1.9, 1.7, V(0.05, -1.10, -1.42), V(0.0, -2.15, -3.2), 0.5, Ease::Soft);
    w.g.shape(s, 0.7, 0.8, &hands::SAUCER, Ease::Soft);
    let palm = |z: f32| gloves::wrist([m * 0.30, TOP + 0.075 - CAR[1], COUNTER[2] - CAR[2] + 0.12 + z], [-m * 0.22, -0.06, -0.97], [0.0, 1.0, -0.10]);
    w.reaches(s, 1.8, 1.5, palm(0.0), Ease::Soft);
    s.sound(1.8, "arm.mill.glove", Spot::On(w.car, palm(0.0).translation.into()), 0.3, 1.0);
    // (the fingers, from the little one on; and wait again)
    for r in 0..2 {
        let t = 5.4 + 4.2 * r as f32;
        for i in 0..4 { let q = t + 0.09 * i as f32; let f = w.g.f[3 - i]; s.go(f[0], Dof::RX, q, 0.14, hands::SAUCER[3 - i][0] + 30.0, Ease::Soft); s.go(f[0], Dof::RX, q + 0.16, 0.20, hands::SAUCER[3 - i][0], Ease::Soft); }
        w.nods(s, t + 1.2, 1.0, V(0.05 - 0.10 * m * (r as f32 * 2.0 - 1.0), -1.16, -1.44), V(0.0, -2.15, -3.2), 0.6, Ease::Soft);
    }
    s.end(14.0);
}

// ------------------------------------------------------------------------------------------------ what is said there

const fn says(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
use Temper::*;
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    // ---- she who hands them out
    says(Voice::Head, "your half", Any, "Your half, please. Flat on the glass."),
    says(Voice::Head, "your half", Any, "Lay it down there. I have the other one here."),
    says(Voice::Head, "your half", Exact, "Ticket. The torn edge to me."),
    says(Voice::Head, "your half", Fond, "There you are. We have been expecting you since this morning, all of us."),
    says(Voice::Head, "your half", Sour, "If it has been in a wet pocket, say so now."),
    says(Voice::Head, "your half", Soft, "Take your time. It has waited this long; it can wait until you have found your pocket."),
    says(Voice::Head, "your half", Keen, "Half a ticket? Down there. I can have it open before you have said good evening."),
    says(Voice::Head, "they fit", Any, "They fit."),
    says(Voice::Head, "they fit", Any, "That is one ticket again."),
    says(Voice::Head, "they fit", Exact, "Seven of seven. They fit."),
    says(Voice::Head, "they fit", Fond, "There. They were one, and one can tell."),
    says(Voice::Head, "they fit", Sour, "They fit. I had rather hoped that this one would not be fetched on my shift."),
    says(Voice::Head, "they fit", Soft, "They fit. You may still go away again, if you like. Some do."),
    says(Voice::Head, "the number", Any, "The number is where your thumb comes to lie. One gets used to that."),
    says(Voice::Head, "the number", Exact, "{no}. That is what it says there, and that is what it says here."),
    says(Voice::Head, "the number", Fond, "Look how nicely it has been finished. Somebody took trouble over {name}."),
    says(Voice::Head, "the number", Sour, "Number, plate, beads. If one of them is dark, that is how it came."),
    says(Voice::Head, "the number", Soft, "There is a name on the back. You need not read it now."),
    says(Voice::Head, "the number of nobody", Any, "The number is on the brass. The rest is only workmanship."),
    says(Voice::Head, "the number of nobody", Exact, "{no}. A good piece. There is nobody to ask after."),
    says(Voice::Head, "the number of nobody", Soft, "It was somebody's. It is yours now. That is all the ticket says."),
    says(Voice::Head, "in your hand", Any, "Both hands, please. It is not heavy. It is only used to more."),
    says(Voice::Head, "in your hand", Any, "There. That is {name}. I should say good evening, if I were you."),
    says(Voice::Head, "in your hand", Exact, "One article, speaking. A word a day, and a cell every three weeks."),
    says(Voice::Head, "in your hand", Fond, "Say something to it on the way home. It does not matter what."),
    says(Voice::Head, "in your hand", Sour, "Do not hang it in the shed. They all hang them in the shed."),
    says(Voice::Head, "in your hand", Soft, "It can hear you. I say that to everybody, and then they all begin to whisper."),
    says(Voice::Head, "nobody in it", Any, "There is nobody in that. You need not whisper."),
    says(Voice::Head, "nobody in it", Any, "You may hold it as you like. Nobody minds."),
    says(Voice::Head, "nobody in it", Exact, "One article, silent. There is nothing to be said to it."),
    says(Voice::Head, "nobody in it", Fond, "It still does what it was used to. That is not the same as somebody."),
    says(Voice::Head, "nobody in it", Soft, "No. There is nobody. I listened as well, the first time."),
    says(Voice::Head, "only to look", Any, "Only to look. Hands on your side of the counter."),
    says(Voice::Head, "only to look", Exact, "A minute. I count it."),
    says(Voice::Head, "only to look", Fond, "They like it when the door opens. It gives them something to think about."),
    says(Voice::Head, "only to look", Soft, "Do not say when you are coming back unless you know."),
    says(Voice::Head, "that is all", Any, "That is all there is to see."),
    says(Voice::Head, "that is all", Exact, "That was the minute."),
    says(Voice::Head, "that is all", Fond, "It will be talking about you until the lamps go out."),
    says(Voice::Head, "that is all", Soft, "I would leave it open a little. I may not."),
    says(Voice::Head, "in you go", Any, "In you go. Number to the front."),
    says(Voice::Head, "in you go", Any, "There is clean paper. It is only yesterday's."),
    says(Voice::Head, "in you go", Exact, "Door, lamp, book. Next."),
    says(Voice::Head, "in you go", Fond, "It is dry, it is quiet, and there is somebody who knows that you are there."),
    says(Voice::Head, "in you go", Sour, "Another one. I shall have to stand them two deep."),
    says(Voice::Head, "in you go", Soft, "It is only until somebody rings. Try to think of something."),
    says(Voice::Head, "in you go", Keen, "That makes it full from here to the letter-box!"),
    says(Voice::Head, "nobody has come", Any, "Nobody has come for you. It is four o'clock."),
    says(Voice::Head, "nobody has come", Any, "That was the fortnight. They were told every evening."),
    says(Voice::Head, "nobody has come", Exact, "Not fetched. Not sold. Round again."),
    says(Voice::Head, "nobody has come", Fond, "Somebody will like you next time. You will be something else by then."),
    says(Voice::Head, "nobody has come", Sour, "Out. The door is wanted."),
    says(Voice::Head, "nobody has come", Soft, "I rang them. I let it ring for a long time."),
    says(Voice::Head, "something else", Any, "That is half of something else."),
    says(Voice::Head, "something else", Any, "No. Those two have never been one ticket."),
    says(Voice::Head, "something else", Exact, "It stops half way. That is not yours."),
    says(Voice::Head, "something else", Fond, "It is a good half. It only does not belong to anybody here."),
    says(Voice::Head, "something else", Sour, "Next time bring the one that goes with it."),
    says(Voice::Head, "something else", Soft, "I am sorry. Whoever sold you that has sold it before."),
    says(Voice::Head, "until four", Any, "It went into the window yesterday. It is there until four."),
    says(Voice::Head, "until four", Any, "Fifteen days. The paper says fourteen."),
    says(Voice::Head, "until four", Exact, "Behind the glass, at half as much again, until four o'clock."),
    says(Voice::Head, "until four", Fond, "It asked after you until the lamp went red. Then it did not ask any more."),
    says(Voice::Head, "until four", Sour, "The door was wanted. It is in the window."),
    says(Voice::Head, "until four", Soft, "You can still have it. You only have to buy it now."),
    says(Voice::Head, "no half", Any, "No half at all? Five coins, and somebody who can say that it is yours."),
    says(Voice::Head, "no half", Exact, "Lost. Five, one in each hollow, and a witness."),
    says(Voice::Head, "no half", Fond, "It happens. Then we shall have to ask it, and it does like to be asked."),
    says(Voice::Head, "no half", Sour, "Of course you have not. Five coins."),
    says(Voice::Head, "no half", Soft, "Then it will have to say so itself. It always knows."),
    says(Voice::Head, "is that the one", Any, "Is that the one?"),
    says(Voice::Head, "is that the one", Exact, "Look at them, please. Is that the one who signed?"),
    says(Voice::Head, "is that the one", Fond, "Have a good look. There is no hurry, and nobody will be cross with you."),
    says(Voice::Head, "is that the one", Sour, "Yes or no. There are people waiting."),
    says(Voice::Head, "is that the one", Soft, "You can say it either way. I only have to ask."),
    says(Voice::Head, "it says nothing", Any, "It says nothing. That counts as yes."),
    says(Voice::Head, "it says nothing", Exact, "Silent article. The witness will do."),
    says(Voice::Head, "it says nothing", Soft, "I asked all the same. One does."),
    says(Voice::Head, "you heard", Any, "You heard. Everybody heard."),
    says(Voice::Head, "you heard", Exact, "It does not know you. The coins stay here."),
    says(Voice::Head, "you heard", Fond, "It has not said that to anybody before. I should think about that, on the way home."),
    says(Voice::Head, "you heard", Soft, "I am sorry. I have to go by what it says."),
    says(Voice::Head, "out of it", Any, "You want somebody taken out of it. Twenty, and there will be no article afterwards."),
    says(Voice::Head, "out of it", Exact, "Undone. Twenty coins, half an hour, a plain body."),
    says(Voice::Head, "out of it", Fond, "That is asked for less often than you would think. Put it here."),
    says(Voice::Head, "out of it", Sour, "First they want it, and then they want it back."),
    says(Voice::Head, "out of it", Soft, "Yes. Of course. Give it to me quickly, before you begin to think about it."),
    says(Voice::Head, "not long", Any, "It is not long. You have done it once already."),
    says(Voice::Head, "not long", Exact, "Eleven beads, one after another. The same as last time, only the other way."),
    says(Voice::Head, "not long", Fond, "When you wake up there will be two feet. You may look at them for as long as you like."),
    says(Voice::Head, "not long", Soft, "Do not mind the door. It is only heavy."),
    says(Voice::Head, "in half an hour", Any, "In half an hour somebody will stand here and ask what day it is. Be here."),
    says(Voice::Head, "in half an hour", Exact, "That is the half for it. Do not lose this one."),
    says(Voice::Head, "in half an hour", Fond, "Bring a coat. Nobody ever thinks of that."),
    says(Voice::Head, "in half an hour", Soft, "Be here when it is time. I have seen it when nobody was."),
    // ---- whoever is in it
    says(Voice::Victim, "it is open", Pleads, "Is it for me? Please let it be for me."),
    says(Voice::Victim, "it is open", Bargains, "If it is for me: I have thought about it, and I can do more than it says on the card."),
    says(Voice::Victim, "it is open", Fights, "Who is it? Say who it is before I am handed to anybody."),
    says(Voice::Victim, "it is open", Talks, "That is the door, that is the light, that is Tuesday's paper. I have read it eleven times."),
    says(Voice::Victim, "it is open", Warns, "If that is the one with the brown gloves, say that I am not finished yet."),
    says(Voice::Victim, "it is open", Proud, "I know that step. I said so an hour ago."),
    says(Voice::Victim, "it is open", Numb, "Light."),
    says(Voice::Victim, "a hand", Any, "That is the glove. It is always the glove first."),
    says(Voice::Victim, "a hand", Pleads, "Carefully. Please. I cannot hold on to anything."),
    says(Voice::Victim, "a hand", Fights, "I can get out by myself. No. I cannot."),
    says(Voice::Victim, "a hand", Talks, "Is it raining out there? One hears it on the glass, but one is never sure."),
    says(Voice::Victim, "a hand", Numb, "Yes."),
    says(Voice::Victim, "first words", Any, "There you are."),
    says(Voice::Victim, "first words", Any, "What have you done with my hat?"),
    says(Voice::Victim, "first words", Any, "You look tired. I can see you quite well from here."),
    says(Voice::Victim, "first words", Pleads, "They said that you would be pleased. Are you pleased?"),
    says(Voice::Victim, "first words", Bargains, "Whatever it is for, I can learn it. I only need to be told once."),
    says(Voice::Victim, "first words", Fights, "So it was you. I read it as it was being cut."),
    says(Voice::Victim, "first words", Talks, "There you are, and you have had your hair cut, and I have so much to tell you. Where shall I begin?"),
    says(Voice::Victim, "first words", Warns, "There are more of us behind those doors. You did not ask. I am telling you."),
    says(Voice::Victim, "first words", Proud, "You might have come up and said it to my face. I still had it then."),
    says(Voice::Victim, "first words", Numb, "Is it morning?"),
    says(Voice::Victim, "you came", Any, "You came. I had thought that you would send somebody."),
    says(Voice::Victim, "you came", Any, "I was glad that it was your voice."),
    says(Voice::Victim, "you came", Fights, "You asked so nicely. I am going to remember how nicely you asked."),
    says(Voice::Victim, "you came", Talks, "You came up all those stairs, and you had your hat in your hands. I could see that."),
    says(Voice::Victim, "you came", Proud, "You said please. Nobody else had."),
    says(Voice::Victim, "you came", Numb, "You were there. I looked at you, and not at the other thing."),
    says(Voice::Victim, "you did not come", Any, "You did not come. You had said that you would."),
    says(Voice::Victim, "you did not come", Any, "They waited for you. Two minutes. I counted as well."),
    says(Voice::Victim, "you did not come", Pleads, "Something kept you. I told them that something must have kept you."),
    says(Voice::Victim, "you did not come", Fights, "I looked at the parapet the whole time. I should like you to know that."),
    says(Voice::Victim, "you did not come", Proud, "It was done without you. It was done very well."),
    says(Voice::Victim, "you did not come", Numb, "They said that you were on your way."),
    says(Voice::Victim, "looked at", Any, "Is it time?"),
    says(Voice::Victim, "looked at", Pleads, "Is it today? You can tell me if it is not today."),
    says(Voice::Victim, "looked at", Fights, "Either take me or shut the door. It is the light that is hard."),
    says(Voice::Victim, "looked at", Talks, "No, leave it open. Only a little. One can see the clock from here."),
    says(Voice::Victim, "looked at", Warns, "Whoever you are looking for is two doors along. The humming has stopped there."),
    says(Voice::Victim, "looked at", Proud, "I have been ordered. You may look, but I have been ordered."),
    says(Voice::Victim, "looked at", Numb, "Not me. The next one."),
    says(Voice::Victim, "behind a door", Any, "For how long? Is there somebody beside me?"),
    says(Voice::Victim, "behind a door", Pleads, "Could it stay open a little? I will not say anything."),
    says(Voice::Victim, "behind a door", Bargains, "Could I have the one nearer the street? I would be very quiet there."),
    says(Voice::Victim, "behind a door", Talks, "Paper. That is last week. That is a wedding. That is somebody I know."),
    says(Voice::Victim, "behind a door", Warns, "Knock, if you can hear me. Anybody. Knock twice."),
    says(Voice::Victim, "behind a door", Numb, "Good night."),
    says(Voice::Victim, "in the window", Any, "One can see the street. I had not thought that one would see the street."),
    says(Voice::Victim, "in the window", Pleads, "Please, do not turn me to the clock."),
    says(Voice::Victim, "in the window", Bargains, "Further to the front, if it is no trouble. Somebody might know me."),
    says(Voice::Victim, "in the window", Talks, "That is the woman from the baker's. She used to say good morning. She is looking at the price."),
    says(Voice::Victim, "in the window", Proud, "Well. At least one stands up here."),
    says(Voice::Victim, "in the window", Numb, "What time is it?"),
    says(Voice::Victim, "again", Any, "This is my third. I was a lamp on Monday."),
    says(Voice::Victim, "again", Pleads, "Nobody? Did they say why?"),
    says(Voice::Victim, "again", Bargains, "One more day. It has been raining. Nobody buys anything in the rain."),
    says(Voice::Victim, "again", Fights, "It was four minutes to. I could see it from here. It was four minutes to!"),
    says(Voice::Victim, "again", Talks, "And what is it going to be this time? I should like something that is near a window."),
    says(Voice::Victim, "again", Proud, "They were going to take me. They had only gone to fetch the money."),
    says(Voice::Victim, "again", Numb, "Four o'clock."),
    says(Voice::Victim, "it is them", Any, "Yes. That is the one."),
    says(Voice::Victim, "it is them", Pleads, "Yes! That is the one. Please do not ask me again."),
    says(Voice::Victim, "it is them", Fights, "Yes. I should know that face if there were less left of me than this."),
    says(Voice::Victim, "it is them", Talks, "Yes. Only the coat is new."),
    says(Voice::Victim, "it is them", Proud, "It is. We have met."),
    says(Voice::Victim, "it is them", Numb, "Yes."),
    says(Voice::Victim, "never seen", Any, "I have never seen this person."),
    says(Voice::Victim, "never seen", Fights, "No. See how they are looking at me. No."),
    says(Voice::Victim, "never seen", Proud, "No. The one I know would have kept the ticket."),
    says(Voice::Victim, "never seen", Numb, "I do not know anybody."),
    says(Voice::Victim, "out of it", Any, "Out of it? All of me?"),
    says(Voice::Victim, "out of it", Pleads, "You are not giving me back? Say that you are not giving me back."),
    says(Voice::Victim, "out of it", Fights, "If this is a way of getting rid of me, say so in front of everybody."),
    says(Voice::Victim, "out of it", Talks, "And shall I have two hands? I have got used to doing it without."),
    says(Voice::Victim, "out of it", Proud, "I had not asked for it. I should like that to be written down."),
    says(Voice::Victim, "out of it", Numb, "I would not know what to do with it."),
    says(Voice::Victim, "the dark", Any, "It is dark in there. It is the same dark."),
    says(Voice::Victim, "the dark", Pleads, "You will be here? You said half an hour. You will be here?"),
    says(Voice::Victim, "the dark", Talks, "It goes left, then down, and then somebody asks what one is called. I remember."),
    says(Voice::Victim, "the dark", Numb, "I know the way."),
    // ---- the Tailor, through the opening in the wall
    says(Voice::Staff, "who it was", Any, "{name}. A little long in the arm. We saw to that."),
    says(Voice::Staff, "who it was", Any, "{name}. Two houses, and never a complaint in writing."),
    says(Voice::Staff, "who it was", Exact, "{name}, {no}. Let out at the wrist, taken in at the back."),
    says(Voice::Staff, "who it was", Fond, "Good straight shoulders, {name} had. One does not get those any more."),
    says(Voice::Staff, "who it was", Sour, "{name}. There was hardly anything left over."),
    says(Voice::Staff, "who it was", Soft, "{name}. I kept a button. I do not know why I kept it."),
    says(Voice::Staff, "who it was", Keen, "That is {name}! I drew that one myself, from the side."),
    // ---- people in the hall
    says(Voice::Watcher, "saw that", Any, "It looked at them. Did you see? It looked straight at them."),
    says(Voice::Watcher, "saw that", Any, "I would not have it in the house."),
    says(Voice::Watcher, "saw that", Any, "My sister has one. One stops noticing, she says."),
    says(Voice::Watcher, "saw that", Any, "She turns them once round in the light, as if it were a ring."),
    says(Voice::Watcher, "saw that", Any, "Did it say something? I thought that it said something."),
    says(Voice::Watcher, "late for it", Any, "A fortnight. One would think that one remembered."),
    says(Voice::Watcher, "late for it", Any, "It had the red lamp for days. It hummed less and less."),
    says(Voice::Watcher, "bears witness", Any, "That is right. I was there when it was signed. It was raining."),
    says(Voice::Watcher, "bears witness", Any, "It is theirs. I know the coat."),
    says(Voice::Watcher, "bears witness", Any, "I live across the landing. One heard it being decided."),
    says(Voice::Watcher, "heard that", Any, "It said no. Did you hear? Quite clearly. No."),
    says(Voice::Watcher, "heard that", Any, "And they had a witness."),
    says(Voice::Watcher, "heard that", Any, "I should not know where to look."),
];

// ------------------------------------------------------------------------------------------------ what she does for somebody

struct Serves<'a> {
    w: Leans<'a>,
    j: &'a Job,
    sp: &'a Spec,
    m: f32,
    kind: u8,
    held: Held,
    size: Size,
    /// in which place it is
    n: usize,
    /// which thing it is, if it is one
    i: u8,
    /// where she is on her rail
    x: f32,
}
fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let m = side(sp);
    let kind = if j.kind > 0 { j.kind } else { cradle::kind_of(s.dice.pick(&["lantern", "latchkey", "stick", "lodestar", "hindsight", "sidearm", "stitch", "backbone"])) };
    let size = gloves::size(kind);
    let n = match (size, j.place as usize) { (Size::Small, n) if n < 24 => n, (Size::Small, n) => n % 24, (_, n @ 24..=26) => n, (_, n) => 24 + n % 3 };
    let w = Leans::of(rig, &s, m);
    let held = held(&w.g, kind);
    let mut w = Serves { w, j, sp, m, kind, held, size, n, i: 0, x: m * CAR[0] };
    w.begins(&mut s);
    w.somebody_knocks(&mut s, [22.0, 8.0, 9.0, 12.0, 26.0, 26.0][(j.option as usize).min(5)]);
    let end = match j.option { 0 => w.over(&mut s), 1 => w.show(&mut s), 2 => w.wrong(&mut s), 3 => w.late(&mut s), 4 => w.lost(&mut s), _ => w.back(&mut s) };
    w.ends(&mut s, end);
    s.done()
}
/// How far the light under the board burns when nobody needs it: the habit has it there.
const DIM: f32 = 0.12;

/// Somebody says something. (Only what is heavy falls on the beat; whoever talks does not.)
fn talks(s: &mut Score, t: f32, who: Voice, about: &'static str) {
    let t = t + s.dice.range(0.0, 0.26);
    s.say(t, who, about);
}
impl Serves<'_> {
    fn id(&self, n: &str) -> Id { self.w.rig.bone(n) }
    /// Behind another door somebody knocks, from inside; or turns over; or a spring gives a little: once or twice until then, and nobody looks round.
    fn somebody_knocks(&self, s: &mut Score, until: f32) {
        for _ in 0..1 + s.dice.below(3) {
            let t = s.dice.range(0.5, beats(until));
            let k = (self.n + 1 + s.dice.below(COLS * ROWS - 1)) % (COLS * ROWS);
            let (what, loud, pitch) = *s.dice.pick(&[("arm.mill.tap3", 0.30, 0.8), ("arm.mill.rustle", 0.35, 0.8), ("arm.mill.pin", 0.25, 0.7), ("arm.mill.knuckle", 0.30, 0.9)]);
            s.sound(t, what, Spot::At(door(self.sp, k)), loud, pitch);
        }
    }
    /// Where whoever has come has their hands, or would have them; and nobody is reached out to further than the arm is long.
    fn hands_of(&self) -> Vec3 { V(self.m * (self.m * self.j.at.x).clamp(0.30, 2.60), (self.j.at.y - 0.42).clamp(1.02, 1.30), (self.j.at.z + 0.42).clamp(-1.78, -1.62)) }
    /// Where she is on her rail when she has them before her shoulder.
    fn at_counter(&self) -> f32 { self.m * (self.m * self.hands_of().x - 0.45).clamp(0.30, 2.20) }
    fn eyes_of(&self) -> Vec3 { V(self.j.at.x, self.j.at.y.max(1.2), self.j.at.z.min(-1.9)) }
    /// Where a thing is held up to be seen: over the counter, before them.
    fn before_them(&self) -> Vec3 { V(self.at_counter() - self.m * 0.32, (TOP + 0.12 + self.held.low).max(1.52), COUNTER[2] - 0.14) }

    fn begins(&mut self, s: &mut Score) {
        self.w.begins(s);
        s.over_from(self.w.car, 0.0, 1.3);
        for b in ["truck0", "truck1", "index"] { s.over_from(self.id(b), 0.0, 1.0); }
        s.over_from(self.id("lamp"), 0.0, 0.8);
        for b in ["lining", "half.you", "half.her", "flap"] { s.mine(self.id(b)); }
        for b in ["half.you", "half.her", "lining"] { s.set(self.id(b), Dof::Size, GONE - 1.0); }
        for i in 0..5 { let b = self.id(&format!("coin{i}")); s.mine(b); s.set(b, Dof::Size, GONE - 1.0); s.over_from(self.id(&format!("tape{i}.end")), 0.0, 0.6); }
        let (l, r) = (lamp(self.w.rig, "light"), lamp(self.w.rig, "lining"));
        s.mine_lamp(l);
        s.lamp(l, 0.0, 0.01, DIM);
        s.mine_lamp(r);
        s.lamp(r, 0.0, 0.01, 0.0);
        if self.size == Size::Small {
            let (d, q) = (self.id(&format!("door{}", self.n)), self.id(&format!("tell{}", self.n)));
            s.mine(d);
            s.mine(q);
            // (the lamp over it says what there is behind it as this begins)
            s.set(q, Dof::RX, match (self.j.option, self.j.many) { (1, m) if m & with::COMES != 0 => 90.0, (3, _) => 270.0, _ => 180.0 });
            // ---- the lining lies behind it, and nobody sees that before it opens
            let c = door(self.sp, self.n) - door(self.sp, 0);
            let b = self.id("lining");
            for (d, v) in [(Dof::X, c.x), (Dof::Y, c.y)] { s.set(b, d, v); }
        }
    }
    /// All of it is as it was, and she is where she is by herself.
    fn ends(&mut self, s: &mut Score, t: f32) {
        self.along(s, t, self.m * CAR[0]);
        self.w.hand_home(s, t, 1.5);
        self.w.head_home(s, t + 0.1, 1.5);
        let i = self.id("index");
        let was = s.now(i, Dof::RX, t);
        s.go(i, Dof::RX, t, 1.0, (was / 360.0).round() * 360.0, Ease::Soft);
        s.lamp(lamp(self.w.rig, "light"), t, 0.6, DIM);
        for b in ["half.you", "half.her"] { s.shown(self.id(b), t + 0.6, 0.3, false); }
        s.end(t + 2.2);
    }

    // ------------------------------------------------------------- her, on her rail

    /// She goes along the wall to there; all of her comes after, and the lamp at her shoulder last. Says when she stands.
    fn along(&mut self, s: &mut Score, t: f32, x: f32) -> f32 {
        let x = x.clamp(-RUNS, RUNS);
        let far = x - self.x;
        if far.abs() < 0.03 { return t; }
        // (a hand that has nothing to do just then goes along: it was told a place in the hall, and would stay behind)
        if let (Spot::At(p), true) = (s.told(&self.w.h), self.w.h.t <= t + 0.05) {
            let mut h = self.w.h;
            h.t = h.t.max(t - 0.01);
            s.to(&mut h, Spot::On(self.w.car, p - V(self.x, CAR[1], CAR[2])), 0.01, Ease::Line);
            self.w.h = h;
        }
        let long = (0.50 + 0.44 * far.abs()) * s.dice.range(0.90, 1.0);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Soft, Ease::Oil]);
        let to = x - self.m * CAR[0];
        s.go(self.w.car, Dof::X, t, long, to, e);
        for b in ["truck0", "truck1"] { s.go(self.id(b), Dof::RZ, t, long, -(to / 0.060).to_degrees(), e); }
        let l = self.id("lamp");
        let k = far.signum() * (2.0 + 2.6 * far.abs().min(2.5));
        let q = s.go(l, Dof::RZ, t + 0.05, long * 0.6, k, Ease::Soft);
        let q = s.go(l, Dof::RZ, q.max(t + long * 0.75), 0.5, -k * 0.8, Ease::Soft);
        let q = s.go(l, Dof::RZ, q, 0.6, k * 0.35, Ease::Soft);
        s.go(l, Dof::RZ, q, 0.6, 0.0, Ease::Soft);
        let at = Spot::On(self.w.car, Vec3::ZERO);
        s.hum_to(t, long, "arm.on.mill.mast", at, [0.30, 0.42], [1.0, 1.15]);
        s.sound(t + long, "arm.mill.carrier_stop", at, 0.20 + 0.06 * far.abs(), 1.2);
        self.x = x;
        t + long
    }
    /// Her head is there in the room, and looks at that.
    fn head(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) {
        let (up, roll) = looks(at, to, 0.75);
        self.w.bows(s, t, long, (Spot::At(at - up * 0.06), Way::Dir(up), roll), e);
    }
    fn hand(&mut self, s: &mut Score, t: f32, long: f32, wrist: Affine3A, e: Ease, arc: P3) {
        let mut h = self.w.h;
        self.w.g.goes(s, &mut h, wrist, t, long, e, arc);
        self.w.h = h;
    }
    /// Down to whoever stands there, and into their face.
    fn looks_at_them(&mut self, s: &mut Score, t: f32, long: f32) {
        let e = self.eyes_of();
        let x = self.x - self.m * 0.40;
        self.head(s, t, long, V(x + 0.35 * (e.x - x).clamp(-0.6, 0.6), 2.30, -0.86), e, Ease::Soft);
    }
    /// Where her head is while she holds something up: on the other side of it from her arm, and a little behind it, so that whoever stands there sees both faces.
    fn beside(&self) -> Vec3 { V(self.at_counter() - self.m * 0.84, 2.16, -0.60) }
    fn looks_at_the_board(&mut self, s: &mut Score, t: f32, long: f32) {
        self.head(s, t, long, V(self.m * 0.76, 2.14, -0.36), V(self.m * BOARD[0], BOARD[1], BOARD[2]), Ease::Soft);
    }
    fn victim(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { talks(s, t, Voice::Victim, about); } }

    // ------------------------------------------------------------- two halves

    /// One's own half is laid on the board, hers comes out of the wheel in her ribs, and they are pushed together; and seven pins feel along the tear, one after another. If they fit it gets light under them. Says when it is
    /// known.
    fn halves(&mut self, s: &mut Score, fit: bool) -> f32 {
        let rig = self.w.rig;
        let (you, hers) = (self.id("half.you"), self.id("half.her"));
        let b = V(self.m * BOARD[0], BOARD[1] + 0.012, BOARD[2]);
        let from = self.hands_of();
        talks(s, 0.35, Voice::Head, "your half");
        // ---- one's own: out of one's hand, over the edge, and down; a little askew, as one lays things down
        let a = s.dice.sign() * s.dice.range(0.06, 0.16);
        s.rides(rig, you, 0.0, 0.0, Spot::At(from), Quat::from_rotation_x(-0.6) * Quat::from_rotation_y(0.4), Ease::Line, [0.0; 3]);
        s.shown(you, 0.20, 0.10, true);
        s.rides(rig, you, 0.25, beats(1.0), Spot::At(b + V(0.035, 0.0, -0.012)), Quat::from_rotation_y(a), Ease::Soft, [0.0, 0.10, 0.0]);
        s.sound(0.25 + beats(1.0), "arm.mill.ticket", Spot::At(b), 0.45, 1.0);
        self.looks_at_the_board(s, beats(1.2), 1.2);
        // ---- hers: the wheel goes round, and knows where to stop
        let i = self.id("index");
        let turns = s.dice.int(1, 2) as f32;
        s.go(i, Dof::RX, beats(0.3), beats(1.1), -360.0 * turns, Ease::Snap);
        s.hum_to(beats(0.3), beats(0.9), "arm.on.mill.paper", Spot::On(i, Vec3::ZERO), [0.35, 0.15], [1.6, 0.9]);
        s.sound(beats(1.4), "arm.mill.index", Spot::On(i, Vec3::ZERO), 0.4, 1.0);
        let card = Affine3A::from_translation(V(self.x + 0.075, CAR[1] + INDEX[1], CAR[2] + INDEX[2] - 0.225));
        let lies = self.w.g.edge(V(-0.085, 0.0, 0.046), V(0.0, -0.30, -0.95), V(0.0, -0.95, 0.30));
        let up = self.w.g.edge(V(-0.085, 0.0, -0.046), V(0.0, -0.05, 1.0), V(0.0, -1.0, -0.05));
        s.rides(rig, hers, 0.0, 0.0, Spot::At(card.translation.into()), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(hers, beats(1.35), 0.05, true);
        let mut h = self.w.h;
        self.w.g.fetches(s, rig, &mut h, hers, up, card, beats(1.75), 1.5, V(0.0, 0.16, 0.0), [&hands::pinch(0.05), &hands::pinch(0.004)], "arm.mill.leaf");
        // (on the way down it is turned round in the fingers)
        let (_, q, at) = lies.to_scale_rotation_translation();
        s.rides(rig, hers, beats(1.85), 0.45, Spot::On(self.w.g.tool, at), q, Ease::Soft, [0.0; 3]);
        let beside = Affine3A::from_translation(b + V(-0.030, 0.0, 0.0));
        self.w.g.leaves(s, rig, &mut h, hers, lies, beside, beats(2.8), beats(1.0), V(0.0, 0.05, 0.10), &hands::pinch(0.05), "arm.mill.paper");
        self.w.h = h;
        // ---- one finger on either of them, and together
        let t = beats(3.1);
        s.rides(rig, you, t, 0.28, Spot::At(b), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        s.rides(rig, hers, t, 0.28, Spot::At(b), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        self.w.g.shape(s, t - 0.25, 0.2, &hands::FLAT, Ease::Soft);
        let flat = gloves::wrist((b + V(self.m * -0.02, 0.040, 0.215)).into(), [0.0, -0.12, -0.99], [0.0, -0.99, 0.12]);
        self.hand(s, t + 0.02, 0.35, flat, Ease::Soft, [0.0, 0.03, 0.0]);
        s.sound(t + 0.26, "arm.mill.halves", Spot::At(b), 0.6, 1.0);
        self.hand(s, t + 0.75, 0.40, Affine3A::from_translation(V(self.m * 0.12, 0.16, 0.10)) * flat, Ease::Out, [0.0; 3]);
        self.w.g.shape(s, t + 0.5, 0.4, &hands::REST, Ease::Soft);
        // ---- and is it so?
        let one = beats(if fit { 0.24 } else { 0.30 });
        let stuck = s.dice.int(2, 4) as usize;
        let mut t = t + 0.45;
        for i in 0..PINS {
            let p = self.id(&format!("feel{i}"));
            s.go(p, Dof::Y, t, 0.07, 0.011, Ease::Snap);
            s.sound(t + 0.04, "arm.mill.pin", Spot::On(p, Vec3::ZERO), 0.35, 1.2 + 0.05 * i as f32);
            if !fit && i == stuck {
                // (it goes up, and there is paper where there ought to be none; it tries twice)
                for k in 0..2 { let q = t + 0.24 + 0.26 * k as f32; s.go(p, Dof::Y, q, 0.06, 0.002, Ease::Out); s.go(p, Dof::Y, q + 0.12, 0.05, 0.006, Ease::Hit); s.sound(q + 0.16, "arm.mill.dry", Spot::On(p, Vec3::ZERO), 0.35, 0.9); }
                t += 0.80;
                break;
            }
            t += one;
        }
        if fit {
            s.lamp(lamp(rig, "light"), t, 0.25, 1.0);
            s.sound(t, "arm.mill.relay", Spot::At(b), 0.3, 1.2);
            talks(s, t + 0.10, Voice::Head, "they fit");
        }
        t
    }
    /// The pins go down again, and the light out.
    fn pins_down(&self, s: &mut Score, t: f32) {
        for i in 0..PINS { let p = self.id(&format!("feel{i}")); if s.now(p, Dof::Y, t) > 0.001 { s.go(p, Dof::Y, t + 0.03 * i as f32, 0.10, 0.0, Ease::Drop); } }
        s.lamp(lamp(self.w.rig, "light"), t, 0.5, DIM);
    }

    // ------------------------------------------------------------- a door

    /// Where the knob of the door is when it stands open so far (degrees).
    fn knob(&self, deg: f32) -> Vec3 {
        door(self.sp, self.n) + V(DOOR[0] * 0.5, 0.0, 0.0) + Quat::from_rotation_y(deg.to_radians()) * V(-DOOR[0] + 0.055, -0.02, -0.055)
    }
    /// How the glove has it by the knob then.
    fn on_knob(&self, deg: f32) -> Affine3A {
        let q = Quat::from_rotation_y(deg.to_radians());
        Affine3A::from_rotation_translation(q * hands::stands(V(0.10, -0.35, 0.93), V(0.0, -0.93, -0.35)), self.knob(deg)) * Affine3A::from_translation(V(0.0, 0.112 * BIG, 0.030 * BIG))
    }
    /// The lamp over it goes round to what there is to say from now on.
    fn tells(&self, s: &mut Score, t: f32, deg: f32) {
        let q = self.id(&format!("tell{}", self.n));
        s.go(q, Dof::RX, t, 0.16, deg, Ease::Hit);
        s.sound(t + 0.12, "arm.mill.switch", Spot::On(q, Vec3::ZERO), 0.35, 1.3);
    }
    /// It is open by a hand's breadth, by itself, and there is light in it.
    fn springs(&self, s: &mut Score, t: f32) {
        let d = self.id(&format!("door{}", self.n));
        let c = door(self.sp, self.n);
        s.shown(self.id("lining"), t - 0.05, 0.02, true);
        s.lamp(lamp(self.w.rig, "lining"), t, 0.3, 1.0);
        s.sound(t, "arm.mill.littledoor", Spot::At(c), 0.6, 1.0);
        s.go(d, Dof::RY, t, 0.30, -15.0, Ease::Snap);
    }
    /// The glove takes it by the knob and opens it all the way, or shuts it. Says when that is done.
    fn swings(&mut self, s: &mut Score, t: f32, long: f32, to: f32) -> f32 {
        let d = self.id(&format!("door{}", self.n));
        let from = s.now(d, Dof::RY, t);
        self.w.g.shape(s, t - 0.40, 0.25, &hands::claw(0.12), Ease::Soft);
        self.hand(s, t - 0.02, 0.9, self.on_knob(from), Ease::Soft, [0.0, 0.0, -0.10]);
        self.w.g.shape(s, t - 0.10, 0.10, &hands::claw(0.05), Ease::Out);
        const N: usize = 6;
        let mut was = t;
        for i in 1..=N {
            let u = Ease::Soft.at(i as f32 / N as f32);
            let (q, deg) = (t + long * i as f32 / N as f32, from + (to - from) * u);
            s.go(d, Dof::RY, was, q - was, deg, Ease::Line);
            self.hand(s, q, q - was, self.on_knob(deg), Ease::Line, [0.0; 3]);
            was = q;
        }
        if to.abs() < 1.0 { s.sound(was, "arm.mill.latch", Spot::At(door(self.sp, self.n)), 0.5, 1.0); s.shown(self.id("lining"), was + 0.05, 0.05, false); s.lamp(lamp(self.w.rig, "lining"), was - 0.2, 0.2, 0.0); }
        self.w.g.shape(s, was, 0.18, &hands::claw(0.12), Ease::Out);
        was
    }
    /// Where she has a door before her shoulder.
    fn at_door(&self) -> f32 {
        door(self.sp, self.n).x - self.m * SHOULDER[0]
    }
    fn looks_in(&mut self, s: &mut Score, t: f32, long: f32) {
        let c = door(self.sp, self.n);
        // (from beside it, where the knob is: one sees her from the side, with the light out of it on her face)
        self.head(s, t, long, V(c.x - 0.62, c.y + 0.10, 0.22), c + V(0.02, -0.06, 0.30), Ease::Soft);
    }

    // ------------------------------------------------------------- fetching it

    /// It is there, wherever that is: behind its door, or in the window. (Whoever goes on their own feet stands on a stand, and is somebody.)
    fn is_there(&mut self, s: &mut Score) {
        let x = lies(self.sp, self.kind, self.n as u16);
        if self.size == Size::Goes {
            let p = place(self.sp, self.n as u16);
            let (_, q, at) = p.to_scale_rotation_translation();
            s.goes(0, 0.0, 0.0, gait(self.kind), self.j.tall, Spot::At(at), q, Ease::Line);
            s.fight(0, 0.0, 0.1, if self.j.awake { 0.12 } else { 0.0 });
            if self.j.awake { s.sees(0, 0.0, Some(Spot::At(self.eyes_of()))); }
        } else {
            let (_, q, at) = x.to_scale_rotation_translation();
            self.i = s.making(Spot::At(at), q);
        }
    }
    /// From behind its door to over the counter: at `t` the lamp goes out and the door springs open; and by `by` it is held up there, its number uppermost.
    fn fetched(&mut self, s: &mut Score, t: f32, by: f32) {
        self.pins_down(s, t + 0.8);
        if self.size != Size::Small { return self.out_of_the_window(s, t, by); }
        self.tells(s, t, 360.0);
        self.springs(s, t + 0.12);
        self.victim(s, t + 0.5, "it is open");
        let k = (by - t) / beats(6.0);
        let x = self.at_door();
        let there = self.along(s, t - 0.25, x);
        self.looks_in(s, (t + beats(1.3) * k).max(there + 0.1), 1.3);
        let open = self.swings(s, (t + beats(1.5) * k).max(there + 0.15), beats(0.9) * k, OPEN);
        // ---- in, and hold of it, and out
        let from = lies(self.sp, self.kind, self.n as u16);
        let (_, _, at) = from.to_scale_rotation_translation();
        let c = door(self.sp, self.n);
        let mid = V((at.x * 0.3 + c.x * 0.7).clamp(c.x - 0.10, c.x + 0.10), c.y + 0.05, c.z);
        let into = |z: f32| gloves::wrist((mid + V(0.0, 0.0, z)).into(), [0.0, -0.16, 0.98], [0.0, -0.98, -0.16]);
        let has = (t + beats(3.4) * k).max(open + 0.75);
        self.w.g.shape(s, open + 0.1, 0.35, &hands::WIDE, Ease::Soft);
        self.hand(s, open + 0.36, 0.36, into(-0.30), Ease::Soft, [0.0; 3]);
        self.hand(s, has, has - open - 0.36, into(0.13), Ease::Stalk, [0.0; 3]);
        self.w.g.shape(s, has - 0.10, 0.22, &self.held.shut, Ease::Soft);
        s.sound(has, "arm.mill.paper", Spot::At(at), 0.35, 0.8);
        self.victim(s, has - 0.3, "a hand");
        let as_it_is = into(0.13).inverse() * from;
        self.w.g.takes(s, self.i, as_it_is, has);
        let out = has + beats(0.7) * k;
        self.hand(s, out, out - has, into(-0.52), Ease::Oil, [0.0; 3]);
        // ---- and over the counter with it. On the way it comes to lie in the glove as it ought to
        let (_, q, p) = self.held.lies.to_scale_rotation_translation();
        s.lay(self.i, out, 0.55, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
        let home = self.at_counter();
        self.along(s, out + 0.05, home);
        let up = self.shown_at(0.0);
        let mut h = self.w.h;
        self.w.g.brings(s, &mut h, self.held.lies, up, by, by - out - 0.02, Ease::Soft, [0.0, 0.10, -0.12]);
        self.w.h = h;
        let e = self.before_them();
        self.head(s, by - 0.1, by - out - 0.2, self.beside(), e, Ease::Soft);
    }
    /// How it is held up there, turned round so far.
    fn shown_at(&self, deg: f32) -> Affine3A {
        Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()) * self.held.up, self.before_them())
    }
    /// It is turned once in the light, slowly; and the beads come on, one after another, the last one first.
    fn turned_round(&mut self, s: &mut Score, t: f32, long: f32) {
        if self.size != Size::Small { return; }
        let mut h = self.w.h;
        let d = s.dice.sign();
        for i in 1..=8 { self.w.g.brings(s, &mut h, self.held.lies, self.shown_at(d * 45.0 * i as f32), t + long * i as f32 / 8.0, long / 8.0, Ease::Line, [0.0; 3]); }
        self.w.h = h;
        for i in 0..11 { s.sound(t + 0.15 + long * i as f32 / 11.5, "arm.mill.bead", Spot::Thing(self.i, Vec3::ZERO), 0.16, 1.30 - 0.05 * i as f32); }
    }
    /// The tapes come down, and somebody next door says who it was, and looks whoever stands there up and down.
    fn measured(&mut self, s: &mut Score, t: f32) {
        talks(s, t, Voice::Staff, "who it was");
        let e = self.eyes_of();
        for i in 0..3 {
            let b = self.id(&format!("tape{i}.end"));
            let was = V(self.m * (TAPES[0] + 0.13 * i as f32), TAPES[1] - hang(i), TAPES[2] - 0.03);
            let t0 = t + 0.18 * i as f32;
            // (beside them, never on them: an arm's length off)
            let x = e.x + self.m * (0.62 + 0.10 * i as f32) - was.x;
            let z = e.z + 0.30 - was.z;
            let low = 0.05 - was.y + 0.02;
            let far = [1.0, 0.55, 0.0][i];
            s.hum_to(t0, 1.1, "arm.on.mill.winch", Spot::On(b, Vec3::ZERO), [0.16, 0.10], [1.8, 1.5]);
            for (d, v) in [(Dof::X, x * far), (Dof::Z, z * far)] { s.go(b, d, t0, 1.1, v.clamp(-1.4, 1.4), Ease::Soft); }
            s.go(b, Dof::Y, t0, 1.1, low * [1.0, 0.8, 0.6][i], Ease::Oil);
            s.sound(t0 + 1.1, "arm.mill.tape", Spot::On(b, Vec3::ZERO), 0.3, 1.0 + 0.1 * i as f32);
            // ---- up, past the shoulder, to the eyes; and home with a snap
            let up = t0 + 1.7;
            s.go(b, Dof::Y, up, 1.2, (e.y - was.y) * far + 0.1, Ease::Soft);
            for d in [Dof::X, Dof::Z] { s.go(b, d, up + 1.9, 0.7, 0.0, Ease::Soft); }
            s.go(b, Dof::Y, up + 1.9, 0.6, 0.0, Ease::Snap);
            s.sound(up + 2.4, "arm.mill.tape", Spot::On(b, Vec3::ZERO), 0.4, 1.3);
        }
        // (the cords are let out for that, and drawn in: `0` is tight)
        for (c, join) in self.w.rig.joins.iter().enumerate() {
            let crate::rig::Join::Cord(q) = join else { continue };
            for i in 0..3 { if q.b.0 == self.id(&format!("tape{i}.end")) { s.pays(self.w.rig, c, t, 0.3, 0.0, Ease::Soft); s.pays(self.w.rig, c, t + 5.2, 0.6, hang(i) + 0.02, Ease::Soft); } }
        }
    }
    /// It is put into their hand; and from that second on it is theirs.
    fn handed(&mut self, s: &mut Score, t: f32) {
        let to = self.hands_of();
        if self.size == Size::Small {
            let mut h = self.w.h;
            let x = Affine3A::from_rotation_translation(self.held.up, to);
            self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_translation(V(0.0, 0.05, 0.06)) * x, t - 0.35, beats(1.6), Ease::Soft, [0.0, 0.05, 0.0]);
            self.w.g.brings(s, &mut h, self.held.lies, x, t, 0.35, Ease::Oil, [0.0; 3]);
            self.w.h = h;
            s.lay(self.i, t, 0.02, Spot::At(to), self.held.up, Ease::Line, [0.0; 3]);
            s.size(self.i, t + 0.45, 0.04, 0.0, Ease::Line);
            self.w.g.shape(s, t + 0.12, 0.4, &hands::FLAT, Ease::Soft);
        }
        s.deed(t, Deed::Serve(8));
        self.looks_at_them(s, t - 0.2, 1.2);
        talks(s, t + 0.2, Voice::Head, if self.j.awake { "in your hand" } else { "nobody in it" });
        // ---- the first thing it says to them goes by how it was asked, when it came to that
        let first = ["first words", "you came", "you did not come"][self.j.asked.min(2) as usize];
        self.victim(s, beats(22.3).max(t + 1.8), first);
        if s.dice.chance(0.5) { talks(s, t + 3.6, Voice::Watcher, "saw that"); }
        // (the hand stays where it was, empty, for as long as it takes to notice; and is drawn back)
        let empty = gloves::wrist((to + V(self.m * 0.10, 0.16, 0.24)).into(), [-self.m * 0.25, -0.55, -0.80], [0.0, 0.82, -0.57]);
        self.hand(s, t + 1.0, 0.8, empty, Ease::Soft, [0.0; 3]);
    }
    /// The door that has nobody behind it any more is shut.
    fn shut_after(&mut self, s: &mut Score, t: f32) -> f32 {
        if self.size != Size::Small { return self.stand_back(s, t); }
        let x = self.at_door();
        let there = self.along(s, t, x);
        self.looks_in(s, there + 0.1, 1.2);
        self.swings(s, there + 0.35, 0.80, 0.0) + 0.2
    }

    // ------------------------------------------------------------- out of the window

    /// What is too large for a door comes off its stand: by itself, if it has feet, or in the glove. By `by` it is before the counter, beside whoever has come.
    fn out_of_the_window(&mut self, s: &mut Score, t: f32, by: f32) {
        let k = self.n - 24;
        let p = place(self.sp, self.n as u16);
        let (_, turn, at) = p.to_scale_rotation_translation();
        let stand = self.id(&format!("stand{k}"));
        s.mine(stand);
        let e = self.eyes_of();
        // (between the post on the one side of the stand and the one on the other, and then to them; an arm's length off)
        let gate = V(at.x, 0.0, -1.55);
        let beside = V((e.x - self.m * 0.80).clamp(-3.2, 3.2), 0.0, -1.86);
        let over = self.along(s, t, (at.x - self.m * 0.2).clamp(-RUNS, RUNS));
        self.head(s, over + 0.2, 1.2, V(at.x + self.m * 0.10, 3.10, -0.95), V(at.x, 1.1, at.z), Ease::Soft);
        let down = t + beats(1.4);
        s.go(stand, Dof::Y, down, beats(1.3), -STAND[1] - 0.012, Ease::Oil);
        s.hum_to(down, beats(1.3), "arm.on.mill.ram", Spot::At(at), [0.4, 0.3], [1.0, 0.8]);
        s.sound(down + beats(1.3), "arm.mill.set", Spot::At(at), 0.45, 0.8);
        let low = at - Vec3::Y * STAND[1];
        if self.size == Size::Goes {
            // ---- one finger: that one, and there
            let q = gloves::wrist([at.x + self.m * 0.35, 1.95, at.z - 0.25], [-self.m * 0.4, -0.85, 0.15], [-self.m * 0.4, 0.1, 0.9]);
            self.w.g.shape(s, over, 0.4, &hands::POINTS, Ease::Soft);
            self.hand(s, over + 0.8, 1.2, q, Ease::Soft, [0.0; 3]);
            s.goes(0, down, beats(1.3), gait(self.kind), self.j.tall, Spot::At(low), turn, Ease::Oil);
            let go = down + beats(1.5);
            self.walks(s, go, by - go, low, gate, beside, e);
        } else {
            let x0 = lies(self.sp, self.kind, self.n as u16);
            let shifted = |v: Vec3, f: f32| Affine3A::from_translation(v + V(0.0, 0.05, 0.0)) * Affine3A::from_quat(Quat::from_rotation_y(f)) * Affine3A::from_translation(V(0.0, self.held.low, 0.0)) * Affine3A::from_quat(self.held.up);
            let f0 = [0.42f32, 0.0, -0.42][k];
            let has = down - 0.12;
            let mut h = self.w.h;
            self.w.g.shape(s, over, 0.4, &hands::WIDE, Ease::Soft);
            self.w.g.goes(s, &mut h, x0 * self.held.lies.inverse() * Affine3A::from_translation(V(0.0, 0.18, 0.05)), has - 0.4, 1.2, Ease::Soft, [0.0; 3]);
            self.w.g.goes(s, &mut h, x0 * self.held.lies.inverse(), has, 0.4, Ease::Oil, [0.0; 3]);
            self.w.g.shape(s, has - 0.08, 0.2, &self.held.shut, Ease::Out);
            s.sound(has, "arm.mill.clamp", Spot::At(at), 0.5, 0.9);
            self.w.g.takes(s, self.i, self.held.lies, has);
            // (it goes down with the stand, is lifted by a hand's breadth, and out)
            self.w.g.brings(s, &mut h, self.held.lies, shifted(low, f0), down + beats(1.3), beats(1.3), Ease::Oil, [0.0; 3]);
            let mid = down + beats(1.4) + (by - down - beats(1.4)) * 0.45;
            self.w.g.brings(s, &mut h, self.held.lies, shifted(gate, f0 * 0.4), mid, mid - down - beats(1.4), Ease::Soft, [0.0; 3]);
            self.w.g.brings(s, &mut h, self.held.lies, shifted(beside, 0.0), by, by - mid, Ease::Soft, [0.0; 3]);
            self.w.h = h;
        }
        let home = self.at_counter();
        let set = down + beats(2.0);
        let there = self.along(s, set, (home + at.x) * 0.5);
        // (and the finger goes along with them, as long as the car does)
        if self.size == Size::Goes { self.hand(s, there.max(set + 0.6), (there - set).max(0.6), gloves::wrist([beside.x + self.m * 0.2, 1.62, -1.55], [0.0, -0.75, -0.66], [-self.m * 0.5, 0.4, -0.5]), Ease::Soft, [0.0; 3]); }
    }
    /// They go there by themselves: out between two posts, and to whoever has come; and stand still, and look up.
    #[allow(clippy::too_many_arguments)]
    fn walks(&self, s: &mut Score, t: f32, long: f32, from: Vec3, gate: Vec3, to: Vec3, eyes: Vec3) {
        let g = gait(self.kind);
        let yaw = |d: Vec3| Quat::from_rotation_y((-d.x).atan2(-d.z));
        let (a, b) = ((gate - from).length(), (to - gate).length());
        let share = a / (a + b).max(0.1);
        let high = if g == Gait::Rotors { V(0.0, 1.10, 0.0) } else { Vec3::ZERO };
        let speed = (a + b) / (long * 0.82).max(0.5);
        s.paces(0, t, 0.4, speed);
        s.goes(0, t, 0.35, g, self.j.tall, Spot::At(from + high * 0.3), yaw(gate - from), Ease::Soft);
        let u = t + 0.35 + (long * 0.82 - 0.35) * share;
        s.goes(0, t + 0.35, u - t - 0.35, g, self.j.tall, Spot::At(gate + high), yaw(gate - from).slerp(yaw(to - gate), 0.3), Ease::Line);
        let v = t + long * 0.82;
        s.goes(0, u, v - u, g, self.j.tall, Spot::At(to + high), yaw(to - gate), Ease::Line);
        s.paces(0, v - 0.2, 0.4, 0.0);
        s.goes(0, v, long * 0.18, g, self.j.tall, Spot::At(to + high), yaw(eyes - to), Ease::Soft);
        for i in 0..((v - t) / 0.42) as usize { if g != Gait::Rotors { s.sound(t + 0.3 + 0.42 * i as f32, if g == Gait::Wheels { "arm.mill.squeak" } else { "arm.mill.sole" }, Spot::At(gate), 0.28, 0.9 + 0.06 * (i % 3) as f32); } }
        if self.j.awake { s.sees(0, v, Some(Spot::At(eyes))); }
    }
    /// The stand comes up again, with nobody on it.
    fn stand_back(&mut self, s: &mut Score, t: f32) -> f32 {
        let b = self.id(&format!("stand{}", self.n - 24));
        s.hum_to(t, beats(1.6), "arm.on.mill.ram", Spot::On(b, Vec3::ZERO), [0.3, 0.3], [0.8, 1.1]);
        s.go(b, Dof::Y, t, beats(1.6), 0.0, Ease::Oil);
        t + beats(1.6)
    }

    // ------------------------------------------------------------- the options

    /// *Hand it over.* On the beat: the halves by three, the door at six, over the counter by twelve, the tapes at fifteen, and in one's hand at twenty.
    fn over(&mut self, s: &mut Score) -> f32 {
        self.is_there(s);
        self.halves(s, true);
        self.fetched(s, beats(6.0), beats(12.0));
        talks(s, beats(12.2), Voice::Head, if self.j.awake { "the number" } else { "the number of nobody" });
        self.turned_round(s, beats(12.3), beats(2.6));
        self.measured(s, beats(15.0));
        self.handed(s, beats(20.0));
        self.shut_after(s, beats(21.4)).max(beats(24.0))
    }
    /// *Only look.* The door opens; whoever is in there looks out; and it shuts again. Or it has only just come; or it has to go.
    fn show(&mut self, s: &mut Score) -> f32 {
        if self.j.many & with::COMES != 0 { return self.comes_in(s); }
        if self.j.many & with::GOES != 0 { return self.goes_round(s); }
        self.is_there(s);
        talks(s, 0.4, Voice::Head, "only to look");
        if self.size != Size::Small {
            let p = place(self.sp, self.n as u16).translation;
            let there = self.along(s, 0.2, (p.x - self.m * 0.2).clamp(-RUNS, RUNS));
            self.head(s, there + 0.6, 1.4, V(p.x + self.m * 0.35, 2.95, -1.02), V(p.x, 1.1, p.z), Ease::Soft);
            self.w.g.shape(s, there, 0.4, &hands::POINTS, Ease::Soft);
            self.hand(s, there + 0.9, 1.4, gloves::wrist([p.x + self.m * 0.45, 1.85, p.z - 0.30], [-self.m * 0.5, -0.80, 0.2], [-self.m * 0.4, 0.1, 0.9]), Ease::Soft, [0.0; 3]);
            self.victim(s, beats(6.0), "looked at");
            talks(s, beats(8.0), Voice::Head, "that is all");
            return beats(9.6);
        }
        let x = self.at_door();
        let there = self.along(s, 0.2, x);
        self.springs(s, beats(3.0));
        self.looks_in(s, beats(3.2).max(there), 1.4);
        self.swings(s, beats(3.6).max(there + 0.3), beats(0.9), OPEN);
        let c = door(self.sp, self.n);
        self.hand(s, beats(5.4), 0.7, gloves::wrist([c.x - 0.10, c.y + 0.02, c.z - 0.46], [0.0, -0.55, 0.83], [0.0, 0.83, 0.55]), Ease::Soft, [0.0; 3]);
        self.w.g.shape(s, beats(5.0), 0.4, &hands::SAUCER, Ease::Soft);
        self.victim(s, beats(6.0), "looked at");
        self.looks_at_them(s, beats(7.4), 1.0);
        talks(s, beats(7.6), Voice::Head, "that is all");
        self.looks_in(s, beats(8.9), 0.9);
        self.swings(s, beats(9.0), beats(0.8), 0.0) + 0.2
    }
    /// Off its table, along the rail, and behind its door; and the lamp over that goes from the one colour to the other.
    fn comes_in(&mut self, s: &mut Score) -> f32 {
        if self.size == Size::Goes { return self.comes_up(s); }
        let (x0, over) = self.on_the_table();
        let (_, q, table) = x0.to_scale_rotation_translation();
        self.i = s.making(Spot::At(table), q);
        let end = self.along(s, 0.0, self.m * RUNS);
        self.head(s, end, 1.4, V(self.m * 4.10, 2.95, -0.92), table, Ease::Soft);
        let mut h = self.w.h;
        let has = (end + 0.45).max(beats(2.2));
        // ---- in between two of the ribs, from above; and out with it
        self.w.g.shape(s, 0.8, 0.6, &hands::WIDE, Ease::Soft);
        self.w.g.goes(s, &mut h, Affine3A::from_translation(V(0.0, 0.34, 0.0)) * over, has - 0.35, 1.3, Ease::Soft, [0.0; 3]);
        self.w.g.goes(s, &mut h, over, has, 0.33, Ease::Oil, [0.0; 3]);
        self.w.g.shape(s, has - 0.06, 0.2, &hands::claw(0.08), Ease::Out);
        self.w.g.takes(s, self.i, over.inverse() * x0, has);
        self.w.g.goes(s, &mut h, Affine3A::from_translation(V(0.0, 0.52, -0.10)) * over, has + 0.55, 0.5, Ease::Soft, [0.0; 3]);
        // (on the way it comes to lie in the glove as it ought to)
        let (_, q, p) = self.held.lies.to_scale_rotation_translation();
        s.lay(self.i, has + 0.55, 0.55, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
        self.w.g.shape(s, has + 0.60, 0.4, &self.held.shut, Ease::Soft);
        self.w.h = h;
        talks(s, has - 0.6, Voice::Head, "in you go");
        if self.size == Size::Large { return self.on_to_a_stand(s, has); }
        // ---- along to its door, which is open by then
        let to = lies(self.sp, self.kind, self.n as u16);
        let c = door(self.sp, self.n);
        self.springs(s, beats(3.6));
        let d = self.id(&format!("door{}", self.n));
        s.go(d, Dof::RY, beats(3.6) + 0.32, 0.7, OPEN, Ease::Soft);
        let x = self.at_door();
        let there = self.along(s, has + 0.35, x);
        let before = beats(5.2).max(there + 0.15);
        let mut h = self.w.h;
        self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_rotation_translation(self.held.up, c + V(0.0, 0.02, -0.50)), before, before - has - 0.1, Ease::Soft, [0.0, 0.25, -0.15]);
        self.w.h = h;
        self.looks_in(s, before + 0.2, 1.2);
        // ---- it is turned as it is going to lie; and in
        let into = |z: f32| gloves::wrist((c + V(0.0, 0.05, z)).into(), [0.0, -0.16, 0.98], [0.0, -0.98, -0.16]);
        let (_, q, p) = (into(0.13).inverse() * to).to_scale_rotation_translation();
        s.lay(self.i, before, 0.45, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
        self.hand(s, before + 0.45, 0.42, into(-0.52), Ease::Soft, [0.0; 3]);
        let lain = before + 1.05;
        self.hand(s, lain, 0.6, into(0.13), Ease::Oil, [0.0; 3]);
        let (_, q, p) = to.to_scale_rotation_translation();
        s.lay(self.i, lain, 0.03, Spot::At(p), q, Ease::Line, [0.0; 3]);
        s.sound(lain, "arm.mill.paper", Spot::At(p), 0.4, 0.9);
        s.deed(lain, Deed::Serve(8));
        self.w.g.shape(s, lain + 0.05, 0.3, &hands::WIDE, Ease::Soft);
        self.victim(s, lain + 0.7, "behind a door");
        self.hand(s, lain + 0.6, 0.55, into(-0.40), Ease::Soft, [0.0; 3]);
        let shut = self.swings(s, lain + 1.35, 0.75, 0.0);
        // ---- one finger, and it is green
        let q = c + V(0.0, STEP[1] * 0.5, -0.04);
        self.w.g.shape(s, shut + 0.1, 0.3, &hands::POINTS, Ease::Soft);
        self.hand(s, shut + 0.55, 0.45, gloves::wrist((q + V(0.05, -0.20, -0.20)).into(), [-0.1, 0.70, 0.70], [0.0, -0.70, 0.70]), Ease::Soft, [0.0; 3]);
        self.tells(s, shut + 0.62, 180.0);
        self.hand(s, shut + 0.72, 0.12, gloves::wrist((q + V(0.05, -0.17, -0.18)).into(), [-0.1, 0.70, 0.70], [0.0, -0.70, 0.70]), Ease::Hit, [0.0; 3]);
        shut + 0.95
    }
    /// How it lies on a table that hangs there, and how the glove has hold of it from above.
    fn on_the_table(&self) -> (Affine3A, Affine3A) {
        let (at, turn) = gloves::on_cloth(self.kind);
        let x = Affine3A::from_rotation_translation(turn, stop(self.sp) + Vec3::from(at));
        let c = x.translation + glam::Vec3A::from(turn * V(0.0, if self.held.low + self.held.high > 0.3 { -0.20 } else { -0.04 }, 0.0));
        (x, gloves::wrist([c.x - self.m * 0.05, c.y + 0.20, c.z + 0.05], [self.m * 0.20, -0.97, 0.0], [0.0, 0.0, -1.0]))
    }
    /// What is large is stood in the window.
    fn on_to_a_stand(&mut self, s: &mut Score, has: f32) -> f32 {
        let k = self.n - 24;
        let to = lies(self.sp, self.kind, self.n as u16);
        let (_, _, at) = place(self.sp, self.n as u16).to_scale_rotation_translation();
        let there = self.along(s, has + 0.35, (at.x - self.m * 0.2).clamp(-RUNS, RUNS));
        let mut h = self.w.h;
        let high = 0.62;
        self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_rotation_translation(self.held.up, V(at.x + self.m * 0.4, high + self.held.low, -1.80)), there.max(beats(6.0)), beats(3.0), Ease::Soft, [0.0, 0.1, 0.0]);
        let t = there.max(beats(6.0)) + beats(1.4);
        self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_translation(Vec3::Y * 0.05) * to, t, beats(1.4), Ease::Soft, [0.0; 3]);
        self.w.g.brings(s, &mut h, self.held.lies, to, t + 0.25, 0.25, Ease::Oil, [0.0; 3]);
        self.w.h = h;
        let (_, q, p) = to.to_scale_rotation_translation();
        s.lay(self.i, t + 0.25, 0.03, Spot::At(p), q, Ease::Line, [0.0; 3]);
        s.sound(t + 0.25, "arm.mill.set", Spot::On(self.id(&format!("stand{k}")), Vec3::ZERO), 0.5, 0.9);
        s.deed(t + 0.3, Deed::Serve(8));
        self.w.g.shape(s, t + 0.3, 0.3, &hands::WIDE, Ease::Soft);
        self.head(s, t + 0.6, 1.4, V(at.x + self.m * 0.30, 2.95, -1.0), V(at.x, 1.2, at.z), Ease::Soft);
        self.victim(s, t + 1.0, "in the window");
        t + 1.4
    }
    /// Whoever has feet comes along the front of it, up on to a stand that has been let down for them; and is lifted into the light.
    fn comes_up(&mut self, s: &mut Score) -> f32 {
        let (_, turn, at) = place(self.sp, self.n as u16).to_scale_rotation_translation();
        let low = at - Vec3::Y * STAND[1];
        let b = self.id(&format!("stand{}", self.n - 24));
        s.mine(b);
        s.go(b, Dof::Y, 0.0, beats(1.4), -STAND[1] - 0.012, Ease::Oil);
        let start = V(self.m * 4.6, 0.0, -1.90);
        let face = |d: Vec3| Quat::from_rotation_y((-d.x).atan2(-d.z));
        let g = gait(self.kind);
        let gate = V(at.x + self.m * 0.25, 0.0, -1.72);
        s.goes(0, 0.0, 0.0, g, self.j.tall, Spot::At(start), face(gate - start), Ease::Line);
        s.fight(0, 0.0, 0.1, if self.j.awake { 0.15 } else { 0.0 });
        let t = beats(5.4);
        s.paces(0, 0.0, 0.3, (gate - start).length() / t);
        s.goes(0, 0.0, t, g, self.j.tall, Spot::At(gate), face(gate - start), Ease::Line);
        s.goes(0, t, beats(1.3), g, self.j.tall, Spot::At(low), face(low - gate), Ease::Soft);
        s.paces(0, t + beats(1.1), 0.4, 0.0);
        let up = t + beats(1.6);
        s.goes(0, up, beats(0.8), g, self.j.tall, Spot::At(low), turn, Ease::Soft);
        s.go(b, Dof::Y, up + beats(0.9), beats(1.5), 0.0, Ease::Oil);
        s.goes(0, up + beats(0.9), beats(1.5), g, self.j.tall, Spot::At(at), turn, Ease::Oil);
        s.hum_to(up + beats(0.9), beats(1.5), "arm.on.mill.ram", Spot::At(at), [0.35, 0.35], [0.8, 1.1]);
        s.deed(up + beats(2.4), Deed::Serve(8));
        let there = self.along(s, 0.6, (at.x - self.m * 0.1).clamp(-RUNS, RUNS));
        self.head(s, there + 1.0, 1.6, V(at.x + self.m * 0.35, 2.95, -1.02), V(at.x, 0.9, -0.9), Ease::Soft);
        talks(s, beats(2.0), Voice::Head, "in you go");
        self.victim(s, up + beats(2.6), "in the window");
        up + beats(3.2)
    }
    /// It is four, or nobody has come for a fortnight and a day: it is taken out from where it is, and back to a table.
    fn goes_round(&mut self, s: &mut Score) -> f32 {
        self.is_there(s);
        talks(s, 0.3, Voice::Head, "nobody has come");
        if self.size == Size::Goes {
            let b = self.id(&format!("stand{}", self.n - 24));
            s.mine(b);
            let (_, turn, at) = place(self.sp, self.n as u16).to_scale_rotation_translation();
            let low = at - Vec3::Y * STAND[1];
            s.go(b, Dof::Y, beats(1.0), beats(1.4), -STAND[1] - 0.012, Ease::Oil);
            s.goes(0, beats(1.0), beats(1.4), gait(self.kind), self.j.tall, Spot::At(low), turn, Ease::Oil);
            let to = V(self.m * 4.6, 0.0, -1.90);
            self.walks(s, beats(2.6), beats(6.6), low, V(at.x, 0.0, -1.60), to, V(self.m * 6.0, 1.2, -1.0));
            self.victim(s, beats(3.2), "again");
            s.go(b, Dof::Y, beats(7.6), beats(1.6), 0.0, Ease::Oil);
            s.deed(beats(9.2), Deed::Out(0, 0));
            return beats(9.6);
        }
        let (table, over) = self.on_the_table();
        let mut has = beats(3.4);
        if self.size == Size::Small {
            self.tells(s, beats(0.9), 360.0);
            self.springs(s, beats(1.0));
            let x = self.at_door();
            let there = self.along(s, 0.2, x);
            self.looks_in(s, there + 0.4, 1.2);
            let open = self.swings(s, beats(1.7).max(there + 0.2), beats(0.7), OPEN);
            let c = door(self.sp, self.n);
            let into = |z: f32| gloves::wrist((c + V(0.0, 0.05, z)).into(), [0.0, -0.16, 0.98], [0.0, -0.98, -0.16]);
            has = has.max(open + 0.8);
            self.w.g.shape(s, open + 0.05, 0.3, &hands::WIDE, Ease::Soft);
            self.hand(s, open + 0.35, 0.35, into(-0.30), Ease::Soft, [0.0; 3]);
            self.hand(s, has, 0.45, into(0.13), Ease::Oil, [0.0; 3]);
            self.w.g.takes(s, self.i, into(0.13).inverse() * lies(self.sp, self.kind, self.n as u16), has);
            self.w.g.shape(s, has - 0.08, 0.2, &self.held.shut, Ease::Soft);
            self.victim(s, has + 0.4, "again");
            self.hand(s, has + 0.6, 0.6, into(-0.52), Ease::Oil, [0.0; 3]);
            let (_, q, p) = self.held.lies.to_scale_rotation_translation();
            s.lay(self.i, has + 0.6, 0.45, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
            let d = self.id(&format!("door{}", self.n));
            s.go(d, Dof::RY, has + 1.6, 0.7, 0.0, Ease::Soft);
            s.sound(has + 2.3, "arm.mill.latch", Spot::At(c), 0.5, 1.0);
            s.shown(self.id("lining"), has + 2.35, 0.05, false);
            s.lamp(lamp(self.w.rig, "lining"), has + 2.1, 0.2, 0.0);
        } else {
            let x0 = lies(self.sp, self.kind, self.n as u16);
            let at = place(self.sp, self.n as u16).translation;
            self.along(s, 0.2, (at.x - self.m * 0.2).clamp(-RUNS, RUNS));
            let mut h = self.w.h;
            self.w.g.shape(s, 0.8, 0.5, &hands::WIDE, Ease::Soft);
            self.w.g.goes(s, &mut h, x0 * self.held.lies.inverse(), has, 1.6, Ease::Soft, [0.0, 0.1, -0.1]);
            self.w.g.shape(s, has - 0.08, 0.2, &self.held.shut, Ease::Out);
            self.w.g.takes(s, self.i, self.held.lies, has);
            self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_rotation_translation(self.held.up, V(at.x + self.m * 0.2, 0.62 + self.held.low, -1.80)), has + beats(1.4), beats(1.4), Ease::Soft, [0.0; 3]);
            self.w.h = h;
            self.victim(s, has + 0.4, "again");
        }
        let end = self.along(s, has + 1.3, self.m * RUNS);
        self.head(s, end, 1.6, V(self.m * 4.10, 2.95, -0.92), table.translation.into(), Ease::Soft);
        let t = beats(8.6).max(end + 0.5);
        let mut h = self.w.h;
        // (it is turned in the hand as it is going to lie, and let down between two ribs)
        let (_, q, p) = (over.inverse() * table).to_scale_rotation_translation();
        s.lay(self.i, t - 1.3, 0.55, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
        self.w.g.shape(s, t - 1.3, 0.5, &hands::claw(0.08), Ease::Soft);
        self.w.g.goes(s, &mut h, Affine3A::from_translation(V(0.0, 0.42, 0.0)) * over, t - 0.45, t - has - 1.6, Ease::Soft, [0.0, 0.2, -0.2]);
        self.w.g.goes(s, &mut h, over, t, 0.42, Ease::Oil, [0.0; 3]);
        self.w.h = h;
        let (_, q, p) = table.to_scale_rotation_translation();
        s.lay(self.i, t, 0.03, Spot::At(p), q, Ease::Line, [0.0; 3]);
        s.deed(t + 0.05, Deed::Out(self.i, 0));
        s.size(self.i, t + 0.10, 0.04, 0.0, Ease::Line);
        self.w.g.shape(s, t + 0.05, 0.3, &hands::WIDE, Ease::Soft);
        t + 0.6
    }
    /// *Not that half.* The third pin finds paper. She does not say that somebody has lied.
    fn wrong(&mut self, s: &mut Score) -> f32 {
        let rig = self.w.rig;
        let t = self.halves(s, false);
        let (you, hers) = (self.id("half.you"), self.id("half.her"));
        let b = V(self.m * BOARD[0], BOARD[1] + 0.012, BOARD[2]);
        self.pins_down(s, t + 0.2);
        // ---- she looks from the one to the other, and up
        self.looks_at_them(s, t + 1.1, 0.8);
        talks(s, beats(6.0).max(t + 0.5), Voice::Head, "something else");
        let q = beats(6.4).max(t + 1.0);
        s.rides(rig, hers, q - 0.4, 0.35, Spot::At(b + V(-0.05, 0.0, 0.02)), Quat::from_rotation_y(-0.10), Ease::Soft, [0.0; 3]);
        // ---- and with one finger one has it back, over the edge
        self.w.g.shape(s, q - 0.6, 0.3, &hands::POINTS, Ease::Soft);
        let on = |o: Vec3| gloves::wrist((b + V(0.075, 0.012, 0.0) + o + V(0.0, 0.115, 0.165)).into(), [0.0, -0.57, -0.82], [0.0, -0.82, 0.57]);
        self.hand(s, q, 0.6, on(Vec3::ZERO), Ease::Soft, [0.0, 0.03, 0.0]);
        let edge = V(0.10, 0.0, COUNTER[2] - 0.33 - b.z);
        self.hand(s, q + 1.0, 0.95, on(edge), Ease::Oil, [0.0; 3]);
        s.rides(rig, you, q + 0.05, 0.95, Spot::At(b + V(0.0, -0.040, 0.0) + edge), Quat::from_rotation_y(0.2), Ease::Oil, [0.0; 3]);
        s.hum(q + 0.05, 0.9, "arm.on.mill.brush", Spot::At(b), 0.18, 1.2);
        s.deed(q + 1.0, Deed::Wrong(1));
        if s.dice.chance(0.6) { talks(s, q + 2.0, Voice::Watcher, "saw that"); }
        q + 1.6
    }
    /// *You are late.* They fit; the door opens; and there is only newspaper. One finger says where it is now, and until when.
    fn late(&mut self, s: &mut Score) -> f32 {
        self.halves(s, true);
        let small = self.size == Size::Small;
        if !small { self.n %= 24; self.size = Size::Small; let c = door(self.sp, self.n) - door(self.sp, 0); let b = self.id("lining"); s.set(b, Dof::X, c.x); s.set(b, Dof::Y, c.y); s.mine(self.id(&format!("door{}", self.n))); s.mine(self.id(&format!("tell{}", self.n))); }
        self.tells(s, beats(5.8), 360.0);
        self.springs(s, beats(5.9));
        self.pins_down(s, beats(6.6));
        let x = self.at_door();
        let there = self.along(s, beats(5.6), x);
        self.looks_in(s, there + 0.2, 1.1);
        let open = self.swings(s, beats(7.0).max(there + 0.2), beats(0.7), OPEN);
        // (a hand goes in, and round, and comes out with nothing in it)
        let c = door(self.sp, self.n);
        self.w.g.shape(s, open + 0.05, 0.3, &hands::FLAT, Ease::Soft);
        self.hand(s, open + 0.7, 0.65, gloves::wrist([c.x - 0.05, c.y - 0.05, c.z + 0.16], [0.0, -0.10, 0.99], [0.0, -0.99, -0.10]), Ease::Soft, [0.0; 3]);
        self.hand(s, open + 1.4, 0.6, gloves::wrist([c.x, c.y + 0.02, c.z - 0.50], [0.0, -0.40, -0.90], [0.0, 0.90, -0.40]), Ease::Soft, [0.0; 3]);
        let t = open + 1.5;
        self.looks_at_them(s, t, 1.0);
        talks(s, t - 0.2, Voice::Head, "until four");
        // ---- there; and that late it is
        let stand = V(self.m * WINDOW, 1.2, -0.4);
        self.along(s, t + 0.3, self.m * 0.35);
        self.w.g.shape(s, t + 0.2, 0.4, &hands::POINTS, Ease::Soft);
        self.hand(s, t + 1.5, 1.2, gloves::wrist([self.m * -0.55, 2.05, -1.30], [-self.m * 0.86, -0.40, 0.20], [-self.m * 0.2, 0.2, 0.95]), Ease::Soft, [0.0; 3]);
        self.head(s, t + 1.8, 1.0, V(self.m * 0.30, 2.80, -1.0), stand, Ease::Soft);
        let k = t + 2.6;
        self.hand(s, k + 0.8, 0.8, gloves::wrist([self.m * -0.75, 2.72, -1.42], [-self.m * 0.82, 0.56, 0.0], [-self.m * 0.2, -0.3, 0.92]), Ease::Soft, [0.0; 3]);
        s.deed(k, Deed::Serve(0));
        talks(s, k + 0.6, Voice::Watcher, "late for it");
        let q = self.along(s, k + 1.3, x);
        self.looks_in(s, q, 1.0);
        self.swings(s, q + 0.25, 0.7, 0.0) + 0.2
    }
    /// *No half at all.* Five coins, and somebody who has seen it. Then it is asked itself; and it may take its time over that.
    fn lost(&mut self, s: &mut Score) -> f32 {
        self.is_there(s);
        let rig = self.w.rig;
        talks(s, 0.35, Voice::Head, "no half");
        self.looks_at_them(s, beats(1.0), 1.0);
        let from = self.hands_of();
        for i in 0..5 {
            let b = self.id(&format!("coin{i}"));
            let t = beats(1.8 + 0.5 * i as f32);
            s.rides(rig, b, 0.0, 0.0, Spot::At(from), Quat::from_rotation_x(1.2), Ease::Line, [0.0; 3]);
            s.shown(b, t - 0.30, 0.05, true);
            s.returns(rig, b, t - 0.25, 0.42, Ease::Drop, [0.0, 0.10, 0.0]);
            s.sound(t + 0.16, "arm.mill.coin", Spot::On(b, Vec3::ZERO), 0.5, 0.95 + 0.04 * i as f32);
        }
        self.w.g.shape(s, beats(3.6), 0.4, &hands::FLAT, Ease::Soft);
        talks(s, beats(4.4), Voice::Watcher, "bears witness");
        // (she counts them with a finger)
        let c = V(self.m * COUNTER[0] - self.m * 1.02, TOP + 0.02, COUNTER[2] - 0.10);
        self.w.g.shape(s, beats(3.4), 0.3, &hands::POINTS, Ease::Soft);
        for i in 0..5 { let p = c + V(0.15 - 0.075 * i as f32, 0.0, 0.0); self.hand(s, beats(4.8) + 0.24 * i as f32, 0.22, gloves::wrist((p + V(0.0, 0.13, 0.165)).into(), [0.0, -0.57, -0.82], [0.0, -0.82, 0.57]), Ease::Hit, [0.0, 0.03, 0.0]); s.sound(beats(4.8) + 0.24 * i as f32, "arm.mill.tap", Spot::At(p), 0.2, 1.3); }
        self.fetched(s, beats(7.0), beats(13.0));
        // ---- held up, so that everybody can see it: and everybody can hear it
        let big = self.size == Size::Small;
        let up = Affine3A::from_translation(V(0.0, 0.42, -0.16)) * self.shown_at(180.0);
        if big { let mut h = self.w.h; self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_translation(V(0.0, 0.30, -0.10)) * self.shown_at(90.0), beats(14.0), beats(0.9), Ease::Soft, [0.0; 3]); self.w.g.brings(s, &mut h, self.held.lies, up, beats(15.0), beats(1.0), Ease::Soft, [0.0; 3]); self.w.h = h; }
        let e = self.eyes_of();
        let it = if big { self.before_them() + V(0.0, 0.42, -0.16) } else { V(e.x - self.m * 0.8, 1.2, -1.86) };
        let up_here = self.beside() + V(0.0, 0.16, 0.0);
        self.head(s, beats(14.6), 1.2, up_here, it, Ease::Soft);
        talks(s, beats(15.2), Voice::Head, "is that the one");
        s.deed(beats(15.3), Deed::Ask);
        self.looks_at_them(s, beats(18.0), 1.3);
        self.head(s, beats(21.0), 1.2, up_here, it, Ease::Soft);
        // (it goes by whether it likes them; and whoever does not is in no hurry)
        let no = self.j.awake && self.j.mind.there && self.j.mind.glad < -0.3 || self.j.awake && !self.j.mind.there && self.j.fight > 0.78;
        s.cue(beats(20.0), What::Dread(0.2));
        if !self.j.awake {
            talks(s, beats(20.0), Voice::Head, "it says nothing");
            self.handed(s, beats(27.0));
            return self.shut_after(s, beats(28.4)).max(beats(31.0));
        }
        if !no {
            let t = beats(s.dice.range(19.0, 24.0));
            self.victim(s, t, "it is them");
            self.handed(s, beats(27.0));
            return self.shut_after(s, beats(28.4)).max(beats(31.0));
        }
        self.victim(s, beats(27.0), "never seen");
        s.deed(beats(27.4), Deed::Wrong(4));
        talks(s, beats(28.4), Voice::Watcher, "heard that");
        talks(s, beats(29.4), Voice::Head, "you heard");
        self.looks_at_them(s, beats(28.6), 0.9);
        if !big { return beats(31.0); }
        // ---- back it goes, and the lamp is green again
        let x = self.at_door();
        let there = self.along(s, beats(29.6), x);
        let c = door(self.sp, self.n);
        let into = |z: f32| gloves::wrist((c + V(0.0, 0.05, z)).into(), [0.0, -0.16, 0.98], [0.0, -0.98, -0.16]);
        let to = lies(self.sp, self.kind, self.n as u16);
        let (_, q, p) = (into(0.13).inverse() * to).to_scale_rotation_translation();
        let before = there.max(beats(31.0)) + 0.2;
        s.lay(self.i, before - 0.45, 0.45, Spot::On(self.w.g.tool, p), q, Ease::Soft, [0.0; 3]);
        self.hand(s, before, before - beats(29.4), into(-0.52), Ease::Soft, [0.0, 0.1, -0.1]);
        self.hand(s, before + 0.6, 0.6, into(0.13), Ease::Oil, [0.0; 3]);
        let (_, q, p) = to.to_scale_rotation_translation();
        s.lay(self.i, before + 0.6, 0.03, Spot::At(p), q, Ease::Line, [0.0; 3]);
        self.w.g.shape(s, before + 0.65, 0.25, &hands::WIDE, Ease::Soft);
        self.looks_in(s, before + 0.3, 1.0);
        self.hand(s, before + 1.1, 0.45, into(-0.40), Ease::Soft, [0.0; 3]);
        let shut = self.swings(s, before + 1.75, 0.7, 0.0);
        self.tells(s, shut + 0.05, 540.0);
        shut + 0.3
    }
    /// *Take her out of it.* On to the tray; and a door opens that has no number.
    fn back(&mut self, s: &mut Score) -> f32 {
        let rig = self.w.rig;
        let from = self.hands_of();
        let x = self.at_counter();
        self.along(s, 0.15, x);
        self.looks_at_them(s, beats(1.0), 1.0);
        talks(s, 0.4, Voice::Head, "out of it");
        let goes = self.size == Size::Goes;
        let blank = self.id("blank");
        let (rails, tray) = (self.id("rails"), self.id("tray"));
        let on_tray = V(self.m * TRAY[0], TRAY[1] + 0.012, TRAY[2]);
        let lie = self.held.low + self.held.high > 0.62;
        let to = if lie { Affine3A::from_translation(on_tray + V(0.0, 0.07, self.held.high - 0.30)) * Affine3A::from_rotation_x(-FRAC_PI_2) * Affine3A::from_quat(self.held.up) } else { Affine3A::from_translation(on_tray + V(0.0, self.held.low, 0.0)) * Affine3A::from_quat(self.held.up) };
        let down = beats(9.0);
        if goes || self.size == Size::Large {
            // (what is too large for a tray goes in by itself, or is pushed: round the end of the counter; and the tray has gone aside by then)
            let start = V((self.j.at.x - self.m * 0.7).clamp(-2.6, 3.0), 0.0, -1.95);
            let (corner, end) = (V(self.m * 3.52, 0.0, -1.90), V(self.m * TRAY[0], 0.0, -0.95));
            let (a, b) = ((corner - start).length(), (end - corner).length());
            let there = beats(4.4) * a / (a + b);
            s.go(rails, Dof::X, beats(9.6), beats(1.6), -self.m * 0.98, Ease::Oil);
            s.hum_to(beats(9.6), beats(1.6), "arm.on.mill.rollers", Spot::On(tray, Vec3::ZERO), [0.35, 0.25], [0.9, 1.1]);
            let face = |d: Vec3| Quat::from_rotation_y((-d.x).atan2(-d.z));
            if goes {
                let g = gait(self.kind);
                s.goes(0, 0.0, 0.0, g, self.j.tall, Spot::At(start), Quat::IDENTITY, Ease::Line);
                s.fight(0, 0.0, 0.1, if self.j.awake { 0.15 } else { 0.0 });
                s.paces(0, beats(4.0), 0.4, (a + b) / beats(4.4));
                s.goes(0, beats(4.0), 0.5, g, self.j.tall, Spot::At(start), face(corner - start), Ease::Soft);
                s.goes(0, beats(4.0) + 0.5, there, g, self.j.tall, Spot::At(corner), face(corner - start), Ease::Line);
                s.goes(0, beats(4.0) + 0.5 + there, beats(4.4) - there, g, self.j.tall, Spot::At(end), face(end - corner), Ease::Line);
                s.paces(0, beats(8.6), 0.4, 0.0);
                s.goes(0, beats(8.9), 0.6, g, self.j.tall, Spot::At(end), Quat::from_rotation_y(PI), Ease::Soft);
            } else {
                let x = |v: Vec3| Affine3A::from_translation(v + V(0.0, 0.04 + self.held.low, 0.0)) * Affine3A::from_quat(self.held.up);
                let (_, q, p) = x(start).to_scale_rotation_translation();
                self.i = s.making(Spot::At(p), q);
                let mut h = self.w.h;
                self.w.g.shape(s, beats(1.0), 0.4, &hands::WIDE, Ease::Soft);
                self.w.g.goes(s, &mut h, x(start) * self.held.lies.inverse(), beats(3.4), beats(1.8), Ease::Soft, [0.0, 0.1, 0.0]);
                self.w.g.shape(s, beats(3.3), 0.2, &self.held.shut, Ease::Out);
                self.w.g.takes(s, self.i, self.held.lies, beats(3.4));
                self.w.g.brings(s, &mut h, self.held.lies, x(corner), beats(4.6) + there, there, Ease::Soft, [0.0; 3]);
                self.w.g.brings(s, &mut h, self.held.lies, x(end), down, beats(4.4) - there, Ease::Oil, [0.0; 3]);
                self.w.h = h;
            }
        } else {
            let there = Affine3A::from_rotation_translation(self.held.up, from);
            self.i = s.making(Spot::At(from), self.held.up);
            let mut h = self.w.h;
            self.w.g.shape(s, beats(0.8), 0.4, &hands::WIDE, Ease::Soft);
            self.w.g.goes(s, &mut h, there * self.held.lies.inverse() * Affine3A::from_translation(V(0.0, 0.14, 0.05)), beats(2.2), beats(1.4), Ease::Soft, [0.0; 3]);
            self.w.g.goes(s, &mut h, there * self.held.lies.inverse(), beats(2.7), beats(0.5), Ease::Stalk, [0.0; 3]);
            self.w.g.shape(s, beats(2.6), 0.2, &self.held.shut, Ease::Out);
            self.w.g.takes(s, self.i, self.held.lies, beats(2.7));
            // ---- once in the light: who is that?
            self.w.g.brings(s, &mut h, self.held.lies, self.shown_at(0.0), beats(4.2), beats(1.4), Ease::Soft, [0.0; 3]);
            self.w.g.brings(s, &mut h, self.held.lies, self.shown_at(120.0), beats(5.2), beats(1.0), Ease::Soft, [0.0; 3]);
            self.w.g.brings(s, &mut h, self.held.lies, Affine3A::from_translation(Vec3::Y * 0.10) * to, down - 0.35, beats(3.0), Ease::Soft, [0.0, 0.12, -0.20]);
            self.w.g.brings(s, &mut h, self.held.lies, to, down, 0.35, Ease::Oil, [0.0; 3]);
            self.w.h = h;
            let (_, q, p) = (Affine3A::from_translation(-Vec3::from(TRAY) * V(self.m, 1.0, 1.0)) * to).to_scale_rotation_translation();
            s.lay(self.i, down, 0.04, Spot::On(tray, p), q, Ease::Line, [0.0; 3]);
            s.sound(down, "arm.mill.set", Spot::At(on_tray), 0.5, 1.2);
            self.w.g.shape(s, down + 0.08, 0.3, &hands::WIDE, Ease::Soft);
        }
        self.head(s, beats(4.4), 1.4, self.beside(), self.before_them(), Ease::Soft);
        self.victim(s, beats(5.4), "out of it");
        self.along(s, beats(6.2), self.m * (TRAY[0] - 0.62));
        self.head(s, down + 0.4, 1.6, V(self.m * 3.05, 1.96, 0.12), on_tray + V(0.0, 0.10, -0.1), Ease::Soft);
        talks(s, down + 0.5, Voice::Head, "not long");
        // ---- the door without a number: heavy, and on a chain of its own
        let open = beats(12.0);
        let on_it = |z: f32| gloves::wrist([self.m * TRAY[0] - 0.27, PUSH, z], [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]);
        let (shut_in, pushed) = (on_it(0.50), on_it(0.66));
        self.hand(s, open - 0.1, beats(1.6), shut_in, Ease::Soft, [0.0, 0.1, -0.1]);
        self.w.g.shape(s, open - 0.4, 0.3, &hands::claw(0.05), Ease::Out);
        s.sound(open, "arm.mill.door_steel", Spot::On(blank, Vec3::ZERO), 0.6, 1.1);
        // (she gives it a push, and it goes on by itself)
        self.hand(s, open + 0.40, 0.35, pushed, Ease::Soft, [0.0; 3]);
        s.go(blank, Dof::RY, open + 0.05, beats(1.4), 86.0, Ease::Oil);
        s.sound(open + 0.30, "arm.mill.chain", Spot::On(blank, V(-0.3, 0.7, 0.0)), 0.40, 0.8);
        self.hand(s, open + beats(1.3), beats(1.2), gloves::wrist([self.m * TRAY[0] + 0.42, PUSH + 0.02, 0.06], [0.0, -0.50, 0.86], [0.8, -0.4, 0.0]), Ease::Oil, [0.0, 0.0, -0.15]);
        self.victim(s, open + beats(1.6), "the dark");
        let gone = beats(17.0);
        if goes || self.size == Size::Large {
            if goes {
                s.paces(0, beats(14.6), 0.4, 0.55);
                s.goes(0, beats(14.6), beats(2.4), gait(self.kind), self.j.tall, Spot::At(V(self.m * TRAY[0], 0.0, 1.10)), Quat::from_rotation_y(PI), Ease::Soft);
                // (and on, to where nobody sees it any more)
                s.goes(0, gone, 0.9, gait(self.kind), self.j.tall, Spot::At(V(self.m * TRAY[0], 0.0, 2.60)), Quat::from_rotation_y(PI), Ease::Line);
                s.paces(0, gone + 0.7, 0.3, 0.0);
            } else {
                let mut h = self.w.h;
                let q = Affine3A::from_translation(V(self.m * TRAY[0], 0.04 + self.held.low, 1.10)) * Affine3A::from_quat(self.held.up);
                let (_, turn, p) = q.to_scale_rotation_translation();
                self.w.g.shape(s, beats(14.4), 0.3, &hands::FLAT, Ease::Soft);
                self.w.g.goes(s, &mut h, gloves::wrist([self.m * TRAY[0], 1.05, -0.60], [0.0, 0.2, 0.98], [0.0, -0.98, 0.2]), beats(14.8), 0.6, Ease::Soft, [0.0; 3]);
                s.lay(self.i, beats(14.9), beats(2.0), Spot::At(p), turn, Ease::Oil, [0.0; 3]);
                s.lay(self.i, gone, 0.7, Spot::At(p + Vec3::Z * 1.5), turn, Ease::In, [0.0; 3]);
                self.w.h = h;
            }
            s.go(rails, Dof::X, beats(20.4), beats(1.6), 0.0, Ease::Oil);
        } else {
            self.w.g.shape(s, beats(14.4), 0.3, &hands::FLAT, Ease::Soft);
            self.hand(s, beats(14.8), 0.8, gloves::wrist([self.m * TRAY[0], TRAY[1] + 0.10, TRAY[2] - 0.40], [0.0, 0.3, 0.95], [0.0, -0.95, 0.3]), Ease::Soft, [0.0, 0.1, -0.1]);
            s.go(tray, Dof::Z, beats(14.9), beats(2.0), 0.86, Ease::Oil);
            s.hum_to(beats(14.9), beats(2.0), "arm.on.mill.rollers", Spot::On(tray, Vec3::ZERO), [0.35, 0.25], [1.1, 0.9]);
            self.hand(s, beats(16.0), beats(1.1), gloves::wrist([self.m * TRAY[0], TRAY[1] + 0.10, TRAY[2] + 0.02], [0.0, 0.3, 0.95], [0.0, -0.95, 0.3]), Ease::Oil, [0.0; 3]);
            // (in there something takes it off; and the tray comes out again with nothing on it)
            let (_, q, p) = (Affine3A::from_translation(V(0.0, -0.10, 1.40)) * to).to_scale_rotation_translation();
            s.lay(self.i, gone, 0.40, Spot::At(p), q, Ease::In, [0.0; 3]);
            s.go(tray, Dof::Z, gone + 0.30, beats(1.0), 0.0, Ease::Soft);
            s.hum_to(gone + 0.30, beats(1.0), "arm.on.mill.rollers", Spot::On(tray, Vec3::ZERO), [0.30, 0.30], [1.0, 1.2]);
        }
        s.deed(gone, if goes { Deed::Pass(1) } else { Deed::Out(self.i, 1) });
        if !goes { s.size(self.i, gone + 0.72, 0.05, 0.0, Ease::Line); }
        // ---- shut; and one fewer
        let shut = beats(19.5);
        self.w.g.shape(s, beats(17.2), 0.3, &hands::claw(0.05), Ease::Soft);
        self.hand(s, beats(17.9), beats(1.2), gloves::wrist([self.m * TRAY[0] + 0.42, PUSH + 0.02, 0.06], [0.0, -0.50, 0.86], [0.8, -0.4, 0.0]), Ease::Soft, [0.0, 0.0, -0.15]);
        s.go(blank, Dof::RY, beats(18.3), beats(1.2), 0.0, Ease::Oil);
        self.hand(s, shut, beats(1.4), shut_in, Ease::Oil, [0.0, 0.0, -0.12]);
        s.sound(shut, "arm.mill.door_steel", Spot::On(blank, Vec3::ZERO), 0.7, 0.9);
        s.cue(shut, What::Jolt(0.04));
        // (the hand lets go of it, and comes along when she goes back to the counter)
        self.w.g.shape(s, shut + 0.05, 0.3, &hands::WIDE, Ease::Soft);
        self.w.hand_home(s, shut + 0.15, 1.3);
        let one = self.id("wheel2");
        s.go(one, Dof::RX, beats(21.0), 0.30, -36.0, Ease::Notch(2));
        s.sound(beats(21.0) + 0.2, "arm.mill.index", Spot::On(one, Vec3::ZERO), 0.5, 1.1);
        s.go(one, Dof::RX, beats(33.0), 0.4, 0.0, Ease::Soft);
        self.head(s, beats(21.0), 1.3, V(self.m * 3.20, 2.40, -0.30), V(self.m * 3.88, 1.98, 0.70), Ease::Soft);
        // ---- and something in return: half of another ticket
        let you = self.id("half.you");
        let i = self.id("index");
        s.go(i, Dof::RX, beats(22.6), beats(1.2), -360.0, Ease::Snap);
        s.sound(beats(23.8), "arm.mill.index", Spot::On(i, Vec3::ZERO), 0.4, 1.0);
        let home = self.at_counter();
        self.along(s, beats(22.0), home);
        let card = Affine3A::from_translation(V(home + 0.075, CAR[1] + INDEX[1], CAR[2] + INDEX[2] - 0.225));
        s.rides(rig, you, 0.0, 0.0, Spot::At(card.translation.into()), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(you, beats(24.0), 0.05, true);
        let up = self.w.g.edge(V(0.085, 0.0, -0.046), V(0.0, -0.05, 1.0), V(0.0, -1.0, -0.05));
        let lies = self.w.g.edge(V(0.085, 0.0, 0.046), V(0.0, -0.30, -0.95), V(0.0, -0.95, 0.30));
        let mut h = self.w.h;
        self.w.g.fetches(s, rig, &mut h, you, up, card, beats(24.6), 1.5, V(0.0, 0.16, 0.0), [&hands::pinch(0.05), &hands::pinch(0.004)], "arm.mill.leaf");
        let (_, q, at) = lies.to_scale_rotation_translation();
        s.rides(rig, you, beats(24.8), 0.45, Spot::On(self.w.g.tool, at), q, Ease::Soft, [0.0; 3]);
        let edge = Affine3A::from_translation(V(self.hands_of().x, TOP + 0.012, COUNTER[2] - 0.20));
        self.w.g.leaves(s, rig, &mut h, you, lies, edge, beats(27.0), beats(1.8), V(0.0, 0.06, 0.12), &hands::pinch(0.05), "arm.mill.ticket");
        self.w.h = h;
        s.deed(beats(27.0), Deed::Serve(0));
        self.looks_at_them(s, beats(26.4), 1.6);
        talks(s, beats(27.4), Voice::Head, "in half an hour");
        if s.dice.chance(0.6) { talks(s, beats(29.6), Voice::Watcher, "saw that"); }
        beats(31.4)
    }
}
/// What whoever leaves by themselves goes on.
fn gait(kind: u8) -> Gait {
    match cradle::ware(kind) { "scout" => Gait::Rotors, "orderly" => Gait::Wheels, "post" => Gait::Legs, _ => Gait::Fours }
}
