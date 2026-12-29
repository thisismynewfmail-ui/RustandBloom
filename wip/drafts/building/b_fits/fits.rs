//! What of the tests in mill.rs can be asked here: fits metro|kuro
pub use bloom_core::{civ, noise, rng, world};
mod mill; mod lay; mod plan; mod flow { pub use bloom_mill::flow::*; }
pub const PEGS: [[f32; 3]; 14] = { let mut v = [[0.0; 3]; 14]; let mut i = 0; while i < 14 { v[i] = [28.2 - 9.4 * (i % 7) as f32, if i < 7 { 72.0 } else { 36.0 }, -4.2]; i += 1; } v };
use crate::noise as _;
pub use bloom_core::life;
use bloom_core::civ::{own::kit::Work, plan::Order, style::style_as, canvas::*};
use bloom_core::rng::Rng;
use bloom_core::world::{block::*, props::DEFS};
use bloom_core::life::space::prop_box;
use bloom_mill::station;
use lay::girth;
use mill::numbers::*;
use mill::course;
use glam::Vec3;
struct Plan { c: Canvas }
fn stuff(p: &Plan, (x, y, z): (i32, i32, i32)) -> Vec<[f32; 6]> { let s = p.c.get(x, y, z); if s == KEEP || passable(s) { return vec![]; } let mut v = vec![]; boxes(s, 0, &mut v); v.into_iter().map(|b| [b[0] + x as f32, b[1] + y as f32, b[2] + z as f32, b[3] + x as f32, b[4] + y as f32, b[5] + z as f32]).collect() }
fn meet(a: &[f32; 6], b: &[f32; 6]) -> bool { (0..3).all(|i| a[i] < b[i + 3] && b[i] < a[i + 3]) }
fn walls(p: &Plan, b: &[f32; 6]) -> Option<(i32, i32, i32)> { let f = |v: f32| v.floor() as i32; (f(b[1])..=f(b[4])).flat_map(|y| (f(b[2])..=f(b[5])).flat_map(move |z| (f(b[0])..=f(b[3])).map(move |x| (x, y, z)))).find(|c| stuff(p, *c).iter().any(|s| meet(s, b))) }
fn lumps(m: &course::Machine, less: f32) -> Vec<([f32; 6], String)> {
    let Some(k) = station::by_id(m.make) else { return vec![] };
    let r = k.bones(&m.spec); let f = r.solve(&r.still(), &[]);
    r.lumps.iter().map(|q| { let t = m.at * f.bones[q.bone as usize]; let v: Vec<Vec3> = (0..8).map(|i| t.transform_point3(Vec3::new(if i & 1 == 0 { q.lo.x } else { q.hi.x }, if i & 2 == 0 { q.lo.y } else { q.hi.y }, if i & 4 == 0 { q.lo.z } else { q.hi.z }))).collect(); let (a, b) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p))); ([a.x + less, a.y + less, a.z + less, b.x - less, b.y - less, b.z - less], r.bones[q.bone as usize].name.clone()) }).filter(|b| (0..3).all(|i| b.0[i] < b.0[i + 3])).collect()
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let h = house(n);
    let o = Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = Rng::new(5); let s = style_as(o.culture, 2, 0, 3); let l = mill::layout(n); mill::course::busy(n);
    let mut best = f32::MAX; let mut k = Work::new(&o, &s, h.w, h.d, &mut r);
    for _ in 0..3 { let t = std::time::Instant::now(); k.c = Canvas::new(h.w, h.d, 24, 4); mill::draw(&mut k, h); best = best.min(t.elapsed().as_secs_f32() * 1e3); }
    println!("drawn in {best:.0} ms; {} props", k.c.props.len());
    let p = Plan { c: k.c.clone() };
    let name = |c: (i32, i32, i32)| BLOCKS[id(p.c.get(c.0, c.1, c.2)) as usize].name;
    for m in l.machines.iter().filter(|m| !m.make.is_empty()) {
        let v = lumps(m, 0.10); let mut seen = std::collections::BTreeMap::new();
        for (b, w) in &v { if let Some(c) = walls(&p, b) { let e = seen.entry(name(c)).or_insert((0, w.clone(), *b, c)); e.0 += 1; } }
        for (w, (n, part, b, c)) in seen { println!("FIT {}: {n} of {} lumps in {w}, first {part} {:.1?} at {c:?}", m.id, v.len(), b); }
        for q in p.c.props.iter().filter(|q| DEFS[q.kind as usize].solid) { let b = prop_box(q); let b = [b[0] + 0.06, b[1] + 0.06, b[2] + 0.06, b[3] - 0.06, b[4] - 0.06, b[5] - 0.06]; if m.id == "vault" && DEFS[q.kind as usize].name == "head rack" { continue; } if let Some((_, w)) = v.iter().find(|a| meet(&a.0, &b)) { println!("PROP {} ({w}) and the {} at {:.1?}", m.id, DEFS[q.kind as usize].name, q.pos); } }
    }
    let g = crate::plan::graph(n, &|_| None);
    let made: Vec<(&str, Vec<([f32; 6], String)>)> = l.machines.iter().map(|m| (m.id, lumps(m, 0.12))).collect();
    let mine = |w: usize, id: &str| [g.ways[w].from, g.ways[w].to].iter().any(|e| matches!(e, bloom_mill::flow::End::At(s) if g.posts[*s as usize].id == id));
    let props: Vec<([f32; 6], &str)> = p.c.props.iter().filter(|q| DEFS[q.kind as usize].solid).map(|q| (prop_box(q), DEFS[q.kind as usize].name)).collect();
    for (j, w) in l.ways.iter().enumerate().filter(|w| w.1.drawn) {
        let q = girth(w.kind); let m = (w.track.long() / 0.3).ceil().max(1.0) as i32; let (mut a, mut b, mut e) = (0, 0, 0);
        for i in 0..=m { let v = w.track.at(w.track.long() * i as f32 / m as f32).0;
            let c = [v.x - q.side * 0.7, v.y - q.down * 0.8, v.z - q.side * 0.7, v.x + q.side * 0.7, v.y + q.up * 0.7, v.z + q.side * 0.7];
            if let Some(c) = walls(&p, &c) { a += 1; if a == 1 { println!("WALL {} goes through {} at {c:?}", w.id, name(c)); } }
            if let Some(f) = props.iter().find(|f| meet(&f.0, &c)) { e += 1; if e == 1 { println!("FURNITURE {} goes through the {} at {v:.1}", w.id, f.1); } }
            let c = [v.x - 0.12, v.y - 0.10, v.z - 0.12, v.x + 0.12, v.y + 0.10, v.z + 0.12];
            if let Some((m, b_)) = made.iter().filter(|m| !mine(j, m.0)).find_map(|m| m.1.iter().find(|b| meet(&b.0, &c)).map(|b| (m.0, b))) { b += 1; if b == 1 { println!("MACHINE {} goes through the {m} ({}) at {v:.1}", w.id, b_.1); } } }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Hold { pub s: f32, pub at: glam::Vec3, pub bend: glam::Vec3 }
