p='src/main.rs'
s=open(p).read()
s=s.replace("fn main() {\n","""fn morning() {
    for (seed, kuro, keep, line, heads, cubes, supply, cart, orders) in [(5u64, false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), (6, true, 9, 13, 11, 7, 5.0, 22.0, [0.8, 0.3, 0.6, 0.8])] {
        let mut w = Works::new(seed, kuro, keep, line, heads, cubes, supply, cart, orders);
        let from = 9 * 100_000; // (nine in the morning of the first day)
        w.run(from); let a = w.begun_at.len(); w.run(from + 900_000);
        let mut m: BTreeMap<&str, Vec<u64>> = BTreeMap::new();
        for b in &w.begun_at[a..] { m.entry(w.g.posts[b.1 as usize]).or_default().push((b.0 - from) / 1000); }
        println!("{} stations begin {} jobs in a quarter of an hour", m.len(), w.begun_at.len() - a);
        for (k, v) in m { println!("  {k:9} {:?}", v); }
        // ---- how many of whom are where, once a minute for an hour: who hangs over the shaft
        let mut hang = vec![]; for i in 0..60u64 { w.run(from + 900_000 + i * 60_000); hang.push(w.f.lanes.iter().enumerate().filter(|(i, _)| w.g.tracks[*i].circuit == 0).flat_map(|(_, l)| &l.q).filter(|q| !matches!(w.f.tok(q.0).c, Cargo::Frame)).count()); }
        println!("  hanging on the rails, once a minute: {hang:?}");
    }
}
fn main() {
    if std::env::var("MORNING").is_ok() { return morning(); }
""",1)
open(p,'w').write(s)
