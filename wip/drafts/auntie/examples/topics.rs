//! Which topics are spoken of in a station's scores, and which of them have words:  topics <id>
use bloom_mill::score::What;
use bloom_mill::station::{self, Job, Mind, Spec};
use glam::Vec3;
use std::collections::BTreeMap;
fn main() {
    let id = std::env::args().nth(1).unwrap();
    let m = station::by_id(&id).unwrap();
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.bones(&spec);
    let mut said: BTreeMap<(String, &str), usize> = BTreeMap::new();
    let mut sounds: BTreeMap<&str, usize> = BTreeMap::new();
    for o in 0..m.options.len() as u8 { for seed in 0..60u64 {
        let r = |k: u64| ((seed * 7919 + k * 104729) % 97) as f32 / 96.0;
        let j = Job { option: o, seed, has: [63, 63, 63, 0b001111, 0b000011, 0b111011, 62][(seed % 7) as usize], tall: 1.5 + r(1) * 0.9, grade: 1 + (seed % 5) as u8, awake: seed % 5 != 3, cruel: r(2), fight: r(3), much: r(4), kind: (seed % 8) as u8, at: Vec3::new(0.6, 1.5, -2.0), mind: Mind { mute: r(5), ..Default::default() }, ..Default::default() };
        let s = (m.score)(&rig, &spec, &j);
        for c in &s.cues { match c.what { What::Say(w, t) => *said.entry((format!("{w:?}"), t)).or_default() += 1, What::Sound(n, ..) => *sounds.entry(n).or_default() += 1, _ => {} } }
        for h in &s.hums { *sounds.entry(h.name).or_default() += 1; }
    } }
    let lines = station::lines(&id);
    println!("{} lines", lines.len());
    for ((w, t), n) in &said { let k = lines.iter().filter(|l| format!("{:?}", l.who) == *w && l.about == *t).count(); if k == 0 { println!("NO WORDS for {w} {t:?} (said {n} times)"); } }
    for l in lines { if !said.contains_key(&(format!("{:?}", l.who), l.about)) { println!("never said: {:?} {:?}: {}", l.who, l.about, l.text); } }
    println!("sounds: {}", sounds.iter().map(|(n, k)| format!("{n} x{k}")).collect::<Vec<_>>().join(", "));
}
