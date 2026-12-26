//! Watch a settlement and count what people make of one another: who shows what they feel,
//! who has had enough of company and who is calling for some, who thinks they are shut in,
//! what they know, how close together they stand, and what it all costs.
//! `cargo run --release --example hearts -- [seed] [culture] [kind] [minutes] [hour]`
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::live::*;
use bloom_core::life::recall::About;
use bloom_core::life::{folk, society::Society, stage::*};
use bloom_core::time::Clock;
use bloom_core::world::{chunk::*, gen::Generator, map::Map};
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let culture: u8 = arg(2, "0").parse().unwrap_or(0);
    let kind = match arg(3, "town").as_str() { "capital" => Size::Capital, "village" => Size::Village, "hamlet" => Size::Hamlet, _ => Size::Town };
    let mins: f32 = arg(4, "6").parse().unwrap_or(6.0);
    let hour: f32 = arg(5, "11").parse().unwrap_or(11.0);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == kind).expect("such a place").clone();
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
    let t0 = std::time::Instant::now();
    let mut soc = Society::new(land, clock, people, lots, seed);
    println!("{} souls settled in {:?}", soc.count(), t0.elapsed());
    let t0 = std::time::Instant::now();
    let to = soc.clock.t + 1440.0 + ((hour - 7.0).rem_euclid(24.0) * 60.0) as f64;
    soc.advance(to);
    println!("a day out of sight in {:?}", t0.elapsed());
    let live: Vec<u32> = soc.towns.iter().flat_map(|t| t.folk.iter().copied()).collect();
    let mean = |f: &dyn Fn(u32) -> f32| live.iter().map(|i| f(*i)).sum::<f32>() / live.len() as f32;
    println!("each knows {:.1} places, {:.1} faces; company {:.2}, crowded {:.2}; word waiting {}", mean(&|i| soc.p(i).haunts.iter().filter(|h| h.what == About::Place).count() as f32), mean(&|i| soc.p(i).haunts.iter().filter(|h| matches!(h.what, About::Soul(_))).count() as f32), mean(&|i| soc.p(i).need.company), mean(&|i| soc.p(i).crowded), live.iter().filter(|i| soc.p(**i).word.is_some()).count());
    let mut st = Stage::new(soc, store);
    st.you.pos = Vec3::new(s.x as f32, 90.0, s.z as f32);
    let n = (mins * 1200.0) as i32;
    let (mut sum, mut worst) = (0.0f32, 0.0f32);
    let mut shows: BTreeMap<String, u32> = Default::default();
    let mut last: BTreeMap<u32, String> = Default::default();
    let mut held: BTreeMap<u32, (f32, Vec3, String)> = Default::default();
    let mut said: BTreeMap<String, u32> = Default::default();
    let mut thick: BTreeMap<String, u32> = Default::default();
    let (mut gap, mut packs, mut bodies, mut goals) = (0.0f64, 0u32, 0u64, BTreeMap::<String, u32>::new());
    for i in 0..n {
        let t = std::time::Instant::now();
        st.tick(0.05);
        let ms = t.elapsed().as_secs_f32() * 1e3;
        if i > 60 {
            sum += ms;
            worst = worst.max(ms);
        }
        for a in st.live.iter().flatten() {
            if let Some(Step::Show { act, stance, .. }) = a.plan.front() {
                let k = format!("{act:?} {stance:?}");
                if last.get(&a.id) != Some(&k) {
                    *shows.entry(k.clone()).or_default() += 1;
                    last.insert(a.id, k);
                }
            } else {
                last.remove(&a.id);
            }
            if let Some(q) = &st.soc.p(a.id).plight {
                if q.sure > held.get(&a.id).map_or(0.25, |h| h.0) {
                    held.insert(a.id, (q.sure, a.pos, q.signs.iter().map(|s| format!("{:?} {:.1}", s.0, s.1)).collect::<Vec<_>>().join(", ") + &format!(" | room {} doors {}", a.scene.room, a.scene.doors.len())));
                }
            }
        }
        for e in st.events.drain(..) {
            if let Event::Say { text, loud, .. } = e {
                if loud > 0.85 {
                    *said.entry(text).or_default() += 1;
                }
            }
        }
        if i % 100 == 50 {
            let v: Vec<(Vec3, bool)> = st.live.iter().flatten().map(|a| (a.pos, a.anchored || a.chat.is_some())).collect();
            // who is in the thick of it, and what for
            for a in st.live.iter().flatten().filter(|a| !a.anchored && a.chat.is_none()) {
                if v.iter().filter(|q| (q.0 - a.pos).length() < 1.6).count() > 4 {
                    let e = st.soc.errands[a.id as usize].as_ref();
                    let k = format!("{:?} {} {} {}", e.map(|e| e.goal), a.plan.front().map_or("nothing".into(), |s| format!("{s:?}").split([' ', '{']).next().unwrap_or("").to_string() + &if let Step::Stay(k) = s { format!("({k:?})") } else { String::new() }), e.and_then(|e| e.lot).map_or("street", |l| bloom_core::civ::arch::ARCHES[st.soc.arch(l) as usize].name), if a.vel.length() > 0.3 { "moving" } else { "still" });
                    *thick.entry(k).or_default() += 1;
                }
            }
            for (k, (p, still)) in v.iter().enumerate() {
                if *still {
                    continue;
                }
                let d = v.iter().enumerate().filter(|(j, q)| *j != k && (q.0.y - p.y).abs() < 2.0).map(|(_, q)| (q.0 - *p).length()).fold(30.0f32, f32::min);
                gap += d as f64;
                bodies += 1;
                packs += (v.iter().filter(|q| (q.0 - *p).length() < 1.6).count() > 4) as u32;
            }
            for a in st.live.iter().flatten() {
                if let Some(e) = &st.soc.errands[a.id as usize] {
                    *goals.entry(format!("{:?}", e.goal)).or_default() += 1;
                }
            }
        }
    }
    let on = st.live.iter().flatten().count();
    println!("{} at {}: {on} on stage; {:.2} ms a step, worst {worst:.1}", s.name, st.soc.clock.clock(), sum / (n - 60).max(1) as f32);
    println!("nearest neighbour {:.1} m on average; {:.2}% of the time in a press of five or more", gap / bodies.max(1) as f64, packs as f64 / bodies.max(1) as f64 * 100.0);
    let mut v: Vec<_> = thick.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("in the press: {:?}", v.iter().take(9).collect::<Vec<_>>());
    let mut v: Vec<_> = shows.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("shown {} times ({:.1} each an hour of play): {v:?}", v.iter().map(|x| x.1).sum::<u32>(), v.iter().map(|x| x.1).sum::<u32>() as f32 / on.max(1) as f32 / (mins / 60.0));
    println!("think they may be shut in: {}", held.len());
    let mut h: Vec<_> = held.into_iter().collect();
    h.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    for (i, (x, at, why)) in h.iter().take(8) {
        println!("  {:.2} {} ({}) at {at:.0}: {why}", x, st.soc.p(*i).name(), st.soc.status(*i));
    }
    // is there really no way out of there?
    let ids: Vec<(u32, Vec3)> = h.iter().take(4).map(|x| (x.0, x.1 .1)).collect();
    for (i, at) in ids {
        let legs = bloom_core::life::space::Legs { tall: 1.6, ..Default::default() };
        let store = st.store.clone();
        let cells = st.space.roam(&store, at, &legs, 4000).unwrap_or_default();
        let key = st.space.roam(&store, at, &bloom_core::life::space::Legs { key: true, ..legs }, 4000).unwrap_or_default();
        let lots: std::collections::BTreeSet<String> = cells.iter().filter_map(|c| st.soc.land.lot_at(c.0, c.2)).map(|l| format!("{}#{}", bloom_core::civ::arch::ARCHES[st.soc.arch(l) as usize].name, l.1)).collect();
        println!("  {} at {at:.0}: {} squares without a key, {} with; over {lots:?}", st.soc.p(i).given, cells.len(), key.len());
    }
    let mut g: Vec<_> = goals.into_iter().collect();
    g.sort_by(|a, b| b.1.cmp(&a.1));
    println!("about: {g:?}");
    let mut l: Vec<_> = said.into_iter().collect();
    l.sort_by(|a, b| b.1.cmp(&a.1));
    println!("shouted: {:?}", l.iter().take(14).collect::<Vec<_>>());
    println!("chores: {:?}", CHORES.iter().zip(st.laps.worst).map(|(n, w)| format!("{n} {w:.1}")).collect::<Vec<_>>());
}
