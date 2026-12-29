//! How many triangles each part has, by the first word of its name.
use bloom_mill::station::{self, Spec};
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let m = station::by_id(&a[0]).unwrap();
    let r = m.rig(&Spec::default());
    let mut v: BTreeMap<String, (usize, usize)> = Default::default();
    let mut seen = std::collections::HashSet::new();
    for t in r.idx.chunks_exact(3).chain(r.open.chunks_exact(3)) {
        let b = r.verts[t[0] as usize].bone;
        let n = r.bones[b as usize].name.clone();
        let n = if a.len() > 1 { n } else { n.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string() };
        let e = v.entry(n).or_default();
        e.0 += 1;
        if seen.insert(b) { e.1 += 1; }
    }
    let mut v: Vec<_> = v.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    for (n, (t, p)) in v.iter().take(40) { println!("{t:6} {p:4}  {n}"); }
    println!("{} triangles, {} parts", r.triangles(), r.bones.len());
}
