//! What one hangs on the rail by.
//!
//! There is one to everybody who is on it, and nobody has ever counted them: four wheels, five vertebrae, a ring for the neck, and a bar behind
//! the shoulders, bent like the thing an ox wears, with a cuff at each end. The hands are held up beside the ears, as if whoever it is had been told
//! something they would rather not hear. It weighs eleven kilos. After a while one leans on it.
//!
//! It is made to measure for everyone: the spine of it draws itself together until the feet are clear of the belt, and the bar comes out as far as
//! the arms are long. At the back of the ring there is a screw. Nobody turns it. It turns by itself, a little, whenever they say something.

use super::shapes::{Skin, IVORY, OILED, RUB};
use crate::droid::Seat;
use crate::world::goods::{LR, M, W};
use crate::world::props::{p, Look};
use crate::world::rig::*;
use glam::{Quat, Vec3};

// ---- the joints
const AXLE: [u8; 2] = [1, 2];
const BONE: u8 = 3;
const RING: u8 = 10;
const HALF: [u8; 2] = [11, 12];
const ARM: [u8; 2] = [13, 14];
const CUFF: [u8; 2] = [15, 16];
const SCREW: u8 = 17;

/// The end of the neck of whoever hangs there; and what the wheels run on.
const NECK: Vec3 = Vec3::new(0.0, 14.0, 0.0);
const RAIL: f32 = 56.0;
/// Where the arms of the bar begin, and where the wrists are as it is drawn.
const ROOT: Vec3 = Vec3::new(2.4, 15.6, 8.6);
const WRIST: Vec3 = Vec3::new(10.6, 19.4, 2.2);
const WHEEL: f32 = 2.5;

/// The way the spine of it goes, for somebody who hangs so much higher: from behind the neck, over the back of the head, and up to the rail. 0..1
fn along(k: f32, lift: f32) -> Vec3 {
    let (a, b) = (Vec3::new(0.0, 16.5 + lift, 8.6), Vec3::new(0.0, RAIL - 3.5, 0.0));
    let (p, q) = (Vec3::new(0.0, a.y + 0.36 * (b.y - a.y), 11.0), Vec3::new(0.0, a.y + 0.74 * (b.y - a.y), 1.4));
    let i = 1.0 - k;
    a * i * i * i + p * 3.0 * i * i * k + q * 3.0 * i * k * k + b * k * k * k
}

pub fn frame(m: &mut M, s: &Look, f: f32) {
    let k = Skin::of(s);
    // ---- it runs on the lower lip of the rail, two wheels to a side, and a claw goes up between them for the chain
    for (i, x) in [-4.0f32, 4.0].into_iter().enumerate() {
        // (what is between the two of them is inside the rail, and nobody sees it)
        m.joint(AXLE[i], [x, RAIL + 0.8 + WHEEL, 0.0], |m| m.round([x, RAIL + 0.8 + WHEEL, -3.0], [x, RAIL + 0.8 + WHEEL, 3.0], WHEEL, WHEEL, 7, "brushed", W));
    }
    for q in LR {
        m.taper([-6.0, RAIL + 1.4, q * 3.7], [6.0, RAIL + 1.4, q * 3.7], [4.6, 1.0], [4.6, 1.0], 0.0, k.plate, k.coat);
        m.taper([0.0, RAIL + 0.6, q * 3.7], [0.0, RAIL - 4.4, q * 1.2], [8.0, 1.2], [3.2, 1.6], 0.0, k.joint, W);
    }
    m.taper([0.0, RAIL - 1.0, 0.0], [1.2, RAIL + 2.6, 0.0], [2.4, 1.2], [0.8, 0.9], 0.0, "brushed", OILED);
    // ---- five vertebrae, each about its own middle, and as they are fixed to nothing but one another they lie close
    for i in 0..5u8 {
        let c = along((i as f32 + 0.5) / 5.0, 0.0);
        m.joint(BONE + i, c.into(), |m| {
            // (a cup, that the next one sits in; two wings; a spike)
            let big = 1.0 - 0.08 * i as f32;
            m.taper([0.0, c.y - 4.8, c.z], [0.0, c.y + 4.2, c.z], [4.8 * big, 4.4 * big], [2.3 * big, 2.2 * big], 0.0, k.bone, k.tint.scale(0.94 + 0.02 * i as f32));
            if i % 2 == 0 {
                m.taper([-4.8 * big, c.y - 2.6, c.z + 0.8], [4.8 * big, c.y - 2.6, c.z + 0.8], [1.6, 1.4], [1.6, 1.4], 0.0, k.bone, k.tint.scale(0.88));
            }
            m.taper([0.0, c.y - 1.4, c.z + 1.2], [0.0, c.y - 5.0, c.z + 5.6 * big], [2.0 * big, 2.2], [0.7, 0.8], 0.0, k.bone, k.tint.scale(0.82));
        });
    }
    // ---- the ring, and all that goes up and down with it
    m.joint(RING, NECK.into(), |m| {
        let [_, y, _] = NECK.to_array();
        m.taper([0.0, y + 0.2, 9.0], [0.0, y + 0.8, 4.4], [6.4, 3.8], [4.4, 2.8], 0.0, k.plate, k.coat);
        for (i, q) in LR.into_iter().enumerate() {
            m.joint(HALF[i], [q * 1.6, y + 0.3, 4.6], |m| {
                m.horn(&[[q * 1.6, y + 0.3, 4.6], [q * 4.6, y + 0.3, 0.6], [q * 0.4, y + 0.2, -4.2]], &[1.2, 1.4, 0.7], 4, "brushed", W);
            });
        }
        // what tightens it
        m.joint(SCREW, [0.0, y + 0.4, 10.4], |m| {
            m.round([0.0, y + 0.4, 8.8], [0.0, y + 0.4, 11.4], 0.8, 0.7, 4, "brass", W);
            m.b(0.0, y - 1.0, 11.6, 0.9, 2.8, 0.8, "brass");
        });
        // the bar: a horn to each side, that comes out of a sleeve; and on the end of it half a cuff, and the other half
        m.horn(&[[-4.6, ROOT.y - 0.6, ROOT.z + 0.4], [4.6, ROOT.y - 0.6, ROOT.z + 0.4]], &[1.9], 6, k.joint, W);
        for (i, q) in LR.into_iter().enumerate() {
            let r = Vec3::new(q * ROOT.x, ROOT.y, ROOT.z);
            let w = Vec3::new(q * WRIST.x, WRIST.y, WRIST.z);
            m.joint(ARM[i], r.into(), |m| {
                m.horn(&[r.into(), [q * 8.0, 14.6, 9.2], [q * 12.6, 16.4, 6.4], [q * 13.0, 19.6, 3.2]], &[1.3, 1.6, 1.2, 0.8], 4, k.bone, k.tint);
                m.horn(&[[q * 13.0, w.y, 3.0], [q * 11.6, w.y, 4.6], [q * 9.0, w.y, 3.8]], &[0.9, 0.9, 0.7], 4, "brushed", OILED);
                m.joint(CUFF[i], [q * 13.0, w.y, 2.4], |m| m.horn(&[[q * 13.0, w.y, 2.4], [q * 11.4, w.y, -0.2], [q * 8.6, w.y, 0.8]], &[0.9, 0.9, 0.4], 4, "brushed", IVORY));
            });
        }
        // whose it is, on a string
        m.taper([0.0, y - 0.6, 9.6], [0.0, y - 5.2, 9.9], [3.6, 0.3], [3.6, 0.3], 0.0, "bio_tag", W);
        if f > 0.5 {
            m.glow(3.2, y + 1.6, 8.0, 0.9, 0.9, 0.9, "lamp_white", k.eye);
        }
        m.horn(&[[-3.0, y + 0.4, 8.6], [-4.6, y + 7.0, 11.0], [-1.6, y + 13.0, 10.6]], &[0.6], 4, k.hose, RUB);
    });
}

/// Where their wrists are, from the end of the neck: up beside the ears, a little behind them; and so far out that nothing of it touches the head.
fn cuffs(l: &Cargo) -> Vec3 {
    let out = (l.shoulder[0] + 0.24 * l.arm).max(l.head[1] * 0.5 + 4.4);
    Vec3::new(out, (0.42 * l.head[0]).min(l.arm * 0.72 - l.shoulder[1]).max(1.0), 2.2 + 0.04 * l.arm)
}

fn pose(c: &Cue, j: &mut Joints) {
    let l = c.load.filter(|l| l.sort == Sort::Body);
    let lift = l.map_or(0.0, |l| l.lift());
    let shut = ease(c.full.clamp(0.0, 1.0));
    // (it hears them)
    let tight = c.voice.clamp(0.0, 1.0) * shut;
    for a in AXLE {
        j.turn(a, Vec3::Z, -(c.t * 13.0 / WHEEL).to_degrees() % 360.0);
    }
    // ---- as much of a spine as there is room for
    let idle = 0.5 * c.sway(0.17, 0.0);
    for i in 0..5u8 {
        let k = (i as f32 + 0.5) / 5.0;
        let (at, way) = (along(k, lift), (along(k + 0.06, lift) - along(k - 0.06, lift)).normalize_or(Vec3::Y));
        j.slide(BONE + i, at - along(k, 0.0));
        j.face(BONE + i, Quat::from_rotation_arc(Vec3::Y, way) * Quat::from_rotation_y((idle * (2.0 - 0.4 * i as f32)).to_radians()), 1.0);
    }
    j.slide(RING, Vec3::Y * lift);
    j.turn(SCREW, Vec3::Z, 210.0 * shut + 70.0 * tight);
    let w = l.map_or(WRIST, |l| cuffs(&l));
    for (i, q) in LR.into_iter().enumerate() {
        // ---- the two halves of the ring: open like a hand, away from the neck, or shut, and then a little more
        j.turn(HALF[i], Vec3::Y, -q * (78.0 * (1.0 - shut) - 5.0 * tight + (1.0 - shut) * 3.0 * c.sway(0.21, 0.2 * i as f32)));
        // ---- and the bar, folded down along its own back when there is nobody in it
        let fold = Quat::from_rotation_z((-q * (96.0 + 3.0 * c.sway(0.11, 0.4 * i as f32)) * (1.0 - shut)).to_radians());
        j.slide(ARM[i], Vec3::new(q * (w.x - WRIST.x), w.y - (WRIST.y - NECK.y), w.z - WRIST.z) * shut);
        j.face(ARM[i], fold, 1.0);
        j.turn(CUFF[i], Vec3::Y, -q * (84.0 * (1.0 - shut) - 6.0 * tight));
    }
}

fn hold(c: &Cue, j: &Joints, hand: u8) -> Option<Grip> {
    let l = c.load.filter(|_| hand == 0)?;
    let at = Vec3::new(0.0, NECK.y + l.lift(), 0.0);
    let mut h = Held::hung();
    // the legs are left to them. They come after, a little, whichever way it goes
    h.sway = [1.4 * c.sway(0.31, 0.0), 2.2 * c.sway(0.27, 0.3)];
    if l.sort == Sort::Body && c.full > 0.6 {
        for (i, s) in [Seat::ArmL, Seat::ArmR].into_iter().enumerate().filter(|(_, s)| l.has(*s)) {
            h.at[i] = Some(j.at(ARM[i]).transform_point3(Vec3::new(s.side() * WRIST.x, WRIST.y, WRIST.z)) - at);
        }
    }
    Some(Grip { at: place(at, Quat::IDENTITY), held: h })
}

pub static RIGS: [Rig; 1] = [Rig {
    kind: p::NECK_YOKE,
    draw: frame,
    calls: "a yoke",
    says: "It goes along the rail with whoever is in it.",
    ways: &[],
    pose,
    hold,
    fx: no_fx,
    feels: unfelt,
    heard: unheard,
    hum: None,
    places: 0,
    ports: &[],
    solid: &[],
}];
