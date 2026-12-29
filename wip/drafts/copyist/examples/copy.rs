//! For looking at the pieces of a head, and at what a face can do: `copy pieces out.png`, `copy faces out.png`.
use bloom_mill::body::{Feeling, Part};
use bloom_mill::doll::{kind_of, Doll, Face, Kit, PIECES};
use bloom_mill::draw::*;
use bloom_mill::rig::{Frame, Rig};
use glam::{Affine3A, Quat, Vec3};

fn load(n: &str) -> Doll { Doll::load(&format!("/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{n}.doll")).expect("no such doll") }
fn show(rigs: Vec<(Rig, Frame)>, yaw: f32, w: i32, h: i32, far: f32, to: Vec3) -> Picture {
    let room = Room { floor: false, haze: ([0.05, 0.05, 0.06], 0.0), ..Room::plain() };
    let v: Vec<(&Rig, &Frame, Affine3A, &[f32], &[f32])> = rigs.iter().map(|(r, f)| (r, f, Affine3A::IDENTITY, &[][..], &[][..])).collect();
    picture(w * 2, h * 2, &Eye { fov: 34.0, ..Eye::round(to, yaw, 8.0, far) }, &room, &Scene { rigs: v, loose: vec![], motes: vec![] }).half()
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dolls = ["nan", "fem", "basic", "labor", "misc"];
    match a[0].as_str() {
        "pieces" => {
            let mut out = Picture::new(300 * 7, 300 * dolls.len() as i32, [0, 0, 0, 255]);
            for (r, n) in dolls.into_iter().enumerate() {
                let d = load(n);
                let k = Kit::of(&d, kind_of(n));
                println!("{n}: {:?} .. {:?}", k.lo, k.hi);
                let mid = (k.lo + k.hi) * 0.5;
                let none = Affine3A::from_scale(Vec3::splat(1e-4));
                let set = |f: &dyn Fn(usize) -> bool| (0..PIECES).map(|i| if f(i) { Affine3A::IDENTITY } else { none }).collect::<Vec<_>>();
                let apart: Vec<Affine3A> = (0..PIECES).map(|i| { let o = match i { 0 => Vec3::ZERO, 1 => Vec3::new(-0.05, 0.0, -0.20), 2 => Vec3::new(0.05, 0.0, -0.20), 3 => Vec3::Z * 0.25, 4 => Vec3::Y * 0.22, 5 => Vec3::X * -0.24, 6 => Vec3::X * 0.24, 7 => Vec3::Y * -0.17, 8 => Vec3::Z * -0.42, i => { let q = bloom_mill::station::copyist::root(i - 9, k.hi - k.lo); Vec3::new(q.x, 0.0, q.z).normalize_or(Vec3::Z) * 0.42 + Vec3::Y * 0.10 } }; Affine3A::from_translation(o) }).collect();
                let f = Face::default();
                for (c, (t, yaw, far, face)) in [(set(&|i| i == 0), 24.0, 1.0, f), (set(&|i| i < 3), 24.0, 1.0, f), (set(&|i| i < 8 && i != 5), 30.0, 1.0, f), (set(&|i| i < 8), 24.0, 1.0, f), (set(&|i| i != 8), 24.0, 1.0, f), (apart, 34.0, 2.2, f), (set(&|_| true), 24.0, 1.0, f)].into_iter().enumerate() {
                    out.stamp(&show(k.shown(&d, &t, &face), yaw, 300, 300, far, mid), c as i32 * 300, r as i32 * 300);
                }
            }
            std::fs::write(&a[1], out.png()).unwrap();
        }
        _ => {
            let o = Face::default();
            let list: Vec<Face> = vec![o, Face { gaze: [1.0, 0.0], ..o }, Face { gaze: [-1.0, 0.0], ..o }, Face { gaze: [0.0, -1.0], ..o }, Face { lid: [0.5; 2], ..o }, Face { lid: [0.0; 2], ..o }, Face { lid: [0.0, 1.0], ..o }, Face { power: 2.0, ..o }, Face { power: 0.0, lid: [0.35; 2], ..o }, Face { open: 0.6, ..o }, Face { smile: Some(1.0), ..o }, Face { smile: Some(-1.0), ..o },
                Face { show: Some((Feeling::Joy, 1.0)), ..o }, Face { show: Some((Feeling::Fear, 1.0)), ..o }, Face { show: Some((Feeling::Grief, 1.0)), ..o }, Face { show: Some((Feeling::Anger, 1.0)), ..o }, Face { show: Some((Feeling::Pain, 1.0)), ..o }, Face { show: Some((Feeling::Surprise, 1.0)), ..o }, Face { show: Some((Feeling::Nothing, 1.0)), ..o }, Face { through: 1.0, ..o },
                Face { coats: [0.0; 5], ..o }, Face { coats: [0.5, 0.0, 0.0, 0.0, 0.0], ..o }, Face { coats: [1.0, 1.0, 0.5, 0.0, 0.0], ..o }, Face { coats: [1.0, 1.0, 1.0, 1.0, 0.0], ..o }];
            let mut out = Picture::new(170 * 12, 170 * 2 * 2, [0, 0, 0, 255]);
            for (r, n) in ["nan", "fem"].into_iter().enumerate() {
                let d = load(n);
                for (i, f) in list.iter().enumerate() {
                    let mut g = d.rig(&d.figure.piece(Part::Head), None);
                    d.wears(&mut g, kind_of(n), f);
                    let _ = Quat::IDENTITY;
                    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
                    out.stamp(&show(vec![(g, one)], 0.0, 170, 170, 0.95, Vec3::Y * 0.24), i as i32 % 12 * 170, (r * 2 + i / 12) as i32 * 170);
                }
            }
            std::fs::write(&a[1], out.png()).unwrap();
        }
    }
}
