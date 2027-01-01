//! A number for every drawing of every building: run it before a change to the tables and after, and compare.
//! `cargo run --profile quick -p bloom_core --example fingerprint -- out.txt [seeds]`
//!
//! One line to a building: name, people, class, seed, its size, a number for its blocks and marks, how many pieces of
//! furniture there are in it, and a number for the first so many of them (as many as there were the last time, if that
//! file is given as `was=`), so that what has been added at the end does not count.
use bloom_core::civ::{arch::*, plan};
use bloom_core::rng::splitmix;
use std::collections::HashMap;
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let out = a.first().cloned().unwrap_or("fingerprint.txt".into());
    let seeds: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(2);
    let was: HashMap<String, usize> = a.iter().find_map(|v| v.strip_prefix("was=")).map_or(HashMap::new(), |f| std::fs::read_to_string(f).expect("the old list").lines().filter_map(|l| { let (k, v) = l.split_once(" : ")?; Some((k.to_string(), v.split(' ').nth(2)?.parse().ok()?)) }).collect());
    let jobs: Vec<plan::Order> = (0..COUNT as u16)
        .flat_map(|a| (0..10u8).filter(move |c| builds(*c, a)).flat_map(move |c| (0..seeds).map(move |s| (a, c, s))))
        .map(|(a, c, s)| {
            let t = ARCHES[a as usize].tier;
            let tier = t.0 + ((c as u64 + s * 2 + ARCHES[a as usize].name.len() as u64) % (t.1 - t.0 + 1) as u64) as u8;
            plan::Order { arch: a, culture: c, tier, seed: 5000 + s * 77 + c as u64, attached: [false, s == 1, false, false], w: 0, d: 0, look: (s % 3) as u8, wear: if s == 1 { 22 } else { 0 }, fit: None, form: 0, face: 0, high: 0 }
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let lines = std::sync::Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some(o) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                let p = plan::build(o);
                let key = format!("{} {} {} {}", ARCHES[o.arch as usize].name.replace(' ', "_"), o.culture, o.tier, o.seed);
                let b = p.c.b.iter().fold(7u64, |h, s| splitmix(h ^ *s as u64));
                let b = p.c.marks.iter().fold(b, |h, m| splitmix(h ^ (m.at.0 as u64) << 40 ^ (m.at.1 as u64) << 20 ^ m.at.2 as u64 ^ (m.dir as u64) << 56));
                let n = was.get(&key).copied().unwrap_or(p.c.props.len()).min(p.c.props.len());
                let f = p.c.props[..n].iter().fold(9u64, |h, q| splitmix(h ^ (q.kind as u64) << 32 ^ q.seed as u64 ^ (q.pos[0].to_bits() as u64) << 16 ^ (q.pos[1].to_bits() as u64) << 8 ^ q.pos[2].to_bits() as u64 ^ (q.yaw.to_bits() as u64) << 24));
                lines.lock().unwrap().push(format!("{key} : {}x{} {b:016x} {} {f:016x}", p.c.w, p.c.d, p.c.props.len()));
            });
        }
    });
    let mut v = lines.into_inner().unwrap();
    v.sort();
    let mut f = std::fs::File::create(&out).expect("somewhere to write");
    for l in &v {
        writeln!(f, "{l}").unwrap();
    }
    println!("{} drawings", v.len());
}
