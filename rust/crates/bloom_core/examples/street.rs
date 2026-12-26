//! Watch a settlement live without drawing it.
//! `cargo run --example street -- [seed] [culture] [kind] [minutes] [hour]`
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::{folk, live::*, society::Society, stage::*};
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
    let n = (mins * 60.0 * 20.0) as i32;
    let (mut worst, mut sum) = (0.0f32, 0.0f32);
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
        for (w, f, t) in st.woes.drain(..) {
            let g = st.soc.errands[w as usize].as_ref().map(|e| format!("{:?}", e.goal)).unwrap_or_default();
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
    let live: Vec<&Live> = st.live.iter().flatten().map(|b| &**b).collect();
    println!("{} ({:?}): {} on stage, {:.2} ms a step on average, {worst:.1} worst; reached {} of {} places; {} badly placed; {}", s.name, s.kind, live.len(), sum / n as f32, st.found, st.found + st.lost, inside, st.soc.clock.clock());
    println!("{} lines spoken, e.g.", said.len());
    for (w, t) in said.iter().step_by((said.len() / 14).max(1)).take(14) {
        println!("   {}: {t}", st.soc.p(*w).given);
    }
    println!("sounds {sounds:?}");
    let mut w: Vec<_> = woes.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    for ((id, _), (n, f, t, g)) in w.iter().take(8) {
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
    }
    let mut v: Vec<_> = acts.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("bodies {}", v.iter().take(26).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    for a in live.iter().take(12) {
        println!("   {:22} {}; {:?}", st.soc.p(a.id).name(), st.soc.status(a.id), a.plan.front());
    }
}
