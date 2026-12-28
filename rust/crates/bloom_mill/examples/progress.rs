//! For the lead: every machine, every option, two seeds: how long it is, how much of it moves, what is done, said, felt and heard in it.
use bloom_mill::body::{Body, Figure};
use bloom_mill::rig::Frame;
use bloom_mill::score::What;
use bloom_mill::station::{self, takes, Job, Now, Sort, Spec};
fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let spec = Spec { long: 6.0, ..Default::default() };
    for m in station::ALL.iter().filter(|m| only.is_empty() || only.iter().any(|o| o == m.id)) {
        let rig = m.bones(&spec);
        let sort = match m.sort { Sort::Station => "station", Sort::Head => "head", _ => "part" };
        // ---- by itself, with nobody in it: how many parts of it are never still
        let mut p = rig.still(); let mut f = Frame::default(); let mut first: Vec<glam::Affine3A> = vec![]; let mut lives = vec![false; rig.bones.len()];
        for i in 0..24 {
            let t = i as f32 * 1.7;
            rig.still_into(&mut p); (m.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, awake: 1.0, seed: 1, ..Default::default() });
            rig.solve_parts(&p, &[], &mut f);
            if first.is_empty() { first = f.bones.clone(); }
            for (k, b) in f.bones.iter().enumerate() { if !b.abs_diff_eq(first[k], 0.004) { lives[k] = true; } }
        }
        println!("M|{}|{}|{}|{}|{}|{}|{}|{}", m.id, m.name, sort, rig.bones.len(), rig.arms.len(), lives.iter().filter(|x| **x).count(), station::lines(m.id).len(), m.options.len());
        for (o, c) in m.options.iter().enumerate() {
            let has = if c.takes & (takes::BODY | takes::TRUNK) != 0 { 63 } else if c.takes & takes::HEAD != 0 { 1 } else if c.takes & takes::LIMB != 0 { 4 } else { 0 };
            let (mut long, mut moved, mut deeds, mut says, mut hurts, mut fx, mut hums, mut diff) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![], 0.0f32);
            let mut seen: Vec<Vec<glam::Affine3A>> = vec![];
            for seed in [3u64, 11] {
                let job = Job { option: o as u8, seed, has, tall: 1.68, grade: 3, awake: true, cruel: 0.5, fight: 0.5, much: 0.5, ..Default::default() };
                let Ok(s) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (m.score)(&rig, &spec, &job))) else { println!("O|{}|{}|{}|PANIC", m.id, c.id, c.name); continue };
                let fig = Figure { has: has.max(1), ..Figure::new(1.68) };
                let (mut p, mut f, mut who) = (rig.still(), Frame::default(), vec![Body::default()]);
                let mut a: Vec<glam::Affine3A> = vec![]; let mut mv = vec![false; rig.bones.len()]; let mut shots = vec![];
                for i in 0..40 {
                    let t = s.long * i as f32 / 39.0;
                    rig.still_into(&mut p); s.pose(&mut p, t);
                    for _ in 0..if i == 0 { 3 } else { 1 } { rig.solve_parts(&p, &who, &mut f); who = s.held(&rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect(); }
                    if a.is_empty() { a = f.bones.clone(); }
                    for (k, b) in f.bones.iter().enumerate() { if !b.abs_diff_eq(a[k], 0.004) { mv[k] = true; } }
                    shots.push(f.bones.clone().into_iter().map(|b| b).collect::<Vec<_>>());
                }
                long.push(s.long); moved.push(mv.iter().filter(|x| **x).count());
                deeds.push(s.cues.iter().filter(|c| matches!(c.what, What::Deed(_))).count());
                says.push(s.cues.iter().filter(|c| matches!(c.what, What::Say(..))).count());
                hurts.push(s.cues.iter().filter(|c| matches!(c.what, What::Hurt(_) | What::Dread(_))).count());
                fx.push(s.fx.len()); hums.push(s.cues.iter().filter(|c| matches!(c.what, What::Sound(..))).count());
                seen.push(shots.into_iter().flatten().collect());
            }
            if seen.len() == 2 { let n = seen[0].len().min(seen[1].len()).max(1); diff = seen[0].iter().zip(&seen[1]).filter(|(a, b)| !a.abs_diff_eq(**b, 0.02)).count() as f32 / n as f32; }
            println!("O|{}|{}|{}|{:.0}-{:.0}|{}|{}|{}|{}|{}|{}|{:.0}", m.id, c.id, c.name, long.iter().cloned().fold(f32::MAX, f32::min), long.iter().cloned().fold(0.0, f32::max), moved.iter().max().unwrap_or(&0), deeds.iter().max().unwrap_or(&0), says.iter().max().unwrap_or(&0), hurts.iter().max().unwrap_or(&0), fx.iter().max().unwrap_or(&0), hums.iter().max().unwrap_or(&0), diff * 100.0);
        }
    }
}
