//! The tools of arms side by side, shut, half open, open: seen from the side and from the front.
use bloom_mill::arm::{Make as Look, Size, Tool};
use bloom_mill::draw::*;
use bloom_mill::kit::Bench;
use bloom_mill::rig::{Reach, Rig, Spot, Way};
use glam::{Affine3A, Vec3};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let tools: Vec<(&str, Tool)> = vec![("claw5", Tool::Claw(5, 0.4)), ("hand", Tool::Hand(0.36)), ("tongs", Tool::Tongs(0.4)), ("eye", Tool::Eye(0.24))];
    let (w, h) = (300, 300);
    let mut out = Picture::new(w * 6, h * tools.len() as i32, [0, 0, 0, 255]);
    for (r, (name, t)) in tools.iter().enumerate() {
        let mut k = Bench::new(5);
        k.bare = true;
        k.arm("a", [0.0, 2.0, 0.6], [180.0, 0.0, 0.0], Size { upper: 0.7, fore: 0.7, heft: 0.2 }, Look::Bone, *t);
        k.tube([-0.4, 0.5, 0.0], [0.4, 0.5, 0.0], 0.055, 8, bloom_mill::stuff::SHELL);
        let rig = Rig::of(k);
        for (c, (open, yaw)) in [(0.0, 80.0), (0.5, 80.0), (1.0, 80.0), (0.0, 10.0), (0.5, 10.0), (1.0, 10.0)].into_iter().enumerate() {
            let mut p = rig.still();
            let s = Spot::at([0.0, 0.5, 0.0]);
            p.reach[0] = Some(Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (Way::DOWN, Way::DOWN, 1.0), roll: 0.0, open, shake: Vec3::ZERO });
            let f = rig.solve(&p, &[]);
            let eye = Eye { fov: 40.0, ..Eye::round(Vec3::new(0.0, 0.62, 0.0), yaw, 6.0, 1.6) };
            let mut q = picture(w * 2, h * 2, &eye, &Room::plain(), &Scene { rigs: vec![(&rig, &f, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes: vec![] }).half();
            q.note(4, 4, &format!("{name} {open}"), 2);
            out.stamp(&q, c as i32 * w, r as i32 * h);
        }
    }
    std::fs::write(&a[0], out.png()).unwrap();
}
