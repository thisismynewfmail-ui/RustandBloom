use bloom_mill::station::{by_id, Spec};
fn main() {
    let id = std::env::args().nth(1).unwrap();
    let r = by_id(&id).unwrap().rig(&Spec::default());
    let mut v: Vec<(String, usize)> = r.bones.iter().map(|b| (b.name.to_string(), 0)).collect();
    for t in r.idx.chunks(3) { v[r.verts[t[0] as usize].bone as usize].1 += 1; }
    let mut by: std::collections::BTreeMap<String, usize> = Default::default();
    for (n, c) in v { let k: String = n.trim_end_matches(|c: char| c.is_ascii_digit()).to_string(); *by.entry(k).or_default() += c; }
    let mut l: Vec<_> = by.into_iter().collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("{} {}", id, r.idx.len() / 3);
    for (n, c) in l.into_iter().take(40) { print!("{n}:{c}  "); }
    println!();
}
