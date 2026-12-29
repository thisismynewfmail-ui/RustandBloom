
// ------------------------------------------------------------------------------------------------ what it does with them

/// Where somebody has a thing that they have hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Nook {
    /// in one of the drawers to either side
    Wing(usize),
    /// in the one behind all the others
    Last,
    /// under a sleeve: their left or right
    Sleeve(usize),
    /// sewn in at the collar
    Lining,
    /// in the shut hand
    Fist(usize),
    /// behind their back, where one holds what is too large to be hidden
    Behind(usize),
}
#[derive(Clone, Copy, Debug)]
struct Hid {
    i: u8,
    sort: u8,
    at: Nook,
    /// how it lies on its flattest side, how high its middle is then, how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
    /// how high it is as it stands
    high: f32,
    big: bool,
}

struct Smith<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    k: f32,
    low: f32,
    hid: Vec<Hid>,
    l: Hand,
    r: Hand,
    disc: Hand,
    lamp: Hand,
    bar: Hand,
    m: Hands,
    /// to which side their back is turned a little, and how far round they stand
    side: f32,
    deg: f32,
    gate: Id,
    tray: Id,
    /// how large the frame is on them
    size: f32,
    /// what lies on the felt already, and how high it is piled up
    laid: Vec<(Hid, Vec3)>,
    pile: f32,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut m = Smith::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "ear" => m.by_ear(&mut s),
        "bar" => m.with_the_bar(&mut s),
        "looked" => m.looked(&mut s),
        "shut" => m.shut_again(&mut s),
        _ => m.key_after_key(&mut s),
    }
    s.done()
}

impl<'a> Smith<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Smith<'a> {
        let (k, low) = (Plate::big(j), Plate::low(j));
        let mut d = s.dice.fork("where they have hidden it");
        let arm = |i: usize| j.has & [Part::ArmL, Part::ArmR][i].bit() != 0;
        let (mut fist, mut lining, mut sleeve) = (false, false, [false; 2]);
        let mut hid: Vec<Hid> = vec![];
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            let big = q.max_element() > 0.23 || half > 0.075;
            let side = match t.from { from::HAND_L | from::POCKET_L | from::ARM_L | from::SHIN_L => 0, from::HAND_R | from::POCKET_R | from::ARM_R | from::SHIN_R => 1, _ => d.below(2) };
            let side = if arm(side) { side } else { 1 - side };
            let thin = half < 0.035 && wide < 0.17;
            let at = if big { Nook::Behind(side) }
                else if t.from == from::FIST && arm(side) && !fist && half < 0.05 { Nook::Fist(side) }
                else if t.from == from::LINING && !lining && half < 0.02 { Nook::Lining }
                else if matches!(t.from, from::ARM_L | from::ARM_R | from::SHIN_L | from::SHIN_R) && arm(side) && !sleeve[side] && thin { Nook::Sleeve(side) }
                else if t.from == from::NOWHERE && t.sort == sort::PAPER && !lining && d.chance(0.35) { Nook::Lining }
                else if t.from == from::NOWHERE && thin && wide < 0.10 && arm(side) && !fist && d.chance(0.22) { Nook::Fist(side) }
                else if t.from == from::NOWHERE && thin && wide < 0.10 && arm(side) && !sleeve[side] && d.chance(0.25) { Nook::Sleeve(side) }
                else { Nook::Wing(0) };
            match at { Nook::Fist(_) => fist |= t.there(), Nook::Lining => lining |= t.there(), Nook::Sleeve(x) => sleeve[x] |= t.there(), _ => {} }
            // (the n-th thing of the score is the n-th of theirs, whether there is one or not)
            let n = s.thing(Spot::limb(J::Chest, [0.0, 0.0, 0.05]), lies);
            s.size(n, 0.0, 0.0, 0.0, Ease::Line);
            if t.there() { hid.push(Hid { i: i as u8, sort: t.sort, at, lies, half: half * 0.5, wide: wide * 0.5, high: q.y, big }); }
        }
        // ---- the one that they mind most is in the drawer behind all the others; the rest are dealt out, left and right
        let last = hid.iter().filter(|h| h.at == Nook::Wing(0)).max_by_key(|h| (j.things[h.i as usize].dear, h.i)).map(|h| h.i);
        let mut order = [0usize, 1, 2, 3, 4, 5];
        d.shuffle(&mut order);
        let mut n = 0;
        for h in hid.iter_mut().filter(|h| h.at == Nook::Wing(0)) { if Some(h.i) == last { h.at = Nook::Last; } else { h.at = Nook::Wing(order[n % 6]); n += 1; } }
        let side = if MAKE.options[(j.option as usize).min(4)].id == "bar" { 1.0 } else { s.dice.sign() };
        let deg = 180.0 - side * s.dice.range(24.0, 36.0);
        let hand = |s: &Score, n: &str| s.hand(rig.arm(n));
        let (l, r, disc, lamp, bar) = (hand(s, "l"), hand(s, "r"), hand(s, "disc"), hand(s, "lamp"), hand(s, "bar"));
        let e = Smith { rig, j, p: Plate::of(rig), k, low, hid, l, r, disc, lamp, bar, m: Hands::new(j.cruel, 0.15, 1.05 - 0.25 * j.cruel), side, deg, gate: rig.bone("gate"), tray: rig.bone("tray"), size: (0.90 * k).clamp(0.62, 1.30), laid: vec![], pile: 0.0 };
        // ---- what is behind the doors is not there until they are opened
        for q in WINGS.into_iter().chain(["last", "seam"]) { s.set(rig.bone(q), Dof::Size, -1.0); }
        s.lamp(light(rig, "seam"), 0.0, 0.01, 0.0);
        for h in &e.hid { let at = e.nook(h); s.lay(h.i, 0.0, 0.0, at, e.lies(h), Ease::Line, [0.0; 3]); }
        e
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    /// Where a place on them is in the room, once they have been turned: as on whoever is 1.65 m tall, looks to -z, and stands at nought.
    fn at(&self, p: P3) -> Vec3 { Plate::place(self.j, self.deg, p) }
    /// How a thing lies where they have it.
    fn lies(&self, h: &Hid) -> Quat { if h.big { Quat::IDENTITY } else { h.lies } }
    /// Where that is.
    fn nook(&self, h: &Hid) -> Spot {
        let k = self.k;
        match h.at {
            Nook::Wing(n) => { let twin = self.hid.iter().filter(|q| q.i < h.i && q.at == h.at).count() as f32; Spot::on(self.part(WINGS[n]), [0.035 * twin, -0.012 + h.half / self.size, 0.010 * twin]) }
            Nook::Last => Spot::on(self.part("last"), [0.0, -0.012 + h.half / self.size, 0.0]),
            Nook::Sleeve(x) => Spot::limb([J::ElbowL, J::ElbowR][x], [[-1.0f32, 1.0][x] * 0.030 * k, -0.125 * k, 0.010]),
            Nook::Lining => Spot::limb(J::Chest, [0.055 * self.side * k, 0.130 * k, 0.085 * k]),
            Nook::Fist(x) => Spot::limb([J::HandL, J::HandR][x], [0.0, -0.045 * k, -0.012 * k]),
            Nook::Behind(x) => Spot::limb(J::Chest, [[-1.0f32, 1.0][x] * 0.12 * k, -0.16 * k - h.high * 0.10, 0.10 * k + h.half]),
        }
    }
    /// Straight out from their back, in the room.
    fn back(&self) -> Vec3 { Quat::from_rotation_y(self.deg.to_radians()) * Vec3::Z }
    /// And across it, to their right.
    fn across(&self) -> Vec3 { Quat::from_rotation_y(self.deg.to_radians()) * Vec3::X }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { s.say(t, Voice::Staff, about); }
    fn answers(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { s.say(t, Voice::Victim, about); } }
    fn hand(&mut self, right: bool) -> &mut Hand { if right { &mut self.r } else { &mut self.l } }
    /// Which of its hands is on that side of the room.
    fn on_side(x: f32) -> bool { x > 0.0 }

    // ---- how it goes about it

    /// A hand goes to a place behind them. It never goes through them: whoever comes from the wall goes round by the side first.
    fn reaches(&mut self, s: &mut Score, right: bool, t: f32, long: f32, to: Spot, near: Vec3, way: Way, e: Ease) -> f32 {
        let x = if right { 1.0f32 } else { -1.0 };
        let h = if right { &mut self.r } else { &mut self.l };
        h.t = h.t.max(t);
        let far = match s.told(h) { Spot::At(p) => p.z > -0.35, Spot::On(b, _) => b != self.gate && b != self.tray || b == self.tray, _ => false };
        s.point(h, way, long * 0.8);
        if far {
            let p = Vec3::new(x * (0.80 + 0.12 * self.k), near.y.clamp(1.0, 2.2) + 0.12, -0.42);
            s.to(h, Spot::At(p), long * 0.55, Ease::Soft);
            s.to(h, to, long * 0.55, e);
        } else { s.to(h, to, long, e); }
        h.t
    }
    /// The face turns there, or comes nearer by so much; the light in the hole goes before it.
    fn looks(&self, s: &mut Score, t: f32, long: f32, down: f32, round: f32, near: f32) { self.stoops(s, t, long, down, round, near, 0.0) }
    /// The same, and it comes down by so much, until it is on a level with whoever it is.
    #[allow(clippy::too_many_arguments)]
    fn stoops(&self, s: &mut Score, t: f32, long: f32, down: f32, round: f32, near: f32, low: f32) {
        let f = self.part("face");
        s.go(f, Dof::Y, t, long, -low, Ease::Soft);
        s.go(f, Dof::RX, t, long, -down, Ease::Soft);
        s.go(f, Dof::RY, t, long, round, Ease::Soft);
        s.go(f, Dof::Z, t, long, -near, Ease::Soft);
        s.pays(self.rig, self.rig.cord("neck"), t, long, ((0.20 + near).hypot(low) + 0.02 + down.abs() * 0.0008).min(NECK), Ease::Soft);
        let i = self.part("iris");
        s.go(i, Dof::Y, t, long * 0.4, -(down / 40.0).clamp(-1.0, 1.0) * 0.016, Ease::Snap);
        s.go(i, Dof::X, t, long * 0.4, (round / -40.0).clamp(-1.0, 1.0) * 0.022, Ease::Snap);
    }
    fn blinks(&self, s: &mut Score, t: f32, bright: f32) {
        let i = light(self.rig, "iris");
        s.lamp(i, t, 0.05, bright);
        s.lamp(i, t + 0.22, 0.6, 1.0);
        s.go(self.part("iris"), Dof::Size, t, 0.05, 0.35 * (bright - 1.0), Ease::Snap);
        s.go(self.part("iris"), Dof::Size, t + 0.2, 0.5, 0.0, Ease::Soft);
    }
    fn pricks(&self, s: &mut Score, t: f32, long: f32) { for (n, x) in [("ear.l", -1.0f32), ("ear.r", 1.0)] { let late = s.dice.range(0.0, 0.08); s.go(self.part(n), Dof::RY, t + late, 0.10, -x * 24.0, Ease::Snap); s.go(self.part(n), Dof::RY, t + long, 0.5, 0.0, Ease::Soft); } }
    /// The lamp is held over their shoulder, and looks at a place on them.
    fn shines(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Spot) {
        let h = &mut self.lamp;
        h.t = h.t.max(t);
        s.point(h, Way::To(to), long * 0.8);
        s.over(h, Spot::At(at), long, Ease::Soft, [0.0, 0.25, 0.0]);
    }

    /// They have come; they are turned round, by an elbow that nobody touches, until they have their back to the hall and look up into the hole. Then the cuffs. Says when it is so.
    fn begins(&mut self, s: &mut Score) -> f32 {
        let j = self.j;
        let come = self.p.comes(s, self.rig, j);
        s.sees(0, 0.6, Some(Spot::On(self.part("face"), Vec3::ZERO)));
        // ---- on the way: the face looks round at them, the rings stop, the hands are rubbed
        self.looks(s, 0.2, 0.7, 16.0, -34.0, 0.0);
        self.looks(s, 1.2, come - 1.0, 26.0, 0.0, 0.10);
        self.pricks(s, 0.25, 1.4);
        plays(s, self.rig, if s.dice.clone().chance(0.5) { "l" } else { "r" }, 0.3, 2.2);
        for i in 0..3 { let to = s.dice.range(18.0, 40.0) * s.dice.sign(); ring(s, self.rig, i, 0.3 + 0.15 * i as f32, 0.9, to); }
        self.answers(s, come * 0.45, "here");
        self.says(s, come * 0.85, "greets");
        // ---- "if you would": both hands beside them, as one turns somebody whom one does not want to touch
        let t = come + 0.05;
        for (h, x) in [(&mut self.l, -1.0f32), (&mut self.r, 1.0)] {
            h.t = t - 0.5;
            s.point(h, Way::dir([-x * 0.9, -0.1, -0.35]), 0.5);
            s.open(h, 0.85, 0.4, Ease::Soft);
            s.to(h, Spot::At(Vec3::new(x * (0.42 + 0.14 * self.k), (0.98 - self.low).max(0.3) * self.k + 0.14, -0.40)), 0.6, Ease::Soft);
        }
        let secs = 1.15 + 0.35 * j.cruel;
        self.p.turns(s, t + 0.10, secs, self.deg);
        for (h, x) in [(&mut self.l, -1.0f32), (&mut self.r, 1.0)] {
            h.t = t + 0.1;
            // (they go round with them, half of the way)
            let y = (0.98 - self.low).max(0.3) * self.k + 0.14;
            s.to(h, Spot::At(Vec3::new(x * (0.46 + 0.14 * self.k), y, -0.55 + x * 0.10 * self.side)), secs * 0.6, Ease::Soft);
            s.to(h, Spot::At(Vec3::new(x * (0.62 + 0.14 * self.k), y + 0.10, -0.46)), secs * 0.4, Ease::Soft);
        }
        s.fight(0, t, 0.6, j.fight * 0.55);
        let q = self.p.cuffs(s, j, t + secs * 0.75, None);
        s.sees(0, t + secs * 0.7, Some(Spot::On(self.part("iris"), Vec3::ZERO)));
        self.answers(s, t + secs * 0.9, "turned");
        let over = self.at([0.24 * self.side, 1.62, 0.40]) + Vec3::Y * 0.10;
        self.shines(s, t + 0.4, 1.2, over.max(Vec3::new(-9.0, 1.35, -9.0)), Spot::limb(J::Chest, [0.0, 0.0, 0.10]));
        q.max(t + secs + 0.10)
    }
    /// The disc goes along their back, with a knock beside it: solid, solid, solid; and then it is not. `gently`: without a knock.
    fn sounds(&mut self, s: &mut Score, t: f32, gently: bool) -> f32 {
        let (b, a) = (self.back(), self.across());
        let knocks = Self::on_side(-self.side);
        self.disc.t = self.disc.t.max(t - 0.9);
        let mut v = vec![[-0.13f32, 1.20f32], [0.13, 1.21], [0.10, 1.00], [-0.11, 1.02]];
        s.dice.shuffle(&mut v);
        v.truncate(if gently { 1 } else { s.dice.int(2, 3) as usize });
        v.push([0.0, 1.10]);
        let n = v.len();
        for (i, p) in v.into_iter().enumerate() {
            let c = self.at([p[0], p[1], 0.125]);
            let h = &mut self.disc;
            s.point(h, Way::Body(J::Chest, Vec3::NEG_Z), 0.4);
            // (from the face it comes round them, on the side of the lamp)
            if i == 0 { s.over(h, Spot::At(c + b * 0.16 + a * 0.30 * -self.side), 0.75, Ease::Soft, [0.62 * self.side, 0.15, 0.0]); }
            s.to(h, Spot::At(c + b * 0.10), 0.26, Ease::Soft);
            s.to(h, Spot::At(c + b * 0.012), 0.20, Ease::Stalk);
            let q = h.t;
            s.sound(q, "arm.mill.tap", Spot::At(c), 0.18, 1.3);
            let hollow = i + 1 == n;
            if !gently {
                let o = c + a * (0.10 * -self.side) + Vec3::Y * 0.03;
                let w = Way::Body(J::Chest, Vec3::new(self.side * 0.35, -0.10, -1.0).normalize());
                self.reaches(s, knocks, q - 0.55, 0.5, Spot::At(o + b * 0.10), o, w, Ease::Soft);
                let h = self.hand(knocks);
                s.open(h, 0.15, 0.2, Ease::Soft);
                for u in 0..if hollow { 3 } else { 2 } {
                    s.to(h, Spot::At(o + b * 0.015), 0.09, Ease::Hit);
                    s.sound(h.t, "arm.mill.knock", Spot::At(o), 0.40, if hollow { 0.62 } else { 1.05 } + 0.03 * u as f32);
                    s.to(h, Spot::At(o + b * 0.08), 0.13, Ease::Out);
                }
                let q = h.t;
                self.disc.t = self.disc.t.max(q);
            }
            s.wait(&mut self.disc, if hollow { 0.35 + 0.5 * self.j.cruel } else { 0.15 });
            if hollow { let q = self.disc.t; self.pricks(s, q - 0.35, 1.2); self.blinks(s, q - 0.30, 1.9); for i in 0..3 { let was = s.now(self.part(RINGS[i].name), Dof::RZ, q); ring(s, self.rig, i, q - 0.3, 0.25, was + [12.0, -15.0, 20.0][i]); } }
        }
        let q = self.disc.t;
        s.to(&mut self.disc, Spot::At(self.at([-0.42 * self.side, 1.30, 0.34])), 0.5, Ease::Soft);
        self.answers(s, q - 0.2, "seam");
        q
    }
    /// The frame is fetched, laid on between their shoulder blades, and pressed: and there is a line of light in it, where the doors meet.
    fn frames(&mut self, s: &mut Score, t: f32) -> f32 {
        let g = self.gate;
        let (b, a) = (self.back(), self.across());
        let slow = 1.0 + 0.3 * self.j.cruel;
        // (the hand that has it is the one on whose side it hangs)
        self.r.t = self.r.t.max(t - 0.4);
        s.point(&self.r, Way::With(g, Vec3::new(0.2, -0.3, -1.0)), 0.5);
        s.open(&self.r, 0.45, 0.3, Ease::Soft);
        let grip = Spot::on(g, [0.0, GATE[1] * 1.25, 0.045]);
        s.over(&mut self.r, grip, 0.75, Ease::Soft, [0.30, 0.1, -0.10]);
        s.open(&self.r, 0.05, 0.15, Ease::Snap);
        s.sound(self.r.t, "arm.mill.unhook", grip, 0.45, 1.3);
        let t = self.r.t + 0.12;
        s.go(g, Dof::Size, t, 0.7, self.size - 1.0, Ease::Soft);
        let round = Quat::from_rotation_y(self.deg.to_radians());
        let c = self.at([0.0, 1.095, 0.0]);
        let w = Vec3::new(0.74 + 0.16 * self.k, c.y.max(1.0) + 0.16, -0.30);
        s.rides(self.rig, g, t, 0.50 * slow, Spot::At(w), Quat::from_rotation_y(-1.9), Ease::Soft, [0.0, 0.06, 0.0]);
        let q = s.rides(self.rig, g, t + 0.50 * slow, 0.55 * slow, Spot::At(c + b * 0.42 + a * 0.05), round, Ease::Soft, [0.10, 0.0, -0.10]);
        let on = |out: f32| Spot::limb(J::Chest, [0.0, 0.055 * self.k, (0.112 + out) * self.k]);
        let q = s.rides(self.rig, g, q, 0.40, on(0.10), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        let q = s.rides(self.rig, g, q + 0.10 + 0.4 * self.j.cruel, 0.22, on(0.0), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        s.sound(q, "arm.mill.clamp", Spot::on(g, [0.0; 3]), 0.5, 0.9);
        s.cue(q, What::Dread(0.15 + 0.10 * self.j.cruel));
        self.r.t = self.r.t.max(q);
        s.wait(&mut self.r, 0.15);
        // ---- and there it is
        s.shown(self.part("seam"), q + 0.10, 0.35, true);
        let i = light(self.rig, "seam");
        s.lamp(i, q + 0.10, 0.10, 1.6);
        s.lamp(i, q + 0.35, 0.5, 0.7);
        s.sound(q + 0.10, "arm.mill.ring3", Spot::on(g, [0.0; 3]), 0.35, 1.5);
        self.says(s, q + 0.35, "seam");
        s.open(&self.r, 0.7, 0.2, Ease::Soft);
        s.to(&mut self.r, Spot::on(g, [0.20, 0.16, 0.24]), 0.4, Ease::Soft);
        q + 0.45
    }
    /// One of the keys from the outermost ring is tried. Says when it is out again; or, if it fits, when it has been turned as far as it goes.
    fn tries(&mut self, s: &mut Score, n: usize, t: f32, fits: bool) -> f32 {
        let g = self.gate;
        let key = self.part(TAKEN[n].0);
        let hub = Vec3::from(HUB);
        // ---- the rings go round until it hangs at the side, where the hand is
        let was = s.now(self.part(RINGS[0].name), Dof::RZ, t);
        let to = -TAKEN[n].1 + ((was + TAKEN[n].1) / 360.0).round() * 360.0;
        let long = 0.45 + 0.35 * ((to - was).abs() / 180.0);
        let q = ring(s, self.rig, 0, t, long, to);
        for i in 1..3 { let was = s.now(self.part(RINGS[i].name), Dof::RZ, t); let o = s.dice.range(18.0, 50.0) * [0.0, -1.0, 1.0][i] * (to - was).signum(); ring(s, self.rig, i, t + 0.08, long * 0.8, was + o); }
        let r = &mut self.r;
        r.t = r.t.max(q - 0.75);
        s.point(r, Way::dir([0.35, 0.0, 0.9]), 0.5);
        s.open(r, 0.6, 0.3, Ease::Soft);
        s.to(r, Spot::At(Vec3::new(0.98, 1.72, 0.02)), 0.35, Ease::Soft);
        s.to(r, Spot::At(hub + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.09)), 0.38, Ease::Soft);
        r.t = r.t.max(q + 0.03);
        s.to(r, Spot::At(hub + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.01)), 0.10, Ease::Snap);
        s.open(r, 0.06, 0.10, Ease::Snap);
        let hold = Spot::On(self.rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.020, 0.0));
        s.rides(self.rig, key, r.t + 0.04, 0.10, hold, Quat::from_rotation_x(PI), Ease::Soft, [0.0; 3]);
        s.wait(r, 0.14);
        s.sound(r.t, "arm.mill.key", hold, 0.45, 1.0 + 0.08 * n as f32);
        // ---- round them with it, and in
        s.to(r, Spot::At(Vec3::new(0.92 + 0.12 * self.k, self.at([0.0, 1.2, 0.0]).y.max(1.1) + 0.12, -0.34)), 0.42, Ease::Soft);
        s.point(r, Way::With(g, Vec3::NEG_Z), 0.45);
        let hole = |out: f32| Spot::on(g, [0.0, 0.004, 0.030 + 0.205 + out]);
        let e = *s.dice.pick(&[Ease::Soft, Ease::Stalk, Ease::Snap]);
        s.over(r, hole(0.10), 0.48, e, [0.12, 0.0, -0.18]);
        s.to(r, hole(0.055), 0.16, Ease::Soft);
        s.sound(r.t, "arm.mill.slot", Spot::on(g, [0.0, 0.0, 0.03]), 0.40, 1.1);
        s.to(r, hole(0.0), 0.20, Ease::Oil);
        // (the lock is on the door, and so the key goes with that)
        let into = Spot::on(self.part("leaf.r"), [-GATE[0] * 0.92, 0.004, 0.012 + 0.225]);
        s.rides(self.rig, key, r.t, 0.05, into, Quat::from_rotation_x(-FRAC_PI_2), Ease::Line, [0.0; 3]);
        s.wait(r, 0.06);
        let mut deg = 0.0;
        let turn = |s: &mut Score, r: &mut Hand, to: f32, long: f32, e: Ease| { s.roll(r, to, long, e); s.go(key, Dof::RY, r.t, long, -to, e); s.wait(r, long); };
        if fits {
            // ---- a quarter, a click; a quarter, a click; and it stays there
            s.wait(r, 0.10 + 0.35 * self.j.cruel);
            for u in 0..2 {
                deg += 90.0;
                turn(s, r, deg, 0.34, Ease::Hit);
                s.sound(r.t - 0.05, "arm.mill.keyturn", into, 0.6, 0.95 + 0.12 * u as f32);
                self.blink_seam(s, self.r.t, 2.0);
                let r = &mut self.r;
                s.wait(r, 0.12);
            }
            return self.r.t;
        }
        // ---- it goes so far and no further: to and fro, once harder; and that is that
        for (u, d) in [14.0f32, -8.0, 16.0, 0.0].into_iter().enumerate() { let long = s.dice.range(0.07, 0.13); turn(s, r, d, long, if u % 2 == 0 { Ease::Hit } else { Ease::Soft }); if u < 3 { s.sound(r.t, "arm.mill.snick", into, 0.35, 0.8 + 0.1 * u as f32); } }
        if s.dice.chance(0.5) { s.wait(r, 0.12 + 0.3 * self.j.cruel); }
        s.rides(self.rig, key, r.t, 0.04, hold, Quat::from_rotation_x(PI), Ease::Line, [0.0; 3]);
        s.wait(r, 0.05);
        s.to(r, hole(0.14), 0.16, Ease::Out);
        let out = r.t;
        // ---- over the shoulder with it: it lies on the heap with the others
        s.point(r, Way::dir([0.55, 0.45, -0.55]), 0.22);
        s.to(r, Spot::At(Vec3::new(0.88, 1.60, -1.02)), 0.24, Ease::Snap);
        s.open(r, 0.9, 0.06, Ease::Snap);
        let on = Vec3::from(HEAP) + Vec3::new(s.dice.range(-0.12, 0.12), 0.135, s.dice.range(-0.10, 0.10));
        let lies = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * Quat::from_rotation_x(FRAC_PI_2);
        let e = s.rides(self.rig, key, r.t, 0.52, Spot::At(on), lies, Ease::Line, [0.0, 0.35, 0.0]);
        s.sound(e, "arm.mill.key", Spot::At(on), 0.6, 1.2);
        s.go(self.part("heap"), Dof::Long, e, 0.05, 0.08, Ease::Out);
        s.go(self.part("heap"), Dof::Long, e + 0.05, 0.2, 0.0, Ease::Soft);
        // (when all this is over it hangs on the ring again: one never throws a key away)
        s.shown(key, e + 2.2, 0.2, false);
        s.returns(self.rig, key, e + 2.5, 0.02, Ease::Line, [0.0; 3]);
        s.shown(key, e + 2.7, 0.3, true);
        out
    }
    fn blink_seam(&self, s: &mut Score, t: f32, bright: f32) { let i = light(self.rig, "seam"); s.lamp(i, t, 0.04, bright); s.lamp(i, t + 0.12, 0.4, 0.8); }

    /// The doors go back; and out come the drawers, one beyond the other, to both sides, each with its own small bell. `hard`: all at once, and further than they are made for. Says when the last of
    /// them stands still.
    fn unfolds(&mut self, s: &mut Score, t: f32, hard: bool) -> f32 {
        let g = self.gate;
        for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] {
            let b = self.part(n);
            if hard {
                let q = s.go(b, Dof::RY, t, 0.10, x * -168.0, Ease::Hit);
                s.go(b, Dof::RY, q, 0.5, x * -150.0, Ease::Soft);
                if x > 0.0 { s.go(b, Dof::RZ, q, 0.35, -16.0, Ease::Hit); }
            } else { let e = *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Oil]); s.go(b, Dof::RY, t + if x > 0.0 { 0.0 } else { 0.18 }, 0.62, x * -128.0, e); }
        }
        s.sound(t, if hard { "arm.mill.crack" } else { "arm.mill.latch" }, Spot::on(g, [0.0; 3]), 0.7, 1.1);
        s.shown(self.part("seam"), t + 0.05, 0.15, false);
        let i = light(self.rig, "seam");
        s.lamp(i, t, 0.05, 2.4);
        s.lamp(i, t + 0.5, 0.8, 1.1);
        let mut end = t;
        let mut q = t + if hard { 0.05 } else { 0.40 };
        for row in 0..3 {
            for x in 0..2 {
                let n = row * 2 + x;
                let (b, sx) = (self.part(WINGS[n]), [-1.0f32, 1.0][x]);
                let from = Vec3::new(sx * GATE[0] * 0.30, 0.076 - 0.074 * row as f32, -0.060);
                let to = Vec3::new(sx * SPREAD[row][0], SPREAD[row][1], SPREAD[row][2]) - from;
                let t = q + if hard { s.dice.range(0.0, 0.05) } else { 0.10 * x as f32 };
                let long = if hard { 0.20 } else { 0.40 + 0.10 * row as f32 };
                let e = if hard { Ease::Snap } else { *s.dice.pick(&[Ease::Soft, Ease::Snap, Ease::Oil]) };
                s.shown(b, t, 0.05, true);
                s.go(b, Dof::Z, t, long * 0.5, to.z, e);
                s.go(b, Dof::X, t + long * 0.35, long, to.x, e);
                let u = s.go(b, Dof::Y, t + long * 0.45, long, to.y, Ease::Soft);
                let k = s.dice.range(3.0, 8.0);
                s.go(b, Dof::RZ, u - 0.1, 0.12, -sx * k, Ease::Out);
                s.go(b, Dof::RZ, u + 0.02, 0.4, 0.0, Ease::Soft);
                s.sound(u - 0.05, "arm.mill.drawer", Spot::on(b, [0.0; 3]), 0.45, 1.1 + 0.12 * row as f32);
                end = end.max(u);
            }
            q += if hard { 0.05 } else { 0.42 };
        }
        // (what lies in them is seen now)
        for h in &self.hid { if let Nook::Wing(_) = h.at { s.size(h.i, t + 0.2, 0.05, 1.0, Ease::Line); } }
        end
    }
    /// They go in again, in the order in which they came; the doors shut. Says when.
    fn folds(&mut self, s: &mut Score, t: f32) -> f32 {
        let mut end = t;
        for row in (0..3).rev() {
            for x in 0..2 {
                let b = self.part(WINGS[row * 2 + x]);
                let q = t + 0.16 * (2 - row) as f32 + 0.05 * x as f32;
                for d in [Dof::Y, Dof::X] { s.go(b, d, q, 0.30, 0.0, Ease::Soft); }
                let e = s.go(b, Dof::Z, q + 0.20, 0.18, 0.0, Ease::Hit);
                s.shown(b, e, 0.04, false);
                s.sound(e, "arm.mill.drawer", Spot::on(self.gate, [0.0; 3]), 0.35, 0.9 + 0.1 * row as f32);
                end = end.max(e);
            }
        }
        for n in ["leaf.l", "leaf.r"] { let b = self.part(n); s.go(b, Dof::RZ, end - 0.25, 0.2, 0.0, Ease::Soft); s.go(b, Dof::RY, end - 0.10, 0.30, 0.0, Ease::Hit); }
        let i = light(self.rig, "seam");
        s.lamp(i, end + 0.05, 0.2, 0.0);
        s.sound(end + 0.20, "arm.mill.lid", Spot::on(self.gate, [0.0; 3]), 0.6, 1.0);
        end + 0.22
    }
    /// The frame comes off, goes back on its hook; and there is nothing to be seen where it was.
    fn unframes(&mut self, s: &mut Score, t: f32) -> f32 {
        let g = self.gate;
        let (b, a) = (self.back(), self.across());
        let grip = Spot::on(g, [0.0, GATE[1] * 1.25, 0.045]);
        self.reaches(s, true, t - 0.55, 0.5, grip, self.at([0.0, 1.1, 0.1]), Way::With(g, Vec3::new(0.2, -0.3, -1.0)), Ease::Soft);
        s.open(&self.r, 0.05, 0.15, Ease::Snap);
        let t = self.r.t.max(t);
        s.sound(t, "arm.mill.unstick", Spot::on(g, [0.0; 3]), 0.5, 1.1);
        let c = self.at([0.0, 1.095, 0.0]);
        let round = Quat::from_rotation_y(self.deg.to_radians());
        let q = s.rides(self.rig, g, t, 0.25, Spot::At(c + b * 0.36), round, Ease::Out, [0.0; 3]);
        s.shown(self.part("seam"), t, 0.1, false);
        let w = Vec3::new(0.76 + 0.16 * self.k, c.y.max(1.0) + 0.14, -0.30);
        let q = s.rides(self.rig, g, q, 0.42, Spot::At(w + a * 0.0), Quat::from_rotation_y(-1.9), Ease::Soft, [0.10, 0.0, -0.10]);
        s.go(g, Dof::Size, q, 0.5, 0.0, Ease::Soft);
        let q = s.returns(self.rig, g, q, 0.62, Ease::Soft, [0.0, 0.08, 0.0]);
        s.sound(q, "arm.mill.hook", Spot::At(HOOK.into()), 0.45, 1.2);
        self.r.t = self.r.t.max(q);
        s.open(&self.r, 0.6, 0.2, Ease::Soft);
        s.home(&mut self.r, 0.9);
        t + 0.4
    }

    // ---- what they had

    /// The hand has it, from wherever they had hidden it: from that second on it is not theirs. It is held up in the light, and before them, if they are to see it; and laid on the felt. Says when
    /// it lies there.
    fn has(&mut self, s: &mut Score, h: &Hid, t: f32, shows: bool) -> f32 {
        let at = self.nook(h);
        let c = self.place_of(h);
        let side = match h.at { Nook::Wing(n) => (self.across() * [-1.0f32, 1.0][n % 2]).x, Nook::Behind(x) | Nook::Fist(x) | Nook::Sleeve(x) => (self.across() * [-1.0f32, 1.0][x]).x, _ => -self.side };
        let right = Self::on_side(side);
        let quick = self.m.secsish(1.0);
        let (way, over) = match h.at {
            Nook::Wing(_) | Nook::Last => (Way::With(self.gate, Vec3::new(0.0, -0.85, -0.45)), Vec3::Y * 0.12 + self.back() * 0.05),
            Nook::Lining => (Way::Body(J::Chest, Vec3::new(0.0, -0.9, -0.4)), Vec3::Y * 0.14 + self.back() * 0.05),
            Nook::Sleeve(_) | Nook::Fist(_) => (Way::dir([-side.signum() * 0.8, -0.45, 0.15]), Vec3::new(side.signum() * 0.16, 0.08, 0.0)),
            Nook::Behind(_) => (Way::DOWN, Vec3::Y * (0.18 + h.high * 0.4) + self.back() * 0.06),
        };
        let top = if h.big { Vec3::Y * h.high * 0.42 } else { Vec3::ZERO };
        self.reaches(s, right, t, 0.42 * quick, Spot::At(c + top + over), c, way, Ease::Soft);
        let grip = if h.big { Spot::At(c + top) } else { at };
        let rig = self.rig;
        let hh = self.hand(right);
        s.open(hh, if h.big { 1.0 } else { 0.7 }, 0.18, Ease::Soft);
        s.to(hh, grip, 0.24 * quick, Ease::Soft);
        s.open(hh, if h.big { 0.55 } else { 0.10 }, 0.12, Ease::Snap);
        s.wait(hh, 0.06);
        // (it has it)
        let lies = if h.big { Quat::IDENTITY } else { Quat::from_rotation_x(0.35) * h.lies };
        let hold = Spot::On(rig.arms[hh.arm].tool, Vec3::new(0.0, -PICK - if h.big { h.high * 0.42 } else { 0.004 }, 0.0));
        s.size(h.i, hh.t - 0.06, 0.05, 1.0, Ease::Line);
        s.lay(h.i, hh.t, 0.12, hold, if h.big { Quat::from_rotation_x(0.0) } else { lies }, Ease::Soft, [0.0; 3]);
        s.wait(hh, 0.12);
        s.deed(hh.t, Deed::Take(h.i));
        let took = hh.t;
        let (n, loud, high) = lands(h.sort);
        s.sound(took, n, hold, loud * 0.30, high * 1.1);
        s.cue(took, What::Dread(0.12 + 0.10 * (self.j.things[h.i as usize].dear as f32 / 255.0)));
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.22 + self.back() * 0.10), 0.26 * quick, Ease::Out);
        if shows {
            // ---- past their face with it, slowly enough: so that they need not ask which it was
            let f = self.at([0.0, 1.44, -0.34]);
            let f = Vec3::new(side.signum() * (0.40 + 0.08 * self.k), f.y.max(0.9), f.z);
            let hh = self.hand(right);
            s.point(hh, Way::dir([-side.signum() * 0.35, -0.85, 0.1]), 0.4);
            s.over(hh, Spot::At(f), 0.62 * quick, Ease::Soft, [side.signum() * 0.18, 0.05, 0.0]);
            let q = hh.t;
            s.wait(hh, 0.45 + 0.9 * self.j.cruel);
            let d = s.dice.range(40.0, 90.0) * s.dice.sign();
            s.roll(&Hand { t: q, ..*self.hand(right) }, d, 0.6, Ease::Soft);
            if self.j.awake { s.sees(0, q - 0.2, Some(Spot::thing(h.i))); }
        }
        self.lays_down(s, h, right, quick)
    }
    /// Where a hiding place is in the room, with whoever has it standing as they stand now.
    fn place_of(&self, h: &Hid) -> Vec3 {
        let g = self.at([0.0, 1.095, 0.112]);
        let (b, a) = (self.back(), self.across());
        match h.at {
            Nook::Wing(n) => { let (x, row) = ([-1.0f32, 1.0][n % 2], n / 2); g + (a * x * SPREAD[row][0] + Vec3::Y * SPREAD[row][1] + b * SPREAD[row][2]) * self.size }
            Nook::Last => g + b * 0.19 * self.size,
            Nook::Lining => self.at([0.055 * self.side, 1.18, 0.10]),
            Nook::Sleeve(x) => self.at([[-1.0f32, 1.0][x] * 0.25, 0.78, 0.0]),
            Nook::Fist(x) => self.at([[-1.0f32, 1.0][x] * 0.21, 0.60, 0.0]),
            Nook::Behind(x) => self.at([[-1.0f32, 1.0][x] * 0.12, 0.88, 0.12]) - Vec3::Y * h.high * 0.10,
        }
    }
    /// On to the felt with it. Each has a place of its own; what is large goes in the middle, and whatever comes after it on top.
    fn lays_down(&mut self, s: &mut Score, h: &Hid, right: bool, quick: f32) -> f32 {
        let n = self.laid.iter().filter(|l| !l.0.big).count();
        let c = if h.big { Vec3::new(0.0, 0.0215 + self.pile + h.half, 0.0) } else { Vec3::new(-0.150 + 0.100 * (n % 4) as f32, 0.0215 + self.pile + h.half, if n / 4 % 2 == 0 { -0.070 } else { 0.075 }) };
        if h.big { self.pile += h.half * 2.0; }
        let turn = Quat::from_rotation_y(if h.big { if h.lies_long(self.j) { FRAC_PI_2 } else { 0.0 } } else { s.dice.range(-0.5, 0.5) }) * h.lies;
        let on = Spot::On(self.tray, c);
        self.laid.push((*h, c));
        let x = if right { 1.0f32 } else { -1.0 };
        let hh = self.hand(right);
        s.point(hh, Way::dir([-0.25 * x, -0.95, 0.10]), 0.5 * quick);
        // (the one from the other side goes over before them, high enough; the other one is there already)
        let from = TABLE;
        if right { s.over(hh, Spot::At(Vec3::new(0.10, 2.02, 0.22)), 0.55 * quick, Ease::Soft, [0.30, 0.0, -0.20]); s.to(hh, Spot::At(Vec3::new(from[0] + c.x + 0.10, from[1] + c.y + 0.30, from[2] + c.z)), 0.50 * quick, Ease::Soft); }
        else { s.over(hh, Spot::At(Vec3::new(from[0] + c.x - 0.02, from[1] + c.y + 0.24, from[2] + c.z - 0.05)), 0.62 * quick, Ease::Soft, [-0.22, 0.05, 0.0]); }
        s.to(hh, Spot::On(self.tray, c + Vec3::Y * (0.02 + if h.big { h.half } else { 0.0 })), 0.20 * quick, Ease::Soft);
        s.lay(h.i, hh.t - 0.02, 0.10, on, turn, Ease::Soft, [0.0; 3]);
        s.open(hh, 0.8, 0.15, Ease::Out);
        let (n, loud, high) = lands(h.sort);
        s.sound(hh.t, if h.big { n } else { "arm.mill.felt" }, on, loud * 0.45, high);
        s.wait(hh, 0.09);
        s.to(hh, Spot::On(self.tray, c + Vec3::new(0.0, 0.26, -0.05)), 0.22 * quick, Ease::Out);
        hh.t
    }
    /// The tray goes back along its rail and tips: and everything slides on to the belt.
    fn sends(&mut self, s: &mut Score, t: f32) -> f32 {
        if self.laid.is_empty() { return t; }
        let (t0, tray) = (self.part("table"), self.tray);
        s.hum(t, 1.0, "arm.on.mill.rollers", Spot::on(t0, [0.0; 3]), 0.4, 1.0);
        let q = s.go(t0, Dof::Z, t, 1.0, RUN, Ease::Oil);
        let q = s.go(tray, Dof::RX, q, 0.34, 40.0, Ease::Hit);
        s.sound(q, "arm.mill.toggle", Spot::on(tray, [0.0; 3]), 0.5, 0.9);
        let mut last = q;
        let mut v = self.laid.clone();
        v.sort_by(|a, b| b.1.z.total_cmp(&a.1.z).then(b.1.y.total_cmp(&a.1.y)));
        for (n, (h, c)) in v.into_iter().enumerate() {
            let turn = Quat::from_rotation_y(if h.big { if h.lies_long(self.j) { FRAC_PI_2 } else { 0.0 } } else { s.dice.range(-0.8, 0.8) }) * h.lies;
            let at = Vec3::new(TABLE[0] + c.x * 1.15 - if h.big { 0.16 * n as f32 } else { 0.0 }, BELT[0] + h.half, BELT[1] + if h.big { 0.0 } else { s.dice.range(-0.06, 0.08) });
            let e = s.lay(h.i, q - 0.10 + 0.07 * n as f32, 0.36, Spot::At(at), turn, Ease::In, [0.0, 0.06, 0.0]);
            let (what, loud, high) = lands(h.sort);
            s.sound(e, what, Spot::At(at), loud * 0.55, high);
            s.deed(e, Deed::Out(h.i, 1));
            s.size(h.i, e + 0.03, 0.03, 0.0, Ease::Line);
            last = last.max(e + 0.06);
        }
        s.go(tray, Dof::RX, last + 0.2, 0.3, 0.0, Ease::Soft);
        s.go(t0, Dof::Z, last + 0.45, 0.9, 0.0, Ease::Oil);
        last
    }
    /// They are let go of, turned on, and sent. The hands do one thing more: something at their collar, or their sleeve, is laid straight that was straight. Says when they are gone.
    fn ends(&mut self, s: &mut Score, t: f32, done: &'static str) -> f32 {
        self.says(s, t + 0.1, done);
        let b = self.back();
        let left = !Self::on_side(-self.side) || s.dice.chance(0.3);
        if self.j.cruel > 0.15 || s.dice.chance(0.5) {
            let c = self.at([0.10 * self.side, 1.17, 0.12]);
            self.reaches(s, left, t - 0.3, 0.55, Spot::At(c + b * 0.10), c, Way::Body(J::Chest, Vec3::new(0.0, -0.5, -0.85)), Ease::Soft);
            let h = self.hand(left);
            s.open(h, 0.35, 0.2, Ease::Soft);
            for _ in 0..2 { s.to(h, Spot::At(c + b * 0.035 + Vec3::Y * 0.02), 0.20, Ease::Soft); s.to(h, Spot::At(c + b * 0.035 - Vec3::Y * 0.10), 0.30, Ease::Soft); s.sound(h.t - 0.15, "arm.mill.brush", Spot::At(c), 0.2, 1.3); s.to(h, Spot::At(c + b * 0.12), 0.14, Ease::Out); }
        }
        let q = self.hand(left).t.max(t + 0.35);
        let to = self.sends(s, q - 0.4);
        for right in [true, false] { let h = self.hand(right); h.t = h.t.max(q); if h.t < q + 6.0 { s.home(h, 1.0); } }
        self.disc.t = self.disc.t.max(q - 0.5);
        s.over(&mut self.disc, Spot::At(Vec3::new(-0.70 * self.side, 1.55, -0.20)), 0.45, Ease::Soft, [0.0; 3]);
        s.home(&mut self.disc, 0.8);
        self.lamp.t = self.lamp.t.max(q);
        s.home(&mut self.lamp, 1.2);
        s.sees(0, q + 0.3, None);
        s.fight(0, q, 0.4, self.j.fight * 0.35);
        let end = self.p.goes(s, self.rig, self.j, q);
        self.looks(s, q + 0.4, 1.4, 20.0, 30.0, 0.05);
        self.looks(s, end - 1.1, 1.0, 0.0, 0.0, 0.0);
        s.pays(self.rig, self.rig.cord("neck"), end - 0.2, 0.2, 0.18, Ease::Soft);
        self.answers(s, end - 2.3, "gone");
        for i in 0..3 { ring(s, self.rig, i, end - 1.6 + 0.1 * i as f32, 1.2, 0.0); }
        s.end(end.max(to + 0.3));
        end
    }
}
impl Hid {
    /// Does it reach further forward and back than from left to right, as it lies?
    fn lies_long(&self, j: &Job) -> bool { let q = self.lies * Vec3::from(j.things[self.i as usize].size); q.z.abs() > q.x.abs() }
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
