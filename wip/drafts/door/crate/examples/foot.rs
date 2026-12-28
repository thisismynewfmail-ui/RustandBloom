//! The shape of every machine that runs on a head, as it stands with nobody in it: triangles for whoever wants to compare them with something else.
use bloom_mill::station::{self, Now, Sort, Spec};
use std::io::Write;
fn main() {
    let out = std::env::args().nth(1).expect("a folder");
    for m in station::ALL.iter().filter(|m| m.sort == Sort::Head) {
        for house in 0..2u8 {
            for variant in 0..2u8 {
                let spec = Spec { variant, house, ..Default::default() };
                let rig = m.rig(&spec);
                let mut pose = rig.still();
                (m.habit)(&rig, &spec, &mut pose, &Now::default());
                let f = rig.solve(&pose, &[]);
                let mut b: Vec<u8> = vec![];
                for t in rig.idx.chunks(3).chain(rig.open.chunks(3)) {
                    for i in t {
                        let v = &rig.verts[*i as usize];
                        let p = f.bones[v.bone as usize].transform_point3(v.p);
                        for c in [p.x, p.y, p.z] { b.extend(c.to_le_bytes()); }
                    }
                    // (what moves of itself, and what never does: bone nought is the ground)
                    let v = &rig.verts[t[0] as usize];
                    let (x, y) = ((v.uv.x * rig.w as f32) as i32, (v.uv.y * rig.h as f32) as i32);
                    let c = rig.px[(y.clamp(0, rig.h - 1) * rig.w + x.clamp(0, rig.w - 1)) as usize];
                    for q in [c[0] as f32, c[1] as f32, c[2] as f32, v.bone as f32] { b.extend(q.to_le_bytes()); }
                }
                std::fs::File::create(format!("{out}/{}_{house}{variant}.bin", m.id)).unwrap().write_all(&b).unwrap();
                println!("{} {house} {variant}: {} triangles, {} bones", m.id, b.len() / 52, rig.bones.len());
            }
        }
    }
}
