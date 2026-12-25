//! Walk every town: can people get from the street to each bed and bench?
//! `cargo run --example reach -- [seed] [culture] [capital|town|village|hamlet]`
use bloom_core::civ::history::{History, Kind as Size};
use bloom_core::civ::{land::Land, town::SpotKind};
use bloom_core::life::space::*;
use bloom_core::world::block::{self, *};
use bloom_core::world::{chunk::*, gen::Generator, map::Map};
use glam::Vec3;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let culture: u8 = arg(2, "0").parse().unwrap_or(0);
    let kind = match arg(3, "village").as_str() { "capital" => Size::Capital, "town" => Size::Town, "hamlet" => Size::Hamlet, _ => Size::Village };
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == kind).expect("such a place").clone();
    let t = land.towns[s.id as usize].clone();
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Store::default();
    let r = (t.n / 32).min(14) / 2 + 1;
    let (cx, cz) = (s.x >> 5, s.z >> 5);
    let jobs: Vec<(i32, i32)> = (-r..=r).flat_map(|a| (-r..=r).map(move |b| (cx + a, cz + b))).collect();
    let q = Mutex::new(jobs);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(gen.column(x, z));
            });
        }
    });
    let mut sp = Space::default();
    let legs = Legs { key: true, ..Default::default() };
    let mut bad: BTreeMap<String, u32> = BTreeMap::new();
    let (mut n, mut ok, mut us, mut far) = (0u32, 0u32, 0u128, 0u32);
    // somewhere certainly outdoors: the street outside the first lot that has one
    let mut show = 0;
    for (li, l) in t.lots.iter().enumerate() {
        let from = Vec3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5);
        if !store.loaded(l.entry[0], l.entry[2]) {
            continue;
        }
        let Some(out) = sp.beside(&store, from, 3, |p| (p - from).length()) else {
            *bad.entry(format!("{}: no entry", l.arch().name)).or_default() += 1;
            continue;
        };
        for s in &l.spots {
            let name = match s.what { SpotKind::Bed(_) => "bed".to_string(), SpotKind::Bench(b) => BLOCKS[b as usize].name.to_string(), SpotKind::Seat => continue };
            if s.room == "cell" || s.room == "cells" {
                continue;
            }
            n += 1;
            let at = Vec3::from(s.at);
            let t0 = std::time::Instant::now();
            let (w, good) = sp.path(&store, out, at, 1.6, &legs, 30000);
            let dt = t0.elapsed().as_micros();
            us += dt;
            far += (dt > 5000) as u32;
            if good {
                ok += 1;
            } else {
                *bad.entry(format!("{} / {} in {}", l.arch().name, name, s.room)).or_default() += 1;
                if show < arg(4, "0").parse::<i32>().unwrap_or(0) {
                    show += (arg(5, "").is_empty() || arg(5, "") == l.arch().name.replace(" ", "_")) as i32;
                    let end = w.last().map_or(out, |w| w.at);
                    if !arg(5, "").is_empty() && arg(5, "") != l.arch().name.replace(" ", "_") { continue; }
                    println!("lot {li} {} {}: from {out} toward {at}, stuck at {end}", l.arch().name, name);
                    let (bx, bz) = (at.x as i32 - 3, at.z as i32 - 3);
                    let col: Vec<String> = (end.y as i32 - 3..=at.y as i32 + 2).map(|y| { let s = store.get(bx, y, bz).unwrap_or(0); format!("{y}:{}/{}", BLOCKS[block::id(s) as usize].name, meta(s)) }).collect();
                    println!("   {bx} {bz}: {} | {:?}", col.join(" "), sp.spans(&store, bx >> 5, bz >> 5).map(|q| q.at(bx, bz).to_vec()));
                    for y in (out.y as i32..=at.y as i32).rev() {
                        println!("   y {y}");
                        for z in at.z as i32 - 8..=at.z as i32 + 8 {
                            let row: String = (at.x as i32 - 12..=at.x as i32 + 12)
                                .map(|x| {
                                    if (x, z) == (at.x.floor() as i32, at.z.floor() as i32) {
                                        return '@';
                                    }
                                    if (x, z) == (end.x.floor() as i32, end.z.floor() as i32) {
                                        return 'X';
                                    }
                                    let s = store.get(x, y, z).unwrap_or(0);
                                    let f = sp.spans(&store, x >> 5, z >> 5).and_then(|q| q.at(x, z).iter().find(|q| q.y as i32 == y).copied());
                                    let f = f.or_else(|| sp.spans(&store, x >> 5, z >> 5).and_then(|q| q.at(x, z).iter().find(|q| q.y as i32 == y).copied()));
                                    match fast()[block::id(s) as usize].kind { Kind::Door => 'D', Kind::Model => 'M', _ if full_opaque(s) => '#', _ if !passable(s) && f.is_none() => '%', _ => match f { Some(f) if f.flags & FURN != 0 => 'f', Some(f) if f.clear < 13 => 'c', Some(f) if f.lift > 0 => '/', Some(_) => '.', None => ' ' } }
                                })
                                .collect();
                            println!("   {row}");
                        }
                        println!();
                    }
                }
            }
        }
    }
    println!("{} ({:?}, culture {culture}): {ok}/{n} reachable, {:.0} us a path, {far} over 5 ms", s.name, s.kind, us as f64 / n.max(1) as f64);
    let mut v: Vec<_> = bad.into_iter().collect();
    v.sort_by_key(|b| std::cmp::Reverse(b.1));
    for (k, c) in v.iter().take(24) {
        println!("  {c:3} {k}");
    }
}
