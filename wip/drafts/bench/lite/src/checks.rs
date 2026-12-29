//! Every option of my machines, both houses, many seeds, all sorts of people: does anything ride on, or reach for, what is worked out only after it?
use bloom_mill::rig::{Rig, Spot, Way};
use bloom_mill::station::{self, Job, Spec};
use std::collections::BTreeMap;

pub fn every() {
    let mut bad: BTreeMap<String, (usize, f32)> = BTreeMap::new();
    for m in station::ALL.iter().filter(|m| ["husk", "last", "rasp", "harp", "saddler"].contains(&m.id)) {
        for house in 0..2u8 {
            let spec = Spec { long: 6.0, house, variant: house };
            let rig: Rig = m.rig(&spec);
            for o in 0..=m.options.len() {
                for n in 0..6u64 {
                    let mut j = bloom_mill::check::somebody(o as u8, n).1;
                    if o == m.options.len() { j.option = 255; }
                    let s = (m.score)(&rig, &spec, &j);
                    let name = m.options.get(o).map_or("looks on", |c| c.id);
                    for i in 0..(s.long * 6.0) as usize {
                        let t = i as f32 / 6.0;
                        let mut p = rig.still();
                        s.pose(&mut p, t);
                        // what a spot stands on, as far as that is a part
                        let mut things: Vec<Vec<u16>> = vec![];
                        for r in &p.things { let mut v = vec![]; for q in [r.from.0, r.to.0] { if let Spot::On(b, _) = q { v.push(b); } } things.push(v); }
                        let of = |q: Spot| -> Vec<u16> { match q { Spot::On(b, _) => vec![b], Spot::Thing(i, _) => things.get(i as usize).cloned().unwrap_or_default(), _ => vec![] } };
                        let mut say = |a: String, b: u16| { let e = bad.entry(format!("{} {name}: {a} goes by \"{}\", which comes after it", m.id, rig.bones[b as usize].name)).or_insert((0, t)); e.0 += 1; };
                        for (b, r) in &p.rides {
                            if p.grow[*b as usize].x < 0.1 { continue; }
                            for q in [r.from.0, r.to.0] { for o in of(q) { if o > *b { say(format!("\"{}\"", rig.bones[*b as usize].name), o); } } }
                        }
                        for (k, r) in p.reach.iter().enumerate() {
                            let Some(r) = r else { continue };
                            let foot = rig.arms[k].foot;
                            let w = |w: Way| match w { Way::With(b, _) => vec![b], Way::To(q) => of(q), _ => vec![] };
                            let mut v: Vec<u16> = vec![];
                            if r.mix < 1.0 { v.extend(of(r.from)); }
                            v.extend(of(r.to));
                            if r.way.2 < 1.0 { v.extend(w(r.way.0)); }
                            v.extend(w(r.way.1));
                            for o in v { if o > foot { say(format!("arm \"{}\"", rig.arms[k].name), o); } }
                        }
                    }
                }
            }
        }
    }
    if bad.is_empty() { println!("everything goes by what is there before it"); }
    for (k, (n, t)) in bad { println!("{n:5} {t:6.1}  {k}"); }
}
pub fn speeds() { println!("nothing yet"); }
