
// ------------------------------------------------------------------------------------------------ what it does by itself

/// How far over the ribs stand open, at the post, at the elbow and at the cushion.
fn ajar(x: f32) -> [f32; 3] { [-x * 118.0, x * 152.0, -x * 34.0] }
/// How long it is about one thing when nobody is there.
const ACT: f32 = 24.0;

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.4, 0.8, -2.0], [1.4, 2.4, -1.2]]);
    idle::acts(rig, spec, p, n, "rattle", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "rattle", &|s| notice(s, rig));
    plate::habit(rig, p, n);
    let b = |q: &str| rig.bone(q);
    // ---- as it stands while nobody is in it: the tines back under the shell, the ribs folded, the fan shut, the weight tight on its chain
    p.slide(b("horse"), Vec3::Z * BACK);
    for (i, r) in RIBS.iter().enumerate() { let x = [-1.0f32, 1.0][i % 2]; for (q, d) in r.iter().zip(ajar(x)) { p.turn(b(q), Vec3::Y, d); } }
    p.turn(b("horn"), Vec3::X, -34.0);
    p.cords[rig.cord("hoist")].long = Some(0.0);
    // (the lead hangs below, where lead belongs; and it grows with what nobody has fetched)
    p.turn(b("wheel"), Vec3::Z, 180.0);
    let much = 0.80 + 0.50 * (n.state / 400.0).clamp(0.0, 1.0).sqrt();
    p.grow[b("lump") as usize] = Vec3::splat(much);
    if n.t.is_some() { p.grow[b("button") as usize] = Vec3::splat(GONE); }
    // ---- it is alive: the skin in its throat goes in and out, the horn gives a little with it, the light behind the skin wavers
    let s = n.seed as u64;
    let own = idle(n);
    let breath = (n.run * 1.15 + (s % 7) as f32).sin();
    p.grow[b("skin") as usize] *= Vec3::new(1.0, 1.0, 1.0 + 0.7 * breath * own);
    p.turn(b("horn"), Vec3::X, 1.1 * breath * own);
    p.turn(b("horn"), Vec3::Z, 1.6 * stir(n.run * 0.23, s ^ 3) * own);
    p.lamp[0] *= 0.86 + 0.14 * stir(n.clock * 2.1, s ^ 9);
    p.turn(b("bob"), Vec3::Y, 24.0 * stir(n.run * 0.11, s ^ 5));
    p.turn(b("drum"), Vec3::X, -(n.run * 1.4).rem_euclid(360.0));
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let mut t: [Hand; 5] = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
    let home = |i: usize| Vec3::from(TRUMPETS[i].home);
    let b = |q: &str| rig.bone(q);
    // (none of them is ever quite still)
    fn look(s: &mut Score, h: &mut Hand, at: f32, long: f32, to: Spot, p: Vec3, e: Ease) { h.t = h.t.max(at); s.point(h, Way::To(to), long * 0.7); s.to(h, Spot::At(p), long, e); }
    let up = |s: &mut Score, i: usize, t: f32, high: f32| { let q = b(TOOTH[i]); s.go(q, Dof::Long, t, 0.09, high, Ease::Out); s.go(q, Dof::Long, t + 0.11, 0.7, 0.0, Ease::Soft); s.sound(t, "arm.mill.reed", Spot::At(tooth(i).0), 0.35, 0.55 + i as f32 / TEETH as f32); };
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- it goes through its notes. One of them is not as it was yesterday
            let mid = Spot::At(tooth(TEETH / 2).0);
            for i in 0..5 { let p = home(i) + Vec3::new(-0.10, -0.12, -0.10); look(s, &mut t[i], 0.6 + 0.2 * i as f32, 0.9, mid, p, Ease::Soft); }
            let bad = s.dice.int(3, 11) as usize;
            for n in 0..TEETH { up(s, n, 2.4 + 0.30 * n as f32, if n == bad { 0.5 } else { 1.1 }); }
            let q = 2.4 + 0.30 * TEETH as f32;
            for i in 0..5 { let p = home(i) + Vec3::new(-0.16, -0.20, -0.20); let to = Spot::At(tooth(bad).0); look(s, &mut t[i], q + 0.1 * i as f32, 0.25, to, p, Ease::Snap); }
            for n in 0..3 { up(s, bad, q + 0.9 + 1.5 * n as f32, 0.6 + 0.5 * n as f32); }
            up(s, bad - 1, q + 5.4, 1.1);
            up(s, bad, q + 5.7, 1.1);
            up(s, bad + 1, q + 6.0, 1.1);
            for (i, h) in t.iter_mut().enumerate() { h.t = q + 7.4 + 0.25 * i as f32; s.home(h, 1.4); }
        }
        1 => {
            // ---- it listens to the house: every ear to another wall; and then, all of them at once, to one place far down
            let far = [[-6.0f32, 3.0, 3.0], [6.0, 2.0, 1.0], [-5.0, 0.0, -3.0], [4.0, 0.5, -5.0], [1.0, 8.0, 0.0]];
            for round in 0..2 { for i in 0..5 { let f = far[(i + round * 2) % 5]; let p = home(i) + Vec3::new(f[0], f[1] - 2.0, f[2]).normalize() * 0.16; let at = 0.5 + 2.9 * round as f32 + s.dice.range(0.0, 0.9); look(s, &mut t[i], at, 0.7, Spot::at(f), p, Ease::Stalk); } }
            let down = Spot::at([s.dice.range(-1.5, 1.5), -7.0, -7.0]);
            for i in 0..5 { let at = 8.2 + s.dice.range(0.0, 0.12); let p = home(i) + Vec3::new(0.0, -0.22, -0.26); look(s, &mut t[i], at, 0.20, down, p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, 8.4, 0.5, -12.0, Ease::Stalk);
            let n = b("nib");
            for i in 0..16 { let v = s.dice.range(6.0, 26.0) * if i % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - i as f32 / 17.0); s.go(n, Dof::RY, 9.0 + 0.11 * i as f32, 0.10, v, Ease::Line); }
            s.go(n, Dof::RY, 10.8, 0.2, 0.0, Ease::Soft);
            s.sound(9.0, "arm.mill.pen", Spot::on(n, [0.0; 3]), 0.4, 1.0);
            let low = s.dice.int(0, 2) as usize;
            for q in 0..4 { up(s, low, 9.1 + 1.3 * q as f32, 1.5 - 0.3 * q as f32); }
            s.go(b("horn"), Dof::RX, 15.0, 2.0, 0.0, Ease::Soft);
            for (i, h) in t.iter_mut().enumerate() { h.t = 15.2 + 0.6 * ((i * 3) % 5) as f32; s.home(h, 1.8); }
        }
        2 => {
            // ---- one of them is laid on its own shell, as doctors do it; and what it hears there it does not like
            let c = Vec3::new(0.70, 2.86, 0.92);
            look(s, &mut t[1], 0.8, 1.6, Spot::At(c + Vec3::new(-0.1, -0.1, 0.3)), c + Vec3::new(0.10, 0.10, -0.30), Ease::Stalk);
            look(s, &mut t[1], 2.6, 0.7, Spot::At(c + Vec3::new(-0.1, -0.1, 0.3)), c + Vec3::new(0.03, 0.03, -0.10), Ease::Soft);
            for (i, at) in [(0usize, 3.6f32), (4, 4.0), (2, 4.5), (3, 4.7)] { let p = home(i) + Vec3::new(0.10 * -home(i).x.signum(), 0.06, 0.06); look(s, &mut t[i], at, 0.8, Spot::At(c), p, Ease::Stalk); }
            let q = 7.4 + s.dice.range(0.0, 1.0);
            look(s, &mut t[1], q, 0.16, Spot::At(c), c + Vec3::new(0.24, 0.16, -0.55), Ease::Snap);
            for (i, d) in [(0usize, 0.10f32), (4, 0.16), (2, 0.22), (3, 0.13)] { let p = home(i) + Vec3::new(0.0, 0.08, -0.14); look(s, &mut t[i], q + d, 0.18, Spot::At(c), p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, q + 0.05, 0.25, 14.0, Ease::Snap);
            s.go(b("horn"), Dof::RX, q + 2.5, 1.8, 0.0, Ease::Soft);
            // once more, to be sure; and nobody says anything about it
            look(s, &mut t[1], q + 2.6, 1.3, Spot::At(c), c + Vec3::new(0.05, 0.05, -0.12), Ease::Stalk);
            for (n, i) in [1usize, 0, 4, 2, 3].into_iter().enumerate() { t[i].t = t[i].t.max(q + 6.2 + 0.5 * n as f32); s.home(&mut t[i], 1.6); }
        }
        3 => {
            // ---- one of them has something in it. It is a button; it has been in there for years
            let q = b("button");
            let p = Vec3::new(0.86, 1.36, -0.12);
            look(s, &mut t[3], 0.6, 0.9, Spot::At(p - Vec3::Y * 2.0), p, Ease::Soft);
            for n in 0..3 { let at = 1.8 + 1.3 * n as f32; s.shake(&Hand { t: at, ..t[3] }, 0.55, 0.030, 9.0); s.sound(at, "arm.mill.zing", Spot::At(p), 0.25, 1.1); }
            look(s, &mut t[3], 5.6, 0.35, Spot::At(p - Vec3::Y * 2.0), p + Vec3::Y * 0.22, Ease::Out);
            look(s, &mut t[3], 5.95, 0.12, Spot::At(p - Vec3::Y * 2.0), p - Vec3::Y * 0.02, Ease::Hit);
            // it falls, jumps, runs on its edge and lies there
            s.set(q, Dof::Size, -1.0);
            s.go(q, Dof::Size, 6.08, 0.02, 0.0, Ease::Line);
            let floor = Vec3::new(0.0, 0.050, -1.2);
            s.rides(rig, q, 0.0, 0.0, Spot::At(p - Vec3::Y * 0.1), Quat::from_rotation_z(1.2), Ease::Line, [0.0; 3]);
            let a = Vec3::new(p.x - 0.03, floor.y, p.z - 0.04);
            let e = s.rides(rig, q, 6.10, 0.50, Spot::At(a), Quat::from_rotation_x(0.4), Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.coin", Spot::At(a), 0.5, 1.4);
            let e = s.rides(rig, q, e, 0.32, Spot::At(a + Vec3::new(-0.10, 0.0, -0.10)), Quat::from_rotation_z(1.5), Ease::Line, [0.0, 0.12, 0.0]);
            s.sound(e, "arm.mill.coin", Spot::At(a), 0.3, 1.5);
            let end = a + Vec3::new(-0.46, 0.0, -0.36);
            let e = s.rides(rig, q, e, 1.5, Spot::At(end + Vec3::Y * 0.018), Quat::from_rotation_y(0.8) * Quat::from_rotation_z(1.45), Ease::Out, [0.0; 3]);
            let e = s.rides(rig, q, e, 0.5, Spot::At(end), Quat::from_rotation_y(2.2), Ease::Soft, [0.0; 3]);
            for (n, i) in [3usize, 2, 1, 0, 4].into_iter().enumerate() { let p = home(i) + Vec3::new(-home(i).x * 0.12, -0.25, -0.12); let long = if i == 3 { 0.4 } else { 0.35 }; look(s, &mut t[i], 6.7 + 0.12 * n as f32, long, Spot::On(q, Vec3::ZERO), p, Ease::Snap); }
            // and then it takes it up again
            look(s, &mut t[3], e + 1.4, 1.0, Spot::On(q, Vec3::ZERO), end + Vec3::new(0.12, 0.42, 0.16), Ease::Stalk);
            look(s, &mut t[3], e + 2.6, 0.4, Spot::At(end), end + Vec3::Y * 0.035, Ease::Soft);
            s.go(q, Dof::Size, e + 3.0, 0.08, -1.0, Ease::Line);
            s.sound(e + 3.0, "arm.mill.swallow", Spot::At(end), 0.35, 1.5);
            for (n, i) in [3usize, 1, 0, 2, 4].into_iter().enumerate() { t[i].t = t[i].t.max(e + 3.4 + 0.3 * n as f32); s.home(&mut t[i], 1.5); }
        }
        4 => {
            // ---- the brake is lifted, for no reason, and the lead in the wheel swings to and fro until it hangs; all heads go with it, as at a ball game
            let (w, k) = (b("wheel"), b("brake"));
            s.go(k, Dof::RZ, 0.8, 0.3, -7.0, Ease::Snap);
            s.sound(0.85, "arm.mill.toggle", Spot::on(k, [0.0; 3]), 0.4, 1.0);
            let (mut a, mut q) = (s.dice.range(80.0, 125.0) * s.dice.sign(), 1.3);
            let hub = Vec3::from(WHEEL);
            let mut n = 0;
            while a.abs() > 3.0 {
                let one = if n == 0 { 1.9 } else { 1.35 + 0.35 * (a.abs() / 120.0) };
                s.go(w, Dof::RZ, q, one, a, Ease::Soft);
                let g = (a - 90.0).to_radians();
                let c = Spot::At(hub + Vec3::new(g.cos(), g.sin(), 0.0) * RIM);
                for i in 0..5 { let p = home(i) + Vec3::new(-0.10 + g.cos() * 0.10, -0.10, -0.06); look(s, &mut t[i], q + 0.10 + 0.05 * i as f32, one * 0.8, c, p, Ease::Soft); }
                s.sound(q + one * 0.5, "arm.mill.lean", Spot::At(hub), 0.35 * (a.abs() / 120.0).min(1.0), 0.8);
                q += one;
                a *= -0.72;
                n += 1;
            }
            s.go(w, Dof::RZ, q, 1.2, 0.0, Ease::Soft);
            s.go(k, Dof::RZ, q + 1.0, 0.25, 0.0, Ease::Hit);
            for (i, h) in t.iter_mut().enumerate() { h.t = h.t.max(q + 1.2 + 0.3 * i as f32); s.home(h, 1.5); }
        }
        _ => {
            // ---- it falls asleep: one ear after another sinks, the horn hangs; and then there was something
            for (n, i) in [4usize, 1, 2, 0, 3].into_iter().enumerate() { let p = home(i) + Vec3::new(home(i).x * 0.04, -0.34 - 0.10 * (n % 2) as f32, 0.10); look(s, &mut t[i], 0.8 + 1.5 * n as f32, 3.2, Spot::At(p + Vec3::new(home(i).x * 0.1, -3.0, -0.8)), p, Ease::Soft); }
            s.go(b("horn"), Dof::RX, 2.0, 7.0, -17.0, Ease::Soft);
            s.sound(6.5, "arm.mill.breath", Spot::on(b("horn"), [0.0, 0.0, -0.8]), 0.3, 0.7);
            let q = 14.5 + s.dice.range(0.0, 2.0);
            let you = Spot::On(b("you"), Vec3::ZERO);
            up(s, s.dice.clone().below(TEETH), q - 0.15, 1.8);
            for i in 0..5 { let p = home(i) + Vec3::new(0.0, 0.14, -0.10); look(s, &mut t[i], q + 0.03 * i as f32, 0.16, you, p, Ease::Snap); }
            s.go(b("horn"), Dof::RX, q + 0.04, 0.30, 10.0, Ease::Snap);
            s.go(b("horn"), Dof::RX, q + 3.4, 1.8, 0.0, Ease::Soft);
            for (i, h) in t.iter_mut().enumerate() { h.t = q + 3.0 + 0.4 * i as f32; s.home(h, 1.6); }
        }
    }
}

/// Somebody has come near. All five are at them at once, each at another height; and then two of them have heard something, and go to where one has one's pockets.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let home = |i: usize| Vec3::from(TRUMPETS[i].home);
    let mut t: [Hand; 5] = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
    let lean = |i: usize, far: f32| home(i) + Vec3::new(-home(i).x * 0.10, -0.12, -0.55 * far);
    for i in 0..5 { t[i].t = 0.05 + 0.07 * i as f32; s.point(&t[i], Way::To(on([0.0, 0.0, 0.0])), 0.15); s.to(&mut t[i], Spot::At(lean(i, 0.6)), 0.24, Ease::Snap); }
    s.heeds(rig.bone("horn"), 0.2, 0.8, Some(on([0.0; 3])), 24.0, 0.0);
    // ---- heart, breath, coat
    for (n, y) in [-0.30f32, -0.55, 0.05].into_iter().enumerate() { let i = [0usize, 3, 4][n]; t[i].t = 1.1 + 0.4 * n as f32; s.point(&t[i], Way::To(on([0.0, y, 0.0])), 0.3); s.to(&mut t[i], Spot::At(lean(i, 0.8)), 0.6, Ease::Stalk); }
    // ---- there: something small, of metal. And its tooth stands up
    let n = s.dice.int(8, 13) as usize;
    let q = rig.bone(TOOTH[n]);
    let t0 = 3.2;
    let side = s.dice.sign() * 0.22;
    for i in 0..5 { t[i].t = t[i].t.max(t0 + 0.04 * i as f32); s.point(&t[i], Way::To(on([side, -0.78, 0.0])), 0.15); let p = if i == 2 || i == 1 { lean(i, 1.0) + Vec3::new(0.0, -0.25, -0.05) } else { lean(i, 0.8) }; s.to(&mut t[i], Spot::At(p), 0.22, Ease::Snap); }
    for k in 0..3 { let at = t0 + 0.15 + 2.6 * k as f32; s.go(q, Dof::Long, at, 0.08, 1.7 - 0.4 * k as f32, Ease::Out); s.go(q, Dof::Long, at + 0.12, 1.5, 0.0, Ease::Soft); s.sound(at, "arm.mill.reed", Spot::At(tooth(n).0), 0.45, 0.55 + n as f32 / TEETH as f32); }
    let nib = rig.bone("nib");
    for k in 0..7 { s.go(nib, Dof::RY, t0 + 0.4 + 0.12 * k as f32, 0.11, 20.0 * 0.7f32.powi(k) * if k % 2 == 0 { 1.0 } else { -1.0 }, Ease::Line); }
    s.go(nib, Dof::RY, t0 + 1.3, 0.2, 0.0, Ease::Soft);
    // ---- and from then on they know where it is: one ear stays there, whatever the others do
    let mut at = 6.5;
    while at < 25.0 {
        let i = [0usize, 1, 3, 4][s.dice.below(4)];
        t[i].t = t[i].t.max(at);
        let y = *s.dice.pick(&[0.0f32, -0.30, -0.78, -1.40]);
        s.point(&t[i], Way::To(on([s.dice.clone().range(-0.2, 0.2), y, 0.0])), 0.25);
        let p = lean(i, s.dice.clone().range(0.5, 1.0)) + Vec3::Y * s.dice.range(-0.12, 0.10);
        s.to(&mut t[i], Spot::At(p), 0.35, *s.dice.clone().pick(&[Ease::Snap, Ease::Stalk]));
        at += s.dice.range(0.9, 2.2);
    }
    s.end(27.0);
}
