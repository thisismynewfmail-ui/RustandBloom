//! Stand every building there is on flat ground and walk through it.
//! `cargo run --example houses -- [arch name with underscores] [culture] [seed]`
use bloom_core::civ::{arch::*, canvas::Stand, place::Placed, plan, town};
use bloom_core::life::space::*;
use bloom_core::world::block::{self, *};
use bloom_core::world::chunk::*;
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::Mutex;

const G: i32 = 80;

fn raise(o: &plan::Order) -> (Store, town::Lot, plan::Plan) {
    let p = plan::build(o);
    let stand = Stand { x: 40, y: G, z: 40, rot: 0, w: p.c.w, d: p.c.d };
    let lot = town::inspect(o, stand);
    let placed = Placed { stand, plan: std::sync::Arc::new(plan::build(o)) };
    let st = Store::default();
    for cx in 0..=(40 + p.c.w) / 32 + 1 {
        for cz in 0..=(40 + p.c.d) / 32 + 1 {
            let mut c = Column::empty(cx, cz);
            for z in 0..32 {
                for x in 0..32 {
                    for y in 0..=G {
                        c.set(x, y, z, if y == G { GRASS } else { DIRT });
                    }
                }
            }
            placed.stamp(&mut c);
            st.insert(c);
        }
    }
    (st, lot, p)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let one = a.get(1).and_then(|n| find(&n.replace('_', " ")));
    let pick: Option<u8> = a.get(2).and_then(|c| c.parse().ok());
    let seed: u64 = a.get(3).and_then(|c| c.parse().ok()).unwrap_or(0);
    let mut jobs = vec![];
    for arch in 0..bloom_core::civ::arch::COUNT as u16 {
        if one.is_some_and(|o| o != arch) || ARCHES[arch as usize].cat == Cat::Husk || matches!(arch, RUIN) {
            continue;
        }
        for c in 0..9u8 {
            if builds(c, arch) && pick.is_none_or(|p| p == c) {
                for s in 0..if one.is_some() && pick.is_some() { 1 } else { 3 } {
                    jobs.push((arch, c, seed + s));
                }
            }
        }
    }
    let n = jobs.len();
    let jobs = Mutex::new(jobs);
    let bad: Mutex<BTreeMap<String, (u32, String)>> = Mutex::default();
    let tally = Mutex::new((0u32, 0u32, 0u32));
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let Some((arch, c, s)) = jobs.lock().expect("no panics").pop() else { return };
                let d = &ARCHES[arch as usize];
                let tier = (d.tier.0 + d.tier.1) / 2;
                let o = plan::Order { arch, culture: c, tier, seed: 1000 + s * 77 + arch as u64 * 13 + c as u64, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 };
                let (st, lot, p) = raise(&o);
                let mut sp = Space::default();
                let out = Vec3::new(lot.entry[0] as f32 + 0.5, G as f32 + 1.0, lot.stand.z as f32 - 2.5);
                sp.path(&st, out, Vec3::new(9999.0, 0.0, 9999.0), -1.0, &Legs { key: true, drop: 1.2, ..Default::default() }, 90000);
                let seen: std::collections::HashSet<(i32, i32, i32)> = sp.visited().collect();
                let got = |at: Vec3| (-1..=1).any(|dy| (-1..=1).any(|dx: i32| (-1..=1).any(|dz: i32| seen.contains(&(at.x.floor() as i32 + dx, at.y.floor() as i32 + dy, at.z.floor() as i32 + dz)))));
                let (mut n, mut ok) = (0, 0);
                for q in &lot.spots {
                    let name = match q.what { town::SpotKind::Bed(_) => "bed", town::SpotKind::Bench(b) => BLOCKS[b as usize].name, _ => continue };
                    if matches!(q.room, "cell" | "cells") {
                        continue;
                    }
                    n += 1;
                    if got(Vec3::from(q.at)) {
                        ok += 1;
                    } else {
                        let mut b = bad.lock().expect("no panics");
                        let e = b.entry(format!("{} / {} in {}", d.name, name, q.room)).or_default();
                        e.0 += 1;
                        e.1 = format!("culture {c} seed {} ({} storeys, y{:+})", s, p.storeys, q.at[1] as i32 - G);
                    }
                }
                let mut t = tally.lock().expect("no panics");
                t.0 += n;
                t.1 += ok;
                t.2 += (ok == n) as u32;
                if one.is_some() && pick.is_some() {
                    for y in 0..p.c.h.min(100) {
                        println!("y {y}");
                        for z in -1..p.c.d + 1 {
                            let row: String = (-1..p.c.w + 1)
                                .map(|x| {
                                    let (wx, wz) = (40 + x, 40 + z);
                                    let s = st.get(wx, G + y, wz).unwrap_or(0);
                                    let f = sp.spans(&st, wx >> 5, wz >> 5).and_then(|q| q.at(wx, wz).iter().find(|q| q.y as i32 == G + y).copied());
                                    match fast()[block::id(s) as usize].kind {
                                        Kind::Door => 'D', Kind::Model => 'M', Kind::Ladder => 'H', _ if full_opaque(s) => '#',
                                        _ => match f { Some(f) if f.flags & FURN != 0 => 'f', Some(f) if f.flags & STAIR != 0 => '/', _ if seen.contains(&(wx, G + y, wz)) => '.', Some(_) => 'o', None if passable(s) => ' ', None => '%' },
                                    }
                                })
                                .collect();
                            println!("   {row}");
                        }
                    }
                }
            });
        }
    });
    let t = tally.into_inner().expect("no panics");
    println!("{n} buildings, {} perfect; {}/{} beds and benches reachable", t.2, t.1, t.0);
    let mut v: Vec<_> = bad.into_inner().expect("no panics").into_iter().collect();
    v.sort_by_key(|b| std::cmp::Reverse(b.1 .0));
    for (k, (c, w)) in v.iter().take(60) {
        println!("  {c:4} {k}  e.g. {w}");
    }
}
