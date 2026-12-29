use bloom_mill::{body::Figure, check, rig::{Join, Frame}, station::*}; use glam::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (id, opt, seed, t0, fear) = (&a[1], &a[2], a[3].parse::<u64>().unwrap(), a[4].parse::<f32>().unwrap(), a[5].parse::<f32>().unwrap());
    let m = by_id(id).unwrap(); let rig = m.rig(&Spec::default()); let fig = Figure::new(1.65);
    let mind = Mind { there: true, on: true, size: Vec3::splat(0.4), class: 1, fear, ..Default::default() };
    let mut now0 = Now { rate: 1.0, awake: 1.0, seed: 1, eyes: Some(Vec3::new(0.3, 1.6, -2.0)), state: std::env::var("STATE").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0), ..Default::default() }; now0.heads[0] = mind;
    now0.clocks = Clocks { near: 5.0, stare: -99.0, lost: -99.0, empty: -99.0, night: std::env::var("NIGHT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0), rain: 0.0 };
    let j = Job { option: m.option(opt).unwrap(), seed, has: 1, tall: 1.65, grade: 4, awake: true, much: 0.9, at: Vec3::new(1.0 - 0.4 * seed as f32, 1.2, -2.0), mind, ..Default::default() };
    let s = (m.score)(&rig, &Spec::default(), &j);
    for i in -4..6 { let t = t0 + i as f32 / 60.0;
        let mut now = now0; (now.clock, now.run, now.t) = (100.0 + t, 100.0 + t, Some(t)); throat::meanwhile(&mut now, m, &s, &j);
        let mut p = rig.still(); (p.now, p.rate) = (t, 1.0); (m.habit)(&rig, &Spec::default(), &mut p, &now); throat::by_degrees(&mut p, &rig, &Spec::default(), m, &now, &s, &j); s.pose(&mut p, t);
        let mut who = vec![]; let mut f: Frame = rig.solve(&p, &who);
        for _ in 0..3 { let held = s.held(&rig, &p, &f, &who, t); who = check::company(&rig, &f, &held, &|_| fig.clone(), (&fig, Some(check::before(m))), t); f = rig.solve(&p, &who); }
        if let Ok(arm) = std::env::var("ARM") { let a = &rig.arms[rig.arm(&arm)]; let at = |b: u16| { let v = Vec3::from(f.bones[b as usize].translation); format!("({:.2} {:.2} {:.2})", v.x, v.y, v.z) }; let foot = f.bones[a.foot as usize]; let w = foot.inverse().transform_point3(f.bones[a.wrist as usize].translation.into()); println!("{t:.3} shoulder {} elbow {} wrist {} tip {:.2} roll {:.0} short {:.2}; off the axis {:.2}; rest {}; flat side {:.2} way {:.2}", at(a.upper), at(a.fore), at(a.wrist), f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3), p.reach[rig.arm(&arm)].as_ref().map_or(0.0, |r| r.roll), f.short[rig.arm(&arm)], w.x.hypot(w.z), at(rig.bone(if arm.ends_with("left") { "rest.left" } else { "rest.right" })), f.bones[a.tool as usize].transform_vector3(Vec3::NEG_Z), f.bones[a.tool as usize].transform_vector3(Vec3::NEG_Y)); continue; }
        for (k, jn) in rig.joins.iter().enumerate() { if let Join::Cord(c) = jn { let name = &rig.bones[c.links[0] as usize].name; if !name.contains(a.get(6).map_or("lead0", |v| v)) { continue; }
            let end = |e: &(u16, Vec3, Vec3)| { let b = f.bones[e.0 as usize]; (b.transform_point3(e.1), b.transform_vector3(e.2).normalize()) };
            let ((pa, da), (pb, db)) = (end(&c.a), end(&c.b)); let gap = pb - pa;
            let run = |h: f32| { let (u, v) = (da * h, db * h); let (d0, d1, d2) = (u, gap + v - u, -v); let n = 200; (0..n).map(|i| { let t = (i as f32 + 0.5) / n as f32; let s = 1.0 - t; (d0 * (s * s) + d1 * (2.0 * s * t) + d2 * (t * t)).length() / n as f32 }).sum::<f32>() * 3.0 };
            let list: Vec<String> = (0..12).map(|i| format!("{:.2}", run(c.long * 0.12 * i as f32) - c.long)).collect();
            println!("{t:.3} {name}: gap {:.2} b {:.2} db {:.2} h {:.3} (length off by {:.3}); off for h = 0, .12 .. of its length: {}", gap.length(), pb, db, f.bows[k], run(f.bows[k]) - c.long, list.join(" "));
        } }
    }
}
