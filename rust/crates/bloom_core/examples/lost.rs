//! Who sets out and does not get there, where, and what is in the way.
//! `cargo run --release --example lost -- [seed] [days] [culture]`
//! Or the ground round one spot, floor by floor, and the way from there to another:
//! `cargo run --release --example lost -- [seed] 1 [culture] x y z x y z`
use bloom_core::civ::arch::ARCHES;
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::life::space::{Gait, Legs};
use bloom_core::life::{folk, society::Society, stage::*};
use bloom_core::time::Clock;
use bloom_core::world::{block, chunk::*, gen::Generator, map::Map, props};
use glam::Vec3;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

/// Blocks, a storey at a time, and whatever stands among them.
fn draw(st: &Stage, at: Vec3) {
    let mut r = Reader::new(&st.store);
    let c = at.floor().as_ivec3();
    for dy in [-1, 0, 1, 2] {
        println!("  y {}", c.y + dy);
        for dz in -4..=4 {
            let row: String = (-4..=4).map(|dx| { let b = r.get(c.x + dx, c.y + dy, c.z + dz); format!(" {:>18}", if b == 0 { "".into() } else { format!("{}:{}", block::block(b).name.chars().take(14).collect::<String>(), block::meta(b)) }) }).collect();
            println!("   z{dz:+}{row}");
        }
    }
    if let Some(col) = st.store.col(c.x >> 5, c.z >> 5) {
        for p in col.read().props.iter().filter(|p| (Vec3::from(p.pos) - at).length() < 4.0) {
            let d = &props::DEFS[p.kind as usize];
            println!("  {}{} at {:+.1} {:+.1} {:+.1}", d.name, if d.solid { "" } else { " (no obstacle)" }, p.pos[0] - at.x, p.pos[1] - at.y, p.pos[2] - at.z);
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (seed, days, culture) = (arg(1, 5), arg(2, 16), arg(3, 0) as u8);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    // a town; or, of a people without one, the biggest place that is not a capital
    let theirs = || land.history.living().filter(|p| p.culture == culture);
    let s = theirs().find(|p| p.kind == Size::Town).or_else(|| theirs().filter(|p| p.kind != Size::Capital).max_by_key(|p| land.towns[p.id as usize].lots.len())).or_else(|| theirs().next()).expect("somewhere they live").clone();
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
    let mut st = Stage::new(Society::new(land, clock, people, lots, seed), store.clone());
    st.you.pos = Vec3::new(s.x as f32, 90.0, s.z as f32);
    let place = |st: &Stage, p: Vec3| st.soc.land.lot_at(p.x as i32, p.z as i32).map_or("out of doors".to_string(), |l| format!("{} {l:?}", ARCHES[st.soc.arch(l) as usize].name));

    if a.len() > 9 {
        let v = |i: usize| Vec3::new(arg(i, 0) as f32 + 0.5, arg(i + 1, 0) as f32, arg(i + 2, 0) as f32 + 0.5);
        let (from, to) = (v(4), v(7));
        println!("from {from:.1} in {} to {to:.1} in {}", place(&st, from), place(&st, to));
        // the lie of the land: how far the ground is above or below, sixty metres across
        let mut r = Reader::new(&st.store);
        for z in -30..=30 {
            let row: String = (-30..=30).map(|x| {
                let (x, z) = (from.x as i32 + x, from.z as i32 + z);
                r.top(x, z).map_or("   ?".into(), |t| format!("{:>4}", t as i32 - from.y as i32))
            }).collect();
            println!("  {:>6}{row}", from.z as i32 + z);
        }
        draw(&st, from);
        if let Some(l) = st.soc.land.lot_at(from.x as i32, from.z as i32) {
            for sp in st.soc.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter(|s| (s.at[1] - from.y).abs() < 2.5) {
                println!("  a place to be: {:?} at {:.1?}", sp.what, sp.at);
            }
        }
        let (w, ok) = st.space.path(&store, from, to, 1.2, &Legs { key: true, ..Default::default() }, 20000);
        println!("{}", if ok { "there is a way:" } else { "no way; as near as one can get:" });
        w.iter().for_each(|w| println!("  {:?} to {:.1}{}", w.gait, w.at, if w.door { ", through a door" } else { "" }));
        return;
    }

    println!("{}, {days} days, two watches a day", s.name);
    let mut tally: BTreeMap<String, u32> = Default::default();
    let mut held: BTreeMap<u32, (f32, String)> = Default::default();
    // where everybody was a moment ago: nobody gets anywhere without going there
    let mut was: BTreeMap<u32, (Vec3, bool, String)> = Default::default();
    let mut leaps: Vec<String> = vec![];
    // the last few seconds of everybody, for when something goes wrong
    let mut last: BTreeMap<u32, VecDeque<String>> = Default::default();
    let mut then: Vec<VecDeque<String>> = vec![];
    // and whoever comes into view somewhere they could not leave by the door
    let mut shut: Vec<String> = vec![];
    for d in 0..days {
        for part in 0..2 {
            for n in 0..2000 {
                st.tick(0.05);
                st.events.clear();
                for a in st.live.iter().flatten().filter(|_| n % 8 == 0) {
                    let v = last.entry(a.id).or_default();
                    v.push_back(format!("{:.2} {:?} {:?} vel {:.2} wall {:.1} {}{}step {} of {}, {} tries, stuck {:.1}, next {}", a.pos, a.stance, a.act, a.vel, a.touch.wall, if a.touch.ground { "" } else { "in the air " }, if a.touch.ladder { "on a ladder " } else { "" }, a.wi, a.way.len(), a.tries, a.stuck, a.way.get(a.wi).map_or("nowhere".into(), |w| format!("{:?} {:.1}", w.gait, w.at))) + &format!("; {:?}; {}", a.react, a.plan.iter().take(2).map(|s| format!("{s:?}").chars().take(80).collect::<String>()).collect::<Vec<_>>().join(", ")));
                    if v.len() > 14 {
                        v.pop_front();
                    }
                }
                while then.len() < st.woes.len() {
                    then.push(last.get(&st.woes[then.len()].0).cloned().unwrap_or_default());
                }
                let mut now: BTreeMap<u32, (Vec3, bool, String)> = Default::default();
                for a in st.live.iter().flatten() {
                    let how = format!("{:?} {:?} haul {:.1} dare {:.1} vel {:.1}; {}", a.stance, a.act, a.haul, a.dare, a.vel, a.plan.front().map_or("nothing".into(), |s| format!("{s:?}").chars().take(90).collect::<String>()));
                    // (into a bed and out of a chair is one movement)
                    if let Some((p, _, h)) = was.get(&a.id).filter(|w| !w.1 && !a.anchored && ((w.0 - a.pos).length() > 1.3 || (w.0.y - a.pos.y).abs() > 0.95)) {
                        leaps.push(format!("day {d}, {} from {p:.1} to {:.1} in {}\n    before: {h}\n    after: {how}", st.soc.p(a.id).name(), a.pos, place(&st, a.pos)));
                    }
                    now.insert(a.id, (a.pos, a.anchored, how));
                }
                for (id, (p, _, how)) in now.iter().filter(|n| !was.contains_key(n.0) && !n.1 .1) {
                    let Some(l) = st.soc.land.lot_at(p.x as i32, p.z as i32) else { continue };
                    let out = Vec3::from(st.soc.entry(l));
                    let (w, ok) = st.space.path(&store, *p, out, 2.0, &Legs { key: true, tall: 1.5, ..Default::default() }, 12000);
                    if !ok {
                        let e = st.soc.errands[*id as usize].as_ref().map_or("no errand".into(), |e| format!("{:?} in {:?} at {:.1?}, there at {:.1}", e.goal, e.lot, e.to, e.arrive));
                        shut.push(format!("day {d}, {} at {p:.1} in {}, the door being at {out:.1}, and gets as far as {:.1}\n    {how}\n    {e}; it is {:.1}; last seen at {:.1?}", st.soc.p(*id).name(), place(&st, *p), w.last().map_or(*p, |w| w.at), st.soc.clock.t, st.soc.p(*id).at));
                    }
                }
                was = now;
                for a in st.live.iter().flatten() {
                    let sure = st.soc.p(a.id).plight.as_ref().map_or(0.0, |q| q.sure);
                    if sure > 0.5 && held.get(&a.id).is_none_or(|h| h.0 < sure) {
                        held.insert(a.id, (sure, format!("day {d}, {} at {:.0} in {}: {:.0} squares, {} doors; {}", st.soc.p(a.id).name(), a.pos, place(&st, a.pos), a.scene.room, a.scene.doors.len(), st.soc.status(a.id)) + &format!("\n     {:?} {}; {:?}", a.stance, last.get(&a.id).and_then(|v| v.front()).map_or("", |s| s), st.soc.errands[a.id as usize])));
                    }
                }
            }
            for ((id, from, to, why), then) in std::mem::take(&mut st.woes).into_iter().zip(std::mem::take(&mut then)) {
                let l = place(&st, from);
                let n = tally.entry(l.clone()).or_default();
                *n += 1;
                if *n > 3 {
                    continue;
                }
                println!("\nday {d}: {} from {from:.1} in {l} to {to:.1} in {}\n  {}; {why}", st.soc.p(id).name(), place(&st, to), st.soc.status(id));
                let tall = st.get(id).map_or(1.7, |a| a.tall);
                let who = st.live.iter().flatten().filter(|a| a.id != id && (a.pos - to).length() < 1.6).map(|a| format!("{} ({:?} {:?} at {:.1})", st.soc.p(a.id).name(), a.stance, a.act, a.pos)).collect::<Vec<_>>();
                let floors = st.space.spans(&store, to.x.floor() as i32 >> 5, to.z.floor() as i32 >> 5).map_or(vec![], |s| s.at(to.x.floor() as i32, to.z.floor() as i32).iter().map(|s| s.height()).collect());
                let kept = st.soc.p(id).haunts.iter().filter(|h| (Vec3::from(h.at) - to).length() < 0.2).map(|h| format!("remembered: {:?}", h.what)).chain(st.soc.p(id).ties.iter().filter(|t| (Vec3::from(st.soc.p(t.who).at) - to).length() < 0.2).map(|t| format!("last place of {}", st.soc.p(t.who).name()))).collect::<Vec<_>>();
                println!("  {kept:?}");
                println!("  there: {}; floors at {floors:.1?}", if who.is_empty() { "nobody".into() } else { who.join(", ") });
                if let Some((own, bend)) = st.get(id).map(|a| (st.legs(a), a.far.front().copied())) {
                    for most in [4500, 9000, 20000] {
                        for (what, at) in [("the next bend", bend), ("the thing itself", Some(to))] {
                            let Some(at) = at else { continue };
                            let (w, ok) = st.space.path(&store, from, at, 1.5, &own, most);
                            println!("  as they are, looking at {most} squares for {what}: {}, {} steps, {} squares{}, ends at {:.1}", if ok { "a way" } else { "no way" }, w.len(), st.space.visited().count(), if st.space.spent { ", and gave up" } else { "" }, w.last().map_or(from, |w| w.at));
                        }
                    }
                }
                let legs = Legs { key: true, tall, ..Default::default() };
                for (how, l) in [("with every key", legs), ("climbing over the furniture", Legs { squeeze: true, ..legs }), ("daring any drop", Legs { drop: 9.0, ..legs })] {
                    let (w, ok) = st.space.path(&store, from, to, 1.5, &l, 20000);
                    println!("  {how}: {}{:?}", if ok { "a way, " } else { "no way, " }, w.iter().filter(|w| w.gait != Gait::Walk).map(|w| w.gait).collect::<Vec<_>>());
                }
                println!("  they walk at {:.2} of their pace and are {tall:.2} m tall", st.soc.p(id).body.gait());
                if *n == 1 {
                    then.iter().for_each(|l| println!("    {l}"));
                }
            }
            let t = st.soc.clock.t;
            let to = t + if part == 0 { 9.0 } else { 13.0 } * 60.0;
            st.soc.advance(to);
            st.soc.clock.t = to;
        }
        eprintln!("day {d}: {} got there, {} did not", st.found, st.lost);
    }
    println!("\nput down with no way out: {}", shut.len());
    shut.iter().take(12).for_each(|l| println!("  {l}"));
    println!("\nmoved without going there: {}", leaps.len());
    leaps.iter().take(12).for_each(|l| println!("  {l}"));
    println!("\n{} got there, {} did not: {tally:?}\nthink they are held: {}", st.found, st.lost, held.len());
    held.values().for_each(|(v, s)| println!("  {v:.2} {s}"));
}
