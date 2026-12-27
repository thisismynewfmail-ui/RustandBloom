//! What becomes of a place: `cargo run --example grow seed days out.ppm [name…]`. Lets a world live for so many
//! days with nobody looking, says what was built and why, and draws the named places (or the busiest) as they
//! were on the first day and as they are on the last. What was not there before is drawn bright.
use bloom_core::civ::arch::{self, ARCHES};
use bloom_core::civ::history::{History, Kind, NOW};
use bloom_core::civ::land::Land;
use bloom_core::civ::town::*;
use bloom_core::life::folk;
use bloom_core::life::society::Society;
use bloom_core::life::yard::Stuff;
use bloom_core::time::{Clock, DAY, HOUR};
use bloom_core::world::map::Map;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let days: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    let t0 = std::time::Instant::now();
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m, h, &|_, _| {}));
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let mut s = Society::new(land.clone(), clock, people, lots, seed);
    eprintln!("settled in {:?}: {} people in {} places", t0.elapsed(), s.count(), land.towns.len());
    let first: Vec<(usize, i32)> = land.towns.iter().map(|t| (t.lots.len(), t.n)).collect();
    let t1 = std::time::Instant::now();
    let mut worst = std::time::Duration::ZERO;
    for d in 0..days {
        for _ in 0..24 * 4 {
            let t = std::time::Instant::now();
            s.advance(s.clock.t + HOUR * 0.25);
            worst = worst.max(t.elapsed());
        }
        if (d + 1) % 5 == 0 {
            let sites: usize = s.towns.iter().map(|t| t.sites.len()).sum();
            let new: usize = land.towns.iter().enumerate().map(|(i, t)| (0..t.lots.len()).filter(|k| t.lots[*k].plot > 0 && land.stands((i as u16, *k as u16))).count()).sum();
            let roofless = s.people.iter().skip(2).filter(|p| p.alive() && p.home.is_none() && p.role != bloom_core::life::person::Role::Stock).count();
            let short: Vec<String> = Stuff::ALL.into_iter().map(|k| (k, s.towns.iter().map(|t| t.yard.want[k as usize]).sum::<f32>())).filter(|v| v.1 > 100.0).map(|v| format!("{} {:.0}", v.0.text(), v.1)).collect();
            println!("day {:3}: {} people, {} places, {sites} sites, {new} finished, {roofless} without a bed; wanting {}; {:?} so far, worst quarter hour {:?}", d + 1, s.count(), land.towns.len(), short.join(", "), t1.elapsed(), worst);
        }
    }
    println!("{} parties on the road: {}", s.parties.len(), s.parties.iter().map(|p| format!("{} with {} for {} ({})", s.p(p.lead).given, p.who.len(), p.name, p.why)).collect::<Vec<_>>().join("; "));
    for e in land.history.since.iter() {
        println!("{}: {}", e.year, e.text);
    }
    for (i, t) in s.towns.iter().enumerate() {
        if let Some(r) = &t.road {
            println!("road from {} toward {}: {} of {}", land.history.places[i].name, land.history.places[r.to as usize].name, r.done, r.line.len());
        }
    }
    println!("{} moves; {} links of road", s.towns.iter().flat_map(|t| t.news.iter()).filter(|n| n.text.contains("came from")).count(), land.roads.links.len());
    let mut by: std::collections::BTreeMap<&str, usize> = Default::default();
    let mut busy: Vec<(usize, usize)> = vec![];
    for (i, t) in land.towns.iter().enumerate() {
        let was = first.get(i).map_or(0, |f| f.0);
        let v: Vec<usize> = (0..t.lots.len()).filter(|k| t.lots[*k].plot > 0 && land.stands((i as u16, *k as u16))).collect();
        for k in &v {
            *by.entry(t.lots[*k].arch().name).or_insert(0) += 1;
        }
        let _ = was;
        busy.push((v.len(), i));
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|v| std::cmp::Reverse(v.1));
    println!("built: {}", v.iter().map(|(n, k)| format!("{n} {k}")).collect::<Vec<_>>().join(", "));
    busy.sort_by_key(|b| std::cmp::Reverse(b.0));
    let named: Vec<usize> = a.iter().skip(4).filter_map(|n| land.history.places.iter().position(|p| p.name.to_lowercase().contains(&n.to_lowercase()))).collect();
    let show: Vec<usize> = if named.is_empty() {
        let ts = &land.towns;
        let pick = |k: Kind, n: usize| busy.iter().filter(move |b| ts[b.1].kind == k).map(|b| b.1).take(n).collect::<Vec<_>>();
        [pick(Kind::Capital, 1), pick(Kind::Town, 2), pick(Kind::Village, 3), pick(Kind::Hamlet, 3)].concat()
    } else {
        named
    };
    // whatever is new comes first
    let show: Vec<usize> = { let mut v: Vec<usize> = if a.len() > 4 { vec![] } else { (first.len()..land.towns.len()).take(6).collect() }; v.extend(show); v.truncate(12); v };
    let side = 440usize;
    let rows = show.len().div_ceil(3).max(1);
    let mut img = vec![[24u8, 26, 28]; side * 3 * side * rows];
    for (k, i) in show.iter().enumerate() {
        let t = &land.towns[*i];
        let st = &s.towns[*i];
        let was = first.get(*i).map_or(0, |f| f.0);
        println!("\n{} ({:?} of {}, {} people, purse {:.0}, zeal {:.2}); its map is {} across", land.history.places[*i].name, t.kind, t.culture, st.folk.len(), st.treasury, st.zeal, t.n);
        println!("  yard: {}", Stuff::ALL.into_iter().map(|k| format!("{} {:.0}", k.text(), st.yard.have[k as usize])).collect::<Vec<_>>().join(", "));
        for q in &st.sites {
            let need = s.bill((*i as u16, q.lot));
            println!("  going up: {} {:.0}% since {:.0} days: {}; still wants {}; short of {:?}, instead {:?}", arch::title(t.lots[q.lot as usize].order.arch, t.culture), q.done * 100.0, (s.clock.t - q.since) / DAY, q.why, Stuff::ALL.into_iter().filter(|k| need[*k as usize] > 0.0).map(|k| format!("{} {:.0}", k.text(), need[k as usize])).collect::<Vec<_>>().join(", "), q.short.iter().map(|x| x.what).collect::<Vec<_>>(), q.instead);
        }
        for w in s.wants(*i).iter().take(4) {
            println!("  wants a {} ({:.2}): {}", ARCHES[w.arch as usize].name, w.score, w.why);
        }
        for n in st.news.iter().rev().filter(|n| n.act == bloom_core::life::person::Deed::Built || n.act == bloom_core::life::person::Deed::Paid).take(9) {
            println!("  - {}", n.text);
        }
        let (px, py) = (k % 3 * side, k / 3 * side);
        let f = t.n as f32 / side as f32;
        for y in 0..side {
            for x in 0..side {
                let i2 = ((y as f32 * f) as i32 * t.n + (x as f32 * f) as i32) as usize;
                let (wx, wz) = (t.x0 + (x as f32 * f) as i32, t.z0 + (y as f32 * f) as i32);
                img[(py + y) * side * 3 + px + x] = match t.tile.at(i2) {
                    ROAD => [92, 88, 84],
                    WALK => [150, 142, 130],
                    PLAZA_T => [206, 192, 160],
                    WALL_T => [40, 40, 52],
                    LOT => {
                        let l = t.lots.iter().enumerate().find(|(_, l)| { let (w, d) = l.stand.span(); wx >= l.stand.x && wx < l.stand.x + w && wz >= l.stand.z && wz < l.stand.z + d });
                        let new = l.is_some_and(|(k, l)| l.plot > 0 && (k >= was || land.stands((*i as u16, k as u16))));
                        let up = l.is_some_and(|(k, _)| land.stands((*i as u16, k as u16)));
                        let edge = l.is_some_and(|(_, l)| { let (w, d) = l.stand.span(); wx == l.stand.x || wz == l.stand.z || wx == l.stand.x + w - 1 || wz == l.stand.z + d - 1 });
                        let c: [u8; 3] = match (new, up) { (true, true) => [255, 120, 60], (true, false) => [255, 220, 90], (false, true) => [120, 96, 88], _ => [90, 100, 70] };
                        if edge { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c }
                    }
                    GREEN => [96, 124, 78],
                    _ => if t.wet.at(i2) { [62, 104, 150] } else { let k = (t.hold.at(i2) / 12) as i16 + (t.h2.at(i2) % 12) * 2; [(80 + k) as u8, (108 + k) as u8, (62 + k) as u8] },
                };
            }
        }
    }
    let mut b = format!("P6\n{} {}\n255\n", side * 3, side * rows).into_bytes();
    b.extend(img.iter().flatten());
    std::fs::write(a.get(3).map(String::as_str).unwrap_or("grow.ppm"), b).unwrap();
}
