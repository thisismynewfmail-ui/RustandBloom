//! One of the plants under the yards, by itself and as fast as it goes: how often each of its machines has done anything, what it has in its hands, what lies on every
//! line, and where whoever is on it is waiting for what. For whoever has laid a track, or built a machine, and nothing arrives any more.
//! `cargo run --profile quick -p bloom_core --example plant -- [n=6] [every=600] [step=1.0] [yard=0] [seed=5]`: `n` times so many of its seconds.
use bloom_core::civ::{history, history::History, land::Land};
use bloom_core::life::mill::{Fate, Spot, What};
use bloom_core::life::{folk, society::Society};
use bloom_core::time::Clock;
use bloom_core::world::map::Map;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let word = |k: &str, d: f64| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))?.parse().ok()).unwrap_or(d);
    let seed = word("seed", 5.0) as u64;
    let clock = Clock::new(history::NOW, 4);
    let map = Arc::new(Map::generate(seed));
    let past = History::write(&map);
    let land = Arc::new(Land::settle(map, past, &|_, _| {}));
    let (people, lots) = folk::populate(&land, &clock, seed, &|_, _| {});
    let mut s = Society::new(land, clock, people, lots, seed);
    let yards = s.yards();
    let y = yards[(word("yard", 0.0) as usize).min(yards.len() - 1)];
    println!("{} of them; this one is {y:?}", yards.len());
    let k = s.mill_at(y).expect("a plant");
    let f = s.floor(y).expect("a house over it");
    let (step, every, n) = (word("step", 1.0) as f32, word("every", 600.0) as f32, word("n", 6.0) as usize);
    let mut was = vec![];
    for round in 0..n {
        s.run_mill(k, every, step);
        let m = &s.works.mills[k];
        println!("---- after {:.0} s: {:?}, {} loads, {:.0} kilos of metal", (round + 1) as f32 * every, m.count, m.loads.len(), m.metal);
        let still = m.count[..] == was[..];
        was = m.count.to_vec();
        // (all of it, at the end, or when nothing has come of anything since the last time)
        if !still && round + 1 < n {
            continue;
        }
        for (q, st) in m.stations.iter().zip(&f.stands).filter(|q| !q.1.rig.ways.is_empty()) {
            let hands: Vec<String> = q.hands.iter().enumerate().filter(|h| *h.1 != 0).map(|(h, id)| format!("{h}: {}", m.load(*id).map_or("somebody who is gone".into(), |l| what(&l.what, l.fate)))).collect();
            let b = q.beat();
            let at = if q.idle() { "waits".to_string() } else { format!("way {}, beat {} of {}: {} {:?} at {:.2}, {:.1} of {:.1} s", q.way, q.i + 1, q.beats.len(), b.what, b.does, b.when, q.t, b.secs) };
            println!("{:14} {:4} times; {at}{}; [{}]", st.rig.calls, q.count, q.halt.map_or(String::new(), |h| format!(", stopped: {:?}", h.why)), hands.join(", "));
        }
        for (i, l) in f.lines.iter().enumerate() {
            let mut v: Vec<(f32, String)> = m.loads.iter().filter_map(|q| if let Spot::On { line, s } = q.spot { (line as usize == i).then(|| (s, format!("{s:.1} {}{}", what(&q.what, q.fate), if q.waits != 0 { " (waits)" } else { "" }))) } else { None }).collect();
            if v.is_empty() {
                continue;
            }
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let stops: Vec<String> = l.stops.iter().map(|q| format!("{} {:.1}", f.stands[q.stand as usize].rig.calls, q.s)).collect();
            println!("line {i}, {:?}, {:.1} m, by {stops:?}, forks {:?}, to {:?}: {}", l.t.how, l.t.long(), l.forks, l.end, v.into_iter().map(|q| q.1).collect::<Vec<_>>().join(" | "));
        }
    }
}
fn what(w: &What, f: Fate) -> String {
    let n = match w {
        What::Who(i) => format!("SOMEBODY {i}"),
        What::Husk(d) => format!("husk of {}", d.all().count()),
        What::Part(x, p) => format!("{}{}", x.seat().name(), if p.is_some() { " (cube)" } else { "" }),
        What::Loose(k, _) => format!("{k:.0} kg loose"),
        What::Metal(k) => format!("{k:.0} kg metal"),
        What::Ingot(k) => format!("{k:.0} kg ingot"),
        What::Thing(s) => s.name(),
        What::Yoke => "yoke".into(),
    };
    format!("{n} {f:?}")
}
