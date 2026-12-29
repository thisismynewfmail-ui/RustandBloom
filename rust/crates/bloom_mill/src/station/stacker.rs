//! A wall going up out of cubes, with faces in it, held at either end between teeth as long as a forearm; and before it, astride, on four legs with knees, something tall that lays the
//! next one. (-47, the foundry; runs it: staff, whom they call the mason)
//!
//! It carries a cube on a tray between its legs, holds that before the gap, and shoves it home with the flat of a hand as large as a face: that is the last thing one sees of the day. Whoever
//! is fetched is drawn out with a rubber cup. Both happens from the front, as with a loose brick: so everybody can be had wherever they lie, and nobody else need be moved.
//!
//! `in`: the belt from the press and the rolls; `in.1`: the same place, from above (the forge). `out.0`: up with the hoist (Store, yard); `out.1`: the belt at the far end (furnace); `out.2`:
//! the belt over that (forge). [`place`]`(n)`: nine in a row, ten rows, in bond; `place(n | 128)`: the same, the face to the inside. The part `watch` is where all who are in the wall look
//! just now. `saddle`: where whoever runs it sits and rides along, if they like.

use super::cast::{hand, palm, Curl, Fingers, CLAW, FIST, FLAT, LOOSE, POINT};
use super::*;
use crate::arm::{Make as Look, Size, Tool};
use crate::body::Part;
use crate::dice::{mix, stir, Dice};
use crate::kit::{Id, BASE, F, P3};
use crate::phrases::Hands;
use crate::rig::{Reach, Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};
use std::f32::consts::TAU;

pub const MAKE: Make = Make {
    id: "stacker",
    name: "the mason",
    sort: Sort::Station,
    room: [9.0, 5.6, 6.4],
    options: &[
        Choice { id: "wall", name: "Lay", about: "In bond, faces outward: he likes company.", takes: takes::CUBE },
        Choice { id: "blind", name: "Face inward", about: "For complaints.", takes: takes::CUBE },
        Choice { id: "fetch", name: "Fetch a lot", about: "He asks the wall for it, and draws it out by the face.", takes: takes::NOTHING },
        Choice { id: "yard", name: "To the front", about: "Up on the hoist, where the street sees it.", takes: takes::NOTHING },
        Choice { id: "fire", name: "The oldest", about: "To the furnace.", takes: takes::NOTHING },
    ],
    build,
    habit,
    score,
    view: [2.4, 24.0, 6.0, 10.6],
};

// ------------------------------------------------------------------------------------------------ what is said

use Temper::*;
use Voice::{Staff, Victim, Watcher};
const fn l(who: Voice, about: &'static str, temper: Temper, text: &'static str) -> Line {
    Line { who, about, temper, text }
}
pub const LINES: &[Line] = &[
    // ---- on the belt, in the light
    l(Staff, "reads", Exact, "Number {no}. Fifty by fifty by fifty. Good corners."),
    l(Staff, "reads", Fond, "And who have we here? No, do not get up."),
    l(Staff, "reads", Sour, "{no}. Another one. The wall is no better for it, but it is higher."),
    l(Staff, "reads", Soft, "{no}. I am only reading it. I will not say it aloud again."),
    l(Staff, "reads", Keen, "{no}! I have been keeping a place for you since Tuesday."),
    l(Victim, "belt", Pleads, "Is this where I am unfolded? Somebody said there would be somebody."),
    l(Victim, "belt", Bargains, "I am heavier than my slip says. Weigh me again. Please, weigh me again."),
    l(Victim, "belt", Talks, "One belt, two belts, a table. It turns. That is a wall. That is not a wall."),
    l(Victim, "belt", Proud, "You will put me the right way up. I ask for nothing else."),
    l(Victim, "belt", Numb, "There is a hole in it. It is as large as I am."),
    // ---- on the way, past the others
    l(Watcher, "pass", Talks, "Good evening. Good evening. Do not look down, it only makes one count."),
    l(Watcher, "pass", Warns, "Tell him your name now. Afterwards he goes by the row."),
    l(Watcher, "pass", Numb, "That one still blinks."),
    l(Staff, "place", Exact, "Third from the left. A finger's breadth to either side."),
    l(Staff, "place", Fond, "This one I have kept for you. You will have neighbours. I asked them."),
    l(Staff, "place", Sour, "There. It is a hole. You are what goes into it."),
    l(Staff, "place", Keen, "Shall we say two metres ten? One sees the furnace from there."),
    // ---- the hand
    l(Victim, "hand", Pleads, "Not over the eyes. Please. Push where you like, but not over the eyes."),
    l(Victim, "hand", Fights, "I had hands. I had better hands than that."),
    l(Victim, "hand", Bargains, "Let me face the door. I would know who comes in. I would tell you."),
    l(Victim, "hand", Proud, "It smells of grease and of other people."),
    l(Staff, "turn", Exact, "It will not sit. A quarter round, then."),
    l(Staff, "turn", Sour, "There is always one who has to lie on their side."),
    l(Victim, "turn", Talks, "The floor is on the left now. That is all right. I can learn that."),
    l(Staff, "set", Exact, "Flush. Next."),
    l(Staff, "set", Fond, "There. Dry, and in company. Many have it worse who still have legs."),
    l(Staff, "set", Soft, "I have left the lamp on. Only for a little."),
    l(Victim, "set", Pleads, "How long is it for? He did not say how long it is for."),
    l(Victim, "set", Talks, "On my left somebody hums. On my right there is nobody yet."),
    l(Victim, "set", Numb, "One can see the whole hall from here."),
    l(Watcher, "new", Talks, "Move over. No, I know. It is only something one says."),
    l(Watcher, "new", Warns, "Do not lean on him. He is all that holds the corner."),
    l(Watcher, "new", Proud, "We do not cry on this side. It runs down to the first row."),
    l(Watcher, "lean", Warns, "It is leaning. Nobody breathe out."),
    // ---- the face to the inside
    l(Staff, "blind", Exact, "This one has complained. This one looks at the back."),
    l(Staff, "blind", Sour, "You wanted to speak to the wall? There it is."),
    l(Victim, "blind", Pleads, "There is nothing there. Turn me round. There is nothing there at all."),
    l(Victim, "blind", Fights, "I shall say it to whoever is next to me, then. I shall say it every day."),
    l(Staff, "knock", Exact, "It answers. That is the hollow kind."),
    l(Staff, "knock", Fond, "Three times. She has been counting how often I knock."),
    // ---- somebody is wanted
    l(Staff, "ask", Exact, "{no}. Has anybody seen {no}?"),
    l(Staff, "ask", Fond, "Children, who of you is {no}? I have put you all in such good order."),
    l(Watcher, "ask", Warns, "I am. No, I am. Whoever it is for, I am."),
    l(Watcher, "ask", Numb, "She stopped answering to that. Two down, one along."),
    l(Staff, "found", Exact, "Here. Between two that are not."),
    l(Victim, "drawn", Pleads, "Is it over? Has somebody asked for me? Who has asked for me?"),
    l(Victim, "drawn", Talks, "It is so wide out here. I had forgotten how wide it is."),
    l(Victim, "drawn", Numb, "Put me back. They will think that I went."),
    l(Watcher, "gap", Talks, "There is a draught."),
    l(Watcher, "gap", Pleads, "And me? It was the wrong one! You have taken the wrong one!"),
    l(Watcher, "gap", Numb, "I liked to look at the back of that one."),
    l(Staff, "yard", Exact, "Best side to the street. This is the best side."),
    l(Staff, "yard", Fond, "You will like it up there. There is weather."),
    l(Victim, "yard", Proud, "Wipe the other eye as well. If I am to be looked at."),
    l(Staff, "fire", Exact, "Whoever has lain longest. Nobody has answered here since the spring."),
    l(Staff, "fire", Soft, "Knock, knock. Say something. If you say something I will take another."),
    l(Victim, "fire", Numb, "It is getting warm. That is nice."),
    l(Watcher, "fire", Warns, "She did answer. He has not heard it."),
    // ---- to whoever comes to look
    l(Staff, "you", Exact, "You would go there. Fourth row. Fifty centimetres; it is always fifty."),
    l(Staff, "you", Fond, "Come a little nearer. I only want to see where you would sit well."),
    l(Staff, "you", Sour, "Say good evening. They do not get many who can leave again."),
    l(Watcher, "you", Warns, "Do not hold still. He measures whoever holds still."),
    l(Watcher, "you", Pleads, "Do you know me? Look properly. Nobody looks properly."),
];

// ------------------------------------------------------------------------------------------------ where everything is

const COLS: usize = 9;
const ROWS: usize = 10;
const PITCH: f32 = 0.53;
const HIGH: f32 = 0.51;
/// The middle of the bottom row; of the wall, along and across; and its front.
const FIRST: f32 = 0.41;
const MIDST: f32 = -0.20;
const WALL: f32 = 1.75;
const FRONT: f32 = 1.50;
const HALF: f32 = 0.25;
/// The two tables: where they come, and where they leave from; and how far out the belts begin.
const TABLE: P3 = [3.10, 0.62, -0.10];
const HOIST: P3 = [-3.10, 0.62, -0.10];
const AWAY: f32 = 4.45;
/// How high the tray is over the floor for the bottom row; where it is, and how far it comes back to a table or goes out to the wall.
const LOW: f32 = 0.16;
const TRAY: f32 = 1.0;
const TO_TABLE: f32 = -0.35;
const TO_WALL: f32 = 0.25;
const LEG: f32 = 1.05;
const RAILS: [f32; 2] = [-0.95, 1.15];
const WHEEL: f32 = 0.22;
const CROWN: f32 = 5.42;
/// Where it stands when nobody wants anything, and how high its tray is then.
const HOME: [f32; 2] = [1.25, 1.53];
/// So high it has to be to go away over a cube that stands on a table.
const OVER: f32 = 0.99;
const STRAP: f32 = CROWN - LOW - HOME[1] - 0.15;
const GULLET: P3 = [0.0, 5.90, -0.66];
/// How large its hand is, and how far it is from its wrist to the tip of its forefinger.
const BIG: f32 = 1.12;
const TIP: f32 = 0.46;
/// Where the hand lies when it has nothing to do: over the beam at its side; where the cup hangs, and where the head does. (Nothing is before the tray: whoever stands below looks at who is on it.)
const LAID: P3 = [-1.035, -0.22, -0.60];
const HUNG: P3 = [1.34, 0.74, -0.60];
const MOUTH: P3 = [0.10, 1.20, -1.42];
const SPADE: P3 = [-0.46, 0.02, -0.965];
const PAIL: P3 = [-0.70, -0.10, -1.02];
const FOOT_: [usize; 2] = [0, 1];
const KNEE: [usize; 2] = [2, 3];
const LAMP: usize = 4;
const WHEELS: [&str; 4] = ["wheel0", "wheel1", "wheel2", "wheel3"];
const COMES: [&str; 4] = ["come0", "come1", "come2", "come3"];
const GOES: [&str; 4] = ["go0", "go1", "go2", "go3"];
const REST: Curl = LOOSE;

/// Not everybody goes in as they came: how far the n-th has been turned about the way they look.
fn rolled(n: usize) -> f32 {
    match mix(n as u64 ^ 0x5eed) % 12 { 0 => 180.0, 1 => 90.0, 2 | 3 => -90.0, _ => 0.0 }
}
/// Where the n-th of its 90 places is. With 128 on top of it: the same, the face to the inside.
pub fn place(_: &Spec, n: u16) -> Affine3A {
    let (inward, n) = (n & 128 != 0, (n & 127) as usize);
    // (more than there is room for stand on the floor before it)
    if n >= COLS * ROWS { return Affine3A::from_translation(Vec3::new(-1.9 + 0.62 * ((n - COLS * ROWS) % 6) as f32, HALF, -1.75)); }
    let (r, c) = (n / COLS, n % COLS);
    let mut d = Dice::new(mix(n as u64 * 7919 + 3));
    let x = MIDST + (c as f32 - 4.0) * PITCH + if r % 2 == 0 { -0.25 } else { 0.25 } * PITCH + d.range(-0.006, 0.006);
    let z = WALL + d.range(-0.022, 0.012);
    let q = yaw(d.range(-1.5, 1.5) + if inward { 180.0 } else { 0.0 }) * Quat::from_rotation_z((rolled(n) + d.range(-0.7, 0.7)).to_radians());
    Affine3A::from_rotation_translation(q, Vec3::new(x, FIRST + r as f32 * HIGH, z))
}
fn yaw(deg: f32) -> Quat {
    Quat::from_rotation_y(deg.to_radians())
}

// ------------------------------------------------------------------------------------------------ what it is made of

fn build(k: &mut Bench, s: &Spec) {
    super::idle::build(k);
    let black = s.house == 1;
    let bone = if black { S::BLACK_IRON } else { S::BONE };
    let thin = if black { S::SINEW_DARK } else { S::SINEW };
    let joint = if black { S::STEEL } else { S::IRON };
    let coat = if black { S::PLATE_DARK } else { S::WARNING };
    // ---- what the wall stands on: a beam that has been greased for so long that it shines
    k.stand([MIDST, 0.0, WALL + 0.03], [5.16, 0.135, 0.66], S::PLATE_DARK).band(F::Front, 0.0, 0.05, S::HAZARD);
    k.cube([MIDST, 0.146, WALL], [5.06, 0.024, 0.54], S::OIL);
    // the back of it: where somebody has lain the iron is darker, and every place has its number
    k.within(Affine3A::from_scale(Vec3::splat(0.5)), |k| {
        let (left, top) = ((MIDST + 2.58) * 2.0, 5.36 * 2.0);
        k.sheet([left, top, 2.10 * 2.0], [-5.16 * 2.0, 0.0, 0.0], [0.0, -5.24 * 2.0, 0.0], S::SOOTED.lit(0.72)).draw(F::Skin, |t, d| {
            for n in 0..COLS * ROWS {
                let p = place(&Spec::default(), n as u16).translation;
                let (u, v) = (((left - p.x * 2.0) * 32.0) as i32, ((top - p.y * 2.0) * 32.0) as i32);
                for q in 0..10 { let w = 15 - q; for (a, b, c, e) in [(-w, -w, 2 * w, 1), (-w, w, 2 * w, 1), (-w, -w, 1, 2 * w), (w, -w, 1, 2 * w)] { for x in 0..c.max(e) { let (x, y) = if c > e { (a + x, b) } else { (a, b + x) }; if d.chance(0.30 + 0.05 * q as f32) { t.lift(u + x, v + y, -0.05 - 0.012 * q as f32); } } } }
                let s = format!("{}", n + 1);
                t.stencil(u - s.len() as i32 * 6 + 1, v - 7, &s, 2, 0x9A927C, 0.42);
            }
        });
    });
    k.stand([MIDST, 0.0, 2.17], [5.30, 5.42, 0.09], S::PLATE_DARK);
    // roots, that have come up behind it and gone their way along the joints
    for (i, x) in [2.05f32, 0.72, -1.05, -2.35].into_iter().enumerate() {
        let mut p = vec![(Vec3::new(x, 0.12, 2.03), 0.062)];
        let mut at = x;
        for r in 0..(9 - i * 2 % 5) { let y = 0.15 + HIGH * (r as f32 + 1.0); let d = if (i + r) % 2 == 0 { 0.265 } else { -0.265 }; p.push((Vec3::new(at, y - 0.16, 2.05), 0.050 - 0.0042 * r as f32)); at += d * 0.92; p.push((Vec3::new(at, y, 2.04), 0.046 - 0.0042 * r as f32)); }
        k.gut(&p, 5, if i % 2 == 0 { bone } else { thin });
    }
    // ---- two jaws on end, that have the wall between them: in every other row a tooth goes into the bond
    let tooth = k.cast(|k| {
        k.loft(&[([0.0, 0.0, 0.0], [0.42, 0.40], 3.4), ([-0.06, 0.0, 0.0], [0.45, 0.43], 3.2), ([-0.17, 0.0, 0.0], [0.42, 0.40], 3.0), ([-0.26, 0.0, 0.0], [0.33, 0.33], 2.6), ([-0.295, 0.0, 0.0], [0.20, 0.20], 2.2)], [-1.0, 0.0, 0.0], 10, bone.polish(0.45));
        k.gut(&[(Vec3::new(0.03, 0.20, -0.17), 0.030), (Vec3::new(-0.09, 0.225, -0.12), 0.020), (Vec3::new(-0.17, 0.205, -0.02), 0.010)], 5, thin);
    });
    for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
        let x = MIDST + q * 2.68;
        k.stand([x, 0.0, WALL + 0.02], [0.10, 5.46, 0.44], S::PLATE_DARK);
        k.stand([x + q * 0.03, 0.0, FRONT + 0.005], [0.20, 5.46, 0.05], S::PLATE_RUST);
        k.stand([x + q * 0.03, 0.0, 2.02], [0.20, 5.46, 0.05], S::PLATE_RUST);
        k.gut(&[(Vec3::new(x + q * 0.14, 0.0, WALL), 0.15), (Vec3::new(x + q * 0.13, 1.2, WALL + 0.02), 0.085), (Vec3::new(x + q * 0.15, 2.9, WALL + 0.05), 0.075), (Vec3::new(x + q * 0.13, 4.6, WALL + 0.02), 0.090), (Vec3::new(x + q * 0.05, 5.55, WALL - 0.02), 0.135), (Vec3::new(x - q * 0.20, 5.86, WALL - 0.12), 0.080), (Vec3::new(x - q * 0.52, 5.84, WALL - 0.30), 0.012)], 8, bone);
        // (what is set back at this end is every second row, beginning with the first at the one and with the second at the other)
        for r in (i..ROWS).step_by(2) { k.within(Affine3A::from_translation(Vec3::new(x - q * 0.05, FIRST + r as f32 * HIGH, WALL - 0.02)) * Affine3A::from_scale(Vec3::new(q, 1.0, 1.0)), |k| k.put(&tooth, Affine3A::IDENTITY)); }
        // the numbers of the rows
        k.within(Affine3A::from_scale(Vec3::splat(0.5)), |k| {
            k.cube([(x + q * 0.03) * 2.0, 5.52, (FRONT - 0.026) * 2.0], [0.40, 10.4, 0.028], S::ENAMEL.rust(0.24, 4.0)).draw(F::Front, |t, d| for r in 0..ROWS {
                let v = ((5.52 + 5.2 - (FIRST + r as f32 * HIGH) * 2.0) * 32.0) as i32;
                let s = format!("{}", r + 1);
                t.write(6 - s.len() as i32 * 3 + 1, v - 3, &s, 1, [22, 18, 16, 255]);
                for x in 0..13 { if d.chance(0.8) { t.put(x, v + 16, [40, 30, 24, 255]); } }
            });
        });
    }
    // ---- its rails, and two lamps in the floor, for whoever likes to be lit from below
    for z in RAILS { k.cube([0.0, 0.032, z], [8.9, 0.064, 0.055], S::STEEL); k.cube([0.0, 0.009, z], [8.9, 0.018, 0.20], S::IRON); }
    for i in 0..9 { k.cube([-4.2 + 1.05 * i as f32, 0.008, 0.10], [0.16, 0.016, 2.36], S::BLACK_IRON); }
    for x in [-4.45f32, 4.45] { for z in RAILS { k.stand([x, 0.0, z], [0.10, 0.30, 0.16], S::HAZARD); } }
    for x in [-1.35f32, 0.95] {
        k.lathe([x, 0.0, 1.355], [0.0, 1.0, 0.0], &[[0.095, 0.0], [0.095, 0.045], [0.060, 0.075]], 8, S::IRON);
        k.lathe([x, 0.06, 1.355], [0.0, 1.0, 0.0], &[[0.055, 0.0], [0.050, 0.035], [0.020, 0.052]], 7, S::LAMP_AMBER);
        k.lamp([x, 0.20, 1.29], [1.0, 0.50, 0.17], 2.5);
    }
    // ---- where they come: a belt, and a table that turns
    let bench = k.cast(|k| {
        for z in [-0.32f32, 0.32] { k.cube([4.0, TABLE[1] - 0.055, TABLE[2] + z], [1.02, 0.10, 0.05], S::PLATE_DARK); k.stand([4.40, 0.0, TABLE[2] + z], [0.06, TABLE[1] - 0.10, 0.06], S::IRON); }
        k.beam([3.24, 0.36, TABLE[2]], [3.66, 0.52, TABLE[2]], 0.08, 0.06, S::IRON);
        k.cube([3.62, TABLE[1] - 0.09, TABLE[2]], [0.07, 0.05, 0.62], S::IRON);
    });
    let roller = k.cast(|k| { k.tube([0.0, 0.0, -0.285], [0.0, 0.0, 0.285], 0.050, 8, S::STEEL); k.tube([0.0, 0.0, -0.31], [0.0, 0.0, 0.31], 0.018, 5, S::IRON); });
    k.put(&bench, Affine3A::IDENTITY);
    for (i, n) in COMES.iter().enumerate() { k.part(n, [3.64 + 0.24 * i as f32, TABLE[1] - 0.050, TABLE[2]], |k| k.put(&roller, Affine3A::IDENTITY)); }
    k.lathe([TABLE[0], 0.0, TABLE[2]], [0.0, 1.0, 0.0], &[[0.32, 0.0], [0.32, 0.05], [0.17, 0.12], [0.13, 0.36], [0.24, 0.48], [0.24, 0.545]], 12, S::PLATE_RUST);
    let table = k.part("table", [TABLE[0], 0.545, TABLE[2]], |k| {
        k.lathe([0.0; 3], [0.0, 1.0, 0.0], &[[0.34, -0.004], [0.37, 0.015], [0.37, 0.060], [0.35, 0.075]], 16, S::TREAD);
        k.gear([0.0, -0.03, 0.0], [0.0, 1.0, 0.0], 0.29, 24, 0.035, 0.05, S::IRON);
    });
    let _ = table;
    k.socket("in", [AWAY, TABLE[1] + HALF, TABLE[2]], [-1.0, 0.0, 0.0]);
    k.socket("in.1", [AWAY, TABLE[1] + HALF, TABLE[2]], [0.0, -1.0, 0.0]);
    // ---- where they go: a belt at the other end, another over it, and a hoist that serves both and goes on up
    k.within(Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0)), |k| {
        for z in [-0.32f32, 0.32] { k.cube([4.0, TABLE[1] - 0.055, TABLE[2] + z], [1.02, 0.10, 0.05], S::PLATE_DARK); k.stand([4.40, 0.0, TABLE[2] + z], [0.06, TABLE[1] - 0.10, 0.06], S::IRON); }
        k.cube([3.55, TABLE[1] - 0.09, TABLE[2]], [0.05, 0.05, 0.62], S::IRON);
        for z in [-0.32f32, 0.32] { k.cube([4.0, 2.565, TABLE[2] + z], [0.96, 0.09, 0.05], S::PLATE_DARK); }
        k.beam([4.30, 2.10, 0.55], [4.30, 2.52, 0.0], 0.06, 0.06, S::IRON);
        k.cube([4.30, 2.51, 0.16], [0.10, 0.06, 0.96], S::IRON);
        for x in [3.62f32, 3.90, 4.18] { k.put_at(&roller, [x, 2.57, TABLE[2]], [0.0; 3]); }
        k.stand([4.30, 0.0, 0.62], [0.13, 6.20, 0.17], S::PLATE_DARK).band(F::Sides, 0.0, 0.9, S::HAZARD);
        k.gear([4.30, 6.08, 0.50], [0.0, 0.0, 1.0], 0.15, 12, 0.03, 0.05, S::STEEL);
        for i in 0..24 { k.cube([4.30, 0.30 + 0.24 * i as f32, 0.525], [0.075, 0.075, 0.03], S::STEEL); }
    });
    for (i, n) in GOES.iter().enumerate() { k.part(n, [-3.64 - 0.24 * i as f32, TABLE[1] - 0.050, TABLE[2]], |k| k.put(&roller, Affine3A::IDENTITY)); }
    let hoist = k.part("hoist", HOIST, |k| {
        k.cube([0.0, -0.030, 0.0], [0.58, 0.040, 0.58], S::PLATE_DARK);
        for x in [-0.18f32, 0.0, 0.18] { k.within(Affine3A::from_translation(Vec3::new(x, -0.014, 0.0)) * Affine3A::from_scale(Vec3::new(0.32, 0.32, 0.92)), |k| k.put(&roller, Affine3A::IDENTITY)); }
        for x in [-0.22f32, 0.10] { k.beam([x, -0.075, -0.26], [x, -0.075, 0.36], 0.05, 0.05, S::IRON); }
        k.beam([0.22, -0.080, 0.38], [-1.12, -0.080, 0.62], 0.09, 0.08, S::HAZARD);
        k.cube([-1.20, 0.06, 0.72], [0.25, 0.56, 0.26], S::IRON);
        k.beam([-0.30, -0.06, 0.52], [-1.12, 0.28, 0.66], 0.05, 0.05, S::IRON);
    });
    k.on(hoist, |k| k.socket("lies", [0.0, HALF, 0.0], [0.0, 1.0, 0.0]));
    k.socket("out.0", [HOIST[0], 5.0 + HALF, HOIST[2]], [0.0, 1.0, 0.0]);
    k.socket("out.1", [-AWAY, TABLE[1] + HALF, TABLE[2]], [-1.0, 0.0, 0.0]);
    k.socket("out.2", [-AWAY, 2.62 + HALF, TABLE[2]], [-1.0, 0.0, 0.0]);

    // ---- what goes to and fro before it: four legs, and each of them has a knee
    let leg = k.cast(|k| {
        for z in [-0.088f32, 0.088] { k.taper([0.0, 0.18, z], [0.11, 0.030], [0.0, 0.50, z], [0.17, 0.040], S::IRON); }
        k.cube([0.0, 0.53, 0.0], [0.21, 0.09, 0.24], S::IRON);
        k.taper([0.0, 0.56, 0.0], [0.14, 0.15], [0.0, 1.84, 0.0], [0.20, 0.21], coat);
        k.taper([0.0, 0.62, 0.0], [0.155, 0.165], [0.0, 1.02, 0.0], [0.175, 0.185], S::HAZARD);
        k.tube([-0.155, 1.95, 0.0], [0.155, 1.95, 0.0], 0.150, 10, joint);
        k.tube([-0.185, 1.95, 0.0], [0.185, 1.95, 0.0], 0.062, 6, S::STEEL);
        k.gut(&[(Vec3::new(0.0, 1.98, 0.0), 0.125), (Vec3::new(0.0, 2.26, 0.0), 0.088), (Vec3::new(0.0, 3.1, 0.02), 0.066), (Vec3::new(0.0, 4.2, 0.02), 0.072), (Vec3::new(0.0, 5.0, 0.0), 0.100), (Vec3::new(0.0, 5.38, 0.0), 0.150)], 8, bone);
        k.gut(&[(Vec3::new(0.09, 1.70, -0.09), 0.012), (Vec3::new(0.145, 2.20, -0.11), 0.026), (Vec3::new(0.105, 3.4, -0.08), 0.018), (Vec3::new(0.085, 5.1, -0.05), 0.030)], 5, thin);
        k.gut(&[(Vec3::new(0.08, 1.70, 0.10), 0.012), (Vec3::new(0.125, 2.25, 0.12), 0.024), (Vec3::new(0.090, 3.6, 0.09), 0.016), (Vec3::new(0.060, 5.1, 0.06), 0.028)], 5, thin);
        // what the tray runs on, up and down
        k.beam([-0.150, 0.60, 0.0], [-0.150, 5.40, 0.0], 0.034, 0.060, S::STEEL);
        for y in [0.80f32, 1.60, 2.70, 3.80, 4.90] { k.cube([-0.105, y, 0.0], [0.12, 0.035, 0.05], S::IRON); }
    });
    let cart = k.part("cart", [HOME[0], 0.0, 0.0], |k| {
        for (i, (q, z)) in [(1.0f32, RAILS[0]), (-1.0, RAILS[0]), (1.0, RAILS[1]), (-1.0, RAILS[1])].into_iter().enumerate() {
            k.within(Affine3A::from_translation(Vec3::new(q * LEG, 0.0, z)) * Affine3A::from_scale(Vec3::new(q, 1.0, 1.0)), |k| {
                k.put(&leg, Affine3A::IDENTITY);
                // (one of them has been broken: that is what splints are for)
                if i == 1 + s.variant as usize % 3 { for a in 0..3 { k.turned([0.0, 0.0, 0.0], [0.0, a as f32 * 120.0, 0.0], |k| { k.cube([0.0, 3.35, -0.088], [0.045, 1.15, 0.018], S::STEEL); }); } for y in [2.95f32, 3.35, 3.75] { k.tube([0.0, y - 0.035, 0.0], [0.0, y + 0.035, 0.0], 0.105, 8, S::HIDE); } }
            });
        }
        // two beams along its shoulders, and what holds them apart
        for q in [1.0f32, -1.0] { k.beam([q * LEG, CROWN + 0.10, -1.20], [q * LEG, CROWN + 0.10, 1.38], 0.20, 0.19, coat).band(F::Ends, 0.0, 0.2, S::HAZARD); k.tube([q * 0.80, CROWN + 0.02, 0.75], [q * 1.02, CROWN + 0.02, 0.75], 0.085, 8, S::IRON); }
        for z in [-1.06f32, 1.27] { k.girder([-LEG, CROWN + 0.10, z], [LEG, CROWN + 0.10, z], 0.17, 0.034, S::IRON); }
        // its back: it stoops
        k.spine(&[[0.0, 6.02, -1.16], [0.0, 6.20, -0.70], [0.0, 6.26, 0.10], [0.0, 6.18, 0.90], [0.0, 5.92, 1.38]], [0.0, 1.0, 0.0], 0.27, 0.20, bone);
        k.gut(&[(Vec3::new(0.0, 5.98, -0.10), 0.05), (Vec3::new(0.0, 6.0, -0.36), 0.16), (Vec3::new(0.0, 5.95, -0.56), 0.20), (Vec3::new(0.0, 5.91, -0.70), 0.155)], 9, if black { S::HOSE } else { S::GULLET });
        k.beam([0.0, 6.18, -0.42], [0.0, 6.0, -0.42], 0.07, 0.07, joint);
        // the lamps on its knees
        for q in [1.0f32, -1.0] { k.cage_lamp([q * 0.86, 1.95, RAILS[0] + 0.02], [-q * 0.22, 0.10, 1.0], 0.075, S::LAMP_AMBER, [1.0, 0.66, 0.32], 3.7); }
    });
    k.on(cart, |k| {
        for (i, (q, z)) in [(1.0f32, RAILS[0]), (-1.0, RAILS[0]), (1.0, RAILS[1]), (-1.0, RAILS[1])].into_iter().enumerate() {
            k.part(WHEELS[i], [q * LEG, 0.064 + WHEEL, z], |k| {
                k.tube([0.0, 0.0, -0.062], [0.0, 0.0, 0.062], WHEEL, 14, S::RUBBER);
                k.tube([0.0, 0.0, -0.072], [0.0, 0.0, 0.072], WHEEL * 0.62, 10, S::IRON);
                for a in 0..5 { let a = a as f32 / 5.0 * TAU; k.tube([a.cos() * 0.085, a.sin() * 0.085, -0.080], [a.cos() * 0.085, a.sin() * 0.085, 0.080], 0.014, 5, S::STEEL); }
                k.tube([0.0, 0.0, -0.105], [0.0, 0.0, 0.105], 0.034, 6, S::STEEL);
            });
        }
        // half a cage of ribs at each side of its back, and what breathes in it
        for (n, q) in [("cage0", 1.0f32), ("cage1", -1.0)] {
            k.part(n, [0.0, 6.16, 0.10], |k| for i in 0..5 {
                let z = -1.05 + 0.52 * i as f32;
                let up = [-0.06, 0.03, 0.08, 0.05, -0.10][i];
                k.gut(&[(Vec3::new(q * 0.03, up, z), 0.050), (Vec3::new(q * 0.34, up + 0.05, z + 0.02), 0.040), (Vec3::new(q * 0.72, up - 0.10, z + 0.03), 0.034), (Vec3::new(q * 0.99, up - 0.34, z + 0.01), 0.030), (Vec3::new(q * 1.06, -0.52 + up * 0.2, z), 0.036)], 6, bone);
            });
        }
        k.part("lung", [0.0, 6.10, 0.34], |k| { k.loft(&[([0.0, 0.03, -0.42], [0.10, 0.10], 2.0), ([0.0, -0.10, -0.26], [0.32, 0.30], 2.2), ([0.0, -0.15, 0.06], [0.44, 0.40], 2.3), ([0.0, -0.11, 0.38], [0.36, 0.30], 2.2), ([0.0, 0.0, 0.58], [0.10, 0.10], 2.0)], [0.0, 0.0, 1.0], 9, S::HIDE); });
        for (n, q) in [("strap0", 1.0f32), ("strap1", -1.0)] { k.part(n, [q * 0.92, CROWN + 0.02, 0.75], |k| { k.cube([0.0, -STRAP * 0.5, 0.0], [0.055, STRAP, 0.014], S::BELT); }); }
        // a line with a weight on it
        let hang = k.bone("hang", [-0.60, CROWN + 0.04, -1.16]);
        k.on(hang, |k| {
            k.tube([-0.05, 0.0, 0.0], [0.05, 0.0, 0.0], 0.040, 8, S::BRASS);
            k.part("string", [0.0; 3], |k| { k.tube([0.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.0060, 4, S::BRASS); });
            k.part("bob", [0.0, -1.0, 0.0], |k| { k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.008, 0.0], [0.024, 0.02], [0.052, 0.07], [0.046, 0.12], [0.004, 0.24]], 8, S::BRASS); });
        });
    });

    // ---- the frame that goes up and down between them, and has the tray on it
    let lift = k.on(cart, |k| k.part("lift", [0.0, LOW + HOME[1], 0.0], |k| {
        for q in [1.0f32, -1.0] {
            k.beam([q * 0.92, 0.10, -0.90], [q * 0.92, 0.10, 1.12], 0.075, 0.10, S::BLACK_IRON);
            for z in RAILS { k.cube([q * 0.905, 0.16, z], [0.085, 0.42, 0.13], S::IRON); for y in [0.0, 0.32] { k.tube([q * 0.895, y, z - 0.075], [q * 0.895, y, z + 0.075], 0.035, 6, S::STEEL); } }
            k.cube([q * 0.92, 0.19, 0.75], [0.12, 0.10, 0.10], S::IRON);
            for z in [0.45f32, 1.05] { k.beam([q * 0.92, 0.08, z], [q * 0.92, -0.10, z], 0.05, 0.05, S::IRON); }
            k.beam([q * 0.36, -0.098, 0.36], [q * 0.36, -0.098, 1.12], 0.045, 0.030, S::STEEL);
        }
        for z in [0.45f32, 1.05] { k.beam([-0.94, -0.125, z], [0.94, -0.125, z], 0.045, 0.045, S::IRON); }
        for q in [1.0f32, -1.0] { k.cube([q * 0.92, 0.10, -0.895], [0.11, 0.14, 0.05], S::HAZARD); }
        k.beam([-0.95, 0.115, -0.925], [-0.38, 0.115, -0.925], 0.045, 0.055, S::IRON);
        k.beam([0.95, 0.115, -0.925], [0.60, 0.115, -0.925], 0.045, 0.055, S::IRON);
        // a seat, for whoever wants to come along; and a pail of grease
        k.gut(&[(Vec3::new(0.76, 0.10, -0.92), 0.030), (Vec3::new(0.78, 0.12, -1.16), 0.024), (Vec3::new(0.76, 0.40, -1.26), 0.026)], 6, S::IRON);
        k.loft(&[([0.76, 0.395, -1.26], [0.16, 0.16], 2.4), ([0.76, 0.425, -1.26], [0.36, 0.33], 2.6), ([0.76, 0.455, -1.26], [0.40, 0.37], 2.6), ([0.76, 0.440, -1.26], [0.33, 0.30], 2.6)], [0.0, 1.0, 0.0], 10, S::ENAMEL_RED);
        k.gut(&[(Vec3::new(0.60, 0.45, -1.40), 0.020), (Vec3::new(0.76, 0.62, -1.45), 0.024), (Vec3::new(0.92, 0.45, -1.40), 0.020)], 5, S::IRON);
        k.beam([0.58, -0.28, -1.14], [0.96, -0.28, -1.14], 0.09, 0.022, S::TREAD);
        for x in [0.64f32, 0.91] { k.beam([x, -0.28, -1.14], [x, 0.10, -0.92], 0.024, 0.024, S::IRON); }
        k.socket("saddle", [0.76, 0.46, -1.26], [0.0, 0.0, 1.0]);
        k.vessel([PAIL[0], PAIL[1] - 0.20, PAIL[2]], &[[0.085, 0.0], [0.115, 0.20]], 0.010, 9, S::TANK, S::SOOTED);
        k.tube([PAIL[0], PAIL[1] - 0.18, PAIL[2]], [PAIL[0], PAIL[1] - 0.045, PAIL[2]], 0.100, 9, S::OIL);
        k.gut(&[(Vec3::new(PAIL[0] - 0.112, PAIL[1] - 0.02, PAIL[2]), 0.007), (Vec3::new(PAIL[0] - 0.05, PAIL[1] + 0.20, PAIL[2] + 0.06), 0.007), (Vec3::new(PAIL[0] + 0.05, PAIL[1] + 0.20, PAIL[2] + 0.06), 0.007), (Vec3::new(PAIL[0] + 0.112, PAIL[1] - 0.02, PAIL[2]), 0.007)], 4, S::IRON);
        k.beam([PAIL[0], 0.115, -0.92], [PAIL[0], 0.105, -0.98], 0.028, 0.028, S::STEEL);
        k.beam([SPADE[0], 0.10, -0.92], [SPADE[0], 0.10, SPADE[2] - 0.02], 0.022, 0.022, S::STEEL);
    }));
    let tray = k.on(lift, |k| k.part("tray", [0.0, 0.0, TRAY], |k| {
        k.cube([0.0, -0.016, 0.0], [0.54, 0.028, 0.50], S::STEEL);
        k.cube([0.0, -0.055, -0.02], [0.82, 0.050, 0.36], S::IRON);
        k.cube([0.0, -0.022, 0.243], [0.50, 0.034, 0.018], S::HAZARD);
    }));
    k.on(tray, |k| {
        k.part("turn", [0.0; 3], |k| { k.tube([0.0, -0.028, 0.0], [0.0, 0.001, 0.0], 0.235, 16, S::TREAD); });
        // three ribs at either side, that close about it
        for (n, q) in [("grip0", 1.0f32), ("grip1", -1.0)] {
            k.part(n, [q * 0.27, 0.0, 0.0], |k| k.within(Affine3A::from_scale(Vec3::new(q, 1.0, 1.0)), |k| {
                k.cube([0.09, -0.055, 0.0], [0.20, 0.036, 0.30], S::IRON);
                k.cube([0.004, 0.23, 0.0], [0.030, 0.18, 0.36], S::RUBBER);
                for z in [-0.14f32, 0.0, 0.14] {
                    k.gut(&[(Vec3::new(0.05, -0.05, z), 0.030), (Vec3::new(0.075, 0.08, z), 0.024), (Vec3::new(0.045, 0.24, z * 1.05), 0.027), (Vec3::new(0.050, 0.40, z * 1.02), 0.020), (Vec3::new(0.010, 0.522, z * 0.92), 0.017), (Vec3::new(-0.055, 0.520, z * 0.86), 0.006)], 6, bone);
                }
                k.beam([0.055, 0.12, -0.17], [0.055, 0.12, 0.17], 0.020, 0.030, joint);
            }));
        }
    });
    k.ram_between("tray.ram", lift, [-0.85, 0.05, -0.66], tray, [-0.40, -0.055, -0.10], 0.026, 0.80);
    k.ram_between("tray.ram2", lift, [0.85, 0.05, -0.66], tray, [0.40, -0.055, -0.10], 0.026, 0.80);

    // ---- two arms that stand on it: a hand, and a cup
    let (l1, l2) = (1.10, 1.05);
    k.on(lift, |k| {
        let a = k.arm("palm", [-0.80, 0.14, -0.36], [0.0; 3], Size { upper: l1, fore: l2, heft: 0.145 }, if black { Look::Insect } else { Look::Bone }, Tool::Bare(TIP));
        hand(k, a, BIG, bone, joint, thin);
        k.arm("cup", [0.80, 0.14, -0.36], [0.0; 3], Size { upper: l1, fore: l2, heft: 0.125 }, Look::Mill, Tool::Cup(0.34));
        k.part("trowel", SPADE, |k| {
            k.gut(&[(Vec3::new(0.0, 0.075, 0.0), 0.012), (Vec3::new(0.0, 0.045, 0.0), 0.020), (Vec3::new(0.0, -0.055, 0.0), 0.017), (Vec3::new(0.0, -0.085, 0.0), 0.012)], 6, S::HIDE);
            k.gut(&[(Vec3::new(0.0, -0.08, 0.0), 0.009), (Vec3::new(0.0, -0.12, 0.022), 0.009), (Vec3::new(0.0, -0.155, 0.004), 0.010)], 5, S::STEEL);
            k.plate([0.0, -0.30, 0.0], &[[-0.030, 0.15], [0.030, 0.15], [0.105, 0.06], [0.090, -0.12], [0.0, -0.18], [-0.090, -0.12], [-0.105, 0.06]], 0.008, S::BLADE);
        });
    });
    // ---- a neck that is let down out of its chest, and the head at the end of it
    k.on(cart, |k| {
        let a = k.arm("neck", GULLET, [-104.0, 0.0, 0.0], Size { upper: 2.6, fore: 2.6, heft: 0.20 }, if black { Look::Spine } else { Look::Spine }, Tool::Bare(0.10));
        let tool = k.arms[a].tool;
        k.on(tool, |k| {
            // no eyes: a long smooth skull, and what it sees by is in its mouth
            k.loft(&[([0.0, 0.46, 0.21], [0.07, 0.06], 2.0), ([0.0, 0.36, 0.20], [0.17, 0.14], 2.1), ([0.0, 0.18, 0.17], [0.245, 0.21], 2.2), ([0.0, 0.0, 0.125], [0.255, 0.225], 2.3), ([0.0, -0.13, 0.090], [0.225, 0.165], 2.5), ([0.0, -0.215, 0.060], [0.165, 0.085], 2.6), ([0.0, -0.245, 0.045], [0.10, 0.03], 2.4)], [0.0, -1.0, 0.0], 12, bone.polish(0.5));
            k.lathe([0.0, 0.10, 0.02], [0.0, -1.0, 0.0], &[[0.055, 0.0], [0.098, 0.05], [0.104, 0.14], [0.080, 0.17]], 9, joint);
            k.lathe([0.0, -0.055, 0.02], [0.0, -1.0, 0.0], &[[0.070, 0.0], [0.066, 0.05], [0.030, 0.085]], 9, S::LAMP_AMBER);
            k.teeth([-0.070, -0.232, 0.030], [0.070, -0.232, 0.030], [0.0, -0.15, -1.0], 7, 0.034, bone);
            // a cap that has been riveted on where it was cracked; what a mason has behind his ear
            k.loft(&[([0.0, 0.10, 0.225], [0.20, 0.055], 3.0), ([0.0, -0.02, 0.215], [0.215, 0.055], 3.2), ([0.0, -0.10, 0.175], [0.18, 0.050], 3.0)], [0.0, -1.0, 0.0], 8, if s.variant == 1 { S::COPPER } else { S::IRON });
            for x in [-0.085f32, 0.0, 0.085] { k.bolt([x, 0.085, 0.250], [0.0, 0.1, 1.0], 0.011, S::STEEL); }
            k.beam([0.128, 0.16, 0.13], [0.120, -0.10, 0.11], 0.016, 0.022, if s.variant == 2 { S::WARNING } else { S::ENAMEL });
            for q in [1.0f32, -1.0] { k.gut(&[(Vec3::new(q * 0.10, 0.30, 0.13), 0.014), (Vec3::new(q * 0.135, 0.12, 0.10), 0.026), (Vec3::new(q * 0.118, -0.06, 0.05), 0.014)], 5, thin); }
            k.part("jaw", [0.0, 0.015, -0.02], |k| {
                k.tube([-0.118, 0.0, 0.03], [0.118, 0.0, 0.03], 0.026, 6, joint);
                for q in [1.0f32, -1.0] { k.gut(&[(Vec3::new(q * 0.105, 0.0, 0.03), 0.030), (Vec3::new(q * 0.100, -0.09, -0.035), 0.022), (Vec3::new(q * 0.066, -0.18, -0.050), 0.019), (Vec3::new(q * 0.012, -0.225, -0.040), 0.020)], 6, bone); }
                k.teeth([-0.060, -0.205, -0.030], [0.060, -0.205, -0.030], [0.0, -0.10, 1.0], 6, 0.030, bone);
            });
            // what it measures with: they lie along its cheeks until somebody holds still
            for (n, q) in [("cal0", 1.0f32), ("cal1", -1.0)] {
                k.part(n, [q * 0.122, 0.03, 0.035], |k| {
                    k.tube([0.0, 0.0, -0.022], [0.0, 0.0, 0.022], 0.020, 6, S::BRASS);
                    k.gut(&[(Vec3::ZERO, 0.014), (Vec3::new(q * 0.055, -0.13, 0.0), 0.012), (Vec3::new(q * 0.050, -0.27, 0.0), 0.009), (Vec3::new(q * -0.02, -0.39, 0.0), 0.003)], 5, S::STEEL);
                });
            }
            k.lamp([0.0, -0.20, -0.01], [1.0, 0.80, 0.52], 3.1);
        });
    });
    // ---- where everybody looks
    let watch = k.bone("watch", [0.0, 1.7, -3.4]);
    k.on(watch, |k| k.socket("watch", [0.0; 3], [0.0, 0.0, 1.0]));
    // (what nobody walks through: the wall with its jaws, the two belts)
    k.block([MIDST, 0.0, 1.85], [5.7, 5.5, 0.75]);
    k.block([3.75, 0.0, TABLE[2]], [1.8, 0.7, 0.8]);
    k.block([-3.75, 0.0, TABLE[2]], [1.8, 0.7, 0.8]);
    let _ = BASE;
}

// ------------------------------------------------------------------------------------------------ whoever is astride

/// Its parts by number.
struct Parts { cart: Id, lift: Id, tray: Id, turn: Id, grip: [Id; 2], wheel: [Id; 4], strap: [Id; 2], table: Id, hoist: Id, comes: [Id; 4], goes: [Id; 4], hang: Id, string: Id, bob: Id, jaw: Id, cal: [Id; 2], trowel: Id, watch: Id, you: Id, near: Id }
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        Parts {
            cart: b("cart"), lift: b("lift"), tray: b("tray"), turn: b("turn"), grip: [b("grip0"), b("grip1")], wheel: WHEELS.map(b), strap: [b("strap0"), b("strap1")], table: b("table"), hoist: b("hoist"), comes: COMES.map(b), goes: GOES.map(b),
            hang: b("hang"), string: b("string"), bob: b("bob"), jaw: b("jaw"), cal: [b("cal0"), b("cal1")], trowel: b("trowel"), watch: b("watch"), you: b("you"), near: b("you.near"),
        }
    }
}
/// The one between the legs, as long as something lasts: where it stands, how high its tray is and how far out, which way the cube on it looks (0: to whoever stands before the wall; 180: to
/// the wall), its three arms, and how it goes about it. Heights are those of the tray over its lowest; places on the frame (`lift`) are measured from the middle of it, the tray's top being nought.
struct Mason<'a> { rig: &'a Rig, b: Parts, palm: Hand, cup: Hand, neck: Hand, f: Fingers, m: Hands, x: f32, y: f32, z: f32, face: f32, turned: f32, rolls: f32, mouth: Vec3 }
impl<'a> Mason<'a> {
    /// `works`: something is asked of it, and whatever it was at by itself is over.
    fn new(s: &mut Score, rig: &'a Rig, cruel: f32, works: bool) -> Mason<'a> {
        let b = Parts::of(rig);
        let worn = s.dice.range(0.1, 0.5);
        let tempo = s.dice.clone().range(1.06, 1.22) - 0.28 * cruel;
        let f = Fingers::of(rig, "palm");
        if works {
            // (it may be three metres from where a job begins)
            for q in [b.cart, b.lift, b.wheel[0], b.wheel[1], b.wheel[2], b.wheel[3], b.strap[0], b.strap[1]] { s.over_from(q, 0.0, 1.5); }
            for q in [b.tray, b.turn, b.grip[0], b.grip[1], b.table, b.hoist, b.hang, b.string, b.bob, b.jaw, b.cal[0], b.cal[1], b.trowel, b.watch] { s.over_from(q, 0.0, 0.8); }
            for i in 0..5 { for n in ["d", "e"] { s.over_from(rig.bone(&format!("palm.{n}{i}")), 0.0, 0.5); } }
        }
        let a = Mason { rig, palm: s.hand(rig.arm("palm")), cup: s.hand(rig.arm("cup")), neck: s.hand(rig.arm("neck")), f, m: Hands::new(cruel, worn, tempo), x: HOME[0], y: HOME[1], z: 0.0, face: 0.0, turned: 0.0, rolls: 0.0, mouth: MOUTH.into(), b };
        s.rests(a.palm.arm, Spot::on(a.b.lift, LAID), Way::DOWN);
        let r = a.rolled_for(LAID.into(), Vec3::NEG_Y, Vec3::X);
        s.rolled(a.palm.arm, r);
        s.rests(a.cup.arm, Spot::on(a.b.lift, HUNG), Way::dir([0.0, -1.0, 0.15]));
        s.rests(a.neck.arm, Spot::on(a.b.lift, MOUTH), Way::To(Spot::on(a.b.lift, [0.05, 0.55, 0.6])));
        a.f.begin(s, &REST);
        s.pays(rig, rig.cord("neck"), 0.0, 0.0, a.rope(), Ease::Line);
        Mason { rolls: r, ..a }
    }
    fn secs(&self, x: f32) -> f32 { self.m.secsish(x) }
    /// How much of its neck has to be out for its head to be there.
    fn rope(&self) -> f32 {
        let to = Vec3::new(self.mouth.x, LOW + self.y + self.mouth.y, self.mouth.z);
        ((to - Vec3::from(GULLET)).length() * 1.10 + 0.42).clamp(1.3, 5.2)
    }
    /// Round about the way it points, so far, for the palm to look there.
    fn rolled_for(&self, tip: Vec3, way: Vec3, looks: Vec3) -> f32 {
        let q = palm(self.rig, self.palm.arm, tip + Vec3::new(HOME[0], LOW + HOME[1], 0.0), way, looks);
        // (the short way round)
        q + ((self.rolls - q) / 360.0).round() * 360.0
    }

    // ---- it goes
    fn drives(&mut self, s: &mut Score, t: f32, x: f32, fast: f32) -> f32 {
        let far = x - self.x;
        if far.abs() < 0.004 { return t; }
        let secs = self.secs(0.55 + far.abs() / (1.25 * fast.max(0.1)));
        s.go(self.b.cart, Dof::X, t, secs, x - HOME[0], Ease::Soft);
        for w in self.b.wheel { s.go(w, Dof::RZ, t, secs, -((x - HOME[0]) / WHEEL).to_degrees(), Ease::Soft); }
        let on = |x: f32| Spot::on(self.b.cart, [x, 0.4, 0.0]);
        s.hum_to(t, secs, "arm.on.mill.carrier", on(0.0), [0.30, 0.50], [0.75, 1.0]);
        s.sound(t, "arm.mill.start", on(LEG), 0.35, 0.9);
        s.sound(t + secs - 0.12, "arm.mill.carrier_stop", on(-LEG), 0.45, s.dice.clone().range(0.9, 1.1));
        s.cue(t + secs - 0.08, What::Jolt(0.05 + 0.03 * far.abs().min(3.0)));
        // what hangs from it stays behind, and then it goes on
        let big = (far.abs() * 2.4).min(6.0) * far.signum();
        s.go(self.b.hang, Dof::RZ, t, secs * 0.45, -big, Ease::Soft);
        let mut q = s.go(self.b.hang, Dof::RZ, t + secs * 0.5, secs * 0.5 + 0.2, big, Ease::Soft);
        for k in [-0.62f32, 0.38, -0.20, 0.0] { q = s.go(self.b.hang, Dof::RZ, q, 0.85, big * k, Ease::Soft); }
        self.x = x;
        t + secs
    }
    fn lifts(&mut self, s: &mut Score, t: f32, y: f32, fast: f32) -> f32 {
        let far = y - self.y;
        if far.abs() < 0.004 { return t; }
        let secs = self.secs(0.45 + far.abs() / (1.05 * fast.max(0.1)));
        let e = if s.dice.chance(0.3) { Ease::Oil } else { Ease::Soft };
        self.y = y;
        s.go(self.b.lift, Dof::Y, t, secs, y - HOME[1], e);
        for q in self.b.strap { s.go(q, Dof::Long, t, secs, -(y - HOME[1]) / STRAP, e); }
        s.pays(self.rig, self.rig.cord("neck"), t, secs, self.rope(), e);
        let at = Spot::on(self.b.cart, [0.0, CROWN, 0.6]);
        s.hum(t, secs, "arm.on.mill.hoistmotor", at, 0.32, if far > 0.0 { 1.05 } else { 0.85 });
        s.sound(t + secs, "arm.mill.latch", at, 0.35, 0.9);
        t + secs
    }
    /// To where the place of a cube is: before it, its tray as high as what that lies on.
    fn goes_to(&mut self, s: &mut Score, t: f32, to: Vec3, fast: f32) -> f32 {
        let y = to.y - HALF - LOW;
        // (down past a table only when it is past it)
        let a = self.drives(s, t, to.x, fast);
        if y < self.y && self.x > 1.6 { self.lifts(s, a - 0.1, y, fast) } else { self.lifts(s, t + 0.15, y, fast).max(a) }
    }
    fn slides(&mut self, s: &mut Score, t: f32, secs: f32, z: f32) -> f32 {
        let secs = self.secs(secs);
        s.go(self.b.tray, Dof::Z, t, secs, z, Ease::Oil);
        let at = Spot::on(self.b.tray, [0.0, 0.0, 0.2]);
        s.hum(t, secs, "arm.on.mill.ram", at, 0.22, 1.2);
        if z > 0.1 { s.sound(t, "arm.mill.forkout", at, 0.5, 1.0); s.sound(t + secs, "arm.mill.latch", at, 0.6, 0.8); s.cue(t + secs, What::Jolt(0.06)); }
        self.z = z;
        t + secs
    }
    /// The ribs on its tray, 0 about whoever is there .. 1 as far apart as they go.
    fn ribs(&self, s: &mut Score, t: f32, secs: f32, open: f32) -> f32 {
        let secs = self.secs(secs);
        for (g, q) in self.b.grip.into_iter().zip([1.0f32, -1.0]) { s.go(g, Dof::X, t, secs, q * 0.16 * open, if open < 0.1 { Ease::Hit } else { Ease::Soft }); }
        s.sound(if open < 0.1 { t + secs * 0.8 } else { t }, if open < 0.1 { "arm.mill.clamp" } else { "arm.mill.unlatch" }, Spot::on(self.b.tray, [0.0, 0.2, 0.0]), 0.5, 1.0);
        t + secs
    }
    /// Where a cube is on the tray, and how it stands there.
    fn on_tray(&self) -> (Spot, Quat) {
        (Spot::on(self.b.turn, [0.0, HALF + 0.002, 0.0]), yaw(self.face - self.turned))
    }
    /// The tray turns whoever is on it, until they look so. (The ribs let go for that, and take hold again.)
    fn turns(&mut self, s: &mut Score, t: f32, secs: f32, to: f32) -> f32 {
        let t = self.ribs(s, t, 0.35, 1.0) - 0.08;
        let secs = self.secs(secs);
        self.turned += to - self.face;
        self.face = to;
        let e = *s.dice.pick(&[Ease::Soft, Ease::Oil, Ease::Notch(4)]);
        s.go(self.b.turn, Dof::RY, t, secs, self.turned, e);
        s.hum(t, secs, "arm.on.mill.ringgear", Spot::on(self.b.tray, [0.0; 3]), 0.3, 1.2);
        self.ribs(s, t + secs, 0.30, 0.0)
    }

    // ---- its head
    /// The head goes there (on the frame), and looks at something.
    fn looks(&mut self, s: &mut Score, t: f32, secs: f32, mouth: P3, at: Spot) -> f32 {
        let secs = self.secs(secs);
        self.neck.t = self.neck.t.max(t);
        let t = self.neck.t;
        self.mouth = mouth.into();
        s.point(&self.neck, Way::To(at), secs * 0.92);
        let a = [s.dice.range(-0.12, 0.12), s.dice.range(0.02, 0.16), s.dice.range(-0.16, 0.0)];
        s.over(&mut self.neck, Spot::on(self.b.lift, mouth), secs, Ease::Soft, a);
        s.pays(self.rig, self.rig.cord("neck"), t, secs, self.rope(), Ease::Soft);
        if s.dice.chance(0.4) { s.sound(t + 0.1, "arm.mill.joint", Spot::on(self.rig.arms[self.neck.arm].tool, [0.0; 3]), 0.18, 1.3); }
        self.neck.t
    }
    fn gapes(&self, s: &mut Score, t: f32, secs: f32, deg: f32) {
        s.go(self.b.jaw, Dof::RX, t, secs, deg, Ease::Soft);
    }
    fn maw(&self) -> Spot { Spot::on(self.rig.arms[self.neck.arm].tool, [0.0, -0.24, 0.0]) }
    /// What it measures with goes out, shuts on something so wide, and folds up again.
    fn measures(&self, s: &mut Score, t: f32, wide: f32) -> f32 {
        let t0 = t;
        let deg = ((wide * 0.5 - 0.10) / 0.40).asin().to_degrees();
        for (c, q) in self.b.cal.into_iter().zip([1.0f32, -1.0]) {
            s.go(c, Dof::RZ, t0, self.secs(0.5), q * (deg + 26.0), Ease::Soft);
            s.go(c, Dof::RZ, t0 + self.secs(0.62), self.secs(0.4), q * deg, Ease::Out);
            s.go(c, Dof::RZ, t0 + self.secs(1.5), self.secs(0.5), 0.0, Ease::Soft);
        }
        for k in [1.02, 1.14] { s.sound(t0 + self.secs(k), "arm.mill.tick", self.maw(), 0.4, 1.2); }
        t0 + self.secs(2.0)
    }

    // ---- its hand
    /// The hand goes there (on the frame), points there, and its palm looks there.
    fn reaches(&mut self, s: &mut Score, tip: Vec3, way: Vec3, looks: Vec3, secs: f32, e: Ease, arc: [f32; 3]) -> f32 {
        let secs = self.secs(secs);
        self.rolls = self.rolled_for(tip, way, looks);
        s.point(&self.palm, Way::Dir(way.normalize_or(Vec3::NEG_Y)), secs * 0.9);
        s.roll(&self.palm, self.rolls, secs * 0.9, Ease::Soft);
        s.over(&mut self.palm, Spot::On(self.b.lift, tip), secs, e, arc);
        self.palm.t
    }
    /// The hand lies flat on a cube whose front is there, or so far before it, from the brow to the chin.
    fn covers(&mut self, s: &mut Score, front: f32, off: f32, secs: f32) -> f32 {
        let tip = Vec3::new(s.dice.range(-0.015, 0.015), HALF - 0.235, front - 0.052 - off);
        self.reaches(s, tip, Vec3::NEG_Y, Vec3::Z, secs, Ease::Soft, [0.0, 0.10, -0.14])
    }
    /// So many knocks with its knuckles.
    fn knocks(&mut self, s: &mut Score, at: Vec3, n: i32, hard: f32) -> f32 {
        let way = Vec3::new(0.10, -0.22, 0.97);
        let tip = at + Vec3::new(0.0, 0.03, 0.105);
        self.f.makes(s, self.palm.t, 0.4, &FIST, Ease::Soft);
        self.reaches(s, tip - Vec3::Z * 0.20, way, Vec3::NEG_Y, 0.6, Ease::Soft, [0.0, 0.1, -0.1]);
        for i in 0..n {
            let q = self.secs(s.dice.range(0.13, 0.18));
            s.to(&mut self.palm, Spot::On(self.b.lift, tip), q, Ease::Hit);
            s.sound(self.palm.t, "arm.mill.knock", Spot::On(self.b.lift, at), 0.35 + 0.5 * hard, s.dice.clone().range(0.9, 1.1) - 0.04 * i as f32);
            if hard > 0.6 { s.cue(self.palm.t, What::Jolt(0.05)); }
            s.to(&mut self.palm, Spot::On(self.b.lift, tip - Vec3::Z * (0.10 + 0.05 * hard)), q * 1.5, Ease::Out);
            let w = self.secs(s.dice.range(0.02, 0.16));
            s.wait(&mut self.palm, w);
        }
        self.palm.t
    }
    /// Two strokes across a brow.
    fn wipes(&mut self, s: &mut Score, front: f32, much: i32) -> f32 {
        self.f.makes(s, self.palm.t, 0.4, &LOOSE.map(|c| c.map(|v| v * 0.5)), Ease::Soft);
        let at = |x: f32| Vec3::new(x, HALF - 0.12, front - 0.045);
        let q = s.dice.sign();
        self.reaches(s, at(-0.15 * q) - Vec3::Z * 0.05, Vec3::new(0.12 * q, -1.0, 0.10), Vec3::Z, 0.55, Ease::Soft, [0.0, 0.08, -0.08]);
        for i in 0..much {
            let x = if i % 2 == 0 { 0.15 } else { -0.13 } * q;
            s.sound(self.palm.t + 0.05, "arm.mill.wipe", Spot::On(self.b.lift, at(0.0)), 0.35, 1.0 + 0.1 * i as f32);
            self.reaches(s, at(x), Vec3::new(-0.12 * q, -1.0, 0.06), Vec3::Z, 0.55, Ease::Soft, [0.0, 0.03, 0.01]);
        }
        self.reaches(s, at(0.10 * q) - Vec3::Z * 0.14, Vec3::NEG_Y, Vec3::Z, 0.4, Ease::Soft, [0.0; 3])
    }
    fn hand_home(&mut self, s: &mut Score, secs: f32) -> f32 {
        self.f.makes(s, self.palm.t, 0.6, &REST, Ease::Soft);
        self.reaches(s, LAID.into(), Vec3::NEG_Y, Vec3::X, secs, Ease::Soft, [-0.10, 0.26, -0.06])
    }
    /// The trowel off its hook, into the pail, and along the bed of a gap that has been waiting; and back on its hook.
    fn greases(&mut self, s: &mut Score, t: f32, strokes: i32) -> f32 {
        let tool = self.rig.arms[self.palm.arm].tool;
        self.palm.t = self.palm.t.max(t);
        // (where the finger tips are, when the fist is about a handle there)
        let about = |p: Vec3| p + Vec3::new(0.0, 0.255 - TIP, -0.035);
        let hook = about(SPADE.into());
        self.reaches(s, hook + Vec3::new(-0.02, 0.10, -0.10), Vec3::NEG_Y, Vec3::Z, 0.6, Ease::Soft, [0.0, 0.06, -0.06]);
        self.reaches(s, hook, Vec3::NEG_Y, Vec3::Z, 0.25, Ease::Out, [0.0; 3]);
        self.f.makes(s, self.palm.t - 0.08, 0.34, &FIST, Ease::Soft);
        s.wait(&mut self.palm, 0.18);
        s.rides(self.rig, self.b.trowel, self.palm.t, 0.05, Spot::on(tool, [0.0, -0.255, 0.035]), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sound(self.palm.t, "arm.mill.unhook", Spot::on(self.b.lift, SPADE), 0.4, 1.2);
        s.wait(&mut self.palm, 0.08);
        let pail = Vec3::new(PAIL[0], 0.10, PAIL[2] - 0.035);
        self.reaches(s, pail + Vec3::Y * 0.26, Vec3::NEG_Y, Vec3::Z, 0.45, Ease::Soft, [0.0; 3]);
        self.reaches(s, pail, Vec3::NEG_Y, Vec3::Z, 0.26, Ease::Hit, [0.0; 3]);
        s.sound(self.palm.t, "arm.mill.slosh", Spot::on(self.b.lift, PAIL), 0.35, 1.2);
        self.reaches(s, pail + Vec3::Y * 0.30, Vec3::NEG_Y, Vec3::Z, 0.34, Ease::Out, [0.0; 3]);
        s.fx(self.palm.t - 0.1, 0.8, Fx::Oil, Spot::on(self.b.trowel, [0.0, -0.46, 0.0]), [0.0, -1.0, 0.0], 0.3);
        // level now, and in with it
        let (way, down) = (Vec3::new(0.0, -0.03, 1.0), Vec3::NEG_Y);
        let q = s.dice.sign();
        let bed = |x: f32, z: f32| Vec3::new(x * q, 0.052, z);
        self.reaches(s, bed(-0.12, 1.12) + Vec3::Y * 0.14, way, down, 0.85, Ease::Soft, [-0.10, 0.16, 0.0]);
        self.reaches(s, bed(-0.12, 1.60), way, down, 0.45, Ease::Soft, [0.0; 3]);
        for i in 0..strokes {
            let z = 1.62 - 0.13 * i as f32;
            let x = if i % 2 == 0 { 0.13 } else { -0.13 };
            s.sound(self.palm.t + 0.05, "arm.mill.wipe", Spot::on(self.b.lift, [0.0, 0.0, 1.7]), 0.4, 0.8);
            self.reaches(s, bed(x, z), way, down, 0.55, Ease::Soft, [0.0; 3]);
            if i + 1 < strokes { self.reaches(s, bed(x, z - 0.13), way, down, 0.18, Ease::Soft, [0.0; 3]); }
        }
        self.reaches(s, bed(0.05, 1.05) + Vec3::Y * 0.16, way, down, 0.5, Ease::Soft, [0.0; 3]);
        self.reaches(s, hook + Vec3::new(0.0, 0.05, -0.10), Vec3::NEG_Y, Vec3::Z, 0.75, Ease::Soft, [0.0, 0.18, 0.0]);
        self.reaches(s, hook, Vec3::NEG_Y, Vec3::Z, 0.22, Ease::Out, [0.0; 3]);
        s.returns(self.rig, self.b.trowel, self.palm.t, 0.05, Ease::Soft, [0.0; 3]);
        s.sound(self.palm.t, "arm.mill.hook_home", Spot::on(self.b.lift, SPADE), 0.4, 1.1);
        self.f.makes(s, self.palm.t, 0.36, &REST, Ease::Soft);
        s.wait(&mut self.palm, 0.2);
        self.palm.t
    }

    // ---- its cup
    /// The cup goes onto a face, and holds.
    fn sucks(&mut self, s: &mut Score, t: f32, front: f32, greedy: f32) -> f32 {
        self.cup.t = self.cup.t.max(t);
        let (m, lift) = (self.m, self.b.lift);
        let on = |z: f32| Spot::on(lift, [0.0, HALF + 0.05, front + z]);
        s.point(&self.cup, Way::dir([0.0, -0.04, 1.0]), m.secsish(0.9));
        s.over(&mut self.cup, on(-0.24), m.secsish(1.0), Ease::Soft, [0.10, 0.15, -0.20]);
        let w = m.secsish(0.2 + 0.9 * greedy * s.dice.f());
        s.wait(&mut self.cup, w);
        s.to(&mut self.cup, on(0.012), m.secsish(0.34), Ease::Stalk);
        s.sound(self.cup.t, "arm.mill.unstick", on(0.0), 0.7, 0.9);
        s.sound(self.cup.t + 0.1, "arm.mill.hiss", on(0.0), 0.25, 1.4);
        s.shake(&self.cup, 0.35, 0.004, 13.0);
        s.wait(&mut self.cup, m.secsish(0.35));
        self.cup.t
    }
    /// It goes along with whoever hangs on it, by so much.
    fn pulls(&mut self, s: &mut Score, t: f32, secs: f32, to: P3, e: Ease) {
        self.cup.t = t;
        s.to(&mut self.cup, Spot::on(self.b.lift, to), secs, e);
    }
    fn pops(&mut self, s: &mut Score, front: f32) -> f32 {
        let (m, lift) = (self.m, self.b.lift);
        let on = |z: f32| Spot::on(lift, [0.0, HALF + 0.05, front + z]);
        s.sound(self.cup.t, "arm.mill.petal", on(0.0), 0.6, 1.0);
        s.to(&mut self.cup, on(-0.16), m.secsish(0.22), Ease::Out);
        let t = self.cup.t;
        s.home(&mut self.cup, m.secsish(1.0));
        t
    }

    /// Everything back to where it was.
    fn homes(&mut self, s: &mut Score, t: f32) -> f32 {
        if self.z.abs() > 0.001 { self.slides(s, t, 0.6, 0.0); }
        self.ribs(s, t + 0.2, 0.4, 0.0);
        if (self.turned % 360.0).abs() > 0.1 { s.go(self.b.turn, Dof::RY, t + 0.6, 0.8, (self.turned / 360.0).round() * 360.0, Ease::Soft); }
        let a = self.goes_home(s, t + 0.3);
        self.palm.t = self.palm.t.max(t);
        let b = self.hand_home(s, 0.9);
        let c = self.looks(s, t + 0.2, 1.3, MOUTH, Spot::on(self.b.lift, [0.05, 0.55, 0.6]));
        for q in self.b.cal { s.go(q, Dof::RZ, t, 0.4, 0.0, Ease::Soft); }
        self.gapes(s, t, 0.4, 0.0);
        s.lamp(LAMP, t + 0.4, 0.8, 1.0);
        a.max(b).max(c)
    }
    fn goes_home(&mut self, s: &mut Score, t: f32) -> f32 {
        let a = self.lifts(s, t, HOME[1], 1.0);
        self.drives(s, t + 0.1, HOME[0], 1.0).max(a)
    }
}
fn beheld(s: &mut Score, rig: &Rig, w: Id, t: f32, secs: f32, at: Spot) {
    s.rides(rig, w, t, secs, at, Quat::IDENTITY, Ease::Soft, [0.0; 3]);
}
/// Whoever is in it looks there from now on. (The same thing twice is said once.)
fn sees(s: &mut Score, t: f32, at: Option<Spot>) {
    s.sees(0, t, at);
}

// ------------------------------------------------------------------------------------------------ somebody goes in

/// What else happens, once in a job at most.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    Nothing,
    /// it goes too far on the grease, and comes back
    Over,
    /// the light goes in the middle of it; when it is back, they are in
    Dark,
    /// the wall groans, all of it, and is held up with a hand until it has done
    Leans,
    /// it stops, for somebody in the wall is saying something
    Hears,
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    match j.option { 0 => lays(rig, spec, j, false), 1 => lays(rig, spec, j, true), o => fetches(rig, spec, j, o) }
}

fn lays(rig: &Rig, spec: &Spec, j: &Job, blind: bool) -> Score {
    let mut s = Score::new(rig, j.seed);
    let some = j.has & Part::Head.bit() != 0;
    let awake = j.awake && some;
    let cruel = j.cruel;
    let n = (j.place & 127) as usize % (COLS * ROWS);
    let put = place(spec, n as u16 | if blind { 128 } else { 0 });
    let (to, how) = (Vec3::from(put.translation), Quat::from_mat3a(&put.matrix3));
    let mut a = Mason::new(&mut s, rig, cruel, true);
    let mut d = s.dice.fork("what happens");
    let odd = rolled(n);
    let what = [Turn::Nothing, Turn::Over, Turn::Dark, Turn::Leans, Turn::Hears][d.weighted(&[0.7, 0.9, 1.0, if n >= 2 * COLS { 1.2 } else { 0.0 }, 0.9])];
    let you = Spot::On(a.b.you, Vec3::ZERO);
    let gap = Spot::At(Vec3::new(to.x, to.y, FRONT));
    let on_table = Spot::on(a.b.table, [0.0, 0.077 + HALF, 0.0]);

    // ---- they come on the belt, looking where it goes
    s.block(0, HALF);
    s.fight(0, 0.0, 0.1, j.fight);
    s.seat(0, 0.0, 0.0, Spot::at([AWAY, TABLE[1] + HALF, TABLE[2]]), yaw(90.0), Ease::Line);
    sees(&mut s, 0.0, None);
    let secs = s.dice.range(2.6, 3.4);
    for (i, r) in a.b.comes.into_iter().enumerate() { s.spin(r, Vec3::Z, 0.2, 0.3, 1.25); s.spin(r, Vec3::Z, secs - 0.5 + 0.12 * (3 - i) as f32, 0.4, 0.0); }
    s.hum(0.2, secs, "arm.on.mill.rollers", Spot::on(BASE, [4.0, 0.6, -0.1]), 0.4, 1.0);
    let there = s.seat(0, 0.25, secs, on_table, yaw(90.0), Ease::Oil);
    s.sound(there, "arm.mill.cube_drop", on_table, 0.45, 1.2);
    beheld(&mut s, rig, a.b.watch, 0.0, 0.5, on_table);
    if awake { s.say(there - 0.9, Victim, "belt"); }
    // the table turns them to the light; or away from it, at once
    let half = if blind { 90.0 } else { -90.0 };
    let e = *s.dice.pick(&[Ease::Notch(3), Ease::Oil, Ease::Soft]);
    let secs = s.dice.range(1.0, 1.6);
    let round = s.go(a.b.table, Dof::RY, there + 0.3, secs, half, e);
    s.hum(there + 0.3, secs, "arm.on.mill.ringgear", on_table, 0.35, 0.9);
    a.face = if blind { 180.0 } else { 0.0 };
    sees(&mut s, round - 0.2, Some(if blind { gap } else { you }));

    // ---- meanwhile their place is made ready: it puts its head in, blows out what has lain there, and greases the bed
    let level = to.y - HALF - LOW;
    let mut t = 0.3;
    let hinders = to.x > 1.9 && level < OVER - 0.1;
    if !hinders {
        let on = a.goes_to(&mut s, t, to, 1.15);
        let q = a.looks(&mut s, on - 1.1, 1.0, [0.06, 0.34, 0.92], Spot::on(a.b.lift, [0.0, 0.16, 1.9]));
        a.gapes(&mut s, q - 0.1, 0.25, 24.0);
        s.sound(q + 0.1, "arm.mill.breath", a.maw(), 0.5, 0.8);
        s.fx(q + 0.15, 0.7, Fx::Dust, Spot::on(a.b.lift, [0.0, 0.10, 1.55]), [0.05, 0.25, -1.0], 1.0);
        a.gapes(&mut s, q + 0.8, 0.4, 0.0);
        sees(&mut s, q.max(round + 0.1), Some(gap));
        a.looks(&mut s, q + 0.7, 0.9, [-0.42, 0.95, 0.10], Spot::on(a.b.lift, [0.0, 0.05, 1.6]));
        t = a.greases(&mut s, q - 0.2, if cruel > 0.75 { 1 } else { 2 });
        if what == Turn::Over || s.dice.chance(0.4) { a.hand_home(&mut s, 0.7); }
    }
    let t = t.max(round + 0.1);

    // ---- it comes for them, over them and down, and looks at what it has got
    let up = a.lifts(&mut s, t, OVER.max(a.y.min(OVER + 0.3)), 1.3);
    let on = a.drives(&mut s, (up - 1.6).max(t + 0.1), TABLE[0], 1.1);
    let side = s.dice.sign();
    a.palm.t = a.palm.t.max(t + 0.4);
    a.reaches(&mut s, Vec3::new(-0.40, 0.42, -0.98), Vec3::new(0.25, -0.9, 0.1), Vec3::Z, 0.9, Ease::Soft, [0.0, 0.1, -0.1]);
    let down = a.lifts(&mut s, on.max(up) + 0.05, TABLE[1] - LOW, 1.0);
    let face = Spot::at([TABLE[0], TABLE[1] + HALF + 0.02, TABLE[2] - if blind { -HALF } else { HALF }]);
    let near = a.looks(&mut s, down - 1.2, 1.1, [0.44 * side, 0.66, -0.88], face);
    s.lamp(LAMP, near - 0.4, 0.4, if cruel > 0.65 { 1.7 } else if cruel < 0.3 { 0.75 } else { 1.25 });
    sees(&mut s, near - 0.3, Some(a.maw()));
    s.say(near - 0.2, Staff, if blind { "blind" } else { "reads" });
    let mut t = near + a.secs(0.7 + 1.2 * cruel);
    if some && s.dice.chance(0.65) {
        // (from above, so that they see it come down on either side)
        let q = a.looks(&mut s, t, 0.7, [0.0, 0.97, -0.12], Spot::at([TABLE[0], TABLE[1], TABLE[2]]));
        t = a.measures(&mut s, q - 0.2, 2.0 * HALF + 0.02);
        s.cue(q + 0.3, What::Dread(0.5));
    }
    // ---- the tray comes to the table, and a hand puts them onto it
    a.ribs(&mut s, t - 0.5, 0.45, 1.0);
    let at = a.slides(&mut s, t - 0.1, 0.7, TO_TABLE);
    a.f.makes(&mut s, a.palm.t.max(t - 0.6), 0.6, &FLAT, Ease::Soft);
    a.palm.t = a.palm.t.max(t - 0.5);
    a.covers(&mut s, TABLE[2] - HALF, 0.0, 0.85);
    let t = a.palm.t.max(at);
    a.palm.t = t;
    s.sound(t - 0.05, "arm.mill.felt", on_table, 0.4, 1.0);
    a.looks(&mut s, t - 0.6, 0.8, [0.46 * side, 0.80, -0.55], Spot::on(a.b.lift, [0.0, 0.2, 0.3]));
    let secs = a.secs(s.dice.range(1.1, 1.7));
    let (on, q) = a.on_tray();
    s.seat(0, t, secs, on, q, Ease::Oil);
    s.sound(t + 0.1, "arm.mill.slide", on, 0.45, 1.1);
    let by = TRAY + TO_TABLE - TABLE[2];
    let tip = match s.told(&a.palm) { Spot::On(_, p) => p, _ => Vec3::ZERO };
    s.to(&mut a.palm, Spot::On(a.b.lift, tip + Vec3::Z * by), secs, Ease::Oil);
    let t = a.palm.t + 0.08;
    a.reaches(&mut s, Vec3::new(-0.30, 0.34, -0.30), Vec3::new(0.2, -0.9, 0.3), Vec3::Z, 0.7, Ease::Soft, [0.0, 0.08, -0.06]);
    sees(&mut s, t, Some(you));
    let back = a.slides(&mut s, t + 0.1, 0.6, 0.0);
    let fast = a.ribs(&mut s, back - 0.2, 0.35, 0.0);
    s.cue(fast, What::Hurt(0.15));
    s.go(a.b.table, Dof::RY, fast + 0.6, 1.4, 0.0, Ease::Soft);

    // ---- along the wall, past all the others
    beheld(&mut s, rig, a.b.watch, fast, 0.8, on);
    a.hand_home(&mut s, 0.9);
    let far = to.x - a.x;
    let speed = 0.95 - 0.35 * cruel;
    let calls = some && far.abs() > 1.7 && !blind && s.dice.chance(0.25 + 0.6 * cruel);
    let high = level.max(if to.x < 1.8 { 0.47 } else { level });
    a.looks(&mut s, fast, 0.9, [0.50 * side, 0.74, 0.02], Spot::on(a.b.lift, [0.0, 0.3, 0.9]));
    let mut t = a.lifts(&mut s, fast + 0.05, high, 0.85);
    let set_out = (fast + 0.4).max(t - 1.4);
    let mut said = false;
    if calls {
        // it stops half way, and turns them round: they may as well know who is there
        let c = to.x - far * s.dice.range(0.42, 0.62);
        let q = a.drives(&mut s, set_out, c, speed).max(t);
        s.say(q - 0.8, Watcher, "pass");
        said = true;
        let q = a.turns(&mut s, q + 0.05, 1.1, 180.0 * side);
        let other = Spot::At(Vec3::new(c + 0.2, to.y, FRONT));
        sees(&mut s, q - 0.4, Some(other));
        a.looks(&mut s, q - 1.3, 0.9, [-0.40 * side, 0.58, 0.94], other);
        let q = q + a.secs(0.5 + 1.5 * cruel);
        let q = a.turns(&mut s, q, 1.0, 0.0);
        a.looks(&mut s, q - 1.0, 0.9, [0.50 * side, 0.74, 0.02], Spot::on(a.b.lift, [0.0, 0.3, 0.9]));
        sees(&mut s, q, Some(you));
        t = a.drives(&mut s, q, to.x + if what == Turn::Over { far.signum() * 0.24 } else { 0.0 }, speed);
    } else {
        t = a.drives(&mut s, set_out, to.x + if what == Turn::Over { far.signum() * 0.24 } else { 0.0 }, speed).max(t);
    }
    if what == Turn::Over {
        s.sound(t - 0.25, "arm.mill.slip", Spot::on(a.b.cart, [-LEG, 0.2, 1.15]), 0.7, 0.9);
        s.cue(t, What::Jolt(0.18));
        t = a.drives(&mut s, t + a.secs(0.35), to.x, 0.6);
    }
    if !said && some { s.say(t - 1.2, Watcher, "pass"); }
    t = a.lifts(&mut s, t - 0.15, level, 0.7).max(t);
    beheld(&mut s, rig, a.b.watch, t - 0.6, 0.8, gap);
    s.say(t - 0.3, Staff, "place");

    // ---- there it is. Whoever has time lets them look into it
    if awake && !blind && cruel > 0.35 {
        let q = a.turns(&mut s, t, 1.0, 180.0 * -side);
        sees(&mut s, q - 0.6, Some(Spot::At(to)));
        s.cue(q, What::Dread(0.7));
        a.looks(&mut s, q - 1.0, 0.8, [0.42 * side, 0.52, 0.98], Spot::At(to));
        let q = q + a.secs(0.5 + 2.4 * (cruel - 0.35));
        t = a.turns(&mut s, q, 1.0, 0.0);
        sees(&mut s, t, Some(you));
    } else if awake && !blind {
        a.looks(&mut s, t - 0.4, 0.7, [0.46 * side, 0.50, -0.10], Spot::on(a.b.lift, [0.0, 0.3, 0.8]));
    }
    let t = a.slides(&mut s, t + 0.1, 0.8, TO_WALL);
    a.ribs(&mut s, t - 0.1, 0.4, 1.0);

    // ---- the hand comes up before their eyes, and lies down on them
    let front = |z: f32| z - HALF;
    let mut z = TRAY + TO_WALL;
    a.palm.t = a.palm.t.max(t - 0.7);
    a.f.makes(&mut s, a.palm.t, 0.7, &if cruel > 0.5 { CLAW } else { FLAT.map(|c| [c[0] - 6.0, c[1] - 8.0]) }, Ease::Soft);
    a.covers(&mut s, front(z), 0.30, 0.9);
    sees(&mut s, a.palm.t - 0.4, Some(Spot::on(rig.arms[a.palm.arm].tool, [0.0, -0.25, 0.0])));
    if awake { s.say(a.palm.t - 0.2, Victim, "hand"); }
    s.cue(a.palm.t, What::Dread(0.8));
    a.looks(&mut s, t - 0.2, 0.9, [0.50 * side, 0.72, 0.34], Spot::on(a.b.lift, [0.0, 0.25, 1.3]));
    let w = a.secs(0.25 + 1.5 * cruel * s.dice.range(0.6, 1.2));
    s.shake(&a.palm, w, 0.003, 5.0);
    s.wait(&mut a.palm, w);
    a.f.makes(&mut s, a.palm.t, 0.5, &FLAT, Ease::Soft);
    a.covers(&mut s, front(z), 0.0, 0.45);
    s.sound(a.palm.t, "arm.mill.felt", Spot::on(a.b.lift, [0.0, HALF, front(z)]), 0.5, 0.9);
    let mut t = a.palm.t + a.secs(0.15 + 0.4 * cruel);
    let here = Quat::from_rotation_y(a.face.to_radians());
    // so far in at a time
    let steps: &[f32] = if cruel > 0.7 { &[0.16, 0.34, 0.52, 0.80, 1.0] } else if cruel > 0.35 { &[0.38, 0.74, 1.0] } else { &[0.55, 1.0] };
    let all = WALL - z;
    // ---- not everybody fits as they are
    let mut lies = here;
    if odd != 0.0 {
        let stop = z + all * 0.30;
        shoves(&mut s, &mut a, t, 0.7, z, stop, here, false);
        t = a.palm.t;
        s.sound(t - 0.05, "arm.mill.groan", gap, 0.8, 0.9);
        s.cue(t, What::Jolt(0.10));
        s.cue(t, What::Hurt(0.35));
        s.shake(&a.palm, 0.8, 0.007, 11.0);
        let w = a.secs(0.9);
        s.wait(&mut a.palm, w);
        s.sound(a.palm.t - 0.5, "arm.mill.strain", gap, 0.5, 1.0);
        s.say(a.palm.t, Staff, "turn");
        let q = a.palm.t;
        a.reaches(&mut s, Vec3::new(-0.44, 0.30, 0.20), Vec3::new(0.1, -0.9, 0.3), Vec3::Z, 0.7, Ease::Soft, [0.0, 0.1, -0.1]);
        // the cup has them by the face, draws them back, turns them, and sets them down on another side
        let mut q = a.sucks(&mut s, q + 0.1, front(stop), 0.3 * cruel);
        s.cue(q, What::Hurt(0.3));
        let cup = |z: f32, y: f32| [0.0, HALF + 0.05 + y, front(z) + 0.012];
        let secs = a.secs(0.8);
        let clear = z - 0.10;
        s.seat(0, q, secs, Spot::on(a.b.lift, [0.0, HALF + 0.002, clear]), here, Ease::Soft);
        a.pulls(&mut s, q, secs, cup(clear, 0.0), Ease::Soft);
        s.sound(q + 0.1, "arm.mill.slide", gap, 0.5, 1.1);
        q += secs;
        let rise = 0.115;
        s.seat(0, q, 0.35, Spot::on(a.b.lift, [0.0, HALF + rise, clear]), here, Ease::Soft);
        a.pulls(&mut s, q, 0.35, cup(clear, rise), Ease::Soft);
        q += 0.35;
        let quarters = if odd.abs() > 100.0 { 2 } else { 1 };
        let mut deg = 0.0;
        for i in 0..quarters {
            let secs = a.secs(s.dice.range(0.7, 1.1));
            deg += if odd < 0.0 { -90.0 } else { 90.0 };
            // (whoever looks at the wall is turned the other way about: it is the same cube)
            let turn = here * Quat::from_rotation_z((deg as f32).to_radians());
            s.seat(0, q, secs, Spot::on(a.b.lift, [0.0, HALF + rise, clear]), turn, Ease::Oil);
            a.cup.t = q;
            s.roll(&a.cup, if blind { -deg } else { deg }, secs, Ease::Oil);
            s.wait(&mut a.cup, secs);
            s.sound(q, "arm.mill.squeak", Spot::on(a.b.lift, [0.0, HALF, clear]), 0.5, 0.9 + 0.1 * i as f32);
            q += secs + if i + 1 < quarters { a.secs(0.4) } else { 0.0 };
            lies = turn;
        }
        s.seat(0, q, 0.28, Spot::on(a.b.lift, [0.0, HALF + 0.002, clear]), lies, Ease::Hit);
        a.pulls(&mut s, q, 0.28, cup(clear, 0.0), Ease::Hit);
        q += 0.28;
        s.sound(q, "arm.mill.set", Spot::on(a.b.tray, [0.0; 3]), 0.7, 0.9);
        s.cue(q, What::Jolt(0.08));
        a.cup.t = q + a.secs(0.2);
        let q = a.pops(&mut s, front(clear));
        if awake { s.say(q + 0.1, Victim, "turn"); }
        z = clear;
        a.palm.t = a.palm.t.max(q - 0.2);
        a.covers(&mut s, front(z), 0.0, 0.8);
        s.sound(a.palm.t, "arm.mill.felt", Spot::on(a.b.lift, [0.0, HALF, front(z)]), 0.5, 0.9);
        t = a.palm.t + 0.12;
    }
    // ---- in
    let (from, all) = (z, WALL - z);
    for (i, k) in steps.iter().enumerate() {
        let last = i + 1 == steps.len();
        let next = if last { to.z } else { from + all * k };
        if what == Turn::Dark && (last || steps.len() > 3 && i + 2 == steps.len()) && i + 2 >= steps.len() && (i + 1 == steps.len()) == (steps.len() <= 3) {
            // the light goes
            for l in FOOT_.into_iter().chain(KNEE).chain([LAMP]) { s.lamp(l, t, 0.05, 0.0); let q = t + s.dice.range(1.9, 2.5) + 0.12 * l as f32; s.lamp(l, q, 0.04, 0.8); s.lamp(l, q + 0.08, 0.04, 0.1); s.lamp(l, q + 0.3, 0.06, 1.0); }
            s.sound(t, "arm.mill.breaker_off", Spot::on(a.b.cart, [0.0, CROWN, 0.0]), 0.8, 1.0);
            s.sound(t + 2.1, "arm.mill.breaker_on", Spot::on(a.b.cart, [0.0, CROWN, 0.0]), 0.6, 1.0);
        }
        let secs = a.secs(s.dice.range(0.7, 1.1) * if cruel > 0.7 { 0.9 } else { 1.1 });
        shoves(&mut s, &mut a, t, secs, z, next, if last { how } else { lies }, last);
        if last { let e = a.palm.t; s.seat(0, e, 0.02, Spot::At(to), how, Ease::Line); }
        let q = s.dice.sign();
        s.fx(t + 0.1, secs, Fx::Dust, Spot::At(Vec3::new(to.x + 0.24 * q, to.y - 0.2, FRONT - 0.03)), [0.0, -0.4, -0.5], 0.35);
        z = next;
        t = a.palm.t + a.secs(0.10 + 0.35 * cruel * s.dice.f());
        // (once it takes the hand away again, to see how they take it)
        if cruel > 0.7 && i == 1 && awake {
            a.palm.t = t;
            a.covers(&mut s, front(z), 0.34, 0.5);
            sees(&mut s, a.palm.t, Some(you));
            let w = a.secs(0.6 + 0.8 * cruel);
            s.wait(&mut a.palm, w);
            a.covers(&mut s, front(z), 0.0, 0.35);
            s.sound(a.palm.t, "arm.mill.felt", Spot::on(a.b.lift, [0.0, HALF, front(z)]), 0.5, 0.9);
            t = a.palm.t + 0.1;
        }
        a.palm.t = t;
    }
    let home = t;
    s.sound(home - 0.05, "arm.mill.stack", gap, 0.9, s.dice.clone().range(0.92, 1.08));
    s.cue(home, What::Jolt(0.16));
    s.cue(home, What::Hurt(0.2));
    s.deed(home + 0.05, Deed::Keep);
    beheld(&mut s, rig, a.b.watch, home + 0.2, 0.9, Spot::on(a.b.lift, [0.0, 0.35, 0.4]));

    // ---- flush? The hand comes away, one finger after the other
    let w = a.secs(0.2 + 0.5 * cruel);
    s.wait(&mut a.palm, w);
    a.f.makes(&mut s, a.palm.t, 0.5, &CLAW, Ease::Soft);
    s.wait(&mut a.palm, 0.18);
    a.covers(&mut s, front(z), 0.26, 0.55);
    sees(&mut s, a.palm.t - 0.2, Some(if blind { Spot::At(to) } else { you }));
    let clear = a.palm.t;
    a.looks(&mut s, clear - 0.5, 0.9, [0.40 * side, 0.50, 0.80], gap);
    let mut end;
    if blind {
        end = answers(&mut s, &mut a, clear, to, cruel, awake);
    } else {
        // knocked level at its corners
        let k = s.dice.int(1, 3);
        let x = 0.17 * s.dice.sign();
        a.knocks(&mut s, Vec3::new(x, 0.10, front(z)), k, 0.35 + 0.5 * cruel);
        if awake { s.say(a.palm.t + 0.2, Victim, "set"); }
        if cruel < 0.45 && some {
            // (there is grease on their brow; it is the only one here who minds)
            a.wipes(&mut s, front(z), 2);
        } else if cruel > 0.6 && some {
            // a finger against the forehead, as one tries a melon
            let on = Vec3::new(0.0, HALF - 0.03, front(z) + 0.16 - 0.17);
            a.f.makes(&mut s, a.palm.t, 0.4, &POINT.map(|c| c), Ease::Soft);
            a.reaches(&mut s, on - Vec3::Z * 0.17, Vec3::new(0.0, -0.10, 1.0), Vec3::NEG_Y, 0.6, Ease::Soft, [0.0, 0.05, -0.05]);
            for i in 0..s.dice.int(2, 3) { s.to(&mut a.palm, Spot::On(a.b.lift, on), 0.13, Ease::Hit); s.sound(a.palm.t, "arm.mill.finger", gap, 0.5, 1.0 + 0.1 * i as f32); s.to(&mut a.palm, Spot::On(a.b.lift, on - Vec3::Z * 0.10), 0.2, Ease::Out); }
        }
        end = a.palm.t;
    }
    s.say(end - 0.2, Staff, if blind { "knock" } else { "set" });
    match what {
        Turn::Leans => end = leans(&mut s, &mut a, end, to, cruel),
        Turn::Hears if some => {
            // somebody a little further along has something to say; it is polite, and waits
            let q = a.looks(&mut s, end, 0.9, [-0.52 * side, 0.55, 0.72], Spot::At(to + Vec3::new(-0.8 * side, 0.02, -0.25)));
            s.say(q - 0.2, Watcher, "new");
            s.go(a.b.jaw, Dof::RX, q + 0.9, 0.3, 14.0, Ease::Soft);
            s.go(a.b.jaw, Dof::RX, q + 1.6, 0.3, 0.0, Ease::Soft);
            end = q + a.secs(1.9);
        }
        _ => if some && s.dice.chance(0.6) { s.say(end + 1.2, Watcher, "new"); },
    }
    // ---- and it goes; the lamp stays on them a little longer, if it is kind
    if cruel < 0.3 && some { a.looks(&mut s, end - 0.3, 0.7, [0.34 * side, 0.66, 0.55], gap); s.lamp(LAMP, end, 0.5, 0.7); end += a.secs(0.8); }
    beheld(&mut s, rig, a.b.watch, end + 0.4, 1.2, Spot::On(a.b.near, Vec3::ZERO));
    let end = a.homes(&mut s, end);
    s.lamp(LAMP, end - 1.5, 0.6, 1.0);
    s.end(end + 0.2);
    s.done()
}
/// The flat of the hand and whoever is under it, from there to there (the middles of the cube on the frame), `secs` long.
fn shoves(s: &mut Score, a: &mut Mason, t: f32, secs: f32, from: f32, to: f32, how: Quat, last: bool) {
    let e = if last { Ease::Soft } else { *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(2)]) };
    s.seat(0, t, secs, Spot::on(a.b.lift, [0.0, HALF + 0.002, to]), how, e);
    a.palm.t = t;
    let tip = match s.told(&a.palm) { Spot::On(_, p) => p, _ => Vec3::ZERO };
    s.to(&mut a.palm, Spot::On(a.b.lift, tip + Vec3::Z * (to - from)), secs, e);
    s.sound(t + 0.03, "arm.mill.slide", Spot::on(a.b.lift, [0.0, 0.1, FRONT]), 0.5 + 0.3 * (to - from), s.dice.clone().range(0.85, 1.05));
    s.cue(t + secs * 0.5, What::Hurt(0.12));
}
/// They knock, from the inside. It puts its head to the wall; and then some knock back.
fn answers(s: &mut Score, a: &mut Mason, t: f32, to: Vec3, cruel: f32, awake: bool) -> f32 {
    let at = Spot::At(to);
    a.reaches(s, Vec3::new(-0.42, 0.30, 0.55), Vec3::new(0.2, -0.8, 0.5), Vec3::Z, 0.7, Ease::Soft, [0.0, 0.05, -0.1]);
    if !awake { return a.palm.t.max(t + 1.0); }
    s.say(t + 0.5, Victim, "blind");
    let mut q = a.looks(s, t + 0.8, 0.9, [0.24, 0.36, 1.06], Spot::on(a.b.lift, [-0.30, 0.30, 1.50]));
    let n = s.dice.int(2, 4);
    for i in 0..n { let step = s.dice.range(0.30, 0.42); s.sound(q + 0.3 + step * i as f32, "arm.mill.knock", at, 0.28, 0.75); }
    q += 0.3 + 0.42 * n as f32 + a.secs(0.7);
    if cruel > 0.45 {
        // the same again, from this side; and waits; and once more
        a.palm.t = a.palm.t.max(q);
        a.knocks(s, Vec3::new(-0.02, HALF - 0.02, FRONT - 0.02), n, 0.5 + 0.4 * cruel);
        q = a.palm.t + a.secs(0.6);
        for i in 0..n + 1 { s.sound(q + 0.22 * i as f32, "arm.mill.knock", at, 0.34, 0.8); }
        s.shake(&a.palm, 0.5, 0.002, 8.0);
        q + 0.24 * n as f32 + a.secs(0.4)
    } else {
        // a palm laid on the back of whoever it is, for a while
        a.palm.t = a.palm.t.max(q);
        a.f.makes(s, q, 0.6, &FLAT, Ease::Soft);
        a.covers(s, FRONT - 0.01, 0.0, 0.8);
        let w = a.secs(1.4);
        s.wait(&mut a.palm, w);
        a.palm.t
    }
}
/// Ten rows breathe out. It has its hand on them until they have done.
fn leans(s: &mut Score, a: &mut Mason, t: f32, to: Vec3, cruel: f32) -> f32 {
    let q = t + 0.5;
    s.sound(q, "arm.mill.groan", Spot::At(to + Vec3::Y * 0.5), 1.0, 0.6);
    s.hum_to(q, 3.2, "arm.on.mill.strain", Spot::At(to + Vec3::Y * 0.8), [0.5, 0.1], [0.7, 0.55]);
    s.cue(q + 0.2, What::Jolt(0.30));
    s.say(q + 0.3, Watcher, "lean");
    for i in 0..5 { let x = MIDST + 2.0 - 1.0 * i as f32 + s.dice.range(-0.2, 0.2); let r = s.dice.int(1, 5) as f32; s.fx(q + 0.15 * i as f32, 1.3, Fx::Dust, Spot::at([x, 0.16 + HIGH * r, FRONT - 0.02]), [0.0, -0.8, -0.35], 0.6); }
    a.palm.t = a.palm.t.max(q - 0.2);
    a.f.makes(s, a.palm.t, 0.3, &FLAT.map(|c| [c[0] + 4.0, c[1]]), Ease::Soft);
    let tip = Vec3::new(-0.40, 0.78, FRONT - 0.045);
    a.reaches(s, tip, Vec3::new(-0.10, 1.0, 0.0), Vec3::Z, 0.45, Ease::Snap, [0.0, 0.0, -0.16]);
    s.sound(a.palm.t, "arm.mill.press", Spot::On(a.b.lift, tip), 0.6, 0.9);
    s.shake(&a.palm, 2.2, 0.005, 9.0);
    a.looks(s, q, 0.6, [0.30, 0.95, 0.70], Spot::At(to + Vec3::new(0.3, 1.1, -0.25)));
    a.looks(s, q + 1.2, 0.8, [-0.10, 0.90, 0.60], Spot::At(to + Vec3::new(-0.9, 0.6, -0.25)));
    s.wait(&mut a.palm, 2.2 + 0.6 * cruel);
    // (as one calms a horse)
    for _ in 0..2 { a.reaches(s, tip - Vec3::Z * 0.05, Vec3::new(-0.10, 1.0, 0.0), Vec3::Z, 0.18, Ease::Out, [0.0; 3]); a.reaches(s, tip, Vec3::new(-0.10, 1.0, 0.0), Vec3::Z, 0.16, Ease::Hit, [0.0; 3]); s.sound(a.palm.t, "arm.mill.felt", Spot::On(a.b.lift, tip), 0.5, 0.9); }
    a.palm.t + 0.2
}

// ------------------------------------------------------------------------------------------------ somebody is wanted

fn fetches(rig: &Rig, spec: &Spec, j: &Job, option: u8) -> Score {
    let mut s = Score::new(rig, j.seed);
    let some = j.has & Part::Head.bit() != 0;
    let awake = j.awake && some;
    let cruel = j.cruel;
    let (yard, fire) = (option == 3, option == 4);
    let n = (j.place & 127) as usize % (COLS * ROWS);
    let inward = j.place & 128 != 0;
    let put = place(spec, n as u16 | if inward { 128 } else { 0 });
    let (from, how) = (Vec3::from(put.translation), Quat::from_mat3a(&put.matrix3));
    let mut a = Mason::new(&mut s, rig, cruel, true);
    let you = Spot::On(a.b.you, Vec3::ZERO);
    let gap = Spot::At(Vec3::new(from.x, from.y, FRONT));
    let side = s.dice.sign();
    s.block(0, HALF);
    s.fight(0, 0.0, 0.1, j.fight * 0.6);
    s.seat(0, 0.0, 0.0, Spot::At(from), how, Ease::Line);
    sees(&mut s, 0.0, Some(Spot::on(a.b.watch, [0.0; 3])));

    // ---- it looks along the rows, and asks: first for somebody who is not it
    let (r, c) = (n / COLS, n % COLS);
    let mut wrong = vec![];
    if c > 0 { wrong.push(n - 1); }
    if c + 1 < COLS { wrong.push(n + 1); }
    if r > 0 { wrong.push(n - COLS); }
    let wrong = place(spec, *s.dice.pick(&wrong) as u16);
    let w = Vec3::from(wrong.translation);
    s.say(0.9, Staff, if fire { "fire" } else { "ask" });
    let on = a.goes_to(&mut s, 0.35, w, 1.0);
    let q = a.looks(&mut s, on - 1.6, 1.3, [0.45 * side, 0.48, 0.55], Spot::At(w - Vec3::Z * 0.25));
    beheld(&mut s, rig, a.b.watch, 0.6, 1.4, a.maw());
    s.lamp(LAMP, q - 0.4, 0.5, 1.35);
    a.palm.t = on - 0.6;
    let t;
    if fire {
        // the oldest: does anybody lie there still? Three times, and time to answer
        a.goes_to(&mut s, a.neck.t.max(on) + 0.2, from, 0.7);
        let q = a.looks(&mut s, a.neck.t + 0.4, 0.9, [0.40 * side, 0.50, 0.62], gap);
        a.palm.t = a.palm.t.max(q - 0.2);
        for i in 0..3 {
            a.knocks(&mut s, Vec3::new(0.0, HALF + 0.02, FRONT - 0.02), 1, 0.35 + 0.15 * i as f32);
            let w = a.secs(0.7 + 0.5 * i as f32 * (1.0 - 0.4 * cruel));
            s.wait(&mut a.palm, w);
        }
        if awake { s.lid(0, 0, a.palm.t - 0.5, 0.2, Some(0.35)); s.lid(0, 1, a.palm.t - 0.4, 0.2, Some(0.35)); s.lid(0, 0, a.palm.t + 1.2, 0.3, None); s.lid(0, 1, a.palm.t + 1.2, 0.3, None); }
        s.say(a.palm.t + 0.2, Watcher, "fire");
        t = a.palm.t + a.secs(0.5);
    } else {
        // a finger goes to the number, and taps; no. And the next, and the next
        let point = |x: f32| Vec3::new(x, HALF + 0.03, FRONT - 0.015);
        a.f.makes(&mut s, a.palm.t, 0.6, &POINT, Ease::Soft);
        let way = Vec3::new(0.12, -0.14, 1.0);
        a.reaches(&mut s, point(0.02) - Vec3::Z * 0.16, way, Vec3::NEG_Y, 0.8, Ease::Soft, [0.0, 0.1, -0.1]);
        for i in 0..s.dice.int(1, 2) { s.to(&mut a.palm, Spot::On(a.b.lift, point(0.02)), 0.14, Ease::Hit); s.sound(a.palm.t, "arm.mill.finger", Spot::At(w), 0.5, 0.9 + 0.1 * i as f32); s.to(&mut a.palm, Spot::On(a.b.lift, point(0.02) - Vec3::Z * 0.10), 0.24, Ease::Out); }
        s.say(a.palm.t + 0.1, Watcher, "ask");
        let w = a.secs(0.5 + 0.7 * s.dice.f());
        s.wait(&mut a.palm, w);
        // no: it shakes its head, as far as that can be shaken
        for k in [0.10f32, -0.08, 0.0] { let m = [0.45 * side + k, 0.48, 0.55]; s.to(&mut a.neck, Spot::on(a.b.lift, m), 0.22, Ease::Soft); }
        let on = a.goes_to(&mut s, a.palm.t.max(a.neck.t), from, 0.7);
        let q = a.looks(&mut s, on - 0.6, 0.7, [0.40 * side, 0.46, 0.66], gap);
        a.palm.t = a.palm.t.max(on - 0.1);
        a.reaches(&mut s, point(-0.02), way, Vec3::NEG_Y, 0.3, Ease::Hit, [0.0; 3]);
        s.sound(a.palm.t, "arm.mill.finger", gap, 0.6, 1.1);
        s.say(a.palm.t + 0.2, Staff, if yard { "yard" } else { "found" });
        t = q.max(a.palm.t) + a.secs(0.5);
    }
    sees(&mut s, t - 0.4, Some(if inward { Spot::At(from + Vec3::Z) } else { you }));
    beheld(&mut s, rig, a.b.watch, t - 0.6, 0.7, gap);
    a.hand_home(&mut s, 0.9);

    // ---- the tray goes out under them, and the cup comes onto the face
    let front = |z: f32| z - HALF;
    let at = a.slides(&mut s, t, 0.7, TO_WALL);
    a.ribs(&mut s, t, 0.4, 1.0);
    a.looks(&mut s, t - 0.1, 0.8, [0.52 * side, 0.70, 0.50], Spot::on(a.b.lift, [0.0, 0.25, 1.45]));
    let mut t = a.sucks(&mut s, at - 0.9, front(from.z), cruel);
    s.cue(t - 0.4, What::Hurt(0.25));
    s.cue(t - 0.8, What::Dread(0.6));
    // out: at first not, and then with a jerk
    let still = Spot::on(a.b.lift, [0.0, HALF + 0.05, front(from.z) + 0.012]);
    let _ = still;
    s.shake(&a.cup, a.secs(0.7), 0.006, 12.0);
    s.sound(t, "arm.mill.strain", gap, 0.6, 0.9);
    s.cue(t + 0.2, What::Jolt(0.06));
    t += a.secs(0.75);
    let z0 = from.z;
    let end = TRAY + TO_WALL;
    let steps: &[f32] = if cruel > 0.6 { &[0.14, 0.40, 1.0] } else { &[0.22, 1.0] };
    let mut z = z0;
    // (as they lie; and square on the tray at the end of it)
    let tidy = yaw(if inward { 180.0 } else { 0.0 }) * Quat::from_rotation_z(rolled(n).to_radians());
    for (i, k) in steps.iter().enumerate() {
        let next = z0 + (end - z0) * k;
        let secs = a.secs(if i + 1 == steps.len() { s.dice.range(1.0, 1.5) } else { 0.34 });
        let e = if i + 1 == steps.len() { Ease::Soft } else { Ease::Snap };
        s.seat(0, t, secs, Spot::on(a.b.lift, [0.0, HALF + 0.002, next]), tidy, e);
        a.pulls(&mut s, t, secs, [0.0, HALF + 0.052, front(next) + 0.012], e);
        s.sound(t, "arm.mill.slide", gap, 0.55, s.dice.clone().range(0.9, 1.15));
        if i == 0 { s.sound(t, "arm.mill.give", gap, 0.8, 0.9); s.cue(t + 0.1, What::Jolt(0.12)); }
        s.fx(t, secs + 0.4, Fx::Dust, Spot::At(Vec3::new(from.x, from.y - 0.22, FRONT)), [0.0, -0.3, -0.6], 0.8);
        z = next;
        t += secs + if i + 1 < steps.len() { a.secs(0.25 + 0.7 * cruel) } else { 0.0 };
    }
    let _ = z;
    a.cup.t = t + 0.1;
    let off = a.pops(&mut s, front(end));
    a.face = if inward { 180.0 } else { 0.0 };
    // (the tray has them from here on)
    let roll = Quat::from_rotation_z(rolled(n).to_radians());
    let (on, q) = a.on_tray();
    s.seat(0, t, 0.02, on, q * roll, Ease::Line);
    sees(&mut s, off, Some(if inward { gap } else { you }));
    if awake { s.say(off + 0.4, Victim, if fire { "fire" } else { "drawn" }); }
    let back = a.slides(&mut s, off + 0.15, 0.7, 0.0);
    let fast = a.ribs(&mut s, back - 0.2, 0.35, 0.0);

    // ---- and there is a hole where they were; and everybody looks at it
    s.say(fast + 0.2, Watcher, "gap");
    s.cue(fast, What::Dread(0.4));
    let q = a.looks(&mut s, fast - 0.4, 0.9, [0.34 * side, 0.60, 1.02], Spot::At(from));
    s.lamp(LAMP, q - 0.3, 0.4, 1.0);
    let mut t = q + a.secs(1.0 + 0.8 * cruel);
    // whoever has lain with the face to the wall is turned round once: so that is what they look like
    if inward { t = a.turns(&mut s, t, 1.2, 0.0); sees(&mut s, t, Some(you)); }
    if yard && some {
        // washed, and turned until it is the better side
        a.looks(&mut s, t - 0.3, 0.8, [0.40 * side, 0.78, 0.02], Spot::on(a.b.lift, [0.0, 0.28, 0.75]));
        a.palm.t = a.palm.t.max(t);
        let k = s.dice.int(2, 4);
        a.wipes(&mut s, front(TRAY), k);
        a.hand_home(&mut s, 0.8);
        let q = a.palm.t - 0.5;
        if awake { s.say(q, Victim, "yard"); }
        let q = a.turns(&mut s, q, 0.8, 32.0 * side);
        let w = a.secs(0.4);
        let q = a.turns(&mut s, q + w, 1.0, -26.0 * side);
        t = a.turns(&mut s, q + w, 0.7, 0.0);
        sees(&mut s, t, Some(you));
    }

    // ---- to the far end, down before the hoist, and out onto it
    a.looks(&mut s, t - 0.2, 0.9, [0.48 * side, 0.80, 0.05], Spot::on(a.b.lift, [0.0, 0.3, 0.9]));
    s.go(a.b.hoist, Dof::Y, (t - 1.0).max(0.1), 0.02, 0.0, Ease::Line);
    let y = a.y.min(1.9).max(TABLE[1] - LOW);
    let q = a.lifts(&mut s, t, y, 0.9);
    let on = a.drives(&mut s, (t + 0.3).max(q - 1.8), HOIST[0], 0.9).max(q);
    let down = a.lifts(&mut s, on, TABLE[1] - LOW, 0.9);
    let at = a.slides(&mut s, down - 0.1, 0.6, TO_TABLE);
    a.ribs(&mut s, at - 0.35, 0.4, 1.0);
    let held = front(TRAY + TO_TABLE);
    let q = a.sucks(&mut s, down - 0.5, held, 0.2 * cruel);
    let q = q.max(at + 0.1);
    let secs = a.secs(1.3);
    let lies = Spot::on(a.b.hoist, [0.0, HALF + 0.006, 0.0]);
    let last = yaw(a.face) * roll;
    s.seat(0, q, secs, lies, last, Ease::Soft);
    a.pulls(&mut s, q, secs, [0.0, HALF + 0.052, front(HOIST[2]) + 0.012], Ease::Soft);
    s.sound(q + 0.1, "arm.mill.slide", lies, 0.5, 1.1);
    a.cup.t = q + secs + 0.08;
    let off = a.pops(&mut s, front(HOIST[2]));
    a.slides(&mut s, off - 0.2, 0.5, 0.0);
    a.looks(&mut s, off - 0.4, 0.9, [0.30 * side, 0.90, -0.70], lies);
    let left = a.lifts(&mut s, off + 0.2, OVER + 0.05, 1.1);
    let away = a.homes(&mut s, left);
    // ---- up; or on, along the belt
    let q = left + a.secs(1.6);
    let out = match j.kind { 1 => 1, 2 => 2, _ => if fire { 1 } else { 0 } };
    let mut done;
    if out == 1 {
        for r in a.b.goes { s.spin(r, Vec3::Z, q, 0.3, 1.0); }
        s.hum(q, 4.0, "arm.on.mill.rollers", lies, 0.4, 0.9);
        done = s.seat(0, q + 0.2, 3.6, rig.at("out.1"), last, Ease::Oil);
        for r in a.b.goes { s.spin(r, Vec3::Z, done, 0.4, 0.0); }
    } else {
        let high = if out == 2 { 2.0 } else { 5.0 - HOIST[1] };
        let secs = 1.2 + high / 0.85;
        done = s.go(a.b.hoist, Dof::Y, q, secs, high, Ease::Soft);
        s.hum(q, secs, "arm.on.mill.chainrun", Spot::On(a.b.hoist, Vec3::ZERO), 0.5, 0.9);
        s.sound(q, "arm.mill.hoist", lies, 0.6, 0.9);
        s.sound(done, "arm.mill.latch", lies, 0.5, 0.8);
        if out == 2 { done = s.seat(0, done + 0.2, 2.6, rig.at("out.2"), last, Ease::Oil); }
    }
    beheld(&mut s, rig, a.b.watch, q + 0.5, 1.0, Spot::On(a.b.near, Vec3::ZERO));
    s.deed(done + 0.05, Deed::Serve(option - 2));
    // (the platform waits up there, out of the way)
    s.end(done.max(away) + 0.3);
    s.done()
}

// ------------------------------------------------------------------------------------------------ when nobody wants anything

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    let s = n.seed as u64;
    super::idle::knows(rig, p, n, [[-2.0, 1.0, -2.2], [3.4, 2.7, -1.0]]);
    let b = |n: &str| rig.bone(n);
    let c = n.clock;
    let near = since(n.clocks.near, 0.75, 2.6);
    // ---- it breathes, whatever it is at
    let breath = (c * 0.95 + 0.9 * stir(c * 0.21, s ^ 1)).sin();
    p.grow[b("lung") as usize] = Vec3::new(1.0 + 0.07 * breath, 1.0 + 0.05 * breath, 1.0 + 0.03 * breath);
    for (n, q) in [("cage0", 1.0f32), ("cage1", -1.0)] { p.turn(b(n), Vec3::Z, q * (1.1 * breath + 0.4)); }
    let dim = |k: u64, rate: f32| 1.0 - 0.10 * (0.5 + 0.5 * stir(c * rate, s ^ k)) - if stir(c * 0.7, s ^ (k + 40)) > 0.93 { 0.5 * (0.5 + 0.5 * stir(c * 17.0, s ^ k)) } else { 0.0 };
    for i in FOOT_ { p.lamp[i] = 0.85 * dim(10 + i as u64, 1.3); }
    for i in KNEE { p.lamp[i] = 0.95 * dim(10 + i as u64, 2.1); }
    p.lamp[LAMP] = 1.0 + 0.10 * stir(c * 2.6, s ^ 9);
    // ---- the hand lies over the beam, the cup hangs, the head goes along the rows, and stays a while where it likes it
    let lift = b("lift");
    let arm = |n: &str| rig.arm(n);
    let still = |at: Spot, way: Way, roll: f32| Some(Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll, open: 0.0, shake: Vec3::ZERO });
    let laid = Vec3::from(LAID) + Vec3::Y * 0.008 * stir(c * 0.6, s ^ 20);
    p.reach[arm("palm")] = still(Spot::On(lift, laid), Way::DOWN, palm(rig, arm("palm"), Vec3::from(LAID) + Vec3::new(HOME[0], LOW + HOME[1], 0.0), Vec3::NEG_Y, Vec3::X));
    p.reach[arm("cup")] = still(Spot::on(lift, [HUNG[0] + 0.012 * stir(c * 0.5, s ^ 21), HUNG[1] + 0.02 * breath, HUNG[2]]), Way::dir([0.03 * stir(c * 0.4, s ^ 22), -1.0, 0.15]), 0.0);
    let m = Vec3::from(MOUTH) + Vec3::new(0.34 * stir(c * 0.13, s ^ 23), 0.16 * stir(c * 0.17, s ^ 24) + 0.02 * breath, 0.12 * stir(c * 0.15, s ^ 25));
    let looks = Vec3::new(-1.3 + 1.7 * stir(c * 0.09, s ^ 26), -0.4 + 0.9 * stir(c * 0.12, s ^ 27), FRONT);
    p.reach[arm("neck")] = still(Spot::On(lift, m), Way::To(Spot::On(lift, looks)), 0.0);
    let rope = |y: f32, m: Vec3| ((Vec3::new(m.x, LOW + y + m.y, m.z) - Vec3::from(GULLET)).length() * 1.10 + 0.42).clamp(1.3, 5.2);
    p.cords[rig.cord("neck")].long = Some(rope(HOME[1], m));
    p.turn(b("jaw"), Vec3::X, 2.0 + 2.0 * breath);
    p.turn(b("hang"), Vec3::X, 1.2 * stir(c * 0.8, s ^ 30));
    p.turn(b("hang"), Vec3::Z, 1.2 * stir(c * 0.7, s ^ 31));
    Fingers::of(rig, "palm").lives(p, &[[0.0; 2]; 5], c, s ^ 32, 2.4);
    // ---- whoever is in the wall follows the light; or you
    let w = b("watch");
    let here = Vec3::new(HOME[0], LOW + HOME[1], 0.0) + looks * Vec3::new(1.0, 1.0, 0.0) + Vec3::new(0.0, 0.0, -0.6);
    let to = here.lerp(n.eyes.unwrap_or(here), near);
    p.slide(w, to - Vec3::new(0.0, 1.7, -3.4));
    // ---- and what it does between two jobs. How many rows there are it knows (`Now::state`: how full the wall is)
    let rows = ((n.state * ROWS as f32).floor() as usize).clamp(1, ROWS);
    super::idle::acts(rig, spec, p, n, "stacker", 17.0, &|q, i| act(rig, spec, q, i, rows));
    super::idle::notices(rig, spec, p, n, "stacker", &|q| notices(rig, spec, q, n.state));
}

/// One of the things it does by itself, and home again.
fn act(rig: &Rig, spec: &Spec, s: &mut Score, i: u64, rows: usize) {
    let mut a = Mason::new(s, rig, 0.35, false);
    let k = (i as usize + s.dice.below(2) * 3) % 6;
    // (somebody in a row that there is, not too far off)
    let r = (3 + s.dice.int(-1, 1)).clamp(0, rows as i32 - 1) as usize;
    let who = Vec3::from(place(spec, (r * COLS + s.dice.int(3, 7) as usize) as u16).translation);
    let gap = Spot::At(who - Vec3::Z * HALF);
    let end = match k {
        // the line is let down before the wall, and looked at until it hangs still: it is never quite plumb
        0 => {
            let on = a.drives(s, 0.5, HOME[0] - s.dice.clone().range(0.7, 1.5), 0.8);
            let long = 3.9;
            s.go(a.b.string, Dof::Long, on, 1.9, long, Ease::Oil);
            s.go(a.b.bob, Dof::Y, on, 1.9, -long, Ease::Oil);
            s.hum(on, 1.9, "arm.on.mill.wire", Spot::On(a.b.hang, Vec3::ZERO), 0.25, 1.2);
            s.sound(on + 1.9, "arm.mill.tick", Spot::On(a.b.bob, Vec3::ZERO), 0.4, 1.0);
            let q = a.looks(s, on + 0.6, 1.4, [-1.05, 0.25, -1.75], Spot::on(a.b.lift, [-0.60, -0.9, -1.16]));
            let mut t = on + 1.7;
            for k in [1.6f32, -1.2, 0.85, -0.6, 0.4, -0.25, 0.0] { t = s.go(a.b.hang, Dof::RX, t, 0.9, k, Ease::Soft); }
            // (one of its fingers has pushed it)
            s.go(a.b.string, Dof::Long, t.max(q), 1.6, 0.0, Ease::Soft);
            s.go(a.b.bob, Dof::Y, t.max(q), 1.6, 0.0, Ease::Soft);
            t.max(q) + 0.5
        }
        // one stands out by a hair, and is knocked home
        1 => {
            let on = a.goes_to(s, 0.4, who, 0.9);
            let q = a.looks(s, on - 0.8, 1.0, [0.42, 0.50, 0.75], gap);
            a.palm.t = q - 0.3;
            let n = s.dice.int(2, 3);
            a.knocks(s, Vec3::new(0.16, 0.12, FRONT - 0.02), n, 0.4);
            s.wait(&mut a.palm, 0.5);
            a.knocks(s, Vec3::new(-0.10, 0.36, FRONT - 0.02), 1, 0.3);
            a.palm.t + 0.2
        }
        // a brow is wiped
        2 => {
            let on = a.goes_to(s, 0.4, who, 0.9);
            let q = a.looks(s, on - 0.8, 1.0, [-0.44, 0.62, 0.72], gap);
            a.palm.t = q - 0.4;
            a.wipes(s, FRONT - 0.02, 2);
            a.gapes(s, a.palm.t - 0.6, 0.4, 12.0);
            a.gapes(s, a.palm.t + 0.4, 0.4, 0.0);
            a.palm.t + 0.6
        }
        // the row is counted, with a finger; and once more, for it was another number
        3 => {
            let y = who.y - HALF - LOW;
            let up = a.lifts(s, 0.4, y, 1.0);
            a.f.makes(s, 0.6, 0.6, &POINT, Ease::Soft);
            a.palm.t = 0.8;
            let point = |x: f32, z: f32| Vec3::new(x, HALF + 0.05, FRONT - 0.05 - z);
            a.reaches(s, point(-0.95, 0.12), Vec3::new(-0.3, -0.15, 1.0), Vec3::NEG_Y, 1.0, Ease::Soft, [0.0, 0.1, -0.1]);
            a.looks(s, up - 0.6, 0.9, [-0.50, 0.60, 0.45], Spot::on(a.b.lift, [-0.7, 0.3, 1.5]));
            for (i, x) in [-0.95f32, -0.42, 0.11, 0.11, -0.42].into_iter().enumerate() {
                if i == 3 { s.wait(&mut a.palm, 0.7); }
                a.reaches(s, point(x, 0.10), Vec3::new(x * 0.3, -0.15, 1.0), Vec3::NEG_Y, 0.42, Ease::Soft, [0.0, 0.03, -0.02]);
                a.reaches(s, point(x, 0.0), Vec3::new(x * 0.3, -0.15, 1.0), Vec3::NEG_Y, 0.13, Ease::Hit, [0.0; 3]);
                s.sound(a.palm.t, "arm.mill.finger", Spot::On(a.b.lift, point(x, 0.0)), 0.3, 1.0);
                a.reaches(s, point(x, 0.09), Vec3::new(x * 0.3, -0.15, 1.0), Vec3::NEG_Y, 0.2, Ease::Out, [0.0; 3]);
            }
            a.palm.t + 0.3
        }
        // it holds its lamp to one of them, and measures, though it knows
        4 => {
            let on = a.goes_to(s, 0.5, who, 0.7);
            let q = a.looks(s, on - 0.9, 1.3, [0.10, 0.36, 0.96], gap);
            s.lamp(LAMP, q - 0.4, 0.5, 1.5);
            let q = a.measures(s, q + 0.4, 0.50);
            let q = a.looks(s, q, 0.8, [0.36, 0.42, 1.0], gap);
            q + 1.0
        }
        // it greases a gap that is not there yet
        _ => { let on = a.drives(s, 0.5, HOME[0] - 0.8, 0.8); let q = a.looks(s, on - 0.4, 0.9, [0.40, 0.55, -1.45], Spot::on(a.b.lift, PAIL)); a.palm.t = on; for i in 0..4 { let up = if i % 2 == 0 { 0.10 } else { 0.0 }; a.reaches(s, Vec3::from(LAID) + Vec3::new(-up, up * 0.6, -0.04 * i as f32), Vec3::new(-up * 2.0, -1.0, 0.0), Vec3::X, 0.30, if i % 2 == 0 { Ease::Soft } else { Ease::Hit }, [0.0; 3]); if i % 2 == 1 { s.sound(a.palm.t, "arm.mill.finger", Spot::on(a.b.lift, LAID), 0.35, 1.0 + 0.05 * i as f32); } } a.palm.t.max(q) + 0.8 }
    };
    a.homes(s, end);
}
/// Somebody has come: it turns its lamp on them, holds what it measures with to either side of them, and shows them where there is still room.
fn notices(rig: &Rig, spec: &Spec, s: &mut Score, full: f32) {
    let mut a = Mason::new(s, rig, 0.35, false);
    let free = ((full * (COLS * ROWS) as f32).round() as usize).min(COLS * ROWS - 1);
    let to = Vec3::from(place(spec, free as u16).translation);
    let near = |p: P3| Spot::On(a.b.near, p.into());
    let you = Spot::On(a.b.you, Vec3::ZERO);
    // ---- the head comes down to where one's face is
    a.neck.t = 0.25;
    s.point(&a.neck, Way::To(you), 0.7);
    s.to(&mut a.neck, near([0.0, 0.10, 0.62]), 1.5, Ease::Stalk);
    s.pays(rig, rig.cord("neck"), 0.25, 1.4, 5.0, Ease::Soft);
    s.lamp(LAMP, 0.6, 0.8, 1.5);
    a.gapes(s, 0.9, 0.5, 17.0);
    let t = a.measures(s, 1.7, 0.50);
    a.gapes(s, t, 0.4, 0.0);
    // ---- the hand comes up: stay where you are. And then: there
    a.palm.t = 0.7;
    a.f.makes(s, 0.7, 0.7, &FLAT, Ease::Soft);
    a.reaches(s, Vec3::new(-0.52, 1.06, -1.20), Vec3::new(-0.06, 1.0, -0.10), Vec3::NEG_Z, 1.0, Ease::Soft, [0.0, 0.1, -0.2]);
    a.palm.t = t - 0.2;
    a.f.makes(s, a.palm.t, 0.6, &POINT, Ease::Soft);
    let from = Vec3::new(HOME[0], LOW + HOME[1], 0.0);
    let way = (to - from - Vec3::new(-0.8, 0.5, -0.3)).normalize_or(Vec3::Z);
    a.reaches(s, Vec3::new(-0.66, 0.72, 0.12) + way * 0.42, way, Vec3::NEG_Y, 1.0, Ease::Soft, [0.0, 0.16, -0.12]);
    for _ in 0..2 { let tip = Vec3::new(-0.66, 0.72, 0.12) + way * 0.42; s.to(&mut a.palm, Spot::On(a.b.lift, tip + way * 0.09), 0.2, Ease::Out); s.to(&mut a.palm, Spot::On(a.b.lift, tip), 0.3, Ease::Soft); }
    // it looks there itself, and back at one
    a.neck.t = t + 0.4;
    s.point(&a.neck, Way::To(Spot::At(to - Vec3::Z * HALF)), 0.6);
    s.wait(&mut a.neck, 1.5);
    s.point(&a.neck, Way::To(you), 0.6);
    s.wait(&mut a.neck, 6.0);
    s.end(a.neck.t);
}
