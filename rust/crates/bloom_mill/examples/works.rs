//! A works without anybody in it, for so many days: `works [days] [house 0|1] [seed]`; SHOW=1 prints where everything is at the end.
use bloom_mill::toy::{Toy, Trade};
use bloom_mill::works::Rules;
fn main() {
    std::panic::set_hook(Box::new(|i| if i.location().is_some_and(|l| !l.file().contains("station") && !l.file().contains("score") && !l.file().contains("rig")) { eprintln!("{i}") }));
    const DAY: u64 = 2_400_000;
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: u64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (days, house, seed) = (n(1, 10), n(2, 0) as u8, n(3, 5));
    let rules = if house == 1 { Rules { keep: [9, 8], wall: 100, ..Rules::default() } } else { Rules::default() };
    if let Some(n) = std::env::var("STRESS").ok().and_then(|n| n.parse::<u64>().ok()) {
        for s in seed..seed + n { let mut t = Toy::new((s % 2) as u8, s, Trade::CAPITAL, Rules::default()); let mut now = 0; for r in 0..6 { now = t.sabotage(now, s * 100 + r); } println!("{s}: well"); }
        return;
    }
    let t0 = std::time::Instant::now();
    let mut t = Toy::new(house, seed, if n(4, 0) == 1 { Trade::TOWN } else { Trade::CAPITAL }, rules);
    println!("set up in {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
    let t0 = std::time::Instant::now();
    if std::env::var("TRACE").is_ok() { t.trace = true; }
    let mut line = vec![];
    for q in 1..=days * 8 {
        t.run(q * DAY / 8);
        if let Err(e) = t.w.sound(&t.g) { t.dump(); panic!("day {:.2}: {e}", q as f64 / 8.0); }
        assert_eq!(t.souls(), 0, "day {:.2}: somebody is missing, or one too many", q as f64 / 8.0);
        assert_eq!(t.w.frames(), bloom_mill::plan::frames(house) + 5, "day {:.2}", q as f64 / 8.0);
        assert_eq!(t.mass(), 0, "day {:.2}: grams", q as f64 / 8.0);
        line.push((t.w.waiting(true), t.w.waiting(false)));
    }
    println!("{days} days in {:.0} ms, {} jobs", t0.elapsed().as_secs_f64() * 1e3, t.log.len());
    let (mut lo, mut sum, mut k) = (99, 0, 0);
    for i in 0..(days * DAY / 600_000) { let v = t.at_work(i * 600_000, (i + 1) * 600_000).len(); lo = lo.min(v); sum += v; k += 1; }
    println!("in any ten minutes {lo} stations at the least, {:.1} on the average, have begun something", sum as f64 / k as f64);
    let mut b: Vec<(f64, &str, usize)> = t.g.posts.iter().enumerate().map(|(s, p)| (t.busy.get(&(s as u8)).copied().unwrap_or(0) as f64 * 100.0 / (days * DAY) as f64, p.id, t.log.iter().filter(|l| l.1 == s as u8).count())).collect();
    b.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("busy, per cent (jobs a day): {}", b.iter().map(|x| format!("{} {:.0} ({:.1})", x.1, x.0, x.2 as f64 / days as f64)).collect::<Vec<_>>().join(", "));
    let mut by: std::collections::BTreeMap<(&str, &str), usize> = Default::default();
    for l in &t.log { *by.entry((t.g.posts[l.1 as usize].id, l.2)).or_default() += 1; }
    println!("{}", by.iter().map(|((s, o), n)| format!("{s}.{o} {n}")).collect::<Vec<_>>().join(", "));
    println!("at work at any moment: {:.1}", b.iter().map(|x| x.0).sum::<f64>() / 100.0);
    println!("hanging on the Line, somebody and nobody: {line:?}");
    println!("{:#?}", t.ends);
    let kept = |s: &str| t.g.find(s).map_or(0, |s| t.w.flow.kept(s).count());
    println!("wall {}, pegs {}, stack {}, heap {}, crop {}, bath {}, yard {}, wheel {}; tokens {}; at the gate {}", kept("vault"), kept("pegs"), kept("stacker"), kept("magnet"), kept("hopper"), kept("furnace"), kept("yard"), kept("hang"), t.w.flow.toks.len(), t.gate);
    let mut d = t.days.clone(); d.sort_by(f32::total_cmp); if d.len() > 4 { println!("days in the house: half under {:.1}, one in ten over {:.1}", d[d.len() / 2], d[d.len() * 9 / 10]); }
    if std::env::var("SHOW").is_ok() { t.dump(); }
}
