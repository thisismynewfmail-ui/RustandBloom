// What of a machine goes through whom: through <id> [option=0,1..] [seeds=1] [house=0] [long=6] [kind=0]. (After the viewer of the great ones.)
use bloom_mill::body::{Body, Figure, Part, J};
use bloom_mill::check::moment;
use bloom_mill::station::{Job, Mind, Spec, ALL};
use glam::Vec3;
use std::collections::BTreeMap;
pub fn main(a: &[String]) {
    let m = ALL.iter().find(|m| m.id == a[0]).expect("there is one of that name");
    let word = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}=")).map(str::to_string));
    let n = |k: &str, d: f32| word(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let spec = Spec { long: n("long", 6.0), house: n("house", 0.0) as u8, ..Default::default() };
    let rig = m.rig(&spec);
    let options: Vec<usize> = word("option").map_or((0..m.options.len()).collect(), |v| v.split(',').filter_map(|x| x.parse().ok()).collect());
    let step = n("step", 0.1);
    for o in options {
        for seed in 1..=n("seeds", 1.0) as u64 {
            let fig = Figure::new(n("tall", 1.65));
            let mind = Mind { there: true, on: true, ..Default::default() };
            let j = Job { option: o as u8, seed, has: 63, tall: fig.build.tall, grade: 4, awake: true, much: 0.5, kind: n("kind", 0.0) as u8, place: n("place", 0.0) as u8, mind, ..Default::default() };
            let s = (m.score)(&rig, &spec, &j);
            let mut found: BTreeMap<(String, &str), Vec<f32>> = Default::default();
            for i in 0..(s.long / step) as usize {
                let t = i as f32 * step;
                let (_, f, who) = moment(m, &spec, &rig, Some(&s), &fig, t);
                let held = s.held(&rig, &rig.still(), &f, &who, t);
                let mut lines: Vec<(&str, Vec3, Vec3)> = vec![];
                for (b, h) in who.iter().zip(&held) {
                    let head = fig.head_of(h, t);
                    let of = |b: &Body, j: J, x: f32, y: f32, z: f32| -> Vec3 { b.at[j as usize].transform_point3(Vec3::new(x, y, z)).into() };
                    let on = |j: J, x: f32, y: f32, z: f32| of(b, j, x, y, z);
                    let at = |j: J| on(j, 0.0, 0.0, 0.0);
                    let has = |q: Part| b.has & q.bit() != 0;
                    if has(Part::Torso) {
                        for o in [-0.11f32, 0.0, 0.11] { lines.push(("trunk", on(J::Seat, o, 0.0, 0.0), on(J::Chest, o, 0.08, 0.0))); }
                        for (x, z) in [(0.20f32, 0.0f32), (-0.20, 0.0), (0.0, 0.20), (0.0, -0.20)] { lines.push(("skirt", on(J::Seat, x * 0.6, 0.0, z * 0.6), on(J::Seat, x, -0.38, z))); }
                    }
                    for (q, name, j) in [(Part::ArmL, "arm", [J::ShoulderL, J::ElbowL, J::WristL]), (Part::ArmR, "arm", [J::ShoulderR, J::ElbowR, J::WristR]), (Part::LegL, "leg", [J::HipL, J::KneeL, J::AnkleL]), (Part::LegR, "leg", [J::HipR, J::KneeR, J::AnkleR])] {
                        if has(q) { lines.push((name, at(j[0]), at(j[1]))); lines.push((name, at(j[1]), at(j[2]))); }
                    }
                    let hb = head.as_ref().or(if has(Part::Head) { Some(b) } else { None });
                    if let Some(hb) = hb { for o in [-0.13f32, 0.13] { lines.push(("head", of(hb, J::Head, o, -0.10, 0.0), of(hb, J::Head, -o, 0.13, 0.0))); lines.push(("head", of(hb, J::Head, 0.0, -0.08, o), of(hb, J::Head, 0.0, 0.10, -o))); lines.push(("face", of(hb, J::Head, o, 0.05, -0.15), of(hb, J::Head, -o, 0.05, -0.15))); } }
                }
                if lines.is_empty() { continue; }
                let (lo, hi) = lines.iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), l| (a.min(l.1).min(l.2), z.max(l.1).max(l.2)));
                let spot = |k: u32| { let v = &rig.verts[k as usize]; f.bones[v.bone as usize].transform_point3(v.p) };
                for c in rig.idx.chunks_exact(3) {
                    let name = &rig.bones[rig.verts[c[0] as usize].bone as usize].name;
                    if name.starts_with("cradle") { continue; }
                    let (a, u, w) = (spot(c[0]), spot(c[1]), spot(c[2]));
                    if a.min(u).min(w).cmpgt(hi).any() || a.max(u).max(w).cmplt(lo).any() { continue; }
                    for (what, from, to) in &lines {
                        let (way, e1, e2) = (*to - *from, u - a, w - a);
                        let n = way.cross(e2);
                        let det = e1.dot(n);
                        if det.abs() < 1e-9 { continue; }
                        let (d, k) = (*from - a, 1.0 / det);
                        let (x, r) = (d.dot(n) * k, d.cross(e1));
                        let (y, z) = (way.dot(r) * k, e2.dot(r) * k);
                        if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&z) { let v = found.entry((name.clone(), what)).or_default(); if v.last() != Some(&t) { v.push(t); } }
                    }
                }
            }
            println!("{} {} ({seed}):", m.id, m.options[o].id);
            let mut v: Vec<_> = found.into_iter().collect();
            v.sort_by_key(|q| std::cmp::Reverse(q.1.len()));
            for ((part, what), at) in v.iter().take(18) { println!("   {part} through their {what}: {:.1} s, {:.1} to {:.1}", at.len() as f32 * step, at[0], at[at.len() - 1]); }
        }
    }
}
/// Where the triangles are: weigh <id> [house=0] [long=6] [top=40].
pub fn weigh(a: &[String]) {
    let m = ALL.iter().find(|m| m.id == a[0]).expect("there is one of that name");
    let word = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}=")).map(str::to_string));
    let n = |k: &str, d: f32| word(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let rig = m.rig(&Spec { long: n("long", 6.0), house: n("house", 0.0) as u8, ..Default::default() });
    let mut v: BTreeMap<String, usize> = Default::default();
    for c in rig.idx.chunks_exact(3) {
        let name = &rig.bones[rig.verts[c[0] as usize].bone as usize].name;
        // (what is there several times is weighed as one: without its last figures)
        let short = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        *v.entry(short.to_string()).or_default() += 1;
    }
    let mut v: Vec<_> = v.into_iter().collect();
    v.sort_by_key(|q| std::cmp::Reverse(q.1));
    println!("{}: {} triangles, {} parts", m.id, rig.triangles(), rig.bones.len());
    for (name, k) in v.iter().take(n("top", 40.0) as usize) { println!("   {k:6}  {name}"); }
}
/// Which arm does not get where it is told to be: reach <id> [option=..] [places=0,1..|a-b] [seeds=2] [kinds=0] [house=0,1] [long=6] [far=0.05].
pub fn reach(a: &[String]) {
    let m = ALL.iter().find(|m| m.id == a[0]).expect("there is one of that name");
    let word = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}=")).map(str::to_string));
    let n = |k: &str, d: f32| word(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |k: &str, d: &str| -> Vec<usize> {
        word(k).unwrap_or_else(|| d.into()).split(',').flat_map(|x| match x.split_once('-') { Some((a, b)) => (a.parse::<usize>().unwrap()..=b.parse::<usize>().unwrap()).collect::<Vec<_>>(), None => vec![x.parse::<usize>().unwrap()] }).collect()
    };
    let all: Vec<String> = (0..m.options.len()).map(|i| i.to_string()).collect();
    let options = list("option", &all.join(","));
    let fig = Figure::new(1.65);
    let (mut runs, mut bad) = (0, 0);
    for house in list("house", "0,1") {
        let spec = Spec { long: n("long", 6.0), house: house as u8, variant: house as u8, ..Default::default() };
        let rig = m.bones(&spec);
        for o in &options { for place in list("places", "0") { for kind in list("kinds", "0") { for many in list("many", "0") { for seed in 1..=n("seeds", 1.0) as u64 {
            let mind = Mind { there: true, on: true, ..Default::default() };
            let j = Job { option: *o as u8, seed: seed + 7 * place as u64, has: 63, tall: 1.65, grade: 4, awake: true, much: 0.5, kind: kind as u8, place: place as u8, many: many as u32, at: Vec3::new(0.6, 1.5, -2.0), mind, ..Default::default() };
            let s = (m.score)(&rig, &spec, &j);
            runs += 1;
            let mut worst: BTreeMap<String, (f32, f32, f32, f32)> = Default::default();
            for i in 0..(s.long / 0.1) as usize {
                let t = i as f32 * 0.1;
                let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);
                for (k, x) in f.short.iter().enumerate() { if *x > n("far", 0.05) { let w = worst.entry(rig.arms[k].name.clone()).or_insert((0.0, 0.0, t, t)); if *x > w.0 { (w.0, w.1) = (*x, t); } w.3 = t; } }
            }
            for (arm, (far, t, from, to)) in worst { bad += 1; println!("{} {} house {house} place {place} kind {kind} many {many} ({seed}): {arm} {:.0} cm short at {t:.1} ({from:.1} to {to:.1} of {:.1})", m.id, m.options[*o].id, far * 100.0, s.long); }
        } } } } }
    }
    println!("{runs} runs, {bad} arms that do not get there");
}
