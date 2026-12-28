//! Where a weapon and the hands on it end up, in numbers: `cargo run --profile quick -p bloom_core --example hold -- rifle aim`.
use bloom_core::anim::wield::{Do, Grasp};
use bloom_core::anim::*;
use bloom_core::body::shape::{Condition, Shape};
use bloom_core::body::skeleton::B;
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::life::item::{Class, Piece};
use bloom_core::rng::Rng;
use glam::Vec3;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let class = a.first().cloned().unwrap_or("rifle".into());
    let what = a.get(1).cloned().unwrap_or("aim".into());
    let c = Class::ALL.iter().copied().find(|c| format!("{c:?}").eq_ignore_ascii_case(&class)).expect("a kind of weapon");
    for male in [false, true] {
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(3)));
        let s = Shape::new(&p, &Condition::natural(&p, 28.0));
        let mut m = Animator::new(s, Style::default(), false, 1);
        let mut g = Grasp::of(Piece::plain(c));
        g.at = Some(Vec3::new(0.0, 1.3, -9.0));
        g.what = match what.as_str() { "carry" => Do::Carry, "ready" => Do::Ready, "fire" => Do::Fire, "load" => Do::Load, "charge" => Do::Charge, "warn" => Do::Warn, w if w.starts_with("swing") => Do::Swing(w[5..].parse().unwrap_or(0)), _ => Do::Aim };
        g.of = if matches!(g.what, Do::Swing(_)) { 0.8 } else { 0.0 };
        g.need = 5;
        let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for k in 0..50 {
            g.t = k as f32 / 60.0 * if g.of > 0.0 { 0.42 } else { 1.0 };
            m.update(1.0 / 60.0, &Drive {
                pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: g.at, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0,
                wind: Vec3::ZERO, hold: [0; 2], arm: Some(&g), view: None, reel: None, woe: Default::default(), make: None, ground: &flat,
            });
        }
        let w = m.weapon().expect("in hand");
        let f = g.piece.frame();
        let at = |p: Vec3| w.at.transform_point3(p);
        println!("{} {}: h {:.1}", if male { "man" } else { "woman" }, f.weapon.name, m.shape.h);
        println!("  bore {:.2}  up {:.2}", w.at.transform_vector3(Vec3::NEG_Z).normalize(), w.at.transform_vector3(Vec3::Y).normalize());
        println!("  grip {:.1}  fist R {:.1}  off by {:.2}", at(Vec3::ZERO), Vec3::from(m.grip(true).translation), (at(Vec3::ZERO) - Vec3::from(m.grip(true).translation)).length());
        if let Some((fore, palm)) = f.at.fore {
            println!("  fore {:.1} ({palm:?})  fist L {:.1}  off by {:.2}", at(fore), Vec3::from(m.grip(false).translation), (at(fore) - Vec3::from(m.grip(false).translation)).length());
        }
        println!("  butt {:?}  muzzle {:.1}  shoulder R {:.1}  L {:.1}  eye {:.1}", f.at.butt.map(at), at(f.at.muzzle), m.frames.pos(B::UArmR), m.frames.pos(B::UArmL), m.eye_pos());
        println!("  weapon points: {:?}", f.at);
    }
}
