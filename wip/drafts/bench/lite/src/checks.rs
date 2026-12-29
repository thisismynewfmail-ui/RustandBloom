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
pub fn speeds() { through(); }
/// Whatever of a machine goes through whoever is in it: which part of it, through what of them, and when (as the great ones are looked at, `examples/great.rs`).
pub fn through() {
    use bloom_mill::body::{Part, J};
    use glam::Vec3;
    const STEP: f32 = 0.2;
    let only: Vec<String> = std::env::args().skip(2).collect();
    for m in station::ALL.iter().filter(|m| ["husk", "last", "rasp", "harp", "saddler"].contains(&m.id) && (only.is_empty() || only.iter().any(|o| o == m.id))) {
        for o in 0..m.options.len() {
            let mut found: BTreeMap<(String, &str), Vec<f32>> = Default::default();
            for n in 0..2u64 {
                let spec = Spec { long: 6.0, house: n as u8, variant: 0 };
                let rig = m.rig(&spec);
                let (fig, mut j) = bloom_mill::check::somebody(o as u8, n * 7);
                j.has = 63; let fig = bloom_mill::body::Figure { has: 63, ..fig };
                let s = (m.score)(&rig, &spec, &j);
                for i in 0..(s.long / STEP) as usize {
                    let t = i as f32 * STEP;
                    let (_, f, who) = bloom_mill::check::moment(m, &spec, &rig, Some(&s), &fig, t);
                    for b in who.iter().take(1) {
                        let (at, has) = (|j: J| Vec3::from(b.at[j as usize].translation), |q: Part| b.has & q.bit() != 0);
                        let on = |j: J, x: f32, y: f32, z: f32| b.at[j as usize].transform_point3(Vec3::new(x, y, z));
                        let mut lines: Vec<(&str, Vec3, Vec3)> = vec![];
                        if has(Part::Torso) {
                            for o in [-0.11f32, 0.0, 0.11] { lines.push(("trunk", on(J::Seat, o, 0.0, 0.0), on(J::Chest, o, 0.08, 0.0))); }
                            lines.push(("trunk", on(J::Chest, 0.0, 0.0, -0.09), on(J::Chest, 0.0, 0.0, 0.09)));
                        }
                        if has(Part::Head) { for o in [-0.13f32, 0.13] { lines.push(("head", on(J::Head, o, -0.13, 0.0), on(J::Head, -o, 0.13, 0.0))); lines.push(("head", on(J::Head, 0.0, o, -0.13), on(J::Head, 0.0, -o, 0.13))); } }
                        for (q, name, j) in [(Part::ArmL, "arm", [J::ShoulderL, J::ElbowL, J::WristL]), (Part::ArmR, "arm", [J::ShoulderR, J::ElbowR, J::WristR]), (Part::LegL, "leg", [J::HipL, J::KneeL, J::AnkleL]), (Part::LegR, "leg", [J::HipR, J::KneeR, J::AnkleR])] {
                            if has(q) { lines.push((name, at(j[0]), at(j[1]))); lines.push((name, at(j[1]), at(j[2]))); }
                        }
                        let (lo, hi) = lines.iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), l| (a.min(l.1).min(l.2), z.max(l.1).max(l.2)));
                        let spot = |k: u32| { let v = &rig.verts[k as usize]; f.bones[v.bone as usize].transform_point3(v.p) };
                        for c in rig.idx.chunks_exact(3).chain(rig.open.chunks_exact(3)) {
                            let (a, u, w) = (spot(c[0]), spot(c[1]), spot(c[2]));
                            if a.min(u).min(w).cmpgt(hi).any() || a.max(u).max(w).cmplt(lo).any() { continue; }
                            for (name, from, to) in &lines {
                                let (way, e1, e2) = (*to - *from, u - a, w - a);
                                let n = way.cross(e2);
                                let det = e1.dot(n);
                                if det.abs() < 1e-9 { continue; }
                                let (d, k) = (*from - a, 1.0 / det);
                                let (x, r) = (d.dot(n) * k, d.cross(e1));
                                let (y, z) = (way.dot(r) * k, e2.dot(r) * k);
                                if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&z) {
                                    let v = found.entry((rig.bones[rig.verts[c[0] as usize].bone as usize].name.clone(), name)).or_default();
                                    if v.last() != Some(&t) { v.push(t); }
                                }
                            }
                        }
                    }
                }
            }
            println!("{} {}", m.id, m.options[o].id);
            let mut v: Vec<_> = found.into_iter().collect();
            v.sort_by_key(|q| std::cmp::Reverse(q.1.len()));
            for ((part, what), at) in v { println!("   {part} through their {what}: {:.1} s, {:.1} to {:.1}", at.len() as f32 * STEP * 0.5, at.iter().fold(9e9f32, |a, b| a.min(*b)), at.iter().fold(0f32, |a, b| a.max(*b))); }
        }
    }
}

/// What the tests of the table ask of every machine that has it, said at once: every deed once and in its order, a line for all that is said and none that nobody says, no two of four alike, and something on the beat.
pub fn asked() {
    use bloom_mill::score::{Deed, Voice, What};
    use bloom_mill::station::{lines, cradle};
    use std::collections::BTreeSet;
    for m in station::ALL.iter().filter(|m| ["husk", "last", "rasp", "harp", "saddler"].contains(&m.id)) {
        let mut said: BTreeSet<(String, &str)> = Default::default();
        for house in 0..2u8 {
            let spec = Spec { long: 6.0, house, variant: house };
            let rig = m.bones(&spec);
            for o in 0..=m.options.len() {
                let name = m.options.get(o).map_or("looks on", |c| c.id);
                for n in 0..40u64 {
                    let mut j = bloom_mill::check::somebody(o as u8, n).1;
                    if o == m.options.len() { j.option = 255; }
                    let s = (m.score)(&rig, &spec, &j);
                    let mut say = |t: f32, w: String| println!("{} {name}, house {house}, {n}: at {t:.2} {w}", m.id);
                    let (mut served, mut left) = (0, 0);
                    for c in &s.cues {
                        if let What::Say(who, about) = c.what { said.insert((format!("{who:?}"), about)); }
                        let What::Deed(d) = c.what else { continue };
                        if c.t > s.long + 0.001 { say(c.t, format!("{d:?} comes after the end")); }
                        match d { Deed::Serve(_) => { served += 1; if left > 0 { say(c.t, "served when it has gone".into()); } } Deed::Pass(_) | Deed::Frame(_) => left += 1, _ => {} }
                    }
                    if served != (o < m.options.len()) as i32 { say(s.long, format!("served {served} times")); }
                    if left != 1 { say(s.long, format!("it leaves {left} times")); }
                    let t = cradle::COMES + cradle::beats(27.0);
                    if n < 4 && o < m.options.len() && !s.cues.iter().any(|c| (c.t - t).abs() < 0.09 && matches!(c.what, What::Sound(..) | What::Deed(_) | What::Jolt(_) | What::Dread(_))) {
                        let v: Vec<String> = s.cues.iter().filter(|c| matches!(c.what, What::Dread(_) | What::Jolt(_)) || matches!(c.what, What::Sound(_, _, l, _) if l >= 0.55)).map(|c| format!("{:.1}", (c.t - cradle::COMES) / cradle::beats(1.0))).collect();
                        say(t, format!("nothing on beat 27; strong ones: {}", v.join(" ")));
                    }
                }
                if o < m.options.len() {
                    let of = |seed: u64| -> Vec<(i32, String)> {
                        let j = Job { option: o as u8, seed, has: 63, tall: 1.65, awake: true, fight: 0.4, ..Default::default() };
                        (m.score)(&rig, &spec, &j).cues.iter().map(|c| ((c.t * 20.0) as i32, match c.what { What::Sound(n, ..) => n.to_string(), w => format!("{w:?}") })).collect()
                    };
                    let v: Vec<_> = (0..4).map(of).collect();
                    for a in 0..4 { for b in 0..a { let same = v[a].iter().filter(|q| v[b].contains(q)).count() as f32 / v[a].len().max(1) as f32; if same > 0.90 { println!("{} {name}: {a} and {b} are the same to {:.0} in a hundred", m.id, same * 100.0); } } }
                }
            }
        }
        let there: BTreeSet<(String, &str)> = lines(m.id).iter().map(|l| (format!("{:?}", l.who), l.about)).collect();
        for a in said.iter().filter(|a| !there.contains(a)) { println!("{}: {} has nothing to say about {:?}", m.id, a.0, a.1); }
        for a in there.iter().filter(|a| !said.contains(a)) { println!("{}: nobody ever says what {} has to say about {:?}", m.id, a.0, a.1); }
        println!("{}: {} lines", m.id, lines(m.id).len());
        let _ = Voice::Victim;
    }
}
