//! (mine only) where the triangles go
use bloom_mill::station::{by_id, Spec};
fn main() {
    let r = by_id("copyist").unwrap().rig(&Spec::default());
    let mut by: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for t in r.idx.chunks_exact(3).chain(r.open.chunks_exact(3)) {
        let b = &r.bones[r.verts[t[0] as usize].bone as usize].name;
        let k: String = b.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string();
        by.entry(k).or_default().0 += 1;
    }
    for b in &r.bones { by.entry(b.name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string()).or_default().1 += 1; }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|v| -(v.1.0 as i64));
    for (k, (t, n)) in v.iter().take(60) { println!("{t:6} {n:4} {k}"); }
}
#[test]
fn nothing() {}
