use civ::own::mill::{numbers::house, layout};
/// Which ways go through a cell: cell kuro x y z
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let l = layout(n);
    let v: Vec<f32> = a[1..4].iter().map(|q| q.parse().unwrap()).collect();
    for w in l.ways.iter() { let g = bloom_mill::lay::girth(w.kind); let m = (w.track.long() / 0.1).ceil() as i32; let mut got = vec![];
        for i in 0..=m { let q = w.track.at(w.track.long() * i as f32 / m as f32).0; if q.x + g.side > v[0] && q.x - g.side < v[0] + 1.0 && q.z + g.side > v[2] && q.z - g.side < v[2] + 1.0 && q.y + g.up > v[1] && q.y - g.down < v[1] + 1.0 { got.push(q); } }
        if let (Some(p), Some(q)) = (got.first(), got.last()) { println!("{} ({:?}{}) from {p:.2} to {q:.2}: all of it {:?}", w.id, w.kind, if w.drawn { "" } else { ", not drawn" }, w.track.points().iter().step_by((w.track.points().len() / 12).max(1)).map(|p| format!("{:.1},{:.1},{:.1}", p.x, p.y, p.z)).collect::<Vec<_>>().join(" ")); }
    }
}
