//! Real androids for the millwright's picture tool: `cargo run --profile quick -p bloom_core --example doll -- folder`. Each file is one of them
//! standing, with everything on, the painting of their body and of their face, and where their joints are; `bloom_mill/src/doll.rs` reads them.
use bloom_core::body::build::{build, PersonLook};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::mesh::Surf;
use bloom_core::body::shape::Condition;
use bloom_core::body::wardrobe::{def, Garment, Outfit};
use bloom_core::color::Canvas;
use bloom_core::droid::{book, code, form, founder, Class, Droid};
use bloom_core::rng::Rng;
use std::sync::Arc;

fn dressed(a: u32) -> Outfit {
    let mut o = Outfit::default();
    for (id, c) in [("nanuniform", Some(a)), ("lobecap", None)] {
        let mut g = Garment::make(def(id).expect("it is in the wardrobe"), 1, &mut Rng::new(5));
        if let Some(c) = c { g.a = bloom_core::color::Rgb::hex(c); }
        o.put(g);
    }
    o
}
fn surf(out: &mut Vec<u8>, s: &Surf, c: &Canvas) {
    let u = |out: &mut Vec<u8>, v: u32| out.extend(v.to_le_bytes());
    u(out, s.pos.len() as u32);
    for i in 0..s.pos.len() {
        for v in s.pos[i].iter().chain(&s.nrm[i]).chain(&s.uv[i]).chain(&s.wgt[i]) { out.extend(v.to_le_bytes()); }
        out.extend(s.col[i]);
        out.extend(s.bone[i]);
    }
    u(out, s.idx.len() as u32);
    for i in &s.idx { u(out, *i); }
    u(out, c.w as u32);
    u(out, c.h as u32);
    for y in 0..c.h as i32 { for x in 0..c.w as i32 { out.extend(c.get(x, y)); } }
}
fn main() {
    let dir = std::env::args().nth(1).expect("where to");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, class, m, grade, wear) in [
        ("nan", Class::Nandroid, 0u8, 5u8, true), ("nan_grey", Class::Nandroid, 3, 4, true), ("nan_worn", Class::Nandroid, 6, 2, true), ("nan_bare", Class::Nandroid, 1, 1, false),
        ("fem", Class::Fembot, 0, 5, false), ("fem_worn", Class::Fembot, 4, 2, false), ("basic", Class::Basic, 0, 4, false), ("basic_worn", Class::Basic, 5, 2, false), ("labor", Class::Labor, 0, 4, false), ("misc", Class::Misc, 2, 4, false),
    ] {
        let mut r = Rng::new(977 + m as u64);
        let mut d = Droid::new(class, m, &mut r);
        let cast = code::Cast::of(&founder(class, &mut r));
        d.head.grade = grade;
        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) { l.grade = grade; }
        cast.stamp(&mut d.head);
        for l in d.limbs.iter_mut().flatten().chain(d.torso.iter_mut()) { cast.stamp(l); }
        d.on = true;
        let f = form::Figure::of(&d, cast, 0.9);
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => 0x3A4A6A };
        let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: if wear { dressed(dress) } else { Default::default() }, seed: 7 + m as u64, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f)), cuckoo: None };
        let p = build(&look);
        let mut out = b"DOLL1".to_vec();
        out.extend((p.rest.0.len() as u32).to_le_bytes());
        for q in &p.rest.0 { for v in [q.x, q.y, q.z] { out.extend((v / 32.0).to_le_bytes()); } }
        out.extend((p.shape.head_h / 32.0).to_le_bytes());
        surf(&mut out, &p.body, &p.atlas);
        surf(&mut out, &p.face, &paint(&p.look, &FaceState::default()));
        std::fs::write(format!("{dir}/{name}.doll"), &out).unwrap();
        println!("{name}: {} triangles, {} bytes, {} tall", p.body.idx.len() / 3, out.len(), p.shape.h / 32.0);
    }
}
