//! Watch a piece of country with nobody in it, or let years go by over it, without drawing any of it.
//! `cargo run --example wild -- <seed> <country> [minutes] [hour] [season] [who]`: what is about, what it does, what
//!  it costs. `who=walk` sends somebody through the middle of it, `tell=hunts` tells of every hunt.
//! `cargo run --example wild -- years <seed> <country> <years> [gone]`: the numbers of a range, season by season, after
//!  that share of everything has been shot.
use bloom_core::life::beast::{self, *};
use bloom_core::life::stage::{Event, Stage};
use bloom_core::time::{Clock, DAY};
use bloom_core::world::chunk::Store;
use bloom_core::world::gen::Generator;
use bloom_core::world::map::{Biome, Map, CELL};
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn find(m: &Map, name: &str) -> (f32, f32) {
    let mut best = (f32::MAX, (0.0, 0.0));
    for z in 8..m.side - 8 {
        for x in 8..m.side - 8 {
            let i = m.ix(x, z);
            if Biome::from_u8(m.biome[i]).name() != name {
                continue;
            }
            let same = [(3, 0), (-3, 0), (0, 3), (0, -3)].iter().filter(|(a, c)| m.biome[m.ix(x + a, z + c)] == m.biome[i]).count();
            let d = ((x - m.side / 2).pow(2) + (z - m.side / 2).pow(2)) as f32 + (4 - same) as f32 * 9000.0;
            if d < best.0 {
                best = (d, ((x as f32 + 0.5) * CELL, (z as f32 + 0.5) * CELL));
            }
        }
    }
    best.1
}

fn years(a: &[String]) {
    let seed: u64 = a[2].parse().expect("a seed");
    let m = Map::generate(seed);
    let (x, z) = find(&m, &a[3].replace('_', " "));
    let n: i32 = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(1);
    let gone: f32 = a.get(5).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let mut w = Wild::default();
    let r = w.book(&m, web::range_of(&m, x, z)).clone();
    for (k, f) in &r.full {
        w.count(&m, *k, x, z, -f * gone);
    }
    let mut c = Clock::new(612, 4);
    w.pass(&m, &c);
    print!("{:18}", "");
    let ks: Vec<u8> = r.full.iter().filter(|e| *e.1 > 0.5).map(|e| *e.0).collect();
    for k in &ks {
        print!("{:>9}", kind(*k).name.chars().take(8).collect::<String>());
    }
    println!();
    for _ in 0..=n * 4 {
        print!("{:18}", c.date().split(", ").nth(1).unwrap_or(""));
        for k in &ks {
            print!("{:9.1}", w.share(&m, *k, x, z) * r.full[k] * web::tide(*k, c.season()));
        }
        println!();
        c.t += DAY * 12.0;
        w.pass(&m, &c);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).is_some_and(|w| w == "years") {
        return years(&a);
    }
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let m = Arc::new(Map::generate(seed));
    let name = arg(2, "savanna").replace('_', " ");
    let (x, z) = find(&m, &name);
    let (mins, hour, season): (f32, f32, f32) = (arg(3, "3").parse().unwrap_or(3.0), arg(4, "9").parse().unwrap_or(9.0), arg(5, "0.6").parse().unwrap_or(0.6));
    let mut clock = Clock::new(612, 4);
    clock.t = (612.0 * 48.0 + ((season + 0.5) / 4.0 * 48.0) as f64).floor() * DAY + hour as f64 * 60.0;
    let t = std::time::Instant::now();
    let soc = web::wilderness(m.clone(), clock, seed);
    println!("a land with nobody in it in {:?}; {name} at {x} {z}", t.elapsed());
    let gen = Generator { map: m, over: None };
    let store = Arc::new(Store::default());
    let q = Mutex::new((-7..=7).flat_map(|a| (-7..=7).map(move |b| ((x as i32 >> 5) + a, (z as i32 >> 5) + b))).collect::<Vec<_>>());
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let mut st = Stage::new(soc, store);
    st.soc.pace = 0.6;
    let y = st.store.col(x as i32 >> 5, z as i32 >> 5).map_or(70.0, |c| c.read().top[((z as i32 & 31) << 5 | (x as i32 & 31)) as usize] as f32);
    st.you.pos = Vec3::new(x, y, z);
    st.you.eye = st.you.pos + Vec3::Y * 1.6;
    st.you.here = true;
    st.you.sky.temp = 16.0;
    st.soc.people[1].died = None;
    let walks = a.iter().any(|w| w == "who=walk");
    let tells = a.iter().any(|w| w == "tell=hunts");
    let (mut sum, mut worst, mut n) = (0.0f32, 0.0f32, 0);
    let mut did: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    let (mut sounds, mut deaths) = (BTreeMap::new(), vec![]);
    let mut seen: BTreeMap<u32, (u8, Vec3, bool)> = BTreeMap::new();
    let mut gone: BTreeMap<u32, f32> = BTreeMap::new();
    // what becomes of every hunt: what each hunter was about a moment ago, and how often it came to what
    let mut was: BTreeMap<u32, (Urge, f32)> = BTreeMap::new();
    let mut hunts: BTreeMap<&str, [u32; 6]> = BTreeMap::new();
    for i in 0..(mins * 1200.0) as i32 {
        if walks {
            // somebody goes by, and comes back
            let a = (i as f32 / 900.0).sin() * 45.0;
            let to = Vec3::new(x + a, 0.0, z + 6.0);
            let top = st.store.col(to.x as i32 >> 5, to.z as i32 >> 5).map_or(y, |c| c.read().top[((to.z as i32 & 31) << 5 | (to.x as i32 & 31)) as usize] as f32);
            st.you.vel = Vec3::X * 1.4;
            st.you.pos = Vec3::new(to.x, top, to.z);
        }
        let t0 = std::time::Instant::now();
        st.tick(0.05);
        let _ = t0;
        let ms = st.laps.now[4];
        (sum, n) = (sum + ms, n + 1);
        if i > 40 {
            worst = worst.max(ms);
        }
        for e in std::mem::take(&mut st.events) {
            if let Event::Sound { name, .. } = e {
                *sounds.entry(name).or_insert(0) += 1;
            }
        }
        for c in st.herd.iter().filter(|c| c.alive() && !c.kind().machine) {
            let old = was.insert(c.id, (c.urge, c.fed)).unwrap_or((c.urge, c.fed));
            let h = hunts.entry(kind(c.kind).name).or_default();
            if tells && std::mem::discriminant(&old.0) != std::mem::discriminant(&c.urge) {
                // how it began, and how it ended
                let to = |id: u32| st.herd.iter().find(|o| o.id == id).map_or("somebody".to_string(), |o| format!("{} {:.0} m off, {:?}, {:.1} m/s{}{}", kind(o.kind).name, (o.pos - c.pos).length(), o.urge, o.vel.length(), if o.depth > 0.3 { ", in water" } else { "" }, if o.air { ", in the air" } else { "" }));
                match (old.0, c.urge) {
                    (Urge::Hunt(p) | Urge::Stalk(p), n) => println!("{:5} s  {} {}: {:?} -> {:?} after {:.1} s, fed {:.2}; {}", i / 20, kind(c.kind).name, c.id % 1000, old.0, n, c.chase, c.fed, to(p)),
                    (o, Urge::Hunt(p) | Urge::Stalk(p)) => println!("{:5} s  {} {}: {:?} -> {:?}, fed {:.2}, {:.1} m/s; {}", i / 20, kind(c.kind).name, c.id % 1000, o, c.urge, c.fed, c.vel.length(), to(p)),
                    _ => {}
                }
            }
            match (old.0, c.urge) {
                (a, Urge::Stalk(_)) if !matches!(a, Urge::Stalk(_)) => h[0] += 1,
                (a, Urge::Hunt(_)) if !matches!(a, Urge::Hunt(_)) => h[1] += 1,
                (Urge::Hunt(p), Urge::Feed(q)) if p == q => h[2] += 1,
                (Urge::Hunt(_), Urge::Rest) if c.fed > old.1 + 0.2 => h[2] += 1,
                (Urge::Hunt(_), a) if !matches!(a, Urge::Hunt(_)) => h[3] += 1,
                (Urge::Stalk(_), a) if !matches!(a, Urge::Stalk(_) | Urge::Hunt(_)) => h[4] += 1,
                (a, Urge::Feed(_)) if !matches!(a, Urge::Feed(_)) => h[5] += 1,
                _ => {}
            }
        }
        if i % 20 == 0 {
            for c in &st.herd {
                let q = kind(c.kind);
                *did.entry(q.name.into()).or_default().entry(format!("{:?}", c.doing)).or_default() += 1;
                if let Some((_, was, alive)) = seen.insert(c.id, (c.kind, c.pos, c.alive())) {
                    *gone.entry(c.id).or_default() += (c.pos - was).length();
                    if alive && !c.alive() {
                        let by = st.herd.iter().find(|o| matches!(o.urge, Urge::Feed(k) if k == c.id)).map_or("nobody one can see", |o| kind(o.kind).name);
                        deaths.push(format!("{} s: {} by {by}", i / 20, q.name));
                    }
                }
            }
        }
    }
    println!("{} creatures now, {} met; {:.3} ms a step on the average, {worst:.2} at worst", st.herd.len(), seen.len(), sum / n as f32);
    for (k, v) in did {
        let i = beast::KINDS.iter().position(|q| q.name == k).unwrap_or(0) as u8;
        let ids: Vec<u32> = seen.iter().filter(|s| s.1 .0 == i).map(|s| *s.0).collect();
        let far = ids.iter().filter_map(|i| gone.get(i)).sum::<f32>() / ids.len().max(1) as f32;
        let all: u32 = v.values().sum();
        println!("  {k:16} {:3}  {far:6.0} m each   {}", ids.len(), v.iter().map(|(a, n)| format!("{a} {}%", n * 100 / all)).collect::<Vec<_>>().join(", "));
    }
    println!("hunts (stalked, ran at it, had it; ran in vain, let it be; came to a carcass):");
    for (k, h) in hunts.iter().filter(|h| h.1.iter().sum::<u32>() > 0) {
        println!("  {k:16} {:4} {:4} {:4}   {:4} {:4}   {:4}", h[0], h[1], h[2], h[3], h[4], h[5]);
    }
    println!("heard: {}", sounds.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    println!("died: {}", if deaths.is_empty() { "nobody".into() } else { deaths.join("; ") });
}
