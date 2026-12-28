p='src/main.rs'
s=open(p).read()
s=s.replace("fn main() {\n","""/// Everybody who came, and everybody who was there, is there still or is written down as gone.
fn souls(w: &Works) -> i64 {
    let there = w.f.toks.iter().filter(|t| matches!(t.c, Cargo::Soul { .. } | Cargo::Head { .. } | Cargo::Block { soul: true, .. })).count() as i64;
    let o = |k: &str| w.souls_out.get(k).copied().unwrap_or(0) as i64;
    there + o("sold") + o("melted") + o("shredded") + o("gone whole") - o("copied") - w.stats.get("souls in").copied().unwrap_or(0.0) as i64
}
fn stress() {
    let (mut worst, mut slow, mut n) = (99, 0.0f64, 0);
    for seed in 1..=40u64 { for (kuro, keep, line, heads, cubes, supply, cart, orders) in [(false, 14, 20, 26, 9, 5.5, 30.0, [1.0, 0.3, 0.8, 0.8]), (true, 9, 13, 11, 7, 1.4, 22.0, [0.3, 0.05, 0.2, 0.3])] {
        let mut w = Works::new(seed, kuro, keep, line, heads, cubes, supply, cart, orders);
        let all = souls(&w);
        let mut t = 0;
        for round in 0..12u64 {
            // ---- somebody is at the levers for a day and a half
            for k in 0..36u64 {
                let x = |i: u64| dice(seed ^ 0x5AB, round * 100 + k, i);
                let (a, b) = ((x(0) * w.g.tracks.len() as f64) as usize, (x(1) * w.g.posts.len() as f64) as usize);
                if x(2) < 0.5 { w.f.lanes[a].halt = !w.f.lanes[a].halt; }
                if x(3) < 0.5 { w.f.posts[b].halt = !w.f.posts[b].halt; }
                if x(4) < 0.12 { w.f.power ^= 1 << (x(5) * 7.0) as u8; }
                t += (x(6) * 300_000.0) as Ms; w.run(t);
                w.f.sound(&w.g).unwrap_or_else(|e| panic!("seed {seed}, {round}/{k}: {e}"));
                assert!(souls(&w) == all, "seed {seed}, {round}/{k}: {} of {all}", souls(&w));
                assert!(w.frames_there() as u32 == w.frames, "seed {seed}: {} frames of {}", w.frames_there(), w.frames);
            }
            // ---- and everything is put right again. A day later it goes as before
            w.f.lanes.iter_mut().for_each(|l| l.halt = false); w.f.posts.iter_mut().for_each(|p| p.halt = false); w.f.power = 255;
            t += 2_400_000; w.run(t);
            let from = w.f.now; let k = w.begun_at.len();
            t += 1_200_000; w.run(t);
            let v: std::collections::BTreeSet<St> = w.begun_at[k..].iter().filter(|b| b.0 >= from).map(|b| b.1).collect();
            if v.len() < 14 { println!("seed {seed} {kuro} round {round}: only {} stations in twenty minutes, {} on the line, {} at the gate", v.len(), w.line(), w.orders); if std::env::var("SHOW").is_ok() { w.dump(); return; } }
            worst = worst.min(v.len()); slow += v.len() as f64; n += 1;
        }
    } }
    println!("{n} times put right: a day later {worst} stations at the least and {:.1} on the average begin something within twenty minutes", slow / n as f64);
}
fn main() {
    if std::env::var("STRESS").is_ok() { return stress(); }
""",1)
s=s.replace('''"store" => { let c = self.f.gone(id);''','''"store" => { let c = self.f.gone(id); if matches!(c, Cargo::Soul { .. }) { *self.souls_out.entry("gone whole".into()).or_default() += 1; }''')
open(p,'w').write(s)
