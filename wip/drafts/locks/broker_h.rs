
// ------------------------------------------------------------------------------------------------ what it does by itself

/// How long it is about one thing when nobody is there.
const ACT: f32 = 24.0;
/// How much of the strap is out when it lies on the desk.
const SHORT: f32 = 0.86;
/// Which of its lamps is on that part.
fn light(rig: &Rig, part: &str) -> usize { let b = rig.bone(part); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }

fn habit(rig: &Rig, spec: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.3, 0.9, -1.8], [1.3, 2.3, -0.9]]);
    idle::acts(rig, spec, p, n, "broker", ACT, &|s, i| act(s, rig, i));
    idle::notices(rig, spec, p, n, "broker", &|s| notice(s, rig));
    throat::alive(rig, p, n, 0);
    let b = |q: &str| rig.bone(q);
    let (s, own) = (n.seed as u64, idle(n));
    p.cords[rig.cord("strap")].long = Some(SHORT);
    // ---- the numbers stir, a row at a time, as if somebody had come in; the balls hang and turn; the stove breathes
    for (i, r) in ROWS.iter().enumerate() {
        let gust = throat::soft((stir(n.run * 0.35 - 0.22 * i as f32, s ^ 3) - 0.15) * 2.2);
        p.turn(b(r), Vec3::X, -(0.5 + 3.4 * gust) * (0.6 + 0.4 * stir(n.run * 5.0 + i as f32, s ^ 11)));
        p.turn(b(r), Vec3::Z, 0.5 * stir(n.run * 0.8, s ^ (17 + i as u64)));
    }
    for (i, (q, _)) in BALLS.iter().enumerate() {
        p.turn(b(q), Vec3::Z, 1.3 * stir(n.run * 0.42, s ^ (31 + i as u64)));
        p.turn(b(q), Vec3::X, 1.1 * stir(n.run * 0.37, s ^ (41 + i as u64)));
        p.turn(b(q), Vec3::Y, 30.0 * stir(n.run * 0.06, s ^ (51 + i as u64)));
    }
    let breath = (n.run * 1.05).sin();
    p.grow[b("lung") as usize] *= Vec3::new(1.0 + 0.045 * breath, 1.0 - 0.03 * breath, 1.0 + 0.045 * breath);
    let fire = rig.lamps.iter().position(|l| l.bone == crate::kit::BASE && l.rgb[2] < 0.2).unwrap_or(0);
    p.lamp[fire] *= 0.80 + 0.20 * stir(n.clock * 6.0, s ^ 7) + 0.10 * breath;
    // ---- the balance is never quite even. She looks at it now and then
    let a = 1.1 * stir(n.run * 0.31, s ^ 61) * own;
    p.turn(b("beam"), Vec3::Z, a);
    let dip = ARM * a.to_radians().sin();
    p.slide(b("pan.r"), Vec3::Y * dip);
    p.slide(b("pan.l"), Vec3::Y * -dip);
    p.turn(b("poll"), Vec3::Y, 7.0 * stir(n.run * 0.21, s ^ 71) * own);
    p.turn(b("poll"), Vec3::X, (-3.0 + 3.0 * stir(n.run * 0.27, s ^ 73)) * own);
    p.slide(b("toad.eye"), Vec3::new(0.004 * stir(n.run * 0.5, s ^ 81), 0.0, 0.003 * stir(n.run * 0.44, s ^ 83)));
}

/// The balance goes down on one side: `deg` more than nought is where a thing lies in the pan on the right. It swings, and stands still.
fn dips(s: &mut Score, rig: &Rig, t: f32, deg: f32) -> f32 {
    let b = |q: &str| rig.bone(q);
    let was = -s.now(b("beam"), Dof::RZ, t);
    let mut q = t;
    for (i, v) in [1.18f32, 0.90, 1.05, 1.0].into_iter().enumerate() {
        let to = was + (deg - was) * v;
        let long = [0.22f32, 0.20, 0.20, 0.22][i];
        s.go(b("beam"), Dof::RZ, q, long, -to, Ease::Soft);
        let low = ARM * to.to_radians().sin();
        s.go(b("pan.r"), Dof::Y, q, long, -low, Ease::Soft);
        s.go(b("pan.l"), Dof::Y, q, long, low, Ease::Soft);
        q += long;
    }
    s.sound(t + 0.18, "arm.mill.poise", Spot::On(b("beam"), Vec3::ZERO), 0.35, 1.2 - 0.02 * deg.abs());
    q
}

/// One of the things it does when there is nothing to do.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
    let (mut lamp, mut take, mut glass, mut turn, mut stamp) = (hand(s, "light"), hand(s, "take"), hand(s, "glass"), hand(s, "turn"), hand(s, "stamp"));
    let b = |q: &str| rig.bone(q);
    let poll = b("poll");
    match (i * 5 + s.dice.below(2) as u64 * 3) % 6 {
        0 => {
            // ---- she goes through the numbers. One of them she turns over, and holds the lamp to it
            let a = s.dice.range(100.0f32, 150.0).to_radians();
            let r = 1.10;
            let c = Vec3::from(FAN) + Vec3::new(a.cos() * r, a.sin() * r, -0.10);
            s.go(poll, Dof::RY, 0.8, 1.2, 58.0, Ease::Soft);
            s.go(poll, Dof::RX, 0.8, 1.2, 14.0, Ease::Soft);
            glass.t = 1.0;
            s.point(&glass, Way::dir([-0.1, 0.35, 0.93]), 0.8);
            for u in 0..4 { let q = c + Vec3::new(0.32 - 0.105 * u as f32, -0.18 + 0.05 * u as f32, -0.16); s.to(&mut glass, Spot::At(q), if u == 0 { 1.4 } else { 0.55 }, Ease::Soft); s.wait(&mut glass, 0.35); s.go(b(ROWS[2]), Dof::RX, glass.t - 0.3, 0.2, -5.0, Ease::Out); s.go(b(ROWS[2]), Dof::RX, glass.t - 0.1, 0.5, 0.0, Ease::Soft); s.sound(glass.t - 0.3, "arm.mill.rustle", Spot::At(q), 0.2, 1.2); }
            lamp.t = glass.t - 1.0;
            s.point(&lamp, Way::dir([-0.55, 0.15, 0.80]), 0.8);
            s.over(&mut lamp, Spot::At(c + Vec3::new(0.52, 0.18, -0.34)), 1.4, Ease::Soft, [0.0, 0.3, -0.2]);
            s.wait(&mut glass, 2.4);
            s.wait(&mut lamp, 1.6);
            s.go(poll, Dof::RY, glass.t, 1.4, 0.0, Ease::Soft);
            s.go(poll, Dof::RX, glass.t, 1.0, -12.0, Ease::Soft);
            s.go(poll, Dof::RX, glass.t + 1.6, 1.4, 0.0, Ease::Soft);
            s.home(&mut glass, 1.5);
            s.home(&mut lamp, 1.6);
        }
        1 => {
            // ---- the toad is given its supper: nothing. It snaps all the same. Then its back is rubbed
            let toad = Vec3::from(TOAD);
            let (top, eye) = (b("toad.top"), b("toad.eye"));
            take.t = 0.8;
            s.point(&take, Way::dir([-0.1, -0.85, 0.35]), 0.7);
            s.open(&take, 0.05, 0.3, Ease::Soft);
            s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.34, -0.22)), 1.3, Ease::Soft);
            s.go(top, Dof::RX, 1.7, 0.5, 36.0, Ease::Stalk);
            s.go(eye, Dof::Z, 1.6, 0.2, -0.012, Ease::Snap);
            for u in 0..2 { s.to(&mut take, Spot::At(toad + Vec3::new(0.02, 0.27 - 0.03 * u as f32, -0.15)), 0.5, Ease::Soft); s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.33, -0.24)), 0.45, Ease::Soft); }
            let t = take.t + 0.2;
            s.go(top, Dof::RX, t, 0.09, 0.0, Ease::Hit);
            s.sound(t + 0.08, "arm.mill.snap", Spot::on(top, [0.0; 3]), 0.5, 1.1);
            s.to(&mut take, Spot::At(toad + Vec3::new(0.02, 0.46, -0.30)), 0.16, Ease::Snap);
            s.go(poll, Dof::RY, 1.0, 0.9, -46.0, Ease::Soft);
            s.go(eye, Dof::Z, t + 0.6, 0.5, 0.0, Ease::Soft);
            s.wait(&mut take, 0.7);
            for u in 0..5 { let z = if u % 2 == 0 { 0.02 } else { 0.12 }; s.to(&mut take, Spot::At(toad + Vec3::new(0.0, 0.205, z)), if u == 0 { 0.7 } else { 0.42 }, Ease::Soft); }
            s.go(eye, Dof::Y, t + 2.0, 0.8, -0.010, Ease::Soft);
            s.go(eye, Dof::Y, t + 5.0, 0.6, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, take.t, 1.2, 0.0, Ease::Soft);
            s.home(&mut take, 1.5);
        }
        2 => {
            // ---- she weighs her own breath: one pan is blown on, and goes down by as much; and she writes that in
            s.go(poll, Dof::RY, 0.8, 1.0, -34.0, Ease::Soft);
            s.go(poll, Dof::RX, 0.8, 1.0, 6.0, Ease::Soft);
            s.sound(2.2, "arm.mill.breath", Spot::On(poll, Vec3::new(0.0, 0.4, -0.2)), 0.35, 1.3);
            let t = dips(s, rig, 2.5, 3.2);
            s.go(poll, Dof::RY, t + 0.4, 0.7, 34.0, Ease::Soft);
            s.sound(t + 1.4, "arm.mill.breath", Spot::On(poll, Vec3::new(0.0, 0.4, -0.2)), 0.35, 1.4);
            let t = dips(s, rig, t + 1.7, -3.0);
            s.go(poll, Dof::RY, t + 0.4, 0.9, 0.0, Ease::Soft);
            s.go(poll, Dof::RX, t + 0.4, 0.9, 12.0, Ease::Soft);
            let t = dips(s, rig, t + 0.8, 0.0);
            s.wait(&mut stamp, t);
            // the stamp, on a line of its own: nought
            s.point(&stamp, Way::DOWN, 0.5);
            s.to(&mut stamp, Spot::at([-0.62, DESK + 0.12, 0.10]), 0.9, Ease::Soft);
            s.to(&mut stamp, Spot::at([-0.62, DESK + 0.034, 0.10]), 0.16, Ease::Hit);
            s.sound(stamp.t, "arm.mill.felt", Spot::at([-0.62, DESK, 0.10]), 0.3, 1.2);
            s.over(&mut stamp, Spot::at([-0.09, DESK + 0.16, 0.12]), 0.6, Ease::Soft, [0.0, 0.10, 0.0]);
            s.go(poll, Dof::RX, stamp.t - 0.5, 0.6, -14.0, Ease::Soft);
            s.wait(&mut stamp, 0.5);
            s.to(&mut stamp, Spot::at([-0.09, DESK + 0.060, 0.12]), 0.12, Ease::Hit);
            s.sound(stamp.t, "arm.mill.stamp", Spot::at([-0.09, DESK, 0.12]), 0.5, 1.1);
            s.to(&mut stamp, Spot::at([-0.12, DESK + 0.22, 0.12]), 0.4, Ease::Out);
            s.home(&mut stamp, 1.2);
            s.go(poll, Dof::RX, stamp.t - 0.8, 0.9, 0.0, Ease::Soft);
        }
        3 => {
            // ---- the three balls are knocked on, one after another, and she hears whether they are still hollow
            s.go(poll, Dof::RX, 0.8, 1.0, 24.0, Ease::Soft);
            turn.t = 0.8;
            s.point(&turn, Way::dir([0.25, 0.80, -0.55]), 0.9);
            s.open(&turn, 0.0, 0.3, Ease::Soft);
            for (u, n) in [0usize, 2, 1].into_iter().enumerate() {
                let (name, at) = BALLS[n];
                let c = Vec3::from(at) + Vec3::new(-0.10, -0.15, 0.06);
                s.to(&mut turn, Spot::At(c + Vec3::new(-0.08, -0.14, 0.10)), if u == 0 { 1.6 } else { 0.7 }, Ease::Soft);
                s.to(&mut turn, Spot::At(c), 0.12, Ease::Hit);
                s.sound(turn.t, "arm.mill.ring1", Spot::on(b(name), [0.0, -0.5, 0.0]), 0.5, [0.8, 1.0, 0.9][n]);
                let t = turn.t;
                for (k, v) in [5.0f32, -4.0, 3.0, -2.0, 1.0, 0.0].into_iter().enumerate() { s.go(b(name), Dof::RX, t + 0.42 * k as f32, 0.42, -v, Ease::Soft); }
                s.go(poll, Dof::RY, t, 0.5, [-14.0, 12.0, 0.0][n], Ease::Soft);
                s.to(&mut turn, Spot::At(c + Vec3::new(-0.10, -0.18, 0.12)), 0.25, Ease::Out);
                s.wait(&mut turn, 1.1);
            }
            s.home(&mut turn, 1.7);
            s.go(poll, Dof::RX, turn.t - 1.2, 1.2, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, turn.t - 1.2, 1.2, 0.0, Ease::Soft);
        }
        4 => {
            // ---- the strap goes out by itself, and feels along the belt whether there is not something after all
            let tip = b("tip");
            let c = rig.cord("strap");
            let mut t = goes_out(s, rig, 0.8, 0.9, Vec3::new(1.78, BELT[1] + 0.03, BELT[2]));
            let l = Vec3::from(LAID);
            for (x, q) in [(2.02f32, 0.06f32), (1.70, -0.09), (1.96, -0.04), (1.74, 0.08)] { t = s.go(tip, Dof::X, t, 0.6, x - l.x, Ease::Soft); s.go(tip, Dof::Z, t - 0.6, 0.6, BELT[2] + q - l.z, Ease::Soft); s.sound(t - 0.4, "arm.mill.wipe", Spot::on(tip, [0.0; 3]), 0.2, 0.8); }
            s.go(poll, Dof::RY, 1.0, 1.0, -30.0, Ease::Soft);
            // (there is dust on it. That is looked at as well)
            let t = comes_back(s, rig, t + 0.3, 1.0, Vec3::new(0.10, 0.14, -0.10));
            s.go(poll, Dof::RY, t - 0.8, 0.9, -8.0, Ease::Soft);
            s.go(poll, Dof::RX, t - 0.4, 0.7, -16.0, Ease::Soft);
            glass.t = t - 0.9;
            s.point(&glass, Way::DOWN, 0.7);
            s.to(&mut glass, Spot::at([LAID[0] - 0.02, LAID[1] + 0.38, LAID[2] - 0.04]), 1.1, Ease::Soft);
            s.wait(&mut glass, 1.6);
            s.home(&mut glass, 1.4);
            s.go(tip, Dof::RX, t + 1.4, 0.08, 9.0, Ease::Out);
            s.go(tip, Dof::RX, t + 1.48, 0.10, -6.0, Ease::Out);
            s.go(tip, Dof::RX, t + 1.60, 0.2, 0.0, Ease::Soft);
            s.sound(t + 1.45, "arm.mill.strap", Spot::on(tip, [0.0; 3]), 0.4, 1.1);
            s.fx(t + 1.45, 0.4, Fx::Dust, Spot::on(tip, [0.0; 3]), [0.0, 0.8, -0.4], 0.5);
            settles_down(s, rig, t + 1.8, 0.5);
            s.go(poll, Dof::RX, t + 1.8, 1.0, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, t + 1.8, 1.0, 0.0, Ease::Soft);
            let _ = c;
        }
        _ => {
            // ---- the curtain has moved. She looks; it hangs quite still. She looks away
            let (l, r) = (b("curtain.l"), b("curtain.r"));
            let t = 1.4;
            s.go(r, Dof::X, t, 0.5, 0.045, Ease::Stalk);
            s.go(b("glove"), Dof::Z, t + 0.3, 0.6, -0.115, Ease::Stalk);
            s.go(poll, Dof::RY, t + 1.5, 0.14, 62.0, Ease::Snap);
            s.go(b("glove"), Dof::Z, t + 1.5, 0.10, 0.0, Ease::Snap);
            s.go(r, Dof::X, t + 1.52, 0.10, 0.0, Ease::Snap);
            s.sound(t + 1.55, "arm.mill.rustle", Spot::At(SHELF.into()), 0.3, 1.0);
            turn.t = t + 2.4;
            s.point(&turn, Way::dir([-0.75, -0.05, 0.55]), 0.6);
            s.open(&turn, 0.3, 0.3, Ease::Soft);
            let c = Vec3::from(SHELF) + Vec3::new(0.02, -0.02, -0.16);
            s.to(&mut turn, Spot::At(c + Vec3::new(0.20, 0.05, -0.18)), 1.3, Ease::Stalk);
            s.to(&mut turn, Spot::At(c), 0.5, Ease::Stalk);
            s.open(&turn, 0.0, 0.15, Ease::Snap);
            s.wait(&mut turn, 0.3);
            for (q, x) in [(l, -1.0f32), (r, 1.0)] { s.go(q, Dof::X, turn.t, 0.16, x * 0.13, Ease::Snap); s.go(q, Dof::X, turn.t + 1.5, 0.5, 0.0, Ease::Soft); }
            s.to(&mut turn, Spot::At(c + Vec3::new(0.14, 0.03, -0.12)), 0.18, Ease::Out);
            s.wait(&mut turn, 1.4);
            s.home(&mut turn, 1.5);
            s.go(poll, Dof::RY, turn.t - 1.2, 1.4, -20.0, Ease::Soft);
            // and there it is again
            let t = turn.t + 1.2;
            s.go(r, Dof::X, t, 0.6, 0.040, Ease::Stalk);
            s.go(r, Dof::X, t + 1.4, 0.4, 0.0, Ease::Soft);
            s.go(poll, Dof::RY, t + 1.6, 1.2, 0.0, Ease::Soft);
        }
    }
}

/// Somebody has come near. The lens comes down before her eye, the lamp round to their face; one of the pans sinks a little, as if they lay in it; and the tongs are held out, open: well? What
/// have we got?
fn notice(s: &mut Score, rig: &Rig) {
    let you = rig.bone("you");
    let on = |p: P3| Spot::On(you, p.into());
    let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
    let (mut lamp, mut take, mut glass, mut turn, mut stamp) = (hand(s, "light"), hand(s, "take"), hand(s, "glass"), hand(s, "turn"), hand(s, "stamp"));
    s.heeds(rig.bone("poll"), 0.05, 0.35, Some(on([0.0; 3])), 46.0, 8.0);
    glass.t = 0.35;
    s.point(&glass, Way::dir([0.10, -1.0, 0.0]), 0.5);
    s.to(&mut glass, Spot::at([-0.09, 1.66, 0.26]), 0.8, Ease::Stalk);
    lamp.t = 0.5;
    s.point(&lamp, Way::To(on([0.0, -0.05, 0.0])), 0.6);
    s.to(&mut lamp, Spot::at([0.56, 2.02, -0.42]), 0.9, Ease::Stalk);
    dips(s, rig, 1.6, 5.0);
    take.t = 2.2;
    s.point(&take, Way::To(on([0.1, -0.55, 0.0])), 0.7);
    s.open(&take, 0.9, 0.5, Ease::Soft);
    s.to(&mut take, Spot::at([0.34, 1.30, -0.52]), 1.1, Ease::Stalk);
    stamp.t = 2.8;
    s.point(&stamp, Way::DOWN, 0.4);
    s.to(&mut stamp, Spot::at([-0.62, DESK + 0.12, 0.10]), 0.8, Ease::Soft);
    // ---- they are gone over, from the hat to the shoes, with the lens; it stops where there is something
    let mut t = 3.6;
    for y in [-0.10f32, -0.75, -0.40, -0.80] { s.point(&Hand { t, ..lamp }, Way::To(on([s.dice.clone().range(-0.2, 0.2), y, 0.0])), 0.4); t += s.dice.range(0.8, 1.4); }
    s.wait(&mut take, 1.0);
    // open and shut, twice
    for _ in 0..2 { s.open(&take, 0.1, 0.12, Ease::Snap); s.wait(&mut take, 0.3); s.open(&take, 0.9, 0.2, Ease::Out); s.wait(&mut take, 0.5); }
    dips(s, rig, 7.4, 2.0);
    turn.t = 6.0;
    s.point(&turn, Way::To(on([-0.2, -0.75, 0.0])), 0.6);
    s.to(&mut turn, Spot::at([-0.52, 1.36, -0.40]), 1.0, Ease::Stalk);
    let mut q = take.t.max(turn.t) + 1.0;
    while q < 25.0 {
        let (h, x) = if s.dice.chance(0.5) { (&mut take, 0.34f32) } else { (&mut turn, -0.52) };
        h.t = h.t.max(q);
        let o = [x + s.dice.range(-0.06, 0.06), 1.33 + s.dice.range(-0.05, 0.05), -0.46 + s.dice.range(-0.06, 0.04)];
        s.to(h, Spot::at(o), 0.7, Ease::Soft);
        let v = s.dice.range(0.2, 1.0);
        s.open(h, v, 0.2, Ease::Snap);
        q += s.dice.range(1.2, 2.6);
    }
    s.end(28.0);
}
