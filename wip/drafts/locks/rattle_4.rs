
// ------------------------------------------------------------------------------------------------ what can be asked of it

impl Ear<'_> {
    /// Until it is quiet. It goes up through the notes; where something answers it stays; and when nothing answers any more it stops, and holds its breath, and theirs; and then the last thing
    /// falls, by itself.
    fn quiet(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        self.says(s, t - 0.6, "held");
        let long = s.dice.range(1.3, 1.9) + 0.6 * self.j.cruel;
        let t = self.hears(s, t, long);
        if self.bits.is_empty() { return self.nothing(s, t); }
        // ---- in which order: from below, from above, or as the note takes it
        let mut order = self.bits.clone();
        order.sort_by(|a, b| a.note.total_cmp(&b.note));
        match s.dice.below(3) { 0 => {} 1 => order.reverse(), _ => s.dice.shuffle(&mut order) }
        // (the last one is a small one, and it is not heard until everything is quiet)
        let last = (order.len() > 1).then(|| order.iter().enumerate().filter(|(_, b)| !b.big).max_by(|a, b| a.1.note.total_cmp(&b.1.note)).map(|(i, _)| i)).flatten().map(|i| order.remove(i));
        self.all_wait(s, t, 0.5, Spot::on(self.p.plate, [0.0, 0.9 * self.k, 0.0]));
        let start = t;
        let mut t = self.shakes(s, t, 0.5, 3.4, 0.7);
        self.says(s, t + 0.5, "shaken");
        for (n, b) in order.iter().enumerate() {
            let goes = if n == 0 { 2 } else { s.dice.int(0, 1) as usize };
            t = self.seeks(s, t, b.note, 1.0, goes);
            // ---- that is it. It stays there, and so does everybody
            let stay = (s.dice.range(0.65, 1.05) - 0.035 * order.len() as f32).max(0.45);
            self.all_to(s, t - 0.05, b);
            self.answers(s, t, stay + 0.2, b.note);
            self.shakes(s, t, 0.25, hertz(b.note), 1.35);
            self.stays(s, t + 0.25, stay - 0.1);
            let e = self.lets_go(s, b, t + 0.02, t + stay);
            if n % 3 == 1 { self.says(s, e + 0.1, "falls"); }
            t = t + stay + 0.15;
            if n + 1 < order.len() { self.all_wait(s, t, 0.35, Spot::on(self.p.plate, [0.0, 0.7 * self.k, 0.0])); }
        }
        // ---- once up to the top of everything, and there is nothing any more
        let q = self.shakes(s, t, 0.55, 12.6, 0.9);
        self.passes(s, t, 0.55, 0.3, 1.0);
        let q = self.stays(s, q, 0.25);
        let q = self.stops(s, q, 0.45);
        self.chatters(s, start + 0.4, q);
        s.fight(0, q, 0.4, self.j.fight * 0.2);
        // ---- quiet
        let long = s.dice.range(1.5, 2.3) + 0.8 * self.j.cruel;
        let q = self.hears(s, q + 0.1, long);
        let mut q = q;
        if let Some(b) = last {
            q = self.lets_go(s, &b, q - 0.05, q + 0.12);
            self.all_down(s, q + 0.06, &b);
            self.says(s, q + 0.7, "last");
            q += 1.0 + 0.6 * self.j.cruel;
        }
        self.nods(s, q - 0.4, 0.5, self.hangs() + 5.0, Ease::Soft);
        let end = self.ends(s, q);
        self.says(s, end - 2.4, "gone");
    }
    /// All of them have jerked round to something that lies on the fan.
    fn all_down(&mut self, s: &mut Score, t: f32, b: &Bit) {
        for i in 0..5 {
            let q = self.post(i);
            let late = s.dice.range(0.0, 0.10);
            self.send(s, i, t + late, 0.14, q + Vec3::new(-q.x * 0.10, -0.10, 0.0), Spot::thing(b.i), Ease::Snap);
        }
        s.sound(t, "arm.mill.eye", Spot::on(self.cage, [0.0, 0.3, 0.0]), 0.3, 1.2);
    }
    /// It has heard nothing. That happens; and it does not believe it.
    fn nothing(&mut self, s: &mut Score, t: f32) {
        let start = t;
        let mut t = self.shakes(s, t, 0.6, 4.0, 0.8);
        self.says(s, t + 0.2, "nothing");
        for (n, (from, to, long)) in [(0.0f32, 1.0f32, 1.5f32), (1.0, 0.25, 0.9)].into_iter().enumerate() {
            self.passes(s, t, long, from, to);
            t = self.shakes(s, t, long, hertz(to), 0.8 + 0.35 * n as f32);
        }
        let t = self.stops(s, t, 0.5);
        self.chatters(s, start + 0.4, t);
        // ---- the trumpets look at one another; and then the small hammer is asked for
        let look = [(0usize, 1usize), (1, 0), (2, 3), (3, 2)];
        for (a, b) in look { let q = self.post(a); let to = self.post(b); self.send(s, a, t + 0.15 + 0.1 * a as f32, 0.35, q + Vec3::Y * 0.10, Spot::At(to), Ease::Snap); }
        let q = self.knocks(s, t + 0.8, &[Vec3::new(0.12, 1.12, 0.11), Vec3::new(0.10, 0.98, 0.11), Vec3::new(0.05, 1.08, 0.11)]);
        self.writes(s, q, 0.15);
        let long = 1.0 + self.j.cruel;
        let q = self.hears(s, q, long);
        // (it draws a long breath, all of it, and gives them up)
        let h = self.hangs();
        self.nods(s, q, 0.5, h + 12.0, Ease::Soft);
        s.sound(q, "arm.mill.breath", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.7, 0.8);
        for i in 0..5 { let p = self.post(i); self.send(s, i, q + 0.1 * i as f32, 0.7, p + Vec3::new(p.x * 0.10, -0.18, 0.0), Spot::At(p + Vec3::new(p.x * 0.2, -2.0, -0.3)), Ease::Soft); }
        let end = self.ends(s, q + 0.7);
        self.says(s, end - 2.4, "gone");
    }
    /// The small hammer knocks at them: on the shoulder blade, on the back of the arm; never harder than one knocks at a door. The trumpets come and hear what it says. Places as on whoever is
    /// 1.65 m tall.
    fn knocks(&mut self, s: &mut Score, t: f32, at: &[Vec3]) -> f32 {
        self.tap.t = self.tap.t.max(t);
        let mut h = self.tap;
        for (n, p) in at.iter().enumerate() {
            let c = self.high((*p).into());
            // (it comes from behind, and strikes with its front: so it points down beside the place and swings to it)
            let way = Way::dir([-0.25, -0.86, -0.20]);
            s.point(&h, way, 0.3);
            s.to(&mut h, Spot::At(c + Vec3::new(0.03, 0.02, 0.17)), if n == 0 { 0.75 } else { 0.30 }, Ease::Soft);
            for q in 0..s.dice.int(1, 2) {
                s.to(&mut h, Spot::At(c + Vec3::new(0.01, 0.0, 0.055)), 0.09, Ease::Hit);
                s.sound(h.t, "arm.mill.knock", Spot::At(c), 0.35, 0.9 + 0.15 * n as f32 + 0.05 * q as f32);
                s.to(&mut h, Spot::At(c + Vec3::new(0.03, 0.03, 0.14)), 0.16, Ease::Out);
            }
            let i = if n % 2 == 0 { 4 } else { 1 };
            self.send(s, i, h.t - 0.3, 0.25, c + Vec3::new(if i == 4 { 0.10 } else { 0.30 }, 0.14, 0.26), Spot::At(c), Ease::Snap);
            s.wait(&mut h, 0.25 + 0.3 * self.j.cruel);
        }
        let end = h.t;
        s.home(&mut h, 0.7);
        self.tap = h;
        end
    }

    /// Softly. So low that it is no sound: the floor of the hall goes up and down with it, and they are rocked, and the horn hums something. One thing after another lets go, in its own time.
    fn softly(&mut self, s: &mut Score) {
        let t = self.begins(s, true);
        self.says(s, t - 0.8, "held");
        let start = t;
        self.all_wait(s, t - 0.3, 0.9, Spot::on(self.p.plate, [0.0, 1.0 * self.k, 0.0]));
        self.shakes(s, t, 1.6, 2.6, 0.85);
        let mut order = self.bits.clone();
        s.dice.shuffle(&mut order);
        order.sort_by_key(|b| !b.big as u8);
        let each = (2.5 - 0.15 * order.len() as f32).max(1.25) * (0.9 + 0.35 * self.j.cruel);
        let n = order.len().max(2) as f32;
        let all = 1.8 + each * n + 0.8;
        // ---- they are rocked: the plate to and fro, the horn over it the other way, and the trumpets keep time with it like people who listen to somebody sing
        let (mut q, mut side) = (t + 0.5, s.dice.sign());
        while q < t + all - 1.0 {
            let one = s.dice.range(1.05, 1.2);
            s.go(self.p.plate, Dof::RY, q, one, side * 7.0, Ease::Soft);
            s.go(self.part("horn"), Dof::RZ, q + 0.15, one, -side * 5.0, Ease::Soft);
            for i in 0..5 { let p = self.post(i); self.send(s, i, q, one, p + Vec3::new(-side * 0.07, 0.03 * (i % 2) as f32, 0.0), Spot::on(self.p.plate, [0.0, 0.95 * self.k, 0.0]), Ease::Soft); }
            side = -side;
            q += one;
        }
        s.go(self.p.plate, Dof::RY, q, 0.9, 0.0, Ease::Soft);
        s.go(self.part("horn"), Dof::RZ, q, 0.9, 0.0, Ease::Soft);
        s.sound(t + 0.8, "arm.mill.lullaby", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.6, 0.72);
        s.hum(t + 0.8, all - 1.2, "arm.on.mill.hums", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.35, 0.6);
        self.says(s, t + 1.4, if order.is_empty() { "nothing" } else { "soft" });
        let mut t = self.stays(s, t + 1.6, 0.3);
        for (n, b) in order.iter().enumerate() {
            // (one hears it first, long before)
            let hz = 2.5 + 0.5 * s.dice.f();
            self.shakes(s, t, each * 0.45, hz, 0.95 + 0.25 * s.dice.f());
            self.stays(s, t + each * 0.45, each * 0.55);
            let i = (b.note * 5.0) as usize;
            self.answers(s, t + each * 0.25, each * 0.55, i as f32 / (TEETH - 1) as f32);
            let e = self.lets_go(s, b, t + each * 0.30, t + each * 0.82);
            if n % 3 == 0 { self.says(s, e + 0.25, "falls"); }
            t += each;
        }
        if order.is_empty() { t = self.stays(s, t, each * 2.0); self.writes(s, t - 1.0, 0.12); }
        // ---- and it dies away, as a cradle does that nobody pushes any more
        let q = self.shakes(s, t, 1.4, 2.2, 0.0);
        s.spin(self.part("wheel"), Vec3::Z, q, 0.6, 0.0);
        self.chatters(s, start + 1.0, q);
        s.sound(q - 0.4, "arm.mill.hush", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), 0.5, 0.9);
        self.says(s, q + 0.1, "quiet");
        let end = self.ends(s, q + 0.5 + 0.5 * self.j.cruel);
        self.says(s, end - 2.2, "gone");
    }

    /// In one blow. The weight goes up, tooth by tooth; the trumpets look away and shut themselves against their own necks; and then nothing, a little too long; and then.
    fn blow(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        self.says(s, t - 0.7, "held");
        let (bob, crank, lever) = (self.part("bob"), self.part("crank"), self.part("lever"));
        let on = Spot::on(bob, [0.0; 3]);
        // ---- first it is let down on what it is going to fall on, as one lays an axe on a log
        s.go(bob, Dof::Y, 0.8, 1.2, 0.50 - BOB, Ease::Soft);
        let pulls = s.dice.int(3, 5);
        let mut t = t - 0.5;
        let top = 1.55;
        for i in 0..pulls {
            let to = 0.50 - BOB + (top + BOB - 0.50) * (i + 1) as f32 / pulls as f32;
            let one = s.dice.range(0.26, 0.40);
            s.go(crank, Dof::RX, t, one, 360.0 * (i + 1) as f32 * 0.8, Ease::Notch(4));
            s.go(bob, Dof::Y, t, one, to, Ease::Notch(4));
            for q in 0..4 { s.sound(t + one * (q as f32 + 0.4) / 4.0, "arm.mill.pawl", Spot::on(crank, [0.0; 3]), 0.5, 1.0 + 0.03 * (i * 4 + q) as f32); }
            t += one + s.dice.range(0.06, 0.20);
        }
        // ---- the trumpets do not want to hear it
        for i in 0..5 {
            let q = Vec3::from(TRUMPETS[i].home) + Vec3::new(TRUMPETS[i].home[0] * 0.10, 0.10, 0.16);
            let away = Vec3::from(TRUMPETS[i].home) + Vec3::new(TRUMPETS[i].home[0] * 3.0, 0.6, 0.9);
            self.send(s, i, t - 0.9 + 0.12 * i as f32, 0.55, q, Spot::At(away), Ease::Snap);
        }
        let h = self.hangs();
        self.nods(s, t - 0.5, 0.5, h + 26.0, Ease::Snap);
        self.says(s, t - 0.3, "wound");
        s.sees(0, t - 0.8, Some(on));
        let wait = s.dice.range(0.9, 1.5) + 1.2 * self.j.cruel;
        s.cue(t + wait * 0.5, What::Dread(0.35));
        // (it turns a little on its chain, and shows its face)
        s.go(bob, Dof::RY, t, wait * 0.9, s.dice.clone().range(-70.0, 70.0), Ease::Soft);
        s.fight(0, t + 0.2, 0.3, self.j.fight * 0.7);
        let t = t + wait;
        // ---- and then
        s.sound(t - 0.05, "arm.mill.let", on, 0.7, 1.0);
        let high = top + BOB - 0.50;
        let fall = (2.0 * high / 9.81).sqrt();
        s.spin(crank, Vec3::X, t, 0.08, -4.0);
        s.spin(crank, Vec3::X, t + fall, 0.5, 0.0);
        let hit = s.go(bob, Dof::Y, t, fall, 0.50 - BOB, Ease::Drop);
        s.go(bob, Dof::Y, hit, 0.12, 0.62 - BOB, Ease::Out);
        s.go(bob, Dof::Y, hit + 0.12, 0.12, 0.50 - BOB, Ease::In);
        s.go(lever, Dof::RZ, hit, 0.035, -9.5, Ease::Out);
        s.go(lever, Dof::RZ, hit + 0.035, 0.28, 2.0, Ease::Soft);
        s.go(lever, Dof::RZ, hit + 0.32, 0.2, 0.0, Ease::Soft);
        s.sound(hit, "arm.mill.blow", on, 1.0, 0.8);
        s.sound(hit + 0.01, "arm.mill.anvil", on, 0.8, 0.7);
        s.sound(hit + 0.03, "arm.mill.crunch", Spot::on(self.cage, [0.0, 0.1, 0.4]), 0.5, 0.9);
        s.cue(hit, What::Jolt(0.8));
        s.cue(hit, What::Dread(0.6));
        s.cue(hit, What::Hurt(0.08));
        s.fx(hit, 0.5, Fx::Dust, Spot::At(Vec3::new(TOWER[0], 0.25, TOWER[2])), [0.0, 1.0, -0.4], 1.6);
        s.fx(hit + 0.04, 0.6, Fx::Dust, Spot::on(self.cage, [0.0, 0.12, -0.5]), [0.0, 0.6, -0.8], 1.2);
        // up with all of them, by a hand's breadth; down; and once more, by less
        let lift = self.part("lift");
        s.go(lift, Dof::Y, hit + 0.01, 0.075, self.up + 0.085, Ease::Out);
        s.go(lift, Dof::Y, hit + 0.085, 0.12, self.up - 0.012, Ease::Drop);
        s.go(lift, Dof::Y, hit + 0.205, 0.07, self.up + 0.022, Ease::Out);
        s.go(lift, Dof::Y, hit + 0.275, 0.10, self.up, Ease::Drop);
        for i in 0..self.rig.lamps.len() { s.lamp(i, hit, 0.03, 0.05); s.lamp(i, hit + 0.10, 0.04, 1.3); s.lamp(i, hit + 0.18, 0.04, 0.3); s.lamp(i, hit + 0.30, 0.5, 1.0); }
        for (n, q) in TOOTH.into_iter().enumerate() { let high = s.dice.range(0.9, 2.2); s.go(self.part(q), Dof::Long, hit + 0.01 + 0.004 * n as f32, 0.05, high, Ease::Out); s.go(self.part(q), Dof::Long, hit + 0.10 + 0.01 * n as f32, 0.6, 0.0, Ease::Soft); }
        self.writes(s, hit, 2.2);
        s.go(self.part("horn"), Dof::RZ, hit + 0.02, 0.08, 6.0, Ease::Out);
        s.go(self.part("horn"), Dof::RZ, hit + 0.10, 0.9, 0.0, Ease::Soft);
        // the wheel is moved by it as well, and rocks
        let w = self.part("wheel");
        for (i, v) in [22.0f32, -15.0, 10.0, -6.0, 3.0, 0.0].into_iter().enumerate() { s.go(w, Dof::RZ, hit + 0.02 + 0.55 * i as f32, 0.55, v, Ease::Soft); }
        for e in 0..2 { s.lid(0, e, hit - 0.10, 0.08, Some(0.0)); s.lid(0, e, hit + 0.45, 0.25, None); }
        s.sees(0, hit + 0.3, None);
        // ---- everything at once
        let bits = self.bits.clone();
        let last = (bits.len() > 1).then(|| bits.iter().enumerate().filter(|(_, b)| !b.big).max_by(|a, b| a.1.note.total_cmp(&b.1.note)).map(|(i, _)| i)).flatten();
        let mut q = hit + 0.5;
        for (n, b) in bits.iter().enumerate() { if Some(n) != last { q = q.max(self.is_flung(s, b, hit + 0.055 + s.dice.clone().range(0.0, 0.03) * n as f32)); } }
        let (lips, jump) = (hit + 0.5, q);
        if self.j.awake { for i in 0..9 { s.lips(0, lips + 0.09 * i as f32, 0.04, Some(if i % 2 == 0 { 0.45 } else { 0.05 })); } s.lips(0, lips + 0.9, 0.2, None); }
        self.says(s, hit + 1.0, "blow");
        // ---- the trumpets come back, one after another. Is it over?
        let long = s.dice.range(1.2, 1.8);
        self.nods(s, jump, 0.9, h, Ease::Stalk);
        let mut q = self.hears(s, jump + 0.3, long);
        if let Some(b) = last.map(|i| bits[i]) {
            q = self.lets_go(s, &b, q - 0.1, q + 0.1);
            self.all_down(s, q + 0.06, &b);
            self.says(s, q + 0.6, "last");
            q += 0.9;
        } else if bits.is_empty() { self.says(s, q - 0.4, "nothing"); }
        s.go(bob, Dof::Y, q, 1.6, 0.0, Ease::Soft);
        s.spin(crank, Vec3::X, q, 0.3, 0.8);
        s.spin(crank, Vec3::X, q + 1.4, 0.3, 0.0);
        let end = self.ends(s, q);
        self.says(s, end - 2.2, "gone");
    }
    /// One of the things that the blow has out of them: up it goes, over their shoulders, and comes down.
    fn is_flung(&mut self, s: &mut Score, b: &Bit, t: f32) -> f32 {
        s.size(b.i, t, 0.03, 1.0, Ease::Line);
        let side = b.out.x.atan2(b.out.z).to_degrees();
        let deg = { let d = (side.abs() + s.dice.range(-20.0, 50.0)).clamp(68.0, 178.0); if side < 0.0 { -d } else { d } };
        let r = s.dice.range(0.70, 0.88 - (b.wide * 0.6).min(0.10));
        let high = if b.big { 0.06 } else { s.dice.range(0.30, 0.95) };
        let from = b.at.y * self.k + plate::HIGH;
        let long = (2.0 * high / 9.81).sqrt() + (2.0 * (high + from) / 9.81).sqrt();
        // (first past the skirt, and then over it and down)
        let over = b.at * self.k + b.out * (0.13 + b.wide * 0.7);
        let q = s.lay(b.i, t, 0.05, Spot::On(self.p.plate, over), b.lies, Ease::Line, [0.0; 3]);
        let turn = Quat::from_euler(glam::EulerRot::XYZ, s.dice.range(-2.5, 2.5), s.dice.range(-3.0, 3.0), 0.0) * b.lies;
        let half = long * 0.5;
        let mid = Vec3::new(over.x + (deg.to_radians().sin() * r - over.x) * 0.5, (over.y + high).max(FLOOR + 0.3), over.z + (deg.to_radians().cos() * r - over.z) * 0.5);
        let q = s.lay(b.i, q, half, Spot::On(self.cage, mid + Vec3::Y * plate::HIGH), turn, Ease::Out, [0.0; 3]);
        let e = s.lay(b.i, q, half * if b.sort == sort::PAPER { 2.2 } else { 1.0 }, self.on_fan(deg, r, b.half), Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies, if b.sort == sort::PAPER { Ease::Soft } else { Ease::Drop }, if b.sort == sort::PAPER { [0.10, 0.10, -0.08] } else { [0.0; 3] });
        let (n, loud, pitch) = lands(b.sort);
        s.sound(e, n, self.on_fan(deg, r, 0.0), loud, pitch);
        s.deed(e, Deed::Take(b.i));
        self.fell.push(Fell { b: *b, t: e, deg, r });
        e
    }

    /// One note. It has heard one thing, before they were in it; it looks for its note, above it, below it, above it by less, until everything else is still and that alone sings; and when it
    /// comes out it does not fall: a trumpet has been waiting under it.
    fn note(&mut self, s: &mut Score) {
        let t = self.begins(s, false);
        let b = self.bits.iter().find(|b| b.i == self.j.place).or_else(|| self.bits.iter().max_by(|a, b| self.j.things[a.i as usize].mass.total_cmp(&self.j.things[b.i as usize].mass))).copied();
        let Some(b) = b else { let t = self.hears(s, t, 1.2); return self.nothing(s, t) };
        self.says(s, t - 0.5, "one note");
        self.all_to(s, t - 0.4, &b);
        s.lamp(0, t, 0.3, 1.6);
        let start = t;
        let t = self.shakes(s, t, 0.5, hertz(1.0 - b.note), 0.6);
        let goes = s.dice.int(3, 5) as usize;
        let t = self.seeks(s, t, b.note, 0.75, goes);
        // ---- there. It gets no louder, and yet it does
        let grow = s.dice.range(1.6, 2.4) + 1.0 * self.j.cruel;
        self.answers(s, t, grow + 0.6, b.note);
        self.shakes(s, t, grow, hertz(b.note), 1.5);
        s.hum_to(t, grow + 0.3, "arm.on.mill.song", Spot::on(self.part("horn"), [0.0, 0.0, -0.8]), [0.15, 0.7], [0.6 + 0.8 * b.note; 2]);
        self.says(s, t + grow * 0.4, "sings");
        self.writes(s, t + grow * 0.5, 1.0);
        s.go(self.part("skin"), Dof::Size, t, grow, 0.35, Ease::In);
        s.go(self.part("skin"), Dof::Size, t + grow, 0.3, 0.0, Ease::Soft);
        let out = t + grow;
        let end = if b.big { let e = self.lets_go(s, &b, t + 0.2, out); self.all_down(s, e + 0.05, &b); e } else { self.is_caught(s, &b, t + 0.2, out) };
        s.lamp(0, end, 0.4, 1.0);
        let q = self.stops(s, end.max(out + 0.1), 0.6);
        self.chatters(s, start + 0.3, q);
        self.says(s, q + 0.2, "falls");
        let end = self.ends(s, q + 0.5);
        self.says(s, end - 2.2, "gone");
    }
    /// It comes out, and hangs in the air before them, turning, as long as the note is held; and goes into the trumpet that has been waiting, and down its neck. Says when it has been swallowed.
    fn is_caught(&mut self, s: &mut Score, b: &Bit, from: f32, t: f32) -> f32 {
        let i = if b.at.x < 0.0 { 2 } else { 3 };
        let on = |p: Vec3| Spot::On(self.p.plate, p);
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
        let mut q = from;
        while q + 0.09 < t {
            let u = (q - from) / (t - from).max(0.1);
            let o = b.out * (0.01 + 0.08 * u * (0.5 + 0.5 * s.dice.f())) + Vec3::Y * s.dice.range(-0.004, 0.02 + 0.03 * u);
            s.lay(b.i, q, 0.07, on(b.at * self.k + o), Quat::from_rotation_z(s.dice.range(-0.5, 0.5)) * b.lies, Ease::Line, [0.0; 3]);
            q += 0.075;
        }
        // ---- in the air
        let x = b.at.x.signum();
        let over = b.at * self.k + b.out * 0.20 + Vec3::new(0.05 * x, 0.12, -0.10);
        let c = self.at(Vec3::ZERO) + over;
        let long = 0.9 + 0.7 * self.j.cruel;
        let mut q = s.lay(b.i, t, 0.16, on(over), Quat::from_rotation_y(1.0) * b.lies, Ease::Out, [0.0, 0.05, 0.0]);
        let turns = (long / 0.11) as i32;
        for n in 0..turns { let o = Vec3::new(s.dice.range(-0.012, 0.012), if n % 2 == 0 { 0.022 } else { -0.012 }, s.dice.range(-0.012, 0.012)); q = s.lay(b.i, q, 0.11, on(over + o), Quat::from_rotation_y(1.0 + 0.8 * (n + 1) as f32) * b.lies, Ease::Line, [0.0; 3]); }
        if self.j.awake { s.sees(0, t, Some(Spot::thing(b.i))); }
        // ---- the one that has it comes under it, mouth up, very slowly, and up over it
        let bell = TRUMPETS[i].bell;
        self.t[i].t = self.t[i].t.min(t - 0.2).max(from);
        self.send(s, i, t - 0.1, 0.45, c + Vec3::new(0.10 * x, -0.34, -0.06), Spot::At(c + Vec3::Y * 0.1), Ease::Soft);
        let e = self.send(s, i, q - 0.35, 0.35, c + Vec3::new(0.0, -0.05, 0.0), Spot::At(c + Vec3::Y * 0.3), Ease::Stalk);
        let hand = self.rig.arms[self.t[i].arm].tool;
        let deep = Spot::on(hand, [0.0, -bell[0] * 0.55, 0.0]);
        let e = s.lay(b.i, e, 0.14, deep, b.lies, Ease::In, [0.0; 3]);
        s.deed(e, Deed::Take(b.i));
        s.size(b.i, e - 0.02, 0.10, 0.0, Ease::Line);
        s.sound(e, "arm.mill.swallow", deep, 0.6, 1.3);
        self.writes(s, e, 1.2);
        // ---- down its neck; and out of the spout like everything else
        let first = self.part(&format!("{}.0", TRUMPETS[i].name));
        let q = throat::swells(s, first, LINKS, e + 0.05, 0.75, 0.30, true);
        s.lay(b.i, e + 0.10, 0.65, Spot::on(self.part(&format!("{}.foot", TRUMPETS[i].name)), [0.0, 0.0, 0.1]), b.lies, Ease::Line, [0.0; 3]);
        s.lay(b.i, q, 0.7, Spot::at([SPOUT[0], SPOUT[1], SPOUT[2] + 0.06]), b.lies, Ease::Line, [0.0; 3]);
        let out = throat::swells(s, self.part("gulp.0"), GULPS, q + 0.1, 0.6, 0.42, false);
        self.on_the_belt(s, b, out.max(q + 0.7), Vec3::new(SPOUT[0], 0.0, BELT[1]));
        e
    }

    /// Only listen. Nobody is shaken. It knocks along them, and hears; whatever it has heard comes out by itself to be looked at, and is let go back; the pen has it down.
    fn listens(&mut self, s: &mut Score) {
        let t = self.begins(s, true);
        self.says(s, t - 0.8, "listen");
        let mut t = self.hears(s, t, 1.4);
        let bits = self.bits.clone();
        for (n, b) in bits.iter().enumerate() {
            // ---- a knock beside it; and it answers
            let side = b.at.x.signum();
            let place = if b.at.y > 1.0 { Vec3::new(0.09 * side, 1.10, 0.115) } else { Vec3::new(0.12 * side, 1.02, 0.115) };
            let q = if n % 3 == 0 || bits.len() < 4 { self.knocks(s, t, &[place]) } else { t + 0.25 };
            self.all_to(s, q - 0.15, b);
            let stay = s.dice.range(0.7, 1.0);
            self.answers(s, q, stay, b.note);
            let p = |u: f32| Spot::On(self.p.plate, b.at * self.k + b.out * u);
            s.size(b.i, q + 0.05, 0.05, 1.0, Ease::Line);
            s.lay(b.i, q + 0.05, 0.22, p(0.055 + b.wide * 0.5), b.lies, Ease::Snap, [0.0; 3]);
            let o = s.dice.range(-0.25, 0.25);
            s.lay(b.i, q + 0.30, 0.12, p(0.060 + b.wide * 0.5), Quat::from_rotation_z(o) * b.lies, Ease::Line, [0.0; 3]);
            s.lay(b.i, q + stay * 0.75, 0.20, p(0.0), b.lies, Ease::Soft, [0.0; 3]);
            s.size(b.i, q + stay * 0.75 + 0.20, 0.05, 0.0, Ease::Line);
            if self.j.awake { s.sees(0, q + 0.1, Some(Spot::thing(b.i))); }
            self.writes(s, q + 0.25, 0.7 + 0.5 * (1.0 - b.note));
            if n % 3 == 1 { self.says(s, q + 0.4, "heard"); }
            t = q + stay * 0.9;
        }
        if bits.is_empty() {
            self.says(s, t - 0.4, "nothing");
            t = self.knocks(s, t, &[Vec3::new(-0.10, 1.10, 0.115), Vec3::new(0.10, 1.10, 0.115), Vec3::new(0.0, 0.98, 0.115), Vec3::new(0.08, 0.90, 0.115)]);
            self.writes(s, t, 0.1);
        }
        // ---- it is all written down: the drum goes round once, and the sheet is torn off
        let drum = self.part("drum");
        s.go(drum, Dof::RX, t, 1.1, -300.0, Ease::Soft);
        s.sound(t, "arm.mill.tape", Spot::on(drum, [0.0; 3]), 0.6, 1.0);
        s.sound(t + 1.1, "arm.mill.tear", Spot::on(drum, [0.0; 3]), 0.35, 1.6);
        s.deed(t + 1.1, Deed::Ask);
        s.deed(t + 1.15, Deed::Serve(0));
        let end = self.ends(s, t + 0.8);
        self.says(s, end - 2.2, "kept");
    }
}
