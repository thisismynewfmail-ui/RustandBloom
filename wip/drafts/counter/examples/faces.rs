//! (mine, not for the tree) heads from in front and from the side, with a ruler beside them
use bloom_mill::doll::Doll;
use bloom_mill::draw::*;
use bloom_mill::kit::Bench;
use bloom_mill::rig::{Frame, Rig};
use bloom_mill::stuff as S;
use glam::{Affine3A, Vec3};
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let names = ["nan", "nan_grey", "nan_worn", "basic", "basic_worn", "fem", "fem_worn", "labor", "misc"];
    let (w, h) = (420, 420);
    let mut all = Picture::new(w * names.len() as i32, h * 2, [0, 0, 0, 255]);
    // a ruler: every 5 cm across and up, on the plane of the face
    let ruler = |z: f32, side: bool| {
        let mut k = Bench::new(1);
        for i in -6..=6 { let x = i as f32 * 0.05; let m = if i == 0 { S::LAMP_RED } else if i % 2 == 0 { S::LAMP_GREEN } else { S::LAMP_COLD }; if side { k.cube([z, 0.3, x], [0.001, 0.8, 0.0012], m); } else { k.cube([x, 0.3, z], [0.0012, 0.8, 0.001], m); } }
        for i in -2..=13 { let y = i as f32 * 0.05; let m = if i == 0 { S::LAMP_RED } else if i % 2 == 0 { S::LAMP_GREEN } else { S::LAMP_COLD }; if side { k.cube([z, y, 0.0], [0.001, 0.0012, 0.7], m); } else { k.cube([0.0, y, z], [0.7, 0.0012, 0.001], m); } }
        Rig::of(k)
    };
    for (i, n) in names.iter().enumerate() {
        let d = Doll::load(&format!("/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{n}.doll")).unwrap();
        let b = d.figure.piece(bloom_mill::body::Part::Head);
        let r = d.rig(&b, None);
        let (lo, hi) = r.idx.iter().map(|i| r.verts[*i as usize].p).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(p), b.1.max(p)));
        println!("{n}: head box {lo:.3} .. {hi:.3}; Head {:.3} Face {:.3} tall {:.2}", b.pos(bloom_mill::body::J::Head), b.pos(bloom_mill::body::J::Face), d.figure.build.tall);
        let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
        for (j, side) in [false, true].into_iter().enumerate() {
            let q = ruler(if side { 0.32 } else { lo.z - 0.01 }, side);
            let f = q.solve(&q.still(), &[]);
            let eye = Eye { fov: 5.0, ..Eye::round(Vec3::new(0.0, 0.28, 0.0), if side { 90.0 } else { 0.0 }, 0.0, 9.0) };
            let room = Room { floor: false, ..Room::plain() };
            let p = picture(w * 2, h * 2, &eye, &room, &Scene { rigs: vec![(&r, &one, Affine3A::IDENTITY, &[], &[]), (&q, &f, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes: vec![] }).half();
            all.stamp(&p, i as i32 * w, j as i32 * h);
        }
    }
    std::fs::write(out, all.png()).unwrap();
}
