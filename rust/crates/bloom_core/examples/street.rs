//! Watch a settlement live without drawing it.
//! `cargo run --example street -- [seed] [culture] [kind] [minutes] [hour]`
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::{folk, society::Society, stage::*};
use bloom_core::time::Clock;
use bloom_core::world::{chunk::*, gen::Generator, light, map::Map};
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let culture: u8 = arg(2, "0").parse().unwrap_or(0);
    let kind = match arg(3, "village").as_str() { "capital" => Size::Capital, "town" => Size::Town, "hamlet" => Size::Hamlet, _ => Size::Village };
    let mins: f32 = arg(4, "4").parse().unwrap_or(4.0);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == kind).expect("such a place").clone();
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    let (cx, cz) = (s.x >> 5, s.z >> 5);
    let jobs: Vec<(i32, i32)> = (-6..=6).flat_map(|a| (-6..=6).map(move |b| (cx + a, cz + b))).collect();
    let q = Mutex::new(jobs);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let _ = light::Scratch::default();
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let mut soc = Society::new(land, clock, people, lots, seed);
    let hour: f32 = arg(5, "7").parse().unwrap_or(7.0);
    let t = soc.clock.t + ((hour - 7.0).rem_euclid(24.0) * 60.0) as f64;
    soc.advance(t);
    let mut st = Stage::new(soc, store);
    st.you.pos = Vec3::new(s.x as f32, 70.0, s.z as f32);
    if let Some(n) = std::env::var("CREW").ok().and_then(|n| n.parse().ok()) {
        let at = st.you.pos;
        let l = st.call_crew(at, n).expect("a free plot");
        st.you.pos = Vec3::from(st.soc.entry(l)) + Vec3::Y * 40.0;
        println!("building {} at {:?}", bloom_core::civ::arch::ARCHES[st.soc.arch(l) as usize].name, st.soc.entry(l));
    }
    let n = (mins * 60.0 * 20.0) as i32;
    let (mut worst, mut sum) = (0.0f32, 0.0f32);
    let mut slow = 0;
    let mut chores: Vec<(f32, f32, String)> = vec![(0.0, 0.0, String::new()); 9];
    let mut said = vec![];
    let mut sounds: BTreeMap<&str, u32> = BTreeMap::new();
    let mut acts: BTreeMap<String, u32> = BTreeMap::new();
    let mut inside = 0u32;
    let mut woes: BTreeMap<(u32, (i32, i32, i32)), (u32, Vec3, Vec3, String)> = BTreeMap::new();
    for i in 0..n {
        let t0 = std::time::Instant::now();
        st.tick(0.05);
        let ms = t0.elapsed().as_secs_f32() * 1e3;
        sum += ms;
        for k in 0..9 {
            chores[k].0 += st.laps.now[k];
            if i > 20 && st.laps.now[k] > chores[k].1 {
                chores[k].1 = st.laps.now[k];
                chores[k].2 = st.soc.clock.clock();
            }
        }
        slow += (i > 20 && ms > 12.0) as u32;
        if i > 20 {
            worst = worst.max(ms);
        }
        if let Ok(who) = std::env::var("TRACE") {
            if i % 10 == 0 {
                for a in st.live.iter().flatten().filter(|a| st.soc.p(a.id).given == who) {
                    println!("{:6.1} {} p {:.2} v {:.2} yaw {:.2} {:?} {:?} way {}/{} {:?} tries {} stuck {:.1} {:?} far {} {:?}", st.time, a.id, a.pos, a.vel, a.yaw, a.stance, a.act, a.wi, a.way.len(), a.way.get(a.wi).map(|w| (w.at, w.gait, w.door)), a.tries, a.stuck, a.touch.wall, a.far.len(), a.plan.front());
                }
            }
        }
        if let Ok(at) = std::env::var("AT") {
            let v: Vec<f32> = at.split(',').filter_map(|x| x.parse().ok()).collect();
            if i == 2400 && v.len() >= 2 {
                for (cx, cz) in [(v[0] as i32 >> 5, v[1] as i32 >> 5)] {
                    let c = st.store.col(cx, cz).expect("loaded");
                    for q in c.read().props.iter().filter(|q| (q.pos[0] - v[0]).hypot(q.pos[2] - v[1]) < 4.0) {
                        let d = &bloom_core::world::props::DEFS[q.kind as usize];
                        println!("PROP {} solid {} at {:?} yaw {:.2} size {:?}", d.name, d.solid, q.pos, q.yaw, d.size);
                    }
                }
                let store = st.store.clone();
                for (z, dz) in [(v[1] - 1.2, 1.3f32), (v[1] + 2.2, -1.3)] {
                    let mut sol = bloom_core::life::space::Solid::default();
                    let mut r = Reader::new(&store);
                    let p = Vec3::new(v[0] + 0.5, *v.get(2).unwrap_or(&65.5), z);
                    let f = st.space.spans(&store, p.x as i32 >> 5, p.z as i32 >> 5);
                    sol.gather(&mut r, f.as_ref(), p - Vec3::new(1.0, 0.0, 1.0), p + Vec3::new(1.0, 1.6, 1.0) + Vec3::Z * dz);
                    for b in sol.b.iter().filter(|b| b[4] > p.y + 0.1) {
                        println!("BOX near {p}: {b:?}");
                    }
                }
                for z in v[1] as i32 - 4..=v[1] as i32 + 4 {
                    let row: String = (v[0] as i32 - 5..=v[0] as i32 + 5).map(|x| st.space.stand(&store, Vec3::new(x as f32 + 0.5, *v.get(2).unwrap_or(&65.5), z as f32 + 0.5)).map_or("   --  ".into(), |s| format!("{:4.1}/{:04x}", s.height(), s.flags))).collect::<Vec<_>>().join(" ");
                    println!("SPAN z{z} {row}");
                }
            }
            if i % 200 == 0 && v.len() >= 2 {
                println!("--- {} at {:.0} s", st.soc.clock.clock(), st.time);
                for a in st.live.iter().flatten().filter(|a| (a.pos.x - v[0]).hypot(a.pos.z - v[1]) < 3.2) {
                    println!("{:>10} {:.2} v {:.2} {:?} wall {:?} way {}/{} queue {:.1} stuck {:.1} tries {} {:?}", st.soc.p(a.id).given, a.pos, a.vel.length(), a.stance, a.touch.wall, a.wi, a.way.len(), a.queue, a.stuck, a.tries, a.plan.front());
                }
                for z in v[1] as i32 - 4..=v[1] as i32 + 4 {
                    let row: String = (v[0] as i32 - 5..=v[0] as i32 + 5).map(|x| (65..67).map(|y| {
                        let b = st.store.get(x, y, z).unwrap_or(0);
                        match bloom_core::world::block::fast()[bloom_core::world::block::id(b) as usize].kind { bloom_core::world::block::Kind::Air => '.', bloom_core::world::block::Kind::Door => if b >> 10 & 16 != 0 { 'L' } else if b >> 10 & 4 != 0 { 'O' } else { 'D' }, bloom_core::world::block::Kind::Mat => '#', _ => 'x' }
                    }).collect::<String>() + " ").collect();
                    println!("      z{z} {row}");
                }
            }
        }
        for (w, f, t, why) in st.woes.drain(..) {
            let g = why;
            let e = woes.entry((w, (t.x as i32, t.y as i32, t.z as i32))).or_insert((0u32, f, t, g));
            e.0 += 1;
        }
        for e in st.events.drain(..) {
            match e {
                Event::Say { who, text, .. } => said.push((who, text)),
                Event::Sound { name, .. } => *sounds.entry(name).or_default() += 1,
                _ => {}
            }
        }
        if i % 200 == 0 {
            for a in st.live.iter().flatten() {
                *acts.entry(format!("{:?}/{:?}", a.stance, a.act)).or_default() += 1;
                if !a.pos.is_finite() || a.pos.y < 40.0 {
                    inside += 1;
                }
            }
        }
    }
    let on = st.live.iter().flatten().count();
    println!("{} ({:?}): {} on stage, {:.2} ms a step on average, {worst:.1} worst; reached {} of {} places; {} badly placed; {}", s.name, s.kind, on, sum / n as f32, st.found, st.found + st.lost, inside, st.soc.clock.clock());
    println!("{slow} steps over 12 ms of {n}");
    for (k, c) in chores.iter().enumerate() {
        println!("  {:20} {:.3} ms on average, {:.1} at worst, at {}", CHORES[k], c.0 / n as f32, c.1, c.2);
    }
    println!("{} lines spoken, e.g.", said.len());
    for (w, t) in said.iter().step_by((said.len() / 14).max(1)).take(14) {
        println!("   {}: {t}", st.soc.p(*w).given);
    }
    println!("sounds {sounds:?}");
    let mut w: Vec<_> = woes.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    for ((id, _), (n, f, t, g)) in w.iter().take(14) {
        let near = st.space.stand(&st.store, *f);
        let (way, ok) = st.space.path(&st.store, *f, *t, 1.0, &bloom_core::life::space::Legs { key: true, ..Default::default() }, 30000);
        if std::env::var("LOOK").is_ok() {
            use bloom_core::world::block::{self, meta, BLOCKS};
            let c = f.floor().as_ivec3();
            for y in [c.y, c.y + 1] {
                for z in c.z - 2..=c.z + 2 {
                    println!("      y{y} z{z}: {}", (c.x - 2..=c.x + 2).map(|x| { let s = st.store.get(x, y, z).unwrap_or(0); format!("{:>22}", format!("{}/{}", BLOCKS[block::id(s) as usize].name, meta(s))) }).collect::<String>());
                }
            }
            let sp = st.space.spans(&st.store, c.x >> 5, c.z >> 5).expect("loaded");
            for (b, _) in sp.furn.iter().filter(|(b, _)| (b[0] - f.x).abs() < 2.0 && (b[2] - f.z).abs() < 2.0) {
                println!("      furniture {b:.2?}");
            }
        }
        println!("   {n:5}x {} wanted ({g}) {f:.1} -> {t:.1}; stands on {near:?}; from there {ok} in {} legs, ends {:?}", st.soc.p(*id).given, way.len(), way.last().map(|w| w.at));
        println!("           {}", st.explain(*id, *f, *t, 1.0));
    }
    let mut v: Vec<_> = acts.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("bodies {}", v.iter().take(26).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    for a in st.live.iter().flatten().take(12) {
        println!("   {:22} {}; {:?}", st.soc.p(a.id).name(), st.soc.status(a.id), a.plan.front());
    }
}
