//! How much of the time each station of a works is at work, and why it is not when it is not: `busy [house] [hours of ours] [seed]`, with the trade as SOULS, BODIES, LOADS a day.
use bloom_mill::flow::{Kind, Ms, St, Tok, Where};
use bloom_mill::toy::{Toy, Trade};
use bloom_mill::works::{Rules, What};
use std::collections::BTreeMap;
fn main() {
    std::panic::set_hook(Box::new(|i| if i.location().is_some_and(|l| !l.file().contains("station") && !l.file().contains("score") && !l.file().contains("rig")) { eprintln!("{i}") }));
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: u64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
    let (house, halves, seed) = (n(1, 0) as u8, n(2, 4), n(3, 5));
    // (the ways as long as the house has laid them, if somebody has written that down: "house id metres")
    let laid: Vec<(String, f32)> = std::env::var("LAID").ok().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default().lines().filter_map(|l| { let v: Vec<&str> = l.split_whitespace().collect(); (v.len() == 3 && v[0] == house.to_string()).then(|| (v[1].to_string(), v[2].parse().unwrap_or(1.0))) }).collect();
    let mut g = bloom_mill::plan::graph(house, &|id| laid.iter().find(|l| l.0 == id).map(|l| l.1));
    let (rail, up) = (e("RAIL", 1.0), e("UP", e("RAIL", 1.0)));
    for w in &mut g.ways { if w.kind == Kind::Rail { w.mm_s = (w.mm_s as f32 * if w.id == "up" { up } else { rail }) as u32; } }
    let mut rules = Rules::of(&g, house, true);
    rules.haste = e("HASTE", 0.4);
    rules.keep = [e("KEEP", rules.keep[0] as f32) as u8, e("KEEP2", rules.keep[1] as f32) as u8];
    let trade = Trade { souls: e("SOULS", 6.0), bodies: e("BODIES", 26.0), loads: e("LOADS", 60.0), ..Trade::CAPITAL };
    rules.full = e("FULL", 0.0) > 0.0;
    if rules.full && std::env::var("KEEP").is_err() { rules.keep = Rules::crowded(house, true); }
    let mut t = Toy::framed(g, house, seed, trade, rules, e("FRAMES", bloom_mill::plan::frames(house) as f32) as usize);
    const HALF: Ms = 1_800_000;
    const STEP: Ms = 1_000;
    let posts = t.g.posts.len();
    let mut read: std::collections::BTreeSet<Tok> = Default::default();
    for h in 0..halves {
        let mut letters: Vec<u32> = vec![];
        let mut at = vec![0u32; posts];
        let mut why: Vec<BTreeMap<String, u32>> = vec![Default::default(); posts];
        let mut waits: Vec<Vec<u32>> = vec![vec![]; posts];
        let mut door: BTreeMap<Tok, u32> = Default::default();
        let mut five: Vec<std::collections::BTreeSet<St>> = vec![Default::default(); 6];
        let mut same = 0u32;
        let (mut no, mut wheels) = ([0u32; 4], 0u32);
        let jobs = t.log.len();
        for k in 0..(HALF / STEP) {
            t.run(h * HALF + (k + 1) * STEP);
            let f = &t.w.flow;
            // (so long after they have been put into a frame somebody has written a letter behind their number)
            for x in f.toks.iter().filter(|x| { let d = &x.c.0; d.some && d.what == What::Body && d.since > 0 && d.clipped("sorter") && d.clipped("strip") && !d.clipped("header") && !d.clipped("rebuild") }) { if read.insert(x.id) && f.now > x.c.0.since + 20_000 { letters.push(((f.now - x.c.0.since) / 1000) as u32); } }
            let mut on: Vec<(&str, &str)> = vec![];
            for s in 0..posts {
                let p = &t.g.posts[s];
                if p.make.is_empty() { continue; }
                let gate = f.at_door(&t.g, s as St);
                for (_, id) in &gate { if f.tok(*id).c.0.what != What::Frame { *door.entry(*id).or_default() += 1; } }
                if f.posts[s].run.is_some() { at[s] += 1; five[(k * STEP / 300_000) as usize].insert(s as St); on.push((p.make, t.w.did_last(s as St))); continue; }
                let r = if f.posts[s].halt { "stopped".into() } else if gate.is_empty() {
                    let come = f.toks.iter().filter(|x| x.to == Some(s as St) && x.c.0.what != What::Frame && matches!(x.at, Where::On(_))).count();
                    if come > 0 { "on their way".to_string() } else { "nobody called".to_string() }
                } else {
                    let v = t.w.offers(&t.g, s as St);
                    if v.is_empty() { let full: Vec<&str> = t.g.ways_out(s as St).filter(|w| f.space(&t.g, *w) == 0).map(|w| t.g.ways[w as usize].id.as_str()).collect(); format!("no room: {}", full.join(" ")) } else { "about to".into() }
                };
                *why[s].entry(r).or_default() += 1;
            }
            {
                let on = |id: &str| t.g.find_way(id).map_or(0, |x| f.lanes[x as usize].q.len());
                let wheel = f.kept(t.g.st("hang")).count();
                wheels += wheel as u32;
                if t.gate >= 2 { no[0] += 1; } else if t.gate as usize + on("weigh.receive") + on("receive.hang") >= 5 { no[1] += 1; } else if wheel <= 1 { no[2] += 1; } else { no[3] += 1; }
            }
            on.sort_unstable();
            same += on.windows(2).filter(|w| w[0] == w[1]).count() as u32;
            // (whoever has gone in has waited so long)
            for (s, _, _) in t.log.iter().skip(jobs).map(|l| (l.1, l.0, l.2)) { let _ = s; }
            let gone: Vec<Tok> = door.keys().copied().filter(|id| f.get(*id).is_none_or(|x| !matches!(x.at, Where::On(w) if f.first(&t.g, w) == Some(*id)))).collect();
            for id in gone { let n = door.remove(&id).unwrap_or(0); if let Some(Where::In(s)) = f.get(id).map(|x| x.at) { waits[s as usize].push(n); } }
        }
        let hung = |some: bool| t.w.flow.toks.iter().filter(|x| x.c.0.framed && x.c.0.some == some).count();
        println!("== house {house}, half hour {}: {} jobs; hanging {} and {} nobody's; frames empty {}; gate {}; came {}; two alike running for {same} s", h + 1, t.log.len() - jobs, hung(true), hung(false), t.w.flow.toks.iter().filter(|x| x.c.0.what == What::Frame).count(), t.gate, t.came);
        println!("   nobody new because: the hall is full {}%, enough on the way {}%, no frames {}%; the wheel has {:.1}", no[0] * 100 / 1800, no[1] * 100 / 1800, no[2] * 100 / 1800, wheels as f32 / 1800.0);
        println!("   at work within five minutes: {:?}", five.iter().map(|f| f.len()).collect::<Vec<_>>());
        for s in 0..posts {
            let p = &t.g.posts[s];
            if p.make.is_empty() { continue; }
            let n = t.log.iter().skip(jobs).filter(|l| l.1 == s as St).count();
            let w = &waits[s];
            let mean = if w.is_empty() { 0.0 } else { w.iter().sum::<u32>() as f32 / w.len() as f32 };
            let mut y: Vec<_> = why[s].iter().collect();
            y.sort_by(|a, b| b.1.cmp(a.1));
            let mut by: BTreeMap<&str, u32> = Default::default();
            for l in t.log.iter().skip(jobs).filter(|l| l.1 == s as St) { *by.entry(l.2).or_default() += 1; }
            if std::env::var("OPTIONS").is_ok() { println!("   {:10} {}", "", by.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")); }
            println!("   {:10} {:3.0}%  {:3} jobs  waits {:4.0} s, at the most {:4}   {}", p.id, at[s] as f32 * 100.0 / (HALF / STEP) as f32, n, mean, w.iter().max().unwrap_or(&0), y.iter().take(3).map(|(k, n)| format!("{k} {:.0}%", **n as f32 * 100.0 / (HALF / STEP) as f32)).collect::<Vec<_>>().join(", "));
        }
        let kept = |s: &str| t.g.find(s).map_or(0, |s| t.w.flow.kept(s).count());
        let mut want: std::collections::BTreeMap<String, u32> = Default::default();
        for x in t.w.flow.toks.iter().filter(|x| x.c.0.framed && !matches!(x.at, bloom_mill::flow::Where::In(_))) {
            let to = x.to.map_or("nowhere yet".to_string(), |s| format!("to {}", t.g.posts[s as usize].id));
            *want.entry(format!("{} {:?} {}{to}, wants {:?}", if x.c.0.some { "somebody" } else { "nobody" }, x.c.0.letter, if x.c.0.begun { "" } else { "not begun, " }, t.w.next_for(&x.c.0))).or_default() += 1;
        }
        for id in ["vault", "pegs", "stacker"] { for (_, x) in t.w.flow.kept(t.g.st(id)) { *want.entry(format!("kept at {id}: letter {:?}, wants {:?}", x.c.0.letter, x.c.0.errand)).or_default() += 1; } }
        for x in t.w.flow.toks.iter().filter(|x| x.c.0.what == What::Head && matches!(x.at, bloom_mill::flow::Where::On(_))) { *want.entry(format!("head {:?} {:?}, to {:?}, wants {:?}", x.c.0.letter, x.c.0.errand, x.to.map(|s| t.g.posts[s as usize].id), t.w.next_for(&x.c.0))).or_default() += 1; }
        println!("   from the front to a letter: {} s on the average, {} at the most", letters.iter().sum::<u32>() / letters.len().max(1) as u32, letters.iter().max().unwrap_or(&0));
        let frames = t.w.flow.toks.iter().filter(|x| x.c.0.framed || x.c.0.what == What::Frame).count();
        println!("   frames {frames}, rush {}, paid for {}", t.w.flow.rush, t.w.flow.toks.iter().filter(|x| x.c.0.errand == bloom_mill::works::Errand::Owner).count());
        if std::env::var("WANT").is_ok() { for (k, n) in &want { println!("   {n:3} {k}"); } }
        // (`DUMP=8`: everything there is, at the end of that half hour)
        if std::env::var("DUMP").is_ok_and(|n| n.parse() == Ok(h + 1)) { t.dump(); }
        println!("   heads on the ring {}", t.w.flow.toks.iter().filter(|x| x.c.0.what == What::Head && matches!(x.at, bloom_mill::flow::Where::On(_))).count());
        println!("   wall {}, pegs {}, stack {}, heap {}, crop {}, bath {}, yard {}, wheel {}", kept("vault"), kept("pegs"), kept("stacker"), kept("magnet"), kept("hopper"), kept("furnace"), kept("yard"), kept("hang"));
    }
}
