//! What is wrong with the courses: check metro|kuro [rail|all]
pub use bloom_core::{civ, noise, rng, world};
mod mill; mod lay; mod plan; mod flow { pub use bloom_mill::flow::*; }
pub const PEGS: [[f32; 3]; 14] = { let mut v = [[0.0; 3]; 14]; let mut i = 0; while i < 14 { v[i] = [28.2 - 9.4 * (i % 7) as f32, if i < 7 { 72.0 } else { 36.0 }, -4.2]; i += 1; } v };
use crate::noise as _;
pub use bloom_core::life;
use bloom_core::civ::{own::kit::Work, plan::Order, style::*, canvas::*};
use bloom_core::rng::Rng;
use bloom_core::world::block::*;
use bloom_mill::flow::{Kind, End};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = (a[0] == "kuro") as u8;
    let h = mill::numbers::house(n);
    let t0 = std::time::Instant::now();
    let l = mill::layout(n);
    eprintln!("layout {:.1} ms", t0.elapsed().as_secs_f32() * 1e3);
    let o = Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { KURO } else { METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = Rng::new(5); let s = style_as(o.culture, 2, 0, 3); let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
    let t0 = std::time::Instant::now(); mill::draw(&mut k, h); eprintln!("drawn {:.1} ms", t0.elapsed().as_secs_f32() * 1e3);
    let g = crate::plan::graph(n, &|_| None);
    let rails: Vec<_> = l.ways.iter().enumerate().filter(|w| w.1.kind == Kind::Rail).collect();
    // lengths
    if a.iter().any(|v| v == "long") { for (_, w) in &rails { print!("{} {:.1} | ", w.id, w.track.long()); } println!(); }
    // jumps, slopes
    for (_, w) in &rails { let p = w.track.points(); let mut worst = (0.0f32, Vec3::ZERO); for q in p.windows(2) { let d = q[1] - q[0]; let s = d.y.abs() / d.x.hypot(d.z).max(0.05); if s > worst.0 { worst = (s, q[0]) } } if worst.0 > 0.36 { println!("STEEP {} {:.2} at {}", w.id, worst.0, worst.1); } }
    // ends meet
    for (i, w) in &rails { let s = &g.ways[*i]; if let End::Node(m) = s.to { for (j, q) in g.ways.iter().enumerate() { if q.from == End::Node(m) && q.kind == Kind::Rail { let (a, b) = (w.track.at(1e9).0, l.ways[j].track.at(0.0).0); if a.distance(b) > 0.1 { println!("GAP {} -> {} {:.2} {} {}", w.id, q.id, a.distance(b), a, b); } } } } }
    // one frame against another
    let pts: Vec<(usize, Vec<Vec3>)> = rails.iter().map(|(i, w)| (*i, (0..=(w.track.long() / 0.5) as i32).map(|q| w.track.at(q as f32 * 0.5).0).collect())).collect();
    let share = |a: usize, b: usize| { let e = |i: usize| [g.ways[i].from, g.ways[i].to]; e(a).iter().any(|x| e(b).contains(x)) };
    for (x, (i, p)) in pts.iter().enumerate() { for (j, q) in pts.iter().skip(x + 1) { if share(*i, *j) { continue }
        let mut worst = (9.0f32, Vec3::ZERO, Vec3::ZERO); for a in p { for b in q { let (f, y) = ((a.x - b.x).hypot(a.z - b.z), (a.y - b.y).abs()); if y < 2.9 && f < worst.0 { worst = (f, *a, *b) } } }
        if worst.0 < 1.4 { println!("NEAR {} {} {:.2} at {:.1} / {:.1}", l.ways[*i].id, l.ways[*j].id, worst.0, worst.1, worst.2); } } }
    // against itself, further along
    for (i, p) in &pts { let mut worst = (9.0f32, Vec3::ZERO, Vec3::ZERO); for (a, u) in p.iter().enumerate() { for v in p.iter().skip(a + 9) { let (f, y) = ((u.x - v.x).hypot(u.z - v.z), (u.y - v.y).abs()); if y < 2.9 && f < worst.0 { worst = (f, *u, *v) } } } if worst.0 < 1.4 { println!("SELF {} {:.2} at {:.1} / {:.1}", l.ways[*i].id, worst.0, worst.1, worst.2); } }
    // through walls
    for (i, p) in &pts { let mut bad = std::collections::BTreeMap::new(); for a in p { for dy in [0.3f32, 0.0, -0.6, -1.2, -1.8, -2.4, -2.85] { for (dx, dz) in [(0.0f32, 0.0f32), (0.65, 0.0), (-0.65, 0.0), (0.0, 0.65), (0.0, -0.65)] { let r = if dy > -0.5 { 0.1 } else { 1.0 }; let q = *a + Vec3::new(dx * r, dy, dz * r); let c = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32); let s = k.c.get(c.0, c.1, c.2); if s != KEEP && !passable(s) { let mut bx = vec![]; boxes(s, 0, &mut bx); let e = q - Vec3::new(c.0 as f32, c.1 as f32, c.2 as f32); if bx.iter().any(|b| (0..3).all(|i| e[i] > b[i] - 0.02 && e[i] < b[i + 3] + 0.02)) { bad.entry(c).or_insert(id(s)); } } } } } if !bad.is_empty() { let v: Vec<_> = bad.iter().take(3).map(|(c, s)| format!("{c:?} {}", BLOCKS[*s as usize].name)).collect(); println!("WALL {} {} cells: {}", l.ways[*i].id, bad.len(), v.join(", ")); } }
}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Hold { pub s: f32, pub at: glam::Vec3, pub bend: glam::Vec3 }
