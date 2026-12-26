//! Watch the traffic of a settlement without drawing it: who drives where, what stops them, and
//! what is run into.
//! `cargo run --example traffic -- [seed] [culture] [kind] [minutes] [hour]`, `TRACE=<vehicle>` for
//! one of them step by step, `AT=<dx>,<dz>` to stand somewhere else than in the middle.
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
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
    let culture: u8 = arg(2, "3").parse().unwrap_or(3);
    let kind = match arg(3, "capital").as_str() { "capital" => Size::Capital, "town" => Size::Town, "hamlet" => Size::Hamlet, _ => Size::Village };
    let mins: f32 = arg(4, "4").parse().unwrap_or(4.0);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == kind).expect("such a place").clone();
    let off: Vec<f32> = std::env::var("AT").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
    let (mx, mz) = (s.x as f32 + off.first().unwrap_or(&0.0), s.z as f32 + off.get(1).unwrap_or(&0.0));
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    let (cx, cz) = (mx as i32 >> 5, mz as i32 >> 5);
    let jobs: Vec<(i32, i32)> = (-5..=5).flat_map(|a| (-5..=5).map(move |b| (cx + a, cz + b))).collect();
    let q = Mutex::new(jobs);
    std::thread::scope(|sc| {
        for _ in 0..2 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let mut soc = Society::new(land.clone(), clock, people, lots, seed);
    let hour: f32 = arg(5, "9").parse().unwrap_or(9.0);
    let t = soc.clock.t + ((hour - 7.0).rem_euclid(24.0) * 60.0) as f64;
    soc.advance(t);
    let mut st = Stage::new(soc, store);
    st.you.pos = Vec3::new(mx, land.level(mx, mz) + 1.0, mz);
    st.you.here = true;
    println!("{} of {}, {} vehicles in the world", st.soc.clock.clock(), s.name, st.soc.fleet.all.len());
    if let Ok(at) = std::env::var("LOOK") {
        // what is there, cell by cell
        let v: Vec<f32> = at.split(',').filter_map(|x| x.parse().ok()).collect();
        if let Some(t) = land.town_at(v[0] as i32, v[2] as i32) {
            let net = bloom_core::life::drive::road::Net::of(t);
            if let Some((l, u, d)) = net.near(glam::Vec2::new(v[0], v[2])) {
                let k = &net.links[l as usize];
                println!("STREET from {:?} to {:?}, half {}, {u:.1} along it and {d:.1} off", net.nodes[k.a as usize], net.nodes[k.b as usize], k.half);
            }
            for s in t.streets.iter().filter(|s| (s.a[0].min(s.b[0]) - 9.0..s.a[0].max(s.b[0]) + 9.0).contains(&v[0]) && (s.a[1].min(s.b[1]) - 9.0..s.a[1].max(s.b[1]) + 9.0).contains(&v[2])) {
                println!("   {:?} to {:?} half {} walk {}", s.a, s.b, s.half, s.walk);
            }
        }
        let mut r = Reader::new(&st.store);
        for y in (v[1] as i32 - 1..=v[1] as i32 + 3).rev() {
            for z in v[2] as i32 - 2..=v[2] as i32 + 2 {
                let row: String = (v[0] as i32 - 3..=v[0] as i32 + 3).map(|x| { let s = r.get(x, y, z); format!("{:>18}", format!("{}.{}", bloom_core::world::block::block(s).name, bloom_core::world::block::meta(s))) }).collect();
                println!("y{y} z{z} {row}");
            }
        }
        for c in [(v[0] as i32 >> 5, v[2] as i32 >> 5)] {
            for q in st.store.col(c.0, c.1).expect("loaded").read().props.iter().filter(|q| (q.pos[0] - v[0]).hypot(q.pos[2] - v[2]) < 4.0) {
                println!("PROP {} at {:?} solid {}", bloom_core::world::props::DEFS[q.kind as usize].name, q.pos, bloom_core::world::props::DEFS[q.kind as usize].solid);
            }
        }
    }
    let trace: Option<u32> = std::env::var("TRACE").ok().and_then(|v| v.parse().ok());
    let n = (mins * 60.0 * 20.0) as i32;
    let mut sounds: BTreeMap<&str, u32> = BTreeMap::new();
    let mut why: BTreeMap<String, u32> = BTreeMap::new();
    let mut ends: BTreeMap<String, u32> = BTreeMap::new();
    let mut under: BTreeMap<u32, (Vec3, f32, f32, u32)> = BTreeMap::new();
    let (mut most, mut hurt, mut wheels, mut worst) = (0, 0, 0.0f32, 0.0f32);
    let mut last: BTreeMap<u32, &str> = BTreeMap::new();
    let mut sum = 0;
    for i in 0..n {
        st.tick(0.05);
        wheels += st.laps.now[9];
        if i > 20 {
            worst = worst.max(st.laps.now[9]);
        }
        for e in std::mem::take(&mut st.events) {
            match e {
                Event::Sound { name, at, .. } if matches!(name, "crash" | "bump" | "horn" | "horn_low" | "beep" | "bikebell" | "cardoor" | "start" | "whirr" | "stall" | "skid") => {
                    *sounds.entry(name).or_default() += 1;
                    if name == "crash" {
                        let v = st.soc.fleet.near.iter().filter_map(|v| st.soc.fleet.get(*v)).min_by(|a, b| (a.pos - at).length_squared().total_cmp(&(b.pos - at).length_squared()));
                        println!("{:6.1} CRASH at {at:.1}: {:?}", st.time, v.map(|v| (v.id, v.title(), v.auto.as_ref().map(|a| (a.why, a.haste)), v.m.vel, v.harm)));
                    }
                }
                Event::Strike { who, .. } => {
                    hurt += 1;
                    println!("{:6.1} {} is struck", st.time, st.soc.p(who).name());
                }
                _ => {}
            }
        }
        let mut moving = 0;
        let here: Vec<u32> = st.soc.fleet.near.clone();
        for id in &here {
            let Some(v) = st.soc.fleet.get(*id) else { continue };
            if trace == Some(*id) && v.auto.is_none() && !v.m.asleep {
                println!("{:6.2} {} at {:.2} yaw {:.2} vel {:.2} crew {:?} feel {:?} load {:?} pitch {:.2}", st.time, v.title(), v.pos, v.yaw, v.m.vel, v.crew, v.m.feel, v.m.load, v.m.pitch);
            }
            if let Some(q) = &v.auto {
                moving += 1;
                last.insert(*id, q.why);
                let e = under.entry(*id).or_insert((v.pos, st.time, 0.0, q.who));
                e.2 += v.m.speed() * 0.05;
                if v.m.speed() < 0.3 && !q.why.is_empty() {
                    *why.entry(q.why.into()).or_default() += 1;
                }
                if trace == Some(*id) && i % 4 == 0 {
                    println!("{:6.1} {} at {:.1} yaw {:.2} v {:.1} want {:?} corner {}/{} left {:.0} shift {:.1}>{:.1} limit {:.1} {} feel {:?}", st.time, v.title(), v.pos, v.yaw, v.m.speed(), v.want, q.i, q.line.len(), q.left(glam::Vec2::new(v.pos.x, v.pos.z)), q.shift, q.aim, q.limit, q.why, v.m.feel);
                    if i % 80 == 0 { println!("        line {:?}", &q.line[q.i.saturating_sub(1)..(q.i + 3).min(q.line.len())]); }
                }
            } else if let Some((from, t0, far, who)) = under.remove(id) {
                let to = st.get(who).map(|a| a.pos);
                let gone = v.crew[0] == 0;
                *ends.entry(if gone { "got out" } else { "still in it" }.into()).or_default() += 1;
                println!("{:6.1} {} ({}): {:.0} m as the crow flies, {far:.0} driven in {:.0} s; {} now at {to:.1?}, wear {:.2} {}", st.time, v.title(), id, (v.pos - from).length(), st.time - t0, st.soc.p(who).name(), v.wear(), last.get(id).copied().unwrap_or(""));
            }
        }
        most = most.max(moving);
        sum += moving;
        if i == 300 {
            for v in here.iter().filter_map(|v| st.soc.fleet.get(*v)) {
                let level = land.level(v.pos.x, v.pos.z);
                if (v.pos.y - level).abs() > 0.8 || (v.pos - v.spot.0).length() > 1.5 && v.auto.is_none() {
                    println!("   ODD {} {} at {:.2} (level {level}), meant for {:.2}, touched {} house {:?}", v.id, v.title(), v.pos, v.spot.0, v.touched, v.house);
                }
            }
        }
        if i % 400 == 0 {
            let placed = here.iter().filter_map(|v| st.soc.fleet.get(*v)).filter(|v| v.placed).count();
            println!("{:6.1} {}: {} near, {placed} on the ground, {moving} moving, {} people, {} trips in the books", st.time, st.soc.clock.clock(), here.len(), st.at.len(), st.soc.fleet.trips.len());
        }
    }
    println!("{:.1} moving on average", sum as f32 / n as f32);
    println!("most at once {most}, {hurt} blows, sounds {sounds:?}\nwaiting (steps): {why:?}\nends: {ends:?}, never seen again {}\nwheels {:.3} ms a step, worst {worst:.2}", under.len(), wheels / n as f32);
    let mut makes: BTreeMap<&str, u32> = BTreeMap::new();
    for v in st.soc.fleet.near.iter().filter_map(|v| st.soc.fleet.get(*v)) {
        *makes.entry(v.spec().name).or_default() += 1;
    }
    println!("{makes:?}");
}
