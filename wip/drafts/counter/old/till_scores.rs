
// ------------------------------------------------------------------------------------------------ what it does with it

/// The hand while a score is written: the time it has got to, and where it is.
#[derive(Clone, Copy, Debug)]
struct Palm { h: Hand }
impl Palm {
    fn goes(&mut self, s: &mut Score, a: Aim, secs: f32, e: Ease, arc: P3) {
        self.goes_to(s, Spot::At(a.tip), a, secs, e, arc);
    }
    /// The same for a place that moves by itself, which the grip goes to; `a` says how the hand lies there, as nearly as one knows.
    fn goes_to(&mut self, s: &mut Score, at: Spot, a: Aim, secs: f32, e: Ease, arc: P3) {
        s.point(&self.h, Way::Dir(a.way), secs * 0.94);
        s.roll(&self.h, a.roll, secs, Ease::Soft);
        s.over(&mut self.h, at, secs, e, arc);
    }
    fn waits(&mut self, s: &mut Score, secs: f32) {
        s.wait(&mut self.h, secs);
    }
}

/// What a score of the till has to do with.
struct Work<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Throat,
    m: Manner,
    mind: Mind,
    /// all of it so many times as long, by the dice
    k: f32,
    arm: usize,
    drawer: Id,
    coin: Id,
    loose: [Id; 5],
    drums: [Id; 5],
    fingers: [Id; 8],
    lap: Id,
}
impl<'a> Work<'a> {
    fn of(rig: &'a Rig, j: &'a Job, k: f32) -> Work<'a> {
        let mind = throat::mind(j);
        Work { rig, j, q: Throat::of(rig, 0), m: Manner::of(&mind), mind, k, arm: rig.arm("hand"), drawer: rig.bone("drawer"), coin: rig.bone("coin"), loose: COINS.map(|c| rig.bone(c)), drums: DRUMS.map(|d| rig.bone(d)), fingers: fingers(rig), lap: rig.bone("lap") }
    }
    fn secs(&self, long: f32) -> f32 {
        self.m.secs(long * self.k)
    }
    /// How somebody in that mood goes about a thing that has nothing to do with it.
    fn e(&self, own: Ease) -> Ease {
        match self.m.mood { Mood::Afraid => Ease::Snap, Mood::Cross => Ease::Hit, Mood::Quiet | Mood::Lost => Ease::Soft, _ => own }
    }
    /// Where it lies while it has nothing to do.
    fn home(&self) -> Stand {
        if self.m.omits() { open() } else { waits() }
    }
    fn user(&self, j: J, p: P3) -> Spot {
        Spot::Of(throat::user(self.rig), j, p.into())
    }
    /// The hand is the score's from now on, and begins where the habit has left it.
    fn takes_the_hand(&self, s: &mut Score) -> Palm {
        let r = waits().aim;
        s.rests(self.arm, Spot::On(self.lap, Vec3::ZERO), Way::With(self.lap, r.way));
        let p = Palm { h: s.hand(self.arm) };
        let first = self.home();
        s.roll(&p.h, first.aim.roll, 0.0, Ease::Line);
        self.holds(s, &first.shape);
        for b in self.loose.into_iter().chain([self.coin]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
        p
    }
    /// Its fingers are like that from the first.
    fn holds(&self, s: &mut Score, shape: &Shape) {
        for b in self.fingers { s.mine(b); }
        for ((b, d), v) in JOINTS.iter().zip(shape) { s.set(self.fingers[*b], *d, *v); }
    }
    /// Its fingers go there, no two at the same moment; this goes on beside whatever the hand does.
    fn shapes(&self, s: &mut Score, p: &Palm, to: &Shape, secs: f32, e: Ease) {
        self.shapes_at(s, p.h.t, to, secs, e);
    }
    fn shapes_at(&self, s: &mut Score, t: f32, to: &Shape, secs: f32, e: Ease) {
        let mut late = [0.0f32, 0.12, 0.26, 0.05];
        if s.dice.chance(0.5) { late.swap(0, 2); }
        for ((b, d), v) in JOINTS.iter().zip(to) { s.go(self.fingers[*b], *d, t + late[b / 2] * secs, secs * 0.74, *v, e); }
    }
    /// It goes back to where it lies.
    fn goes_home(&self, s: &mut Score, p: &mut Palm, secs: f32) {
        let r = waits().aim;
        let to = self.home();
        self.shapes(s, p, &to.shape, secs * 0.9, Ease::Soft);
        s.point(&p.h, Way::With(self.lap, r.way), secs * 0.94);
        s.roll(&p.h, to.aim.roll, secs, Ease::Soft);
        s.over(&mut p.h, Spot::On(self.lap, Vec3::ZERO), secs, Ease::Soft, [0.0, 0.05, 0.0]);
    }
    /// Its first finger strikes the counter where it is, so many times.
    fn knocks(&self, s: &mut Score, p: &mut Palm, times: usize, hard: f32) {
        let f = self.fingers[0];
        for _ in 0..times {
            let v = s.now(f, Dof::RX, p.h.t);
            let t = s.go(f, Dof::RX, p.h.t, 0.10, v + 26.0, Ease::Out);
            let t = s.go(f, Dof::RX, t, 0.055, v, Ease::Hit);
            s.sound(t, "arm.mill.head.knuckle", Spot::On(f, Vec3::ZERO), 0.35 * hard, s.dice.clone().range(1.25, 1.5));
            p.h.t = t + s.dice.range(0.05, 0.12);
        }
    }
    // ---- her
    fn sees(&self, s: &mut Score, t: f32, at: Spot) {
        s.sees(0, t, Some(at));
    }
    /// She leans out so far, and bows so much, and turns.
    fn leans(&self, s: &mut Score, t: f32, long: f32, out: f32, bow: f32, turn: f32, e: Ease) -> f32 {
        let far = self.m.far;
        s.go(self.q.seat, Dof::Z, t, long, -out * far, e);
        s.go(self.q.seat, Dof::RX, t, long, -bow * far, e);
        s.go(self.q.seat, Dof::RY, t, long, turn * far, e)
    }
    fn squints(&self, s: &mut Score, t: f32, until: f32, to: f32) {
        for e in 0..2 { s.lid(0, e, t, 0.02, Some(1.0)); s.lid(0, e, t + 0.03, 0.16, Some(to)); s.lid(0, e, until, 0.14, Some(1.0)); s.lid(0, e, until + 0.16, 0.02, None); }
    }
    // ---- the figures
    /// What it comes to runs up on the drums. One of them is late.
    fn runs(&self, s: &mut Score, t: f32, long: f32, v: f32) -> f32 {
        let all = (v.max(0.0) * 10.0).round().min(99_999.0) as u32;
        let late = s.dice.below(5);
        let past = s.dice.chance(0.3);
        let mut end = t;
        for (i, b) in self.drums.into_iter().enumerate() {
            let n = all / 10u32.pow(4 - i as u32) % 10;
            let steps = n + 10 * [0, 0, 1, 1, 2][i];
            if steps == 0 { continue; }
            let l = long * s.dice.range(0.72, 1.0) + if i == late { 0.28 } else { 0.0 };
            let to = steps as f32 * 36.0;
            let mut e = s.go(b, Dof::RX, t + 0.03 * i as f32, l, to + if past && i == late { 36.0 } else { 0.0 }, if steps > 14 { Ease::Out } else { Ease::Notch(steps as u8) });
            if past && i == late { e = s.go(b, Dof::RX, e + 0.09, 0.09, to, Ease::Hit); }
            s.sound(e, "arm.mill.head.drum", Spot::On(b, Vec3::ZERO), 0.35, 0.9 + 0.08 * i as f32);
            end = end.max(e);
        }
        s.hum(t, (end - t - 0.1).max(0.1), "arm.on.mill.head.clockwork", Spot::On(self.drums[2], Vec3::ZERO), 0.25, 1.2);
        end
    }
    /// All of them fall back to nought.
    fn naughts(&self, s: &mut Score, t: f32) -> f32 {
        let mut order = [0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        let mut end = t;
        for (i, o) in order.into_iter().enumerate() {
            let b = self.drums[o];
            if s.now(b, Dof::RX, t).abs() < 0.5 { continue; }
            end = end.max(s.go(b, Dof::RX, t + 0.045 * i as f32, 0.20, 0.0, Ease::Hit));
            s.sound(t + 0.045 * i as f32 + 0.17, "arm.mill.head.drum", Spot::On(b, Vec3::ZERO), 0.30, 0.8);
        }
        end
    }
    // ---- the drawer
    /// It shoots out, and goes right through her. Says when it is out.
    fn opens(&self, s: &mut Score, t: f32, far: f32) -> f32 {
        let hard = self.m.hard;
        let e = s.go(self.drawer, Dof::Z, t, 0.15, -0.34 * far, Ease::Snap);
        s.sound(t, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.75 * hard.min(1.3), 1.0);
        s.cue(t + 0.12, What::Jolt(0.03 * hard));
        s.cue(t + 0.04, What::Hurt(0.05 * hard));
        let (bow, z) = (s.now(self.q.seat, Dof::RX, t), s.now(self.q.seat, Dof::Z, t));
        let kick = s.dice.range(6.0, 9.0) * far;
        s.go(self.q.seat, Dof::RX, t + 0.03, 0.08, bow.max(0.0) + kick, Ease::Out);
        s.go(self.q.seat, Dof::Z, t + 0.03, 0.08, z.max(-0.01) + 0.015, Ease::Out);
        s.go(self.q.seat, Dof::RZ, t + 0.03, 0.08, s.dice.clone().range(-3.0, 3.0), Ease::Out);
        s.go(self.q.seat, Dof::RX, t + 0.17, 0.5, bow.min(0.0) * 0.4, Ease::Soft);
        s.go(self.q.seat, Dof::Z, t + 0.17, 0.5, z.min(0.0) * 0.4, Ease::Soft);
        s.go(self.q.seat, Dof::RZ, t + 0.17, 0.5, 0.0, Ease::Soft);
        self.q.runs(s, t, 0.5, 0.55, false);
        s.power(0, t + 0.03, 0.0, Some(1.9));
        s.power(0, t + 0.12, 0.30, Some(1.0));
        s.power(0, t + 0.45, 0.02, None);
        for e in 0..2 { s.lid(0, e, t + 0.03, 0.03, Some(1.2)); s.lid(0, e, t + 0.12, 0.05, Some(0.0)); s.lid(0, e, t + 0.24 + 0.05 * e as f32, 0.10, Some(1.0)); s.lid(0, e, t + 0.42, 0.02, None); }
        e
    }
    /// The hand hooks its front, gives it a pull, and lets it run home; it may stick half way. Says when it is shut.
    fn shuts(&self, s: &mut Score, p: &mut Palm) -> f32 {
        let f = Vec3::new(-0.06, -0.14, -1.0);
        self.shapes(s, p, &HOOKS, self.secs(0.24), Ease::Soft);
        p.goes(s, aim(Vec3::new(0.275, 0.852, -0.700), CROOK, f, Vec3::Y), self.secs(0.30), Ease::Soft, [0.0, 0.07, 0.0]);
        let t = p.h.t;
        s.sound(t, "arm.mill.head.finger", Spot::On(self.drawer, Vec3::NEG_Z * 0.33), 0.3, 0.9);
        let pull = self.secs(0.16);
        if s.dice.chance(0.13) {
            // it sticks: once more, and it is her head that jerks with it
            let e = s.go(self.drawer, Dof::Z, t, pull, -0.25, Ease::Hit);
            p.goes(s, aim(Vec3::new(0.275, 0.852, -0.610), CROOK, f, Vec3::Y), pull, Ease::Hit, [0.0; 3]);
            s.sound(e, "arm.mill.groan", Spot::On(self.drawer, Vec3::ZERO), 0.4, 1.5);
            s.go(self.q.seat, Dof::RX, e - 0.03, 0.07, -5.0, Ease::Out);
            s.go(self.q.seat, Dof::RX, e + 0.05, 0.25, 0.0, Ease::Soft);
            let w = s.dice.range(0.20, 0.45) * self.k;
            p.waits(s, w);
            s.go(self.drawer, Dof::Z, p.h.t, 0.06, -0.27, Ease::Out);
            p.goes(s, aim(Vec3::new(0.275, 0.852, -0.630), CROOK, f, Vec3::Y), 0.06, Ease::Out, [0.0; 3]);
        }
        let t = p.h.t;
        let from = s.now(self.drawer, Dof::Z, t);
        s.go(self.drawer, Dof::Z, t, pull, from * 0.42, Ease::In);
        p.goes(s, aim(Vec3::new(0.275, 0.856, -0.36 + from * 0.42), CROOK, f, Vec3::Y), pull, Ease::In, [0.0; 3]);
        let e = s.go(self.drawer, Dof::Z, p.h.t, 0.15, 0.0, Ease::Hit);
        s.sound(e - 0.03, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.6 * self.m.hard, 0.8);
        s.cue(e - 0.03, What::Jolt(0.02));
        // it goes through her this way as well
        s.go(self.q.seat, Dof::RX, e - 0.10, 0.09, -4.5, Ease::Out);
        s.go(self.q.seat, Dof::RX, e + 0.04, 0.45, 0.0, Ease::Soft);
        e
    }
    // ---- the coins
    fn puts(&self, s: &mut Score, i: usize, t: f32, long: f32, at: Vec3, e: Ease) -> f32 {
        let d = at - Vec3::from(NEST);
        let b = self.loose[i];
        s.go(b, Dof::X, t, long, d.x, if e == Ease::Drop { Ease::Line } else { e });
        s.go(b, Dof::Z, t, long, d.z, if e == Ease::Drop { Ease::Line } else { e });
        s.go(b, Dof::Y, t, long, d.y, e)
    }
    fn is_there(&self, s: &mut Score, b: Id, t: f32, on: bool) {
        s.go(b, Dof::Size, t, 0.01, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// A loose one lies there from that moment on.
    fn lies(&self, s: &mut Score, i: usize, t: f32, at: Vec3) {
        self.puts(s, i, t, 0.001, at, Ease::Line);
        self.is_there(s, self.loose[i], t, true);
    }
    /// One falls from there to there, and jumps, and spins until it lies.
    fn falls(&self, s: &mut Score, i: usize, t: f32, from: Vec3, to: Vec3, loud: f32) -> f32 {
        let b = self.loose[i];
        let high = (from.y - to.y).max(0.004);
        let fall = (2.0 * high / 9.81).sqrt().max(0.04);
        self.lies(s, i, t, from);
        let e = self.puts(s, i, t + 0.002, fall, to, Ease::Drop);
        s.sound(e, "arm.mill.head.coin", Spot::At(to), loud, s.dice.clone().range(1.0, 1.35));
        let up = (high * 0.22).min(0.03);
        let j = to - Vec3::from(NEST);
        let e2 = s.go(b, Dof::Y, e, 0.05, j.y + up, Ease::Out);
        s.go(b, Dof::Y, e2, 0.05, j.y, Ease::Drop);
        let tilt = s.dice.sign() * (6.0 + high * 90.0).min(34.0);
        s.go(b, Dof::RX, t, fall, tilt, Ease::Line);
        s.go(b, Dof::RX, e, 0.09, -tilt * 0.4, Ease::Soft);
        s.go(b, Dof::RX, e + 0.09, 0.10, 0.0, Ease::Soft);
        e + 0.12
    }
    /// The one it has between thumb and finger is let go over the gullet, and goes down ring by ring. Says when it is through.
    fn swallows(&self, s: &mut Score, t: f32) -> f32 {
        let b = self.loose[4];
        self.is_there(s, self.coin, t, false);
        self.lies(s, 4, t, MOUTH);
        let mut u = t + 0.002;
        let mut from = MOUTH;
        for (i, y) in [0.178f32, 0.146, 0.098, 0.050, 0.002].into_iter().enumerate() {
            let to = Vec3::new(NEST[0] + s.dice.range(-0.012, 0.012), TOP + y, NEST[2] + s.dice.range(-0.012, 0.012));
            let long = ((from.y - to.y) * [3.2, 1.9, 1.35, 1.1, 1.0][i]).clamp(0.045, 0.10);
            u = self.puts(s, 4, u, long, to, Ease::In);
            s.sound(u, "arm.mill.head.coin", Spot::At(to), 0.30 - 0.03 * i as f32, 1.5 - 0.13 * i as f32);
            from = to;
        }
        s.go(b, Dof::RX, t, u - t, 620.0 * s.dice.sign(), Ease::Line);
        self.is_there(s, b, u + 0.02, false);
        s.go(b, Dof::RX, u + 0.05, 0.01, 0.0, Ease::Line);
        // one sees it go down in the straws, and in her
        self.q.runs(s, u, 0.45, 0.35, false);
        u
    }
    /// Whatever lies there is pushed over the edge into the hand that waits for it; the side of its own hand goes along. Says when.
    fn pushes(&self, s: &mut Score, p: &mut Palm, lying: &[(usize, Vec3)], secs: f32) -> f32 {
        let x = lying.iter().map(|c| c.1.x).sum::<f32>() / lying.len().max(1) as f32;
        let z = lying.iter().map(|c| c.1.z).fold(-9.0f32, f32::max) + 0.020;
        let (f, b, side) = (Vec3::new(-0.96, -0.10, -0.10), Vec3::new(0.0, 0.92, -0.40), Vec3::new(-0.050, -0.235, 0.014));
        self.shapes(s, p, &FLAT, secs * 0.5, Ease::Soft);
        p.goes(s, aim(Vec3::new(x - 0.06, TOP + 0.010, z + 0.012), side, f, b), secs * 0.52, Ease::Soft, [0.0, 0.05, 0.03]);
        let far = -0.408 - z;
        let t = p.h.t;
        p.goes(s, aim(Vec3::new(x - 0.06, TOP + 0.010, z + far), side, f, b), secs * 0.48, self.e(Ease::Soft), [0.0; 3]);
        for (i, at) in lying {
            let to = Vec3::new(at.x, at.y, at.z + far + 0.010);
            self.puts(s, *i, t + 0.02, secs * 0.46, to, self.e(Ease::Soft));
            let e = p.h.t + s.dice.range(0.0, 0.07);
            let e = self.puts(s, *i, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
            s.go(self.loose[*i], Dof::RX, e - 0.10, 0.10, -70.0, Ease::Line);
            self.is_there(s, self.loose[*i], e, false);
            s.sound(e, "arm.mill.head.coin", Spot::At(Vec3::new(at.x, TOP - 0.05, -0.47)), 0.22, s.dice.clone().range(0.9, 1.2));
        }
        p.h.t
    }
    /// It is afraid: it holds on to the edge, and the drawer chatters.
    fn clings(&self, s: &mut Score, p: &mut Palm, secs: f32) {
        self.shapes(s, p, &HOOKS, secs * 0.8, Ease::Snap);
        p.goes(s, aim(Vec3::new(0.300, TOP - 0.030, -0.440), CROOK, Vec3::new(-0.05, -0.12, -1.0), Vec3::Y), secs, Ease::Snap, [0.0, 0.05, 0.0]);
        s.shake(&p.h, 0.7, 0.003, 11.0);
        self.chatters(s, p.h.t - secs * 0.5, 0.6);
    }
    fn chatters(&self, s: &mut Score, t: f32, long: f32) {
        let mut u = t;
        let was = s.now(self.drawer, Dof::Z, t);
        while u < t + long {
            let v = s.dice.range(0.004, 0.011);
            u = s.go(self.drawer, Dof::Z, u, 0.035, was - v, Ease::Out);
            s.sound(u, "arm.mill.head.drawer", Spot::On(self.drawer, Vec3::NEG_Z * 0.3), 0.12, 1.8);
            u = s.go(self.drawer, Dof::Z, u, 0.035, was, Ease::Hit) + s.dice.range(0.0, 0.05);
        }
    }
    /// How it takes something small from above: the hand comes down over it with its back to whoever stands there.
    fn from_above(&self, s: &mut Score, at: Vec3) -> Aim {
        let x = s.dice.range(-0.30, 0.05);
        aim(at, PINCH, Vec3::new(x, -0.80, -0.55), Vec3::new(x * 0.4, 0.50, -0.86))
    }
}

/// The hand, for the scores that all machines have in common.
struct Grip { off: bool }
impl Grip {
    fn lying(&self, rig: &Rig, life: f32) -> (Stand, bool) {
        let _ = rig;
        if life > 0.5 { (waits(), true) } else { (limp(self.off), false) }
    }
}
impl Limb for Grip {
    fn lies(&self, s: &mut Score, rig: &Rig, life: f32, t: f32, long: f32) -> f32 {
        let j = Job::default();
        let w = Work::of(rig, &j, 1.0);
        let (to, home) = self.lying(rig, life);
        let r = waits().aim;
        if t <= 0.0 && long <= 0.0 {
            s.rests(w.arm, Spot::On(w.lap, Vec3::ZERO), Way::With(w.lap, r.way));
            for b in w.loose.into_iter().chain([w.coin]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
            s.mine(w.lap);
            w.holds(s, &to.shape);
            // (it is told at once, so that what comes after is measured from here)
            let mut p = Palm { h: s.hand_at(w.arm, 0.0) };
            s.roll(&p.h, to.aim.roll, 0.0, Ease::Line);
            p.goes(s, to.aim, 0.02, Ease::Line, [0.0; 3]);
            return t;
        }
        let mut p = Palm { h: s.hand_at(w.arm, t) };
        w.shapes(s, &p, &to.shape, long, if home { Ease::Soft } else { Ease::Oil });
        if home {
            s.point(&p.h, Way::With(w.lap, r.way), long * 0.94);
            s.roll(&p.h, to.aim.roll, long, Ease::Soft);
            s.over(&mut p.h, Spot::On(w.lap, Vec3::ZERO), long, Ease::Soft, [0.0, 0.07, 0.0]);
        } else {
            p.goes(s, to.aim, long, Ease::Soft, [0.0, 0.05, 0.0]);
        }
        t + long
    }
    fn tries(&self, s: &mut Score, rig: &Rig, t: f32, i: usize) -> f32 {
        let j = Job::default();
        let w = Work::of(rig, &j, 1.0);
        let rest = limp(self.off).shape;
        let mut p = Palm { h: s.hand_at(w.arm, t) };
        match i % 4 {
            // a fist, and open again
            0 => { w.shapes(s, &p, &FIST, 0.22, Ease::Hit); p.waits(s, 0.30); w.shapes(s, &p, &OFFERS, 0.24, Ease::Out); p.waits(s, 0.30); w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.30); }
            // one finger after another
            1 => for f in [4usize, 2, 0] { let b = w.fingers[f]; let v = s.now(b, Dof::RX, p.h.t); s.go(b, Dof::RX, p.h.t, 0.10, v + 34.0, Ease::Snap); s.go(b, Dof::RX, p.h.t + 0.13, 0.22, v, Ease::Soft); p.waits(s, 0.11); },
            // thumb and finger look for one another
            2 => { w.shapes(s, &p, &PINCHES, 0.20, Ease::Stalk); p.waits(s, 0.27); let f = w.fingers[0]; for _ in 0..2 { let v = s.now(f, Dof::RX, p.h.t); s.go(f, Dof::RX, p.h.t, 0.05, v + 9.0, Ease::Out); s.go(f, Dof::RX, p.h.t + 0.06, 0.05, v, Ease::Hit); p.waits(s, 0.13); } w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.28); }
            // the first one points at nobody
            _ => { w.shapes(s, &p, &POINTS, 0.18, Ease::Snap); p.waits(s, 0.42); w.shapes(s, &p, &rest, 0.35, Ease::Soft); p.waits(s, 0.30); }
        }
        p.h.t
    }
    fn at(&self, rig: &Rig) -> Spot {
        Spot::On(rig.arms[rig.arm("hand")].tool, Vec3::new(0.0, -0.12, 0.0))
    }
    /// The two rods go home behind the ears: the drawer tries them.
    fn fastens(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        let (d, q) = (rig.bone("drawer"), Throat::of(rig, 0));
        let e = s.go(d, Dof::Z, t, 0.12, -0.060, Ease::Snap);
        s.go(q.seat, Dof::RX, t + 0.02, 0.09, 5.0, Ease::Out);
        s.sound(t + 0.08, "arm.mill.head.port", Spot::On(rig.bone("tip.rod0.rod"), Vec3::ZERO), 0.5, 0.8);
        s.sound(t + 0.14, "arm.mill.head.port", Spot::On(rig.bone("tip.rod1.rod"), Vec3::ZERO), 0.5, 0.75);
        s.cue(t + 0.08, What::Hurt(0.03));
        let e = s.go(d, Dof::Z, e + 0.10, 0.12, 0.0, Ease::Hit);
        s.go(q.seat, Dof::RX, e - 0.10, 0.22, 0.0, Ease::Soft);
        s.sound(e, "arm.mill.head.drawer", Spot::On(d, Vec3::NEG_Z * 0.3), 0.4, 1.0);
        e + 0.05
    }
    fn undoes(&self, s: &mut Score, rig: &Rig, _: &Job, t: f32) -> f32 {
        let (d, q) = (rig.bone("drawer"), Throat::of(rig, 0));
        for (i, r) in ["tip.rod0.rod", "tip.rod1.rod"].into_iter().enumerate() {
            let t = t + 0.20 * i as f32;
            s.sound(t, "arm.mill.head.draw", Spot::On(rig.bone(r), Vec3::ZERO), 0.4, 0.8 + 0.1 * i as f32);
            s.go(q.seat, Dof::RZ, t, 0.10, if i == 0 { 3.0 } else { -3.0 }, Ease::Out);
            s.go(q.seat, Dof::RZ, t + 0.11, 0.18, 0.0, Ease::Soft);
        }
        // there is nobody on it any more: the drawer runs out by itself, a hand's breadth
        let e = s.go(d, Dof::Z, t + 0.42, 0.5, -0.085, Ease::Soft);
        s.go(d, Dof::Z, e + 1.6, 0.6, 0.0, Ease::Soft);
        t + 0.45
    }
    /// It knows where the leads are. Whoever it trusts it helps; of whoever it does not trust it has the sleeve, until it goes dead.
    fn helps(&self, s: &mut Score, rig: &Rig, j: &Job, lead: usize, t: f32, long: f32) {
        let mind = throat::mind(j);
        if self.off || mind.mute > 0.7 { return; }
        let w = Work::of(rig, j, 1.0);
        let trusts = mind.glad > 0.15 || mind.fear < 0.25 && mind.glad > -0.1;
        let mut p = Palm { h: s.hand_at(w.arm, t - 0.30) };
        if trusts {
            if lead > 0 { return; }
            // to the nape, thumb and finger; it draws with them; and then it falls where it is
            w.shapes(s, &p, &READY, 0.2, Ease::Soft);
            let at = Vec3::new(NECK[0] + 0.02, NECK[1] + 0.12, NECK[2] + 0.235);
            p.goes_to(s, Spot::On(w.q.seat, Vec3::new(0.012, 0.115, 0.225)), aim(at, PINCH, Vec3::new(-0.90, -0.10, 0.10), Vec3::new(0.25, 0.75, 0.65)), 0.34, Ease::Stalk, [0.10, 0.10, 0.04]);
            w.shapes(s, &p, &PINCHES, 0.10, Ease::Hit);
            p.waits(s, (long * 0.45).max(0.1));
            p.goes_to(s, Spot::On(w.q.seat, Vec3::new(0.06, 0.10, 0.30)), aim(at + Vec3::new(0.05, 0.0, 0.07), PINCH, Vec3::new(-0.90, -0.10, 0.10), Vec3::new(0.25, 0.75, 0.65)), 0.20, Ease::Out, [0.0; 3]);
            w.shapes(s, &p, &OFFERS, 0.12, Ease::Out);
            p.waits(s, 0.08);
            let to = limp(false);
            w.shapes(s, &p, &to.shape, 0.4, Ease::Oil);
            p.goes(s, to.aim, 0.5, Ease::In, [0.06, 0.03, 0.0]);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(to.aim.tip), 0.35, 0.7);
        } else if lead == 0 {
            // it has them by the sleeve. It lets go when there is nothing left in it to hold with
            w.shapes(s, &p, &TRAP, 0.14, Ease::Out);
            let at = w.user(J::WristL, [0.0, 0.02, 0.0]);
            p.goes_to(s, at, aim(Vec3::new(0.02, 1.16, -0.34), PINCH, Vec3::new(-0.75, -0.15, -0.55), Vec3::new(0.0, 0.85, -0.5)), 0.24, Ease::Snap, [0.02, 0.10, -0.03]);
            w.shapes(s, &p, &PINCHES, 0.09, Ease::Hit);
            s.deed(p.h.t + 0.05, Deed::Serve(1));
            s.shake(&p.h, long + 0.5, 0.006, 8.0);
            p.waits(s, long + 0.45);
            let to = limp(false);
            w.shapes(s, &p, &to.shape, 0.5, Ease::Soft);
            p.waits(s, 0.22);
            p.goes(s, to.aim, 0.45, Ease::In, [0.0, 0.02, 0.0]);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(to.aim.tip), 0.4, 0.7);
        }
    }
    /// It keeps out of the way of the cloth, flat; or, if it likes it, it lies there open.
    fn aside(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32, until: f32) {
        let mind = throat::mind(j);
        if self.off || !throat::awake(j) { return; }
        let w = Work::of(rig, j, 1.0);
        let mut p = Palm { h: s.hand_at(w.arm, t + 0.05) };
        let to = if mind.glad > 0.3 { open() } else { ducks() };
        w.shapes(s, &p, &to.shape, 0.5, Ease::Soft);
        p.goes(s, Aim { tip: to.aim.tip + if mind.glad > 0.3 { Vec3::ZERO } else { Vec3::Y * 0.035 }, ..to.aim }, 0.55, Ease::Soft, [0.0, 0.05, 0.0]);
        if mind.glad > 0.3 { let k = s.dice.range(1.2, 2.2); p.waits(s, k); w.shapes(s, &p, &LIMP, 0.8, Ease::Soft); p.waits(s, 1.0); w.shapes(s, &p, &OFFERS, 0.8, Ease::Soft); }
        p.h.t = p.h.t.max(until - 0.3);
        w.goes_home(s, &mut p, 0.7);
    }
}

fn score(rig: &Rig, spec: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let what = MAKE.options.get(j.option as usize).map_or("", |o| o.id);
    if throat::shared(&mut s, rig, spec, j, &Grip { off: matches!(what, "dark" | "wake") || matches!(what, "mend" | "wiped") && !throat::awake(j) }) {
        return s.done();
    }
    let _ = OWN;
    let k = s.dice.range(0.86, 1.18);
    let w = Work::of(rig, j, k);
    if what == "empty" {
        empty(&mut s, &w);
        return s.done();
    }
    let mut p = w.takes_the_hand(&mut s);
    s.fight(0, 0.0, 0.1, 0.35);
    match what {
        "price" => price(&mut s, &w, &mut p),
        "naught" => naught(&mut s, &w, &mut p),
        "sale" => sale(&mut s, &w, &mut p),
        "short" => short(&mut s, &w, &mut p),
        "refuse" => refuse(&mut s, &w, &mut p),
        "thief" => thief(&mut s, &w, &mut p),
        _ => count(&mut s, &w, &mut p),
    }
    s.sees(0, s.long - 0.1, None);
    s.done()
}
