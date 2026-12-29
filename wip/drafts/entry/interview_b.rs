
// ------------------------------------------------------------------------------------------------ what it does by itself

/// Its parts, by number.
#[derive(Clone, Copy)]
struct Office {
    drawer: [Id; 13], flap: [Id; 16], bead: [Id; 9], bar: [Id; BARS], carriage: Id, sheet: Id, chest: Id, registrar: Id, needle: [Id; 3], drum: Id, stamp: [Id; 4], teeth: [Id; 2], lid: Id, capsule: Id,
    pane: usize, shade: Id, sleeve: Id, hat: Id, lamp: usize, light: usize, at: Id, to: Id, a: usize, b: usize, far: Id, end: Id, thing: [Id; 5], copy: [Id; 3], chair: Id, you: Id, near: Id,
}
impl Office {
    fn of(rig: &Rig) -> Office {
        let b = |n: &str| rig.bone(n);
        let l = |n: &str| { let b = rig.bone(n); rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) };
        Office {
            drawer: DRAWER.map(b), flap: FLAP.map(b), bead: BEAD.map(b), bar: BAR.map(b), carriage: b("carriage"), sheet: b("sheet"), chest: b("chest"), registrar: b("registrar"), needle: NEEDLE.map(b), drum: b("drum"), stamp: STAMP.map(b), teeth: [b("teeth.a"), b("teeth.b")],
            lid: b("lid"), capsule: b("capsule"), pane: l("pane"), shade: b("shade"), sleeve: b("shade.arm"), hat: b("shade.hat"), lamp: rig.arm("lamp"), light: l("lamp.tool"), at: b("lamp.at"), to: b("lamp.to"), a: rig.arm("left"), b: rig.arm("right"), far: b("long.box"), end: b("long.end"),
            thing: THING.map(b), copy: COPY.map(b), chair: b("chair"), you: b("you"), near: b("you.near"),
        }
    }
}
/// Somewhere between two places, begun and ended gently.
fn soft(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// How far the Registrar has to turn its head, and how far down it looks, to look at a place in the room.
fn faces(to: Vec3) -> [f32; 2] {
    let d = to - there([0.0, 2.35, -0.10]);
    let yaw = ((-d.x).atan2(-d.z).to_degrees() - YAW + 180.0).rem_euclid(360.0) - 180.0;
    [yaw.clamp(-62.0, 62.0), d.y.atan2(d.x.hypot(d.z)).to_degrees().clamp(-42.0, 24.0)]
}
/// So far the shadow behind the door has sunk into its chair.
const SITS: f32 = -0.34;

fn habit(rig: &Rig, sp: &Spec, p: &mut Pose, n: &Now) {
    idle::knows(rig, p, n, [[-1.0, 1.4, -2.25], [1.5, 2.3, -1.75]]);
    throat::alive(rig, p, n, 0);
    let q = Office::of(rig);
    let (c, sd) = (n.clock, n.seed as u64);
    let own = idle(n);
    let near = since(n.clocks.near.max(n.clocks.stare), 0.7, 1.4) * own;
    let m = &n.heads[0];
    let rest = |b: Id| Vec3::from(rig.bones[b as usize].rest.translation);
    let free = n.t.is_none();
    // ---- a drawer opens, thinks about it, and thinks better of it; somewhere, now and then, and never two
    for (i, b) in q.drawer.into_iter().enumerate() {
        let every = 33.0 + (mix(i as u64 ^ sd) % 29) as f32;
        let t = c + (mix(i as u64 * 7 + 3) % 61) as f32;
        let x = t.rem_euclid(every);
        let far = 0.08 + 0.26 * (mix((t / every) as u64 ^ (i as u64) << 9) % 100) as f32 / 100.0;
        let z = far * soft(x / 1.6) * (1.0 - soft((x - 2.9) / 0.22)) * own;
        // (somebody has come: all of them move a little, as people do who have been talking about one)
        let stirs = 0.035 * near * soft(1.0 - ((n.clocks.near - 0.08 * i as f32) / 0.8 - 1.0).abs());
        p.slide(b, Vec3::NEG_Z * (z + stirs));
    }
    p.grow[q.far as usize].y *= 0.004;
    if free {
        for b in q.thing.into_iter().chain(q.bead).chain(q.copy) { p.grow[b as usize] = Vec3::splat(GONE); }
        p.grow[q.capsule as usize] = Vec3::splat(GONE);
    }
    // ---- the board says who is next. Whoever comes is asked for their name
    let asks = (since(n.clocks.near.max(n.clocks.stare) - 0.35, 0.05, 0.4) > 0.5 && own > 0.5) as usize;
    for (i, b) in q.flap.into_iter().enumerate() { if i != asks { p.grow[b as usize] = Vec3::splat(GONE); } }
    if asks == 1 { p.turn(q.flap[1], Vec3::X, 80.0 * (1.0 - Ease::Hit.at((n.clocks.near.max(n.clocks.stare) - 0.38) / 0.22))); }
    // ---- its ribs lie open like a fan, and breathe; and sometimes a word writes itself, that was said there once
    let every = 11.0 + (sd % 4) as f32;
    let (word, x) = ((c / every) as u64, c.rem_euclid(every));
    let letters = 4 + (mix(word ^ sd) % 5) as i32;
    for (i, b) in q.bar.into_iter().enumerate() {
        let mut k = 0.0f32;
        for l in 0..letters { if (mix(word * 31 + l as u64) % BARS as u64) as usize == i { let u = (x - 1.0 - 0.19 * l as f32) / 0.17; if (0.0..1.0).contains(&u) { k = k.max(if u < 0.28 { u / 0.28 } else { 1.0 - (u - 0.28) / 0.72 }); } } }
        // (it types your name, before you have said it)
        if near > 0.5 && n.clocks.near > 1.2 { let u = ((n.clocks.near - 1.2) - 0.13 * ((i * 5) % BARS) as f32) / 0.15; if (0.0..1.0).contains(&u) { k = k.max(if u < 0.28 { u / 0.28 } else { 1.0 - (u - 0.28) / 0.72 }); } }
        p.turn(b, Vec3::X, 2.6 * (c * 1.4 - i as f32 * 0.35).sin() - 9.0 * near + stroke(i) * k * own);
    }
    p.slide(q.carriage, Vec3::X * (0.12 * stir(c * 0.09, sd ^ 11) - 0.05 * soft((x - 1.0) / 1.4)) * own);
    p.grow[q.sheet as usize].y *= 0.72 + 0.03 * stir(c * 0.2, sd ^ 12);
    let breath = (c * 1.4).sin();
    p.grow[q.chest as usize] *= Vec3::new(1.0 + 0.018 * breath, 1.0, 1.0 + 0.028 * breath);
    // ---- the needles draw, though nobody says anything; three little teeth
    for (i, b) in q.needle.into_iter().enumerate() { p.turn(b, Vec3::Y, 5.0 * stir(c * (1.6 + 0.3 * i as f32), sd ^ (20 + i as u64)) + 2.0 * stir(c * 9.0, sd ^ (30 + i as u64)) * (0.4 + m.fear) + 11.0 * near * stir(c * 6.0, sd ^ (40 + i as u64))); }
    p.turn(q.drum, Vec3::X, -(n.run * 13.0).rem_euclid(360.0));
    let bites = { let x = (c + 9.0).rem_euclid(37.0); if x < 0.9 { (x * 34.0).sin().abs() * 0.010 } else { 0.0 } };
    for (i, b) in q.teeth.into_iter().enumerate() { p.slide(b, Vec3::Y * if i == 0 { -bites } else { bites } * own); }
    // ---- it looks at its work; up, if somebody is there; and when it is afraid, at the drawers
    let looks = |at: Vec3| faces(at);
    let work = [6.0 * stir(c * 0.23, sd ^ 51), -31.0 + 4.0 * stir(c * 0.31, sd ^ 52)];
    let you = looks(n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0)));
    let up = near.max(0.7 * own * soft(stir(c * 0.11, sd ^ 53) * 3.0 - 1.0));
    let (yaw, pitch) = (work[0] + (you[0] - work[0]) * up, work[1] + (you[1] - work[1]) * up);
    p.turn(q.registrar, Vec3::X, pitch);
    p.turn(q.registrar, Vec3::Y, yaw);
    p.turn(q.registrar, Vec3::Z, 5.0 * near * (c * 0.7).sin() + 3.0 * stir(c * 0.17, sd ^ 54));
    // ---- the lamp goes round the room by itself: over the sheet, to a drawer that has moved, to the door; it bends down to the chair. And then it has seen you
    let g = c / 4.6 + sd as f32 * 0.37;
    let place = |i: i64| -> (Vec3, Vec3) {
        [(there([0.05, 1.98, -0.95]), there([0.0, 1.30, -0.55])), (Vec3::new(-0.55, 1.95, 0.55), Vec3::new(-0.9, 1.9, 2.2)), (Vec3::new(0.10, 1.35, -0.95), Vec3::new(ASIDE, 0.50, -0.75)), (Vec3::new(-0.2, 2.05, -0.2), Vec3::new(2.5, 1.6, 2.1)), (there([0.55, 1.75, -1.05]), there([0.74, 1.10, -0.75])), (Vec3::new(-0.85, 2.05, -1.55), Vec3::new(1.4, 2.4, -2.6)), (there([-0.70, 1.65, -1.15]), there([-0.60, 0.95, -0.85]))][(mix(i as u64 ^ sd << 7) % 7) as usize]
    };
    let (a, b) = (place(g.floor() as i64 - 1), place(g.floor() as i64));
    let k = soft(g.fract() * 4.6 / 1.7);
    let sway = Vec3::new(stir(c * 0.6, sd ^ 61), stir(c * 0.5, sd ^ 62), stir(c * 0.55, sd ^ 63)) * 0.035;
    let eyes = n.eyes.unwrap_or(Vec3::new(0.0, 1.6, -5.0));
    let at = a.0.lerp(b.0, k) + Vec3::Y * 0.22 * (k * PI).sin() + sway;
    let to = a.1.lerp(b.1, k);
    let (at, to) = (at.lerp(rest(q.near) + p.slide[q.near as usize] + Vec3::new(-0.25, 0.10, 0.35) + sway, near), to.lerp(eyes, near));
    p.slide(q.at, at - rest(q.at));
    p.slide(q.to, to - rest(q.to));
    let (s, w) = (Spot::On(q.at, Vec3::ZERO), Way::To(Spot::On(q.to, Vec3::ZERO)));
    p.reach[q.lamp] = Some(crate::rig::Reach { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, way: (w, w, 1.0), roll: 0.0, open: 0.0, shake: Vec3::ZERO });
    p.lamp[q.light] = 0.86 + 0.05 * stir(c * 2.0, sd ^ 64) + 0.35 * near;
    // ---- behind the pane somebody sits, and turns over a page
    p.lamp[q.pane] = 0.34 + 0.05 * stir(c * 0.8, sd ^ 71);
    let page = { let x = (c + 4.0).rem_euclid(21.0); if x < 1.4 { (x / 1.4 * PI).sin() } else { 0.0 } };
    p.slide(q.shade, Vec3::new(0.03 * stir(c * 0.2, sd ^ 72), SITS + 0.012 * (c * 1.1).sin(), 0.0));
    p.turn(q.shade, Vec3::Z, 3.0 * stir(c * 0.15, sd ^ 73));
    p.turn(q.sleeve, Vec3::Z, -24.0 - 46.0 * page);
    dock::habit(rig, p, n);
    // ---- and its hands
    idle::acts(rig, sp, p, n, "interview", 13.0, &|s, i| act(s, rig, i));
    if free { idle::notices(rig, sp, p, n, "interview", &|s| notice(s, rig)); }
}

/// What hands do on a desk.
fn act(s: &mut Score, rig: &Rig, i: u64) {
    let q = Office::of(rig);
    let (mut a, mut b) = (s.hand_at(q.a, 0.4), s.hand_at(q.b, 0.6));
    match (i + s.dice.below(2) as u64) % 4 {
        // ---- one finger after another, and again: it waits
        0 => for _ in 0..s.dice.int(3, 6) { for v in [0.55f32, 0.15] { s.open(&b, v, 0.12, Ease::Hit); s.wait(&mut b, 0.16); s.sound(b.t, "arm.mill.finger", Spot::At(there([-0.66, 0.96, -0.6])), 0.18, 1.0 + 0.1 * v); } let w = s.dice.range(0.3, 1.1); s.wait(&mut b, w); },
        // ---- the stamps are not quite in line
        1 => {
            let n = s.dice.below(4);
            let at = there([-0.40 - 0.13 * n as f32, 1.07, -0.86]);
            s.point(&b, Way::Dir(there([0.0, -1.0, -0.35]) - Vec3::from(DESK)), 0.5);
            s.open(&b, 0.6, 0.4, Ease::Soft);
            s.to(&mut b, Spot::At(at + Vec3::Y * 0.10), 0.9, Ease::Soft);
            s.to(&mut b, Spot::At(at), 0.35, Ease::Oil);
            s.open(&b, 0.15, 0.2, Ease::Soft);
            s.wait(&mut b, 0.25);
            let d = s.dice.range(-14.0, 14.0);
            s.go(q.stamp[n], Dof::RY, b.t, 0.4, d, Ease::Soft);
            s.go(q.stamp[n], Dof::RY, b.t + 0.7, 0.4, 0.0, Ease::Soft);
            s.roll(&b, d, 0.4, Ease::Soft);
            s.wait(&mut b, 0.7);
            s.roll(&b, 0.0, 0.4, Ease::Soft);
            s.wait(&mut b, 0.6);
            s.open(&b, 0.6, 0.2, Ease::Out);
            s.to(&mut b, Spot::At(at + Vec3::Y * 0.10), 0.4, Ease::Soft);
            s.home(&mut b, 0.9);
        }
        // ---- it folds them; and unfolds them
        2 => {
            for (h, x) in [(&mut a, 1.0f32), (&mut b, -1.0)] { s.point(h, Way::Dir(there([-x * 0.9, -0.35, -0.25]) - Vec3::from(DESK)), 0.9); s.open(h, 0.35, 0.6, Ease::Soft); s.to(h, Spot::At(there([x * 0.075, 1.075 + 0.02 * x, -0.93])), 1.4, Ease::Soft); s.open(h, 0.08, 0.5, Ease::Soft); s.wait(h, 5.0); s.open(h, 0.4, 0.4, Ease::Soft); s.home(h, 1.3); }
        }
        // ---- it takes the sheet by its corner, draws it straight, and reads what is on it. It has been read before
        _ => {
            let at = there([0.16, 1.62, -0.50]);
            s.point(&a, Way::Dir(there([-0.45, 0.25, -0.75]) - Vec3::from(DESK)), 0.7);
            s.open(&a, 0.6, 0.4, Ease::Soft);
            s.to(&mut a, Spot::At(at + there([0.16, 0.0, 0.14]) - Vec3::from(DESK)), 1.0, Ease::Soft);
            s.to(&mut a, Spot::At(at), 0.35, Ease::Oil);
            s.open(&a, 0.10, 0.2, Ease::Soft);
            s.sound(a.t, "arm.mill.rustle", Spot::At(at), 0.25, 1.1);
            for _ in 0..3 { let d = [s.dice.range(-0.03, 0.03), s.dice.range(-0.01, 0.03), 0.0]; s.to(&mut a, Spot::At(at).off(d), 0.7, Ease::Soft); let w = s.dice.range(0.4, 1.1); s.wait(&mut a, w); }
            s.open(&a, 0.6, 0.2, Ease::Out);
            s.home(&mut a, 1.2);
        }
    }
}
/// Somebody has come. It holds out a hand towards the chair.
fn notice(s: &mut Score, rig: &Rig) {
    let q = Office::of(rig);
    let mut b = s.hand_at(q.b, 0.4);
    let mut a = s.hand_at(q.a, 1.0);
    let way = |p: P3| Way::Dir(there(p) - Vec3::from(DESK));
    s.point(&b, way([0.62, 0.02, -0.80]), 0.7);
    s.open(&b, 0.85, 0.5, Ease::Soft);
    s.to(&mut b, Spot::At(there([-0.42, 1.36, -1.02])), 1.1, Ease::Soft);
    s.roll(&b, 140.0, 0.9, Ease::Soft);
    s.wait(&mut b, 1.6);
    for _ in 0..2 { s.to(&mut b, Spot::At(there([-0.42, 1.33, -1.05])), 0.3, Ease::Soft); s.to(&mut b, Spot::At(there([-0.42, 1.37, -1.01])), 0.4, Ease::Soft); s.wait(&mut b, 0.9); }
    // (and takes up the sheet meanwhile)
    s.point(&a, way([-0.45, 0.25, -0.75]), 0.6);
    s.to(&mut a, Spot::At(there([0.19, 1.60, -0.48])), 1.0, Ease::Soft);
    s.open(&a, 0.10, 0.2, Ease::Soft);
    s.wait(&mut a, 3.0);
    let end = b.t.max(a.t) + 3.0;
    s.end(end);
}

// ------------------------------------------------------------------------------------------------ what is asked

/// One who asks, and one who is asked.
struct Interview<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Office,
    d: dock::Dock,
    c: f32,
    /// how much larger than most they are; how long everything takes
    k: f32,
    slow: f32,
    lamp: Hand,
    a: Hand,
    b: Hand,
    t: f32,
    wakes: bool,
    /// which question stands on the board; where the roller is, and how many lines there are on the sheet
    asked: usize,
    col: f32,
    lines: f32,
    /// nothing of it is ever written: the ribbon is dry, and nobody says so
    dry: bool,
    looks: Vec<(f32, Spot)>,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    if j.has == 0 { s.end(1.0); return s.done(); }
    let q = Office::of(rig);
    let c = j.cruel.clamp(0.0, 1.0);
    let slow = s.dice.range(0.90, 1.10) * (0.84 + 0.36 * c);
    let mut o = Interview { rig, j, q, d: dock::Dock::of(rig), c, k: (j.tall / 1.65).clamp(0.6, 2.0), slow, lamp: s.hand(q.lamp), a: s.hand(q.a), b: s.hand(q.b), t: 0.0, wakes: j.awake && j.has & Part::Head.bit() != 0, asked: 0, col: 0.20, lines: 0.0, dry: false, looks: vec![] };
    o.dry = c < 0.35 && s.dice.chance(0.4);
    o.begins(&mut s);
    match j.option { 0 => o.particulars(&mut s), 1 => o.who_else(&mut s), 2 => o.skills(&mut s), 3 => o.sane(&mut s), _ => o.statement(&mut s) }
    let end = o.leaves(&mut s);
    let mut v = std::mem::take(&mut o.looks);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (t, at) in v { s.sees(0, t.max(0.0), Some(at)); }
    s.long = end;
    s.done()
}

impl Interview<'_> {
    // ------------------------------------------------------------- where everybody is

    /// Where their face is once they hang before the desk.
    fn face(&self) -> Vec3 {
        let deg = LOOKS.to_radians();
        let seat = 1.42 - (self.k - 1.0) * 0.26 + (dock::DROP - self.drop());
        Vec3::new(ASIDE, seat, dock::DOCK[2]) + Quat::from_rotation_y(deg) * Vec3::new(0.0, 0.678, -0.165) * self.k
    }
    /// So far they are let down: until their feet are over the chair, whatever their size.
    fn drop(&self) -> f32 {
        dock::DROP.min(3.19 - (self.k - 1.0) * 0.26 - 0.77 * self.k - 0.12)
    }
    /// A place before their face: so far off, so many degrees round to the gallery from the way they look, so many up.
    fn before(&self, far: f32, round: f32, up: f32) -> Vec3 {
        let (a, b) = ((LOOKS - round).to_radians(), up.to_radians());
        self.face() + Vec3::new(-a.sin() * b.cos(), b.sin(), -a.cos() * b.cos()) * far
    }
    fn look(&mut self, t: f32, at: Spot) {
        if self.wakes { self.looks.push((t, at)); }
    }
    fn shade(&self) -> Spot { Spot::On(self.rig.arms[self.q.lamp].tool, Vec3::NEG_Y * 0.1) }
    fn eyes(&self) -> Spot { Spot::On(self.q.registrar, Vec3::new(0.0, 0.34, -0.25)) }
    fn you(&self) -> Spot { Spot::On(self.q.you, Vec3::ZERO) }
    fn way(&self, p: P3) -> Way { Way::Dir(there(p) - Vec3::from(DESK)) }

    // ------------------------------------------------------------- what the room does

    /// The lamp goes there with its mouth and shines on something.
    fn shines(&mut self, s: &mut Score, at: Vec3, to: Way, secs: f32, e: Ease) {
        let mut h = self.lamp;
        s.point(&h, to, secs * 0.7);
        s.to(&mut h, Spot::At(at), secs * self.slow, e);
        self.lamp = h;
    }
    fn on_them(&self) -> Way {
        Way::To(Spot::At(self.face()))
    }
    /// The board turns over: another question.
    fn asks(&mut self, s: &mut Score, t: f32, n: usize) -> f32 {
        let (was, now) = (self.q.flap[self.asked], self.q.flap[n]);
        if n == self.asked {
            // (the same again)
            s.go(now, Dof::RX, t, 0.10, 34.0, Ease::Out);
            let e = s.go(now, Dof::RX, t + 0.10, 0.14, 0.0, Ease::Hit);
            s.sound(e - 0.03, "arm.mill.flapdown", Spot::On(now, Vec3::ZERO), 0.5, 0.95);
            return e;
        }
        s.go(was, Dof::RX, t, 0.14, 88.0, Ease::In);
        s.go(was, Dof::Size, t + 0.14, 0.01, -1.0, Ease::Line);
        s.go(now, Dof::RX, t + 0.05, 0.01, 88.0, Ease::Line);
        s.go(now, Dof::Size, t + 0.12, 0.01, 0.0, Ease::Line);
        let e = s.go(now, Dof::RX, t + 0.14, 0.18, 0.0, Ease::Hit);
        s.sound(e - 0.04, "arm.mill.flapdown", Spot::On(now, Vec3::ZERO), 0.6, 0.85);
        self.asked = n;
        e
    }
    /// The Registrar turns its head to something in the room.
    fn turns(&self, s: &mut Score, t: f32, secs: f32, to: Vec3) {
        let [yaw, pitch] = faces(to);
        s.go(self.q.registrar, Dof::RY, t, secs, yaw, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t, secs, pitch, Ease::Soft);
    }
    fn at_work(&self, s: &mut Score, t: f32) {
        s.go(self.q.registrar, Dof::RY, t, 0.5, 0.0, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t, 0.5, -30.0, Ease::Soft);
    }
    /// It types, so long and so many letters a second. One rib after another strikes, and at the end of a line the roller runs home. Says when it has done.
    fn types(&mut self, s: &mut Score, t: f32, secs: f32, rate: f32, loud: f32) -> f32 {
        let (mut t, end) = (t, t + secs);
        let mut last = [usize::MAX; 2];
        let mut n = 0;
        let platen = Spot::On(self.q.carriage, Vec3::ZERO);
        while t < end {
            let mut i = s.dice.below(BARS);
            while last.contains(&i) { i = s.dice.below(BARS); }
            last = [last[1], i];
            self.strikes(s, i, t, 1.0);
            if n % 2 == 0 { s.sound(t + 0.045, "arm.mill.type", platen, loud * s.dice.range(0.8, 1.1), 0.92 + 0.02 * (i % 9) as f32); }
            self.col -= 0.011;
            if n % 3 == 2 { s.go(self.q.carriage, Dof::X, t + 0.05, 0.05, self.col, Ease::Hit); }
            if self.col < -0.20 { t = self.home(s, t + 0.10); }
            // (it stops now and then, to think of a word)
            t += s.dice.range(0.75, 1.3) / rate * if s.dice.chance(0.07) { 4.0 } else { 1.0 };
            n += 1;
        }
        t
    }
    /// A rib comes over, strikes, and goes back.
    fn strikes(&self, s: &mut Score, i: usize, t: f32, k: f32) {
        s.go(self.q.bar[i], Dof::RX, t, 0.045, stroke(i) * k, Ease::Hit);
        s.go(self.q.bar[i], Dof::RX, t + 0.055, 0.11, 0.0, Ease::Out);
    }
    /// The roller runs back to where a line begins; the sheet goes on by one.
    fn home(&mut self, s: &mut Score, t: f32) -> f32 {
        self.col = 0.20;
        self.lines += 1.0;
        let e = s.go(self.q.carriage, Dof::X, t, 0.26, self.col, Ease::Hit);
        s.go(self.q.sheet, Dof::Long, t + 0.10, 0.16, (-0.90 + 0.13 * self.lines).min(0.35), Ease::Hit);
        s.sound(t, "arm.mill.home", Spot::On(self.q.carriage, Vec3::ZERO), 0.5, 1.0);
        e + 0.05
    }
    /// The needles: so long, so far out, so fast.
    fn draws(&self, s: &mut Score, t: f32, secs: f32, wide: f32, rate: f32) {
        for (i, b) in self.q.needle.into_iter().enumerate() {
            let mut q = t + 0.02 * i as f32;
            let mut x = 1.0;
            while q < t + secs { let long = s.dice.range(0.7, 1.3) / rate; let v = x * wide * s.dice.range(0.35, 1.0); q = s.go(b, Dof::RY, q, long, v, Ease::Line); x = -x; }
            s.go(b, Dof::RY, q, 0.2, 0.0, Ease::Soft);
        }
        s.hum(t, secs, "arm.on.mill.needles", Spot::On(self.q.needle[1], Vec3::ZERO), 0.25 + wide * 0.02, 0.9 + rate * 0.02);
    }
    /// They say something, and it goes on so long.
    fn says(&self, s: &mut Score, t: f32, about: &'static str, secs: f32, loud: f32) {
        s.say(t, Voice::Victim, about);
        if !self.wakes { return; }
        let mut q = t;
        while q < t + secs { let v = loud * s.dice.range(0.30, 1.0); s.lips(0, q, 0.08, Some(v)); q += s.dice.range(0.10, 0.19); }
        s.lips(0, t + secs, 0.12, Some(0.0));
        s.lips(0, t + secs + 0.15, 0.0, None);
    }
    /// A drawer comes out so far, or goes in again.
    fn drawer(&self, s: &mut Score, n: usize, t: f32, secs: f32, far: f32) -> f32 {
        let e = s.go(self.q.drawer[n], Dof::Z, t, secs, -far, if far > 0.0 { Ease::Oil } else { Ease::Hit });
        s.sound(if far > 0.0 { t } else { e - 0.02 }, "arm.mill.drawer", Spot::On(self.q.drawer[n], Vec3::ZERO), if far > 0.0 { 0.35 } else { 0.6 }, 0.9 + 0.02 * n as f32);
        e
    }
    /// The long one comes out of the wall, past the side of their head, until its end is before their eyes; or it goes so far back.
    fn comes_out(&self, s: &mut Score, t: f32, secs: f32, share: f32, e: Ease) -> f32 {
        s.go(self.q.far, Dof::Long, t, secs, share - 0.996, e);
        let e = s.go(self.q.end, Dof::Z, t, secs, -COMES * share, e);
        s.hum_to(t, secs, "arm.on.mill.rollers", Spot::On(self.q.end, Vec3::ZERO), [0.4, 0.5], [0.8, 1.0]);
        s.sound(e - 0.02, "arm.mill.carrier_stop", Spot::On(self.q.end, Vec3::ZERO), 0.35, 1.2);
        e
    }
    fn lies(&self, s: &mut Score, n: usize, t: f32, yes: bool) {
        s.go(self.q.thing[n], Dof::Size, t, 0.02, if yes { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// The left of its hands draws the sheet out of the roller. From then on it has it.
    fn takes_sheet(&mut self, s: &mut Score, t: f32, copy: usize) -> f32 {
        let (q, rig) = (self.q, self.rig);
        let mut h = self.a;
        h.t = h.t.max(t);
        let top = Spot::On(q.carriage, there([0.10, 0.34, 0.02]) - Vec3::from(DESK));
        s.point(&h, self.way([-0.45, -0.10, -0.80]), 0.5);
        s.open(&h, 0.6, 0.3, Ease::Soft);
        let at = Vec3::new(0.10, 1.55, -0.50);
        s.to(&mut h, Spot::At(there([at.x + 0.12, at.y + 0.05, at.z + 0.18])), 0.55 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(there(at.into())), 0.25, Ease::Oil);
        s.open(&h, 0.06, 0.14, Ease::Hit);
        s.wait(&mut h, 0.16);
        let _ = top;
        s.sound(h.t, "arm.mill.strip", Spot::At(there(at.into())), 0.5, 1.0);
        s.go(q.sheet, Dof::Long, h.t, 0.12, -0.97, Ease::Hit);
        self.lines = 0.0;
        let c = q.copy[copy];
        s.rides(rig, c, h.t - 0.01, 0.02, Spot::On(rig.arms[q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Line, [0.0; 3]);
        s.go(c, Dof::Size, h.t, 0.02, 0.0, Ease::Line);
        s.to(&mut h, Spot::At(there([at.x + 0.10, at.y + 0.30, at.z + 0.06])), 0.30, Ease::Out);
        self.a = h;
        h.t
    }
    /// It is rolled up, put into the brass mouth; and gone.
    fn up_the_tube(&mut self, s: &mut Score, copy: usize) -> f32 {
        let (q, mut h) = (self.q, self.a);
        let mouth = there([1.02, 1.36, -0.20]);
        s.go(q.lid, Dof::RX, h.t, 0.4, 84.0, Ease::Soft);
        s.point(&h, Way::Dir(Vec3::NEG_Y), 0.5);
        s.to(&mut h, Spot::At(mouth + Vec3::Y * 0.34), 0.60 * self.slow, Ease::Soft);
        let c = q.copy[copy];
        s.go(c, Dof::Size, h.t - 0.25, 0.25, -1.0, Ease::Soft);
        s.set(q.capsule, Dof::Size, -1.0);
        s.go(q.capsule, Dof::Y, 0.0, 0.01, 0.26, Ease::Line);
        s.go(q.capsule, Dof::Size, h.t - 0.15, 0.15, 0.0, Ease::Soft);
        s.go(q.capsule, Dof::Y, h.t, 0.30, 0.02, Ease::Drop);
        s.open(&h, 0.8, 0.2, Ease::Out);
        s.wait(&mut h, 0.3);
        s.go(q.lid, Dof::RX, h.t, 0.22, 0.0, Ease::Hit);
        s.sound(h.t + 0.20, "arm.mill.lid", Spot::At(mouth), 0.5, 1.2);
        // (for a moment nothing happens)
        let t = h.t + 0.55;
        s.sound(t, "arm.mill.tube", Spot::At(mouth), 0.8, 1.0);
        s.go(q.capsule, Dof::Y, t, 0.42, 1.36, Ease::In);
        s.go(q.capsule, Dof::Size, t + 0.42, 0.02, -1.0, Ease::Line);
        s.go(q.registrar, Dof::RX, t, 0.35, 14.0, Ease::Soft);
        s.home(&mut h, 1.0);
        self.a = h;
        t + 0.42
    }
    /// Behind the pane a light goes on. Somebody gets up, takes down a hat, puts on a coat; and goes.
    fn puts_a_coat_on(&mut self, s: &mut Score, t: f32) -> f32 {
        let q = self.q;
        let door = Spot::at([2.5, 1.7, 2.1]);
        s.sound(t, "arm.mill.bell_one", door, 0.6, 1.1);
        for (dt, v) in [(0.0, 0.9f32), (0.07, 0.2), (0.14, 1.25)] { s.lamp(q.pane, t + dt, 0.03, v); }
        self.look(t + 0.35, door);
        let t = t + 0.8;
        s.go(q.shade, Dof::Y, t, 0.9, 0.0, Ease::Soft);
        s.go(q.shade, Dof::RZ, t, 0.5, 5.0, Ease::Soft);
        s.go(q.shade, Dof::RZ, t + 0.5, 0.5, 0.0, Ease::Soft);
        // the hat
        s.go(q.sleeve, Dof::RZ, t + 0.9, 0.7, 168.0, Ease::Soft);
        let u = t + 1.75;
        s.go(q.hat, Dof::X, u, 0.7, -0.235, Ease::Soft);
        s.go(q.hat, Dof::Y, u, 0.35, 0.05, Ease::Out);
        s.go(q.hat, Dof::Y, u + 0.35, 0.35, -0.075, Ease::In);
        s.go(q.sleeve, Dof::RZ, u + 0.1, 0.7, 205.0, Ease::Soft);
        s.go(q.sleeve, Dof::RZ, u + 0.9, 0.6, 20.0, Ease::Soft);
        // the coat: one shoulder, the other; and it is somebody larger
        let v = u + 1.6;
        for (n, w) in [(0usize, 0.10f32), (1, 0.20)] { let t = v + 0.55 * n as f32; s.go(q.shade, Dof::RZ, t, 0.25, if n == 0 { 7.0 } else { -7.0 }, Ease::Soft); s.go(q.shade, Dof::RZ, t + 0.25, 0.3, 0.0, Ease::Soft); s.go(q.shade, Dof::Wide, t, 0.5, w, Ease::Soft); }
        s.sound(v, "arm.mill.felt", door, 0.3, 0.7);
        // it turns, and is gone
        let w = v + 1.35;
        s.go(q.shade, Dof::Wide, w, 0.4, -0.45, Ease::Soft);
        s.go(q.hat, Dof::Wide, w, 0.4, -0.35, Ease::Soft);
        s.go(q.shade, Dof::X, w + 0.1, 0.8, 0.40, Ease::In);
        s.go(q.hat, Dof::X, w + 0.1, 0.8, 0.165, Ease::In);
        for b in [q.shade, q.hat] { s.go(b, Dof::Size, w + 0.85, 0.05, -1.0, Ease::Line); }
        s.lamp(q.pane, w + 0.8, 0.10, 0.10);
        s.sound(w + 0.9, "arm.mill.door", door, 0.6, 0.9);
        for n in 0..6 { s.sound(w + 1.3 + 0.52 * n as f32, "arm.mill.sole", Spot::at([2.8 + 0.5 * n as f32, 0.2, 2.8 + 0.3 * n as f32]), 0.45 - 0.06 * n as f32, 0.9 + 0.05 * (n % 2) as f32); }
        w + 1.0
    }
