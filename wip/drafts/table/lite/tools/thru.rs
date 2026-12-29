//! thru <station> [option|-] [who=0,1,2] [house=0] [step=0.1]: which part of a machine goes through whom, and when (after giants' great.rs); one line for a part and what of them it goes through.
use bloom_mill::body::{Figure, Part, J};
use bloom_mill::check;
use bloom_mill::squash;
use bloom_mill::station::{self, Spec};
use glam::Vec3;
use std::collections::BTreeMap;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let get = |k: &str| a.iter().find_map(|w| w.strip_prefix(k).and_then(|v| v.strip_prefix('='))).map(|v| v.to_string());
    let m = station::by_id(words[0]).expect("no such station");
    let spec = Spec { long: 6.0, house: get("house").map_or(0, |v| v.parse().unwrap()), variant: 0 };
    let rig = m.rig(&spec);
    let step: f32 = get("step").map_or(0.1, |v| v.parse().unwrap());
    let whos: Vec<u64> = get("who").unwrap_or("1".into()).split(',').map(|v| v.parse().unwrap()).collect();
    for (o, opt) in m.options.iter().enumerate() {
        if words.get(1).is_some_and(|w| *w != "-" && *w != opt.id) { continue; }
        // part, what of whom -> (who of the hundred, seconds)
        let mut found: BTreeMap<(String, usize, &'static str), Vec<(u64, f32)>> = Default::default();
        let mut places: BTreeMap<(String, usize, &'static str), (Vec3, Vec3)> = Default::default();
        for w in &whos {
            let (fig, j) = check::somebody(o as u8, *w);
            let s = (m.score)(&rig, &spec, &j);
            for i in 0..(s.long / step) as usize {
                let t = i as f32 * step;
                let (p, f, who) = check::moment(m, &spec, &rig, Some(&s), &fig, t);
                let held = s.held(&rig, &p, &f, &who, t);
                for (k, (b, h)) in who.iter().zip(&held).enumerate() {
                    if h.block > 0.0 || h.iron.is_some() || h.crush.as_ref().is_some_and(|c| c.fill > 0.01) { continue; }
                    let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
                    let (at, has) = (|j: J| Vec3::from(b.at[j as usize].translation), |q: Part| b.has & q.bit() != 0);
                    let on = |j: J, x: f32, y: f32, z: f32| b.at[j as usize].transform_point3(Vec3::new(x, y, z));
                    let mut lines: Vec<(&'static str, Vec3, Vec3)> = vec![];
                    if has(Part::Torso) {
                        for o in [-0.11f32, 0.0, 0.11] { lines.push(("trunk", on(J::Seat, o, 0.0, 0.0), on(J::Chest, o, 0.08, 0.0))); }
                    }
                    if has(Part::Head) { for o in [-0.13f32, 0.13] { lines.push(("head", on(J::Head, o, -0.13, 0.0), on(J::Head, -o, 0.13, 0.0))); lines.push(("head", on(J::Head, 0.0, o, -0.13), on(J::Head, 0.0, -o, 0.13))); } }
                    for (q, name, j) in [(Part::ArmL, "left arm", [J::ShoulderL, J::ElbowL, J::WristL]), (Part::ArmR, "right arm", [J::ShoulderR, J::ElbowR, J::WristR]), (Part::LegL, "leg", [J::HipL, J::KneeL, J::AnkleL]), (Part::LegR, "leg", [J::HipR, J::KneeR, J::AnkleR])] {
                        if has(q) { lines.push((name, at(j[0]), at(j[1]))); lines.push((name, at(j[1]), at(j[2]))); }
                        if has(q) && !q.arm() { lines.push(("shoe", at(j[2]), on(j[2], 0.0, -0.07, -0.10))); }
                    }
                    if lines.is_empty() { continue; }
                    let (lo, hi) = lines.iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), l| (a.min(l.1).min(l.2), z.max(l.1).max(l.2)));
                    let spot = |k: u32| { let v = &rig.verts[k as usize]; f.bones[v.bone as usize].transform_point3(v.p) };
                    for c in rig.idx.chunks_exact(3).chain(rig.open.chunks_exact(3)) {
                        let (a, u, w2) = (spot(c[0]), spot(c[1]), spot(c[2]));
                        if a.min(u).min(w2).cmpgt(hi).any() || a.max(u).max(w2).cmplt(lo).any() { continue; }
                        for (name, from, to) in &lines {
                            let (way, e1, e2) = (*to - *from, u - a, w2 - a);
                            let n = way.cross(e2);
                            let det = e1.dot(n);
                            if det.abs() < 1e-9 { continue; }
                            let (d, k1) = (*from - a, 1.0 / det);
                            let (x, r) = (d.dot(n) * k1, d.cross(e1));
                            let (y, z) = (way.dot(r) * k1, e2.dot(r) * k1);
                            if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&z) {
                                let bone = rig.verts[c[0] as usize].bone as usize;
                                let key = (rig.bones[bone].name.clone(), k, *name);
                                let world = *from + way * z;
                                places.entry(key.clone()).or_insert((f.bones[bone].inverse().transform_point3(world), world));
                                let v = found.entry(key).or_default();
                                if v.last() != Some(&(*w, t)) { v.push((*w, t)); }
                            }
                        }
                    }
                }
            }
        }
        let mut v: Vec<_> = found.into_iter().collect();
        v.sort_by_key(|q| std::cmp::Reverse(q.1.len()));
        println!("== {} {}", m.id, opt.id);
        for ((part, k, what), at) in v {
            let mut by: BTreeMap<u64, Vec<f32>> = Default::default();
            for (w, t) in at { by.entry(w).or_default().push(t); }
            let l: Vec<String> = by.into_iter().map(|(w, t)| format!("who {w}: {:.1} s, beats {:.1} to {:.1}", t.len() as f32 * step, (t[0] - 8.8) / 1.1, (t[t.len() - 1] - 8.8) / 1.1)).collect();
            let (a, b) = places[&(part.clone(), k, what)];
            println!("   {part} through {}{what}: {} @ first in it {a:.2}, in the room {b:.2}", if k == 0 { "their " } else { "the other's " }, l.join(" | "));
        }
    }
}
