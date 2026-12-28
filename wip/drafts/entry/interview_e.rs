impl Interview<'_> {
    /// One question. The board falls again and it is the same one; a bead is lit, the lamp has come nearer by so much; and there is one more line on the sheet, of the same length.
    fn sane(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        // (whoever is in a hurry asks five times, and writes the other four down by itself. Nine lines have to be on it)
        let real = if c < 0.35 { 5 } else { 9 };
        // how far off the lamp is, how far round, how far up, each time
        let far = |i: usize| 1.28 - (1.28 - 0.30) * (i as f32 / (real - 1) as f32).powf(1.15);
        let side = s.dice.sign();
        let round = |i: usize| 24.0 + 16.0 * side * (1.0 - i as f32 / 8.0) - 14.0 * (i as f32 / 8.0);
        let up = |i: usize| 30.0 - 26.0 * i as f32 / (real - 1) as f32;
        let kind = c > 0.55 && s.dice.chance(0.75);
        self.shines(s, t - 0.6, self.before(far(0), round(0), up(0)), self.on_them(), 1.0, Ease::Soft);
        let l = self.lamp.t;
        self.glares(s, l - 0.1, 1.3);
        let mut turn = 0;
        for i in 0..real {
            // ---- the same again
            t = self.asks(s, t, 9);
            if i > 0 {
                let e = if i % 3 == 0 { Ease::Snap } else { Ease::Hit };
                self.shines(s, t, self.before(far(i), round(i), up(i)), self.on_them(), 0.34, e);
                s.sound(t + 0.02, "arm.mill.pawl", self.shade(), 0.35 + 0.05 * i as f32, 0.9 + 0.05 * i as f32);
                s.lamp(q.light, t + 0.1, 0.1, 1.3 + 0.07 * i as f32);
            }
            self.bead(s, i, t, true);
            s.sound(t, "arm.mill.tick", Spot::On(q.bead[i], Vec3::ZERO), 0.5, 1.0);
            if i == 0 { s.say(t, Voice::Head, "who"); } else if i % 3 == 2 && i + 1 < real { s.say(t, Voice::Head, "again"); }
            if [0, 2, 4, 6].contains(&i) { s.deed(t + 0.4, Deed::Ask); }
            // ---- and the answer. It is the same as well; only they say it otherwise each time
            let (wait, d, loud) = match i { 0 => (0.7, 1.0, 0.7), 1 => (0.35, 0.9, 0.75), 2 => (0.6, 1.1, 0.6), 3 => (0.9, 1.0, 0.7), 4 => (0.3, 0.8, 0.95), 5 => (0.25, 1.3, 1.0), 6 => (1.5, 1.2, 0.35), 7 => (1.0, 0.0, 0.0), _ => (1.7, 1.0, 0.18) };
            let u = t + wait * k;
            let last = i + 1 == real;
            if last {
                // ---- it has time. It has its hands in its lap. And then the answer is another
                let long = 1.2 + 2.6 * c;
                self.look(t + 0.2, self.shade());
                for e in 0..2 { s.lid(0, e, t + 0.4, 0.8, Some(0.5)); }
                s.fight(0, t + 0.3, 0.8, 0.0);
                let u = u + long;
                self.says(s, u, "another", 1.1, 0.22);
                s.cue(u, What::Dread(0.7));
                t = u + 1.3;
            } else if d > 0.0 {
                self.says(s, u, ["same", "same", "same.b", "same.b", "same.b", "same.c", "same.c"][i.min(6)], d, loud);
                self.look(u - 0.1, if i < 5 { self.eyes() } else { self.shade() });
                if i == 5 { self.pulls(s, u, 0.9, 0.95); s.cue(u, What::Dread(0.5)); }
                if i == 3 || i == 4 { self.no(u + d * 0.7, 3); }
                t = u + d;
            } else {
                // (nothing. They look past it, to you)
                self.look(t + 0.4, self.you());
                self.look(t + 2.2 * k, self.shade());
                t = u + 1.0 + 0.8 * c;
            }
            // ---- a line, no longer and no shorter than the others
            let e = self.types(s, t - 0.35 * d, 0.62, 10.0, 0.5);
            t = self.home(s, e.max(t) + 0.02);
            self.draws(s, t - 0.9, 0.7, 4.0 + 2.2 * i as f32, 8.0);
            t += [0.5, 0.2, 0.7, 0.25, 0.1, 0.6, 0.5, 0.3, 0.2][i] * k * s.dice.range(0.7, 1.3) + 0.35 * c;
            // ---- that was all. Thank you. They breathe out; they are drawn up by a hand's breadth; and then it has forgotten one thing
            if kind && i == 4 && turn == 0 {
                turn = 1;
                t = self.asks(s, t + 0.2, 0);
                s.say(t, Voice::Head, "all");
                self.shines(s, t, self.before(1.45, 58.0, 30.0), Way::To(Spot::At(there([0.0, 1.3, -0.5]))), 1.1, Ease::Soft);
                s.lamp(q.light, t + 0.1, 0.5, 0.6);
                self.look(t + 0.3, Spot::On(q.flap[0], Vec3::ZERO));
                self.look(t + 1.4, Spot::at([-4.0, 2.4, -1.2]));
                for h in 0..2 { s.fist(0, h, t + 0.5, 0.5, Some(0.0)); s.fist(0, h, t + 3.4, 0.2, None); }
                s.fight(0, t + 0.4, 0.5, 0.0);
                if self.wakes { s.smile(0, t + 0.9, 0.7, Some(0.45)); }
                for (n, b) in q.bead.into_iter().enumerate().take(5) { s.go(b, Dof::Size, t + 0.12 * n as f32, 0.04, -1.0, Ease::Line); }
                let y = self.drop();
                let e = self.d.lowers(s, t + 1.1, 1.3 * k, y - 0.34);
                // (now)
                let e = e + 0.5 + 0.5 * c;
                self.d.lowers(s, e, 0.35, y);
                s.cue(e + 0.33, What::Jolt(0.12));
                s.cue(e + 0.10, What::Dread(0.8));
                if self.wakes { s.smile(0, e, 0.12, None); }
                self.look(e + 0.1, Spot::On(q.flap[9], Vec3::ZERO));
                for (n, b) in q.bead.into_iter().enumerate().take(5) { s.go(b, Dof::Size, e + 0.05 * n as f32, 0.02, 0.0, Ease::Line); }
                t = e;
            }
        }
        for i in real..9 {
            // (the rest it can do alone)
            self.bead(s, i, t, true);
            s.sound(t, "arm.mill.tick", Spot::On(q.bead[i], Vec3::ZERO), 0.5, 1.0);
            let e = self.types(s, t, 0.42, 15.0, 0.6);
            t = self.home(s, e) + 0.04;
        }
        if real < 9 { self.look(t - 1.8, Spot::On(q.sheet, Vec3::ZERO)); }
        // ---- the lamp goes out. For a moment there is nothing but the pane, and nine beads. It says that this is correct
        s.lamp(q.light, t + 0.3, 0.04, 0.0);
        s.sound(t + 0.3, "arm.mill.switch", self.shade(), 0.7, 0.8);
        self.look(t + 0.7, Spot::On(q.sheet, Vec3::ZERO));
        s.say(t + 0.9, Voice::Head, "right");
        self.turns(s, t + 0.6, 0.6, self.face());
        self.nods(s, t + 1.4, 10.0);
        for e in 0..2 { s.lid(0, e, t + 0.4, 0.5, None); }
        s.deed(t + 1.2, Deed::Serve(3));
        let end = t + 1.7 + 1.4 * c;
        self.shines(s, end - 0.4, self.before(1.4, 60.0, 34.0), Way::To(Spot::At(there([0.0, 1.3, -0.5]))), 0.8, Ease::Soft);
        s.lamp(q.light, end, 0.10, 0.9);
        self.takes_sheet(s, end - 0.2, 0);
        self.t = (self.files(s, 0) + 0.1).max(end);
    }

    /// All that they have to say. It lets them talk, and types; nobody has listened to them for so long. Then it is read back to them.
    fn statement(&mut self, s: &mut Score) {
        let (q, c, k, rig) = (self.q, self.c, self.slow, self.rig);
        let mut t = self.t;
        self.shines(s, t - 0.5, self.before(1.22, 40.0, 24.0), self.on_them(), 1.1, Ease::Soft);
        let l = self.lamp.t;
        s.lamp(q.light, l - 0.4, 0.5, 0.95);
        t = self.asks(s, t, 10);
        s.say(t, Voice::Head, "go");
        self.turns(s, t, 0.6, self.face());
        t += s.dice.range(0.9, 1.5) * k;
        s.deed(t, Deed::Ask);
        // ---- haltingly; then faster; then all at once
        let parts = if c < 0.35 { 2 } else { 3 };
        for i in 0..parts {
            let d = [2.2, 3.2, 3.8][i] * s.dice.range(0.9, 1.15);
            self.says(s, t, ["begins", "speaks", "speaks.b"][i], d, 0.55 + 0.15 * i as f32);
            self.look(t, self.eyes());
            self.look(t + d * 0.45, Spot::At(self.before(1.3, [26.0, -20.0, 40.0][i], [16.0, 8.0, -6.0][i])));
            self.look(t + d * 0.75, self.eyes());
            for h in 0..2 { let u = t + d * s.dice.range(0.1, 0.5); s.fist(0, h, u, 0.25, Some(0.0)); s.fist(0, h, u + 0.6, 0.2, Some(0.7)); s.fist(0, h, u + 0.9, 0.3, Some(0.1)); s.fist(0, h, u + 1.6, 0.2, None); }
            self.draws(s, t, d, 5.0 + 2.0 * i as f32, 7.0);
            // (it looks up now and then, and nods in the right places)
            if i == 0 { self.at_work(s, t + 0.3); }
            let e = self.types(s, t + 0.12, d, 8.0 + 2.0 * i as f32, 0.45);
            let e = self.home(s, e);
            if i > 0 { self.home(s, e + 0.1); }
            self.nods(s, t + d * 0.6, 12.0);
            t = t + d + [0.9, 0.5, 0.4][i] * k;
            t = t.max(e);
        }
        if self.wakes { s.smile(0, t - 1.0, 0.8, Some(0.30)); s.smile(0, t + 2.6, 0.5, None); }
        s.fight(0, t - 1.0, 0.8, 0.0);
        for h in 0..2 { s.fist(0, h, t - 0.2, 0.6, Some(0.05)); s.fist(0, h, t + 2.6, 0.1, None); }
        // ---- it is read back to them. They speak along with it, without a sound; and then they do not
        self.takes_sheet(s, t + 0.1, 0);
        let mut h = self.a;
        s.point(&h, self.way([-0.35, 0.30, -0.80]), 0.5);
        s.to(&mut h, Spot::At(there([0.20, 1.86, -0.68])), 0.7 * k, Ease::Soft);
        self.a = h;
        t = h.t;
        let sheet = Spot::On(q.copy[0], Vec3::ZERO);
        self.shines(s, t - 0.5, there([-0.10, 2.36, -0.95]), Way::To(sheet), 0.8, Ease::Soft);
        s.go(q.registrar, Dof::RX, t - 0.2, 0.5, -14.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t - 0.2, 0.5, 16.0, Ease::Soft);
        s.say(t + 0.3, Voice::Head, "read");
        self.look(t, sheet);
        let along = 2.0 + 0.6 * c;
        let mut u = t + 0.4;
        while u < t + along { let v = s.dice.range(0.15, 0.42); s.lips(0, u, 0.09, Some(v)); u += s.dice.range(0.13, 0.22); }
        s.lips(0, t + along, 0.10, Some(0.0));
        s.lips(0, t + along + 0.9, 0.0, None);
        t += along;
        s.cue(t + 0.2, What::Dread(0.6));
        for e in 0..2 { s.lid(0, e, t + 0.1, 0.15, Some(1.12)); s.lid(0, e, t + 1.5, 0.5, None); }
        self.look(t + 0.5, self.eyes());
        s.say(t + 0.9, Voice::Victim, "not");
        self.no(t + 1.0, 4);
        self.pulls(s, t + 1.0, 1.0, 0.7);
        // ---- it looks at them over the edge of the sheet; and at the sheet; it goes by the sheet
        self.turns(s, t + 1.3, 0.5, self.face());
        s.go(q.registrar, Dof::RX, t + 2.2 * k, 0.4, -14.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t + 2.2 * k, 0.4, 16.0, Ease::Soft);
        t += 2.9 * k;
        // ---- sign here
        let a = self.asks(s, t, 11);
        s.say(a, Voice::Head, "sign");
        s.deed(a + 0.2, Deed::Ask);
        self.lies(s, 4, a, true);
        let e = self.comes_out(s, a + 0.1, 1.3 * k, 1.0, Ease::Oil);
        let tray = Vec3::new(FAR[0], FAR[1] + 0.09, FAR[2] - COMES + 0.14);
        self.look(e - 0.3, Spot::At(tray));
        self.shines(s, e - 0.7, tray + Vec3::new(-0.20, 0.62, -0.10), Way::To(Spot::At(tray)), 0.9, Ease::Soft);
        let side = if self.j.has & Part::ArmL.bit() != 0 && s.dice.chance(0.5) || self.j.has & Part::ArmR.bit() == 0 { 0usize } else { 1 };
        let hand = self.j.has & [Part::ArmL, Part::ArmR][side].bit() != 0;
        let (w, cuff) = ([J::WristL, J::WristR][side], self.d.cuffs[side]);
        t = e + 0.2;
        let signs = hand && self.wakes && s.dice.chance(0.62);
        if hand {
            self.d.lets_go(s, w, t);
            s.pin(0, w, t + 0.05, 0.10, Spot::On(cuff, Vec3::ZERO), 0.0, Ease::Out);
            // (as far as it reaches, over the paper)
            let over = |x: f32, y: f32, z: f32| Spot::At(tray + Vec3::new(0.19 + x, 0.10 + y, z));
            s.pin(0, w, t + 0.35, 0.7 * k, over(0.0, 0.10, 0.0), 0.9, Ease::Soft);
            s.fist(0, side, t + 0.5, 0.4, Some(0.65));
            t += 1.05 * k + 0.5 + 1.2 * c;
            if signs {
                s.pin(0, w, t, 0.25, over(-0.02, 0.0, -0.05), 1.0, Ease::Soft);
                t += 0.27;
                for i in 0..6 { let z = -0.05 + 0.020 * i as f32; s.pin(0, w, t, 0.10, over(-0.02 + if i % 2 == 0 { 0.022 } else { -0.010 }, 0.0, z), 1.0, Ease::Soft); t += s.dice.range(0.10, 0.17); }
                s.sound(t - 0.6, "arm.mill.pen", Spot::At(tray), 0.6, 1.0);
                t += 0.25;
            } else {
                // ---- no. They draw it back, and shut it, and hold it to themselves
                s.pin(0, w, t, 0.35, Spot::At(self.before(0.20 * self.k, if side == 0 { -34.0 } else { 40.0 }, -46.0)), 0.9, Ease::Hit);
                s.fist(0, side, t, 0.2, Some(1.0));
                self.no(t + 0.1, 3);
                t += 1.4 + 0.8 * c;
            }
            s.pin(0, w, t, 0.26, Spot::On(cuff, Vec3::ZERO), 1.0, Ease::Snap);
            s.sound(t + 0.22, "arm.mill.cuff", Spot::On(cuff, Vec3::ZERO), 0.7, 1.0);
            s.cue(t + 0.24, What::Hurt(0.10));
            s.fist(0, side, t + 0.8, 0.3, None);
        } else { t += 1.2 + 1.2 * c; }
        if !signs {
            // ---- it writes something at the foot of it. It is their name
            self.look(t + 0.5, self.eyes());
            s.say(t + 0.4, Voice::Head, "signed");
            self.strikes(s, 3, t + 0.2, 1.0);
            let e = self.types(s, t + 0.35, 0.7, 9.0, 0.6);
            t = t.max(e - 0.5);
        }
        self.comes_out(s, t + 0.3, 0.9 * k, 0.0, Ease::Soft);
        self.lies(s, 4, t + 0.3 + 0.9 * k, false);
        // ---- in triplicate. White: into a drawer. Yellow: up. Pink: one hears where that goes
        self.a.t = self.a.t.max(t);
        self.look(t + 0.4, Spot::On(q.copy[0], Vec3::ZERO));
        self.files(s, 0);
        for i in 1..3 { s.go(q.copy[i], Dof::Size, t, 0.02, 0.0, Ease::Line); }
        let x = self.a.t;
        self.takes_up(s, 1, x - 0.5);
        self.look(x, Spot::On(q.copy[1], Vec3::ZERO));
        self.up_the_tube(s, 1);
        let x = self.a.t;
        self.takes_up(s, 2, x - 0.5);
        self.look(x, Spot::On(q.copy[2], Vec3::ZERO));
        let y = self.a.t;
        self.shines(s, y - 0.3, there([0.05, 1.86, -1.25]), Way::To(Spot::At(there(MOUTH))), 0.8, Ease::Soft);
        let e = self.feeds(s, 2);
        s.say(y + 1.2, Voice::Victim, "pink");
        s.cue(y + 1.0, What::Dread(0.5));
        s.deed(e - 0.3, Deed::Serve(4));
        self.look(e + 0.2, self.eyes());
        self.t = e + 0.2 + 0.6 * c;
        let _ = rig;
    }
}
