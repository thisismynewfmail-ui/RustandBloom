//! What can be wrong with a machine: parts that hang in the air, arms that do not reach, choreography that jumps, cues that nobody hears. The same
//! questions are asked by the tests and by `mill check`.

use crate::body::{Body, Figure, WHOLE};
use crate::kit::{Id, BASE};
use crate::rig::{Frame, Pose, Rig};
use crate::score::Score;
use crate::station::{Job, Make, Now, Spec};
use glam::Vec3;

/// How everything stands at a moment, with somebody in it who is bent as it holds them.
pub fn moment(m: &Make, spec: &Spec, rig: &Rig, s: Option<&Score>, fig: &Figure, t: f32) -> (Pose, Frame, Vec<Body>) {
    let mut p = rig.still();
    (p.now, p.rate) = (t, 1.0);
    (m.habit)(rig, spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: s.map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.0, awake: 1.0, seed: 1, ..Default::default() });
    if let Some(s) = s { s.pose(&mut p, t); }
    let mut who = vec![Body::default()];
    let mut f = rig.solve(&p, &who);
    if let Some(s) = s {
        for _ in 0..4 {
            who = s.held(rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect();
            f = rig.solve(&p, &who);
        }
    }
    (p, f, who)
}

/// Solids that touch nothing they belong to: each has to rest against another of its own part, or of what its part is on.
pub fn floating(rig: &Rig) -> Vec<String> {
    let f = rig.solve(&rig.still(), &[]);
    let boxes: Vec<(Id, Vec3, Vec3)> = rig.lumps.iter().map(|l| {
        let x = f.bones[l.bone as usize];
        let (lo, hi) = crate::kit::boxed((0..8).map(|i| x.transform_point3(Vec3::new(if i & 1 == 0 { l.lo.x } else { l.hi.x }, if i & 2 == 0 { l.lo.y } else { l.hi.y }, if i & 4 == 0 { l.lo.z } else { l.hi.z }))));
        (l.bone, lo, hi)
    }).collect();
    let touch = |a: &(Id, Vec3, Vec3), b: &(Id, Vec3, Vec3)| (0..3).all(|i| a.1[i] < b.2[i] + 0.03 && b.1[i] < a.2[i] + 0.03);
    let n = boxes.len();
    let mut held: Vec<bool> = boxes.iter().map(|b| (b.0 == BASE && b.1.y < 0.05) || rig.bones[b.0 as usize].free).collect();
    loop {
        let mut more = false;
        for i in 0..n {
            if !held[i] && (0..n).any(|j| held[j] && touch(&boxes[i], &boxes[j])) { held[i] = true; more = true; }
        }
        if !more { break; }
    }
    (0..n).filter(|i| !held[*i]).map(|i| format!("something of \"{}\" hangs in the air at {:.2} ({:.2} large)", rig.bones[boxes[i].0 as usize].name, (boxes[i].1 + boxes[i].2) * 0.5, boxes[i].2 - boxes[i].1)).take(8).collect()
}

/// Everything that is wrong with a station, in words.
pub fn station(m: &Make) -> Vec<String> {
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let mut bad = floating(&rig);
    if rig.triangles() > 60_000 { bad.push(format!("{} triangles are too many", rig.triangles())); }
    if rig.w > 2048 || rig.h > 2048 { bad.push(format!("its painting is {}x{}", rig.w, rig.h)); }
    for (o, name) in m.options.iter().map(|o| o.id).enumerate() {
        for seed in 0..4u64 {
            let fig = Figure { has: [WHOLE, WHOLE, 0b001111, 0b000011][seed as usize], ..Figure::new([1.65, 1.9, 1.6, 1.75][seed as usize]) };
            let j = Job { option: o as u8, seed, has: fig.has, tall: fig.build.tall, grade: 5 - seed as u8, awake: seed != 2, cruel: seed as f32 / 3.0, fight: seed as f32 / 3.0, much: 0.5 };
            let s = (m.score)(&rig, &spec, &j);
            if !(0.5..=600.0).contains(&s.long) { bad.push(format!("{name}, {seed}: it takes {:.1} s", s.long)); }
            if s.cues.windows(2).any(|w| w[0].t > w[1].t) { bad.push(format!("{name}, {seed}: its cues are not in order (`done` was not said)")); }
            let mut last: Option<Frame> = None;
            let step = 1.0 / 30.0;
            let mut said = 0;
            for i in 0..(s.long / step) as usize {
                let t = i as f32 * step;
                let (_, f, who) = moment(m, &spec, &rig, Some(&s), &fig, t);
                if f.bones.iter().chain(&f.things).any(|x| !x.is_finite()) { bad.push(format!("{name}, {seed}: at {t:.2} something is nowhere")); break; }
                for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.06) {
                    if said < 3 { let a = &rig.arms[k]; let foot = Vec3::from(f.bones[a.foot as usize].translation); let at = f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3); bad.push(format!("{name}, {seed}: at {t:.2} arm \"{}\" stays {:.0} cm short: its foot is at {foot:.2}, its tool got to {at:.2}, and it is {:.2} long without that", a.name, short * 100.0, a.l1 + a.l2)); said += 1; }
                }
                // whoever is held by a joint is held there, and not beside it
                if said < 6 && i % 5 == 0 {
                    let mut p = rig.still();
                    s.pose(&mut p, t);
                    for (h, b) in s.held(&rig, &p, &f, &who, t).iter().zip(&who) {
                        for (jt, at, w) in &h.pins {
                            let off = b.pos(*jt).distance(*at);
                            if *w > 0.95 && off > 0.05 && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} their {jt:?} is {:.0} cm from where it is held", off * 100.0)); said += 1; }
                        }
                    }
                }
                if let Some(l) = &last {
                    for (k, a) in rig.arms.iter().enumerate() {
                        let far = (f.bones[a.tool as usize].translation - l.bones[a.tool as usize].translation).length();
                        if far > 0.75 && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} arm \"{}\" jumps {far:.1} m", rig.arms[k].name)); said += 1; }
                    }
                    for (k, (a, b)) in f.things.iter().zip(&l.things).enumerate() {
                        let far = (a.translation - b.translation).length();
                        if far > 0.75 && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} thing {k} jumps {far:.1} m")); said += 1; }
                    }
                }
                last = Some(f);
            }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    #[test]
    fn there_is_nothing_wrong_with_any_station() {
        let bad: Vec<String> = crate::station::ALL.iter().flat_map(|m| super::station(m).into_iter().map(|b| format!("{}: {b}", m.id))).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
