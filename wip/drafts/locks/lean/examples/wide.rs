// every option, both houses, all variants, many seeds, with whatever people may have with them, of whatever size, and whoever they are: wide <seeds> <station> ..
use bloom_mill::body::Figure;
use bloom_mill::check::moment;
use bloom_mill::score::{Deed, What};
use bloom_mill::station::{self, from, sort, takes, Job, Spec, Thing, COMMON, THINGS};
use glam::Vec3;
struct D(u64);
impl D {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, k: usize) -> usize { (self.n() >> 11) as usize % k }
    fn f(&mut self) -> f32 { (self.n() >> 40) as f32 / 16777216.0 }
}
const REAL: &[([f32; 3], f32, u8)] = &[
    ([0.01, 0.28, 0.01], 0.01, sort::TRINKET), ([0.02, 0.32, 0.02], 0.05, sort::TRINKET), ([0.05, 0.52, 0.02], 0.3, sort::WEAPON), ([0.10, 0.02, 0.10], 0.4, sort::MONEY), ([0.20, 0.04, 0.18], 0.1, sort::TRINKET),
    ([0.42, 0.22, 0.42], 0.3, sort::CLOTH), ([0.50, 0.10, 0.40], 1.2, sort::CLOTH), ([0.30, 0.02, 0.22], 0.02, sort::PAPER), ([0.12, 1.45, 0.12], 2.5, sort::TOOL), ([0.33, 0.36, 0.30], 1.0, sort::STUFF), ([0.22, 0.30, 0.24], 5.0, sort::SOMEBODY),
    ([0.02, 0.02, 0.02], 0.001, sort::TRINKET), ([0.45, 0.30, 0.55], 20.0, sort::STUFF),
];
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seeds: u64 = a[0].parse().unwrap();
    for id in &a[1..] {
        let m = station::by_id(id).unwrap();
        let (mut bad, mut runs, mut longest) = (vec![], 0, (0.0f32, String::new()));
        for house in 0..2u8 { for variant in 0..3u8 {
            let spec = Spec { long: 6.0, house, variant };
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate() { for seed in 0..seeds {
                let mut d = D(0x9E3779B97F4A7C15 ^ (seed * 7919 + o as u64 * 104729 + house as u64 * 31 + variant as u64 * 17 + 1));
                for _ in 0..5 { d.n(); }
                let mut things = [Thing::default(); THINGS];
                let many = [0, 1, 2, 3, 5, 8][d.below(6)];
                for q in things.iter_mut().take(many) {
                    *q = if d.below(2) == 0 { let c = COMMON[d.below(COMMON.len())]; Thing { size: c.1, mass: c.2, sort: c.3, ..Default::default() } } else { let c = REAL[d.below(REAL.len())]; Thing { size: c.0, mass: c.1, sort: c.2, ..Default::default() } };
                    q.from = d.below(13) as u8; q.dear = d.below(256) as u8; q.to = if q.sort == sort::SOMEBODY { 6 } else { [1u8, 1, 2, 3, 4, 5, 7][d.below(7)] };
                    // (now and then one of them has gone in the meantime)
                    if d.below(9) == 0 { *q = Thing::default(); }
                }
                let _ = from::NOWHERE;
                let has = [63u8, 63, 63, 63, 0b001111, 0b000011, 0b110011, 0b101111][d.below(8)];
                let tall = [1.65f32, 1.55, 1.8, 0.95, 2.3, 3.0, 1.2][d.below(7)];
                let j = Job { option: o as u8, seed: d.n(), has, tall, grade: d.below(6) as u8, awake: d.below(4) != 0, cruel: d.f(), fight: d.f(), much: d.f(), at: Vec3::new(d.f() * 2.0 - 1.0, 1.5, -2.5), things, place: d.below(8) as u8, ..Default::default() };
                let s = (m.score)(&rig, &spec, &j);
                let fig = Figure { has, ..Figure::new(tall) };
                let name = format!("{id}:{} house {house} variant {variant} seed {seed} ({many} things, {tall} m, {has:06b})", c.id);
                runs += 1;
                if let Ok(w) = std::env::var("LOOK") {
                    let w: Vec<&str> = w.split(',').collect();
                    if w[0] != c.id || w[1].parse() != Ok(house) || w[2].parse() != Ok(variant) || w[3].parse() != Ok(seed) { continue; }
                    let (mut t, to): (f32, f32) = (w[4].parse().unwrap(), w[5].parse().unwrap());
                    for (i, q) in things.iter().enumerate() { println!("{i}: {q:?}"); }
                    println!("cruel {:.2}", j.cruel);
                    for c in &s.cues { if c.t > t - 6.0 && c.t < to + 1.0 { match c.what { What::Say(..) | What::Deed(_) => println!("   {:.2} {:?}", c.t, c.what), _ => {} } } }
                    while t < to {
                        let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);
                        let arms: Vec<String> = rig.arms.iter().enumerate().map(|(k, q)| { let p = f.bones[q.tool as usize].transform_point3(Vec3::NEG_Y * q.l3); format!("{} [{:.2} {:.2} {:.2}] {:.2}", q.name, p.x, p.y, p.z, f.short[k]) }).collect();
                        let th: Vec<String> = f.things.iter().enumerate().filter(|(_, q)| q.to_scale_rotation_translation().0.x > 0.01).map(|(i, q)| format!("{i} [{:.2} {:.2} {:.2}]", q.translation.x, q.translation.y, q.translation.z)).collect();
                        if id == "broker" { let q = f.bones[rig.bone("tip") as usize]; let v = q.transform_vector3(Vec3::X); print!("tip [{:.2} {:.2} {:.2}] x to [{:.2} {:.2} {:.2}]  ", q.translation.x, q.translation.y, q.translation.z, v.x, v.y, v.z); }
                        println!("{t:.2} {} | {}", arms.iter().filter(|a| a.starts_with("take") || a.starts_with("turn")).cloned().collect::<Vec<_>>().join("  "), th.join(" "));
                        t += 0.1;
                    }
                    continue;
                }
                if s.long > longest.0 { longest = (s.long, name.clone()); }
                if s.cues.windows(2).any(|w| w[0].t > w[1].t) { bad.push(format!("{name}: cues out of order")); }
                // ---- each once, and nothing that there is not
                for (i, t) in things.iter().enumerate() {
                    let took = s.cues.iter().filter(|c| matches!(c.what, What::Deed(Deed::Take(k)) if k as usize == i)).count();
                    let outs = s.cues.iter().filter(|c| matches!(c.what, What::Deed(Deed::Out(k, _)) if k as usize == i)).count();
                    let (want_take, want_out) = if !t.there() || matches!(c.id, "listen" | "shut") { (0, 0) } else if id == "broker" { (0, 1) } else if matches!(c.id, "note" | "looked") { (2, 2) } else { (1, 1) };
                    if want_take < 2 && (took != want_take || outs != want_out) { bad.push(format!("{name}: thing {i} {t:?} is taken {took} times and goes {outs} times")); }
                    if want_take == 2 && (took > 1 || outs > 1 || took != outs) { bad.push(format!("{name}: thing {i} is taken {took} times and goes {outs} times")); }
                }
                let _ = takes::LOAD;
                let step = 1.0 / 15.0;
                let (mut last, mut said): (Option<bloom_mill::rig::Frame>, i32) = (None, 0);
                for i in 0..(s.long / step) as usize {
                    let t = i as f32 * step;
                    let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);
                    if f.bones.iter().chain(&f.things).any(|x| !x.is_finite()) { bad.push(format!("{name}: at {t:.2} something is nowhere")); break; }
                    for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.08) { if said < 2 { bad.push(format!("{name}: at {t:.2} arm {} stays {:.0} cm short", rig.arms[k].name, short * 100.0)); said += 1; } }
                    if let Some(l) = &last {
                        for (k, q) in rig.arms.iter().enumerate() { let far = (f.bones[q.tool as usize].translation - l.bones[q.tool as usize].translation).length(); if far > 1.5 && said < 2 { bad.push(format!("{name}: at {t:.2} arm {} jumps {far:.1} m", rig.arms[k].name)); said += 1; } }
                        for (k, (x, y)) in f.things.iter().zip(&l.things).enumerate() { let far = (x.translation - y.translation).length(); if far > 1.5 && said < 2 { bad.push(format!("{name}: at {t:.2} thing {k} jumps {far:.1} m")); said += 1; } }
                    }
                    last = Some(f);
                }
            } }
        } }
        println!("{id}: {runs} runs, {} things wrong; the longest takes {:.1} s: {}", bad.len(), longest.0, longest.1);
        for b in bad.iter().take(25) { println!("    {b}"); }
    }
}
