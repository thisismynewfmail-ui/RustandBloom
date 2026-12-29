/// Its parts by number.
struct Parts { wheel: Id, pawl: Id, skull: Id, jaw: Id, stream: Id, batch: Id, lot: Id, bar: Id, typ: Id, tap: Id, mop: Id, runner: Id, mask: Id, held: Id, mould: [Id; N], pig: [Id; N], roll: [Id; N], num: [Id; 11], fig: [Id; 4], hook: [Id; 4], lead: [Id; 3], skin: [Option<Id>; N] }
/// So far back does the hammer stand; and between two numbers.
const UP: f32 = 50.0;
const HALF: f32 = 21.0;
fn hides(s: &mut Score, b: Id, t: f32) { s.go(b, Dof::Size, t, 0.001, -1.0, Ease::Line); }
fn shows(s: &mut Score, b: Id, t: f32) { s.go(b, Dof::Size, t, 0.001, 0.0, Ease::Line); }
impl Parts {
    fn of(rig: &Rig) -> Parts {
        let b = |n: &str| rig.bone(n);
        Parts {
            wheel: b("wheel"), pawl: b("pawl"), skull: b("skull"), jaw: b("jaw"), stream: b("stream"), batch: b("batch"), lot: b("lot"), bar: b("bar"), typ: b("type"), tap: b("tap"), mop: b("mop"), runner: b("runner"), mask: b("mask"), held: b("fist.mask"),
            mould: MOULD.map(b), pig: PIG.map(b), roll: ROLL.map(b), num: std::array::from_fn(|i| b(NUM[i])), fig: FIG.map(b), hook: HOOK.map(b), lead: LEAD.map(b), skin: SKIN.map(|n| rig.has(n)),
        }
    }
    /// The pieces of what is being cast.
    fn pieces(&self, what: usize) -> Vec<Id> {
        match what { 0 => vec![self.bar], 1 => self.hook.into_iter().chain([self.runner]).collect(), 2 => vec![self.mask], _ => self.lead.to_vec() }
    }
    /// As everything stands when a job begins. (The turns of what falls out are said in the order in which they are to be done: round, and then on to the slope.)
    fn begin(&self, s: &mut Score, what: usize) {
        for (i, b) in self.pig.iter().enumerate() { let h = hour(i, 0); if h < 8 { s.set(*b, Dof::Heat, HOT[h] * 0.94); } else { s.set(*b, Dof::Y, -DEEP); } }
        for b in self.skin.iter().flatten().copied().chain([self.batch, self.held, self.stream]).chain(self.num) { s.set(b, Dof::Size, -1.0); }
        s.set(self.batch, Dof::RY, -60.0);
        s.set(self.batch, Dof::RX, 0.0);
        s.set(self.lot, Dof::RX, 180.0);
        for q in 0..4 { if q != what { for b in self.pieces(q) { s.set(b, Dof::Size, -1.0); } } }
        s.set(self.typ, Dof::RX, UP);
    }
    /// The four figures go to a number, each with a clack.
    fn counts(&self, s: &mut Score, t: f32, secs: f32, to: u32) {
        for (i, f) in self.fig.iter().enumerate() {
            let d = (to / 10u32.pow(3 - i as u32) % 10) as f32;
            let was = s.now(*f, Dof::RX, t);
            // (on, and never back)
            let mut v = -36.0 * d;
            while v > was + 1.0 { v -= 360.0; }
            while v < was - 361.0 { v += 360.0; }
            if (v - was).abs() > 1.0 { s.go(*f, Dof::RX, t + 0.02 * (3 - i) as f32, secs, v, Ease::Snap); }
        }
        s.sound(t, "arm.mill.figures", Spot::On(self.fig[1], Vec3::ZERO), 0.35, 1.0);
    }
    /// The hammer falls once. Says when it has struck.
    fn strikes(&self, s: &mut Score, t: f32, hard: f32) -> f32 {
        let q = s.go(self.typ, Dof::RX, t, 0.13, 0.0, Ease::In);
        let at = Spot::At(Vec3::from(LIES) + Vec3::new(0.0, 0.06, -0.03));
        s.sound(q, "arm.mill.stamp", at, 0.35 + 0.6 * hard, 1.25 - 0.35 * hard);
        s.fx(q, 0.10, if hard > 0.6 { Fx::Sparks } else { Fx::Dust }, at, [0.0, 0.7, -0.6], 0.3 + 0.7 * hard);
        if hard > 0.5 { s.cue(q, What::Jolt(0.14 * hard)); }
        s.go(self.typ, Dof::RX, q + 0.02, 0.10, HALF * 0.5, Ease::Out);
        q
    }
    fn rises(&self, s: &mut Score, t: f32, secs: f32, to: f32) { s.go(self.typ, Dof::RX, t, secs, to, Ease::Soft); }
    /// The lot is so far from where it lies on the slope: along the slope, for the hammer to find another place on it.
    fn shifts(&self, s: &mut Score, t: f32, secs: f32, by: Vec3) {
        let v = down_hill(by);
        for (d, v) in [(Dof::X, v.x), (Dof::Y, v.y), (Dof::Z, v.z)] { s.go(self.batch, d, t, secs, v, Ease::Snap); }
    }
}

/// What may happen at noon, and at eight.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Noon { Plain, Splash, Crack, Short, Shy }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Eight { Falls, Sticks(i32), Late, Rolls, Listens(i32) }

fn beat(t: f32) -> f32 {
    (t / BEAT - 0.02).ceil() * BEAT
}
/// So many of a kind, dealt to different steps out of those still free.
fn deal<T: Copy>(d: &mut Dice, free: &mut Vec<usize>, to: &mut [T; STEPS + 1], what: T, n: i32) {
    for _ in 0..n {
        if free.is_empty() { return; }
        let i = free.swap_remove(d.below(free.len()));
        to[i] = what;
    }
}
/// Whoever works at the slope: the hand and its fingers, how it goes about it, and where somebody stands who looks on.
struct Fist { h: Hand, f: Fingers, m: Hands, you: Option<Vec3> }

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let w = Parts::of(rig);
    let what = j.option.min(3) as usize;
    let cruel = j.cruel;
    let worn = s.dice.range(0.1, 0.6);
    let m = Hands::new(cruel, worn, s.dice.clone().range(1.0, 1.25) - 0.18 * cruel);
    w.begin(&mut s, what);
    let f = Fingers::of(rig, "fist");
    f.begin(&mut s, &REST);
    let mut a = Fist { h: s.hand(rig.arm("fist")), f, m, you: (j.at.length_squared() > 0.01).then_some(j.at) };
    // ---- what is going to happen at which of the eight
    let mut noon = [Noon::Plain; STEPS + 1];
    let mut free: Vec<usize> = (1..=STEPS).collect();
    let mut d = s.dice.fork("noon");
    for (q, n) in [(Noon::Splash, d.int(1, 2)), (Noon::Crack, d.chance(0.6) as i32), (Noon::Short, d.chance(0.55) as i32), (Noon::Shy, d.chance(0.7) as i32)] { deal(&mut d, &mut free, &mut noon, q, n); }
    let mut eight = [Eight::Falls; STEPS + 1];
    let mut free: Vec<usize> = (1..=STEPS).collect();
    let mut d = s.dice.fork("eight");
    for _ in 0..d.int(1, 3) { let k = d.int(2, 2 + (cruel * 3.0) as i32); deal(&mut d, &mut free, &mut eight, Eight::Sticks(k), 1); }
    for (q, n) in [(Eight::Late, d.chance(0.5) as i32), (Eight::Rolls, d.int(0, 2)), (Eight::Listens(d.int(1, 2)), d.chance(0.35 + 0.4 * (1.0 - cruel)) as i32)] { deal(&mut d, &mut free, &mut eight, q, n); }
    // in which of them the skin looks like something, where it is all white with steam, which of the ingots is given its numbers one by one
    let mut d = s.dice.fork("others");
    let faces: Vec<usize> = (1..=STEPS).filter(|n| if what == 2 { *n < 7 || d.chance(0.5) } else { d.chance(if (2..5).contains(n) { 0.42 } else { 0.10 }) }).collect();
    let white = d.int(1, STEPS as i32) as usize;
    let full = if what == 0 { d.int(1, 3) as usize } else { 0 };
    let hers = if j.much >= 1.0 { j.much as u32 % 10_000 } else { 1000 + (mix(j.seed ^ 0x417) % 8900) as u32 };
    let mut done = 0u32;
    let base = if cruel > 0.75 { 6.0 } else if cruel < 0.2 { 5.0 } else { *s.dice.pick(&[5.0, 5.0, 6.0]) };
    let mut t = BEAT;
    let mut clear = 0.0f32;
    let mut said = false;
    for n in 1..=STEPS {
        // ---- the pawl draws back, and moves it on by a finger
        t = beat(t);
        let go = s.dice.range(0.85, 1.15);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Notch(3), Ease::Soft]);
        s.go(w.pawl, Dof::RY, t - 0.60, 0.48, -13.0, Ease::Soft);
        s.go(w.pawl, Dof::RY, t, go, 0.0, e);
        s.go(w.wheel, Dof::RY, t, go, -30.0 * n as f32, e);
        for r in w.roll { s.go(r, Dof::RZ, t, go, 30.0 * 1.92 / 0.095 * n as f32, e); }
        s.sound(t, "arm.mill.step", Spot::on(w.wheel, [0.0, 0.5, 0.0]), 0.9, s.dice.clone().range(0.94, 1.06));
        s.sound(t + go, "arm.mill.latch", Spot::On(w.pawl, Vec3::ZERO), 0.5, 0.8);
        s.cue(t + 0.06, What::Jolt(0.06));
        let there = t + go;
        // everything on it is an hour colder
        for i in 0..N {
            let c = hour(i, n);
            if (1..8).contains(&c) { s.go(w.pig[i], Dof::Heat, there + if c == 4 { 1.3 } else { 0.0 }, BEAT * if c == 4 { 1.6 } else { 3.2 }, HOT[c] * if c == 4 { 0.62 } else { 0.94 }, Ease::Line); }
        }
        let filled = pours(&mut s, &w, there, n, noon[n]);
        // ---- the skin closes over it, and for a while it looks like something
        let i = finger_at(0, n);
        if let (true, Some(k)) = (faces.contains(&n), w.skin[(i + 5) % N]) {
            let q = filled + s.dice.range(0.5, 1.1);
            // (it comes up through the metal and lies on it; later it is all one crust)
            s.go(k, Dof::Y, q - 0.05, 0.02, -0.030, Ease::Line);
            shows(&mut s, k, q);
            s.go(k, Dof::Y, q + 0.02, 0.9, 0.0, Ease::Out);
            let stays = BEAT * s.dice.range(6.0, 9.0);
            s.go(k, Dof::Y, q + stays, 1.6, -0.035, Ease::In);
            hides(&mut s, k, q + stays + 1.6);
            if !said { s.say(q + 1.2, if s.dice.clone().chance(0.5) { Watcher } else { Staff }, "skin"); said = true; }
            s.sound(q + 0.3, "arm.mill.creak", Spot::On(k, Vec3::ZERO), 0.3, 1.3);
        }
        waters(&mut s, rig, &w, there, n, n == white);
        // ---- eleven: an empty one is wiped out
        let tm = there + s.dice.range(0.2, 0.8);
        s.go(w.mop, Dof::RX, tm, 0.45, 17.0, Ease::Soft);
        for q in 0..3 { s.go(w.mop, Dof::RY, tm + 0.45 + q as f32 * 0.32, 0.32, [9.0, -11.0, 0.0][q], Ease::Soft); }
        s.go(w.mop, Dof::RX, tm + 1.45, 0.6, 0.0, Ease::Soft);
        // ---- eight: over it goes, like a palm
        let i = finger_at(8, n);
        let turn = (there + 0.15).max(clear - 0.9);
        let side = s.dice.sign();
        let over = s.go(w.mould[i], Dof::RX, turn, s.dice.clone().range(0.55, 0.95), 180.0 * side, *s.dice.clone().pick(&[Ease::Oil, Ease::Hit, Ease::Soft]));
        s.sound(over, "arm.mill.clank", Spot::At(BACK), 0.5, 0.9);
        let falls = knocks(&mut s, &mut a, turn, over, eight[n]).max(clear + 0.05);
        a.h.t = a.h.t.max(falls - 0.1);
        // ---- it lets go
        s.go(w.pig[i], Dof::Y, falls, 0.001, -DEEP, Ease::Line);
        let out = falls_out(&mut s, &w, what, falls, eight[n] == Eight::Rolls, HOT[8] + 0.12);
        // (the mould comes up again on the way to nine)
        let up = out + 0.4;
        s.go(w.mould[i], Dof::RX, up, 0.8, if s.dice.chance(0.5) { 0.0 } else { 360.0 * side }, Ease::Soft);
        // ---- and what that is
        let lies = drawn(&mut s, &w, &mut a, out);
        done += [1, 4, 1, 3][what];
        clear = match what {
            0 if n == full => numbers(&mut s, &w, &mut a, lies, hers),
            0 => ingot(&mut s, &w, &mut a, lies, hers),
            1 => hooks(&mut s, &w, &mut a, lies, n, done - 4),
            2 => blank(&mut s, &w, &mut a, lies, n, done),
            _ => weights(&mut s, &w, &mut a, lies, n, done - 3),
        };
        if n == STEPS { s.deed(clear - 0.05, Deed::Serve(what as u8)); if s.dice.chance(0.5) { s.say(clear, Staff, "end"); } }
        // it has to have gone on to the slope before the next, and the pawl has to have drawn back
        t = (t + base * BEAT).max(clear - 1.6).max(filled + 0.4).max(up + 0.2);
    }
    // ---- it goes back to where it was
    a.f.makes(&mut s, a.h.t, 0.7, &REST, Ease::Soft);
    s.home(&mut a.h, 1.0);
    let end = a.h.t.max(clear + 0.7).max(t);
    w.counts(&mut s, end - 0.6, 0.5, 0);
    s.hum(0.0, end, "arm.on.mill.water", rig.at("rose"), 0.18, 0.9);
    s.end(end);
    s.done()
}

/// Noon. The skull nods, its jaw goes down, and it runs. Says when the mould is full.
fn pours(s: &mut Score, w: &Parts, there: f32, n: usize, how: Noon) -> f32 {
    let i = finger_at(0, n);
    let mould = Spot::on(w.mould[i], [0.0, 0.06, 0.0]);
    let tp = there + s.dice.range(0.10, 0.45) + if how == Noon::Shy { 0.9 } else { 0.0 };
    let long = s.dice.range(1.5, 2.3);
    if n == 1 || (n == 5 && s.dice.chance(0.4)) { s.say(tp + 0.4, Staff, "pour"); }
    if how == Noon::Shy {
        // it opens, and has to swallow first
        s.go(w.jaw, Dof::RX, there + 0.05, 0.25, -9.0, Ease::Soft);
        s.go(w.jaw, Dof::RX, there + 0.40, 0.30, 0.0, Ease::Hit);
        s.sound(there + 0.65, "arm.mill.swallow", Spot::On(w.jaw, Vec3::ZERO), 0.6, 0.8);
    }
    s.go(w.skull, Dof::RX, tp - 0.45, 0.65, -s.dice.clone().range(3.0, 5.5), Ease::Soft);
    s.go(w.jaw, Dof::RX, tp - 0.28, 0.40, -s.dice.clone().range(13.0, 18.0), Ease::Oil);
    let runs = |s: &mut Score, t: f32, long: f32| {
        s.go(w.stream, Dof::Y, t - 0.04, 0.01, 0.0, Ease::Line);
        s.go(w.stream, Dof::Size, t, 0.18, 0.0, Ease::In);
        // (what is still in the air falls after it)
        s.go(w.stream, Dof::Y, t + long - 0.16, 0.16, -0.42, Ease::Drop);
        s.go(w.stream, Dof::Size, t + long - 0.05, 0.05, -1.0, Ease::Line);
        s.fx(t + 0.02, long - 0.14, Fx::Pour, Spot::at([0.0, 1.10, 2.66]), [0.0, -1.0, -0.02], 0.8);
        s.hum_to(t, long, "arm.on.mill.pour", Spot::at([0.0, 1.0, 2.62]), [0.7, 0.8], [0.9, 1.15]);
    };
    s.go(w.pig[i], Dof::Heat, tp + 0.10, 0.02, 1.0, Ease::Line);
    let end = if how == Noon::Short {
        // it stops, and there is not enough in it; and again
        runs(s, tp, 0.8);
        s.go(w.pig[i], Dof::Y, tp + 0.16, 0.66, -DEEP * 0.55, Ease::Line);
        let q = tp + 0.8 + s.dice.range(0.4, 0.9);
        s.go(w.jaw, Dof::RX, tp + 0.9, 0.22, -7.0, Ease::Soft);
        s.go(w.jaw, Dof::RX, q - 0.18, 0.25, -17.0, Ease::Snap);
        runs(s, q, 0.9);
        s.go(w.pig[i], Dof::Y, q + 0.16, 0.76, 0.0, Ease::Line);
        q + 0.9
    } else {
        runs(s, tp, long);
        s.go(w.pig[i], Dof::Y, tp + 0.16, long - 0.10, 0.0, Ease::Line);
        tp + long
    };
    for (q, v) in [(0usize, 1.65), (1, 1.5)] { s.lamp(q, tp, 0.12, v); s.lamp(q, end, 1.6, 1.0); }
    s.fx(tp + 0.2, end - tp, Fx::Embers, mould, [0.0, 1.0, -0.1], 0.8);
    s.go(w.jaw, Dof::RX, end - 0.05, 0.35, 0.0, Ease::Hit);
    s.sound(end + 0.30, "arm.mill.clamp", Spot::On(w.jaw, Vec3::ZERO), 0.4, 0.7);
    s.go(w.skull, Dof::RX, end + 0.1, 0.8, 0.0, Ease::Soft);
    // the last drop, a good while after
    let drop = end + s.dice.range(0.5, 1.0);
    s.fx(drop, 0.05, Fx::Slag, Spot::at([0.0, 1.26, 2.60]), [0.0, -1.0, 0.0], 0.6);
    match how {
        Noon::Splash => {
            s.fx(tp + 0.25, 0.45, Fx::Slag, mould, [s.dice.clone().range(-0.5, 0.5), 1.0, -0.6], 2.2);
            s.sound(tp + 0.25, "arm.mill.spit", mould, 0.8, 1.0);
            s.cue(tp + 0.25, What::Dread(0.1));
        }
        Noon::Crack => {
            // it glows through, and what runs out of it runs over the finger
            let q = end + s.dice.range(0.2, 0.8);
            s.go(w.mould[i], Dof::Heat, q, 0.9, 0.62, Ease::In);
            s.go(w.mould[i], Dof::Heat, q + 1.6, 4.5, 0.0, Ease::Soft);
            s.sound(q, "arm.mill.crack", mould, 0.8, 0.9);
            s.fx(q, 2.2, Fx::Slag, Spot::on(w.mould[i], [0.2, -0.16, -0.2]), [0.1, -1.0, -0.4], 0.9);
            s.fx(q + 0.1, 1.6, Fx::Smoke, mould, [0.0, 1.0, 0.0], 0.8);
        }
        _ => {}
    }
    end
}
/// Four: water on it.
fn waters(s: &mut Score, rig: &Rig, w: &Parts, there: f32, n: usize, white: bool) {
    let t = there + s.dice.range(0.10, 0.60);
    let (long, much) = if white { (2.8, 2.4) } else { (s.dice.range(1.5, 2.1), 1.1) };
    for (at, v) in [(t - 0.35, 1.3), (t - 0.05, 0.0), (t + long - 0.2, -1.3), (t + long + 0.1, 0.0)] { s.spin(w.tap, Vec3::Z, at, 0.10, v); }
    s.fx(t, long, Fx::Water, rig.at("rose"), [0.0, -1.0, 0.0], 1.0);
    let on = Spot::on(w.mould[finger_at(4, n)], [0.0, 0.12, 0.0]);
    s.fx(t + 0.12, long + 0.7, Fx::Steam, on, [0.0, 1.0, 0.12], much);
    s.fx(t + 0.20, long * 0.7, Fx::Steam, on, [0.25, 0.8, -0.35], much * 0.7);
    if white {
        // (it shuts everything out, and what is heard then is only the fist)
        s.fx(t + 0.5, 3.4, Fx::Steam, Spot::at([-1.5, 0.7, -1.2]), [0.5, 0.5, -0.3], 2.2);
        s.sound(t + 0.3, "arm.mill.vent", on, 0.8, 0.8);
    }
    s.sound(t, "arm.mill.quench", on, 0.85, s.dice.clone().range(0.9, 1.1));
}
/// The back of a mould that has been turned over at eight.
const BACK: Vec3 = Vec3::new(TRAY[0], AXLE + 0.205, TRAY[2]);
/// The fist sees to it that it lets go. Says when it does.
fn knocks(s: &mut Score, a: &mut Fist, turn: f32, over: f32, how: Eight) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let back = Spot::At(BACK);
    s.point(h, Way::DOWN, 0.4);
    h.t = h.t.max(turn - 0.2);
    f.makes(s, h.t, 0.45, &FIST, Ease::Snap);
    s.to(h, back.off([0.0, 0.26, 0.0]), m.secsish(0.55), Ease::Soft);
    h.t = h.t.max(over + 0.05);
    let knock = |s: &mut Score, h: &mut Hand, k: i32, hard: f32| {
        for q in 0..k {
            s.to(h, back.off([0.0, 0.14 + 0.12 * hard, 0.0]), m.secsish(0.16 + 0.10 * hard), Ease::Out);
            s.to(h, back, 0.12, Ease::In);
            s.sound(h.t, "arm.mill.knock", back, 0.45 + 0.45 * hard, 1.0 + 0.04 * q as f32);
            s.fx(h.t, 0.10, Fx::Dust, back, [0.0, 0.6, -0.3], 0.5 * hard);
            s.cue(h.t, What::Jolt(0.05 * hard));
        }
    };
    match how {
        Eight::Falls => if s.dice.chance(0.55) { knock(s, h, 1, 0.6); h.t + 0.04 } else { over + s.dice.range(0.05, 0.25) },
        Eight::Rolls => { knock(s, h, 1, 0.9); h.t + 0.04 }
        Eight::Sticks(k) => {
            // it does not want to. Once, and listen; and then with all it has
            if s.dice.chance(0.6) { s.say(h.t + 0.8, Staff, "stuck"); }
            knock(s, h, 1, 0.35);
            s.to(h, back.off([0.0, 0.05, 0.0]), 0.3, Ease::Soft);
            s.wait(h, m.secsish(0.4 + 0.9 * m.cruel));
            for q in 0..k { knock(s, h, 1, 0.5 + 0.5 * (q + 1) as f32 / k as f32); if s.dice.chance(0.3) { s.wait(h, m.secsish(0.3)); } }
            h.t + 0.03
        }
        Eight::Late => {
            // nothing; it goes to look on the other side, and then it comes by itself
            knock(s, h, 2, 0.7);
            s.point(h, Way::dir([-0.55, -0.75, 0.30]), 0.3);
            s.to(h, back.off([0.42, 0.04, -0.24]), m.secsish(0.5), Ease::Stalk);
            let q = m.secsish(s.dice.range(0.5, 1.0));
            s.wait(h, q);
            let t = h.t;
            s.to(h, back.off([0.46, 0.34, -0.30]), 0.16, Ease::Out);
            s.point(h, Way::DOWN, 0.3);
            t
        }
        Eight::Listens(k) => {
            // it lays itself flat on it, as one does, and waits. And knocks as one knocks at a door
            f.makes(s, h.t, 0.4, &FLAT, Ease::Soft);
            s.point(h, Way::dir([-0.80, -0.42, 0.25]), 0.4);
            s.to(h, back.off([0.10, 0.06, -0.04]), m.secsish(0.5), Ease::Soft);
            s.wait(h, m.secsish(0.9 + 0.8 * m.cruel));
            f.makes(s, h.t, 0.3, &FIST, Ease::Soft);
            s.point(h, Way::DOWN, 0.3);
            s.to(h, back.off([0.0, 0.10, 0.0]), 0.4, Ease::Soft);
            knock(s, h, k + 1, 0.3);
            h.t += s.dice.range(0.3, 0.7);
            h.t
        }
    }
}

/// Whatever was in the mould is on the grid under it now: on its face, or, if it `rolls`, on its back. Says when it lies there.
fn falls_out(s: &mut Score, w: &Parts, what: usize, t: f32, rolls: bool, heat: f32) -> f32 {
    let b = w.batch;
    let from = Vec3::new(TRAY[0], AXLE - 0.02, TRAY[2]) - Vec3::from(LIES);
    let to = TRAY[1] + 0.066 - LIES[1];
    for (d, v) in [(Dof::X, from.x), (Dof::Y, from.y), (Dof::Z, from.z), (Dof::RY, -60.0), (Dof::RX, 0.0)] { s.go(b, d, t - 0.02, 0.01, v, Ease::Line); }
    for (d, v) in [(Dof::RX, 180.0), (Dof::RZ, 0.0)] { s.go(w.lot, d, t - 0.02, 0.01, v, Ease::Line); }
    for q in w.pieces(what) {
        for d in [Dof::X, Dof::Y, Dof::Z, Dof::RY, Dof::RX] { s.go(q, d, t - 0.02, 0.01, 0.0, Ease::Line); }
        s.go(q, Dof::Heat, t - 0.02, 0.01, if what == 3 { heat * 0.4 } else { heat }, Ease::Line);
        shows(s, q, t - 0.02);
    }
    if what == 0 { for q in w.num { hides(s, q, t - 0.02); s.go(q, Dof::Heat, t - 0.02, 0.01, heat, Ease::Line); } }
    shows(s, b, t);
    let at = Spot::On(b, Vec3::ZERO);
    let q = s.go(b, Dof::Y, t, 0.23, to, Ease::Drop);
    s.sound(q, "arm.mill.drop", at, 0.9, 0.8);
    s.cue(q, What::Jolt(0.12));
    s.fx(q, 0.25, Fx::Embers, at, [0.0, 1.0, -0.4], 1.4);
    s.fx(q, 0.20, Fx::Shards, at, [0.0, 0.8, -0.6], 0.8);
    s.fx(t, 0.3, Fx::Dust, at, [0.0, -1.0, 0.0], 0.7);
    if rolls {
        let v = s.go(b, Dof::Y, q, 0.24, to + 0.17, Ease::Out);
        s.go(w.lot, Dof::RX, q, 0.44, 360.0, Ease::Line);
        let v = s.go(b, Dof::Y, v, 0.20, to, Ease::Drop);
        s.sound(v, "arm.mill.drop", at, 0.7, 0.95);
        v + 0.05
    } else {
        let lean = s.dice.sign() * 4.0;
        let v = s.go(b, Dof::Y, q, 0.10, to + 0.03, Ease::Out);
        s.go(w.lot, Dof::RZ, q, 0.10, lean, Ease::Out);
        s.go(w.lot, Dof::RZ, v, 0.10, 0.0, Ease::Drop);
        s.go(b, Dof::Y, v, 0.10, to, Ease::Drop) + 0.02
    }
}
/// The hand hooks its fingers over the edge of it and draws it on to the slope. Says when it lies there.
fn drawn(s: &mut Score, w: &Parts, a: &mut Fist, t: f32) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let b = w.batch;
    let edge = Spot::on(b, [0.06, 0.12, -0.24]);
    f.makes(s, h.t, 0.35, &CUP, Ease::Snap);
    s.point(h, Way::dir([-0.45, -0.85, 0.15]), 0.35);
    s.to(h, edge.off([0.0, 0.16, -0.10]), m.secsish(0.40), Ease::Soft);
    h.t = h.t.max(t + 0.05);
    s.to(h, edge, m.secsish(0.18), Ease::Oil);
    s.sound(h.t, "arm.mill.clamp", edge, 0.4, 1.2);
    let long = m.secsish(s.dice.range(0.8, 1.1));
    let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Notch(3), Ease::Oil]);
    let t0 = h.t;
    for d in [Dof::X, Dof::Z, Dof::RY] { s.go(b, d, t0, long, 0.0, e); }
    // (up over the edge of the slope, and down on to it)
    s.go(b, Dof::Y, t0, long * 0.62, 0.19, Ease::Soft);
    s.go(b, Dof::RX, t0 + long * 0.60, long * 0.40, SLOPE, Ease::Soft);
    let end = s.go(b, Dof::Y, t0 + long * 0.70, long * 0.30, 0.0, Ease::Drop);
    s.hum(t0, long, "arm.on.mill.drag", edge, 0.5, 0.9);
    s.sound(end, "arm.mill.clank", edge, 0.6, 1.0);
    h.t = end;
    end
}
/// Over the lip of the slope, on to the rollers, and away to the hoist. Says when it has gone.
fn leaves(s: &mut Score, w: &Parts, t: f32, fast: f32) -> f32 {
    let b = w.batch;
    let by = Vec3::from(AWAY) - Vec3::from(LIES);
    s.go(b, Dof::X, t, 0.01, 0.0, Ease::Line);
    s.go(b, Dof::Z, t, 0.42, by.z, Ease::In);
    s.go(b, Dof::Y, t + 0.10, 0.32, by.y + 0.015, Ease::Drop);
    let q = s.go(b, Dof::RX, t + 0.22, 0.24, 0.0, Ease::Hit);
    let at = Spot::On(b, Vec3::ZERO);
    s.sound(q, "arm.mill.drop", at, 0.7, 1.1);
    let long = 1.35 / fast;
    s.hum(q, long, "arm.on.mill.belt", at, 0.35, 1.2);
    let end = s.go(b, Dof::X, q, long, 3.75 - LIES[0] - 0.1, Ease::Line);
    hides(s, b, end);
    end
}
/// It gives it a push from behind: the slope does the rest.
fn sent(s: &mut Score, w: &Parts, a: &mut Fist, fast: f32) -> f32 {
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    f.makes(s, h.t, 0.25, &FLAT, Ease::Snap);
    s.point(h, Way::dir([-0.55, -0.72, -0.42]), 0.3);
    s.to(h, Spot::on(w.batch, [0.24, 0.14, 0.20]), m.secsish(0.35), Ease::Soft);
    let end = leaves(s, w, h.t, fast);
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.24, 0.24, -0.06)), 0.30, Ease::Out);
    end
}

/// An ingot, and all its numbers at one blow.
fn ingot(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, hers: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    f.makes(s, h.t, 0.3, &FIST, Ease::Snap);
    s.point(h, Way::dir([-0.62, -0.75, -0.10]), 0.3);
    s.to(h, Spot::on(b, [0.52, 0.20, 0.02]), m.secsish(0.3), Ease::Out);
    s.to(h, Spot::on(b, [0.44, 0.085, 0.0]), m.secsish(0.2), Ease::Soft);
    // (it falls on the beat, or on the half of it)
    let twice = s.dice.chance(0.25 + 0.2 * m.cruel);
    w.counts(s, there - 0.2, 0.3, hers);
    let t = h.t.max(there + 0.1);
    let t = (t / (BEAT * 0.5)).ceil() * BEAT * 0.5;
    let mut q = w.strikes(s, t, 1.0);
    for n in w.num { shows(s, n, q); }
    if twice {
        s.go(b, Dof::RY, q, 0.10, s.dice.clone().range(-3.0, 3.0), Ease::Out);
        q = w.strikes(s, q + 0.32, 0.7);
        s.go(b, Dof::RY, q, 0.10, 0.0, Ease::Out);
    }
    w.rises(s, q + 0.16, 0.5, UP);
    h.t = h.t.max(q + 0.2);
    if s.dice.chance(0.3 + 0.4 * (1.0 - m.cruel)) {
        // a palm over it, as one does with something that is finished
        f.makes(s, h.t, 0.3, &FLAT, Ease::Soft);
        s.point(h, Way::dir([-0.82, -0.55, -0.10]), 0.3);
        s.to(h, Spot::on(b, [0.22, 0.13, 0.03]), m.secsish(0.4), Ease::Soft);
        s.to(h, Spot::on(b, [0.05, 0.12, 0.0]), m.secsish(0.5), Ease::Soft);
    }
    sent(s, w, a, 1.0)
}
/// An ingot, and the numbers of all who are in it, one after the other, in the order in which they came. The third takes longer. Nobody has told it to.
fn numbers(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, hers: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    s.say(there + 0.2, Staff, "numbers");
    f.makes(s, h.t, 0.3, &FLAT, Ease::Snap);
    s.point(h, Way::dir([-0.70, -0.66, -0.10]), 0.3);
    s.to(h, Spot::on(b, [0.54, 0.24, 0.02]), m.secsish(0.3), Ease::Out);
    s.to(h, Spot::on(b, [0.46, 0.13, 0.02]), m.secsish(0.3), Ease::Soft);
    let mut t = h.t.max(there + 0.3);
    let mut d = Dice::new(mix(hers as u64 ^ 0x3108));
    for i in 0..11usize {
        let third = i == 2;
        let (x, z) = place_of(i);
        // it moves on by a place, so that the hammer finds the next
        w.shifts(s, t, 0.16, Vec3::new(-x, 0.0, -z));
        w.counts(s, t, 0.24, if third { hers } else { NUMBERS[0][i] as u32 });
        let mut at = t + 0.30;
        if third {
            at += BEAT * (0.5 + (m.cruel * 2.4).round() * 0.5);
            s.cue(at - 0.3, What::Dread(0.4));
        }
        let mut q = w.strikes(s, at, if third { 0.75 } else { 0.30 });
        shows(s, w.num[i], q);
        if third && m.cruel > 0.45 { q = w.strikes(s, q + 0.42, 0.8); if m.cruel > 0.8 { q = w.strikes(s, q + 0.42, 0.9); } }
        w.rises(s, q + 0.13, 0.12, HALF);
        t = q + if third { 0.55 } else { 0.16 + d.range(0.0, 0.06) };
    }
    w.rises(s, t + 0.12, 0.5, UP);
    w.shifts(s, t, 0.3, Vec3::ZERO);
    w.counts(s, t + 0.3, 0.6, hers);
    // ---- and somebody reads them, with one finger, and stops at the third
    h.t = h.t.max(t + 0.3);
    f.makes(s, h.t, 0.35, &POINT, Ease::Soft);
    s.point(h, Way::dir([-0.42, -0.88, 0.08]), 0.35);
    let tip = |i: usize| { let (x, z) = place_of(i); Spot::on(b, [x + 0.09, 0.075 + 0.17, z - 0.03]) };
    s.to(h, tip(0).off([0.0, 0.06, 0.0]), m.secsish(0.45), Ease::Soft);
    s.to(h, tip(0), 0.12, Ease::Soft);
    s.to(h, tip(1), m.secsish(0.45), Ease::Soft);
    s.to(h, tip(2), m.secsish(0.5), Ease::Stalk);
    s.say(h.t + 0.2, if s.dice.chance(0.6) { Watcher } else { Staff }, "third");
    s.wait(h, m.secsish(0.9 + 1.0 * m.cruel));
    if m.cruel > 0.55 {
        for _ in 0..s.dice.int(2, 3) { s.to(h, tip(2).off([0.0, 0.06, 0.0]), 0.12, Ease::Out); s.to(h, tip(2), 0.08, Ease::Hit); s.sound(h.t, "arm.mill.tap", tip(2), 0.4, 1.3); }
        if let Some(e) = a.you { s.turns_to_you(&mut [&mut *h], e); }
    } else {
        // it lies there a little longer than it need
        f.makes(s, h.t, 0.5, &FLAT, Ease::Soft);
        s.point(h, Way::dir([-0.82, -0.55, 0.0]), 0.5);
        s.to(h, Spot::on(b, [0.06, 0.12, 0.05]), m.secsish(0.5), Ease::Soft);
        s.wait(h, 0.8);
    }
    sent(s, w, a, 0.8)
}

/// Four hooks: broken off one after the other, and away to the forge.
fn hooks(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    if n == 1 || s.dice.chance(0.12) { s.say(there + 0.3, Staff, "hook"); }
    let mut order = [0usize, 1, 2, 3];
    match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
    // with the edge of the hand, or with a knuckle
    let edge = s.dice.chance(0.5);
    f.makes(s, h.t, 0.25, if edge { &FLAT } else { &FIST }, Ease::Snap);
    s.point(h, if edge { Way::dir([-0.72, -0.66, -0.20]) } else { Way::dir([-0.35, -0.92, 0.0]) }, 0.25);
    let mut t = there + 0.15;
    let mut end = t;
    for (q, i) in order.into_iter().enumerate() {
        let x = 0.30 - 0.20 * i as f32;
        let at = Spot::on(b, [x + if edge { 0.12 } else { 0.0 }, 0.10, 0.09]);
        h.t = h.t.max(t - 0.2);
        s.to(h, at.off([0.0, 0.16, 0.0]), m.secsish(0.20), Ease::Out);
        s.to(h, at, 0.09, Ease::In);
        let hit = h.t;
        s.sound(hit, "arm.mill.snap", at, 0.6, 1.1 + 0.07 * q as f32);
        s.fx(hit, 0.08, Fx::Shards, at, [0.0, 0.7, -0.5], 0.5);
        w.counts(s, hit, 0.2, done + q as u32 + 1);
        // it jumps, turns, and slides off by itself
        let turns = s.dice.range(-70.0, 70.0);
        let e = slides(s, w.hook[i], hit, Vec3::new(x, -0.02, 0.10), turns, false);
        end = f32::max(end, e);
        t = hit + s.dice.range(0.22, 0.5);
    }
    // what fed them goes back: it is taken up, and thrown over the rim
    f.makes(s, h.t, 0.25, &CUP, Ease::Snap);
    let at = Spot::on(b, [0.06, 0.12, 0.13]);
    s.to(h, at, m.secsish(0.3), Ease::Soft);
    let q = h.t;
    s.go(w.runner, Dof::Y, q, 0.3, 0.42, Ease::Out);
    s.go(w.runner, Dof::Z, q, 0.62, 0.95, Ease::Line);
    s.go(w.runner, Dof::RX, q, 0.62, 170.0, Ease::Line);
    s.go(w.runner, Dof::Y, q + 0.3, 0.32, -0.45, Ease::Drop);
    hides(s, w.runner, q + 0.62);
    s.sound(q + 0.62, "arm.mill.clank", Spot::At(Vec3::from(TRAY)), 0.5, 1.4);
    s.to(h, at.off([0.10, 0.30, 0.22]), 0.28, Ease::Out);
    let end = end.max(q + 0.65);
    hides(s, b, end + 0.01);
    end
}
/// One piece goes down the slope by itself, and away on the rollers: to the forge, or to the hoist. `at` is where it lay. Says when it has gone.
fn slides(s: &mut Score, b: Id, t: f32, at: Vec3, turns: f32, hoist: bool) -> f32 {
    let to = from_room(Vec3::from(AWAY) - Vec3::from(LIES) + Vec3::new(0.0, -0.02, 0.0));
    let long = s.dice.range(0.40, 0.55);
    s.go(b, Dof::Y, t, 0.09, 0.05, Ease::Out);
    s.go(b, Dof::RY, t, long, turns, Ease::Out);
    s.go(b, Dof::Y, t + 0.09, 0.09, 0.0, Ease::Drop);
    let q = s.go(b, Dof::Z, t + 0.10, long, to.z - at.z, Ease::In);
    s.go(b, Dof::Y, q - long * 0.4, long * 0.4, to.y - at.y, Ease::Drop);
    s.go(b, Dof::RX, q - 0.12, 0.16, -SLOPE, Ease::Hit);
    let spot = Spot::On(b, Vec3::ZERO);
    s.sound(q, "arm.mill.clink", spot, 0.5, s.dice.clone().range(0.85, 1.2));
    let far = if hoist { 3.65 } else { 1.02 } - LIES[0] - at.x;
    let e = s.go(b, Dof::X, q, far.abs() / 1.15, far, Ease::Line);
    hides(s, b, e);
    e
}

/// A face: it is turned up, the hollows of its eyes are cleaned with a finger; now and then one is held up for whoever stands there.
fn blank(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    let bad = n > 1 && s.dice.chance(0.16);
    if bad || n == 1 || s.dice.chance(0.15) { s.say(there + 0.4, Staff, "blank"); }
    // ---- over on its back, so that it looks up
    let up = s.now(w.lot, Dof::RX, there) > 300.0;
    let mut v = there + 0.1;
    if !up {
        f.makes(s, h.t, 0.25, &CUP, Ease::Snap);
        s.point(h, Way::dir([-0.60, -0.74, -0.10]), 0.3);
        s.to(h, Spot::on(b, [0.12, 0.14, 0.0]), m.secsish(0.35), Ease::Soft);
        let q = h.t;
        s.go(b, Dof::Y, q, 0.25, 0.22, Ease::Out);
        s.go(w.lot, Dof::RX, q + 0.08, 0.42, 360.0, Ease::Soft);
        v = s.go(b, Dof::Y, q + 0.32, 0.26, 0.0, Ease::Drop);
    }
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.34, 0.42, 0.06)), 0.4, Ease::Out);
    s.sound(v, "arm.mill.tap", Spot::On(b, Vec3::ZERO), 0.6, 0.7);
    h.t = h.t.max(v);
    w.counts(s, v, 0.3, done);
    if s.dice.chance(0.75) {
        // ---- a finger in each of the hollows, round once
        f.makes(s, h.t, 0.3, &POINT, Ease::Soft);
        s.point(h, Way::dir([-0.30, -0.93, 0.10]), 0.3);
        let first = s.dice.sign();
        for x in [first, -first] {
            let eye = Spot::on(b, [x * 0.078 + 0.07, 0.19, 0.01]);
            s.to(h, eye.off([0.0, 0.08, 0.0]), m.secsish(0.28), Ease::Soft);
            for q in 0..3 { let q = q as f32 * 2.1; s.to(h, eye.off([q.cos() * 0.018, 0.0, q.sin() * 0.018]), m.secsish(0.13), Ease::Soft); }
            s.fx(h.t - 0.1, 0.12, Fx::Dust, eye.off([-0.06, -0.14, 0.0]), [0.0, 0.6, -0.6], 0.4);
        }
        s.to(h, Spot::on(b, [0.14, 0.38, 0.0]), m.secsish(0.25), Ease::Out);
    }
    if n == 4 || a.you.is_some() && s.dice.chance(0.12 + 0.30 * m.cruel) {
        // ---- it is taken up and shown to you. It has nothing to look at you with
        f.makes(s, h.t, 0.3, &CUP, Ease::Soft);
        s.point(h, Way::dir([-0.62, -0.74, 0.05]), 0.3);
        s.to(h, Spot::on(b, [0.08, 0.13, 0.02]), m.secsish(0.3), Ease::Soft);
        let q = h.t;
        hides(s, b, q);
        shows(s, w.held, q);
        s.go(w.held, Dof::Heat, q - 0.01, 0.005, 0.17, Ease::Line);
        let at = Vec3::new(3.50, 1.52, -2.62);
        let e = a.you.unwrap_or(Vec3::new(1.2, 1.55, -6.0));
        // (the palm is behind it: the arm points up, and turns its hand round)
        s.over(h, Spot::At(at + Vec3::new(0.0, -0.20, 0.06)), m.secsish(0.8), Ease::Soft, [0.10, 0.10, 0.10]);
        let out = (e - at).normalize_or(Vec3::NEG_Z);
        s.point(h, Way::Dir((Vec3::Y - out * 0.10).normalize()), 0.5);
        s.roll(h, 180.0, 0.6, Ease::Soft);
        s.to(h, Spot::At(at), 0.6, Ease::Soft);
        let turn = s.dice.range(12.0, 24.0) * s.dice.sign();
        s.wait(h, m.secsish(0.5));
        s.roll(h, 180.0 + turn, 0.7, Ease::Soft);
        s.wait(h, m.secsish(0.9 + 0.8 * m.cruel));
        s.roll(h, 180.0 - turn * 0.6, 0.8, Ease::Soft);
        s.wait(h, m.secsish(0.9));
        s.roll(h, 0.0, 0.7, Ease::Soft);
        s.point(h, Way::dir([-0.62, -0.74, 0.05]), 0.7);
        s.over(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.08, 0.13, -0.04)), m.secsish(0.9), Ease::Soft, [0.10, 0.10, -0.05]);
        hides(s, w.held, h.t);
        shows(s, b, h.t);
    }
    if !bad { return sent(s, w, a, 1.15); }
    // ---- an eye has run shut: it goes back, over the rim
    f.makes(s, h.t, 0.2, &CUP, Ease::Snap);
    s.point(h, Way::dir([-0.60, -0.74, -0.10]), 0.25);
    s.to(h, Spot::on(b, [0.10, 0.13, -0.06]), m.secsish(0.3), Ease::Soft);
    let q = h.t;
    s.go(b, Dof::Y, q, 0.30, 0.46, Ease::Out);
    s.go(b, Dof::Z, q, 0.62, 1.30, Ease::Line);
    s.go(b, Dof::RX, q, 0.62, 200.0, Ease::Line);
    let v = s.go(b, Dof::Y, q + 0.30, 0.32, -0.30, Ease::Drop);
    s.to(h, Spot::At(Vec3::from(LIES) + Vec3::new(0.24, 0.55, 0.30)), 0.30, Ease::Out);
    s.sound(v, "arm.mill.clank", Spot::At(Vec3::from(TRAY)), 0.8, 0.8);
    hides(s, b, v);
    v
}

/// Three weights. They roll of themselves; the hand stops the last with one finger, and thinks about it.
fn weights(s: &mut Score, w: &Parts, a: &mut Fist, there: f32, n: usize, done: u32) -> f32 {
    let b = w.batch;
    let (h, f, m) = (&mut a.h, &a.f, &a.m);
    if n == 1 || s.dice.chance(0.12) { s.say(there + 0.4, Staff, "weights"); }
    let mut order = [0usize, 1, 2];
    s.dice.shuffle(&mut order);
    f.makes(s, h.t, 0.3, &POINT, Ease::Soft);
    s.point(h, Way::dir([-0.35, -0.92, 0.08]), 0.3);
    let mut t = there + 0.2;
    let mut end = t;
    for (q, i) in order.into_iter().enumerate() {
        let x = 0.26 - 0.26 * i as f32;
        let at = Spot::on(b, [x + 0.07, 0.21, 0.0]);
        h.t = h.t.max(t - 0.2);
        s.to(h, at.off([0.0, 0.07, 0.0]), m.secsish(0.24), Ease::Soft);
        s.to(h, at, 0.08, Ease::Hit);
        s.sound(h.t, "arm.mill.tap", at, 0.35, 1.0 + 0.12 * q as f32);
        if q == 2 { s.wait(h, m.secsish(0.2 + 0.7 * m.cruel)); }
        let go = h.t + 0.05;
        w.counts(s, go, 0.2, done + q as u32 + 1);
        s.to(h, at.off([0.02, 0.12, 0.05]), 0.12, Ease::Out);
        // the slope has it: turned across, so that it rolls
        let turns = 90.0 * s.dice.sign();
        end = f32::max(end, slides(s, w.lead[i], go, Vec3::new(x, -0.005, 0.0), turns, true));
        t = go + s.dice.range(0.35, 0.8);
    }
    hides(s, b, end + 0.01);
    end
}
