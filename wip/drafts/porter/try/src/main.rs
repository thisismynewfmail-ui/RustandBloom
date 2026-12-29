pub use bloom_mill::{arm, bale, body, cage, check, dice, doll, draw, flow, fly, growth, hall, heard, kit, lay, lights, line, paint, phrases, plan, ride, rig, score, shapes, shown, squash, stuff, toy, track, ways, works};
pub mod station {
    pub use bloom_mill::station::*;
    #[allow(unused_imports)]
    use {crate::kit::Bench, crate::rig::{Pose, Rig}, crate::score::Score, glam::Vec3};
    pub mod rattle_plate;
    pub mod porter;
    pub mod porter_hands;
    pub mod porter_score;
    pub mod magpie;
    pub const ALL: &[Make] = &[porter::MAKE, magpie::MAKE];
    pub fn by_id(id: &str) -> Option<&'static Make> { ALL.iter().find(|m| m.id == id).or_else(|| bloom_mill::station::by_id(id)) }
}
mod tool;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        Some("tris") => {
            let m = station::by_id(&a[1]).unwrap();
            let r = m.rig(&station::Spec { house: a.get(2).and_then(|h| h.parse().ok()).unwrap_or(0), ..Default::default() });
            let mut n: std::collections::BTreeMap<String, usize> = Default::default();
            for t in r.idx.chunks(3).chain(r.open.chunks(3)) { let b = &r.bones[r.verts[t[0] as usize].bone as usize].name; let k = b.split('.').next().unwrap().to_string(); *n.entry(k).or_default() += 1; }
            let mut v: Vec<_> = n.into_iter().collect(); v.sort_by_key(|q| std::cmp::Reverse(q.1));
            println!("{} in all, {} parts: {:?}", r.triangles(), r.bones.len(), v);
        }
        _ => tool::main(),
    }
}
