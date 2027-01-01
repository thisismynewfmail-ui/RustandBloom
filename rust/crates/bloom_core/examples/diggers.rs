//! Watch people take things out of real ground, without drawing any of it.
//! `cargo run -p bloom_core --example diggers -- <seed> [ore|gems|timber|plants] [minutes] [hour]`: three people from the first place with
//! enough of them stand at such a find in the country round it, as a party that was sent for it, and the clock runs as it does for a player who stands by.
use bloom_core::civ::history::{History, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::digging::{showing, Doing};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::society::{Find, Society};
use bloom_core::life::stage::{Event, Stage};
use bloom_core::life::trek::{spy, Aim, Leg, Sort, Trek};
use bloom_core::life::{folk, item};
use bloom_core::time::Clock;
use bloom_core::world::map::Map;
use bloom_core::world::{chunk::Store, gen::Generator};
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let sort = match arg(2, "timber").as_str() { "ore" => Sort::Ore, "gems" => Sort::Gems, "plants" => Sort::Plants, _ => Sort::Timber };
    let (mins, hour): (f32, f64) = (arg(3, "10").parse().unwrap_or(10.0), arg(4, "9").parse().unwrap_or(9.0));
    let m = Arc::new(Map::generate(seed));
    let land = Arc::new(Land::settle(m.clone(), History::write(&m), &|_, _| {}));
    let mut clock = Clock::new(NOW, 4);
    clock.t = (clock.t / 1440.0).floor() * 1440.0 + hour * 60.0;
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let mut soc = Society::new(land.clone(), clock, people, lots, seed);
    let ti = (0..soc.towns.len()).find(|t| soc.towns[*t].folk.len() > 40).expect("a town");
    let mid = &land.history.places[soc.land.towns[ti].place as usize];
    let gen = Generator { map: m, over: Some(land.clone()) };
    let f = (0..4000)
        .map(|i| { let (w, r) = (i as f32 * 0.61, 5.0 + (i as f32).sqrt() * 1.3); ((mid.x >> 5) + (w.cos() * r) as i32, (mid.z >> 5) + (w.sin() * r) as i32) })
        .filter(|c| land.map.holds((c.0 - 5, c.1 - 5)) && land.map.holds((c.0 + 5, c.1 + 5)) && land.map_at(c.0 * 32 + 16, c.1 * 32 + 16).is_none())
        .find_map(|c| spy(&gen.column(c.0, c.1), &|x, z| soc.may_take(x, z)).into_iter().find(|q| q.sort == sort).map(|q| Find { id: 9_000_000, cell: c, at: q.at, what: q.what, worth: q.worth, sort: q.sort, item: q.item, left: q.left, ..Default::default() }))
        .expect("nothing of the kind anywhere near");
    println!("{}: {} at {:?}, {} units of {}, {:.1} km from {}", seed, f.what, f.at, f.left, item::def(f.item).name, (f.at[0] as f32 - mid.x as f32).hypot(f.at[2] as f32 - mid.z as f32) / 1000.0, mid.name);
    let store = Arc::new(Store::default());
    let q = Mutex::new((-5..=5).flat_map(|a| (-5..=5).map(move |b| (f.cell.0 + a, f.cell.1 + b))).collect::<Vec<(i32, i32)>>());
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let who: Vec<Id> = soc.towns[ti].folk.iter().copied().filter(|i| { let p = soc.p(*i); *i > PLAYER && p.alive() && p.adult(&clock) && p.plight.is_none() && p.follows == 0 && soc.trek_of(*i).is_none() }).take(3).collect();
    let top = |x: i32, z: i32| store.col(x >> 5, z >> 5).map_or(80.0, |c| c.read().top[((z & 31) << 5 | (x & 31)) as usize] as f32 + 1.0);
    let to = [f.at[0] as f32 + 3.5, top(f.at[0] + 3, f.at[2]), f.at[2] as f32 + 0.5];
    soc.towns[ti].finds.push(f.clone());
    let clock = soc.clock;
    soc.treks.push(Trek { id: 9_000_000, lead: who[0], who: who.clone(), home: ti as u16, aim: Aim::Fetch(f.id), leg: Leg::Look, since: clock.t, began: clock.t, until: clock.t + (mins as f64 * 0.6 * 60.0 + 60.0).max(300.0), from: to, to, food: 3.0, path: vec![], way: vec![], goal: f.cell, back: false, nights: 0, finds: vec![], worth: 0.0, x: vec![], load: vec![], notes: vec![], by_hand: 0.0, marks: vec![], strong: 0, purse: 0.0, had: vec![] });
    for i in &who {
        soc.drop_errand(*i);
        soc.people[*i as usize].at = to;
    }
    let mut st = Stage::new(soc, store.clone());
    st.soc.pace = 0.6;
    st.you.pos = Vec3::new(to[0] + 14.0, top(to[0] as i32 + 14, to[2] as i32), to[2]);
    st.you.eye = st.you.pos + Vec3::Y * 1.6;
    st.you.here = true;
    st.creative = true;
    let shows = |st: &Stage| store.col(f.cell.0, f.cell.1).map_or(0, |c| showing(&c.read(), &f, &|x, z| st.soc.may_take(x, z)).len());
    let (mut did, mut heard): (BTreeMap<Id, BTreeMap<String, u32>>, BTreeMap<&str, u32>) = Default::default();
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    println!("{} blocks of it show", shows(&st));
    let steps = (mins * 1200.0) as i32;
    for i in 0..steps {
        let t = std::time::Instant::now();
        st.tick(0.05);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        sum += ms;
        if i > 100 {
            worst = worst.max(ms);
        }
        for e in std::mem::take(&mut st.events) {
            if let Event::Sound { name, .. } = e {
                *heard.entry(name).or_default() += 1;
            }
        }
        for w in &who {
            let now = match st.get(*w) {
                None => "not there".into(),
                Some(a) => match &a.face {
                    Some(q) => match q.phase { Doing::Walk => "on the way to it".into(), Doing::Clear => "making a way".into(), Doing::Work => format!("at it ({})", a.act.name()), Doing::Carry => "carrying".to_string() },
                    None => format!("{} ({:?})", a.act.name(), a.plan.front().map(|s| format!("{s:?}").chars().take(22).collect::<String>()).unwrap_or_default()),
                },
            };
            *did.entry(*w).or_default().entry(now).or_default() += 1;
        }
        if i % 2400 == 2399 {
            let q = st.soc.towns[ti].finds.iter().find(|q| q.id == f.id).map_or(0.0, |q| q.left);
            let t = st.soc.treks.iter().find(|t| t.id == 9_000_000).map_or((0.0, "gone home".into()), |t| (t.by_hand, format!("{:?}", t.leg)));
            println!("{:4} s: {} blocks show, {q} units left, {} dug by hand; {}", (i + 1) / 20, shows(&st), t.0, t.1);
        }
    }
    println!("{:.2} ms a step, {worst:.1} at worst; {} places nobody could get to; {} trees down, {} blocks in the books", sum / steps as f64, st.shy_places().len(), land.felled.read().len(), land.worked.read().values().map(Vec::len).sum::<usize>());
    // what is round those places, from the side they came from: ground and air, a storey at a time
    for p in st.shy_places() {
        println!("nobody got to {p:?}; they were at {}", who.iter().filter_map(|w| st.get(*w)).map(|a| format!("{:.1} {:.1} {:.1}", a.pos.x, a.pos.y, a.pos.z)).collect::<Vec<_>>().join(" and "));
        for y in (p[1] - 4..=p[1] + 4).rev() {
            println!("   {y:3} {}", (-4..=4).map(|dz| (-4..=4).map(|dx| store.get(p[0] + dx, y, p[2] + dz).map_or('?', |s| if (dx, y, dz) == (0, p[1], 0) { '*' } else if s == 0 { '.' } else if bloom_core::world::block::passable(s) { ',' } else { '#' })).collect::<String>()).collect::<Vec<_>>().join(" "));
        }
    }
    for (w, d) in did {
        println!("  {}: {}", st.soc.name(w), d.iter().map(|(k, n)| format!("{k} {:.0} s", *n as f32 / 20.0)).collect::<Vec<_>>().join(", "));
    }
    println!("heard: {}", heard.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
}
