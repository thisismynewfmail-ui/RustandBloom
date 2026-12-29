use bloom_mill::station::{self, Spec};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let m = station::by_id(&a[1]).unwrap();
    let r = m.rig(&Spec { long: 6.0, ..Default::default() });
    let mut n: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for t in r.idx.chunks_exact(3).chain(r.open.chunks_exact(3)) {
        let b = &r.bones[r.verts[t[0] as usize].bone as usize].name;
        n.entry(b.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string()).or_default().0 += 1;
    }
    for b in &r.bones { n.entry(b.name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string()).or_default().1 += 1; }
    let mut v: Vec<_> = n.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    for (k, (t, b)) in v { println!("{t:6} {b:4}  {k}"); }
}
