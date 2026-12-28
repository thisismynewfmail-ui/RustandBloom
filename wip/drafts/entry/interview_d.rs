impl Interview<'_> {
    /// Who else is at home. They say nobody. Then a drawer comes out of the wall, as long as it has to be, with something in it that they know.
    fn who_else(&mut self, s: &mut Score) {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = self.t;
        // ---- the lamp minds the paper. It is not about them
        self.shines(s, t - 0.6, there([0.22, 1.92, -1.02]), Way::To(Spot::At(there([0.0, 1.30, -0.55]))), 1.0, Ease::Soft);
        t = self.asks(s, t, 3);
        s.say(t, Voice::Head, "else");
        self.turns(s, t, 0.6 * k, self.face());
        t += s.dice.range(1.0, 1.6) * k;
        s.deed(t, Deed::Ask);
        let d = s.dice.range(0.7, 1.1);
        self.look(t - 0.4, self.eyes());
        self.says(s, t, "nobody", d, 0.55);
        // (they have looked away while they said it)
        self.look(t + 0.35, Spot::On(self.d.piece, Vec3::new(-0.6, -2.4, -2.0)));
        self.look(t + 1.3, self.eyes());
        // ---- and the needles go from one edge of the paper to the other
        self.draws(s, t + 0.10, d + 0.7, 21.0, 12.0);
        t += d + 0.5;
        let needles = there([0.86, 1.10, -0.76]);
        self.turns(s, t, 0.5, needles);
        self.look(t + 0.5, Spot::At(needles));
        t += 0.9 * k;
        self.turns(s, t, 0.8 * k, self.face());
        self.shines(s, t, self.before(0.92, 38.0, 20.0), self.on_them(), 1.5, if c > 0.5 { Ease::Stalk } else { Ease::Soft });
        self.look(t + 0.7, self.shade());
        t = self.lamp.t;
        // ---- it does not call them liars. A drawer opens
        let mut what = [0usize, 1, 2, 3];
        for i in (1..4).rev() { let j = s.dice.below(i + 1); what.swap(i, j); }
        let n = 1 + (c * 2.3) as usize;
        let tray = Spot::On(q.end, Vec3::new(0.0, 0.10, 0.16));
        let over = Vec3::new(FAR[0] - 0.22, FAR[1] + 0.62, FAR[2] - COMES - 0.05);
        for (i, w) in what.into_iter().take(n).enumerate() {
            self.lies(s, w, t, true);
            let secs = [1.7f32, 1.0, 1.0][i] * k;
            self.look(t + 0.25, Spot::On(q.end, Vec3::ZERO));
            self.shines(s, t + secs * 0.5, over, Way::To(Spot::At(Vec3::new(FAR[0], FAR[1] + 0.05, FAR[2] - COMES + 0.16))), 0.9, Ease::Soft);
            let e = self.comes_out(s, t, secs, 1.0, if i == 0 { Ease::Stalk } else { Ease::Oil });
            self.look(e - 0.1, tray);
            s.cue(e + 0.2, What::Dread(0.45 + 0.15 * i as f32));
            s.say(e + 0.45, Voice::Victim, if i == 0 { "know" } else { "hers" });
            if i == 0 { self.pulls(s, e + 0.3, 0.8, 0.75); } else { for h in 0..2 { s.fist(0, h, e + 0.2, 0.2, Some(1.0)); s.fist(0, h, e + 1.6, 0.6, Some(0.3)); s.fist(0, h, e + 2.4, 0.1, None); } }
            for l in 0..2 { s.lid(0, l, e + 0.05, 0.12, Some(1.15)); s.lid(0, l, e + 1.3, 0.7, None); }
            t = e + s.dice.range(1.3, 1.9) + 0.9 * c;
            if i + 1 < n {
                // (it goes in again with it. They look after it)
                t = self.comes_out(s, t, 0.7, 0.0, Ease::In);
                self.lies(s, w, t, false);
                s.sound(t, "arm.mill.drawer", Spot::On(q.end, Vec3::ZERO), 0.6, 0.8);
                t += 0.35;
            }
        }
        let last = what[n - 1];
        // ---- where to
        t = self.asks(s, t, 4);
        s.say(t, Voice::Head, "where");
        self.look(t + 0.1, self.eyes());
        t += 0.9 * k;
        s.deed(t, Deed::Ask);
        // ---- they keep their mouth shut. It has time. One finger after another
        let wait = 1.6 + 3.4 * c;
        let mut h = s.hand_at(q.b, t);
        while h.t < t + wait { for v in [0.6f32, 0.15] { s.open(&h, v, 0.11, Ease::Hit); s.wait(&mut h, 0.15); s.sound(h.t, "arm.mill.finger", Spot::At(there([-0.42, 0.96, -0.62])), 0.25, 1.0 + 0.15 * v); } let w = s.dice.range(0.10, 0.55); s.wait(&mut h, w); }
        self.b = h;
        self.look(t + 0.5, tray);
        self.look(t + 1.1 + c, self.shade());
        self.look(t + 1.7 + 2.0 * c, tray);
        if self.wakes { s.smile(0, t, 0.3, Some(-0.7)); s.smile(0, t + wait + 1.0, 0.5, None); }
        t += wait;
        let tells = s.dice.chance(0.30 + 0.30 * c);
        if tells {
            // ---- quietly; and it writes it down at once, and does not look up
            self.look(t, self.eyes());
            self.says(s, t + 0.2, "tell", 1.3, 0.28);
            self.look(t + 1.6, tray);
            t = self.types(s, t + 0.5, 1.5, 10.0, 0.5);
        } else {
            // ---- they have looked at the door. Only just; and it has turned its head to the door as well
            let door = Vec3::new(2.4, 1.6, 2.1);
            self.look(t, Spot::At(door));
            self.look(t + 0.55, self.eyes());
            self.turns(s, t + 0.5, 0.45 * k, door);
            self.shines(s, t + 0.5, Vec3::new(-0.35, 2.25, -0.10), Way::To(Spot::At(door)), 0.8, Ease::Soft);
            self.turns(s, t + 1.7 * k, 0.45 * k, self.face());
            s.say(t + 2.0 * k, Voice::Head, "thanks");
            s.cue(t + 2.0 * k, What::Dread(0.6));
            self.look(t + 1.8 * k, tray);
            self.at_work(s, t + 2.8 * k);
            t = self.types(s, t + 2.9 * k, 1.3, 10.0, 0.5);
        }
        // ---- a yellow one. It is rolled up, put into the brass mouth; and gone
        self.takes_sheet(s, t + 0.15, 1);
        self.comes_out(s, t + 0.9, 1.1, 0.0, Ease::Soft);
        self.lies(s, last, t + 2.0, false);
        self.look(t + 0.3, Spot::On(q.copy[1], Vec3::ZERO));
        let up = self.up_the_tube(s, 1);
        self.look(up - 0.45, Spot::On(q.lid, Vec3::ZERO));
        self.look(up - 0.1, Spot::at([-0.9, 3.8, 1.9]));
        s.sound(up + 0.5, "arm.mill.tube", Spot::at([1.6, 4.6, 2.3]), 0.5, 0.8);
        // ---- and behind the pane somebody puts a coat on
        let out = self.puts_a_coat_on(s, up + 0.9);
        s.say(up + 2.2, Voice::Victim, "coat");
        s.cue(up + 2.4, What::Dread(0.8));
        self.shines(s, up + 0.8, Vec3::new(-0.35, 2.30, -0.30), Way::To(Spot::at([2.5, 1.7, 2.1])), 1.0, Ease::Soft);
        self.pulls(s, up + 3.0, 2.2, 0.95);
        s.deed(up + 1.0, Deed::Serve(1));
        self.look(out - 0.4, self.eyes());
        self.look(out + 0.7, Spot::at([2.5, 1.7, 2.1]));
        if c > 0.5 { self.turns(s, up + 1.2, 0.8, self.face()); self.nods(s, out - 0.6, 9.0); }
        self.t = (out + 0.2 + 0.8 * c).max(self.a.t - 0.4);
    }

    /// A sum, seven figures backwards, a song. For the sum they are given a hand, to count on.
    fn skills(&mut self, s: &mut Score) {
        let (q, c, k, rig) = (self.q, self.c, self.slow, self.rig);
        let mut t = self.t;
        self.shines(s, t - 0.5, self.before(0.95, 36.0, 26.0), self.on_them(), 1.0, Ease::Soft);
        let l = self.lamp.t;
        s.lamp(q.light, l - 0.2, 0.2, 1.15);
        // ---- twice seventeen
        t = self.asks(s, t, 6);
        s.say(t, Voice::Head, "sum");
        self.look(t - 0.1, Spot::On(q.flap[6], Vec3::ZERO));
        self.look(t + 0.9, self.eyes());
        t += 0.8 * k;
        s.deed(t, Deed::Ask);
        let side = s.dice.below(2);
        let (w, cuff) = if side == 0 { (J::WristL, self.d.cuffs[0]) } else { (J::WristR, self.d.cuffs[1]) };
        let free = self.j.has & (if side == 0 { Part::ArmL } else { Part::ArmR }).bit() != 0;
        if free {
            // (a small kindness: one of their hands is let go. They hold it before their eyes, as if they had not seen it for a long time)
            self.d.lets_go(s, w, t);
            s.pin(0, w, t + 0.05, 0.10, Spot::On(cuff, Vec3::ZERO), 0.0, Ease::Out);
            let x = Spot::At(self.before(0.36 * self.k, if side == 0 { -12.0 } else { 20.0 }, -14.0));
            s.pin(0, w, t + 0.35, 0.65 * k, x, 0.85, Ease::Soft);
            let up = Spot::At(self.before(0.34 * self.k, if side == 0 { -10.0 } else { 18.0 }, 2.0));
            self.look(t + 0.5, up);
            let mut u = t + 1.15 * k;
            for i in 0..s.dice.int(3, 5) { s.fist(0, side, u, 0.10, Some(1.0)); s.fist(0, side, u + 0.22, 0.10, Some(0.0)); s.lips(0, u, 0.06, Some(0.35)); s.lips(0, u + 0.14, 0.08, Some(0.0)); u += [0.50, 0.44, 0.55, 0.42, 0.50][i as usize % 5] * (0.8 + 0.4 * c); }
            s.lips(0, u, 0.0, None);
            t = u;
            self.look(t, self.eyes());
            self.says(s, t, "sum", 0.6, 0.6);
            t += 0.75;
            // (one could do a good deal with a hand)
            self.look(t + 0.1, Spot::On(self.d.cuffs[1 - side], Vec3::ZERO));
            let y = Spot::On(self.d.cuffs[1 - side], Vec3::new(if side == 0 { 0.16 } else { -0.16 }, 0.02, -0.06));
            s.pin(0, w, t + 0.1, 0.55 * k, y, 0.8, Ease::Soft);
            let more = 0.25 + 0.7 * c;
            for i in 0..3 { s.fist(0, side, t + 0.7 * k + 0.2 * i as f32, 0.1, Some(if i % 2 == 0 { 1.0 } else { 0.4 })); }
            t += 0.65 * k + more;
            // and it goes back to where it was, faster than they can think of it
            s.pin(0, w, t, 0.26, Spot::On(cuff, Vec3::ZERO), 1.0, Ease::Snap);
            s.sound(t + 0.22, "arm.mill.cuff", Spot::On(cuff, Vec3::ZERO), 0.7, 1.0);
            s.cue(t + 0.24, What::Hurt(0.12));
            s.fist(0, side, t + 0.26, 0.05, Some(0.0));
            s.fist(0, side, t + 0.8, 0.3, None);
            self.look(t + 0.2, Spot::On(cuff, Vec3::ZERO));
            self.look(t + 1.0, self.eyes());
        } else {
            // (it has let go of a hand that is not there)
            self.d.lets_go(s, w, t);
            self.look(t + 0.5, Spot::On(cuff, Vec3::ZERO));
            self.look(t + 1.5, self.eyes());
            self.says(s, t + 1.9, "sum", 0.6, 0.6);
            t += 2.7;
        }
        t = self.types(s, t + 0.25, 0.28, 8.0, 0.55);
        // ---- seven figures. The beads count along; and back
        t = self.asks(s, t + 0.25, 7);
        s.say(t, Voice::Head, "figures");
        self.look(t, Spot::On(q.flap[7], Vec3::ZERO));
        t += 0.9 * k;
        let rounds = 1 + (c * 1.9 + s.dice.unit() * 0.5) as usize;
        for r in 0..rounds {
            for i in 0..7 { self.bead(s, 1 + i, t, true); self.strikes(s, s.dice.clone().below(BARS), t, 1.0); s.sound(t + 0.04, "arm.mill.type", Spot::On(q.carriage, Vec3::ZERO), 0.5, 0.9 + 0.03 * ((i * 5) % 7) as f32); let v = s.dice.range(0.24, 0.32); s.dice.below(3); t += v; }
            self.look(t - 0.6, self.eyes());
            t += 0.35;
            if r == 0 { s.deed(t, Deed::Ask); s.say(t, Voice::Victim, "figures"); }
            let last = r + 1 == rounds;
            let gets = if last { if c < 0.4 { s.dice.int(4, 7) } else { 7 } } else { s.dice.int(2, 4) };
            // (they look at nothing at all while they do it)
            self.look(t + 0.2, Spot::At(self.before(1.2, 10.0, 34.0)));
            for i in 0..gets { let v = 0.34 + 0.05 * i as f32 + 0.22 * r as f32; s.lips(0, t, 0.06, Some(0.7)); s.lips(0, t + 0.15, 0.08, Some(0.0)); self.bead(s, 7 - i as usize, t + 0.12, false); s.go(q.needle[(i % 3) as usize], Dof::RY, t, 0.05, 9.0, Ease::Hit); s.go(q.needle[(i % 3) as usize], Dof::RY, t + 0.06, 0.12, 0.0, Ease::Soft); t += v; }
            s.lips(0, t, 0.0, None);
            if gets < 7 {
                // ---- they have lost it. Nobody says anything
                self.look(t + 0.1, self.eyes());
                for h in 0..2 { s.fist(0, h, t, 0.25, Some(0.9)); s.fist(0, h, t + 1.4, 0.4, None); }
                t += 0.9 + 1.3 * c;
                if !last { for i in 0..7 { self.bead(s, 1 + i, t, false); } s.sound(t, "arm.mill.snick", Spot::On(q.flap[7], Vec3::ZERO), 0.5, 0.8); s.say(t + 0.1, Voice::Head, "again"); t += 0.7; }
                else { for i in 0..7 { if s.now(q.bead[1 + i], Dof::Size, t) > -0.5 { self.bead(s, 1 + i, t + 0.03 * i as f32, false); } } }
            }
        }
        t = self.types(s, t + 0.2, 0.7, 10.0, 0.5);
        // ---- a song
        t = self.asks(s, t + 0.2, 8);
        s.say(t + 0.05, Voice::Head, "song");
        self.look(t, Spot::On(q.flap[8], Vec3::ZERO));
        self.look(t + 1.0, self.eyes());
        s.deed(t + 0.8 * k, Deed::Ask);
        // its hands lie down in one another, the lamp steps back
        for (n, x) in [(q.a, 1.0f32), (q.b, -1.0)] {
            let mut h = s.hand_at(n, (t + 0.5).max(if n == q.a { self.a.t } else { self.b.t }));
            s.point(&h, self.way([-x * 0.9, -0.35, -0.25]), 0.7);
            s.open(&h, 0.35, 0.5, Ease::Soft);
            s.to(&mut h, Spot::At(there([x * 0.075, 1.055 + 0.02 * x, -0.80])), 1.0, Ease::Soft);
            s.open(&h, 0.08, 0.4, Ease::Soft);
            if n == q.a { self.a = h } else { self.b = h }
        }
        self.shines(s, t + 0.6, self.before(1.25, 52.0, 24.0), self.on_them(), 1.6, Ease::Soft);
        s.lamp(q.light, t + 0.6, 1.4, 0.72);
        t += (1.5 + 1.2 * c) * k;
        let long = s.dice.range(6.2, 8.0) + 3.0 * c;
        let from = t;
        s.say(from, Voice::Victim, "song");
        s.hum_to(from + 0.2, long - 0.2, "arm.on.mill.song", Spot::Limb(J::Neck, Vec3::new(0.0, 0.2, -0.2)), [0.35, 0.6], [1.02, 1.0]);
        let beat = s.dice.range(0.50, 0.62);
        let mut u = from + 0.2;
        let mut i = 0;
        while u < from + long - 0.2 { let v = s.dice.range(0.4, 0.95) * if i % 8 == 7 { 0.15 } else { 1.0 }; s.lips(0, u, 0.12, Some(v)); s.lips(0, u + beat * 0.62, 0.12, Some(v * 0.35)); u += beat; i += 1; }
        // (first as one sings before somebody. Then as one sings)
        self.look(from + 1.2, Spot::At(self.before(1.6, 60.0, 6.0)));
        self.look(from + 3.4, Spot::At(self.before(1.6, 30.0, 22.0)));
        for e in 0..2 { s.lid(0, e, from + 2.6, 0.9, Some(0.18)); }
        for h in 0..2 { s.fist(0, h, from + 1.4, 1.0, Some(0.15)); }
        s.fight(0, from + 0.6, 1.0, 0.0);
        // ---- it listens; everything does. All the drawers open by a finger's breadth, those nearest to them first
        let mut near: Vec<(usize, f32)> = (0..13).map(|n| (n, cell(OPENS[n][0], OPENS[n][1]).distance(Vec3::new(ASIDE, 2.1, WALL[2])))).collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (i, (n, _)) in near.iter().enumerate() { let v = s.dice.range(0.07, 0.15); s.go(q.drawer[*n], Dof::Z, from + 1.0 + 0.24 * i as f32, 1.3, -v, Ease::Soft); }
        self.turns(s, from + 0.8, 1.2, self.face() + Vec3::Y * 0.10);
        let mut u = from + 1.6;
        let mut x = 1.0;
        while u < from + long - 1.0 { u = s.go(q.registrar, Dof::RZ, u, beat * 4.0, 7.0 * x, Ease::Soft); x = -x; }
        self.draws(s, from + 0.6, long - 0.8, 5.0, 1.0 / beat);
        s.go(q.shade, Dof::RZ, from + 1.8, 1.4, 9.0, Ease::Soft);
        s.go(q.shade, Dof::Y, from + 1.8, 1.4, SITS + 0.07, Ease::Soft);
        // ---- and in the middle of a line it has heard enough
        t = from + long;
        s.sound(t, "arm.mill.home", Spot::On(q.carriage, Vec3::ZERO), 0.8, 1.0);
        s.lips(0, t, 0.05, Some(0.0));
        s.lips(0, t + 1.2, 0.0, None);
        for n in 0..13 { s.go(q.drawer[n], Dof::Z, t + 0.02, 0.09, 0.0, Ease::Hit); }
        s.sound(t + 0.09, "arm.mill.drawer", Spot::On(q.drawer[6], Vec3::ZERO), 1.0, 0.7);
        s.sound(t + 0.10, "arm.mill.slot", Spot::On(q.drawer[2], Vec3::ZERO), 0.9, 0.6);
        s.cue(t + 0.10, What::Jolt(0.22));
        s.cue(t + 0.12, What::Dread(0.4));
        s.go(q.registrar, Dof::RZ, t, 0.12, 0.0, Ease::Hit);
        self.at_work(s, t + 0.05);
        s.go(q.shade, Dof::RZ, t, 0.2, 0.0, Ease::Hit);
        s.go(q.shade, Dof::Y, t, 0.3, SITS, Ease::Hit);
        for e in 0..2 { s.lid(0, e, t + 0.03, 0.05, Some(1.2)); s.lid(0, e, t + 0.9, 0.5, None); }
        for h in 0..2 { s.fist(0, h, t, 0.06, Some(1.0)); s.fist(0, h, t + 1.0, 0.4, None); }
        s.fight(0, t, 0.06, 0.6);
        s.fight(0, t + 0.5, 0.6, 0.1);
        self.look(t + 0.05, self.eyes());
        s.lamp(q.light, t, 0.05, 1.3);
        s.say(t + 0.7, Voice::Head, "enough");
        for h in [&mut self.a, &mut self.b] { h.t = h.t.max(t + 0.1); }
        let (mut a, mut b) = (self.a, self.b);
        s.home(&mut a, 0.4);
        s.home(&mut b, 0.4);
        (self.a, self.b) = (a, b);
        t = self.types(s, t + 0.8 + 0.5 * c, 0.42, 9.0, 0.6);
        s.deed(t + 0.2, Deed::Serve(2));
        self.takes_sheet(s, t + 0.2, 0);
        self.t = (self.files(s, 0) + 0.2).max(t);
        let _ = rig;
    }
}
