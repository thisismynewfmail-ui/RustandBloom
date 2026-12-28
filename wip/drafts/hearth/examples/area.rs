//! What takes up the painting of a machine, and what its triangles are spent on: `area <id> [house]`.
use bloom_mill::kit::Bench;
use bloom_mill::station::{self, Spec};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).expect("no such station");
    let s = Spec { house: a.get(1).and_then(|h| h.parse().ok()).unwrap_or(0), long: a.get(2).and_then(|h| h.parse().ok()).unwrap_or(9.0), ..Default::default() };
    let mut b = Bench::new(7);
    (m.build)(&mut b, &s);
    let mut v: Vec<(i32, i32, i32, String)> = vec![];
    for (i, t) in b.tiles.iter().enumerate() {
        let on = b.faces.iter().find(|f| f.tile == i as u32).map_or("-".into(), |f| b.bones[f.bone as usize].name.clone());
        v.push((t.w * t.h, t.w, t.h, on));
    }
    println!("{} tiles, {} squares in all", v.len(), v.iter().map(|q| (q.1 + 2) * (q.2 + 2)).sum::<i32>());
    v.sort_by_key(|q| -q.0);
    for q in v.iter().take(24) { println!("{:>7} {:>4} x {:<4} {}", q.0, q.1, q.2, q.3); }
    let mut by: std::collections::HashMap<String, usize> = Default::default();
    for f in &b.faces { *by.entry(b.bones[f.bone as usize].name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_default() += if f.p[2].distance_squared(f.p[3]) < 1e-9 { 1 } else { 2 } * if f.two { 2 } else { 1 }; }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|q| -(q.1 as i64));
    println!("{}", by.iter().take(24).map(|q| format!("{} {}", q.0, q.1)).collect::<Vec<_>>().join(", "));
    let mut p: std::collections::HashMap<String, usize> = Default::default();
    for q in &b.bones { *p.entry(q.name.split('.').take(2).collect::<Vec<_>>().join(".").trim_end_matches(|c: char| c.is_ascii_digit()).to_string()).or_default() += 1; }
    let mut p: Vec<_> = p.into_iter().collect();
    p.sort_by_key(|q| -(q.1 as i64));
    println!("{} parts: {}", b.bones.len(), p.iter().take(24).map(|q| format!("{} {}", q.0, q.1)).collect::<Vec<_>>().join(", "));
}
