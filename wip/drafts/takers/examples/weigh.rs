//! How many triangles which parts of a machine have, heaviest first; and how many parts there are of a kind.
use bloom_mill::station::{self, Spec};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).expect("no such");
    let rig = m.rig(&Spec { house: a.get(1).and_then(|h| h.parse().ok()).unwrap_or(0), long: 6.0, ..Default::default() });
    let mut t: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let key = |n: &str| n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string();
    for b in &rig.bones { t.entry(key(&b.name)).or_default().1 += 1; }
    for q in rig.idx.chunks_exact(3).chain(rig.open.chunks_exact(3)) { t.entry(key(&rig.bones[rig.verts[q[0] as usize].bone as usize].name)).or_default().0 += 1; }
    let mut v: Vec<_> = t.into_iter().collect();
    v.sort_by_key(|q| std::cmp::Reverse(q.1.0));
    println!("{} triangles, {} parts, {}x{}", rig.triangles(), rig.bones.len(), rig.w, rig.h);
    for (n, (t, p)) in v { println!("{t:6} {p:4}  {n}"); }
}
