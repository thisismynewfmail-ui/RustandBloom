//! A thing as the picture tool of the machines reads somebody (`bloom_mill/src/doll.rs`), for every step it is made in: `dolls <dir> <kind/class/model> ...`
//! Nought is where the root joint of its first part is, and that goes from there along -y, as a limb that lies there does.
use bloom_core::droid::wrought::*;
use bloom_core::droid::{Class, Limb, Seat};
use glam::Vec3;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    std::fs::create_dir_all(&a[0]).unwrap();
    let u = |o: &mut Vec<u8>, v: u32| o.extend(v.to_le_bytes());
    for c in &a[1..] {
        let q: Vec<&str> = c.split('/').collect();
        let (kind, class, m) = (q[0].to_string(), Class::ALL[q[1].parse::<usize>().unwrap()], q[2].parse::<u8>().unwrap());
        let kind: &'static str = Box::leak(kind.into_boxed_str());
        let limb = |s: Seat, k: u32| Limb { grade: 4, ..Limb::new(class, m, s, 5 * 131 + k) };
        for step in [0u8, 1, 2, 3, 4, 5, 6, WHOLE] {
            let d = Drawn { kind, parts: vec![limb(Seat::ArmL, 1), limb(Seat::ArmR, 2)], head: Some(limb(Seat::Head, 3)), step, set: if kind == "burden" { 0 } else { 2 }, no: 7, ..Drawn::default() };
            let q = shaped(&d);
            let l = &q.loose;
            let back = l.root.inverse();
            let mut o = b"DOLL1".to_vec();
            u(&mut o, 40);
            for _ in 0..120 { o.extend(0f32.to_le_bytes()) }
            o.extend(0.26f32.to_le_bytes());
            u(&mut o, l.body.pos.len() as u32);
            for i in 0..l.body.pos.len() {
                let (p, n) = (back.transform_point3(l.body.pos[i].into()), back.transform_vector3(l.body.nrm[i].into()));
                for v in p.to_array().into_iter().chain(n.to_array()).chain(l.body.uv[i]).chain([1.0, 0.0, 0.0, 0.0]) { o.extend(v.to_le_bytes()) }
                o.extend(l.body.col.get(i).copied().unwrap_or([255; 4]));
                o.extend([0u8; 4]);
            }
            u(&mut o, l.body.idx.len() as u32);
            for i in &l.body.idx { u(&mut o, *i) }
            u(&mut o, l.atlas.w as u32);
            u(&mut o, l.atlas.h as u32);
            for y in 0..l.atlas.h { for x in 0..l.atlas.w { o.extend(l.atlas.get(x, y)) } }
            // (nobody has a face here)
            u(&mut o, 0); u(&mut o, 0); u(&mut o, 1); u(&mut o, 1); o.extend([0u8; 4]);
            let name = if step == WHOLE { format!("{kind}.doll") } else { format!("{kind}_{step}.doll") };
            std::fs::write(format!("{}/{name}", a[0]), &o).unwrap();
            let (lo, hi) = l.body.pos.iter().map(|p| back.transform_point3((*p).into())).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            println!("{name}: {} triangles, from {:.2} {:.2} {:.2} to {:.2} {:.2} {:.2}", l.body.idx.len() / 3, lo.x, lo.y, lo.z, hi.x, hi.y, hi.z);
        }
    }
}
