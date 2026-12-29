//! prints where some ways run: ends metro|kuro prefix..
pub use bloom_core::{civ, noise, rng, world};
mod mill; mod lay; mod plan; mod flow { pub use bloom_mill::flow::*; }
pub const PEGS: [[f32; 3]; 14] = { let mut v = [[0.0; 3]; 14]; let mut i = 0; while i < 14 { v[i] = [28.2 - 9.4 * (i % 7) as f32, if i < 7 { 72.0 } else { 36.0 }, -4.2]; i += 1; } v };
use crate::noise as _;
pub use bloom_core::life;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = mill::layout((a[0] == "kuro") as u8);
    for w in &l.ways { if a[1..].iter().any(|p| w.id.starts_with(p.as_str())) { let p = w.track.points(); print!("{} {:?} {:.1} m:", w.id, w.kind, w.track.long()); for q in p.iter().step_by((p.len() / 14).max(1)) { print!(" {:.1},{:.1},{:.1}", q.x, q.y, q.z); } let e = p[p.len() - 1]; println!(" .. {:.1},{:.1},{:.1}", e.x, e.y, e.z); } }
    for m in &l.machines { if a[1..].iter().any(|p| m.id.starts_with(p.as_str())) { println!("{} at {:.1} dir {} desk {:.1} hand {:.1}:", m.id, m.at.translation, m.dir, m.desk(), m.hand()); for (n, p, w) in &m.places { println!("   {n} {p:.1} {w:.1}"); } } }
}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Hold { pub s: f32, pub at: glam::Vec3, pub bend: glam::Vec3 }
