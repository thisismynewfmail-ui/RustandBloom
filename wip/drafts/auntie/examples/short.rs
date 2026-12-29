//! Everything that is wrong with one station's scores, in intervals: short arms, joints that are not where they are held, jumps.
//!   short <id> [seeds=0,1,2,3] [option=0] [cruel=]
use bloom_mill::body::{Figure, WHOLE};
use bloom_mill::check;
use bloom_mill::station::{self, Job, Spec};
use glam::Vec3;
use std::collections::HashMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let seeds: Vec<u64> = o.get("seeds").unwrap_or(&"0,1,2,3").split(',').map(|s| s.parse().unwrap()).collect();
    let opts: Vec<usize> = o.get("option").map(|s| s.split(',').map(|s| s.parse().unwrap()).collect()).unwrap_or((0..m.options.len()).collect());
    for op in opts {
        for &seed in &seeds {
            let q = seed as usize & 3;
            let fig = Figure { has: [WHOLE, WHOLE, 0b001111, 0b000011][q], ..Figure::new([1.65, 1.9, 1.6, 1.75][q]) };
            let j = Job { option: op as u8, seed, has: fig.has, tall: fig.build.tall, grade: 5 - q as u8, awake: q != 2, cruel: q as f32 / 3.0, fight: q as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), kind: (seed % 8) as u8, ..Default::default() };
            let s = (m.score)(&rig, &spec, &j);
            println!("== {} seed {seed}: {:.1} s, {} cues", m.options[op].id, s.long, s.cues.len());
            let step = 1.0 / 30.0;
            // name -> (from, to, worst)
            let mut open: HashMap<String, (f32, f32, f32)> = HashMap::new();
            let mut out: Vec<(f32, f32, f32, String)> = vec![];
            let mut last: Option<bloom_mill::rig::Frame> = None;
            for i in 0..(s.long / step) as usize {
                let t = i as f32 * step;
                let (_, f, who) = check::moment(m, &spec, &rig, Some(&s), &fig, t);
                let mut bad = |n: String, v: f32| { let e = open.entry(n.clone()).or_insert((t, t, 0.0)); if e.1 < t - 0.3 { let old = *e; *e = (t, t, v); out.push((old.0, old.1, old.2, n)); } e.1 = t; e.2 = e.2.max(v); };
                for (k, d) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.05) { bad(format!("arm {} short", rig.arms[k].name), *d); }
                if i % 3 == 0 {
                    let mut p = rig.still(); s.pose(&mut p, t);
                    for (h, b) in s.held(&rig, &p, &f, &who, t).iter().zip(&who) { for (jt, at, w) in &h.pins { let off = b.pos(*jt).distance(*at); if *w > 0.95 && off > 0.05 { bad(format!("{jt:?} off its pin"), off); } } }
                }
                if let Some(l) = &last {
                    for (k, b) in rig.bones.iter().enumerate() { let far = (f.bones[k].translation - l.bones[k].translation).length(); if far > 0.30 { bad(format!("{} jumps", b.name), far); } }
                }
                last = Some(f);
            }
            let mut v: Vec<_> = open.into_iter().map(|(n, (a, b, w))| (a, b, w, n)).chain(out).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (a, b, w, n) in v { println!("   {a:6.2} .. {b:6.2}  {w:.2}  {n}"); }
        }
    }
}
