
// ------------------------------------------------------------------------------------------------ what it does with what lies there

/// The strap goes from the desk to a place on the belt: round by the side, and turning as it goes, so that it always has its root behind it.
fn goes_out(s: &mut Score, rig: &Rig, t: f32, long: f32, to: Vec3) -> f32 {
    let (tip, l) = (rig.bone("tip"), Vec3::from(LAID));
    let d = to - l;
    s.go(tip, Dof::X, t, long * 0.75, d.x, Ease::Soft);
    s.go(tip, Dof::Z, t + long * 0.12, long * 0.88, d.z, Ease::Soft);
    s.go(tip, Dof::Y, t, long * 0.40, 0.13, Ease::Out);
    s.go(tip, Dof::Y, t + long * 0.45, long * 0.55, d.y, Ease::Soft);
    s.go(tip, Dof::RY, t, long * 0.9, -139.0, Ease::Soft);
    s.pays(rig, rig.cord("strap"), t, long * 0.8, STRAP * 0.93, Ease::Soft);
    s.hum(t, long, "arm.on.mill.belt", Spot::on(tip, [0.0; 3]), 0.35, 1.3);
    t + long
}
/// And back again; `to`: how far beside the place where it always lies.
fn comes_back(s: &mut Score, rig: &Rig, t: f32, long: f32, to: Vec3) -> f32 {
    let tip = rig.bone("tip");
    s.go(tip, Dof::Y, t, long * 0.35, 0.10 + to.y, Ease::Out);
    s.go(tip, Dof::Z, t + long * 0.05, long * 0.90, to.z, Ease::Soft);
    s.go(tip, Dof::X, t + long * 0.20, long * 0.80, to.x, Ease::Soft);
    s.go(tip, Dof::Y, t + long * 0.60, long * 0.40, to.y, Ease::Soft);
    s.go(tip, Dof::RY, t + long * 0.10, long * 0.90, 0.0, Ease::Soft);
    s.pays(rig, rig.cord("strap"), t + long * 0.15, long * 0.85, SHORT, Ease::Soft);
    s.hum(t, long, "arm.on.mill.belt", Spot::on(tip, [0.0; 3]), 0.35, 1.1);
    t + long
}
fn settles_down(s: &mut Score, rig: &Rig, t: f32, long: f32) { let tip = rig.bone("tip"); for d in [Dof::X, Dof::Y, Dof::Z] { s.go(tip, d, t, long, 0.0, Ease::Soft); } }

/// Something that lies there to be judged.
#[derive(Clone, Copy, Debug)]
struct Lot {
    i: u8,
    sort: u8,
    to: u8,
    mass: f32,
    /// how it lies on its flattest side; how high its middle is then, and how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
    /// how it stands when one wants to look at it: its broad side to her
    stands: Quat,
    high: f32,
    big: bool,
    /// where it waits on the belt
    at: Vec3,
}

struct Clerk<'a> {
    rig: &'a Rig,
    j: &'a Job,
    lots: Vec<Lot>,
    light: Hand,
    take: Hand,
    cord: Hand,
    glass: Hand,
    turn: Hand,
    stamp: Hand,
    /// from when on they are free: the strap, the place before her eyes, the pan, the place where strings are tied; and each of the ways out
    strap: f32,
    held: f32,
    pan: f32,
    tied: f32,
    ways: [f32; 8],
    /// which string comes next; and from when on each of them is free
    tag: usize,
    tags: [f32; 4],
    /// does everything get a number, as it should?
    tagged: bool,
    /// how quickly it is all done
    quick: f32,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut c = Clerk::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "heap" => c.in_a_heap(&mut s),
        "aloud" => c.each(&mut s, How::Aloud),
        "whose" => c.each(&mut s, How::Whose),
        "back" => c.back_up(&mut s),
        _ => c.each(&mut s, How::Piece),
    }
    s.done()
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum How { Piece, Aloud, Whose }

impl<'a> Clerk<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Clerk<'a> {
        let mut lots: Vec<Lot> = vec![];
        let (mut n, mut pile) = (0, 0.0f32);
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            let stands = if q.y <= q.x.min(q.z) { Quat::from_rotation_x(-FRAC_PI_2) } else if q.x < q.z { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY };
            let high = if q.y <= q.x.min(q.z) { q.z } else { q.y };
            let big = q.max_element() > 0.36 || half > 0.16;
            // (they lie at the end of the belt as they have come: the small ones before the large)
            let at = if big { let y = pile; pile += half; Vec3::new(1.97, BELT[1] + y + half * 0.5, BELT[2]) } else { let m = n; if t.there() { n += 1; } Vec3::new(STOP + 0.10 + 0.135 * (m % 4) as f32, BELT[1] + half * 0.5 + 0.02 * (m / 4) as f32, BELT[2] + if m % 2 == 0 { -0.095 } else { 0.090 }) };
            let along = if big && (lies * q).z.abs() > (lies * q).x.abs() { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::from_rotation_y(s.dice.range(-0.5, 0.5)) };
            let d = s.thing(Spot::At(at), along * lies);
            if !t.there() { s.size(d, 0.0, 0.0, 0.0, Ease::Line); continue; }
            let up = MAKE.options[(j.option as usize).min(4)].id == "back";
            let to = if up { 6 } else if t.to == 0 { [7u8, 3, 2, 1, 1, 7, 1, 1, 1, 1, 1, 6, 7, 1][t.sort.min(13) as usize] } else { t.to.min(7) };
            lots.push(Lot { i: i as u8, sort: t.sort, to, mass: t.mass, lies: along * lies, half: half * 0.5, wide: wide * 0.5, stands, high, big, at });
        }
        lots.sort_by_key(|l| l.big as u8);
        let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
        let many = lots.len() as f32;
        let quick = 1.0 / (1.05 + 0.055 * (many - 2.0).max(0.0) - 0.25 * j.cruel);
        Clerk { rig, j, light: hand(s, "light"), take: hand(s, "take"), cord: hand(s, "cord"), glass: hand(s, "glass"), turn: hand(s, "turn"), stamp: hand(s, "stamp"), lots, strap: 0.0, held: 0.0, pan: 0.0, tied: 0.0, ways: [0.0; 8], tag: 0, tags: [0.0; 4], tagged: true, quick }
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { s.say(t, Voice::Head, about); }
    /// She turns to it: to the side (their right is more than nought), and up or down.
    fn faces(&self, s: &mut Score, t: f32, long: f32, round: f32, up: f32) { let p = self.part("poll"); s.go(p, Dof::RY, t, long, round, Ease::Soft); s.go(p, Dof::RX, t, long, up, Ease::Soft); }
    /// What a thing is called when she sees it.
    fn name(what: u8) -> &'static str {
        match what { sort::PAPER => "paper", sort::MONEY => "money", sort::TRINKET => "trinket", sort::TOOL => "tool", sort::FOOD => "food", sort::BOTTLE => "bottle", sort::CLOTH => "cloth", sort::BOOK => "book", sort::WEAPON => "weapon", sort::PART => "part", sort::SOMEBODY => "somebody", sort::BAG => "bag", _ => "stuff" }
    }
    /// The bars go up, and there is work.
    fn begins(&mut self, s: &mut Score) -> f32 {
        let b = self.part("bars");
        s.go(b, Dof::Y, 0.15, 0.55, 0.92, *s.dice.clone().pick(&[Ease::Snap, Ease::Oil, Ease::Notch(4)]));
        s.sound(0.15, "arm.mill.bars", Spot::on(b, [0.0, 0.4, 0.0]), 0.5, 1.0);
        self.faces(s, 0.2, 0.6, -34.0, 2.0);
        self.says(s, 0.55, "next");
        self.glass.t = 0.2;
        s.point(&self.glass, Way::dir([0.10, -1.0, 0.0]), 0.6);
        s.to(&mut self.glass, Spot::at([-0.16, 1.74, 0.24]), 0.9, Ease::Soft);
        self.light.t = 0.3;
        s.point(&self.light, Way::dir([-0.70, -0.45, 0.45]), 0.6);
        s.to(&mut self.light, Spot::At(Vec3::from(HELD) + Vec3::new(0.34, 0.26, -0.22)), 0.9, Ease::Soft);
        0.35
    }
    /// The strap fetches it. Says when it lies on the desk.
    fn fetches(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let slow = if l.big { 1.35 } else { 1.0 };
        let tip = self.part("tip");
        let t = t.max(self.strap);
        s.go(self.part("roller"), Dof::RZ, t, 0.6, s.now(self.part("roller"), Dof::RZ, t) + 170.0, Ease::Soft);
        let e = goes_out(s, self.rig, t, 0.55 * q * slow, Vec3::new(l.at.x.min(1.98), BELT[1] + 0.012, l.at.z));
        let on = Spot::on(tip, [0.0, 0.010 + l.half, if l.big { 0.03 } else { -0.02 }]);
        s.lay(l.i, e - 0.02, 0.10, on, l.lies, Ease::Soft, [0.0; 3]);
        s.sound(e, "arm.mill.strap", Spot::on(tip, [0.0; 3]), 0.30, 1.1);
        let e = comes_back(s, self.rig, e + 0.05, 0.62 * q * slow, Vec3::ZERO);
        let (n, loud, high) = lands(l.sort);
        s.sound(e, n, Spot::At(LAID.into()), loud * 0.4, high);
        if l.big { s.cue(e, What::Jolt(0.05)); }
        self.strap = e;
        e
    }
    /// One of the tongs (or both, for what is heavy) has it, and it goes there: the thing goes, and the hands with it.
    #[allow(clippy::too_many_arguments)]
    fn carries(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32, long: f32, to: Spot, turn: Quat, e: Ease, arc: P3) -> f32 {
        let hold = if l.big { Vec3::new(0.0, l.high * 0.30, 0.0) } else { Vec3::ZERO };
        let t = { let h = if right { &mut self.take } else { &mut self.turn }; h.t = h.t.max(t); h.t };
        let q = s.lay(l.i, t, long, to, turn, e, arc);
        for one in if l.big { vec![true, false] } else { vec![right] } {
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t);
            let side = if l.big { Vec3::X * l.wide.min(0.2) * if one { 0.6 } else { -0.6 } } else { Vec3::ZERO };
            let _ = side;
            s.to(h, Spot::Thing(l.i, hold), 0.02, Ease::Line);
            s.wait(h, (q - h.t).max(0.0));
        }
        q
    }
    /// A hand comes to it and has it.
    fn grips(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32, long: f32, way: Way) -> f32 {
        let hold = if l.big { Vec3::new(0.0, l.high * 0.30, 0.0) } else { Vec3::ZERO };
        let mut end = t;
        for one in if l.big { vec![right, !right] } else { vec![right] } {
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t - long);
            let w = match way { Way::Dir(d) if one != right => Way::Dir(Vec3::new(-d.x, d.y, d.z)), w => w };
            s.point(h, w, long * 0.8);
            s.open(h, if l.big { 1.0 } else { 0.75 }, 0.2, Ease::Soft);
            s.to(h, Spot::Thing(l.i, hold + if l.big { Vec3::Y * 0.16 } else { Vec3::ZERO }), long, Ease::Soft);
            if l.big { s.to(h, Spot::Thing(l.i, hold), 0.12, Ease::Soft); }
            s.open(h, if l.big { 0.45 } else { 0.10 }, 0.10, Ease::Snap);
            s.wait(h, 0.08);
            end = end.max(h.t);
        }
        for one in if l.big { vec![right, !right] } else { vec![right] } { let h = if one { &mut self.take } else { &mut self.turn }; h.t = end; }
        s.sound(end - 0.04, "arm.mill.clamp", Spot::thing(l.i), 0.28, 1.4);
        end
    }
    fn frees(&mut self, s: &mut Score, right: bool, l: &Lot, t: f32) {
        for one in if l.big { vec![true, false] } else { vec![right] } {
            let home_ = home(if one { "take" } else { "turn" });
            let h = if one { &mut self.take } else { &mut self.turn };
            h.t = h.t.max(t);
            s.open(h, 0.85, 0.12, Ease::Out);
            s.wait(h, 0.05);
            s.point(h, Way::Dir(Vec3::from(home_.1).normalize()), 0.4);
            s.to(h, Spot::At(Vec3::from(home_.0) + Vec3::new(0.0, 0.06, 0.0)), 0.45 * self.quick, Ease::Soft);
        }
    }

    // ---- what is done with each

    /// It is held to the light, turned over, and named. Says when she has seen enough of it.
    fn looks_at(&mut self, s: &mut Score, l: &Lot, t: f32, how: How) -> f32 {
        let q = self.quick;
        let long = 0.42 * q * if l.big { 1.5 } else { 1.0 };
        // ---- off the strap, and up
        let t = self.grips(s, true, l, t.max(self.held - long), 0.32 * q, Way::dir([-0.30, -0.92, 0.10]));
        self.strap = self.strap.max(t);
        let c = Vec3::from(HELD) - Vec3::Y * if l.big { (l.high * 0.5 - 0.10).max(0.0) } else { 0.0 } - Vec3::Z * if l.big { 0.10 } else { 0.0 };
        let h = self.take;
        s.point(&h, Way::dir(if l.big { [-0.35, -0.90, 0.05] } else { [-0.92, -0.20, 0.10] }), long);
        let e = self.carries(s, true, l, t, long, Spot::At(c), l.stands, Ease::Soft, [0.05, 0.0, -0.05]);
        self.faces(s, e - 0.25, 0.35, s.dice.clone().range(-5.0, 5.0), -4.0);
        // ---- the lamp goes behind it, the lens between it and her eye
        self.light.t = self.light.t.max(e - 0.35);
        s.point(&self.light, Way::To(Spot::At(c + Vec3::new(0.0, 0.05, 0.10))), 0.3);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.30, 0.22, -0.26)), 0.35 * q, Ease::Soft);
        self.glass.t = self.glass.t.max(e - 0.30);
        s.to(&mut self.glass, Spot::At(Vec3::new(-0.05, 1.66, 0.33)), 0.35 * q, Ease::Snap);
        self.says(s, e + 0.10, Self::name(l.sort));
        // ---- the other hand takes the far end of it, and it is turned about: what is on the back?
        let mut end = e + 0.25 * q;
        let looks = if how == How::Aloud && matches!(l.sort, sort::PAPER | sort::BOOK) { self.reads(s, l, c, end) } else {
            if !l.big { self.grips(s, false, l, end + 0.05, 0.30 * q, Way::dir([0.92, -0.15, 0.10])); }
            let back = Quat::from_rotation_y(PI * s.dice.sign()) * l.stands;
            let t0 = end;
            let turn = self.carries(s, true, l, t0, 0.50 * q * if l.big { 1.6 } else { 1.0 }, Spot::At(c + Vec3::Y * 0.02), back, Ease::Soft, [0.0, 0.02, 0.0]);
            s.wait(&mut self.glass, (turn - self.glass.t).max(0.0));
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.05 + s.dice.clone().range(-0.05, 0.05), 1.66 + s.dice.clone().range(-0.04, 0.03), 0.30)), 0.22, Ease::Snap);
            if !l.big { let t = turn + 0.05; self.frees(s, false, l, t); }
            turn + (0.12 + 0.5 * self.j.cruel) * q
        };
        end = looks;
        if how == How::Whose { end = self.asks(s, l, end); }
        self.held = end + 0.10;
        end
    }
    /// It is read; the lamp shines through it, the lens goes along the lines. Not always to the end.
    fn reads(&mut self, s: &mut Score, l: &Lot, c: Vec3, t: f32) -> f32 {
        let lines = 3 + (self.j.cruel * 2.0) as i32 - (self.lots.len() > 5) as i32;
        self.light.t = self.light.t.max(t - 0.2);
        s.point(&self.light, Way::To(Spot::At(c)), 0.4);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.16, 0.06, -0.30)), 0.5, Ease::Soft);
        let i = light(self.rig, "light.tool");
        s.lamp(i, t, 0.4, 1.7);
        self.says(s, t + 0.35, "reads");
        let mut q = t + 0.15;
        for n in 0..lines {
            let y = 1.70 - 0.028 * n as f32;
            self.glass.t = self.glass.t.max(q);
            s.to(&mut self.glass, Spot::At(Vec3::new(0.06, y, 0.32)), 0.18, Ease::Soft);
            s.to(&mut self.glass, Spot::At(Vec3::new(-0.13, y, 0.32)), 0.62 + 0.25 * self.j.cruel, Ease::Line);
            self.faces(s, q, 0.2, -5.0, -3.0 - 1.2 * n as f32);
            self.faces(s, q + 0.2, 0.6, 6.0, -3.0 - 1.2 * n as f32);
            q = self.glass.t;
            if n == 1 { self.says(s, q, "reads on"); }
        }
        s.lamp(i, q + 0.2, 0.4, 1.0);
        // (enough)
        s.wait(&mut self.take, (q - self.take.t).max(0.0));
        let e = s.lay(l.i, q, 0.16, Spot::At(c + Vec3::new(0.05, -0.05, 0.02)), Quat::from_rotation_z(-0.25) * l.stands, Ease::Snap, [0.0; 3]);
        self.says(s, e + 0.1, "enough");
        s.wait(&mut self.take, (e - self.take.t).max(0.0));
        e + 0.25
    }
    /// It is held out over the desk, as far as two arms go, before all those who stand there. Well? Somebody has to say.
    fn asks(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        self.grips(s, false, l, t + 0.05, 0.25 * q, Way::dir([0.75, -0.45, 0.30]));
        let h = self.take;
        s.point(&h, Way::dir([-0.55, -0.50, -0.65]), 0.5);
        let c = Vec3::new(0.0, 1.92 - if l.big { l.high * 0.35 } else { 0.0 }, -0.42);
        let e = self.carries(s, true, l, t + 0.10, 0.62 * q, Spot::At(c), Quat::from_rotation_y(PI) * l.stands, Ease::Soft, [0.0, 0.10, 0.0]);
        self.turn.t = self.turn.t.max(t + 0.35);
        s.wait(&mut self.turn, (e - self.turn.t).max(0.0));
        self.light.t = self.light.t.max(e - 0.4);
        s.point(&self.light, Way::To(Spot::At(c)), 0.4);
        s.to(&mut self.light, Spot::At(c + Vec3::new(0.46, 0.34, -0.10)), 0.45, Ease::Soft);
        self.says(s, e, "whose");
        // ---- she looks along the row, from the one end to the other; the thing is turned with her
        let wait = (1.5 + 0.9 * self.j.cruel) * q.max(0.8);
        self.faces(s, e, 0.4, -38.0, 3.0);
        self.faces(s, e + 0.45, wait, 38.0, 3.0);
        let mid = s.lay(l.i, e, 0.4, Spot::At(c + Vec3::new(0.05, 0.02, 0.0)), Quat::from_rotation_y(PI - 0.5) * l.stands, Ease::Soft, [0.0; 3]);
        s.lay(l.i, mid, wait * 0.8, Spot::At(c + Vec3::new(-0.05, 0.0, 0.0)), Quat::from_rotation_y(PI + 0.5) * l.stands, Ease::Soft, [0.0; 3]);
        s.say(e + wait * 0.55, Voice::Watcher, "mine");
        s.deed(e + wait * 0.7, Deed::Ask);
        let q = e + wait + 0.1;
        for h in [&mut self.take, &mut self.turn] { s.wait(h, (q - h.t).max(0.0)); }
        self.says(s, q + 0.1, "thank you");
        self.faces(s, q, 0.4, 0.0, -4.0);
        let back = Vec3::from(HELD) + Vec3::new(0.10, 0.0, -0.04);
        let e = self.carries(s, true, l, q, 0.45 * self.quick, Spot::At(back), l.stands, Ease::Soft, [0.0, 0.06, 0.0]);
        if !l.big { s.wait(&mut self.turn, (e - self.turn.t).max(0.0)); self.frees(s, false, l, e); }
        e
    }
    /// Into the pan with it. She has never needed the weights: she knows what it comes to.
    fn weighs(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let pan = self.part("pan.r");
        let t = t.max(self.pan - 0.3);
        let h = self.take;
        s.point(&h, Way::dir([-0.10, -0.98, 0.10]), 0.35);
        let long = 0.42 * q * if l.big { 1.4 } else { 1.0 };
        let e = self.carries(s, true, l, t, long, Spot::on(pan, [0.0, 0.006 + l.half, 0.0]), l.lies, Ease::Soft, [0.10, 0.06, -0.05]);
        let (n, loud, high) = lands(l.sort);
        s.sound(e, n, Spot::on(pan, [0.0; 3]), loud * 0.5, high * 1.15);
        // (the hand opens, and stays beside it)
        for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; h.t = e; s.open(h, 0.9, 0.12, Ease::Out); s.to(h, Spot::at([BEAM[0] + ARM + if one { 0.16 } else { -0.20 }, BEAM[1] - PAN + 0.30 + if l.big { l.half * 2.0 } else { 0.0 }, BEAM[2] - 0.04]), 0.20, Ease::Out); }
        let deg = (1.5 + 4.2 * (1.0 + l.mass * 8.0).ln()).min(17.0);
        let d = dips(s, self.rig, e, deg);
        if l.mass > 8.0 { s.cue(e + 0.18, What::Jolt(0.12)); s.sound(e + 0.18, "arm.mill.dropload", Spot::on(pan, [0.0; 3]), 0.5, 0.9); }
        self.faces(s, e, 0.3, -22.0, 1.0);
        let e = e + (0.42 + 0.35 * self.j.cruel) * q.max(0.75);
        let _ = d;
        e
    }
    /// On to the felt; a string round it, a knot, a number, and a stamp on that. Says when it is done.
    fn ties(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let k = self.tag;
        self.tag = (self.tag + 1) % TAGS.len();
        let tag = self.part(TAGS[k]);
        let t = t.max(self.tied - 0.35).max(self.tags[k]);
        // ---- out of the pan
        let e = self.grips(s, true, l, t + 0.18, 0.18, Way::dir([-0.10, -0.98, 0.10]));
        dips(s, self.rig, e + 0.08, 0.0);
        self.pan = e + 0.30;
        let at = Vec3::from(TIED) + Vec3::Y * l.half;
        let long = 0.46 * q * if l.big { 1.4 } else { 1.0 };
        let e = self.carries(s, true, l, e, long, Spot::At(at), l.lies, Ease::Soft, [0.0, 0.22, -0.06]);
        self.faces(s, e - 0.3, 0.35, 20.0, -12.0);
        // ---- the string goes round it, once each way, and is drawn tight
        let wide = ((l.wide * 0.80 + 0.012) / 0.050).clamp(0.45, 4.4);
        let on = Spot::Thing(l.i, Vec3::ZERO);
        self.cord.t = self.cord.t.max(e - 0.35);
        s.point(&self.cord, Way::dir([-0.45, -0.88, 0.12]), 0.3);
        s.to(&mut self.cord, Spot::At(at + Vec3::new(0.10, 0.12 + l.half, -0.06)), 0.32 * q, Ease::Soft);
        let r = self.rides_on(s, tag, l, e - 0.10, 0.22, on);
        s.go(tag, Dof::Size, e - 0.10, 0.20, wide * 1.35 - 1.0, Ease::Soft);
        let c = &mut self.cord;
        c.t = c.t.max(r - 0.04);
        for (x, y, z) in [(-0.09f32, 0.02f32, -0.08f32), (-0.09, 0.02, 0.08), (0.08, 0.02, 0.07)] { s.to(c, Spot::At(at + Vec3::new(x, y + l.half, z)), 0.085 * q.max(0.8), Ease::Line); }
        s.to(c, Spot::At(at + Vec3::new(0.12, 0.24 + l.half, -0.04)), 0.12, Ease::Hit);
        let knot = c.t;
        s.go(tag, Dof::Size, knot - 0.06, 0.07, wide - 1.0, Ease::Hit);
        s.sound(knot - 0.35, "arm.mill.thread", on, 0.35, 1.2);
        s.sound(knot, "arm.mill.knot", on, 0.45, 1.0);
        s.to(c, Spot::At(Vec3::from(home("cord").0)), 0.35, Ease::Soft);
        // ---- and the stamp, that has been on the pad meanwhile
        let st = &mut self.stamp;
        st.t = st.t.max(knot - 0.62);
        s.point(st, Way::DOWN, 0.3);
        s.to(st, Spot::at([-0.62, DESK + 0.10, 0.10]), 0.22, Ease::Soft);
        s.to(st, Spot::at([-0.62, DESK + 0.034, 0.10]), 0.08, Ease::Hit);
        s.to(st, Spot::at([-0.58, DESK + 0.16, 0.10]), 0.12, Ease::Out);
        st.t = st.t.max(knot - 0.02);
        let hit = at + Vec3::new(0.02, l.half + 0.010, -0.02);
        s.to(st, Spot::At(hit + Vec3::Y * 0.10), 0.12, Ease::Soft);
        s.to(st, Spot::At(hit), 0.08, Ease::Hit);
        let done = st.t;
        s.sound(done, "arm.mill.stampdown", Spot::At(hit), 0.6, 1.0 + 0.04 * (k as f32));
        s.cue(done, What::Jolt(0.02));
        s.to(st, Spot::at([-0.64, DESK + 0.22, 0.10]), 0.20, Ease::Out);
        for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; s.wait(h, (done - 0.05 - h.t).max(0.0)); }
        self.tied = done;
        done + 0.02
    }
    fn rides_on(&self, s: &mut Score, tag: Id, _: &Lot, t: f32, long: f32, on: Spot) -> f32 { s.rides(self.rig, tag, t, long, on, Quat::IDENTITY, Ease::Soft, [0.0, 0.16, 0.0]) }
    /// Off it goes, by its own way, with its number on. `quick`: thrown.
    fn sends(&mut self, s: &mut Score, l: &Lot, t: f32) -> f32 {
        let q = self.quick;
        let tag = (self.tag + TAGS.len() - 1) % TAGS.len();
        let to = l.to as usize;
        let right = matches!(l.to, 2 | 3) || l.to == 7;
        let slow = if l.big { 1.5 } else { 1.0 };
        let out = |s: &mut Score, t: f32, l: &Lot, to: u8| { s.deed(t, Deed::Out(l.i, to)); s.size(l.i, t + 0.02, 0.03, 0.0, Ease::Line); };
        // (it does not begin before the way is free)
        let t = t.max(self.ways[to] - 0.5);
        let hold = if right { t } else if l.big { t } else { let e = self.grips(s, false, l, t + 0.12, 0.26 * q, Way::dir([0.45, -0.88, 0.05])); self.frees(s, true, l, e); e };
        let gone;
        match l.to {
            2 => {
                // ---- the toad: it opens, it has it, it shuts; and it rolls its eyes at whoever's it was
                let top = self.part("toad.top");
                let h = self.take;
                s.point(&h, Way::dir([0.10, -0.95, 0.15]), 0.3);
                let over = Vec3::from(TOAD) + Vec3::new(0.0, 0.30 + l.half, -0.15);
                let e = self.carries(s, true, l, hold, 0.45 * q * slow, Spot::At(over), l.lies, Ease::Soft, [0.0, 0.14, -0.05]);
                let e = e.max(self.ways[2]);
                s.wait(&mut self.take, (e - self.take.t).max(0.0));
                s.go(top, Dof::RX, e - 0.30, 0.20, 40.0, Ease::Snap);
                self.frees(s, true, l, e);
                let f = s.lay(l.i, e + 0.05, 0.16, Spot::On(self.part("toad"), Vec3::new(0.0, 0.115, -0.045)), l.lies, Ease::Drop, [0.0; 3]);
                out(s, f, l, 2);
                let g = s.go(top, Dof::RX, f + 0.04, 0.08, 0.0, Ease::Hit);
                s.sound(g, "arm.mill.snap", Spot::on(top, [0.0; 3]), 0.7, 1.0);
                s.sound(g + 0.15, "arm.mill.coins", Spot::on(top, [0.0; 3]), 0.5, 0.85);
                s.sound(g + 0.45, "arm.mill.bell_one", Spot::on(top, [0.0; 3]), 0.4, 1.2);
                let eye = self.part("toad.eye");
                s.go(eye, Dof::Y, g + 0.05, 0.12, -0.014, Ease::Snap);
                s.go(eye, Dof::Y, g + 0.6, 0.4, 0.0, Ease::Soft);
                self.says(s, g + 0.2, "toad");
                gone = f;
                self.ways[2] = g + 0.1;
            }
            3 => {
                // ---- the stove draws its breath: its door springs open, and what is of paper does not need to be thrown
                let door = self.part("door");
                let lung = self.part("lung");
                let d = Vec3::from(DOOR);
                let h = self.take;
                s.point(&h, Way::dir([0.80, -0.40, 0.10]), 0.4);
                let e = self.carries(s, true, l, hold, 0.45 * q * slow, Spot::At(d + Vec3::new(-0.42, 0.14, -0.16)), Quat::from_rotation_z(-0.4) * l.stands, Ease::Soft, [0.0, 0.16, -0.10]);
                let e = e.max(self.ways[3]);
                s.go(lung, Dof::Wide, e - 0.35, 0.35, 0.30, Ease::Soft);
                s.sound(e - 0.35, "arm.mill.breath", Spot::On(lung, Vec3::ZERO), 0.5, 0.7);
                s.go(door, Dof::RY, e - 0.12, 0.16, -112.0, Ease::Snap);
                s.sound(e - 0.10, "arm.mill.stove", Spot::on(door, [0.0; 3]), 0.6, 1.0);
                s.wait(&mut self.take, (e - self.take.t).max(0.0));
                self.frees(s, true, l, e);
                let f = s.lay(l.i, e + 0.03, 0.20, Spot::At(d + Vec3::new(0.02, 0.0, 0.03)), Quat::from_rotation_z(-1.2) * l.stands, Ease::In, [0.0, 0.05, 0.0]);
                out(s, f, l, 3);
                s.fx(f, 0.7, Fx::Fire, Spot::At(d + Vec3::new(-0.05, 0.0, -0.05)), [-0.5, 0.7, -0.4], 0.8);
                s.fx(f, 0.9, Fx::Embers, Spot::At(d + Vec3::new(-0.05, 0.05, -0.05)), [-0.4, 1.0, -0.3], 0.8);
                let i = self.rig.lamps.iter().position(|l| l.bone == crate::kit::BASE && l.rgb[2] < 0.2).unwrap_or(0);
                s.lamp(i, f, 0.06, 2.6);
                s.lamp(i, f + 0.3, 1.0, 1.0);
                s.go(lung, Dof::Wide, f + 0.05, 0.5, 0.0, Ease::Soft);
                let g = s.go(door, Dof::RY, f + 0.45, 0.14, 0.0, Ease::Hit);
                s.sound(g, "arm.mill.lid", Spot::on(door, [0.0; 3]), 0.6, 0.8);
                self.says(s, f + 0.3, "stove");
                gone = f;
                self.ways[3] = g;
            }
            4 => {
                let lid = self.part("lid");
                let c = Vec3::from(CRATE);
                let h = self.turn;
                s.point(&h, Way::dir([-0.55, -0.82, -0.10]), 0.4);
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::At(c + Vec3::new(0.06, 0.78 + l.half, -0.04)), l.lies, Ease::Soft, [0.0, 0.10, -0.04]);
                let e = e.max(self.ways[4]);
                s.go(lid, Dof::RX, e - 0.35, 0.30, 108.0, Ease::Snap);
                s.sound(e - 0.30, "arm.mill.joint", Spot::on(lid, [0.0; 3]), 0.4, 1.1);
                s.wait(&mut self.turn, (e - self.turn.t).max(0.0));
                let f = self.carries(s, false, l, e, 0.34 * q * slow, Spot::At(c + Vec3::new(0.0, 0.28 + l.half * 0.6, 0.0)), l.lies, Ease::Soft, [0.0; 3]);
                s.sound(f, "arm.mill.rustle", Spot::At(c + Vec3::Y * 0.3), 0.5, 0.8);
                self.frees(s, false, l, f);
                let g = s.go(lid, Dof::RX, f + 0.35, 0.20, 0.0, Ease::Hit);
                out(s, g - 0.03, l, 4);
                s.sound(g, "arm.mill.set", Spot::on(lid, [0.0; 3]), 0.6, 0.9);
                self.says(s, f + 0.2, "crate");
                gone = g;
                self.ways[4] = g;
            }
            5 => {
                // ---- the shelf. She looks the other way; and it has not been seen by anybody
                let (a, b, glove) = (self.part("curtain.l"), self.part("curtain.r"), self.part("glove"));
                let c = Vec3::from(SHELF);
                let h = self.turn;
                s.point(&h, Way::dir([-0.70, -0.20, 0.60]), 0.4);
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::At(c + Vec3::new(0.16, 0.02, -0.34)), l.stands, Ease::Soft, [0.10, 0.10, -0.10]);
                let e = e.max(self.ways[5]);
                self.faces(s, e - 0.4, 0.4, -40.0, 4.0);
                for (q, x) in [(a, -1.0f32), (b, 1.0)] { s.go(q, Dof::X, e - 0.12, 0.12, x * 0.10, Ease::Snap); }
                s.go(glove, Dof::Z, e - 0.05, 0.13, -0.28, Ease::Snap);
                s.sound(e, "arm.mill.rustle", Spot::At(c), 0.35, 1.3);
                s.wait(&mut self.turn, (e + 0.10 - self.turn.t).max(0.0));
                let f = s.lay(l.i, e + 0.10, 0.08, Spot::On(glove, Vec3::new(0.0, 0.0, -0.13)), l.stands, Ease::Snap, [0.0; 3]);
                self.frees(s, false, l, f);
                let g = s.go(glove, Dof::Z, f, 0.12, 0.0, Ease::Snap);
                for q in [a, b] { s.go(q, Dof::X, g, 0.12, 0.0, Ease::Snap); }
                out(s, g + 0.02, l, 5);
                self.says(s, g + 0.6, "shelf");
                gone = g;
                self.ways[5] = g + 0.4;
            }
            6 => {
                // ---- the cushion. It is not thrown, nor turned upside down; and if it is a head, one says good evening
                let c = self.part("cushion");
                let h = self.turn;
                s.point(&h, Way::dir([-0.30, -0.94, 0.05]), 0.4);
                let face = if l.sort == sort::SOMEBODY { Quat::IDENTITY } else { l.lies };
                let up = if l.sort == sort::SOMEBODY { l.high * 0.5 } else { l.half };
                let e = self.carries(s, false, l, hold, 0.55 * q * slow, Spot::on(c, [0.0, 0.16 + up, 0.0]), face, Ease::Soft, [0.0, 0.16, 0.0]);
                let e = e.max(self.ways[6]);
                s.wait(&mut self.turn, (e - self.turn.t).max(0.0));
                let f = self.carries(s, false, l, e, 0.22 * q * slow, Spot::on(c, [0.0, 0.004 + up, 0.0]), face, Ease::Soft, [0.0; 3]);
                s.go(c, Dof::Long, f, 0.08, -0.12, Ease::Out);
                s.go(c, Dof::Long, f + 0.08, 0.25, 0.0, Ease::Soft);
                self.frees(s, false, l, f);
                self.says(s, f, if l.sort == sort::SOMEBODY { "upstairs" } else { "back" });
                s.hum(f + 0.2, 0.7, "arm.on.mill.rollers", Spot::on(c, [0.0; 3]), 0.35, 1.2);
                let g = s.go(c, Dof::X, f + 0.20, 0.70 * q.max(0.8), GOES, Ease::Oil);
                out(s, g, l, 6);
                gone = g;
                self.ways[6] = s.go(c, Dof::X, g + 0.10, 0.45, 0.0, Ease::Soft) + 0.1;
            }
            7 => {
                // ---- the mouth in the desk. It opens before one has said anything
                let (low, top) = (self.part("maw.low"), self.part("maw.top"));
                let h = self.take;
                s.point(&h, Way::dir([-0.20, -0.85, 0.48]), 0.4);
                let e = self.carries(s, true, l, hold, 0.40 * q * slow, Spot::At(Vec3::new(0.02, DESK + 0.10 + l.half, -0.10)), l.stands, Ease::Soft, [0.0, 0.08, 0.0]);
                let e = e.max(self.ways[7]);
                s.go(low, Dof::Y, e - 0.25, 0.22, -0.17, Ease::Snap);
                s.go(top, Dof::Y, e - 0.25, 0.22, 0.05, Ease::Snap);
                s.sound(e - 0.2, "arm.mill.jaw", Spot::At(MAW.into()), 0.5, 1.0);
                s.wait(&mut self.take, (e - self.take.t).max(0.0));
                let f = self.carries(s, true, l, e, 0.22 * q * slow, Spot::At(Vec3::new(0.0, 0.66, -0.07)), l.stands, Ease::Soft, [0.0; 3]);
                self.frees(s, true, l, f);
                let f = s.lay(l.i, f, 0.16, Spot::At(Vec3::new(0.0, 0.42, 0.26)), Quat::from_rotation_x(0.8) * l.stands, Ease::In, [0.0; 3]);
                for u in 0..3 {
                    let t = f + 0.02 + 0.30 * u as f32;
                    s.go(low, Dof::Y, t, 0.09, 0.035, Ease::Hit);
                    s.go(top, Dof::Y, t, 0.09, -0.030, Ease::Hit);
                    s.sound(t + 0.08, if u == 0 { "arm.mill.bite" } else { "arm.mill.chew" }, Spot::At(MAW.into()), 0.7 - 0.12 * u as f32, 0.9 + 0.08 * u as f32);
                    if u < 2 { s.go(low, Dof::Y, t + 0.12, 0.12, -0.09, Ease::Soft); s.go(top, Dof::Y, t + 0.12, 0.12, 0.02, Ease::Soft); }
                }
                let g = f + 0.75;
                for b in [low, top] { s.go(b, Dof::Y, g, 0.25, 0.0, Ease::Soft); }
                s.sound(g + 0.1, "arm.mill.swallow", Spot::At(MAW.into()), 0.6, 0.7);
                out(s, f + 0.10, l, 7);
                self.says(s, g, "mouth");
                gone = f + 0.10;
                self.ways[7] = g;
            }
            _ => {
                // ---- the lift: it lies on velvet, a bell, and up. Somebody will want it
                let lift = self.part("lift");
                let h = self.turn;
                s.point(&h, Way::dir([-0.35, -0.75, 0.55]), 0.4);
                let e = self.carries(s, false, l, hold, 0.52 * q * slow, Spot::on(lift, [0.02, 0.18 + l.half, -0.20]), l.lies, Ease::Soft, [0.05, 0.16, -0.05]);
                let e = e.max(self.ways[1]);
                s.wait(&mut self.turn, (e - self.turn.t).max(0.0));
                let f = self.carries(s, false, l, e, 0.24 * q * slow, Spot::on(lift, [0.0, 0.016 + l.half, 0.0]), l.lies, Ease::Soft, [0.0; 3]);
                self.frees(s, false, l, f);
                s.sound(f + 0.12, "arm.mill.bell_one", Spot::on(lift, [0.0, 0.4, 0.0]), 0.45, 1.5);
                s.hum(f + 0.18, 0.8, "arm.on.mill.lift", Spot::on(lift, [0.0; 3]), 0.45, 1.2);
                let g = s.go(lift, Dof::Y, f + 0.18, 0.80 * q.max(0.75), UP, Ease::Soft);
                out(s, g, l, 1);
                self.says(s, f + 0.3, "store");
                gone = g;
                self.ways[1] = s.go(lift, Dof::Y, g + 0.08, 0.60 * q.max(0.75), 0.0, Ease::Soft) + 0.05;
            }
        }
        if !self.tagged { return gone; }
        // (its number goes where it goes; and there is another one on the hook)
        let b = self.part(TAGS[tag]);
        s.go(b, Dof::Size, gone, 0.04, -1.0, Ease::Line);
        s.returns(self.rig, b, gone + 0.15, 0.02, Ease::Line, [0.0; 3]);
        s.go(b, Dof::Size, gone + 0.30, 0.15, 0.0, Ease::Soft);
        self.tags[tag] = gone + 0.45;
        gone
    }
    /// The bars come down, the hands go home, she reads over what she has written; and the strap wipes the desk.
    fn ends(&mut self, s: &mut Score, t: f32) {
        self.says(s, t + 0.1, "closes");
        let b = self.part("bars");
        for h in [&mut self.light, &mut self.take, &mut self.cord, &mut self.glass, &mut self.turn, &mut self.stamp] { h.t = h.t.max(t - 0.2); s.home(h, 1.0); }
        let tip = self.part("tip");
        let t0 = t.max(self.strap);
        for (n, x) in [-0.36f32, 0.05, -0.30, 0.0].into_iter().enumerate() { s.go(tip, Dof::X, t0 + 0.24 * n as f32, 0.24, x, Ease::Soft); }
        s.sound(t0, "arm.mill.wipe", Spot::on(tip, [0.0; 3]), 0.35, 0.9);
        self.faces(s, t, 0.6, 0.0, -14.0);
        self.faces(s, t + 0.9, 0.6, 0.0, 0.0);
        let e = s.go(b, Dof::Y, t + 0.8, 0.42, 0.0, Ease::Hit);
        s.sound(e, "arm.mill.bars", Spot::on(b, [0.0; 3]), 0.6, 0.9);
        dips(s, self.rig, t, 0.0);
        s.end(e + 0.35);
    }

    // ---- what can be asked of it

    /// One thing after the other; while the one gets its string, the next is held to the light.
    fn each(&mut self, s: &mut Score, how: How) {
        let mut t = self.begins(s);
        let lots = self.lots.clone();
        let mut end = t + 1.2;
        if lots.is_empty() { self.says(s, t + 0.8, "nothing"); self.faces(s, t + 0.6, 0.5, 30.0, 0.0); }
        for (n, l) in lots.iter().enumerate() {
            // (the next is fetched as soon as the hand that takes it will be free by the time it is there)
            let e = self.fetches(s, l, (self.take.t - 1.0 * self.quick).max(t));
            let e = self.looks_at(s, l, e, how);
            let e = self.weighs(s, l, e);
            if n % 3 == 0 && !matches!(l.sort, sort::SOMEBODY) { self.says(s, e - 0.1, "price"); }
            let e = self.ties(s, l, e);
            end = end.max(self.sends(s, l, e));
            t = e;
        }
        self.ends(s, end + 0.3);
    }

    /// In a heap. All of it into the riddle, and shaken; and what is in it then hangs in the pan, and has one price.
    fn in_a_heap(&mut self, s: &mut Score) {
        let t = self.begins(s);
        self.tagged = false;
        self.quick *= 0.72;
        let rid = self.part("riddle");
        let (small, large): (Vec<Lot>, Vec<Lot>) = self.lots.iter().partition(|l| !l.big);
        let mut end = t + 1.0;
        if small.is_empty() && large.is_empty() { self.says(s, t + 0.8, "nothing"); }
        if !small.is_empty() {
            // ---- it is taken off its nail, by both hands
            for (h, x) in [(&mut self.take, 1.0f32), (&mut self.turn, -1.0)] {
                h.t = h.t.max(0.1);
                s.point(h, Way::dir([-x * 0.80, -0.50, 0.10]), 0.4);
                s.open(h, 0.7, 0.2, Ease::Soft);
                s.to(h, Spot::on(rid, [x * 0.27, 0.0, 0.0]), 0.55, Ease::Soft);
                s.open(h, 0.05, 0.1, Ease::Snap);
            }
            let q = self.take.t.max(self.turn.t);
            let over = Vec3::new(0.06, 1.26, 0.10);
            let q = s.rides(self.rig, rid, q, 0.55, Spot::At(over), Quat::IDENTITY, Ease::Soft, [0.0, 0.10, -0.10]);
            self.says(s, q - 0.2, "heap");
            // ---- the strap brings all of it, in one go or in two, and throws it in
            let tip = self.part("tip");
            let mut e = q - 1.2;
            for (g, lot) in small.chunks(4).enumerate() {
                e = goes_out(s, self.rig, e.max(self.strap).max(0.2), 0.52, Vec3::new(1.86, BELT[1] + 0.012, BELT[2]));
                for (n, l) in lot.iter().enumerate() { let on = Spot::on(tip, [-0.055 + 0.11 * (n % 2) as f32, 0.010 + l.half, -0.07 + 0.09 * (n / 2) as f32]); s.lay(l.i, e - 0.05, 0.12, on, l.lies, Ease::Soft, [0.0, 0.03, 0.0]); }
                e = comes_back(s, self.rig, e + 0.08, 0.62, Vec3::ZERO).max(q + 0.05);
                s.go(tip, Dof::RX, e, 0.10, 26.0, Ease::Snap);
                s.go(tip, Dof::RX, e + 0.14, 0.25, 0.0, Ease::Soft);
                for (n, l) in lot.iter().enumerate() {
                    let at = self.in_the_riddle(g * 4 + n, l);
                    let turn = Quat::from_rotation_y(s.dice.range(-2.0, 2.0)) * l.lies;
                    let f = s.lay(l.i, e + 0.02 + 0.03 * n as f32, 0.30, Spot::On(rid, at), turn, Ease::Line, [0.0, 0.16, 0.0]);
                    let (what, loud, high) = lands(l.sort);
                    s.sound(f, what, Spot::on(rid, [0.0; 3]), loud * 0.5, high);
                }
                self.strap = e + 0.4;
                e += 0.35;
            }
            // ---- and is shaken: to and fro, to and fro; what is in it goes round
            let shakes = 1.3 + 0.6 * self.j.cruel;
            let mut q = e;
            let mut x = 1.0f32;
            while q < e + shakes { let far = s.dice.range(0.05, 0.085); s.rides(self.rig, rid, q, 0.15, Spot::At(over + Vec3::new(far * x, 0.012 * x, 0.0)), Quat::from_rotation_z(0.10 * x), Ease::Soft, [0.0; 3]); x = -x; q += 0.15; }
            s.hum(e, shakes, "arm.on.mill.stir", Spot::on(rid, [0.0; 3]), 0.6, 1.2);
            for (n, l) in small.iter().enumerate() {
                let mut u = e + 0.02 * n as f32;
                let mut k = n;
                while u + 0.2 < e + shakes {
                    k += 1 + s.dice.below(2);
                    let long = s.dice.range(0.13, 0.20);
                    let at = self.in_the_riddle(k, l) + Vec3::new(s.dice.range(-0.03, 0.03), 0.0, s.dice.range(-0.03, 0.03));
                    let turn = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * l.lies;
                    let up = s.dice.range(0.02, 0.09);
                    s.lay(l.i, u, long, Spot::On(rid, at), turn, Ease::Line, [0.0, up, 0.0]);
                    if s.dice.chance(0.25) { let (what, loud, high) = lands(l.sort); s.sound(u + long, what, Spot::on(rid, [0.0; 3]), loud * 0.25, high * 1.2); }
                    u += long;
                }
                let at = self.in_the_riddle(n, l);
                s.lay(l.i, e + shakes - 0.02, 0.10, Spot::On(rid, at), l.lies, Ease::Soft, [0.0; 3]);
            }
            self.faces(s, e, 0.3, 0.0, -8.0);
            s.fx(e + 0.2, shakes, Fx::Dust, Spot::on(rid, [0.0, -0.05, 0.0]), [0.0, -1.0, 0.0], 0.5);
            // ---- riddle and all into the pan
            let pan = self.part("pan.r");
            let q = s.rides(self.rig, rid, e + shakes + 0.08, 0.45, Spot::on(pan, [0.0, 0.056, 0.0]), Quat::IDENTITY, Ease::Soft, [0.0, 0.10, -0.04]);
            let all: f32 = small.iter().map(|l| l.mass).sum();
            for h in [&mut self.take, &mut self.turn] { s.wait(h, (q + 0.02 - h.t).max(0.0)); s.open(h, 0.8, 0.12, Ease::Out); }
            for (h, x) in [(&mut self.take, 0.30f32), (&mut self.turn, -0.42)] { s.to(h, Spot::at([BEAM[0] + ARM + x, BEAM[1] - PAN + 0.34, BEAM[2] - 0.06]), 0.22, Ease::Out); }
            dips(s, self.rig, q, (3.0 + 4.2 * (1.0 + all * 8.0).ln()).min(17.0));
            self.faces(s, q, 0.3, -22.0, 0.0);
            self.says(s, q + 0.35, "by the pound");
            let mut t = q + 0.80 + 0.5 * self.j.cruel;
            for l in &small {
                // (each is only picked out and thrown where it belongs)
                let right = matches!(l.to, 2 | 3 | 7);
                let e = self.grips(s, right, l, t.max(if right { self.take.t } else { self.turn.t } + 0.15), 0.18, Way::dir([if right { -0.15 } else { 0.55 }, -0.95, 0.10]));
                let at = Vec3::new(if right { 0.60 } else { 0.10 }, 1.52, 0.02);
                let e = self.carries(s, right, l, e, 0.20, Spot::At(at), l.lies, Ease::Out, [0.0; 3]);
                end = end.max(self.sends(s, l, e));
                t = e - 0.05;
            }
            dips(s, self.rig, t, 0.0);
            for (h, x) in [(&mut self.take, 1.0f32), (&mut self.turn, -1.0)] { h.t = h.t.max(end - 0.3).max(t + 0.3); s.to(h, Spot::on(rid, [x * 0.27, 0.0, 0.0]), 0.35, Ease::Soft); s.open(h, 0.05, 0.1, Ease::Snap); }
            let q = self.take.t.max(self.turn.t);
            let q = s.returns(self.rig, rid, q, 0.55, Ease::Soft, [0.0, 0.12, -0.06]);
            for h in [&mut self.take, &mut self.turn] { s.wait(h, (q - h.t).max(0.0)); s.open(h, 0.7, 0.1, Ease::Out); }
            end = end.max(q);
        }
        // ---- what does not go into a riddle is taken by its corners
        for l in &large {
            let e = self.fetches(s, l, end - 0.9);
            let e = self.grips(s, true, l, e, 0.3, Way::dir([-0.30, -0.92, 0.10]));
            self.strap = self.strap.max(e);
            let e = self.weighs(s, l, e);
            self.says(s, e - 0.2, Self::name(l.sort));
            let e = self.grips(s, true, l, e + 0.15, 0.2, Way::dir([-0.10, -0.98, 0.10]));
            dips(s, self.rig, e + 0.1, 0.0);
            let e = self.carries(s, true, l, e, 0.45, Spot::At(Vec3::new(0.0, 1.30 + l.half, -0.02)), l.lies, Ease::Soft, [0.0, 0.10, 0.0]);
            end = self.sends(s, l, e);
        }
        self.ends(s, end + 0.2);
    }
    /// The n-th place in the riddle.
    fn in_the_riddle(&self, n: usize, l: &Lot) -> Vec3 {
        let a = n as f32 * 2.4 + 0.5;
        let r = if n % 8 == 0 { 0.02 } else { 0.075 + 0.055 * (n % 3) as f32 };
        let r = r.min((0.235 - l.wide).max(0.0));
        Vec3::new(a.cos() * r, 0.010 + l.half + 0.006 * (n % 8) as f32, a.sin() * r)
    }

    /// Back upstairs. They come with their numbers on; the string is cut, the number rubbed out as if it had never been; and it all goes up on the cushion.
    fn back_up(&mut self, s: &mut Score) {
        let mut t = self.begins(s);
        let lots = self.lots.clone();
        self.says(s, t + 0.9, "back");
        let mut end = t + 1.2;
        // (as many of them as there are strings have one on from the first)
        let on = |l: &Lot| ((l.wide * 0.80 + 0.012) / 0.050).clamp(0.45, 4.4) - 1.0;
        for (n, l) in lots.iter().enumerate().take(TAGS.len()) { let b = self.part(TAGS[n]); s.rides(self.rig, b, 0.0, 0.0, Spot::Thing(l.i, Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]); s.set(b, Dof::Size, on(l)); }
        for (n, l) in lots.iter().enumerate() {
            let q = self.quick;
            let k = n % TAGS.len();
            let tag = self.part(TAGS[k]);
            if n >= TAGS.len() { let u = self.tags[k].max(0.1); s.rides(self.rig, tag, u, 0.02, Spot::Thing(l.i, Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]); s.go(tag, Dof::Size, u + 0.05, 0.05, on(l), Ease::Line); }
            let e = self.fetches(s, l, (self.take.t - 0.9 * q).max(t));
            let e = self.grips(s, true, l, e, 0.30 * q, Way::dir([-0.30, -0.92, 0.10]));
            self.strap = self.strap.max(e);
            let at = Vec3::from(TIED) + Vec3::Y * l.half + Vec3::X * 0.06;
            let e = self.carries(s, true, l, e.max(self.tied - 0.2), 0.42 * q * if l.big { 1.5 } else { 1.0 }, Spot::At(at), l.lies, Ease::Soft, [0.0, 0.18, -0.05]);
            self.faces(s, e - 0.3, 0.35, 16.0, -12.0);
            self.glass.t = self.glass.t.max(e - 0.3);
            s.to(&mut self.glass, Spot::At(at + Vec3::new(-0.02, 0.46, 0.10)), 0.3, Ease::Soft);
            if n % 2 == 0 { self.says(s, e, "whose was"); }
            // ---- snip
            self.cord.t = self.cord.t.max(e - 0.35);
            s.point(&self.cord, Way::dir([-0.45, -0.88, 0.12]), 0.3);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.09, 0.09 + l.half, -0.05)), 0.32 * q, Ease::Soft);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.02, 0.015 + l.half, 0.0)), 0.12, Ease::Hit);
            let c = self.cord.t;
            s.sound(c, "arm.mill.snip", Spot::At(at), 0.5, 1.0);
            s.to(&mut self.cord, Spot::At(at + Vec3::new(0.12, 0.20 + l.half, -0.05)), 0.18, Ease::Out);
            s.go(tag, Dof::Size, c, 0.06, on(l) + 0.35, Ease::Snap);
            // (it falls before the mouth, and that has it)
            let f = s.rides(self.rig, tag, c + 0.08, 0.16, Spot::At(Vec3::new(-0.10, DESK + 0.03, -0.06)), Quat::from_rotation_y(1.0), Ease::Soft, [0.0, 0.10, 0.0]);
            let f = s.rides(self.rig, tag, f, 0.24, Spot::At(Vec3::new(-0.05, 0.45, 0.10)), Quat::from_rotation_x(2.0), Ease::Drop, [0.0; 3]);
            let (low, top) = (self.part("maw.low"), self.part("maw.top"));
            if f > self.ways[7] + 0.3 { s.go(low, Dof::Y, f - 0.22, 0.14, -0.10, Ease::Snap); s.go(top, Dof::Y, f - 0.22, 0.14, 0.03, Ease::Snap); s.go(low, Dof::Y, f, 0.08, 0.0, Ease::Hit); s.go(top, Dof::Y, f, 0.08, 0.0, Ease::Hit); s.sound(f + 0.07, "arm.mill.tooth", Spot::At(MAW.into()), 0.4, 1.1); self.ways[7] = f + 0.1; }
            s.go(tag, Dof::Size, f, 0.05, -1.0, Ease::Line);
            s.returns(self.rig, tag, f + 0.10, 0.02, Ease::Line, [0.0; 3]);
            self.tags[k] = f + 0.2;
            if n + TAGS.len() >= lots.len() { s.go(tag, Dof::Size, f + 0.2, 0.15, 0.0, Ease::Soft); }
            // ---- rubbed out, with the back of the stamp
            let st = &mut self.stamp;
            st.t = st.t.max(c - 0.05);
            s.point(st, Way::DOWN, 0.25);
            s.to(st, Spot::At(at + Vec3::new(-0.04, 0.05 + l.half, -0.02)), 0.22 * q.max(0.7), Ease::Soft);
            for u in 0..4 { s.to(st, Spot::At(at + Vec3::new(if u % 2 == 0 { 0.045 } else { -0.045 }, 0.010 + l.half, -0.02)), 0.085, Ease::Line); }
            s.sound(st.t - 0.3, "arm.mill.wipe", Spot::At(at), 0.35, 1.4);
            s.to(st, Spot::at([-0.64, DESK + 0.24, 0.10]), 0.18, Ease::Out);
            let done = st.t - 0.12;
            for one in if l.big { vec![true, false] } else { vec![true] } { let h = if one { &mut self.take } else { &mut self.turn }; s.wait(h, (done - 0.1 - h.t).max(0.0)); }
            self.tied = done;
            self.tagged = false;
            end = end.max(self.sends(s, l, done));
            t = done;
        }
        if lots.is_empty() { self.says(s, t + 0.8, "nothing"); }
        self.ends(s, end + 0.3);
    }
}
/// What is heard as such a thing is laid down: what, how loud, how high.
fn lands(what: u8) -> (&'static str, f32, f32) {
    match what {
        sort::PAPER => ("arm.mill.leaf", 0.6, 1.1),
        sort::MONEY => ("arm.mill.coins", 0.8, 1.0),
        sort::TRINKET => ("arm.mill.coin", 0.8, 1.15),
        sort::TOOL | sort::WEAPON => ("arm.mill.clang", 0.7, 1.2),
        sort::FOOD | sort::CLOTH => ("arm.mill.felt", 0.8, 0.8),
        sort::BOTTLE => ("arm.mill.ring1", 0.7, 0.8),
        sort::BOOK => ("arm.mill.drop", 0.6, 1.3),
        sort::STUFF | sort::BAG => ("arm.mill.dropload", 0.7, 1.0),
        _ => ("arm.mill.drop", 0.7, 0.9),
    }
}
