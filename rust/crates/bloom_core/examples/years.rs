//! Let the world run for a long time, half of it watched, and see that nothing breaks.
//! `cargo run --release --example years -- [seed] [days] [culture]`
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::{folk, person::*, society::Society, stage::*};
use bloom_core::time::{Clock, DAY};
use bloom_core::world::{chunk::*, gen::Generator, map::Map};
use glam::Vec3;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (seed, days, culture) = (arg(1, 5), arg(2, 48), arg(3, 0) as u8);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == Size::Town).expect("a town").clone();
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    let q = Mutex::new((-6..=6).flat_map(|a| (-6..=6).map(move |b| ((s.x >> 5) + a, (s.z >> 5) + b))).collect::<Vec<(i32, i32)>>());
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let soc = Society::new(land, clock, people, lots, seed);
    let mut st = Stage::new(soc, store);
    st.you.pos = Vec3::new(s.x as f32, 90.0, s.z as f32);
    let alive = |st: &Stage| st.soc.people.iter().skip(2).filter(|p| p.alive()).count();
    let (first, t0) = (alive(&st), std::time::Instant::now());
    println!("{} of {}: {first} souls", s.name, days);
    let mut woes: std::collections::BTreeMap<(i32, i32, i32), (u32, Vec3, Vec3, String, u64)> = Default::default();
    for d in 0..days {
        // an hour watched, morning and evening; the rest of the day goes by unseen
        for part in 0..2 {
            for _ in 0..2000 {
                st.tick(0.05);
            }
            for (_, from, to, why) in std::mem::take(&mut st.woes) {
                let e = woes.entry((from.x as i32, from.y as i32, from.z as i32)).or_insert((0, from, to, why, d));
                e.0 += 1;
            }
            let t = st.soc.clock.t;
            let to = t + if part == 0 { 9.0 } else { 13.0 } * 60.0;
            st.soc.advance(to);
            st.soc.clock.t = to;
        }
        if d % 8 == 7 {
            let p = &st.soc.people;
            let live: Vec<&Person> = p.iter().skip(2).filter(|p| p.alive()).collect();
            let n = live.len() as f32;
            let avg = |f: &dyn Fn(&Person) -> f32| live.iter().map(|p| f(p)).sum::<f32>() / n;
            println!(
                "day {:3}: {} alive, {} born, {} dead; food {:.2} sleep {:.2} company {:.2}; coins {:.0}; {} ties and {:.0} memories each; {} notices, {} strains, {} sites; {} found {} lost; {:.0} s",
                d + 1, live.len(), p.len() - first - 2, p.iter().skip(2).filter(|p| !p.alive()).count(), avg(&|p| p.need.food), avg(&|p| p.need.sleep), avg(&|p| p.need.company), avg(&|p| p.coins),
                avg(&|p| p.ties.len() as f32) as i32, avg(&|p| p.memory.len() as f32), st.soc.notices.len(), st.soc.strains.len(), st.soc.towns.iter().map(|t| t.sites.len()).sum::<usize>(), st.found, st.lost, t0.elapsed().as_secs_f32()
            );
        }
        if d % 8 == 7 {
            // the trades, best earning first: how many, a day's profit, the till, what is on the shelf
            let mut m: std::collections::BTreeMap<&str, Vec<(f32, f32, f32)>> = Default::default();
            for f in st.soc.lots.values().filter(|f| !f.staff.is_empty()) {
                let k = bloom_core::civ::arch::ARCHES[f.trade as usize].name;
                m.entry(k).or_default().push((f.earn, f.coins, f.stock.worth()));
            }
            let mut v: Vec<_> = m.into_iter().map(|(k, v)| { let n = v.len() as f32; (k, v.len(), v.iter().map(|x| x.0).sum::<f32>() / n, v.iter().filter(|x| x.0 < 0.0).count(), v.iter().map(|x| x.1).sum::<f32>() / n, v.iter().map(|x| x.2).sum::<f32>() / n) }).collect();
            v.sort_by(|a, b| b.2.total_cmp(&a.2));
            for (k, n, e, bad, c, w) in v {
                println!("    {k:20} {n:4}  {e:+7.2} a day, {bad} losing, {c:7.1} in the till, {w:7.0} on the shelf");
            }
            let tr: f32 = st.soc.towns.iter().map(|t| t.treasury).sum::<f32>() / st.soc.towns.len() as f32;
            let poor = st.soc.towns.iter().filter(|t| !t.folk.is_empty() && t.treasury < 5.0).count();
            println!("    treasuries hold {tr:.0} on average, {poor} of {} empty", st.soc.towns.len());
            let mut cls = [0usize; 5];
            for p in st.soc.people.iter().skip(2).filter(|p| p.alive() && p.adult(&st.soc.clock)) {
                cls[p.class() as usize] += 1;
            }
            let ix: Vec<f32> = st.soc.towns.iter().filter_map(|t| t.market.index.last().copied()).collect();
            println!("    adults by means, destitute to rich: {cls:?}; prices at {:.2} of usual", ix.iter().sum::<f32>() / ix.len().max(1) as f32);
        }
        assert!(st.soc.clock.t < (NOW as f64 * 48.0 + 1000.0) * DAY);
    }
    // where people keep failing to get out of
    let mut v: Vec<_> = woes.into_values().collect();
    v.sort_by_key(|w| std::cmp::Reverse(w.0));
    for (n, from, to, why, d) in v.into_iter().take(8) {
        println!("  {n:4}x from day {d}: {from:.1} -> {to:.1}, {why}; {}", st.explain(from, to, 1.0).chars().take(200).collect::<String>());
    }
}
