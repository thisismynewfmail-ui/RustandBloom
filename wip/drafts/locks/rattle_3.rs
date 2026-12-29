
// ------------------------------------------------------------------------------------------------ what it does with them

/// Something they have about them, as far as it has to do with it.
#[derive(Clone, Copy, Debug)]
struct Bit {
    i: u8,
    sort: u8,
    /// where they have it, on whoever is 1.65 m tall, between their soles nought; and which way it comes out there
    at: Vec3,
    out: Vec3,
    /// the note at which it answers, 0 low .. 1 high
    note: f32,
    /// too large for a throat
    big: bool,
    /// how it lies, how high its middle is then, and how far it goes to the side
    lies: Quat,
    half: f32,
    wide: f32,
}
/// Something that has fallen: when, where on the fan (degrees from behind them, over their right, and how far out).
#[derive(Clone, Copy, Debug)]
struct Fell { b: Bit, t: f32, deg: f32, r: f32 }

/// How often it shakes them in a second, for such a note.
fn hertz(note: f32) -> f32 { 4.2 + 8.0 * note }

struct Ear<'a> {
    rig: &'a Rig,
    j: &'a Job,
    p: Plate,
    /// how large they are, 1 for 1.65 m; how much lower everything on them is, if they have no legs to stand on; how far they are lifted
    k: f32,
    low: f32,
    up: f32,
    bits: Vec<Bit>,
    cage: Id,
    t: [Hand; 5],
    tap: Hand,
    fell: Vec<Fell>,
    /// from when on it shakes how often
    pace: Vec<(f32, f32)>,
}

fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let mut e = Ear::new(&mut s, rig, j);
    match MAKE.options[(j.option as usize).min(MAKE.options.len() - 1)].id {
        "softly" => e.softly(&mut s),
        "blow" => e.blow(&mut s),
        "note" => e.note(&mut s),
        "listen" => e.listens(&mut s),
        _ => e.quiet(&mut s),
    }
    s.done()
}

impl<'a> Ear<'a> {
    fn new(s: &mut Score, rig: &'a Rig, j: &'a Job) -> Ear<'a> {
        let (k, low) = (Plate::big(j), Plate::low(j));
        // (whoever is very tall is lifted no further than there is room for under the horn)
        let up = (3.08 - plate::HIGH - 1.68 * k + low * k).clamp(0.08, LIFT);
        let mut d = s.dice.fork("where they have it");
        let mut bits = vec![];
        for (i, t) in j.things.iter().enumerate() {
            let q = Vec3::from(t.size);
            // (it lies on its flattest side)
            let (lies, half, wide) = if q.y <= q.x.min(q.z) { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else if q.x <= q.z { (Quat::from_rotation_z(FRAC_PI_2), q.x, q.y.max(q.z)) } else { (Quat::from_rotation_x(FRAC_PI_2), q.z, q.y.max(q.x)) };
            let big = q.max_element() > 0.30 || half > 0.13;
            let x = d.sign();
            // ---- a pocket at the side, a sleeve, the collar behind, the hair, the shaft of a boot; what is large they have under their arm
            let (at, out) = if big { (Vec3::new(x * 0.31, 0.74, 0.10), Vec3::new(x, 0.0, 0.25)) } else {
                let hip = (Vec3::new(x * 0.215, 0.87, 0.0), Vec3::new(x, 0.15, 0.0));
                let sleeve = (Vec3::new(x * 0.232, 0.725, -0.02), Vec3::new(x * 0.8, -0.3, -0.4));
                let collar = (Vec3::new(x * 0.05, 1.19, 0.125), Vec3::new(x * 0.4, 0.4, 1.0));
                let hair = (Vec3::new(x * 0.13, 1.56, 0.12), Vec3::new(x * 0.9, 0.3, 0.7));
                let boot = (Vec3::new(x * 0.115, 0.17, 0.03), Vec3::new(x, 0.35, 0.3));
                let pick = match t.sort {
                    sort::PAPER => d.weighted(&[0.4, 1.0, 0.8, 0.0, 0.6]),
                    sort::MONEY => d.weighted(&[1.0, 0.2, 0.0, 0.0, 0.5]),
                    sort::TRINKET if t.mass < 0.006 => d.weighted(&[0.0, 0.5, 0.6, 1.0, 0.0]),
                    sort::TRINKET => d.weighted(&[1.0, 0.7, 0.3, 0.1, 0.5]),
                    _ => 0,
                };
                [hip, sleeve, collar, hair, boot][pick]
            };
            let mut at = at;
            at.y -= low.min(at.y - 0.12).max(0.0);
            let note = (1.0 - (1.0 + t.mass * 9.0).ln() / 217.0f32.ln() + d.range(-0.07, 0.07)).clamp(0.02, 0.98);
            // (the n-th thing of the score is the n-th of theirs, whether there is one or not)
            let q = s.thing(Spot::on(plate_of(rig), [0.0, 1.0, 0.0]), lies);
            s.size(q, 0.0, 0.0, 0.0, Ease::Line);
            if t.sort != sort::NOTHING { bits.push(Bit { i: i as u8, sort: t.sort, at, out: out.normalize(), note, big, lies, half: half * 0.5, wide: wide * 0.5 }); }
        }
        for b in &bits { s.lay(b.i, 0.0, 0.0, Spot::On(plate_of(rig), b.at * k), b.lies, Ease::Line, [0.0; 3]); }
        let t = std::array::from_fn(|i| s.hand(rig.arm(TRUMPETS[i].name)));
        let tap = s.hand(rig.arm("tap"));
        Ear { rig, j, p: Plate::of(rig), k, low, up, bits, cage: rig.bone("shake.c"), t, tap, fell: vec![], pace: vec![(0.0, 6.0)] }
    }
    fn part(&self, n: &str) -> Id { self.rig.bone(n) }
    /// Where a place on them is in the room, once they are lifted.
    fn at(&self, p: Vec3) -> Vec3 { Vec3::from(plate::AT) + p * self.k + Vec3::Y * self.up }
    /// The same, for what is said of somebody who stands.
    fn high(&self, p: P3) -> Vec3 { self.at(Vec3::new(p[0], (p[1] - self.low).max(0.10), p[2])) }
    /// A place on the fan: how far round, how far out, how high over it.
    fn on_fan(&self, deg: f32, r: f32, high: f32) -> Spot { let a = deg.to_radians(); Spot::on(self.cage, [a.sin() * r, FLOOR + high, a.cos() * r]) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { if self.j.awake { s.say(t, Voice::Victim, about); } }

    // ---- how it moves

    /// A trumpet goes there and listens at something.
    fn send(&mut self, s: &mut Score, i: usize, t: f32, long: f32, at: Vec3, to: Spot, e: Ease) -> f32 {
        let h = &mut self.t[i];
        h.t = h.t.max(t);
        s.point(h, Way::To(to), long * 0.7);
        s.to(h, Spot::At(at), long, e);
        h.t
    }
    /// Where each of them waits, near enough to hear and not in anybody's way.
    fn post(&self, i: usize) -> Vec3 {
        let w = (self.k - 1.0) * 0.22;
        let p = [[-0.66 - w, 1.50, -0.18], [0.68 + w, 1.56, -0.12], [-0.70 - w, 0.62, -0.20], [0.72 + w, 0.56, -0.16], [0.34 + w, 1.74, 0.34]][i];
        self.high(p)
    }
    /// All of them turn to one place; those on its own side go close.
    fn all_to(&mut self, s: &mut Score, t: f32, b: &Bit) {
        let c = self.at(b.at);
        let near = if b.at.x < 0.0 { [0, 2] } else { [1, 3] };
        let near = near[(b.at.y < 1.0 - self.low * 0.8) as usize];
        for i in 0..5 {
            let late = s.dice.range(0.0, 0.14);
            if i == near || i == 4 && b.at.y > 1.1 {
                let o = b.out * (0.17 + b.wide.min(0.12)) + Vec3::new(0.0, if b.at.y < 1.0 { -0.05 } else { 0.03 }, if i == 4 { 0.08 } else { -0.04 });
                self.send(s, i, t + late, 0.26, c + o, Spot::At(c), Ease::Snap);
            } else {
                let q = self.post(i);
                self.send(s, i, t + late, 0.32, q + (c - q) * 0.12, Spot::At(c), Ease::Snap);
            }
        }
    }
    fn all_wait(&mut self, s: &mut Score, t: f32, long: f32, look: Spot) {
        for i in 0..5 { let late = s.dice.range(0.0, 0.25); let q = self.post(i); let o = Vec3::new(s.dice.range(-0.04, 0.04), s.dice.range(-0.05, 0.05), s.dice.range(-0.04, 0.04)); self.send(s, i, t + late, long, q + o, look, Ease::Stalk); }
    }
    /// From `t` on it shakes them so often, so strongly (1: as one would think), and has got there `long` later. What goes up and down goes by three wheels, one in the other.
    fn shakes(&mut self, s: &mut Score, t: f32, long: f32, hz: f32, much: f32) -> f32 {
        let was = self.pace.last().map_or(6.0, |p| p.1);
        let loud = (s.now(self.part("shake.b"), Dof::Y, t) * was / 0.030).clamp(0.0, 2.0);
        for (n, q) in [("shake.a", 1.0f32), ("shake.b", -2.0), ("shake.c", 1.0)] { s.spin(self.part(n), Vec3::X, t, long, hz * q); }
        let a = 0.030 / hz.max(2.0) * much;
        for n in ["shake.b", "shake.c"] { s.go(self.part(n), Dof::Y, t, long, a, Ease::Soft); }
        s.spin(self.part("wheel"), Vec3::Z, t, long, -hz / KNUCKLES as f32);
        s.hum_to(t, long, "arm.on.mill.shake", Spot::on(self.cage, [0.0, 0.1, 0.4]), [0.75 * loud.min(1.2), 0.75 * much.min(1.2)], [was / 8.0, hz / 8.0]);
        s.hum_to(t, long, "arm.on.mill.flywheel", Spot::on(self.part("wheel"), [0.0; 3]), [0.5 * loud.min(1.0), 0.5 * much.min(1.0)], [was / 8.0, hz / 8.0]);
        self.pace.push((t + long, hz));
        t + long
    }
    /// It stays as it is for so long: that is heard as well.
    fn stays(&self, s: &mut Score, t: f32, long: f32) -> f32 {
        let hz = self.pace.last().map_or(6.0, |p| p.1);
        let much = (s.now(self.part("shake.b"), Dof::Y, t) * hz / 0.030).clamp(0.0, 1.4);
        if much > 0.02 {
            s.hum(t, long, "arm.on.mill.shake", Spot::on(self.cage, [0.0, 0.1, 0.4]), 0.75 * much, hz / 8.0);
            s.hum(t, long, "arm.on.mill.flywheel", Spot::on(self.part("wheel"), [0.0; 3]), 0.5 * much.min(1.0), hz / 8.0);
        }
        s.end(t + long);
        t + long
    }
    /// How hard whatever lies on the fan is hit just then: metres a second.
    fn hit(&self, s: &Score, t: f32) -> f32 {
        let hz = { let k = self.pace.partition_point(|p| p.0 <= t).max(1); self.pace[k - 1].1 };
        s.now(self.part("shake.b"), Dof::Y, t) * 2.0 * TAU * hz
    }
    /// The wheel is stopped: a shoe on its rim, and whoever is on it is let down gently.
    fn stops(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        let b = self.part("brake");
        s.go(b, Dof::RZ, t, 0.16, 2.4, Ease::Hit);
        s.sound(t + 0.15, "arm.mill.squeak", Spot::on(b, [-0.5, 0.0, 0.0]), 0.6, 0.8);
        let hz = self.pace.last().map_or(6.0, |p| p.1);
        let q = self.shakes(s, t, long, hz * 0.45, 0.0);
        s.spin(self.part("wheel"), Vec3::Z, q, 0.35, 0.0);
        // (and it has not come to rest as it is made: the lead is up there somewhere, and falls to and fro until it hangs)
        s.go(b, Dof::RZ, q + 0.8, 0.4, 0.0, Ease::Soft);
        q
    }
    /// The teeth between two notes stand up one after another, as it goes past them.
    fn passes(&self, s: &mut Score, t: f32, long: f32, from: f32, to: f32) {
        let (a, b) = (from * (TEETH - 1) as f32, to * (TEETH - 1) as f32);
        if (b - a).abs() < 0.5 { return; }
        for (i, n) in TOOTH.into_iter().enumerate() {
            let u = (i as f32 - a) / (b - a);
            if !(0.0..=1.0).contains(&u) { continue; }
            let q = t + long * u;
            let high = s.dice.range(0.35, 0.8);
            s.go(self.part(n), Dof::Long, (q - 0.09).max(t - 0.05), 0.09, high, Ease::Out);
            s.go(self.part(n), Dof::Long, q, 0.16, 0.0, Ease::Soft);
        }
        s.sound(t + long * 0.4, "arm.mill.comb", Spot::At(tooth(TEETH / 2).0), 0.22, 0.7 + 0.8 * to);
    }
    /// Something has answered: its tooth stands up out of the jaw and does not come to rest, and those beside it tremble with it.
    fn answers(&self, s: &mut Score, t: f32, long: f32, note: f32) {
        let i = (note * (TEETH - 1) as f32).round() as i32;
        for (d, high) in [(0i32, 1.9f32), (-1, 0.5), (1, 0.45)] {
            let Some(n) = usize::try_from(i + d).ok().and_then(|i| TOOTH.get(i)) else { continue };
            let b = self.part(n);
            s.go(b, Dof::Long, t, 0.10, high, Ease::Out);
            let mut q = t + 0.10;
            while q < t + long - 0.12 { let v = high * s.dice.range(0.62, 1.10); s.go(b, Dof::Long, q, 0.065, v, Ease::Line); q += 0.065; }
            s.go(b, Dof::Long, q, 0.35, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.reed", Spot::At(tooth(i.clamp(0, TEETH as i32 - 1) as usize).0), 0.7, 0.55 + note);
    }
    /// The pen goes over the paper: so far to and fro, and less, and less.
    fn writes(&self, s: &mut Score, t: f32, much: f32) {
        let b = self.part("nib");
        let mut q = t;
        for i in 0..6 { let v = 24.0 * much * 0.66f32.powi(i) * if i % 2 == 0 { 1.0 } else { -1.0 }; s.go(b, Dof::RY, q, 0.07, v, Ease::Line); q += 0.07; }
        s.go(b, Dof::RY, q, 0.10, 0.0, Ease::Soft);
        s.sound(t, "arm.mill.pen", Spot::on(b, [0.0; 3]), 0.35 * much.min(1.2), 1.0);
    }
    /// The horn: how far down it hangs over whoever it is, without touching a hair of theirs.
    fn hangs(&self) -> f32 {
        let head = plate::HIGH + self.up + 1.70 * self.k - self.low * self.k + 0.16;
        let mut deg = -56.0f32;
        while deg < 34.0 {
            let (s, c) = deg.to_radians().sin_cos();
            let least = (0..12).map(|i| { let a = i as f32 / 12.0 * TAU; NAPE[1] + s * HORN[0] + a.cos() * HORN[1] * c }).fold(f32::MAX, f32::min);
            if least > head { break; }
            deg += 2.0;
        }
        deg.min(-10.0f32.max(deg))
    }
    /// It nods, or is raised: degrees from how it hangs by itself.
    fn nods(&self, s: &mut Score, t: f32, long: f32, deg: f32, e: Ease) -> f32 { s.go(self.part("horn"), Dof::RX, t, long, deg + 34.0, e) }

    // ---- how it has them, and lets go of them

    /// Where the ribs have to be turned to so that their cushions touch: at the post, at the elbow, at the cushion.
    fn ribs(&self, n: usize) -> ([f32; 3], f32) {
        let (x, row) = ([-1.0f32, 1.0][n % 2], n / 2);
        let there = self.j.has & if x < 0.0 { [Part::ArmL, Part::LegL][row].bit() } else { [Part::ArmR, Part::LegR][row].bit() } != 0;
        let side = if row == 0 { if there { PADS[0][1] * self.k + 0.052 } else { 0.150 * self.k } } else { PADS[1][1] * self.k.min(1.25) + 0.046 } + if row == 0 { 0.066 } else { 0.058 };
        let (dx, dz) = (x * side - x * POST[0], -POST[1]);
        let (far, turned) = (dx.hypot(dz).min(BONES * 2.0 - 0.004), (-dx).atan2(-dz));
        let a = (far / (2.0 * BONES)).clamp(-1.0, 1.0).acos();
        let first = turned - x * a;
        let high = (PADS[row][0] - if row == 0 { self.low } else { 0.0 }) * self.k;
        ([first, 2.0 * x * a, -(first + 2.0 * x * a)].map(f32::to_degrees), high.clamp(0.10, 1.26) - PADS[row][0])
    }
    /// They have come. The tines run out from under the shell and have the plate by its rim; the fan opens under them like a tail; up they go, and four ribs shut, one after another. Says when.
    fn begins(&mut self, s: &mut Score, gently: bool) -> f32 {
        let j = self.j;
        let come = self.p.comes(s, self.rig, j);
        let slow = 1.0 + 0.35 * j.cruel + if gently { 0.35 } else { 0.0 };
        // ---- on the way they are heard already: one trumpet goes to meet them, the others look round, the horn is drawn up out of the way
        let first = if s.dice.chance(0.6) { 1 } else { 3 };
        for i in 0..5 {
            let t = if i == first { 0.15 } else { s.dice.range(0.3, 1.1) };
            let to = Spot::on(self.p.plate, [0.0, (1.05 - self.low) * self.k, 0.0]);
            let q = Vec3::from(TRUMPETS[i].home) + if i == first { Vec3::new(0.30, -0.55, -0.15) } else { Vec3::new(0.10, -0.15, 0.0) };
            self.send(s, i, t, 0.7, q, to, Ease::Stalk);
        }
        let h = self.hangs();
        self.nods(s, 0.3, 1.2, h.max(-20.0), Ease::Soft);
        self.says(s, come * s.dice.range(0.35, 0.6), "here");
        // ---- the tines
        let (horse, lift) = (self.part("horse"), self.part("lift"));
        let t = come - 0.05;
        let go = 0.62 * slow;
        s.hum(t, go, "arm.on.mill.rollers", Spot::on(horse, [0.0, 0.1, 1.0]), 0.45, 1.0);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Stalk, Ease::Soft]);
        let q = s.go(horse, Dof::Z, t, go, -BACK, e);
        s.sound(q, "arm.mill.latch", Spot::on(horse, [0.0, 0.1, 0.0]), 0.6, 0.9);
        s.cue(q, What::Jolt(0.05));
        s.rides(self.rig, self.p.plate, q, 0.02, Spot::on(self.cage, [0.0, plate::HIGH, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let up = 0.70 * slow;
        let e = *s.dice.pick(&[Ease::Oil, Ease::Notch(5), Ease::Soft]);
        s.hum(q, up, "arm.on.mill.hoistmotor", Spot::on(lift, [0.0, 0.2, 1.0]), 0.5, 1.2);
        let high = s.go(lift, Dof::Y, q + 0.08, up, self.up, e);
        s.go(self.part("mouth"), Dof::Y, q, 0.8, self.up - LIFT, Ease::Soft);
        // ---- the fan
        for (i, n) in BLADE.into_iter().enumerate() {
            let rank = (i / 2) as f32;
            let to = [1.0f32, -1.0][i % 2] * (15.0 + 30.0 * rank);
            s.go(self.part(n), Dof::RY, q + 0.10 + 0.05 * (5.0 - rank), 0.42 + 0.075 * rank, to, Ease::Snap);
        }
        s.sound(q + 0.12, "arm.mill.petals", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.6, 1.1);
        // ---- the ribs, one after another
        let mut order = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut order);
        let mut t = q + up * 0.35;
        let mut end = high;
        for n in order {
            let x = [-1.0f32, 1.0][n % 2];
            if n >= 2 && self.low > 0.0 { continue; }
            let (to, y) = self.ribs(n);
            let shut = ajar(x);
            let long = 0.42 * slow;
            let e = *s.dice.pick(&[Ease::Snap, Ease::Stalk, Ease::Oil]);
            s.go(self.part(RIBS[n][0]), Dof::Y, t, long * 0.8, y, Ease::Soft);
            for (i, b) in RIBS[n].iter().enumerate() { s.go(self.part(b), Dof::RY, t + 0.05 * i as f32, long, to[i] - shut[i], if i == 0 { e } else { Ease::Soft }); }
            let q = t + long + 0.06;
            s.sound(q, "arm.mill.felt", Spot::on(self.part(RIBS[n][2]), [0.0; 3]), 0.6, 0.9 + 0.1 * n as f32);
            end = end.max(q + 0.05);
            t += long * s.dice.range(0.35, 0.65);
        }
        s.fight(0, end - 0.4, 0.4, j.fight * 0.35);
        s.cue(end - 0.2, What::Dread(0.15 + 0.15 * j.cruel));
        // (they hold on to their own skirts, or trousers: there is nothing else)
        self.hands_at(s, end - 0.5, 0.5, 0.0);
        self.nods(s, q, 1.0 * slow, h, Ease::Stalk);
        end
    }
    /// Their hands lie flat at their sides, over the pockets; `out`: so far from them.
    fn hands_at(&self, s: &mut Score, t: f32, long: f32, out: f32) {
        for (x, w, p) in [(-1.0f32, J::WristL, Part::ArmL), (1.0, J::WristR, Part::ArmR)] {
            if self.j.has & p.bit() == 0 { continue; }
            s.pin(0, w, t, long, Spot::on(self.p.plate, [x * (0.255 + out) * self.k, (0.800 - self.low).max(0.20) * self.k, -0.015]), 1.0, Ease::Soft);
        }
    }
    /// It shuts the fan, has whatever lies on it, sets them down and lets them go. Says when they are gone.
    fn ends(&mut self, s: &mut Score, t: f32) -> f32 {
        let slow = 1.0 + 0.2 * self.j.cruel;
        let t = self.sweeps(s, t);
        // ---- the ribs open, down they come, the tines go home
        let mut end = t;
        for n in 0..4 {
            let t = t + s.dice.range(0.0, 0.25);
            for b in RIBS[n] { end = end.max(s.go(self.part(b), Dof::RY, t, 0.40, 0.0, Ease::Soft)); }
            s.go(self.part(RIBS[n][0]), Dof::Y, t + 0.2, 0.4, 0.0, Ease::Soft);
        }
        s.sound(t, "arm.mill.unlatch", Spot::on(self.cage, [0.0, 1.0, 0.6]), 0.5, 1.0);
        for (x, w) in [(-1.0f32, J::WristL), (1.0, J::WristR)] { if s.pinned(0, w).is_some() { s.pin(0, w, t + 0.3, 0.6, Spot::on(self.p.plate, [x * 0.24 * self.k, (0.70 - self.low).max(0.15) * self.k, 0.0]), 0.0, Ease::Soft); } }
        let h = self.hangs();
        self.nods(s, t, 0.9, h.max(-14.0), Ease::Soft);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Soft, Ease::Out]);
        s.hum(t + 0.2, 0.6 * slow, "arm.on.mill.hoistmotor", Spot::on(self.part("lift"), [0.0, 0.2, 1.0]), 0.4, 0.95);
        let down = s.go(self.part("lift"), Dof::Y, t + 0.2, 0.6 * slow, 0.0, e);
        s.returns(self.rig, self.p.plate, down + 0.02, 0.02, Ease::Line, [0.0; 3]);
        s.go(self.part("horse"), Dof::Z, down.max(end - 0.25) + 0.06, 0.6, 0.0, Ease::Oil);
        s.go(self.part("mouth"), Dof::Y, down, 0.6, 0.0, Ease::Soft);
        s.fight(0, down, 0.5, self.j.fight * 0.5);
        let gone = down.max(end - 0.25) + 0.30;
        // (they are heard for as long as there is anything of them to be heard)
        for i in 0..5 {
            let at = Vec3::from(TRUMPETS[i].home);
            self.t[i].t = self.t[i].t.max(t + 0.1 * i as f32);
            if i == 0 || i == 2 { let h = Hand { ..self.t[i] }; s.point(&h, Way::To(Spot::limb(J::Chest, [0.0; 3])), 0.5); let q = at + Vec3::new(-0.10, -0.30, -0.05); s.to(&mut self.t[i], Spot::At(q), 0.9, Ease::Soft); self.t[i].t = self.t[i].t.max(gone + 2.0); }
            s.home(&mut self.t[i], 1.1);
        }
        self.tap.t = self.tap.t.max(t);
        s.home(&mut self.tap, 0.8);
        let end = self.p.goes(s, self.rig, self.j, gone);
        self.nods(s, end - 1.6, 1.4, -34.0, Ease::Soft);
        s.end(end);
        end
    }
    /// The blades come together behind them, from both sides, and push everything before them; there a mouth takes it in, one after another, and what is too large goes on the barrow. All that
    /// lies on the fan has been dancing until then. Says when the last of it is off the fan.
    fn sweeps(&mut self, s: &mut Score, t: f32) -> f32 {
        self.dances(s, t);
        let long = 1.05;
        for (i, n) in BLADE.into_iter().enumerate() {
            let open = 15.0 + 30.0 * (i / 2) as f32;
            s.go(self.part(n), Dof::RY, t + long * (1.0 - open / 165.0), long * open / 165.0, 0.0, Ease::Line);
        }
        s.sound(t, "arm.mill.brush", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.5, 1.0);
        s.hum(t, long, "arm.on.mill.brush", Spot::on(self.cage, [0.0, 0.1, 0.0]), 0.5, 1.0);
        let mut order: Vec<usize> = (0..self.fell.len()).collect();
        order.sort_by(|a, b| { let f = |i: usize| (turned(self.fell[i].deg)).abs(); f(*a).total_cmp(&f(*b)) });
        let (mut small, mut large) = (vec![], vec![]);
        for n in order {
            let f = self.fell[n];
            let from = turned(f.deg);
            let side = from.signum();
            // (as far round as a blade lies over the next, no further)
            let stop = side * s.dice.range(3.0, 9.0);
            let t0 = t + long * (1.0 - from.abs() / 165.0).clamp(0.0, 1.0);
            let steps = ((from.abs() - 6.0) / 24.0).ceil().max(1.0);
            let one = (t + long - t0) / steps;
            for q in 0..steps as i32 {
                let u = (q + 1) as f32 / steps;
                let r = f.r + (0.80 - f.r) * u;
                let yaw = Quat::from_rotation_y((from * (1.0 - u) + stop * u).to_radians());
                s.lay(f.b.i, t0 + one * q as f32, one, self.on_fan(from + (stop - from) * u, r, f.b.half + 0.002), yaw * f.b.lies, Ease::Line, [0.0; 3]);
            }
            if f.b.big { large.push(f.b) } else { small.push(f.b) }
        }
        let end = t + long + 0.05;
        let mouth = self.part("mouth");
        // ---- what goes through a throat
        let mut q = end;
        let every = (0.42 - 0.02 * small.len() as f32).max(0.27);
        if !small.is_empty() { s.go(mouth, Dof::Z, end - 0.3, 0.3, -0.05, Ease::Snap); }
        for b in &small {
            s.lay(b.i, q, 0.15, Spot::on(mouth, [0.0, -0.01, -0.02]), b.lies, Ease::In, [0.0, 0.05, 0.0]);
            s.lay(b.i, q + 0.15, 0.10, Spot::on(mouth, [0.0, 0.0, 0.10]), b.lies, Ease::Line, [0.0; 3]);
            s.size(b.i, q + 0.17, 0.07, 0.0, Ease::Line);
            s.go(mouth, Dof::Size, q + 0.05, 0.10, 0.16, Ease::Out);
            s.go(mouth, Dof::Size, q + 0.15, 0.10, -0.06, Ease::Out);
            s.go(mouth, Dof::Size, q + 0.25, 0.08, 0.0, Ease::Soft);
            s.sound(q + 0.20, "arm.mill.swallow", Spot::on(mouth, [0.0; 3]), 0.6, s.dice.clone().range(1.0, 1.4));
            let out = throat::swells(s, self.part("gulp.0"), GULPS, q + 0.25, 0.75, 0.42, false) - 0.08;
            s.lay(b.i, q + 0.25, out - q - 0.25, Spot::at([SPOUT[0], SPOUT[1], SPOUT[2] + 0.06]), b.lies, Ease::Line, [0.0; 3]);
            self.on_the_belt(s, b, out, Vec3::new(SPOUT[0] - s.dice.clone().range(-0.02, 0.10), 0.0, BELT[1] + s.dice.clone().range(-0.08, 0.05)));
            q += every;
        }
        if !small.is_empty() { s.go(mouth, Dof::Z, q, 0.3, 0.0, Ease::Soft); }
        // ---- and what does not
        let free = self.carts(s, end, &large);
        q.max(free)
    }
    /// Out of the spout with it, on to the belt; and there it is nobody's business in this room any more.
    fn on_the_belt(&self, s: &mut Score, b: &Bit, t: f32, at: Vec3) {
        s.size(b.i, t, 0.05, 1.0, Ease::Line);
        let turn = Quat::from_rotation_y(s.dice.range(-1.2, 1.2)) * b.lies;
        let q = s.lay(b.i, t + 0.02, 0.24, Spot::At(Vec3::new(at.x, BELT[0] + b.half, at.z)), turn, Ease::Line, [0.0, 0.07, 0.0]);
        let (n, loud, high) = lands(b.sort);
        s.sound(q, n, Spot::At(at.with_y(BELT[0])), loud * 0.6, high);
        s.deed(q, Deed::Out(b.i, 1));
        s.size(b.i, q + 0.03, 0.03, 0.0, Ease::Line);
    }
    /// The barrow: three at a time, under the snail, up to the belt, and over. Says when the last of it is off the fan.
    fn carts(&self, s: &mut Score, t: f32, all: &[Bit]) -> f32 {
        let b = self.part("barrow");
        let mut t = t;
        let mut free = t;
        for lot in all.chunks(3) {
            let mut high = 0.0;
            let mut q = t;
            for g in lot {
                // (long ones lie across it)
                let turn = Quat::from_rotation_y(if long_side(self.j, g) { FRAC_PI_2 } else { 0.0 }) * g.lies;
                q = s.lay(g.i, q, 0.34, Spot::on(b, [0.0, -0.018 + high + g.half, 0.02]), turn, Ease::In, [0.0, 0.10, 0.0]);
                s.sound(q, "arm.mill.set", Spot::on(b, [0.0; 3]), 0.6, 0.9);
                s.go(b, Dof::Y, q, 0.06, -0.018, Ease::Out);
                s.go(b, Dof::Y, q + 0.06, 0.12, 0.0, Ease::Soft);
                high += g.half * 2.0;
                q += 0.05;
            }
            free = q;
            s.hum(q, 0.7, "arm.on.mill.rollers", Spot::on(b, [0.0; 3]), 0.4, 1.1);
            let q = s.go(b, Dof::Z, q + 0.1, 0.62, 0.62, Ease::Oil);
            s.hum(q, 0.8, "arm.on.mill.hoistmotor", Spot::on(b, [0.0; 3]), 0.45, 1.3);
            let q = s.go(b, Dof::Y, q, 0.75, BELT[0] - BARROW[1] + 0.07, Ease::Soft);
            let q = s.go(b, Dof::RX, q, 0.28, 34.0, Ease::Hit);
            for (n, g) in lot.iter().enumerate() {
                let turn = Quat::from_rotation_y(if long_side(self.j, g) { FRAC_PI_2 } else { 0.0 }) * g.lies;
                let at = Vec3::new(BARROW[0] - 0.10 * n as f32, BELT[0] + g.half, BELT[1]);
                let e = s.lay(g.i, q - 0.06 + 0.16 * n as f32, 0.30, Spot::At(at), turn, Ease::In, [0.0, 0.05, 0.0]);
                let (n, loud, high) = lands(g.sort);
                s.sound(e, n, Spot::At(at), loud * 0.8, high);
                s.deed(e, Deed::Out(g.i, 1));
                s.size(g.i, e + 0.03, 0.03, 0.0, Ease::Line);
            }
            let q = q + 0.16 * lot.len() as f32 + 0.15;
            s.go(b, Dof::RX, q, 0.3, 0.0, Ease::Soft);
            let e = s.go(b, Dof::Y, q + 0.1, 0.5, 0.0, Ease::Soft);
            t = s.go(b, Dof::Z, e - 0.1, 0.5, 0.0, Ease::Oil);
        }
        free
    }

    // ---- what falls

    /// Something about them answers. It is heard, and then it is seen: it works its way out over the edge of wherever they had it, and they lay a hand on it, and it falls all the same. `from` it
    /// begins to be seen, at `t` it goes. Says when it lies on the fan: from then on it is not theirs.
    fn lets_go(&mut self, s: &mut Score, b: &Bit, from: f32, t: f32) -> f32 {
        let on = |p: Vec3| Spot::On(self.p.plate, p * self.k);
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
        let mut q = from;
        while q + 0.09 < t {
            let u = (q - from) / (t - from).max(0.1);
            let o = b.out * (0.012 + 0.055 * u * s.dice.f()) + Vec3::Y * s.dice.range(-0.004, 0.022);
            let turn = Quat::from_rotation_z(s.dice.range(-0.35, 0.35)) * b.lies;
            s.lay(b.i, q, 0.075, on(b.at + o / self.k), turn, Ease::Line, [0.0; 3]);
            q += 0.08;
        }
        // (they have felt it, and hold it fast)
        let (x, w) = if b.at.x < 0.0 { (-1.0f32, J::WristL) } else { (1.0, J::WristR) };
        let arm = self.j.has & Part::of(w).bit() != 0;
        if arm && self.j.awake && b.at.y > 0.5 && t - from > 0.45 {
            let p = b.at * self.k + b.out * 0.075 + Vec3::Y * 0.05;
            s.pin(0, w, from + 0.12, 0.20, Spot::On(self.p.plate, p.min(Vec3::new(9.0, 1.30 * self.k, 9.0))), 1.0, Ease::Snap);
            s.fist(0, (x > 0.0) as usize, from + 0.25, 0.12, Some(0.7));
            s.fist(0, (x > 0.0) as usize, t + 0.05, 0.15, None);
            s.pin(0, w, t + 0.02, 0.35, Spot::on(self.p.plate, [x * 0.33 * self.k, (0.80 - self.low).max(0.2) * self.k, -0.06]), 1.0, Ease::Out);
        }
        // ---- out, and down
        let side = b.out.x.atan2(b.out.z).to_degrees();
        let deg = { let d = side + s.dice.range(-26.0, 26.0); let d = d.abs().clamp(66.0, 176.0); if side < 0.0 { -d } else { d } };
        let r = s.dice.range(0.68, 0.88 - (b.wide * 0.6).min(0.10));
        let over = b.at * self.k + b.out * (0.14 + b.wide * 0.7);
        let q = s.lay(b.i, t, 0.10, Spot::On(self.p.plate, over), Quat::from_rotation_x(s.dice.range(-0.8, 0.8)) * b.lies, Ease::Line, [0.0, 0.03, 0.0]);
        let fall = (2.0 * (over.y + plate::HIGH - FLOOR - b.half).max(0.05) / 9.81).sqrt() * if b.sort == sort::PAPER { 2.4 } else { 1.0 };
        let turn = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies;
        let arc = if b.sort == sort::PAPER { [s.dice.range(-0.14, 0.14), 0.06, s.dice.range(-0.10, 0.10)] } else { [0.0, 0.0, 0.0] };
        let e = s.lay(b.i, q, fall, self.on_fan(deg, r, b.half), turn, if b.sort == sort::PAPER { Ease::Soft } else { Ease::Drop }, arc);
        let (n, loud, high) = lands(b.sort);
        s.sound(e, n, self.on_fan(deg, r, 0.0), loud, high);
        s.deed(e, Deed::Take(b.i));
        s.cue(e, What::Dread(0.10 + 0.06 * (b.sort == sort::PAPER) as u8 as f32));
        if b.big { s.cue(e, What::Jolt(0.10)); }
        if self.j.awake { s.sees(0, q, Some(Spot::thing(b.i))); }
        self.writes(s, e, 0.6 + 0.6 * (1.0 - b.note));
        self.fell.push(Fell { b: *b, t: e, deg, r });
        e
    }
    /// Everything that has fallen dances, as long as it is shaken: to and fro before them, over and over, each as high as it is light. The great ones only shift.
    fn dances(&mut self, s: &mut Score, until: f32) {
        for n in 0..self.fell.len() {
            let mut f = self.fell[n];
            let mut d = s.dice.fork("dance").fork(TOOTH[n % TEETH]);
            let mut way = d.sign();
            let mut t = f.t;
            // (it jumps once where it fell, whether there is any shaking or not)
            let mut first = 0.30f32;
            while t < until - 0.16 {
                let v = self.hit(s, t).max(first);
                first *= 0.45;
                if v < 0.09 { t += 0.12; continue; }
                let light = if f.b.big { 0.10 } else { (0.30 + 0.70 * f.b.note).min(1.0) };
                let h = (d.range(0.012, 0.105) * light * (v / 0.36).min(1.5)).max(0.004);
                let long = (2.0 * (2.0 * h / 9.81).sqrt()).max(0.055);
                if t + long > until { break; }
                let far = if f.deg < 0.0 { f.deg + 360.0 } else { f.deg };
                if far < 72.0 && way < 0.0 || far > 288.0 && way > 0.0 || d.chance(0.05) { way = -way; }
                let to = far + way * d.range(10.0, 95.0) * long * (v / 0.36).min(1.4);
                f.deg = turned(to);
                f.r = (f.r + d.range(-0.03, 0.03)).clamp(0.66 + (f.b.wide * 0.3).min(0.08), 0.90 - (f.b.wide * 0.5).min(0.12));
                let over = !f.b.big && f.b.sort != sort::PAPER && d.chance(0.30);
                let turn = Quat::from_rotation_y(d.range(-3.0, 3.0)) * if over { Quat::from_rotation_x(PI) } else { Quat::IDENTITY } * f.b.lies;
                s.lay(f.b.i, t, long, self.on_fan(f.deg, f.r, f.b.half + 0.002), turn, Ease::Line, [0.0, h, 0.0]);
                if d.chance(0.30) { let (n, loud, high) = lands(f.b.sort); s.sound(t + long, n, self.on_fan(f.deg, f.r, 0.0), loud * 0.22, high * d.range(0.95, 1.12)); }
                t += long;
            }
            self.fell[n] = f;
        }
    }
    /// Their teeth, as long as they are shaken; and they screw up their eyes.
    fn chatters(&self, s: &mut Score, from: f32, until: f32) {
        if !self.j.awake { return; }
        let mut t = from;
        while t < until - 0.1 {
            let v = (self.hit(s, t) / 0.36).min(1.3);
            if v < 0.25 { s.lips(0, t, 0.05, Some(0.0)); t += 0.3; continue; }
            s.lips(0, t, 0.045, Some(0.50 * v));
            s.lips(0, t + 0.055, 0.045, Some(0.05));
            t += 0.11 + 0.05 * s.dice.f();
        }
        s.lips(0, until, 0.2, None);
        let mut t = from + 0.2;
        while t < until - 0.6 {
            let o = s.dice.range(0.35, 0.7);
            for e in 0..2 { s.lid(0, e, t, 0.12, Some(o)); }
            t += s.dice.range(0.5, 1.3);
            for e in 0..2 { s.lid(0, e, t, 0.10, Some(1.05)); }
            t += s.dice.range(0.3, 0.7);
        }
        for e in 0..2 { s.lid(0, e, until, 0.3, None); }
    }
    /// It is quite still, and so is everything else; and they are gone over once more, very slowly. Says when it has heard enough.
    fn hears(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        let slow = long / 1.6;
        s.go(self.part("skin"), Dof::Size, t, 0.5, 0.12, Ease::Soft);
        s.lamp(0, t, 0.4, 1.7);
        // the places where one has things, one after another; no two of them at the same
        let v = [Vec3::new(-0.215, 0.87, 0.0), Vec3::new(0.215, 0.87, 0.0), Vec3::new(-0.232, 0.725, -0.02), Vec3::new(0.115, 0.17, 0.03), Vec3::new(0.05, 1.24, 0.12), Vec3::new(0.232, 0.725, -0.02), Vec3::new(-0.115, 0.17, 0.03)];
        for i in 0..5 {
            let left = i == 0 || i == 2;
            let own: Vec<Vec3> = if i == 4 { vec![v[4]] } else { v.iter().copied().filter(|p| (p.x < 0.0) == left && (p.y > 0.8) == (i < 2)).collect() };
            let Some(c) = own.get(s.dice.below(own.len())).copied() else { continue };
            let c = self.high(c.into());
            let o = if i == 4 { Vec3::new(0.05, 0.12, 0.24) } else { Vec3::new(if left { -0.24 } else { 0.24 }, 0.02, -0.03) };
            let late = s.dice.range(0.0, 0.3) * slow;
            self.send(s, i, t + late, 0.55 * slow, c + o, Spot::At(c), Ease::Stalk);
            let h = self.t[i];
            let r = s.dice.range(-20.0, 20.0);
            s.roll(&h, r, 0.4, Ease::Soft);
        }
        s.sound(t + 0.2, "arm.mill.hush", Spot::on(self.part("horn"), [0.0, 0.0, -0.9]), 0.4, 1.0);
        s.go(self.part("skin"), Dof::Size, t + long - 0.2, 0.4, 0.0, Ease::Soft);
        s.lamp(0, t + long, 0.4, 1.0);
        s.end(t + long);
        t + long
    }
    /// It goes to a note, and past it, and back, and has it: each time by less.
    fn seeks(&mut self, s: &mut Score, t: f32, note: f32, much: f32, goes: usize) -> f32 {
        let mut from = ((self.pace.last().map_or(6.0, |p| p.1) - 4.2) / 8.0).clamp(0.0, 1.0);
        let mut t = t;
        let mut past = 0.22 * if from <= note { 1.0 } else { -1.0 };
        for _ in 0..goes {
            let to = (note + past * s.dice.range(0.6, 1.2)).clamp(0.0, 1.0);
            let long = 0.22 + 0.9 * (to - from).abs();
            self.passes(s, t, long, from, to);
            t = self.shakes(s, t, long, hertz(to), much);
            from = to;
            past *= -0.45;
        }
        let long = 0.16 + 0.6 * (note - from).abs();
        self.passes(s, t, long, from, note);
        self.shakes(s, t, long, hertz(note), much)
    }
}
/// Which body part carries it all while they are in it.
fn plate_of(rig: &Rig) -> Id { rig.bone("plate") }
/// Degrees, -180 .. 180.
fn turned(deg: f32) -> f32 { (deg + 180.0).rem_euclid(360.0) - 180.0 }
/// Does it reach further forward and back than from left to right, as it lies?
fn long_side(j: &Job, b: &Bit) -> bool {
    let q = b.lies * Vec3::from(j.things[b.i as usize].size);
    q.z.abs() > q.x.abs()
}
/// What is heard as such a thing falls on iron: what, how loud, how high.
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
