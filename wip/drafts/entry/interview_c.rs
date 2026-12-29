
    // ------------------------------------------------------------- how it begins

    /// They come in and see a desk. They are turned to it and let down, until their feet are a hand's breadth above a chair; and then they are asked to sit.
    fn begins(&mut self, s: &mut Score) {
        let (q, rig, j, c, k) = (self.q, self.rig, self.j, self.c, self.slow);
        for b in q.thing.into_iter().chain(q.bead).chain(q.copy).chain([q.capsule, q.strips]) { s.mine(b); s.set(b, Dof::Size, -1.0); }
        for b in q.flap { s.mine(b); s.set(b, Dof::Size, -1.0); }
        s.set(q.flap[0], Dof::Size, 0.0);
        for b in [q.sheet, q.far, q.end, q.shade, q.sleeve, q.registrar] { s.mine(b); }
        s.set(q.sheet, Dof::Long, -0.28);
        s.set(q.far, Dof::Long, -0.996);
        s.set(q.shade, Dof::Y, SITS);
        s.set(q.sleeve, Dof::RZ, -24.0);
        s.set(q.registrar, Dof::RX, -31.0);
        s.set(q.carriage, Dof::X, 0.0);
        let t = self.d.comes(s, rig, j);
        // ---- it is still busy with the one before
        let r = s.dice.range(0.8, 1.4);
        let e = self.types(s, r, (t - r - 1.4).max(0.6), 7.0, 0.35);
        s.go(q.sheet, Dof::Long, e + 0.1, 0.10, -0.97, Ease::Hit);
        s.sound(e + 0.1, "arm.mill.strip", Spot::On(q.carriage, Vec3::ZERO), 0.4, 1.0);
        let mut x = e + 0.7;
        for v in [-0.95f32, -0.92, -0.90] { x = s.go(q.sheet, Dof::Long, x, 0.10, v, Ease::Hit) + 0.12; s.sound(x - 0.14, "arm.mill.ratchet", Spot::On(q.carriage, Vec3::ZERO), 0.3, 1.2); }
        s.go(q.carriage, Dof::X, x, 0.3, 0.20, Ease::Soft);
        (self.col, self.lines) = (0.20, 0.0);
        self.look(0.0, Spot::On(q.flap[0], Vec3::ZERO));
        self.look(t * 0.45, self.eyes());
        self.look(t * 0.8, Spot::On(q.carriage, Vec3::ZERO));
        // ---- they are turned to it, and let down
        let t0 = t + s.dice.range(0.05, 0.5) * k;
        let b = self.d.lowers(s, t0, 2.1 * k, self.drop());
        s.go(self.d.frame, Dof::RY, t + 0.2, 1.5 * k, LOOKS, Ease::Soft);
        s.go(self.d.frame, Dof::X, t + 0.2, 1.5 * k, ASIDE, Ease::Soft);
        // ---- it looks up, once: from their feet to their face; and holds out a hand
        self.turns(s, t0 + 0.4, 0.7 * k, Vec3::new(ASIDE, 0.6, dock::DOCK[2]));
        self.turns(s, t0 + 0.4 + 1.0 * k, 0.8 * k, self.face());
        let mut h = s.hand_at(q.b, t0 + 0.6);
        s.point(&h, self.way([0.62, -0.05, -0.80]), 0.7);
        s.open(&h, 0.85, 0.5, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.34, 1.34, -1.00])), 0.9 * k, Ease::Soft);
        s.roll(&h, 140.0, 0.7, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.32, 1.27, -1.04])), 0.35, Ease::Soft);
        s.to(&mut h, Spot::At(there([-0.34, 1.32, -1.00])), 0.35, Ease::Soft);
        s.wait(&mut h, 0.5 * k);
        s.roll(&h, 0.0, 0.6, Ease::Soft);
        s.home(&mut h, 0.9);
        self.b = h;
        s.say(b - 0.4, Voice::Head, "sit");
        self.look(t0 + 0.3, self.eyes());
        let seat = Spot::On(q.chair, Vec3::new(0.0, 0.5, 0.0));
        self.look(b - 0.1, seat);
        // (they feel for it with their feet)
        for i in 0..2 { s.fight(0, b + 0.1 + 0.5 * i as f32, 0.2, 0.45); s.fight(0, b + 0.35 + 0.5 * i as f32, 0.2, 0.12); }
        self.look(b + 0.9, self.eyes());
        self.at_work(s, b + 0.8);
        self.t = b + if c > 0.5 { 1.5 } else { 0.7 } * k;
    }
    /// It is written, stamped and put away. The board says who is next, and it is not they any more.
    fn leaves(&mut self, s: &mut Score) -> f32 {
        let q = self.q;
        let mut t = self.t;
        self.lamp.t = self.lamp.t.max(t - 0.2);
        s.lamp(q.light, t, 0.25, 0.85);
        let mut h = self.lamp;
        s.home(&mut h, 1.5);
        for x in [self.a, self.b] { let mut x = x; x.t = x.t.max(t - 0.6); if s.now(q.lid, Dof::RX, x.t) < 1.0 { s.home(&mut x, 0.9); } }
        self.at_work(s, t + 0.3);
        t = self.asks(s, t + 0.2, 0);
        s.say(t + 0.1, Voice::Head, "next");
        for (i, b) in q.bead.into_iter().enumerate() { if s.now(b, Dof::Size, t) > -0.5 { s.go(b, Dof::Size, t + 0.05 * i as f32, 0.05, -1.0, Ease::Line); } }
        for e in 0..2 { s.lid(0, e, t, 0.4, None); }
        self.look(t - 0.1, Spot::On(q.flap[0], Vec3::ZERO));
        self.look(t + 1.1, self.eyes());
        self.look(t + 2.2, Spot::at([-4.0, 2.4, -1.0]));
        s.fight(0, t, 0.4, 0.15);
        s.go(self.d.frame, Dof::X, t + 0.3, 1.6, 0.0, Ease::Soft);
        // ---- whoever went out with a hat on is somebody else when they come in again, and sits down
        if s.now(q.shade, Dof::Size, t) < -0.5 {
            for b in [q.shade, q.hat] { s.go(b, Dof::Size, t + 0.6, 0.05, 0.0, Ease::Line); s.go(b, Dof::Wide, t + 0.9, 0.5, 0.0, Ease::Soft); }
            s.lamp(q.pane, t + 0.7, 0.3, 1.0);
            s.go(q.shade, Dof::X, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.hat, Dof::X, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.hat, Dof::Y, t + 0.7, 0.8, 0.0, Ease::Soft);
            s.go(q.shade, Dof::Y, t + 1.7, 0.6, SITS, Ease::Soft);
            s.go(q.sleeve, Dof::RZ, t + 1.7, 0.6, -24.0, Ease::Soft);
        }
        s.go(q.carriage, Dof::X, t + 0.8, 0.5, 0.0, Ease::Soft);
        s.go(q.sheet, Dof::Long, t + 0.8, 0.9, -0.28, Ease::Notch(4));
        self.d.goes(s, t + 0.25)
    }
    /// The bulb is turned up, or down. Whoever it shines on screws up their eyes.
    fn glares(&mut self, s: &mut Score, t: f32, v: f32) {
        s.lamp(self.q.light, t, 0.05, v);
        s.sound(t, "arm.mill.switch", self.shade(), 0.45, 1.2);
        if !self.wakes || v < 1.2 { return; }
        for e in 0..2 { s.lid(0, e, t + 0.06, 0.09, Some(0.42)); s.lid(0, e, t + 0.7, 0.6, Some(0.72)); s.lid(0, e, t + 1.6, 0.6, None); }
    }
    fn bead(&self, s: &mut Score, i: usize, t: f32, on: bool) {
        s.go(self.q.bead[i], Dof::Size, t, 0.03, if on { 0.0 } else { -1.0 }, Ease::Line);
    }
    /// It nods, as people do who have not listened.
    fn nods(&self, s: &mut Score, t: f32, deg: f32) {
        let was = s.now(self.q.registrar, Dof::RX, t);
        s.go(self.q.registrar, Dof::RX, t, 0.22, was - deg, Ease::Soft);
        s.go(self.q.registrar, Dof::RX, t + 0.22, 0.34, was, Ease::Soft);
    }
    /// They shake their head: no. No, that is not how it was.
    fn no(&mut self, t: f32, times: usize) {
        let (a, b) = (self.before(1.0, 42.0, 0.0), self.before(1.0, -38.0, 0.0));
        for i in 0..times { self.look(t + 0.26 * i as f32, Spot::At(if i % 2 == 0 { a } else { b })); }
        self.look(t + 0.26 * times as f32, self.eyes());
    }
    /// They pull at what holds them, for so long; and have tried it.
    fn pulls(&self, s: &mut Score, t: f32, secs: f32, much: f32) {
        s.fight(0, t, 0.15, much);
        s.fight(0, t + secs, 0.5, 0.12);
        for i in 0..2 { s.fist(0, i, t, 0.12, Some(1.0)); s.fist(0, i, t + secs + 0.2, 0.5, Some(0.25)); s.fist(0, i, t + secs + 1.2, 0.1, None); }
        s.sound(t + 0.1, "arm.mill.strap", Spot::On(self.d.swing, Vec3::ZERO), 0.35, 0.9);
    }
    /// What it has in its left hand is laid on the desk, where the others lie.
    fn lays_down(&mut self, s: &mut Score, copy: usize) -> f32 {
        let mut h = self.a;
        s.point(&h, self.way([-0.35, -0.75, -0.55]), 0.4);
        s.to(&mut h, Spot::At(self.lies_at(copy) + Vec3::Y * 0.05 + (there([0.10, 0.0, 0.10]) - Vec3::from(DESK))), 0.55 * self.slow, Ease::Soft);
        s.returns(self.rig, self.q.copy[copy], h.t - 0.10, 0.12, Ease::Soft, [0.0; 3]);
        s.open(&h, 0.7, 0.18, Ease::Out);
        s.wait(&mut h, 0.12);
        s.sound(h.t, "arm.mill.paper", Spot::At(self.lies_at(copy)), 0.35, 1.0);
        self.a = h;
        h.t
    }
    fn lies_at(&self, copy: usize) -> Vec3 {
        self.rig.bones[self.q.copy[copy] as usize].rest.translation.into()
    }
    /// A hand takes it up again from there.
    fn takes_up(&mut self, s: &mut Score, copy: usize, t: f32) {
        let mut h = self.a;
        h.t = h.t.max(t);
        let at = self.lies_at(copy) + (there([0.10, 0.03, 0.10]) - Vec3::from(DESK));
        s.point(&h, self.way([-0.35, -0.75, -0.55]), 0.4);
        s.open(&h, 0.6, 0.3, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.12), 0.45 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(at), 0.18, Ease::Oil);
        s.open(&h, 0.06, 0.12, Ease::Hit);
        s.rides(self.rig, self.q.copy[copy], h.t, 0.10, Spot::On(self.rig.arms[self.q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Soft, [0.0; 3]);
        s.sound(h.t, "arm.mill.rustle", Spot::At(at), 0.35, 1.1);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.28), 0.30, Ease::Out);
        self.a = h;
    }
    /// White: a drawer behind it opens, before it has reached for it. It is put away there, and the drawer shuts by itself.
    fn files(&mut self, s: &mut Score, copy: usize) -> f32 {
        const N: usize = 10;
        let q = self.q;
        let mut h = self.a;
        let c = cell(OPENS[N][0], OPENS[N][1]);
        self.drawer(s, N, h.t, 0.5, 0.42);
        self.turns(s, h.t + 0.1, 0.5, c);
        s.point(&h, Way::Dir(Vec3::new(-0.10, -0.75, 0.65)), 0.6);
        s.to(&mut h, Spot::At(c + Vec3::new(0.05, 0.52, -0.34)), 0.75 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(c + Vec3::new(0.05, 0.30, -0.30)), 0.30, Ease::Oil);
        s.open(&h, 0.7, 0.15, Ease::Out);
        s.go(q.copy[copy], Dof::Size, h.t + 0.02, 0.10, -1.0, Ease::Line);
        s.sound(h.t, "arm.mill.leaf", Spot::At(c), 0.4, 1.0);
        s.to(&mut h, Spot::At(c + Vec3::new(0.10, 0.50, -0.55)), 0.35, Ease::Out);
        let e = self.drawer(s, N, h.t - 0.05, 0.20, 0.0);
        s.returns(self.rig, q.copy[copy], h.t + 0.3, 0.05, Ease::Line, [0.0; 3]);
        s.cue(e, What::Jolt(0.04));
        s.home(&mut h, 0.9);
        self.a = h;
        self.at_work(s, e + 0.1);
        e
    }
    /// Pink: into the brass mouth at the edge of the desk. One hears it.
    fn feeds(&mut self, s: &mut Score, copy: usize) -> f32 {
        let q = self.q;
        let mut h = self.a;
        let m = there(MOUTH);
        s.point(&h, Way::Dir(Vec3::NEG_Y), 0.4);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.46), 0.55 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.36), 0.30, Ease::Oil);
        // it has it by the edge; and draws
        let long = 1.5 * self.slow;
        let c = q.copy[copy];
        let down = Quat::from_rotation_y(YAW.to_radians()) * Quat::from_rotation_x(PI * 0.5);
        s.rides(self.rig, c, h.t, 0.08, Spot::At(m + Vec3::Y * 0.17), down, Ease::Soft, [0.0; 3]);
        s.open(&h, 0.8, 0.2, Ease::Out);
        s.rides(self.rig, c, h.t + 0.10, long, Spot::At(m - Vec3::Y * 0.18), down, Ease::Notch(7), [0.0; 3]);
        s.go(c, Dof::Size, h.t + long, 0.08, -1.0, Ease::Line);
        s.hum_to(h.t + 0.05, long + 0.2, "arm.on.mill.screws", Spot::At(m), [0.8, 0.5], [1.5, 1.2]);
        s.sound(h.t + 0.05, "arm.mill.chew", Spot::At(m), 0.7, 1.5);
        let mut t = h.t;
        while t < h.t + long + 0.2 { for (i, b) in q.teeth.into_iter().enumerate() { s.go(b, Dof::Z, t, 0.05, if i == 0 { 0.012 } else { -0.012 }, Ease::Line); s.go(b, Dof::Z, t + 0.05, 0.06, 0.0, Ease::Line); } t += 0.13; }
        s.set(q.strips, Dof::Long, -0.95);
        s.go(q.strips, Dof::Size, h.t + 0.25, 0.02, 0.0, Ease::Line);
        s.go(q.strips, Dof::Long, h.t + 0.25, long, 0.0, Ease::Notch(7));
        s.go(q.strips, Dof::Y, h.t + 0.3 + long, 0.35, -0.42, Ease::In);
        s.go(q.strips, Dof::Size, h.t + 0.62 + long, 0.03, -1.0, Ease::Line);
        s.to(&mut h, Spot::At(m + Vec3::Y * 0.62), 0.4, Ease::Out);
        s.returns(self.rig, c, h.t + long, 0.02, Ease::Line, [0.0; 3]);
        s.wait(&mut h, (long - 0.4).max(0.1));
        self.a = h;
        h.t
    }
    /// A stamp is taken from its row, wetted, and brought down on whatever lies there.
    fn stamps(&mut self, s: &mut Score, t: f32, n: usize, copy: usize) -> f32 {
        let (q, rig) = (self.q, self.rig);
        let mut h = self.b;
        h.t = h.t.max(t);
        let b = q.stamp[n];
        let at: Vec3 = rig.bones[b as usize].rest.translation.into();
        let (pad, on) = (there([-0.60, 0.965, -0.70]), self.lies_at(copy));
        let k = self.slow;
        s.point(&h, self.way([0.05, -1.0, -0.20]), 0.5);
        s.open(&h, 0.55, 0.4, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.30), 0.55 * k, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.11), 0.22, Ease::Oil);
        s.open(&h, 0.10, 0.12, Ease::Hit);
        s.wait(&mut h, 0.10);
        let tool = rig.arms[q.b].tool;
        let l = rig.arms[q.b].l3;
        // (it stands upright in the hand, whichever way that is turned)
        s.rides(rig, b, h.t, 0.03, Spot::On(tool, Vec3::new(0.0, -l - 0.10, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.to(&mut h, Spot::At(pad + Vec3::Y * 0.26), 0.35 * k, Ease::Soft);
        for _ in 0..2 { s.to(&mut h, Spot::At(pad + Vec3::Y * 0.125), 0.10, Ease::Hit); s.sound(h.t, "arm.mill.press", Spot::At(pad), 0.3, 1.4); s.to(&mut h, Spot::At(pad + Vec3::Y * 0.20), 0.12, Ease::Out); }
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.42), 0.45 * k, Ease::Soft);
        s.wait(&mut h, 0.25 + 0.9 * self.c);
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.115), 0.09, Ease::Hit);
        let e = h.t;
        s.sound(e - 0.02, "arm.mill.stamp", Spot::At(on), 0.9, 1.1);
        s.cue(e, What::Jolt(0.05));
        s.wait(&mut h, 0.18);
        s.to(&mut h, Spot::At(on + Vec3::Y * 0.30), 0.30, Ease::Out);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.26), 0.45 * k, Ease::Soft);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.11), 0.22, Ease::Oil);
        s.returns(rig, b, h.t, 0.05, Ease::Line, [0.0; 3]);
        s.open(&h, 0.6, 0.15, Ease::Out);
        s.wait(&mut h, 0.08);
        s.to(&mut h, Spot::At(at + Vec3::Y * 0.30), 0.25, Ease::Out);
        s.home(&mut h, 0.8);
        self.b = h;
        e
    }

    // ------------------------------------------------------------- what is asked

    /// Name. Number. Last address. It writes as fast as they speak; and when they have done, it goes on writing.
    fn particulars(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        let (near, up) = (self.before(0.86 - 0.14 * c, 34.0, 12.0), self.on_them());
        self.shines(s, t - 0.5, near, up, 1.0, Ease::Soft);
        let l = self.lamp.t;
        self.glares(s, l - 0.1, 1.55);
        self.look(l, self.shade());
        self.look(l + 0.9, self.eyes());
        // ---- your name
        t = self.asks(s, t, 1);
        s.say(t, Voice::Head, "name");
        // (one who takes its time over it looks at them, and writes all the same)
        if c > 0.45 { self.turns(s, t, 0.6, self.face()); }
        t += s.dice.range(0.8, 1.3) * k;
        s.deed(t, Deed::Ask);
        let d = s.dice.range(1.3, 1.9);
        self.says(s, t, "name", d, 0.75);
        self.draws(s, t, d, 6.0, 6.0);
        let e = self.types(s, t + 0.10, d, 9.0, 0.5);
        // ---- and before they have said all of it the next one falls
        t = self.asks(s, e - 0.15 + 0.7 * c, 2);
        s.say(t, Voice::Head, "address");
        self.look(t - 0.1, Spot::On(q.flap[2], Vec3::ZERO));
        t = (t + 0.6 * k).max(e + 0.1);
        s.deed(t, Deed::Ask);
        // the drawer it belongs in has opened. There is a card in it already
        let n = [2usize, 5, 7][s.dice.below(3)];
        self.drawer(s, n, t + 0.7, 0.9, 0.36);
        let d = s.dice.range(2.0, 2.8);
        self.says(s, t, "address", d, 0.8);
        self.look(t + 0.2, self.eyes());
        self.look(t + 1.2, Spot::On(q.drawer[n], Vec3::new(0.0, 0.1, 0.25)));
        self.draws(s, t, d + 0.4, 8.0, 7.0);
        // ---- they have said it. It goes on
        let more = 2.2 + 3.6 * c;
        let e = self.types(s, t + 0.10, d + more, 11.0, 0.55);
        let u = t + d;
        self.look(u + 0.3, self.eyes());
        self.look(u + 1.0, Spot::On(q.sheet, Vec3::ZERO));
        s.say(u + 1.2, Voice::Victim, "more");
        s.cue(u + 1.2, What::Dread(0.35));
        if c > 0.45 {
            // (its hands lie on the desk, and it looks at them)
            self.look(u + 2.4, Spot::At(there([0.42, 0.98, -0.62])));
            self.look(u + 3.3, self.eyes());
            self.shines(s, u + 1.6, self.before(0.52, 20.0, 4.0), self.on_them(), 2.4, Ease::Oil);
            self.pulls(s, u + 3.4, 0.9, 0.6);
        }
        // ---- out with it, down with it; and the board turns over four times, and comes to a stop at none of them
        self.takes_sheet(s, e + 0.15, 0);
        let laid = self.lays_down(s, 0);
        let n = { let g = self.j.grade as usize; if s.dice.chance(0.3) { s.dice.below(4) } else { [3, 1, 1, 0, 2, 0][g.min(5)] } };
        let hit = self.stamps(s, laid - 0.7, n, 0);
        let mut x = laid - 0.5;
        let mut i = s.dice.below(4);
        while x < hit - 0.35 { x = self.asks(s, x, 12 + i % 4) + if c > 0.45 { 0.34 } else { 0.12 }; i += 1; }
        self.look(laid - 0.4, Spot::On(q.flap[12], Vec3::ZERO));
        self.look(hit - 0.3, Spot::On(q.stamp[n], Vec3::ZERO));
        s.say(hit + 0.25, Voice::Victim, "which");
        self.takes_up(s, 0, hit + 0.4);
        let e = self.files(s, 0);
        self.drawer(s, [2usize, 5, 7][0], e, 0.0, 0.0);
        for n in [2usize, 5, 7] { if s.now(q.drawer[n], Dof::Z, e) < -0.1 { self.drawer(s, n, e + 0.1, 0.18, 0.0); } }
        s.deed(e, Deed::Serve(0));
        self.look(e, self.eyes());
        self.t = e + 0.5 * k;
    }
}
