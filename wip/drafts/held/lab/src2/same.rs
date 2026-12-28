// Whoever was born, before and after: every stance, every act, blows and hurts; a number for each, over every bone and the whole face.
#![allow(dead_code, unused_imports, unused)]
pub use bloom_core::{body, civ, color, crew, droid, genome, mood, noise, rng, world};
pub mod life {
    pub use bloom_core::life::*;
    pub mod passion {
        pub struct Show { pub act: crate::anim::Act, pub stance: crate::anim::Stance, pub feel: &'static str, pub secs: (f32, f32) }
        pub const SHOWS: &[Show] = &[];
    }
}
#[cfg(was)]
#[path = "../anim_was/mod.rs"]
pub mod anim;
#[cfg(not(was))]
#[path = "../src/anim/mod.rs"]
pub mod anim;
use anim::{*, expr::Signs, reel::*};
use bloom_core::{body::shape::{Condition, Shape}, body::skeleton::*, genome::*, life::item::How, life::med::Part, mood::Mood, rng::Rng};
use glam::Vec3;
fn main() {
    let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
    let mut r = Rng::new(3);
    let stances = [Stance::Stand, Stance::Crouch, Stance::Crawl, Stance::Climb, Stance::Swim, Stance::Sit, Stance::Floor, Stance::Kneel, Stance::Lie, Stance::Side, Stance::Fall, Stance::Hang, Stance::Down];
    for n in 0..5u64 {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), n % 2 == 1, &mut r));
        let shape = Shape::new(&p, &Condition::natural(&p, 25.0 + 8.0 * n as f32));
        let mut run = |what: String, f: &dyn Fn(&mut Drive, f32), secs: f32| {
            let mut a = Animator::new(shape.clone(), Style::of(n % 2 == 1, 0.5, 0.4, 0.6), true, n);
            let mut h = 0xcbf29ce484222325u64;
            for i in 0..(secs * 60.0) as i32 {
                let t = i as f32 / 60.0;
                let mut d = Drive { pos: Vec3::ZERO, yaw: 0.3, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: Some(Vec3::new(1.0, 1.6, -3.0)), mood: Mood::default(), signs: Signs { light: 0.5, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::new(0.4, 0.0, 0.1), hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &flat };
                f(&mut d, t);
                a.update(1.0 / 60.0, &d);
                for m in &a.frames.0 { for v in m.to_cols_array() { h = (h ^ v.to_bits() as u64).wrapping_mul(0x100000001b3); } }
                for v in a.face.lid.iter().chain(&a.face.brow).chain([&a.face.smile, &a.face.open]) { h = (h ^ v.to_bits() as u64).wrapping_mul(0x100000001b3); }
            }
            println!("{n} {what} {h:016x}");
        };
        for s in stances { for v in [0.0f32, 1.4, 3.8] { run(format!("{s:?} at {v}"), &|d, t| { d.stance = if t < 0.4 || t > 1.6 { Stance::Stand } else { s }; d.vel = glam::Quat::from_rotation_y(0.3) * Vec3::NEG_Z * v; }, 2.2); } }
        for (i, act) in Act::ALL.iter().enumerate() { if i % 5 == n as usize { run(format!("{act:?}"), &|d, t| { d.act = *act; d.tgt = Some(Vec3::new(0.2, 1.2, -0.5)); d.mood.fear = 0.3; }, 1.6); } }
        for (i, how) in How::ALL.iter().enumerate() { let part = Part::ALL[(i * 7 + n as usize) % Part::ALL.len()]; run(format!("{how:?} in the {part:?}"), &|d, t| if t > 0.3 { d.reel = Some(Reel { part, how: *how, force: 0.8, t: t - 0.3, dir: Vec3::new(0.3, 0.0, 1.0).normalize(), n: 1, at: [0.0, 0.5] }); d.shock = 0.4; }, 1.6); }
    }
}
