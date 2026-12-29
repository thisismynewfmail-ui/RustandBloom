//! Gloves that are not the porter's: the white one of whoever hands things out, the grey ones of whoever tries them. How an arm is made that ends in one; how such a glove comes to stand in the room; and how it has hold of
//! something, whether that is a part of the machine or what is being made there. (How a glove is measured, and how it shuts, is in `porter_hands.rs`.)

use super::cradle;
use super::porter_hands::{self as hands, aim, cotton, finger, stands, Shape, Whose};
use super::*;
use crate::kit::{Id, P3};
use crate::paint::{Facing, Stuff, Tile};
use crate::rig::{Arm, Reach, Spot, Way};
use crate::score::{Dof, Ease, Hand};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI};

/// Which stretch of an arm is being dressed: from the shoulder to the elbow, from there to the wrist, and the wrist itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stretch { Over, Under, Wrist }

/// An arm on whatever is being made just now, its shoulder here, hanging from it (or standing on it, as `deg` says), so long over and under the elbow. `big`: how large its glove is, 1 as anybody's; `glove`: what that
/// is made of, if it is not white cotton. `dress` puts something on each stretch of it, along +y, so long as it is told. Says which arm it is. (Its glove goes the shortest way: how it stands does not depend on where the shoulder is.)
#[allow(clippy::too_many_arguments)]
pub fn arm(k: &mut Bench, name: &str, at: P3, deg: P3, long: [f32; 2], big: f32, right: bool, glove: Option<Stuff>, black: bool, dress: &dyn Fn(&mut Bench, Stretch, f32)) -> usize {
    let (l1, l2) = (long[0], long[1]);
    let (lift, lead) = (0.06, 0.01);
    let foot = k.bone_r(&format!("{name}.foot"), at, deg);
    let part = |k: &mut Bench, on: Id, what: &str, at: P3| k.on(on, |k| k.bone(&format!("{name}.{what}"), at));
    let upper = part(k, foot, "upper", [0.0, lift, -lead]);
    let fore = part(k, upper, "fore", [0.0, l1, 0.0]);
    let wrist = part(k, fore, "wrist", [0.0, l2, 0.0]);
    let tool = part(k, wrist, "tool", [0.0; 3]);
    k.on(upper, |k| dress(k, Stretch::Over, l1));
    k.on(fore, |k| dress(k, Stretch::Under, l2));
    k.on(wrist, |k| dress(k, Stretch::Wrist, 0.0));
    let since = k.tiles.len();
    hands::glove(k, name, tool, if right { 1.0 } else { -1.0 }, big, black, Whose::Nobody);
    if let Some(m) = glove {
        let white = cotton(false).ramp;
        for (i, t) in k.tiles[since..].iter_mut().enumerate().filter(|(_, t)| t.stuff.ramp == white) { *t = Tile::of(m, t.w, t.h, Facing::Side, crate::dice::mix(i as u64 + 77)); }
    }
    let all = l1 + l2;
    let hangs = k.rest_of(foot).transform_vector3(Vec3::Y).y < -0.5;
    let home = if hangs { (Vec3::new(0.0, all * 0.84, 0.26), Vec3::new(0.0, 1.0, 0.06).normalize()) } else { (Vec3::new(0.0, -all * 0.62, -0.45), Vec3::new(0.0, -1.0, -0.12).normalize()) };
    k.arms.push(Arm { name: name.into(), foot, upper, fore, wrist, tool, lift, lead, l1, l2, l3: hands::HOLD * big, bend: 1.0, fingers: vec![], home, free: false });
    k.shortest.push(k.arms.len() - 1);
    k.arms.len() - 1
}

/// Such an arm in a rig: which it is, what its glove is on, the two joints of each finger, how large it is, and whose side it is of (1 a right one).
#[derive(Clone, Copy, Debug)]
pub struct Glove { pub arm: usize, pub tool: Id, pub f: [[Id; 2]; 5], pub big: f32, pub side: f32 }
impl Glove {
    pub fn of(rig: &Rig, name: &str, big: f32, right: bool) -> Glove {
        let arm = rig.arm(name);
        Glove { arm, tool: rig.arms[arm].tool, f: [0, 1, 2, 3, 4].map(|n| finger(name, n).map(|b| rig.bone(&b))), big, side: if right { 1.0 } else { -1.0 } }
    }
    fn l3(&self) -> f32 {
        hands::HOLD * self.big
    }

    // ------------------------------------------------------------- how it has hold of something

    /// How a thing lies in it that it has shut its hand about, there where `at` is on the thing, which is so thick (from its middle to its skin): `fingers`: which way they go across it, `palm`: which way the palm looks,
    /// both as the thing is measured.
    pub fn round(&self, at: Vec3, r: f32, fingers: Vec3, palm: Vec3) -> Affine3A {
        self.with(at, Vec3::new(0.0, -0.098 * self.big, -0.026 * self.big - r), fingers, palm)
    }
    /// The same for something that lies on its open hand: `at` is where it touches it.
    pub fn under(&self, at: Vec3, fingers: Vec3, up: Vec3) -> Affine3A {
        self.with(at, Vec3::new(0.0, -0.080 * self.big, -0.026 * self.big), fingers, up)
    }
    /// And for what is thin, between two fingers and the thumb.
    pub fn edge(&self, at: Vec3, fingers: Vec3, palm: Vec3) -> Affine3A {
        self.with(at, Vec3::new(self.side * 0.026, -0.128, -0.076) * self.big, fingers, palm)
    }
    fn with(&self, at: Vec3, there: Vec3, fingers: Vec3, palm: Vec3) -> Affine3A {
        Affine3A::from_translation(there) * Affine3A::from_quat(stands(fingers, palm).inverse()) * Affine3A::from_translation(-at)
    }

    // ------------------------------------------------------------- in a score

    /// Its wrist is there at that second, and stands like that: it sets out `long` before, or as soon as it has done its last.
    #[allow(clippy::too_many_arguments)]
    pub fn goes(&self, s: &mut Score, h: &mut Hand, wrist: Affine3A, t: f32, long: f32, e: Ease, arc: P3) {
        let (_, q, at) = wrist.to_scale_rotation_translation();
        let (d, roll) = aim(q);
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.06);
        s.point(h, Way::Dir(d), long * 0.92);
        // (round by the shorter way)
        let was = s.rolled_to(h.arm);
        s.roll(h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.92, Ease::Soft);
        s.over(h, Spot::At(at + d * self.l3()), long, e, arc);
    }
    /// What it has, and which lies in it like that, is there at that second.
    #[allow(clippy::too_many_arguments)]
    pub fn brings(&self, s: &mut Score, h: &mut Hand, lies: Affine3A, thing: Affine3A, t: f32, long: f32, e: Ease, arc: P3) {
        self.goes(s, h, thing * lies.inverse(), t, long, e, arc);
    }
    /// It is shut like that within so long.
    pub fn shape(&self, s: &mut Score, t: f32, long: f32, to: &Shape, e: Ease) {
        for (i, f) in self.f.iter().enumerate() { for j in 0..2 { s.go(f[j], Dof::RX, t + 0.012 * i as f32 + 0.02 * j as f32, long, to[i][j], e); } }
    }
    /// It is the score's from now on, its fingers as they are said to be as it begins; and where it is then ([`Glove::hangs`] in the habit has to have it at the same place).
    pub fn begins(&self, s: &mut Score, rest: (Spot, Way, f32), shut: &Shape) {
        for (i, f) in self.f.iter().enumerate() { for j in 0..2 { s.mine(f[j]); s.set(f[j], Dof::RX, shut[i][j]); } }
        s.rests(self.arm, rest.0, rest.1);
        s.rolled(self.arm, rest.2);
    }
    /// And back to there.
    pub fn home(&self, s: &mut Score, h: &mut Hand, rest: (Spot, Way, f32), shut: &Shape, long: f32) {
        self.shape(s, h.t, long * 0.7, shut, Ease::Soft);
        s.point(h, rest.1, long);
        let was = s.rolled_to(h.arm);
        s.roll(h, was + (rest.2 - was + 180.0).rem_euclid(360.0) - 180.0, long, Ease::Soft);
        s.to(h, rest.0, long, Ease::Soft);
    }
    /// It goes to a part of the machine that is there (`from`), and has it in its hand at that second. `near`: from where it comes to it, measured from the glove.
    #[allow(clippy::too_many_arguments)]
    pub fn fetches(&self, s: &mut Score, rig: &Rig, h: &mut Hand, b: Id, lies: Affine3A, from: Affine3A, t: f32, long: f32, near: Vec3, shapes: [&Shape; 2], sound: &'static str) {
        let wrist = from * lies.inverse();
        self.shape(s, h.t.max(t - long), 0.35, shapes[0], Ease::Out);
        self.goes(s, h, wrist * Affine3A::from_translation(near), t - 0.34, long - 0.34, Ease::Soft, [0.0, 0.05, 0.0]);
        self.goes(s, h, wrist, t - 0.08, 0.26, Ease::Oil, [0.0; 3]);
        self.shape(s, t - 0.10, 0.16, shapes[1], Ease::Out);
        s.sound(t, sound, Spot::At(from.translation.into()), 0.35, 1.0);
        self.has(s, rig, b, lies, t);
        h.t = h.t.max(t + 0.06);
    }
    /// From that second on a part of the machine is in it.
    pub fn has(&self, s: &mut Score, rig: &Rig, b: Id, lies: Affine3A, t: f32) {
        let (_, q, at) = lies.to_scale_rotation_translation();
        s.rides(rig, b, t, 0.07, Spot::On(self.tool, at), q, Ease::Soft, [0.0; 3]);
    }
    /// The same for a thing that is passed on, or is being made.
    pub fn takes(&self, s: &mut Score, i: u8, lies: Affine3A, t: f32) {
        let (_, q, at) = lies.to_scale_rotation_translation();
        s.lay(i, t, 0.07, Spot::On(self.tool, at), q, Ease::Soft, [0.0; 3]);
    }
    /// It lets go of a part there, at that second, and draws back.
    #[allow(clippy::too_many_arguments)]
    pub fn leaves(&self, s: &mut Score, rig: &Rig, h: &mut Hand, b: Id, lies: Affine3A, to: Affine3A, t: f32, long: f32, away: Vec3, open: &Shape, sound: &'static str) {
        self.brings(s, h, lies, to, t, long, Ease::Soft, [0.0, 0.05, 0.0]);
        let (_, q, at) = to.to_scale_rotation_translation();
        s.rides(rig, b, t, 0.05, Spot::At(at), q, Ease::Soft, [0.0; 3]);
        s.sound(t, sound, Spot::At(at), 0.35, 0.95);
        self.shape(s, t, 0.18, open, Ease::Out);
        h.t = h.t.max(t + 0.10);
        self.goes(s, h, to * lies.inverse() * Affine3A::from_translation(away), t + 0.45, 0.35, Ease::Out, [0.0; 3]);
    }

    // ------------------------------------------------------------- by itself

    /// Where it hangs when nobody asks anything of it: on which part, how its wrist stands there; `turn` is how that part stands in the room. As something to reach for.
    pub fn rest(&self, on: Id, turn: Quat, wrist: Affine3A) -> (Spot, Way, f32) {
        let (_, q, at) = wrist.to_scale_rotation_translation();
        (Spot::On(on, at + q * (Vec3::NEG_Y * self.l3())), Way::With(on, q * Vec3::NEG_Y), aim(turn * q).1)
    }
    /// It hangs there, shut like that: for a habit.
    pub fn hangs(&self, p: &mut Pose, rest: (Spot, Way, f32), shut: &Shape) {
        for (i, f) in self.f.iter().enumerate() { for j in 0..2 { p.turn(f[j], Vec3::X, shut[i][j]); } }
        p.reach[self.arm] = Some(Reach { from: rest.0, to: rest.0, mix: 1.0, arc: Vec3::ZERO, way: (rest.1, rest.1, 1.0), roll: rest.2, open: 0.0, shake: Vec3::ZERO });
    }
}
/// A glove whose wrist is there, whose fingers go that way, and whose palm looks as nearly as it can that way.
pub fn wrist(at: P3, fingers: P3, palm: P3) -> Affine3A {
    Affine3A::from_rotation_translation(stands(fingers.into(), palm.into()), at.into())
}

// ------------------------------------------------------------------------------------------------ what is made there, in such a glove

/// How whatever has been made of somebody is taken hold of by whoever hands it over or tries it, by the word it goes by: where its limb begins is at nought and it goes from there along -y ([`cradle::lies`]). `up`: how it is
/// turned to be looked at, the number uppermost. `low`: how far it reaches down from there when it stands like that, and `high`: up. `lies`: how it lies in the glove.
#[derive(Clone, Copy, Debug)]
pub struct Held { pub up: Quat, pub low: f32, pub high: f32, pub lies: Affine3A, pub shut: Shape }
/// How it leaves the house: behind a door, for it can be carried in one hand; carried, but too large for a door; or on its own feet, or wheels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size { Small, Large, Goes }
pub fn size(kind: u8) -> Size {
    match cradle::ware(kind) { "hound" | "burden" | "scout" | "orderly" | "post" => Size::Goes, "doorward" | "nightwatch" | "journeyman" | "roadster" | "wireless" => Size::Large, _ => Size::Small }
}
pub fn held(g: &Glove, kind: u8) -> Held {
    let v = Vec3::new;
    let round = Quat::from_rotation_z(PI);
    let shut = hands::claw(0.075);
    let (up, low, high, lies, shut) = match cradle::ware(kind) {
        // (a hand on a ring, and one has it by what is left of the forearm: it hangs from that, its fingers down)
        "latchkey" => (Quat::IDENTITY, 0.20, 0.14, g.round(v(0.0, 0.07, 0.0), 0.035, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "stitch" => (Quat::IDENTITY, 0.12, 0.08, g.round(v(0.0, 0.03, 0.0), 0.035, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        // (on its foot, upon the palm)
        "lantern" => (Quat::from_rotation_z(160f32.to_radians()), 0.085, 0.18, g.under(v(0.030, 0.085, 0.0), v(0.0, 0.0, -1.0), v(0.34, -0.94, 0.0)), hands::SAUCER),
        "lodestar" => (Quat::IDENTITY, 0.02, 0.08, g.under(v(0.0, -0.02, 0.0), v(0.0, 0.0, -1.0), Vec3::Y), hands::SAUCER),
        "valuer" => (Quat::from_rotation_x(-0.9), 0.05, 0.08, g.under(v(0.0, -0.04, 0.03), v(0.0, 0.0, -1.0), Vec3::Z), hands::SAUCER),
        // (what one takes by the hand is held out by the middle, its hand towards whoever is to have it)
        "stick" => (round, 0.31, 0.62, g.round(v(0.0, -0.16, 0.0), 0.042, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "brolly" => (round, 0.92, 0.04, g.round(v(0.0, 0.42, 0.0), 0.045, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "helve" => (round, 0.12, 0.76, g.round(v(0.0, -0.30, 0.0), 0.042, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "longeye" => (round, 0.10, 0.88, g.round(v(0.0, -0.30, 0.0), 0.050, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "sidearm" => (Quat::from_rotation_x(FRAC_PI_2), 0.06, 0.06, g.round(v(0.0, 0.02, 0.0), 0.040, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
        "backbone" => (Quat::IDENTITY, 0.87, 0.03, g.round(v(0.0, -0.08, 0.0), 0.026, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), hands::claw(0.05)),
        "hindsight" => (Quat::IDENTITY, 0.12, 0.23, g.round(v(0.0, 0.20, 0.0), 0.010, v(0.0, 0.0, -1.0), Vec3::NEG_Y), hands::claw(0.15)),
        "shellback" => (Quat::IDENTITY, 0.30, 0.31, g.edge(v(0.0, 0.27, 0.0), Vec3::NEG_Y, v(0.0, 0.0, -1.0)), hands::pinch(0.05)),
        // (the four at home and the wheels: by what sticks out at the top)
        "wireless" => (Quat::IDENTITY, 0.02, 0.48, g.round(v(0.0, 0.48, 0.0), 0.012, v(0.0, 0.0, -1.0), Vec3::NEG_Y), hands::HOOKED),
        "doorward" => (Quat::IDENTITY, 0.02, 0.90, g.round(v(0.0, 0.90, 0.0), 0.012, v(0.0, 0.0, -1.0), Vec3::NEG_Y), hands::HOOKED),
        "nightwatch" => (Quat::IDENTITY, 0.02, 2.00, g.round(v(0.0, 1.10, -0.05), 0.040, v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)), shut),
        "journeyman" => (Quat::IDENTITY, 0.02, 1.50, g.round(v(0.0, 1.05, 0.0), 0.030, v(1.0, 0.0, 0.0), Vec3::NEG_Y), shut),
        "roadster" => (Quat::IDENTITY, 0.02, 1.10, g.round(v(0.0, 0.95, 0.30), 0.040, v(0.0, 0.0, -1.0), Vec3::NEG_Y), shut),
        _ => (Quat::IDENTITY, 0.12, 0.12, g.round(Vec3::ZERO, 0.05, v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)), shut),
    };
    Held { up, low, high, lies, shut }
}
/// How a thing lies on the table for two while nobody is at work on it: where it begins, measured from the floor under the middle of the table, and how it is turned. ([`cradle::lies`], and what that says nothing of: whatever
/// has no limb it begins at.)
pub fn on_cloth(kind: u8) -> (P3, Quat) {
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let y = cradle::FELT[1];
    match cradle::ware(kind) {
        // (two blades, a forearm's length to either side: it lies on its flat)
        "helve" => ([0.12, y + 0.115, 0.0], along),
        // (her wrists are bent a little, and what it stands on is square to her hands)
        "lantern" => ([-0.17, y + 0.085, 0.0], Quat::from_rotation_z(160f32.to_radians())),
        // (on its straps, the plate up; what goes on arms and shins over the edges)
        "shellback" => ([-0.17, y + 0.195, 0.0], Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2)),
        "backbone" => ([0.26, y + 0.05, 0.0], along),
        "hindsight" => ([-0.17, y + 0.115, 0.0], Quat::from_rotation_y(-FRAC_PI_2)),
        "lodestar" => ([-0.17, y + 0.022, 0.0], Quat::IDENTITY),
        "valuer" => ([-0.17, y + 0.115, 0.0], Quat::IDENTITY),
        _ => { let l = cradle::lies(kind); (l.at, l.turn) }
    }
}
/// How its limb begins, by how much of it there is: so far below the shoulder, in lengths of an ordinary arm. (The game draws it from there; a doll out of a file has the shoulder at nought.)
pub fn begins_at(kind: u8) -> f32 {
    use crate::score::Share;
    match (cradle::ware(kind), cradle::lies(kind).share) { ("backbone" | "hindsight" | "shellback" | "lodestar" | "valuer", _) => 0.0, (_, Share::Hand) => 0.46, (_, Share::Lower) => 0.25, _ => 0.0 }
}
