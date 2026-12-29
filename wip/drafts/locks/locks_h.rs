
// ------------------------------------------------------------------------------------------------ what it does by itself

/// How long it is about one thing when nobody is there.
const ACT: f32 = 22.0;
/// Which of its lamps is on that part.
fn light(rig: &Rig, part: &str) -> usize { let b = rig.bone(part); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.2, 0.9, -1.9], [1.2, 2.3, -1.1]]);
    idle::acts(rig, spec, p, n, "locks", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "locks", &|s| notice(s, rig));
    plate::habit(rig, p, n);
    let b = |q: &str| rig.bone(q);
    // ---- what is behind the doors is only there while they are on somebody
    if n.t.is_none() {
        for q in WINGS.into_iter().chain(["last", "seam"]) { p.grow[b(q) as usize] = Vec3::splat(GONE); }
        p.lamp[light(rig, "seam")] = 0.0;
    }
    p.cords[rig.cord("neck")].long = Some(0.18);
    let much = 0.55 + 0.75 * (n.state / 300.0).clamp(0.0, 1.0).sqrt();
    p.grow[b("heap") as usize] *= Vec3::new(1.0, much, 1.0);
    // ---- the rings are never quite at rest against each other; the light in the hole goes about; an ear turns after every step in the hall
    let (s, own) = (n.seed as u64, idle(n));
    for (i, r) in RINGS.iter().enumerate() { p.turn(b(r.name), Vec3::Z, stir(n.run * 0.16, s ^ (i as u64 * 7 + 1)) * [1.6, 2.4, 3.2][i]); }
    p.slide(b("iris"), Vec3::new(stir(n.run * 0.7, s ^ 21) * 0.022, stir(n.run * 0.6, s ^ 23) * 0.014, 0.0) * own);
    for (i, q) in ["ear.l", "ear.r"].into_iter().enumerate() {
        let x = [-1.0f32, 1.0][i];
        let twitch = throat::soft((stir(n.run * 0.9, s ^ (31 + i as u64)) - 0.45) * 5.0);
        p.turn(b(q), Vec3::Y, x * (6.0 * stir(n.run * 0.25, s ^ (41 + i as u64)) - 16.0 * twitch));
    }
    let i = light(rig, "iris");
    p.lamp[i] *= 0.88 + 0.12 * stir(n.clock * 3.0, s ^ 5);
}

/// The fingers of one of its hands play by themselves, one after another, as somebody's do who waits.
fn plays(s: &mut Score, rig: &Rig, hand: &str, t: f32, until: f32) {
    let mut t = t;
    while t < until {
        let i = s.dice.below(5);
        let (b, a) = (rig.bone(&format!("{hand}.f{i}")), rig.bone(&format!("{hand}.f{i}a")));
        let far = s.dice.range(10.0, 30.0);
        s.go(b, Dof::RX, t, 0.12, far, Ease::Out);
        s.go(a, Dof::RX, t, 0.12, -far * 0.8, Ease::Out);
        s.go(b, Dof::RX, t + 0.16, 0.16, 0.0, Ease::Soft);
        s.go(a, Dof::RX, t + 0.16, 0.16, 0.0, Ease::Soft);
        t += s.dice.range(0.16, 0.40);
    }
}
/// One of the rings goes round to there, tooth by tooth, and is heard doing it. Says when it stands.
fn ring(s: &mut Score, rig: &Rig, i: usize, t: f32, long: f32, to: f32) -> f32 {
    let b = rig.bone(RINGS[i].name);
    let was = s.now(b, Dof::RZ, t);
    let n = ((to - was).abs() / 12.0).round().clamp(1.0, 14.0);
    for q in 0..n as i32 { s.sound(t + long * (q as f32 + 0.35) / n, "arm.mill.pawl", Spot::on(b, [0.0, -RINGS[i].r, 0.0]), 0.28, [1.0, 1.25, 1.5][i]); }
    if i == 0 {
        s.go(rig.bone("pinion"), Dof::RZ, t, long, -(to - was) * RINGS[0].r / 0.082, Ease::Notch(n as u8));
        for q in 0..n as i32 { let q = t + long * q as f32 / n; s.go(rig.bone("pawl"), Dof::RZ, q, long / n * 0.3, 14.0, Ease::Out); s.go(rig.bone("pawl"), Dof::RZ, q + long / n * 0.35, long / n * 0.2, 0.0, Ease::Hit); }
    }
    s.go(b, Dof::RZ, t, long, to, Ease::Notch(n as u8))
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r, mut disc, mut lamp) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")), s.hand(rig.arm("disc")), s.hand(rig.arm("lamp")));
    let b = |q: &str| rig.bone(q);
    let face = b("face");
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- it plays with its own rings, as others do with a coin: each goes round to a place, and it listens whether it is the place
            let mut t = 0.8;
            for q in 0..6 {
                let i = [0usize, 2, 1, 0, 1, 2][q];
                let to = s.dice.range(24.0, 74.0) * s.dice.sign();
                t = ring(s, rig, i, t, 1.0 + 0.4 * (q % 2) as f32, to);
                for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, t, 0.12, -x * 24.0, Ease::Snap); s.go(b(e), Dof::RY, t + 0.7, 0.4, 0.0, Ease::Soft); }
                s.lamp(light(rig, "iris"), t, 0.08, 1.7);
                s.lamp(light(rig, "iris"), t + 0.3, 0.5, 1.0);
                t += s.dice.range(0.7, 1.3);
            }
            for i in 0..3 { ring(s, rig, i, t + 0.2 * i as f32, 1.4, 0.0); }
            plays(s, rig, "l", 2.0, 8.0);
            plays(s, rig, "r", 6.0, 12.0);
        }
        1 => {
            // ---- a key is taken down, held to the light, breathed on, rubbed, and hung where it was
            let q = b(TAKEN[0].0);
            r.t = 0.8;
            s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
            s.over(&mut r, Spot::On(q, Vec3::new(0.0, 0.03, -0.10)), 1.5, Ease::Soft, [0.25, 0.0, -0.15]);
            s.to(&mut r, Spot::On(q, Vec3::new(0.0, 0.03, 0.0)), 0.3, Ease::Soft);
            s.open(&r, 0.1, 0.2, Ease::Snap);
            let hold = Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0));
            s.rides(rig, q, r.t + 0.1, 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.3);
            s.sound(r.t, "arm.mill.key", hold, 0.35, 1.2);
            let c = Vec3::new(0.52, 1.95, 0.02);
            s.point(&r, Way::dir([-0.4, 0.75, -0.3]), 0.9);
            s.to(&mut r, Spot::At(c), 1.4, Ease::Soft);
            lamp.t = 2.6;
            s.point(&lamp, Way::To(Spot::At(c + Vec3::new(-0.05, 0.10, 0.0))), 0.8);
            s.to(&mut lamp, Spot::At(c + Vec3::new(0.14, 0.55, -0.12)), 1.3, Ease::Soft);
            s.go(face, Dof::RX, 3.0, 0.8, -18.0, Ease::Soft);
            s.go(face, Dof::RY, 3.0, 0.8, -30.0, Ease::Soft);
            for d in [70.0f32, -50.0, 120.0] { s.roll(&r, d, 0.8, Ease::Soft); s.wait(&mut r, 1.0); }
            // the other hand rubs it
            l.t = r.t - 2.6;
            s.point(&l, Way::dir([0.8, 0.1, 0.2]), 0.8);
            s.over(&mut l, Spot::At(c + Vec3::new(-0.10, 0.10, -0.02)), 1.2, Ease::Soft, [0.0, 0.15, -0.35]);
            for n in 0..5 { s.to(&mut l, Spot::At(c + Vec3::new(-0.06, if n % 2 == 0 { 0.17 } else { 0.05 }, -0.02)), 0.24, Ease::Soft); s.sound(l.t, "arm.mill.wipe", Spot::At(c), 0.22, 1.3); }
            s.home(&mut l, 1.6);
            s.roll(&r, 0.0, 0.6, Ease::Soft);
            let ring0 = Spot::On(q, Vec3::ZERO);
            let _ = ring0;
            let a = TAKEN[0].1.to_radians();
            let at = Vec3::new(HUB[0] + a.cos() * (RINGS[0].r - 0.03), HUB[1] + a.sin() * (RINGS[0].r - 0.03) + 0.0, HUB[2]);
            s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
            s.over(&mut r, Spot::At(at + Vec3::new(0.02, 0.0, -0.05)), 1.4, Ease::Soft, [0.25, 0.0, -0.15]);
            s.returns(rig, q, r.t - 0.12, 0.16, Ease::Soft, [0.0; 3]);
            s.open(&r, 0.8, 0.2, Ease::Out);
            s.sound(r.t, "arm.mill.hook", Spot::At(at), 0.3, 1.5);
            s.wait(&mut r, 0.3);
            s.home(&mut r, 1.4);
            s.go(face, Dof::RX, r.t - 1.5, 0.9, 0.0, Ease::Soft);
            s.go(face, Dof::RY, r.t - 1.5, 0.9, 0.0, Ease::Soft);
            s.home(&mut lamp, 1.6);
        }
        2 => {
            // ---- it has never been able to leave it alone: a pick goes into its own keyhole, and is turned; and for a moment nobody is there
            l.t = 1.0;
            let hole = Spot::On(face, Vec3::new(0.0, 0.02, -0.04));
            s.point(&l, Way::With(face, Vec3::new(0.15, 0.10, 1.0)), 1.0);
            s.over(&mut l, Spot::On(face, Vec3::new(-0.05, 0.0, -0.30)), 1.8, Ease::Stalk, [-0.3, 0.1, -0.3]);
            s.open(&l, 0.12, 0.5, Ease::Soft);
            s.to(&mut l, Spot::On(face, Vec3::new(0.0, 0.02, -0.075)), 0.9, Ease::Stalk);
            for d in [12.0f32, -9.0, 16.0, 30.0] { s.roll(&l, d, 0.35, Ease::Soft); s.wait(&mut l, 0.55); s.sound(l.t, "arm.mill.points", hole, 0.3, 1.3); }
            s.roll(&l, 95.0, 0.5, Ease::Hit);
            s.wait(&mut l, 0.45);
            s.sound(l.t, "arm.mill.keyturn", hole, 0.5, 0.9);
            let i = light(rig, "iris");
            s.lamp(i, l.t, 0.08, 0.0);
            s.go(b("iris"), Dof::Size, l.t, 0.10, -1.0, Ease::Line);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, l.t, 0.5, x * 30.0, Ease::Soft); }
            s.go(face, Dof::RX, l.t, 0.6, -16.0, Ease::Soft);
            for q in 0..3 { ring(s, rig, q, l.t + 0.1, 1.6, [-20.0, 28.0, -36.0][q]); }
            s.wait(&mut l, 2.6);
            s.roll(&l, 0.0, 0.4, Ease::Hit);
            s.wait(&mut l, 0.4);
            s.sound(l.t, "arm.mill.keyturn", hole, 0.5, 1.1);
            s.lamp(i, l.t, 0.06, 2.0);
            s.lamp(i, l.t + 0.3, 0.6, 1.0);
            s.go(b("iris"), Dof::Size, l.t, 0.06, 0.0, Ease::Line);
            for e in ["ear.l", "ear.r"] { s.go(b(e), Dof::RY, l.t, 0.14, 0.0, Ease::Snap); }
            s.go(face, Dof::RX, l.t, 0.18, 0.0, Ease::Snap);
            for q in 0..3 { ring(s, rig, q, l.t + 0.6, 1.4, 0.0); }
            s.to(&mut l, Spot::On(face, Vec3::new(-0.10, -0.05, -0.32)), 0.25, Ease::Out);
            s.home(&mut l, 1.8);
        }
        3 => {
            // ---- it listens at its own chest of drawers. One of them is not as it was
            let own = b("own");
            disc.t = 0.8;
            let c = Vec3::new(-0.42, 0.62, 1.06);
            s.point(&disc, Way::dir([0.0, 0.0, 1.0]), 0.8);
            for (n, o) in [[0.0f32, 0.0f32], [0.22, 0.10], [0.44, -0.06], [0.80, 0.02]].into_iter().enumerate() {
                let q = c + Vec3::new(o[0], o[1], 0.0);
                s.over(&mut disc, Spot::At(q - Vec3::Z * 0.10), if n == 0 { 1.5 } else { 0.5 }, Ease::Soft, [0.0, 0.0, -0.05]);
                s.to(&mut disc, Spot::At(q - Vec3::Z * 0.005), 0.25, Ease::Soft);
                s.sound(disc.t, "arm.mill.tap", Spot::At(q), 0.2, 1.2);
                s.wait(&mut disc, 0.9);
            }
            s.go(face, Dof::RX, 1.0, 1.0, -30.0, Ease::Soft);
            s.go(face, Dof::RY, 1.0, 1.0, 18.0, Ease::Soft);
            s.go(face, Dof::RY, 5.0, 1.4, -24.0, Ease::Soft);
            let t = disc.t;
            // out it comes, all by itself; and is looked into; and is shut again with one pick
            s.go(own, Dof::Z, t, 0.10, -0.14, Ease::Snap);
            s.sound(t, "arm.mill.drawer", Spot::on(own, [0.0; 3]), 0.5, 1.1);
            s.to(&mut disc, Spot::At(c + Vec3::new(0.80, 0.25, -0.40)), 0.16, Ease::Snap);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, t, 0.1, -x * 26.0, Ease::Snap); s.go(b(e), Dof::RY, t + 1.6, 0.6, 0.0, Ease::Soft); }
            r.t = t + 0.6;
            s.point(&r, Way::dir([-0.2, -0.75, 0.4]), 0.6);
            s.open(&r, 0.25, 0.4, Ease::Soft);
            s.over(&mut r, Spot::on(own, [0.02, 0.22, -0.02]), 1.2, Ease::Stalk, [0.1, 0.1, -0.2]);
            s.to(&mut r, Spot::on(own, [0.0, 0.08, 0.0]), 0.5, Ease::Stalk);
            s.wait(&mut r, 0.8);
            s.to(&mut r, Spot::on(own, [0.02, 0.18, -0.12]), 0.4, Ease::Out);
            s.point(&r, Way::dir([0.0, -0.1, 1.0]), 0.3);
            s.to(&mut r, Spot::on(own, [0.0, 0.0, -0.085]), 0.35, Ease::Soft);
            s.go(own, Dof::Z, r.t, 0.30, 0.0, Ease::Hit);
            s.wait(&mut r, 0.3);
            s.sound(r.t, "arm.mill.drawer", Spot::on(own, [0.0; 3]), 0.45, 0.85);
            s.home(&mut r, 1.6);
            s.home(&mut disc, 1.6);
            s.go(face, Dof::RX, r.t - 1.2, 1.0, 0.0, Ease::Soft);
            s.go(face, Dof::RY, r.t - 1.2, 1.0, 0.0, Ease::Soft);
        }
        4 => {
            // ---- the picks are whetted, each on the one of the other hand; and then all ten are held up to see whether they are all there
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
                h.t = 0.7;
                s.point(h, Way::dir([-x * 0.85, 0.15, -0.25]), 0.9);
                s.open(h, 0.55, 0.6, Ease::Soft);
                s.to(h, Spot::at([x * 0.10, 1.62, -0.08]), 1.4, Ease::Soft);
            }
            s.go(face, Dof::RX, 1.0, 1.0, -26.0, Ease::Soft);
            for n in 0..9 {
                let one = s.dice.range(0.28, 0.42);
                let y = 1.62 + 0.03 * (n % 3) as f32;
                s.to(&mut l, Spot::at([-0.03, y + 0.05, -0.08]), one, Ease::Soft);
                s.to(&mut r, Spot::at([0.03, y - 0.05, -0.08]), one, Ease::Soft);
                s.sound(l.t, "arm.mill.snick", Spot::at([0.0, y, -0.08]), 0.3, 1.0 + 0.05 * n as f32);
                s.to(&mut l, Spot::at([-0.06, y - 0.05, -0.08]), one, Ease::Soft);
                s.to(&mut r, Spot::at([0.06, y + 0.05, -0.08]), one, Ease::Soft);
            }
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { s.point(h, Way::dir([-x * 0.1, 0.9, -0.35]), 0.7); s.open(h, 1.0, 0.6, Ease::Soft); s.to(h, Spot::at([x * 0.34, 1.98, -0.05]), 0.9, Ease::Soft); }
            let t = l.t;
            for n in 0..10 {
                let (hand, i) = if n < 5 { ("l", n) } else { ("r", 9 - n) };
                let q = b(&format!("{hand}.f{i}"));
                s.go(q, Dof::RX, t + 0.42 * n as f32, 0.10, -26.0, Ease::Out);
                s.go(q, Dof::RX, t + 0.42 * n as f32 + 0.14, 0.2, 0.0, Ease::Soft);
                s.sound(t + 0.42 * n as f32 + 0.05, "arm.mill.tic", Spot::on(q, [0.0; 3]), 0.0, 1.0);
                s.sound(t + 0.42 * n as f32 + 0.05, "arm.mill.points", Spot::on(q, [0.0; 3]), 0.25, 1.0 + 0.06 * n as f32);
            }
            s.go(face, Dof::RY, t, 2.1, -14.0, Ease::Line);
            s.go(face, Dof::RY, t + 2.1, 2.1, 14.0, Ease::Line);
            for h in [&mut l, &mut r] { h.t = t + 4.6; s.open(h, 0.4, 0.6, Ease::Soft); s.home(h, 1.6); }
            s.go(face, Dof::RY, t + 4.6, 0.9, 0.0, Ease::Soft);
            s.go(face, Dof::RX, t + 4.6, 0.9, 0.0, Ease::Soft);
        }
        _ => {
            // ---- it nods off: the face sinks, the light goes small; the rings run down against each other. A key falls. It has only shut its eye for a moment
            let i = light(rig, "iris");
            s.go(face, Dof::RX, 0.8, 5.0, -34.0, Ease::Soft);
            s.go(b("iris"), Dof::Size, 1.5, 5.0, -0.65, Ease::Soft);
            s.lamp(i, 1.5, 5.0, 0.25);
            for (e, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(e), Dof::RY, 2.0, 4.0, x * 26.0, Ease::Soft); }
            for q in 0..3 { s.go(b(RINGS[q].name), Dof::RZ, 2.0, 9.0, [9.0, -14.0, 18.0][q], Ease::Soft); }
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] { h.t = 1.6; s.to(h, Spot::at([x * 0.80, 1.02, 0.10]), 5.0, Ease::Soft); }
            plays(s, rig, "r", 6.0, 9.0);
            let q = b(TAKEN[4].0);
            let t = 12.6 + s.dice.range(0.0, 1.5);
            let a = TAKEN[4].1.to_radians();
            let from = Vec3::new(HUB[0] + a.cos() * RINGS[0].r, 0.94, 1.02);
            let e = s.rides(rig, q, t, 0.42, Spot::At(from), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(0.6), Ease::Drop, [0.0; 3]);
            s.sound(e, "arm.mill.key", Spot::At(from), 0.7, 1.0);
            let e = s.rides(rig, q, e, 0.20, Spot::At(from + Vec3::new(0.04, 0.0, -0.05)), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(1.2), Ease::Line, [0.0, 0.06, 0.0]);
            s.go(face, Dof::RX, t + 0.43, 0.12, 8.0, Ease::Snap);
            s.go(b("iris"), Dof::Size, t + 0.43, 0.05, 0.3, Ease::Snap);
            s.go(b("iris"), Dof::Size, t + 1.6, 0.6, 0.0, Ease::Soft);
            s.lamp(i, t + 0.43, 0.05, 2.0);
            s.lamp(i, t + 1.6, 0.8, 1.0);
            for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { s.go(b(n), Dof::RY, t + 0.42, 0.08, -x * 22.0, Ease::Snap); s.go(b(n), Dof::RY, t + 2.4, 0.8, 0.0, Ease::Soft); }
            r.t = t + 0.9;
            s.point(&r, Way::dir([-0.1, -0.95, 0.2]), 0.6);
            s.to(&mut r, Spot::At(from + Vec3::new(0.04, 0.20, -0.05)), 0.9, Ease::Stalk);
            s.to(&mut r, Spot::At(from + Vec3::new(0.04, 0.02, -0.05)), 0.3, Ease::Soft);
            let hold = Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0));
            s.rides(rig, q, r.t.max(e), 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.3);
            for n in 0..3 { s.go(b(RINGS[n].name), Dof::RZ, t + 0.8, 1.0, 0.0, Ease::Soft); }
            let at = Vec3::new(HUB[0] + a.cos() * (RINGS[0].r - 0.03), HUB[1] + a.sin() * (RINGS[0].r - 0.03), HUB[2]);
            s.point(&r, Way::dir([0.2, 0.2, 0.9]), 0.8);
            s.to(&mut r, Spot::At(at + Vec3::new(0.0, 0.0, -0.06)), 1.3, Ease::Soft);
            s.returns(rig, q, r.t - 0.10, 0.16, Ease::Soft, [0.0; 3]);
            s.wait(&mut r, 0.2);
            s.go(face, Dof::RX, r.t, 0.8, 0.0, Ease::Soft);
            s.home(&mut r, 1.3);
            l.t = l.t.max(t + 1.4);
            s.home(&mut l, 1.5);
        }
    }
}

/// Somebody has come near. The hole looks at them, and the light in it grows small, as it does when one looks into something; the disc is held out, a little to the left. The rings go round and
/// stop. It has the key to their house. It holds it up for them to see, and turns it once, in the air.
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let b = |q: &str| rig.bone(q);
    let (mut l, mut r, mut disc, mut lamp) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")), s.hand(rig.arm("disc")), s.hand(rig.arm("lamp")));
    s.heeds(b("face"), 0.05, 0.30, Some(on([0.0; 3])), 40.0, 14.0);
    s.go(b("iris"), Dof::Size, 0.1, 0.25, 0.45, Ease::Snap);
    s.go(b("iris"), Dof::Size, 0.9, 0.8, -0.30, Ease::Soft);
    s.pays(rig, rig.cord("neck"), 0.4, 1.0, 0.42, Ease::Soft);
    s.go(b("face"), Dof::Z, 0.4, 1.0, -0.20, Ease::Stalk);
    lamp.t = 0.3;
    s.point(&lamp, Way::To(on([0.0, -0.3, 0.0])), 0.5);
    s.to(&mut lamp, Spot::at([0.62, 2.62, -0.55]), 0.8, Ease::Stalk);
    disc.t = 0.9;
    s.point(&disc, Way::To(on([-0.05, -0.32, 0.0])), 0.6);
    s.to(&mut disc, Spot::at([-0.18, 1.62, -0.85]), 1.2, Ease::Stalk);
    s.wait(&mut disc, 1.0);
    // ---- there. The rings know
    let t = ring(s, rig, 0, 2.6, 1.1, -TAKEN[0].1 - 360.0 / RINGS[0].keys as f32 * 6.0);
    ring(s, rig, 1, 2.6, 0.9, 42.0);
    ring(s, rig, 2, 2.8, 0.9, -40.0);
    let t = ring(s, rig, 0, t + 0.2, 0.7, -TAKEN[0].1);
    let q = b(TAKEN[0].0);
    r.t = 2.2;
    s.point(&r, Way::dir([0.35, 0.0, 0.9]), 0.8);
    s.over(&mut r, Spot::at([HUB[0] + RINGS[0].r, HUB[1], HUB[2] - 0.14]), 1.5, Ease::Soft, [0.25, 0.0, -0.15]);
    r.t = r.t.max(t);
    s.to(&mut r, Spot::at([HUB[0] + RINGS[0].r, HUB[1], HUB[2] - 0.02]), 0.25, Ease::Soft);
    s.open(&r, 0.1, 0.2, Ease::Snap);
    s.rides(rig, q, r.t + 0.08, 0.12, Spot::On(rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.02, 0.0)), Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
    s.wait(&mut r, 0.3);
    s.sound(r.t, "arm.mill.key", Spot::On(q, Vec3::ZERO), 0.5, 1.1);
    s.point(&r, Way::To(on([0.0, -0.25, 0.0])), 0.9);
    s.over(&mut r, Spot::at([0.42, 1.72, -1.00]), 1.5, Ease::Stalk, [0.30, 0.0, -0.1]);
    s.wait(&mut r, 0.9);
    s.roll(&r, 180.0, 0.7, Ease::Hit);
    s.wait(&mut r, 0.7);
    s.sound(r.t, "arm.mill.keyturn", Spot::On(q, Vec3::ZERO), 0.6, 1.0);
    s.lamp(light(rig, "iris"), r.t, 0.06, 1.9);
    s.lamp(light(rig, "iris"), r.t + 0.3, 0.8, 1.0);
    // ---- the other hand waits, and drums a little on nothing
    l.t = 1.4;
    s.point(&l, Way::To(on([-0.2, -0.5, 0.0])), 0.7);
    s.to(&mut l, Spot::at([-0.66, 1.42, -0.62]), 1.1, Ease::Stalk);
    plays(s, rig, "l", 3.0, 26.0);
    let mut t = r.t + 1.5;
    while t < 25.0 {
        let d = s.dice.range(120.0, 240.0);
        s.roll(&Hand { t, ..r }, d, 0.5, Ease::Soft);
        let c = [0.42 + s.dice.range(-0.05, 0.05), 1.72 + s.dice.range(-0.05, 0.05), -1.0];
        r.t = t;
        s.to(&mut r, Spot::at(c), 0.8, Ease::Soft);
        t += s.dice.range(1.6, 3.2);
    }
    s.end(28.0);
}
