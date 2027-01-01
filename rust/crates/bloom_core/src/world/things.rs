//! Shapes for everything that fits in a hand, and pictures of all of them.
//!
//! Models stand with the working end up and point toward -Z, handle at the origin, in
//! texels. The same shapes make the thing on the ground, in the fist and in the bag.
//!
//! Weapons are the gunsmith's (`bloom_arms`), and so is what they are fed with (`rounds.rs`): both come with
//! paintings of their own, which are laid out here in small tiles for whoever needs quads.

use super::block::{self, *};
use super::props::{self, Quad, M, Q_CUT, Q_GLOW, W};
use super::rounds;
use super::tex;
use crate::body::wardrobe::{Garment, Outfit};
use crate::color::{Canvas, Rgb};
use crate::life::item::{self, *};
use crate::life::plant::{Kin, KINDS};
use bloom_arms::draw::View;
use bloom_arms::{Action, Model};
use glam::{Affine3A, Mat3, Vec2, Vec3};
use std::sync::OnceLock;

/// Where along the model a hand takes hold, texels above its foot.
pub fn hold_at(id: u16) -> f32 {
    match id {
        AXE | PICKAXE | SHOVEL | HOE => 9.0,
        // (one has it where the arm was thickest; a stick and an umbrella by the hand)
        HELVE_PICK | HELVE_SHOVEL | HELVE_AXE | HELVE_HAMMER => 6.0,
        WALKING_STICK => 27.0,
        HAND_LANTERN => 10.4,
        COLLAR => 5.0,
        CHAIN_END => 0.0,
        ROD => 4.0,
        _ if item::prop_of(id).is_some() => {
            let d = &props::DEFS[(id - PROP0) as usize];
            (d.size[1] * 0.45).min(8.0)
        }
        // (a weapon has its own grip where the fist is)
        _ if item::class_of(id).is_some() => 0.0,
        _ => 2.5,
    }
}

fn hue(v: u32) -> Rgb {
    Rgb::hex(v)
}

/// The free end of a chain that is round somebody's neck: what the fist closes on. Not a
/// thing anybody can own, only a way of showing one.
pub const CHAIN_END: u16 = WEAR0 - 1;

/// An iron collar as it sits round a neck so many texels thick: level, about the origin, its
/// ring to the front.
pub fn collar(neck: f32) -> Vec<Quad> {
    let mut m = M::fresh(0, 2, 3);
    hoop(&mut m, neck, 0.0);
    m.q
}
/// Where the ring at the front of it hangs.
pub fn collar_ring(neck: f32) -> Vec3 {
    Vec3::new(0.0, -1.0, -(neck + 1.9))
}
fn hoop(m: &mut M, neck: f32, y: f32) {
    let r = neck + 0.62;
    const N: usize = 14;
    let side = 2.0 * r * (std::f32::consts::PI / N as f32).tan() + 0.16;
    for i in 0..N {
        let a = i as f32 / N as f32 * 360.0;
        let (s, c) = a.to_radians().sin_cos();
        m.r(-s * r, y, -c * r, side, 1.9, 0.62, [0.0, a, 0.0], "steel_dark", W);
        // a rolled edge above and below, so that it does not cut (or not at once)
        for e in [-1.0, 1.0] {
            m.r(-s * (r + 0.10), y + e * 1.02, -c * (r + 0.10), side + 0.06, 0.36, 0.86, [0.0, a, 0.0], "steel", W);
        }
        if i % 7 == 3 || i % 7 == 4 {
            m.r(-s * (r + 0.42), y, -c * (r + 0.42), 0.62, 0.62, 0.40, [0.0, a, 0.0], "brass", W);
        }
    }
    // hinge behind, lock in front, and the ring under it
    m.r(0.0, y, r + 0.45, 0.9, 2.7, 0.8, [0.0; 3], "steel", W);
    m.r(0.0, y, -(r + 0.48), 2.3, 2.3, 0.7, [0.0; 3], "steel", W);
    m.r(0.0, y - 0.1, -(r + 0.86), 0.42, 0.9, 0.12, [0.0; 3], "steel_dark", hue(0x18181C));
    let z = -(r + 1.15);
    for q in [-1.0, 1.0] {
        m.r(q * 0.78, y - 1.45, z, 0.36, 1.5, 0.36, [0.0; 3], "steel", W);
    }
    m.r(0.0, y - 2.1, z, 1.92, 0.36, 0.36, [0.0; 3], "steel", W);
    m.r(0.0, y - 0.85, z + 0.2, 1.92, 0.36, 0.7, [0.0; 3], "steel", W);
}

/// The shape of a thing that is neither block, furniture nor clothing.
fn thing(id: u16, m: &mut M) {
    let d = item::def(id);
    let (a, b) = (hue(d.hue.0), hue(d.hue.1));
    let wood = "oak_planks";
    let shaft = |m: &mut M, h: f32, t: f32| m.b(0.0, 0.0, 0.0, t, h, t, wood);
    let grip = |m: &mut M, h: f32| m.t(0.0, 0.0, 0.0, 1.5, h, 2.0, "leather", b);
    match id {
        COIN => m.b(0.0, 0.0, 0.0, 3.2, 0.7, 3.2, "gold"),
        IRON_INGOT | STEEL_INGOT | COPPER_INGOT | SILVER_INGOT | GOLD_INGOT => {
            let t = match id { COPPER_INGOT => "copper", GOLD_INGOT => "gold", SILVER_INGOT => "steel", STEEL_INGOT => "brushed", _ => "steel_dark" };
            m.b(0.0, 0.0, 0.0, 9.0, 1.6, 4.6, t);
            m.b(0.0, 1.6, 0.0, 7.6, 1.6, 3.4, t);
        }
        LODE => {
            // (three of them on one foot, as they come off the lattice)
            m.r(0.0, 3.4, 0.0, 2.4, 7.0, 2.4, [6.0, 20.0, 4.0], "crystal", a);
            m.r(-1.7, 2.2, 0.8, 1.8, 4.6, 1.8, [10.0, 50.0, 26.0], "crystal", a);
            m.r(1.6, 1.9, -0.7, 1.7, 3.8, 1.7, [-12.0, 10.0, -24.0], "crystal", b);
            m.t(0.0, 0.0, 0.0, 4.6, 1.2, 4.0, "bio_bone", W);
        }
        LIVING_CORD => {
            for i in 0..6 { let t = i as f32 / 6.0 * std::f32::consts::TAU; m.r(t.cos() * 3.4, 1.4 + (i % 2) as f32 * 0.5, t.sin() * 3.4, 3.8, 1.5, 1.5, [0.0, 90.0 - t.to_degrees(), 0.0], "bio_sinew", a); }
            m.r(0.4, 3.0, 0.2, 7.6, 1.4, 1.4, [0.0, 34.0, 4.0], "bio_sinew", b);
        }
        RUBY | SAPPHIRE => {
            m.r(0.0, 2.6, 0.0, 3.6, 3.6, 3.6, [35.0, 45.0, 0.0], "crystal", a);
            m.r(0.0, 2.6, 0.0, 2.6, 5.0, 2.6, [0.0, 20.0, 45.0], "crystal", a);
        }
        COAL | CHARCOAL | CLAY_LUMP | SULFUR | SALT_LUMP | WAX | MARROW | SCRAP => {
            let t = match id { COAL | CHARCOAL => "basalt", SCRAP => "rust_plate", MARROW => "bio_flesh", _ => "plaster_white" };
            m.r(-1.0, 2.2, 0.6, 5.0, 4.2, 5.0, [12.0, 30.0, 8.0], t, a);
            m.r(1.8, 1.6, -1.4, 3.6, 3.2, 3.8, [-8.0, 62.0, 14.0], t, a);
            m.r(0.0, 4.0, 0.0, 2.8, 2.2, 2.6, [20.0, 10.0, -12.0], t, b);
        }
        STICK => m.r(0.0, 7.0, 0.0, 1.4, 14.0, 1.4, [0.0, 0.0, 6.0], "oak_log", W),
        BONE => {
            m.t(0.0, 1.0, 0.0, 1.6, 9.0, 1.6, "bio_bone", a);
            for y in [0.0, 9.5] {
                m.t(-0.9, y, 0.0, 1.8, 2.0, 2.0, "bio_bone", a);
                m.t(0.9, y, 0.0, 1.8, 2.0, 2.0, "bio_bone", a);
            }
        }
        HIDE | LEATHER | CLOTH | PAPER_SHEET | PARCHMENT => {
            let (t, h) = match id { HIDE | LEATHER => ("leather", 1.4), CLOTH => ("cloth", 2.6), _ => ("paper", 0.5) };
            m.t(0.0, 0.0, 0.0, 10.0, h, 7.0, t, a);
            m.t(0.3, h, 0.2, 9.2, h * 0.7, 6.2, t, b);
        }
        PELT => {
            // rolled, with the fur out and the tail hanging
            m.r(0.0, 2.6, 0.0, 11.0, 4.6, 4.6, [0.0, 0.0, 0.0], "wool", a);
            m.r(0.0, 2.6, 0.0, 10.4, 3.6, 5.6, [45.0, 0.0, 0.0], "wool", a);
            m.r(5.2, 2.6, 0.0, 1.0, 3.0, 3.0, [20.0, 0.0, 0.0], "leather", b);
            m.r(-6.4, 1.2, 1.4, 5.0, 1.8, 1.8, [0.0, 18.0, -14.0], "wool", b);
            for x in [-2.8, 2.8] {
                m.r(x, 2.6, 0.0, 0.7, 5.2, 5.2, [22.0, 0.0, 0.0], "cloth_rib", hue(0xB8A47C));
            }
        }
        ANTLER => {
            m.r(0.0, 5.0, 0.0, 1.7, 10.0, 1.7, [0.0, 0.0, 10.0], "bio_bone", a);
            m.r(-2.4, 12.4, 0.0, 1.4, 7.6, 1.4, [0.0, 0.0, 28.0], "bio_bone", a);
            m.r(2.2, 4.4, -0.4, 1.1, 5.0, 1.1, [-10.0, 0.0, -46.0], "bio_bone", a);
            m.r(1.4, 9.4, 0.2, 1.0, 5.6, 1.0, [0.0, 0.0, -34.0], "bio_bone", a);
            m.r(-0.8, 14.4, 0.4, 0.9, 5.0, 0.9, [0.0, 0.0, -14.0], "bio_bone", a);
            m.t(0.0, 0.0, 0.0, 2.6, 1.0, 2.6, "bio_bone", b);
        }
        HORN => {
            m.r(0.0, 1.9, 0.0, 3.0, 3.8, 3.0, [0.0, 0.0, 8.0], "bio_bone", a);
            m.r(-1.0, 5.4, 0.0, 2.3, 4.2, 2.3, [0.0, 0.0, 26.0], "bio_bone", a);
            m.r(-3.2, 8.2, 0.0, 1.6, 3.8, 1.6, [0.0, 0.0, 50.0], "bio_bone", b);
            m.r(-5.6, 9.6, 0.0, 0.9, 2.8, 0.9, [0.0, 0.0, 72.0], "bio_bone", b);
        }
        IVORY => {
            m.r(0.0, 3.2, 0.0, 3.2, 6.4, 3.2, [0.0, 0.0, 6.0], "bio_bone", a);
            m.r(-1.4, 9.0, 0.0, 2.7, 6.4, 2.7, [0.0, 0.0, 18.0], "bio_bone", a);
            m.r(-4.0, 14.2, 0.0, 2.0, 5.8, 2.0, [0.0, 0.0, 36.0], "bio_bone", a);
            m.r(-7.4, 17.4, 0.0, 1.2, 4.4, 1.2, [0.0, 0.0, 58.0], "bio_bone", a);
            m.r(0.0, 0.2, 0.0, 2.4, 0.5, 2.4, [0.0, 0.0, 6.0], "bio_bone", b);
        }
        TALLOW => {
            m.t(0.0, 0.0, 0.0, 6.4, 3.4, 5.0, "plaster_white", a);
            m.r(0.4, 3.9, -0.2, 4.4, 1.6, 3.6, [0.0, 16.0, 5.0], "plaster_white", b);
        }
        SINEW => {
            for (x, z, t) in [(-1.3, 0.0, 9.0), (0.0, 0.5, -3.0), (1.3, -0.3, -11.0), (0.4, -0.9, 4.0)] {
                m.r(x, 5.4, z, 0.55, 10.8, 0.55, [0.0, 0.0, t], "bio_flesh", a);
            }
            m.t(0.0, 5.0, 0.0, 3.4, 1.0, 2.4, "cloth_rib", b);
        }
        CLAW => {
            for (x, y) in [(-2.2, 0.0), (0.0, 0.8), (2.2, 0.0)] {
                m.r(x, y + 1.5, 0.6, 1.3, 3.0, 1.6, [-10.0, 0.0, 0.0], "bio_bone", b);
                m.r(x, y + 3.8, -0.4, 1.0, 2.6, 1.2, [-38.0, 0.0, 0.0], "bio_bone", a);
                m.r(x, y + 5.0, -2.0, 0.6, 2.0, 0.7, [-68.0, 0.0, 0.0], "bio_bone", a);
            }
            m.b(0.0, 0.9, 1.2, 6.4, 0.6, 0.6, "cloth_rib");
        }
        VENOM | MUSK => {
            m.drum(0.0, 0.0, 0.0, 1.9, 4.4, "glass", "glass", W);
            m.t(0.0, 0.3, 0.0, 2.4, 3.0, 2.4, "plaster_white", a);
            m.t(0.0, 4.4, 0.0, 1.7, 1.5, 1.7, "oak_log", W);
            m.t(0.0, 1.2, -1.9, 2.2, 1.5, 0.25, "paper", b);
        }
        SCALY => {
            m.t(0.0, 0.0, 0.0, 10.0, 1.2, 7.0, "leather", a);
            for i in 0..5 {
                for j in 0..3 {
                    m.r(-4.0 + i as f32 * 2.0 + (j % 2) as f32 * 0.9, 1.5, -2.2 + j as f32 * 2.2, 1.9, 0.5, 1.9, [8.0, 45.0, 0.0], "leather", if (i + j) % 2 == 0 { a } else { b });
                }
            }
        }
        CARAPACE => {
            m.t(0.0, 0.0, 0.0, 8.6, 2.0, 9.6, "bio_bone", b);
            m.t(0.0, 1.4, 0.0, 7.2, 2.2, 8.2, "bio_bone", a);
            m.t(0.0, 3.2, 0.0, 4.6, 1.4, 5.6, "bio_bone", a);
            m.t(0.0, 3.6, 0.0, 0.7, 1.3, 7.0, "bio_bone", b);
        }
        CHITIN => {
            for (y, w, r) in [(0.0, 7.6, 0.0), (1.1, 6.6, 7.0), (2.2, 5.4, -6.0)] {
                m.r(0.0, y + 0.6, 0.0, w, 0.9, 5.4 - y * 0.6, [6.0, r, 0.0], "plastic", if y == 1.1 { b } else { a });
            }
            m.r(0.0, 3.4, 0.2, 0.6, 0.6, 5.2, [6.0, 0.0, 0.0], "plastic", b);
        }
        QUILL => {
            for (x, t) in [(-1.6, 9.0), (0.0, 0.0), (1.6, -9.0)] {
                m.r(x, 4.0, 0.0, 0.5, 8.0, 0.5, [0.0, 0.0, t], "bio_bone", a);
                m.r(x * 1.8, 9.2, 0.0, 0.42, 3.4, 0.42, [0.0, 0.0, t], "bio_bone", b);
            }
            m.t(0.0, 2.2, 0.0, 3.4, 0.9, 1.5, "cloth_rib", hue(0xB8A47C));
        }
        IRON_PLATE => {
            for (x, z, r) in [(-1.8, 0.8f32, 12.0), (1.6, 0.2, -16.0), (0.0, -1.8, 40.0)] {
                m.r(x, 1.0 + z.abs() * 0.5, z, 5.2, 0.8, 4.4, [10.0, r, 6.0], "rust_plate", a);
                m.r(x, 1.5 + z.abs() * 0.5, z, 1.2, 0.8, 3.8, [10.0, r, 6.0], "steel_dark", b);
            }
        }
        GUANO => {
            m.t(0.0, 0.0, 0.0, 6.4, 5.0, 4.8, "cloth_rib", hue(0x9A8A6A));
            m.t(0.0, 5.0, 0.0, 5.4, 1.2, 4.0, "plaster_white", a);
            m.r(0.6, 6.3, 0.2, 2.6, 1.2, 2.2, [6.0, 24.0, 0.0], "plaster_white", b);
        }
        DUNG => {
            m.r(-0.4, 0.8, 0.2, 5.4, 1.6, 5.0, [0.0, 18.0, 0.0], "dirt", a);
            m.r(0.2, 2.0, 0.0, 3.8, 1.4, 3.6, [0.0, 40.0, 4.0], "dirt", a);
            m.r(0.0, 3.1, -0.1, 2.0, 1.2, 1.9, [0.0, 10.0, -6.0], "dirt", b);
        }
        // what comes off an android, as anybody would draw it who has not got the very one in front of them
        // (`droid::form::loose` has)
        VOICE_BOX => {
            // the size of a fist: black tin, a brass grille with a reed behind it, and the end of a neck, that it would have been fitted to
            m.t(0.0, 0.0, 0.0, 5.6, 1.0, 5.0, "steel_dark", W);
            m.t(0.0, 1.0, 0.0, 5.0, 4.2, 4.4, "steel_dark", a);
            m.t(0.0, 5.2, 0.0, 3.6, 0.6, 3.0, "steel_dark", W);
            m.drum(0.0, 5.6, 0.0, 1.8, 1.2, "brass", "brass", W);
            for k in 0..5 {
                m.t(0.0, 1.6 + 0.7 * k as f32, -2.35, 3.4 - 0.3 * (k as f32 - 2.0).abs(), 0.36, 0.5, "brass", b);
            }
            m.glow(1.9, 1.4, -2.3, 0.6, 0.6, 0.4, "plaster_white", hue(0xF0A03A));
        }
        DROID_HEAD => {
            m.drum(0.0, 0.0, 0.0, 1.8, 1.6, "steel_dark", "steel_dark", W);
            m.t(0.0, 1.5, -0.4, 6.2, 1.8, 6.8, "plaster_white", a);
            m.t(0.0, 3.0, 0.0, 8.4, 5.8, 8.2, "plaster_white", a);
            m.t(0.0, 8.8, 0.3, 6.8, 1.0, 6.6, "plaster_white", a);
            m.t(0.0, 4.4, -4.0, 7.0, 2.8, 0.5, "plastic", b);
            m.t(0.0, 2.2, -3.8, 2.2, 0.5, 0.4, "plastic", b);
            for q in [-1.0, 1.0] {
                m.glow(q * 1.9, 4.9, -4.3, 1.7, 1.8, 0.3, "screen", hue(0x9FE4F4));
                m.t(q * 4.4, 4.2, 0.4, 0.9, 3.0, 3.0, "plastic", b);
            }
        }
        DROID_TORSO => {
            m.t(0.0, 0.0, 0.0, 10.4, 4.0, 6.8, "plaster_white", a);
            m.t(0.0, 4.0, 0.0, 6.6, 4.0, 5.0, "vent", b);
            m.t(0.0, 8.0, 0.0, 10.8, 7.6, 7.4, "plaster_white", a);
            m.t(0.0, 15.6, 0.0, 8.0, 1.4, 6.0, "plaster_white", a);
            m.drum(0.0, 17.0, 0.0, 1.9, 1.2, "steel_dark", "steel_dark", W);
            m.t(0.0, 10.6, -3.8, 4.4, 2.8, 0.4, "plastic", b);
            m.glow(1.2, 11.4, -4.1, 0.9, 0.9, 0.3, "screen", hue(0x9FE4F4));
            for q in [-1.0, 1.0] {
                m.t(q * 5.8, 11.6, 0.0, 1.0, 3.4, 3.4, "steel_dark", W);
                m.t(q * 3.0, -0.8, 0.0, 3.2, 0.9, 3.2, "steel_dark", W);
            }
        }
        // what the great works make of somebody, as anybody would draw it who has not got the very one in front of them (`droid::wrought` has)
        LATCHKEY => {
            m.drum(0.0, 0.0, 0.0, 2.4, 0.8, "steel_dark", "steel_dark", W);
            m.t(0.0, 0.8, 0.0, 2.6, 3.4, 2.8, "plaster_white", a);
            m.t(0.0, 4.2, 0.0, 3.0, 3.0, 1.6, "plaster_white", a);
            for k in 0..4 {
                let x = -1.1 + 0.74 * k as f32;
                m.t(x, 7.2, 0.0, 0.6, 2.0, 0.9, "plaster_white", a);
                m.t(x, 9.2, 0.0, 0.4, 1.0 + 0.3 * (k % 2) as f32, 0.5, "steel", W);
            }
            m.r(1.9, 5.8, 0.0, 0.8, 2.6, 0.8, [0.0, 0.0, -26.0], "plaster_white", a);
        }
        HELVE_PICK | HELVE_SHOVEL | HELVE_AXE | HELVE_HAMMER => {
            m.t(0.0, 0.0, 0.0, 3.4, 3.0, 3.4, "steel_dark", W);
            m.t(0.0, 3.0, 0.0, 3.0, 8.0, 3.2, "plaster_white", a);
            m.t(0.0, 11.0, 0.0, 2.4, 1.8, 2.6, "plastic", b);
            m.t(0.0, 12.8, 0.0, 2.8, 8.4, 3.0, "plaster_white", a);
            m.t(0.0, 21.2, 0.0, 3.4, 3.0, 3.4, "plaster_white", a);
            match id {
                HELVE_PICK => { m.r(0.0, 22.8, -5.0, 1.4, 1.6, 8.0, [-14.0, 0.0, 0.0], "steel", W); m.r(0.0, 22.8, 5.0, 1.4, 1.6, 8.0, [14.0, 0.0, 0.0], "steel", W); }
                HELVE_SHOVEL => { m.t(0.0, 24.2, 0.0, 1.6, 2.4, 1.6, "steel_dark", W); m.t(0.0, 26.2, 0.0, 6.4, 7.4, 1.0, "steel", W); }
                HELVE_AXE => m.t(0.0, 20.6, -4.2, 1.2, 5.4, 6.0, "steel", W),
                _ => { m.t(0.0, 21.0, -3.6, 3.0, 3.2, 4.2, "steel", W); m.t(0.0, 21.0, 3.2, 3.0, 3.2, 3.4, "steel", W); }
            }
        }
        STITCH => {
            m.drum(0.0, 0.0, 0.0, 2.6, 0.9, "brass", "brass", W);
            m.t(0.0, 0.9, 0.0, 2.4, 2.4, 2.6, "plaster_white", a);
            m.drum(1.9, 1.0, 0.0, 0.9, 2.0, "oak_planks", "cloth_rib", b);
            m.r(0.0, 4.6, -0.6, 3.0, 3.0, 1.6, [22.0, 0.0, 0.0], "plaster_white", a);
            m.r(0.0, 6.6, -2.4, 2.6, 2.2, 1.0, [64.0, 0.0, 0.0], "plaster_white", a);
            m.r(0.0, 5.4, -4.4, 0.3, 4.2, 0.3, [30.0, 0.0, 0.0], "steel", W);
        }
        WALKING_STICK => {
            m.t(0.0, 0.0, 0.0, 1.8, 2.4, 1.8, "steel_dark", W);
            m.t(0.0, 2.4, 0.0, 2.8, 12.0, 3.0, "plaster_white", a);
            m.drum(0.0, 14.4, 0.0, 1.7, 1.8, "brass", "brass", W);
            m.t(0.0, 16.2, 0.0, 2.6, 9.6, 2.8, "plaster_white", a);
            m.r(0.0, 26.8, -0.8, 3.0, 1.6, 3.4, [10.0, 0.0, 0.0], "plaster_white", a);
            m.r(0.0, 27.0, -3.6, 2.8, 1.0, 2.8, [16.0, 0.0, 0.0], "plaster_white", a);
        }
        BROLLY => {
            m.r(0.0, 1.8, 0.0, 3.0, 3.0, 1.8, [0.0, 0.0, 8.0], "plaster_white", W);
            m.t(0.0, 3.4, 0.0, 1.0, 20.0, 1.0, "steel_dark", W);
            m.t(0.0, 9.0, 0.0, 3.6, 13.0, 3.6, "cloth_rib", a);
            m.t(0.0, 8.0, 0.0, 4.4, 1.6, 4.4, "cloth_rib", a);
            m.t(0.0, 23.0, 0.0, 0.7, 2.6, 0.7, "steel", W);
        }
        HAND_LANTERN => {
            m.drum(0.0, 0.0, 0.0, 2.6, 1.0, "brass", "brass", W);
            m.glow(0.0, 1.8, 0.0, 3.0, 5.0, 3.0, "glass", a);
            for q in [-1.0, 1.0] {
                m.r(q * 2.5, 3.6, 0.0, 1.2, 5.4, 3.2, [0.0, 0.0, q * -8.0], "plaster_white", W);
                m.r(q * 1.7, 7.0, 0.0, 1.2, 3.0, 2.8, [0.0, 0.0, q * 34.0], "plaster_white", W);
            }
            m.t(0.0, 8.8, 0.0, 0.8, 1.4, 0.8, "brass", W);
            m.t(0.0, 10.2, 0.0, 3.4, 0.6, 0.6, "leather", hue(0x7A6458));
        }
        LODESTAR => {
            m.drum(0.0, 0.0, 0.0, 3.0, 1.6, "brass", "brass", W);
            m.t(0.0, 1.6, 0.0, 3.4, 0.4, 3.4, "plaster_white", W);
            m.t(0.0, 2.0, 0.0, 1.8, 0.3, 1.8, "glass", b);
            m.t(0.0, 2.3, 0.0, 0.8, 0.2, 0.8, "plastic", hue(0x101014));
            m.r(0.0, 3.4, 3.2, 5.4, 5.0, 0.6, [-22.0, 0.0, 0.0], "brass", W);
        }
        VALUER => {
            m.t(0.0, 0.0, 0.0, 6.6, 1.0, 1.6, "leather", hue(0x7A6458));
            m.drum(0.0, 1.0, 0.0, 1.9, 1.4, "brass", "brass", W);
            m.t(0.0, 2.4, 0.0, 2.2, 0.4, 0.9, "plaster_white", W);
            m.t(0.0, 2.8, 0.0, 0.9, 0.2, 0.8, "glass", b);
            for k in 0..3 { m.t(-2.7 + 0.7 * k as f32, 1.0, 0.0, 0.5, 0.7, 1.2, "brass", W); }
        }
        DROID_ARM => {
            m.t(0.0, 0.0, 0.0, 3.6, 3.6, 3.6, "steel_dark", W);
            m.t(0.0, 3.2, 0.0, 3.2, 6.6, 3.4, "plaster_white", a);
            m.t(0.0, 9.6, 0.0, 2.5, 2.2, 2.7, "plastic", b);
            m.r(0.0, 15.0, -0.9, 3.1, 7.0, 3.3, [-12.0, 0.0, 0.0], "plaster_white", a);
            m.r(0.0, 19.2, -1.8, 2.2, 1.6, 2.4, [-12.0, 0.0, 0.0], "plastic", b);
            m.r(0.0, 21.2, -2.4, 1.6, 2.8, 3.0, [-20.0, 0.0, 0.0], "plaster_white", a);
            for (k, z) in [-3.7, -2.7, -1.7].into_iter().enumerate() {
                m.r(0.0, 23.8 - (k as f32 - 1.0).abs() * 0.3, z - 0.4, 1.1, 2.8, 0.8, [-26.0, 0.0, 0.0], "plaster_white", a);
            }
            m.r(0.9, 21.4, -4.4, 0.9, 2.2, 0.9, [34.0, 0.0, 0.0], "plaster_white", a);
        }
        DROID_LEG => {
            m.t(0.0, 0.0, 0.0, 4.2, 4.0, 4.2, "steel_dark", W);
            m.t(0.0, 3.4, 0.0, 4.4, 9.0, 4.8, "plaster_white", a);
            m.t(0.0, 12.2, 0.0, 3.2, 2.6, 3.6, "plastic", b);
            m.r(0.0, 19.0, 0.6, 3.8, 9.0, 4.2, [8.0, 0.0, 0.0], "plaster_white", a);
            m.r(0.0, 24.2, 1.3, 2.6, 1.8, 3.0, [8.0, 0.0, 0.0], "plastic", b);
            m.r(0.0, 26.0, -0.2, 3.8, 2.2, 7.6, [8.0, 0.0, 0.0], "plaster_white", a);
        }
        WOOL => {
            m.t(0.0, 0.0, 0.0, 7.0, 5.4, 7.0, "wool", a);
            m.t(0.0, 0.8, 0.0, 8.2, 3.8, 5.6, "wool", a);
            m.t(0.0, 0.8, 0.0, 5.6, 3.8, 8.2, "wool", a);
        }
        THREAD | WIRE | ROPE_COIL => {
            let (t, r) = if id == ROPE_COIL { ("cloth_rib", 5.0) } else { ("cloth_rib", 2.6) };
            m.drum(0.0, 0.0, 0.0, r, if id == ROPE_COIL { 3.0 } else { 5.0 }, t, t, a);
            if id != ROPE_COIL {
                m.b(0.0, -0.8, 0.0, 6.0, 0.9, 6.0, wood);
                m.b(0.0, 5.0, 0.0, 6.0, 0.9, 6.0, wood);
            }
        }
        NAILS => {
            for (x, z, r) in [(-1.6, 0.0, 14.0), (0.4, 1.0, -20.0), (1.8, -0.8, 6.0)] {
                m.r(x, 2.6, z, 0.6, 5.2, 0.6, [0.0, 0.0, r], "steel", W);
                m.r(x, 5.2, z, 1.6, 0.6, 1.6, [0.0, 0.0, r], "steel", W);
            }
        }
        GEAR => {
            m.drum(0.0, 0.0, 0.0, 3.6, 1.8, "brass", "brass", W);
            for k in 0..4 {
                let q = k as f32 * 45.0;
                m.r(0.0, 0.9, 0.0, 9.4, 1.6, 1.6, [0.0, q, 0.0], "brass", W);
            }
            m.b(0.0, 1.8, 0.0, 2.0, 0.4, 2.0, "steel_dark");
        }
        SPRING => {
            for k in 0..5 {
                m.b(0.0, k as f32 * 1.5, 0.0, 3.4 - (k % 2) as f32 * 0.8, 0.7, 3.4 - (k % 2) as f32 * 0.8, "steel");
            }
        }
        BOARD => {
            m.t(0.0, 0.0, 0.0, 9.0, 0.7, 7.0, "plastic", a);
            for (x, z, w) in [(-2.4, -1.4, 2.4), (1.6, 1.2, 3.0), (2.6, -2.0, 1.4), (-1.6, 2.0, 1.6)] {
                m.b(x, 0.7, z, w, 1.0, 1.8, "steel_dark");
            }
            m.t(0.0, 0.7, 3.0, 8.0, 0.4, 0.6, "gold", b);
        }
        AMBER | NERVE => {
            m.drum(0.0, 0.0, 0.0, 2.4, 6.6, "steel", "glass", W);
            m.glow(0.0, 0.8, 0.0, 2.8, 4.8, 2.8, "bio_membrane", a);
        }
        TAG => {
            m.t(0.0, 0.0, 0.0, 4.0, 4.6, 0.6, "plastic", a);
            m.b(0.0, 4.2, 0.0, 1.4, 1.4, 0.8, "steel");
            m.t(0.0, 1.0, -0.4, 2.8, 0.6, 0.2, "plastic", b);
        }
        FLOUR | GRAIN | SUGAR | GUNPOWDER | SLOP => {
            m.t(0.0, 0.0, 0.0, 6.4, 6.0, 4.8, "cloth_rib", if id == GUNPOWDER { hue(0x6A5038) } else { hue(0xD8C8A4) });
            m.t(0.0, 6.0, 0.0, 4.0, 1.6, 3.0, "cloth_rib", hue(0xB8A47C));
            m.t(0.0, 1.8, -2.5, 3.4, 2.4, 0.3, "plaster_white", a);
        }
        INK | DYE | OIL | GLUE | HONEY | MILK | SALVE | ANTISEPTIC | POISON | ANTIDOTE => {
            m.drum(0.0, 0.0, 0.0, 2.6, 6.0, "glass", "glass", W);
            m.t(0.0, 0.4, 0.0, 3.4, 4.4, 3.4, "plaster_white", a);
            m.t(0.0, 6.0, 0.0, 2.2, 1.6, 2.2, "oak_log", if id == POISON { hue(0x302030) } else { W });
            m.t(0.0, 1.8, -2.4, 3.0, 2.2, 0.3, "paper", b);
        }
        SOAP => m.t(0.0, 0.0, 0.0, 6.0, 2.4, 3.8, "plaster_white", a),
        PLASTER => {
            m.drum(0.0, 0.0, 0.0, 3.6, 5.0, "plaster_white", "steel", W);
            m.t(0.0, 5.0, 0.0, 5.0, 0.6, 5.0, "plaster_white", a);
        }
        EGG => {
            m.t(0.0, 0.4, 0.0, 3.2, 3.6, 3.2, "plaster_white", a);
            m.t(0.0, 0.0, 0.0, 2.2, 5.0, 2.2, "plaster_white", a);
        }
        RUBBER => m.t(0.0, 0.0, 0.0, 6.0, 3.0, 6.0, "plastic", a),
        // ---- tools
        AXE | PICKAXE | SHOVEL | HOE | HAMMER => {
            let h = if id == HAMMER { 12.0 } else { 25.0 };
            shaft(m, h, 1.5);
            match id {
                AXE => {
                    m.b(0.0, h - 6.0, -2.6, 1.8, 6.0, 5.0, "steel");
                    m.b(0.0, h - 7.2, -5.4, 0.9, 8.4, 1.6, "brushed");
                }
                PICKAXE => {
                    m.b(0.0, h - 2.2, 0.0, 2.0, 2.4, 9.0, "steel");
                    m.r(0.0, h - 2.2, -6.4, 1.5, 1.8, 5.2, [-22.0, 0.0, 0.0], "brushed", W);
                    m.r(0.0, h - 2.2, 6.4, 1.5, 1.8, 5.2, [22.0, 0.0, 0.0], "brushed", W);
                }
                SHOVEL => {
                    m.b(0.0, h - 1.0, 0.0, 6.4, 8.0, 0.9, "steel");
                    m.b(0.0, h + 7.0, 0.0, 4.4, 1.6, 0.8, "brushed");
                    m.b(0.0, 0.0, 0.0, 5.0, 1.4, 1.6, wood);
                }
                HOE => {
                    m.b(0.0, h - 1.6, -3.2, 1.4, 1.6, 6.0, "steel");
                    m.r(0.0, h - 3.6, -5.8, 6.4, 5.0, 0.8, [14.0, 0.0, 0.0], "brushed", W);
                }
                _ => {
                    m.b(0.0, h - 1.6, 0.0, 3.4, 3.6, 7.2, "steel_dark");
                    m.b(0.0, h - 1.9, -3.8, 3.8, 4.2, 1.0, "steel");
                }
            }
        }
        SAW => {
            m.b(0.0, 0.0, 0.6, 1.6, 4.6, 4.6, wood);
            m.b(0.0, 4.0, 0.0, 0.5, 15.0, 4.2, "steel");
            m.b(0.0, 4.0, -2.4, 0.4, 14.6, 0.8, "grate");
        }
        SICKLE => {
            grip(m, 5.0);
            m.r(0.0, 7.0, -1.2, 0.7, 5.0, 1.6, [28.0, 0.0, 0.0], "steel", W);
            m.r(0.0, 10.8, -4.4, 0.7, 5.6, 1.6, [66.0, 0.0, 0.0], "steel", W);
            m.r(0.0, 11.0, -8.6, 0.7, 4.6, 1.3, [112.0, 0.0, 0.0], "steel", W);
        }
        SHEARS => {
            for q in [-1.0, 1.0] {
                m.r(0.0, 2.4, q * 1.7, 1.0, 5.2, 1.4, [q * 16.0, 0.0, 0.0], "steel_dark", W);
                m.r(0.0, 8.6, -q * 0.9, 0.7, 8.4, 1.5, [-q * 8.0, 0.0, 0.0], "steel", W);
            }
        }
        NEEDLE => {
            m.r(0.0, 4.6, 0.0, 0.5, 9.0, 0.5, [0.0, 0.0, 14.0], "steel", W);
            m.drum(1.8, 0.0, 0.0, 1.6, 3.4, "oak_planks", "cloth_rib", b);
        }
        ROD => {
            m.r(0.0, 24.0, 0.0, 0.9, 48.0, 0.9, [0.0, 0.0, 0.0], "birch_log", W);
            m.t(0.0, 1.0, 0.0, 1.8, 7.0, 1.8, "cloth_rib", hue(0x6A4A2A));
            m.b(0.0, 8.4, 1.4, 2.0, 2.4, 2.0, "steel_dark");
            m.t(0.0, 20.0, -10.0, 0.2, 28.0, 0.2, "plaster_white", W);
        }
        LOCKPICK => {
            m.b(0.0, 0.0, 0.0, 1.4, 3.0, 0.8, "steel_dark");
            m.b(0.0, 3.0, 0.0, 0.5, 7.0, 0.5, "steel");
            m.b(0.0, 9.4, -0.6, 0.5, 0.7, 1.6, "steel");
        }
        LIGHTER => {
            m.b(-1.0, 0.0, 0.0, 1.0, 6.0, 4.0, "steel");
            m.r(2.0, 2.4, 0.0, 3.4, 4.0, 3.0, [0.0, 20.0, 12.0], "stone", hue(0x5A5A64));
        }
        COMPASS => {
            m.drum(0.0, 0.0, 0.0, 3.6, 1.8, "paper", "brass", W);
            m.t(0.0, 1.8, -1.1, 0.7, 0.4, 2.6, "plaster_white", b);
            m.t(0.0, 1.8, 1.1, 0.7, 0.4, 2.6, "steel", W);
        }
        MAP => {
            m.t(0.0, 0.0, 0.0, 11.0, 0.5, 8.0, "paper", a);
            m.t(-2.0, 0.5, 0.6, 4.0, 0.2, 3.6, "plaster_white", b);
            m.t(3.0, 0.5, -1.4, 2.6, 0.2, 2.6, "plaster_white", hue(0x4A7AB0));
        }
        COLLAR => {
            hoop(m, 2.9, 5.4);
            for k in 0..5 {
                let flat = k % 2 == 0;
                m.r(0.0, 2.4 - k as f32 * 1.35, -4.6, if flat { 1.3 } else { 0.42 }, 1.8, if flat { 0.42 } else { 1.3 }, [0.0; 3], "steel", W);
            }
        }
        CHAIN_END => {
            // wound twice round the fist, link by link
            const N: usize = 10;
            for i in 0..2 * N {
                let a = i as f32 / N as f32 * std::f32::consts::TAU;
                let (s, c) = a.sin_cos();
                let (out, along) = (Vec3::new(s, c, 0.0), Vec3::new(c, -s, 0.0));
                let at = Vec3::new(s * 1.85, c * 2.15, i as f32 / N as f32 * 1.05 - 1.05);
                let flat = i % 2 == 0;
                let across = if flat { Vec3::Z } else { out };
                for e in [-1.0, 1.0] {
                    let (p, q) = (at + across * 0.36 * e, at + along * 0.58 * e);
                    let turn = [0.0, 0.0, -a.to_degrees()];
                    m.r(p.x, p.y, p.z, 1.36, 0.25, 0.25, turn, "steel", W);
                    m.r(q.x, q.y, q.z, 0.25, if flat { 0.25 } else { 0.95 }, if flat { 0.95 } else { 0.25 }, turn, "steel", W);
                }
            }
        }
        CUFFS => {
            for q in [-1.0, 1.0] {
                for (y, w) in [(0.6, 3.4), (4.6, 3.4)] {
                    m.b(q * 3.2, y, 0.0, w, 0.8, 0.9, "steel");
                }
                for p in [-1.0, 1.0] {
                    m.b(q * 3.2 + p * 1.9, 1.0, 0.0, 0.8, 4.0, 0.9, "steel");
                }
            }
            m.b(0.0, 2.6, 0.0, 2.6, 0.7, 0.7, "chain");
        }
        HANDSET => {
            m.t(0.0, 0.0, 0.0, 4.0, 7.6, 0.9, "plastic", a);
            m.glow(0.0, 1.0, -0.5, 3.4, 5.8, 0.2, "screen", b);
        }
        // ---- medicine
        BANDAGE => {
            m.drum(0.0, 0.0, 0.0, 3.0, 4.0, "plaster_white", "cloth", a);
            m.t(0.0, 1.0, -2.0, 1.0, 2.2, 0.4, "plaster_white", b);
            m.t(0.0, 1.6, -2.0, 2.2, 1.0, 0.45, "plaster_white", b);
        }
        SPLINT => {
            for q in [-1.0, 1.0] {
                m.b(q * 1.8, 0.0, 0.0, 1.4, 13.0, 0.8, "birch_planks");
            }
            for y in [2.0, 9.0] {
                m.t(0.0, y, 0.0, 5.4, 1.8, 1.4, "cloth", W);
            }
        }
        TOURNIQUET => {
            m.t(0.0, 0.0, 0.0, 8.0, 1.8, 3.4, "cloth_rib", a);
            m.r(0.0, 2.4, 0.0, 6.0, 0.9, 0.9, [0.0, 30.0, 0.0], "steel", W);
        }
        SUTURES => {
            m.t(0.0, 0.0, 0.0, 7.0, 1.4, 5.0, "plaster_white", a);
            m.r(0.6, 1.8, 0.0, 4.4, 0.4, 0.4, [0.0, 34.0, 0.0], "steel", W);
            m.t(-1.8, 1.4, 1.2, 1.8, 0.8, 1.8, "cloth_rib", b);
        }
        PAINKILLER | ANTIBIOTIC => {
            m.drum(0.0, 0.0, 0.0, 2.4, 5.0, "plaster_white", "plaster_white", if id == PAINKILLER { hue(0xE8A03A) } else { a });
            m.drum(0.0, 5.0, 0.0, 2.6, 1.4, "plaster_white", "plaster_white", W);
            m.t(0.0, 1.2, -2.2, 3.0, 2.2, 0.4, "paper", W);
        }
        MORPHINE | STIMULANT | SEDATIVE => {
            m.drum(0.0, 1.6, 0.0, 1.2, 6.0, "glass", "glass", W);
            m.t(0.0, 1.8, 0.0, 1.4, 4.0, 1.4, "plaster_white", a);
            m.b(0.0, 7.6, 0.0, 0.3, 3.2, 0.3, "steel");
            m.b(0.0, 0.4, 0.0, 0.7, 1.4, 0.7, "steel");
            m.b(0.0, 0.0, 0.0, 2.4, 0.5, 2.4, "steel");
        }
        BLOOD_BAG => {
            m.t(0.0, 0.8, 0.0, 6.0, 7.4, 1.8, "glass", W);
            m.t(0.0, 1.0, 0.0, 5.2, 5.6, 1.4, "plaster_white", a);
            m.t(0.0, 3.0, -1.0, 2.8, 2.4, 0.3, "paper", W);
            m.b(0.0, 8.0, 0.0, 1.4, 1.4, 0.8, "plastic");
        }
        HERBS => {
            for (x, r, c) in [(-1.6, 16.0, a), (0.0, -3.0, b), (1.6, -18.0, a)] {
                m.r(x, 4.0, 0.0, 0.6, 7.6, 0.6, [0.0, 0.0, r], "plaster_white", b);
                m.r(x * 1.8, 6.6, 0.0, 2.8, 3.0, 1.0, [0.0, 24.0, r], "plaster_white", c);
            }
            m.t(0.0, 1.6, 0.0, 2.8, 1.2, 1.6, "cloth_rib", hue(0xC8A264));
        }
        // ---- the garden
        FLOWER_SEED => {
            m.b(0.0, 0.0, 0.0, 6.0, 8.0, 0.8, "paper");
            m.t(0.0, 2.4, -0.5, 3.0, 3.0, 0.3, "fur", a);
        }
        WHEAT_SEED | CARROT_SEED | CORN_SEED | TOMATO_SEED => {
            m.t(0.0, 0.0, 0.0, 5.0, 6.6, 0.9, "paper", hue(0xE8DCC0));
            m.t(0.0, 2.4, -0.5, 3.4, 3.2, 0.2, "plaster_white", a);
            m.t(0.0, 5.6, -0.5, 5.0, 1.0, 0.3, "plaster_white", b);
        }
        CARROT_ROOT => {
            m.t(0.0, 0.0, 0.0, 1.0, 2.4, 1.0, "plaster_white", a);
            m.t(0.0, 2.0, 0.0, 1.9, 3.0, 1.9, "plaster_white", a);
            m.t(0.0, 4.8, 0.0, 2.8, 3.2, 2.8, "plaster_white", a);
            for r in [-18.0, 4.0, 22.0] {
                m.r(r * 0.05, 10.0, 0.0, 0.8, 4.4, 0.8, [r * 0.6, 0.0, r], "plaster_white", b);
            }
        }
        MAIZE => {
            m.drum(0.0, 1.0, 0.0, 1.7, 8.6, "plaster_white", "cloth_rib", a);
            for q in [-1.0, 1.0] {
                m.r(q * 1.5, 3.0, 0.4, 0.8, 7.0, 2.2, [0.0, 0.0, -q * 9.0], "plaster_white", b);
            }
        }
        TOMATO_FRUIT | BERRIES | MUSHROOM_CAP => match id {
            TOMATO_FRUIT => {
                m.t(0.0, 0.3, 0.0, 4.2, 3.4, 4.2, "plaster_white", a);
                m.t(0.0, 0.0, 0.0, 3.2, 4.2, 3.2, "plaster_white", a);
                m.t(0.0, 4.0, 0.0, 2.6, 0.6, 0.8, "plaster_white", b);
                m.t(0.0, 4.0, 0.0, 0.8, 0.6, 2.6, "plaster_white", b);
            }
            BERRIES => {
                for (x, y, z) in [(-1.2, 0.0, 0.4), (1.2, 0.0, 0.2), (0.0, 0.2, -1.2), (0.0, 1.8, 0.0)] {
                    m.t(x, y, z, 2.1, 2.1, 2.1, "plaster_white", a);
                }
                m.t(0.0, 3.8, 0.0, 2.8, 0.5, 1.6, "plaster_white", b);
            }
            _ => {
                m.t(0.0, 0.0, 0.0, 1.8, 3.4, 1.8, "plaster_white", b);
                m.t(0.0, 3.2, 0.0, 5.6, 1.8, 5.6, "plaster_white", a);
                m.t(0.0, 5.0, 0.0, 3.6, 1.0, 3.6, "plaster_white", a);
                m.t(-1.4, 4.4, -2.7, 1.0, 0.8, 0.3, "plaster_white", W);
            }
        },
        RATION => {
            m.t(0.0, 0.0, 0.0, 7.0, 3.4, 5.0, "paper", a);
            m.t(0.0, 0.2, 0.0, 7.3, 3.1, 1.0, "cloth_rib", b);
            m.t(0.0, 0.2, 0.0, 1.0, 3.1, 5.3, "cloth_rib", b);
        }
        _ => m.t(0.0, 0.0, 0.0, 5.0, 5.0, 5.0, "plaster_white", a),
    }
}

/// Quads for any item but clothing, in texels.
/// A flower of no particular breeding, for when nobody has said which.
pub const ANY_FLOWER: u32 = 28 | 12 << 5 | 20 << 10 | 1 << 15 | 2 << 18 | 1 << 20;

/// A bred flower as itself, or printed on the packet its seed comes in.
pub fn flower_icon(packet: bool, look: u32, size: i32) -> Canvas {
    let q = props::model(props::p::BLOSSOM, 0, 2, look, 1.0);
    if !packet {
        return portrait(&q, size, 2.55, 0.62);
    }
    let mut m = M::fresh(0, 2, 3);
    m.b(0.0, 0.0, 0.0, 15.0, 20.0, 1.6, "paper");
    m.b(0.0, 17.0, 0.0, 15.4, 3.4, 2.0, "awning_ochre");
    // the head of the flower, laid flat against the paper in the middle of it, and a little larger than it is: whatever is above the stem, which is as long as its number says
    let stem = 9.0 + (look >> 20 & 3) as f32 * 3.2;
    let r = Mat3::from_rotation_x(1.2);
    let mut v = m.q;
    v.extend(q.into_iter().filter(|q| q.p.iter().all(|p| p.y > stem - 0.8)).map(|q| Quad { p: q.p.map(|p| r * (p - Vec3::Y * (stem + 1.4)) * 1.3 + Vec3::new(0.0, 7.4, 4.0)), n: r * q.n, ..q }));
    portrait(&v, size, 0.18, 0.10)
}

pub fn model(id: u16, culture: u8, tier: u8) -> Vec<Quad> {
    if id == CUT_FLOWER {
        return props::model(props::p::BLOSSOM, 0, 2, ANY_FLOWER, 1.0);
    }
    if let Some(k) = item::prop_of(id) {
        // (as those make it who have such things)
        let (c, t) = props::proper(k, culture, tier);
        return props::posed(k, c, t, 3, 1.0);
    }
    if let Some(c) = item::class_of(id) {
        return tiled(&Piece::plain(c).model(), 32.0 / 48.0, false);
    }
    if let Some(q) = rounds::made(id) {
        return tiled(&q, rounds::FINE, true);
    }
    let mut m = M::fresh(culture, 2, 3);
    if (THING0..WEAR0).contains(&id) {
        thing(id, &mut m);
        return m.q;
    }
    if id >= WEAR0 {
        // folded: a square of the cloth it is cut from
        m.t(0.0, 0.0, 0.0, 9.0, 3.0, 7.0, "cloth", W);
        return m.q;
    }
    // a block in miniature
    let b = &BLOCKS[(id as usize).min(BLOCKS.len() - 1)];
    match b.kind {
        block::Kind::Model => props::station(id, culture, 3),
        block::Kind::Torch => {
            let candle = id == block::CANDLE;
            let h = if candle { 7.0 } else { 13.0 };
            m.t(0.0, 0.0, 0.0, 2.2, h, 2.2, if candle { "plaster_white" } else { "oak_log" }, W);
            if !candle {
                m.b(0.0, h - 2.0, 0.0, 3.0, 2.6, 3.0, "ember");
            }
            m.glow(0.0, h, 0.0, 3.6, 5.0, 0.4, "fire", W);
            m.glow(0.0, h, 0.0, 0.4, 5.0, 3.6, "fire", W);
            m.q
        }
        block::Kind::Lantern => {
            let metal = if b.tex[0].is_empty() { "steel_dark" } else { b.tex[0] };
            m.b(0.0, 0.0, 0.0, 8.0, 1.6, 8.0, metal);
            m.glow(0.0, 1.6, 0.0, 6.4, 8.4, 6.4, b.tex[1], W);
            m.b(0.0, 10.0, 0.0, 8.0, 1.8, 8.0, metal);
            m.b(0.0, 11.8, 0.0, 1.2, 3.0, 1.2, metal);
            m.q
        }
        block::Kind::Ladder => {
            // two uprights, and what one climbs on
            for x in [-4.6, 4.6] {
                m.b(x, 0.0, 0.0, 1.8, 16.0, 1.8, b.tex[1]);
            }
            for k in 0..4 {
                m.b(0.0, 1.5 + k as f32 * 3.9, 0.0, 7.4, 1.4, 1.1, b.tex[1]);
            }
            m.q
        }
        block::Kind::Rail => {
            // a length of it, on its sleepers
            for z in [-6.0, -2.0, 2.0, 6.0] {
                m.b(0.0, 0.0, z, 14.0, 1.3, 2.4, b.tex[1]);
            }
            for x in [-4.4, 4.4] {
                m.b(x, 1.3, 0.0, 1.4, 1.8, 16.0, b.tex[0]);
            }
            m.q
        }
        block::Kind::Plant | block::Kind::Crop | block::Kind::Vine | block::Kind::Chain | block::Kind::Flat | block::Kind::Door => {
            // flat things are shown flat, and what takes its green from the country it grows in is as green as anywhere
            let mut q = Vec::new();
            card(&mut q, tex::id(b.tex[1]), 0.0);
            if b.flags & (block::f::GRASS | block::f::FOLIAGE) != 0 {
                q.iter_mut().for_each(|q| q.tint = [0x86, 0xB4, 0x5A]);
            }
            q
        }
        _ => {
            let s = 9.0;
            let mut q = vec![];
            for (n, r, u, t) in [
                (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, 1), (Vec3::Z, Vec3::X, Vec3::Y, 1), (Vec3::NEG_X, Vec3::Z, Vec3::Y, 1),
                (Vec3::X, Vec3::NEG_Z, Vec3::Y, 1), (Vec3::Y, Vec3::NEG_X, Vec3::Z, 0), (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z, 2),
            ] {
                let o = Vec3::new(0.0, s * 0.5, 0.0) + n * s * 0.5;
                let (r, u) = (r * s * 0.5, u * s * 0.5);
                let f = &fast()[id as usize];
                let green = f.flags & (block::f::GRASS | block::f::FOLIAGE) != 0;
                let c = if green { Rgb::hex(0x86B45A) } else { W };
                q.push(Quad { p: [o - r + u, o - r - u, o + r - u, o + r + u], n, uv: [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X], layer: tex::id(match b.tex[t] { "clad" => "cladding_black", x => x }), tint: [c.0, c.1, c.2], flags: if matches!(b.kind, block::Kind::Glass | block::Kind::Leaves) { Q_CUT } else { 0 } });
            }
            q
        }
    }
}

fn card(q: &mut Vec<Quad>, layer: u16, z: f32) {
    let s = 6.5;
    for (n, k) in [(Vec3::NEG_Z, -1.0), (Vec3::Z, 1.0)] {
        let r = Vec3::X * s * k;
        let u = Vec3::Y * s;
        let o = Vec3::new(0.0, s, z);
        q.push(Quad { p: [o - r + u, o - r - u, o + r - u, o + r + u], n, uv: [Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X], layer, tint: [255; 3], flags: Q_CUT });
    }
}

/// The palest square of plain plaster there is: where it lies, and what colour it has. A tile that shows only that,
/// dyed, is a tile of any colour.
fn blank() -> (u16, Vec2, [f32; 3]) {
    static B: OnceLock<(u16, Vec2, [f32; 3])> = OnceLock::new();
    *B.get_or_init(|| {
        let layer = tex::id("plaster_white");
        let t = &tex::all()[layer as usize];
        let (x, y) = (0..32 * 32).map(|i| (i % 32, i / 32)).max_by_key(|(x, y)| { let c = t.get(*x, *y); c[0].min(c[1]).min(c[2]) }).unwrap_or((0, 0));
        let c = t.get(x, y);
        (layer, (Vec2::new(x as f32, y as f32) + 0.5) / 32.0, [0, 1, 2].map(|i| c[i].max(1) as f32))
    })
}
/// Whatever comes off the gunsmith's bench, in the world's own way of making things: a small tile for each square of
/// its painting, `k` of the world's texels to a side. Not `fine`: one for each face, for what is only seen in passing.
pub fn tiled(m: &Model, k: f32, fine: bool) -> Vec<Quad> {
    let (layer, at, pale) = blank();
    let look = |uv: Vec2| m.px[((uv.y * m.h as f32) as i32).clamp(0, m.h - 1) as usize * m.w as usize + ((uv.x * m.w as f32) as i32).clamp(0, m.w - 1) as usize];
    let mut out = vec![];
    for part in &m.parts {
        for f in (0..part.pos.len()).step_by(4) {
            let (p, uv, n) = ([0, 1, 2, 3].map(|i| part.pos[f + i] * k), [0, 1, 2, 3].map(|i| part.uv[f + i]), part.nrm[f]);
            let span = |a: usize, b: usize| ((uv[a] - uv[b]) * Vec2::new(m.w as f32, m.h as f32)).length().round().max(1.0) as i32;
            // so many across, so many down
            let (w, h) = (span(0, 3).max(span(1, 2)), span(0, 1).max(span(3, 2)));
            let on = |v: [Vec3; 4], a: f32, b: f32| v[0].lerp(v[3], a).lerp(v[1].lerp(v[2], a), b);
            let paint = |a: f32, b: f32| look(uv[0].lerp(uv[3], a).lerp(uv[1].lerp(uv[2], a), b));
            let mut lay = |x: [f32; 2], y: [f32; 2], c: [f32; 3], glow: bool| {
                let q = [on(p, x[0], y[0]), on(p, x[0], y[1]), on(p, x[1], y[1]), on(p, x[1], y[0])];
                let ahead = (q[1] - q[0]).cross(q[2] - q[0]).dot(n) >= 0.0;
                let tint = [0, 1, 2].map(|i| (c[i] / pale[i] * 255.0).clamp(0.0, 255.0) as u8);
                out.push(Quad { p: if ahead { q } else { [q[0], q[3], q[2], q[1]] }, n, uv: [at; 4], layer, tint, flags: if glow { Q_GLOW } else { 0 } });
            };
            let mut sum = [0.0f32; 4];
            for j in 0..h {
                let y = [j as f32 / h as f32, (j + 1) as f32 / h as f32];
                for i in 0..w {
                    let x = [i as f32 / w as f32, (i + 1) as f32 / w as f32];
                    let c = paint((x[0] + x[1]) * 0.5, (y[0] + y[1]) * 0.5);
                    if c[3] < 64 {
                        continue;
                    }
                    let rgb = [0, 1, 2].map(|i| c[i] as f32);
                    if fine {
                        lay(x, y, rgb, c[3] < 230);
                    } else {
                        sum = [sum[0] + rgb[0], sum[1] + rgb[1], sum[2] + rgb[2], sum[3] + 1.0];
                    }
                }
            }
            // (thin sheet with more holes than metal is left out)
            if !fine && sum[3] * 2.0 > (w * h) as f32 {
                lay([0.0, 1.0], [0.0, 1.0], [0, 1, 2].map(|i| sum[i] / sum[3]), false);
            }
        }
    }
    out
}

// ------------------------------------------------------------------ pictures

struct Easel {
    c: Canvas,
    z: Vec<f32>,
}

/// One flat-shaded textured triangle in screen space.
fn tri(e: &mut Easel, p: [Vec3; 3], uv: [Vec2; 3], shade: impl Fn(Vec2) -> Option<[u8; 4]>) {
    let (w, h) = (e.c.w, e.c.h);
    let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
    if area.abs() < 1e-5 {
        return;
    }
    let lo = p[0].min(p[1]).min(p[2]);
    let hi = p[0].max(p[1]).max(p[2]);
    for y in (lo.y.floor().max(0.0) as i32)..=(hi.y.ceil().min(h as f32 - 1.0) as i32) {
        for x in (lo.x.floor().max(0.0) as i32)..=(hi.x.ceil().min(w as f32 - 1.0) as i32) {
            let q = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let k = |a: Vec3, b: Vec3| (b.x - a.x) * (q.y - a.y) - (q.x - a.x) * (b.y - a.y);
            let (a, b, c) = (k(p[1], p[2]) / area, k(p[2], p[0]) / area, k(p[0], p[1]) / area);
            if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                continue;
            }
            let z = p[0].z * a + p[1].z * b + p[2].z * c;
            let i = (y * w + x) as usize;
            if z >= e.z[i] {
                continue;
            }
            if let Some(px) = shade(uv[0] * a + uv[1] * b + uv[2] * c) {
                e.z[i] = z;
                e.c.px[i] = px;
            }
        }
    }
}

/// Paint quads as they would look on a shelf, fitted to a square.
pub fn portrait(quads: &[Quad], size: i32, yaw: f32, pitch: f32) -> Canvas {
    let mut e = Easel { c: Canvas::new(size, size), z: vec![f32::MAX; (size * size) as usize] };
    if quads.is_empty() {
        return e.c;
    }
    let m = Mat3::from_rotation_x(pitch) * Mat3::from_rotation_y(yaw);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for q in quads {
        for p in q.p {
            let v = m * p;
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let span = (hi.x - lo.x).max(hi.y - lo.y).max(1.0);
    let k = (size as f32 - 3.0) / span;
    let mid = (lo + hi) * 0.5;
    let sun = Vec3::new(-0.35, 0.85, 0.55).normalize();
    let all = tex::all();
    // see-through things last
    let mut order: Vec<&Quad> = quads.iter().collect();
    order.sort_by_key(|q| q.flags & props::Q_BLEND);
    for q in order {
        let n = m * q.n;
        if n.z < -0.02 && q.flags & Q_CUT == 0 {
            continue;
        }
        let v = q.p.map(|p| {
            let v = (m * p - mid) * k;
            Vec3::new(size as f32 * 0.5 + v.x, size as f32 * 0.5 - v.y, -v.z)
        });
        let light = if q.flags & Q_GLOW != 0 { 1.25 } else { 0.62 + 0.46 * n.dot(sun).max(0.0) + 0.10 * n.y };
        let t = &all[q.layer as usize];
        let clear = q.flags & props::Q_BLEND != 0;
        let shade = |uv: Vec2| -> Option<[u8; 4]> {
            let c = t.get((uv.x.rem_euclid(1.0) * 32.0) as i32, (uv.y.rem_euclid(1.0) * 32.0) as i32);
            if c[3] < 90 {
                return None;
            }
            let f = |i: usize| (c[i] as f32 * q.tint[i] as f32 / 255.0 * light).min(255.0) as u8;
            Some([f(0), f(1), f(2), if clear { 150 } else { 255 }])
        };
        tri(&mut e, [v[0], v[1], v[2]], [q.uv[0], q.uv[1], q.uv[2]], shade);
        tri(&mut e, [v[0], v[2], v[3]], [q.uv[0], q.uv[2], q.uv[3]], shade);
    }
    outline(&mut e.c);
    e.c
}

/// A dark edge sets small pictures off from whatever is behind them. What is nearly black itself
/// (coal, a crow's feather, mourning clothes) is lifted a little and gets a pale edge instead,
/// or it would be lost on the black glass of a slot.
pub fn outline(c: &mut Canvas) {
    let solid: Vec<f32> = c.px.iter().filter(|p| p[3] > 200).map(|p| p[0] as f32 * 0.30 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11).collect();
    let mean = solid.iter().sum::<f32>() / solid.len().max(1) as f32;
    let k = ((62.0 - mean) / 34.0).clamp(0.0, 1.0);
    if k > 0.0 {
        for p in c.px.iter_mut().filter(|p| p[3] > 0) {
            for (i, lift) in [9.0, 12.0, 14.0].iter().enumerate() {
                p[i] = (p[i] as f32 * (1.0 + 0.75 * k) + lift * k).min(255.0) as u8;
            }
        }
    }
    let edge = [(16.0, 78.0), (11.0, 98.0), (14.0, 102.0)].map(|(a, b): (f32, f32)| (a + (b - a) * k) as u8);
    let was = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if was.get(x, y)[3] == 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| was.inside(x + a, y + b) && was.get(x + a, y + b)[3] > 0) {
                c.put(x, y, [edge[0], edge[1], edge[2], 235]);
            }
        }
    }
}

/// A picture of something off the gunsmith's bench. It is drawn twice as large and brought down, so that a barrel two
/// squares thick is not a row of teeth.
pub fn drawn(m: &Model, w: i32, h: i32, v: &View) -> Canvas {
    const K: i32 = 2;
    let q = m.picture(w * K, h * K, v, |_| Affine3A::IDENTITY);
    let mut c = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (mut sum, mut n) = ([0u32; 3], 0);
            for (i, j) in (0..K * K).map(|i| (i % K, i / K)) {
                let p = q.get(x * K + i, y * K + j);
                if p[3] > 0 {
                    n += 1;
                    (0..3).for_each(|t| sum[t] += p[t] as u32);
                }
            }
            if n * 2 >= (K * K) as u32 {
                c.put(x, y, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
            }
        }
    }
    outline(&mut c);
    c
}
/// How a weapon lies in its picture: across the corner of a square one, along a wide one.
pub fn posed(c: Class, w: i32, h: i32) -> View {
    // (what is swung stands on its hilt in its own space, and what is fired lies along the page)
    let stood = c.action() == Action::Hand;
    let square = w < h * 3 / 2;
    // (a bow is as tall as a sword is long: on a wide page it lies on its back, with the arrow upward)
    let roll = match (stood, square) { (true, true) => -45.0, (true, false) => -84.0, (false, true) => 32.0, (false, false) if c == Class::Bow => 84.0, (false, false) => 4.0 };
    View { yaw: if stood { 64.0 } else { 24.0 }, pitch: if stood { 0.0 } else { 10.0 }, roll, near: 2.4, fill: 0.94, dim: 1.0 }
}

/// A block in miniature, cut the way it has been cut (`block::cut`): as it would stand by itself, or between two of its kind.
pub fn cut_model(id: u16, cut: u8) -> Vec<Quad> {
    use block::shape::*;
    let (form, links) = match cut { 1 => (SLAB, 0), 2 => (STAIR + 2, 0), 3 => (PANEL, 0), 4 => (WALL, 0b1010), 5 => (FENCE, 0b1010), 6 => (BEAM_X, 0), 7 => (POST, 0), 8 => (PANE, 0b1010), 9 => (PLATE, 0), 10 => (CARPET, 0), 11 => (CEIL, 0), 12 => (THIN, 0), _ => (CUBE, 0) };
    let mut bs = vec![];
    boxes(st(id, form), links, &mut bs);
    let (lo, hi) = bs.iter().fold((Vec3::ONE, Vec3::ZERO), |(lo, hi), b| (lo.min(Vec3::new(b[0], b[1], b[2])), hi.max(Vec3::new(b[3], b[4], b[5]))));
    let mid = Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5);
    let b = &BLOCKS[(id as usize).min(BLOCKS.len() - 1)];
    let mut q = vec![];
    for x in &bs {
        let (lo, hi) = (Vec3::new(x[0], x[1], x[2]), Vec3::new(x[3], x[4], x[5]));
        let (c, h) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        for (n, r, u, t) in [
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, 1), (Vec3::Z, Vec3::X, Vec3::Y, 1), (Vec3::NEG_X, Vec3::Z, Vec3::Y, 1),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y, 1), (Vec3::Y, Vec3::NEG_X, Vec3::Z, 0), (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z, 2),
        ] {
            let (o, rh, uh) = (c + n * h, r * h, u * h);
            let p = [o - rh + uh, o - rh - uh, o + rh - uh, o + rh + uh];
            // the part of the picture that would be there on a whole block
            let along = |v: Vec3, a: Vec3| { let k = v.dot(a); if a.x + a.y + a.z < 0.0 { 1.0 + k } else { k } };
            q.push(Quad { p: p.map(|v| (v - mid) * 10.0), n, uv: p.map(|v| Vec2::new(along(v, r), 1.0 - along(v, u))), layer: tex::id(match b.tex[t] { "clad" => "cladding_black", x => x }), tint: [255; 3], flags: 0 });
        }
    }
    q
}
pub fn cut_icon(id: u16, cut: u8, size: i32) -> Canvas {
    portrait(&cut_model(id, cut), size, 2.55, 0.50)
}

/// The picture of an item.
pub fn icon(id: u16, culture: u8, size: i32) -> Canvas {
    if id >= WEAR0 {
        let d = (id - WEAR0) as usize;
        let mut r = crate::rng::Rng::new(id as u64 * 7 + 1);
        return wear_icon(&Garment::make(d as u16, 1, &mut r), size);
    }
    if let Some(c) = item::class_of(id) {
        return drawn(&Piece::plain(c).model(), size, size, &posed(c, size, size));
    }
    if let (Some(m), Some(v)) = (rounds::made(id), rounds::view(id)) {
        return drawn(&m, size, size, &v);
    }
    let q = model(id, culture, 2);
    let flat = id != 0 && id < PROP0 && matches!(BLOCKS[(id as usize).min(BLOCKS.len() - 1)].kind, block::Kind::Plant | block::Kind::Crop | block::Kind::Vine | block::Kind::Chain | block::Kind::Flat | block::Kind::Door);
    let tall = {
        let (lo, hi) = q.iter().flat_map(|q| q.p).fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        let w = q.iter().flat_map(|q| q.p).fold(0.0f32, |a, p| a.max(p.x.abs()));
        (hi - lo) / (w * 2.0 + 0.1)
    };
    if flat {
        return portrait(&q, size, 0.0 + std::f32::consts::PI, 0.0);
    }
    if tall > 3.0 && (THING0..WEAR0).contains(&id) {
        // long things lie across the corner of the square
        let r = Mat3::from_rotation_z(-0.72);
        let q: Vec<Quad> = q.iter().map(|q| Quad { p: q.p.map(|p| r * Mat3::from_rotation_y(1.15) * p), n: r * Mat3::from_rotation_y(1.15) * q.n, ..*q }).collect();
        return portrait(&q, size, 0.0, 0.10);
    }
    portrait(&q, size, 2.55, 0.50)
}

/// A piece of furniture as those make it who made it, for a house like that, and that very copy of it.
pub fn goods_icon(kind: u16, culture: u8, tier: u8, seed: u32, size: i32) -> Canvas {
    portrait(&props::posed(kind, culture, tier, if seed == 0 { 3 } else { seed }, 1.0), size, 2.55, 0.50)
}
/// One block, or as much of it as goes into `s`, with its foot at `o`: on a whole one there are nine units of a miniature to a side.
fn lump(out: &mut Vec<Quad>, id: u16, o: [f32; 3], s: [f32; 3]) {
    let (b, k) = (&BLOCKS[id as usize], &fast()[id as usize]);
    let c = if k.flags & (block::f::GRASS | block::f::FOLIAGE) != 0 { Rgb::hex(0x86B45A) } else { W };
    let (o, h) = (Vec3::from(o) + Vec3::Y * s[1] * 0.5, Vec3::from(s) * 0.5);
    for (n, r, u, t) in [
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y, 1), (Vec3::Z, Vec3::X, Vec3::Y, 1), (Vec3::NEG_X, Vec3::Z, Vec3::Y, 1),
        (Vec3::X, Vec3::NEG_Z, Vec3::Y, 1), (Vec3::Y, Vec3::NEG_X, Vec3::Z, 0), (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z, 2),
    ] {
        let (m, r, u) = (o + n * h, r * h, u * h);
        let uv = Vec2::new(r.length(), u.length()) * 2.0 / 9.0;
        out.push(Quad { p: [m - r + u, m - r - u, m + r - u, m + r + u], n, uv: [Vec2::ZERO, Vec2::Y * uv, uv, Vec2::X * uv], layer: tex::id(b.tex[t]), tint: [c.0, c.1, c.2], flags: if b.kind == block::Kind::Leaves { Q_CUT } else { 0 } });
    }
}
/// What is to become of a sapling (`data` of its stack): a tree that grows like the one it is from, with the leaves of the other.
pub fn sapling_icon(kin: u32, size: i32) -> Canvas {
    use super::flora::Tree;
    let kin = Kin::unpack(kin);
    let (tree, leaf) = (KINDS[kin.form as usize].0, KINDS[kin.leaf as usize].1);
    let mut q = vec![];
    let mut put = |id: u16, o: [f32; 3], s: [f32; 3]| lump(&mut q, id, o, s);
    match tree {
        Tree::Birch => {
            put(BIRCH_LOG, [0.0; 3], [1.9, 7.0, 1.9]);
            put(leaf, [0.0, 6.0, 0.0], [6.0, 7.0, 6.0]);
            put(leaf, [0.0, 13.0, 0.0], [3.4, 2.6, 3.4]);
        }
        Tree::Spruce => {
            put(SPRUCE_LOG, [0.0; 3], [2.0, 3.4, 2.0]);
            for (y, w) in [(2.6, 10.4), (5.4, 7.6), (8.2, 4.8), (11.0, 2.2)] {
                put(leaf, [0.0, y, 0.0], [w, 2.8, w]);
            }
        }
        Tree::Cherry => {
            put(CHERRY_LOG, [0.0; 3], [2.0, 5.6, 2.0]);
            put(leaf, [0.0, 5.0, 0.0], [12.6, 3.4, 12.6]);
            put(leaf, [-1.0, 8.4, 1.0], [8.0, 2.8, 8.0]);
        }
        Tree::Maple => {
            put(OAK_LOG, [0.0; 3], [2.0, 4.6, 2.0]);
            put(leaf, [0.0, 4.0, 0.0], [8.4, 8.4, 8.4]);
            put(leaf, [0.0, 12.4, 0.0], [5.0, 2.4, 5.0]);
        }
        Tree::Palm => {
            for (i, x) in [-2.0, -1.2, 0.0].into_iter().enumerate() {
                put(PALM_LOG, [x, i as f32 * 3.8, 0.0], [1.9, 3.8, 1.9]);
            }
            put(leaf, [0.0, 11.2, 0.0], [12.0, 1.5, 3.0]);
            put(leaf, [0.0, 11.2, 0.0], [3.0, 1.5, 12.0]);
            for (x, z) in [(6.8, 0.0), (-6.8, 0.0), (0.0, 6.8), (0.0, -6.8)] {
                put(leaf, [x, 8.8, z], [if x == 0.0 { 3.0 } else { 1.6 }, 3.2, if z == 0.0 { 3.0 } else { 1.6 }]);
            }
        }
        // (an oak, and a great one)
        _ => {
            let k = if tree == Tree::GreatOak { 1.4 } else { 1.0 };
            put(OAK_LOG, [0.0; 3], [2.2 * k * k, 6.0, 2.2 * k * k]);
            put(leaf, [0.0, 5.0, 0.0], [9.4 * k, 5.4, 9.4 * k]);
            put(leaf, [0.6, 10.4, -0.6], [6.0 * k, 3.0 * k, 6.0 * k]);
        }
    }
    portrait(&q, size, 2.55, 0.36)
}

/// Whatever it is, as it is: the garment in its own colours, the chair out of the workshop it comes from, the board as it has been cut.
pub fn likeness(s: &item::Stack, size: i32) -> Canvas {
    // (what somebody has been made into looks like them)
    if let Some(d) = crate::life::wrought::drawn(s, None).filter(|_| s.piece.is_none()) {
        return super::parts::drawn(&crate::droid::wrought::for_a_picture(d.kind, crate::droid::wrought::shape(&d)), size, size);
    }
    match (&s.wear, item::prop_of(s.id), s.make) {
        (Some(g), ..) => wear_icon(g, size),
        _ if s.id == block::SAPLING && s.data != 0 => sapling_icon(s.data, size),
        (_, Some(k), Some([c, t, n])) => goods_icon(k, c as u8, t as u8, n, size),
        _ if s.id < PROP0 && s.cut != 0 => cut_icon(s.id, s.cut, size),
        _ => icon(s.id, 1, size),
    }
}

/// Things worn on the face are painted there; in the hand they need a shape.
fn eyewear(g: &Garment, m: &mut M) {
    use crate::body::wardrobe::Form;
    let (a, b) = (g.a, g.b);
    let rim = |m: &mut M, x: f32, w: f32, h: f32, lens: &str, c: Rgb| {
        m.t(x, 0.0, 0.0, w, h, 0.9, "plaster_white", a);
        m.t(x, 0.8, -0.3, w - 1.6, h - 1.6, 0.9, lens, c);
    };
    let arms = |m: &mut M, x: f32, y: f32| {
        for q in [-1.0, 1.0] {
            m.t(q * x, y, 4.0, 0.7, 0.9, 8.0, "plaster_white", a);
        }
    };
    let clear = Rgb::hex(0xCFE4EE);
    match g.def().form {
        Form::Glasses | Form::Round | Form::Shades => {
            let (w, h) = if g.def().form == Form::Round { (5.0, 5.0) } else { (6.0, 4.4) };
            let c = if g.def().form == Form::Shades { Rgb::hex(0x1A1C24) } else { clear };
            rim(m, -3.6, w, h, "plaster_white", c);
            rim(m, 3.6, w, h, "plaster_white", c);
            m.t(0.0, 2.6, 0.0, 2.0, 0.8, 0.7, "plaster_white", a);
            arms(m, 6.4, 3.0);
        }
        Form::Goggles => {
            for q in [-1.0, 1.0] {
                m.drum(q * 3.4, 0.0, 0.0, 3.0, 2.6, "glass_dark", "brass", W);
            }
            m.t(0.0, 0.6, 1.2, 14.0, 1.6, 1.4, "leather", a);
        }
        Form::Monocle => {
            m.drum(0.0, 0.0, 0.0, 3.2, 0.9, "plaster_white", "brass", clear);
            m.r(3.0, -2.4, 0.0, 0.4, 7.0, 0.4, [0.0, 0.0, 24.0], "brass", W);
        }
        Form::Patch => {
            m.t(0.0, 0.0, 0.0, 5.0, 4.6, 0.9, "leather", a);
            m.r(0.0, 4.0, 0.6, 13.0, 0.8, 0.5, [0.0, 0.0, 14.0], "leather", a);
        }
        Form::Visor => {
            m.t(0.0, 0.0, 0.0, 13.0, 4.0, 2.0, "plastic", a);
            m.glow(0.0, 1.0, -1.0, 11.6, 2.0, 0.5, "screen", b);
        }
        Form::Mask | Form::Bandana => {
            m.t(0.0, 0.0, 0.0, 9.0, 6.0, 1.4, "cloth", a);
            m.t(0.0, 1.4, -0.8, 7.0, 0.5, 0.4, "cloth", b);
            for q in [-1.0, 1.0] {
                m.t(q * 5.2, 2.2, 1.2, 1.8, 0.7, 2.4, "cloth", a);
            }
        }
        Form::Respirator => {
            m.t(0.0, 0.0, 0.0, 6.4, 6.4, 3.6, "plastic", a);
            for q in [-1.0, 1.0] {
                m.r(q * 4.2, 1.8, -1.2, 3.6, 3.6, 3.0, [0.0, q * 24.0, 0.0], "vent", b);
            }
        }
        _ => {
            m.drum(0.0, 0.0, 0.0, 3.2, 1.6, "plaster_white", "brass", a);
            m.r(3.6, 2.0, 0.0, 0.8, 6.0, 0.8, [0.0, 0.0, -34.0], "oak_planks", W);
        }
    }
}

/// Belts, scarves, packs: worn over other things, drawn on their own here.
fn trinket(g: &Garment, m: &mut M) {
    let (a, b) = (g.a, g.b);
    match g.def().id {
        "leatherbelt" | "toolbelt" => {
            for (z, w) in [(-4.0, 15.0), (4.0, 15.0)] {
                m.t(0.0, 0.0, z, w, 2.4, 0.9, "leather", a);
            }
            for q in [-1.0, 1.0] {
                m.t(q * 7.4, 0.0, 0.0, 0.9, 2.4, 8.0, "leather", a);
            }
            m.b(0.0, -0.3, -4.6, 3.2, 3.0, 0.5, "brass");
            if g.def().id == "toolbelt" {
                m.t(4.6, -3.4, -4.9, 3.4, 4.4, 1.8, "leather", b);
                m.t(-4.6, -3.4, -4.9, 3.4, 4.4, 1.8, "leather", b);
                m.b(4.6, 0.4, -4.9, 0.9, 4.0, 0.9, "steel");
                m.b(-4.6, 0.4, -4.9, 1.2, 3.0, 1.2, "oak_planks");
            }
        }
        "scarf" => {
            m.drum(0.0, 8.0, 0.0, 5.0, 3.4, "cloth_rib", "cloth_rib", a);
            for (x, h, c) in [(-2.4, 10.0, a), (2.0, 7.6, b)] {
                m.r(x, 8.6 - h * 0.5, -4.4, 3.4, h, 1.0, [4.0, 0.0, x * 2.0], "cloth_rib", c);
                m.t(x * 1.06, 7.8 - h, -4.6, 3.6, 1.2, 0.8, "cloth_rib", b);
            }
        }
        "necktie" => {
            m.t(0.0, 12.0, 0.0, 3.0, 2.4, 1.2, "cloth_twill", a);
            m.t(0.0, 4.0, 0.0, 2.4, 8.2, 0.8, "cloth_twill", a);
            m.t(0.0, 0.6, 0.0, 3.6, 4.0, 0.8, "cloth_twill", a);
            m.r(0.0, 0.9, 0.0, 2.6, 2.6, 0.7, [0.0, 0.0, 45.0], "cloth_twill", b);
        }
        "pendant" => {
            for q in [-1.0, 1.0] {
                m.r(q * 3.0, 8.0, 0.0, 0.5, 11.0, 0.5, [0.0, 0.0, -q * 32.0], "gold", W);
            }
            m.r(0.0, 1.8, 0.0, 3.2, 3.2, 1.2, [0.0, 0.0, 45.0], "gold", W);
            m.r(0.0, 1.8, -0.6, 1.8, 1.8, 0.8, [0.0, 0.0, 45.0], "crystal", b);
        }
        "quiver" => {
            m.r(0.0, 6.0, 0.0, 4.4, 13.0, 4.0, [0.0, 0.0, 14.0], "leather", a);
            for (x, z) in [(-0.8, -0.8), (0.9, 0.2), (-0.2, 1.0)] {
                m.r(x - 2.6, 14.6, z, 0.6, 6.0, 0.6, [0.0, 0.0, 14.0], "birch_planks", W);
                m.r(x - 3.2, 17.0, z, 1.8, 2.4, 0.3, [0.0, 0.0, 14.0], "plaster_white", b);
            }
        }
        _ => {
            m.t(0.0, 0.0, 0.0, 9.6, 12.0, 5.4, "cloth_twill", a);
            m.t(0.0, 9.6, -0.4, 10.0, 3.2, 6.0, "cloth_twill", b);
            m.t(0.0, 1.0, -3.2, 6.4, 5.0, 1.4, "cloth_twill", b);
            m.t(0.0, 13.0, 0.0, 11.0, 2.8, 2.8, "cloth_rib", a);
            for q in [-1.0, 1.0] {
                m.b(q * 3.0, 6.4, -3.8, 0.9, 3.8, 0.4, "leather");
            }
        }
    }
}

/// A garment as it would look on an invisible wearer.
pub fn wear_icon(g: &Garment, size: i32) -> Canvas {
    use crate::body::wardrobe::Slot;
    if matches!(g.slot(), Slot::Face | Slot::Waist | Slot::Neck | Slot::Back) {
        let mut m = M::fresh(1, 2, 3);
        if g.slot() == Slot::Face { eyewear(g, &mut m) } else { trinket(g, &mut m) }
        return portrait(&m.q, size, std::f32::consts::PI - 0.4, 0.2);
    }
    use crate::body::build::{build, PersonLook};
    use crate::body::skeleton::{Frames, Pose, B};
    use crate::body::wardrobe::Sex;
    use crate::genome::{Genome, Pheno, Population, HUMAN};
    let male = g.def().sex == Sex::M;
    let ph = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut crate::rng::Rng::new(12)));
    let mut look = PersonLook::reference(ph);
    look.outfit = Outfit::default();
    let bare = build(&look);
    look.outfit.put(g.clone());
    let dressed = build(&look);
    let mut pose = Pose::default();
    pose.rot[B::UArmL.i()] = glam::Quat::from_rotation_z(-0.35);
    pose.rot[B::UArmR.i()] = glam::Quat::from_rotation_z(0.35);
    let fr = Frames::solve(&dressed.rest, &pose);
    let s = &dressed.body;
    // keep only what the garment changed
    let m = Mat3::from_rotation_x(0.12) * Mat3::from_rotation_y(std::f32::consts::PI - 0.45);
    let pos: Vec<Vec3> = (0..s.pos.len())
        .map(|i| {
            // the mesh is in metres, the skeleton in texels
            let p = Vec3::from(s.pos[i]) * 32.0;
            let mut q = Vec3::ZERO;
            for k in 0..4 {
                if s.wgt[i][k] > 0.0 {
                    q += fr.skin(&dressed.rest, s.bone[i][k] as usize).transform_point3(p) * s.wgt[i][k];
                }
            }
            m * q
        })
        .collect();
    let (w, h) = (dressed.atlas.w as f32, dressed.atlas.h as f32);
    let px = |c: &Canvas, uv: Vec2| c.get(((uv.x * w) as i32).clamp(0, c.w - 1), ((uv.y * h) as i32).clamp(0, c.h - 1));
    let mut keep = vec![];
    for t in s.idx.chunks_exact(3) {
        let uv = [0, 1, 2].map(|k| Vec2::from(s.uv[t[k] as usize]));
        if g.slot() == Slot::Hands && s.pos[t[0] as usize][0] < 0.0 {
            continue; // one of a pair is enough
        }
        let mut hit = 0;
        for f in [(0.34, 0.33), (0.6, 0.2), (0.2, 0.6), (0.2, 0.2)] {
            let u = uv[0] * f.0 + uv[1] * f.1 + uv[2] * (1.0 - f.0 - f.1);
            let (a, b) = (px(&dressed.atlas, u), px(&bare.atlas, u));
            hit += (a[3] > 90 && a != b) as i32;
        }
        if hit > 0 {
            keep.push((t, uv));
        }
    }
    let mut e = Easel { c: Canvas::new(size, size), z: vec![f32::MAX; (size * size) as usize] };
    if keep.is_empty() {
        return e.c;
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (t, _) in &keep {
        for k in t.iter() {
            lo = lo.min(pos[*k as usize]);
            hi = hi.max(pos[*k as usize]);
        }
    }
    let k = (size as f32 - 3.0) / (hi.x - lo.x).max(hi.y - lo.y).max(1.0);
    let mid = (lo + hi) * 0.5;
    let sun = Vec3::new(-0.35, 0.8, 0.6).normalize();
    for (t, uv) in keep {
        let v = [0, 1, 2].map(|i| pos[t[i] as usize]);
        let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        let n = if n.z < 0.0 { -n } else { n };
        let light = 0.66 + 0.42 * n.dot(sun).max(0.0);
        let p = v.map(|v| { let v = (v - mid) * k; Vec3::new(size as f32 * 0.5 + v.x, size as f32 * 0.5 - v.y, -v.z) });
        tri(&mut e, p, uv, |u| {
            let c = px(&dressed.atlas, u);
            if c[3] < 90 || c == px(&bare.atlas, u) {
                return None;
            }
            Some([0, 1, 2, 3].map(|i| if i == 3 { 255 } else { (c[i] as f32 * light).min(255.0) as u8 }))
        });
    }
    outline(&mut e.c);
    e.c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn everything_has_a_shape_and_a_picture() {
        let t = std::time::Instant::now();
        let mut n = 0;
        for i in item::all().filter(|i| *i < WEAR0) {
            let q = model(i, 1, 2);
            assert!(!q.is_empty() && q.iter().flat_map(|q| q.p).all(|p| p.is_finite() && p.length() < 260.0), "{}", item::def(i).name);
            let c = icon(i, 1, 32);
            let full = c.px.iter().filter(|p| p[3] > 0).count();
            assert!(full > 18, "{} is nearly blank: {full}", item::def(i).name);
            n += 1;
        }
        eprintln!("{n} pictures in {} ms", t.elapsed().as_millis());
    }
}
