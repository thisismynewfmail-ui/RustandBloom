//! How many triangles each group of parts has.
use bloom_mill::station::{self, Spec};
fn main() {
    let id = std::env::args().nth(1).unwrap_or("sorter".into());
    let rig = station::by_id(&id).unwrap().rig(&Spec { long: 6.0, ..Default::default() });
    let mut m: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for t in rig.idx.chunks(3).chain(rig.open.chunks(3)) {
        let n = &rig.bones[rig.verts[t[0] as usize].bone as usize].name;
        let n: String = n.chars().take_while(|c| !c.is_ascii_digit()).collect();
        m.entry(n).or_default().0 += 1;
    }
    for b in &rig.bones { let n: String = b.name.chars().take_while(|c| !c.is_ascii_digit()).collect(); m.entry(n).or_default().1 += 1; }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.1 .0));
    for (n, (t, b)) in v { println!("{t:6} {b:4}  {n}"); }
    println!("{} triangles, {} parts, {}x{}", rig.triangles(), rig.bones.len(), rig.w, rig.h);
}
