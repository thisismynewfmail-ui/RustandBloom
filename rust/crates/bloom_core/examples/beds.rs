//! Is there a bed in every house, however small its plot and whoever lives next door?
//! `cargo run -p bloom_core --example beds -- [seeds, 12]`: homes without one, by what they are and whose, with an order that
//! shows it. Every other one is drawn from a design, as they are in new worlds.
use bloom_core::civ::{arch::*, canvas::Stand, guild::gene::Gene, plan, town};
use std::collections::BTreeMap;
use std::sync::Mutex;

fn main() {
    let seeds: u64 = std::env::args().nth(1).and_then(|c| c.parse().ok()).unwrap_or(12);
    let mut jobs = vec![];
    for arch in 0..COUNT as u16 {
        let a = &ARCHES[arch as usize];
        if a.cat != Cat::Home {
            continue;
        }
        for c in (0..9u8).filter(|c| builds(*c, arch)) {
            for tier in a.tier.0..=a.tier.1 {
                for s in 0..seeds {
                    jobs.push((arch, c, tier, s));
                }
            }
        }
    }
    let n = jobs.len();
    let (jobs, bad) = (Mutex::new(jobs), Mutex::new(BTreeMap::<(String, u8), (u32, u32, String)>::new()));
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let Some((arch, culture, tier, s)) = jobs.lock().expect("alive").pop() else { break };
                let a = &ARCHES[arch as usize];
                // as it is drawn, on the smallest plot there is for it, and squeezed in between others
                let (w, d) = if s % 3 == 0 { (0, 0) } else { (a.w.0 + (s as i32 * 5) % (a.w.1 - a.w.0 + 1), a.d.0 + (s as i32 * 3) % (a.d.1 - a.d.0 + 1)) };
                let attached = if s % 4 == 1 { [false, true, false, true] } else if s % 4 == 2 { [false, true, false, false] } else { [false; 4] };
                let o = plan::Order { arch, culture, tier, seed: s * 7919 + arch as u64, attached, w, d, look: culture, wear: 0, fit: None, form: if s % 2 == 1 { Gene::of(culture, s).0 } else { 0 }, face: 0, high: if s % 2 == 1 { 2 + (s % 5) as u8 } else { 0 } };
                let l = town::inspect(&o, Stand { x: 0, y: 64, z: 0, rot: 0, w: 1, d: 1 });
                let mut b = bad.lock().expect("alive");
                let e = b.entry((a.name.to_string(), culture)).or_default();
                e.0 += 1;
                if l.beds_for_locals() == 0 {
                    e.1 += 1;
                    if e.2.is_empty() {
                        let rooms: Vec<&str> = plan::build(&o).c.rooms.iter().map(|r| r.kind).collect();
                        e.2 = format!("tier {tier} seed {} w {w} d {d} attached {attached:?}, rooms {rooms:?}", o.seed);
                    }
                }
            });
        }
    });
    let b = bad.into_inner().expect("alive");
    let (all, none) = b.values().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
    for ((name, c), (k, no, how)) in b.iter().filter(|x| x.1 .1 > 0) {
        println!("{name:20} of {c}: {no:3} of {k:3}   {how}");
    }
    println!("{n} houses, {none} of {all} without a bed");
}
