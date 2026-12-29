
    /// *Hold it up to the light.* For a stitch: a needle between finger and thumb. In the end it takes a stitch by itself.
    fn pinch(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = { let m = self.meant(); self.arms(s, &m[..1], Share::Hand, 0.0) };
        let a = v[0];
        s.work = Some(a.n);
        self.off_the_belt(s, &v);
        let sg = a.sign();
        // ---- the needle is held up to her
        let (needle_, g) = (self.id("sewing"), held([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]));
        s.fetches(rig, &mut self.l, needle_, g, made_at(rig, needle_), self.b(1.4), 1.6, "arm.mill.glint");
        let wr = V(0.05, 1.000, -0.09 * sg);
        let up = V(0.94, -0.34, 0.0).normalize();
        let palm = V(0.0, 0.0, 1.0) * sg;
        let h = turned(a.side, wr, up, palm);
        // (between the ends of her fingers and her thumb, pointing on the way they do)
        let pinched = Affine3A::from_translation(self.q.at) * h * Affine3A::from_rotation_translation(Quat::from_rotation_z(-sg * 0.45), V(-0.062 * k * sg, -0.115 * k, -0.018 * k));
        s.carries(rig, &mut self.l, held([0.0, 0.050, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), Affine3A::from_translation(self.on(V(-0.14, 1.16, 0.0))) * Affine3A::from_rotation_z(0.5), self.b(3.6), 1.6, Ease::Soft, [0.0, 0.1, 0.0]);
        let ask = self.asks_her(s, 4.0, 12.0, ["to the light", "to the light, again", "to the light, last"]);
        s.sees(0, self.b(3.0), Some(Spot::On(needle_, Vec3::ZERO)));
        let long = if ask.helped || ask.nobody { 1.6 } else { 1.1 };
        if ask.helped || ask.nobody { self.helps(s, &a, ask.t, long); }
        for (j, d) in [(WRIST, -10.0), (FINGERS, 30.0), (THUMB, 20.0)] { s.bends(a.limb, j, ask.t, 0.6, Some(d), Ease::Soft); }
        self.goes_to(s, &a, ask.t, long, wr, up, palm, Ease::Soft, [0.0, 0.05, 0.0]);
        self.wrist_is(&a, wr, up, palm);
        let there = ask.t + long;
        let (tip, way, roll) = crate::phrases::tool_for(rig, self.l.arm, g, pinched * Affine3A::from_rotation_z(sg * 0.2));
        let _ = roll;
        s.point(&self.l, Way::Dir(way), 0.8);
        s.by(&mut self.l, there + 0.25, 0.7, Spot::At(tip), Ease::Soft, [0.0; 3]);
        s.shuts(a.limb, there + 0.1, 0.35, 48.0, 46.0, Ease::Soft);
        s.bends(a.limb, WRIST, there + 0.3, 0.6, Some(-35.0), Ease::Soft);
        let (o, q) = (V(-0.062 * k * sg, -0.115 * k, -0.018 * k), Quat::from_rotation_z(-sg * 0.45));
        // (in the hand, not on the arm: it goes with whatever the wrist does)
        let in_hand = |s: &mut Score, w: &Work, t: f32, deg: f32, thing: bool| if thing || a.loose { let f = Quat::from_rotation_z((-sg * deg).to_radians()); s.rides(rig, needle_, t, 0.04, Spot::Thing(a.n, f * o), f * q, Ease::Soft, [0.0; 3]); let _ = w; } else { s.rides(rig, needle_, t, 0.08, Spot::Limb(a.wrist(), o), q, Ease::Soft, [0.0; 3]); };
        in_hand(s, self, there + 0.35, -10.0, false);
        s.sound(there + 0.4, "arm.mill.glint", self.q.on(wr.into()), 0.4, 1.2);
        s.open(&self.l, 0.8, 0.2, Ease::Out);
        self.l.t = self.l.t.max(there + 0.5);
        s.by(&mut self.l, there + 1.3, 0.7, Spot::At(self.on(V(-0.40, 1.65, 0.45))), Ease::Out, [0.0; 3]);
        self.kilos(s, there + 0.4, 0.3, 2.0);
        if !ask.nobody { s.say(there + 0.9, Voice::Victim, "threads it"); }
        // ---- a thread is drawn through it, three pulls, to see whether it holds
        let from = ((there + 1.0 - self.t0) / beats(1.0)).ceil().max(10.0);
        let eye = self.on(wr + V(-0.10, 0.06, 0.02));
        s.point(&self.r, Way::Dir(V(-0.45, -0.80, -0.40).normalize()), 0.8);
        s.open(&self.r, 0.15, 0.3, Ease::Soft);
        s.by(&mut self.r, self.b(from), 1.2, Spot::At(eye + V(0.02, 0.10, 0.06)), Ease::Soft, [0.0, 0.2, 0.0]);
        for l in 0..6 { s.shown(self.id(&format!("thread.{l}")), self.b(from) - 0.05, 0.10, true); }
        for i in 0..3 {
            let t = self.b(from + 1.0 + i as f32);
            s.by(&mut self.r, t, 0.4, Spot::At(eye + V(0.22 + 0.05 * i as f32, 0.26 + 0.03 * i as f32, 0.10)), if i == 2 { Ease::Hit } else { Ease::Snap }, [0.0; 3]);
            s.sound(t, "arm.mill.thread", Spot::At(eye), 0.45, 0.9 + 0.12 * i as f32);
            self.kilos(s, t, 0.12, 3.0 + 1.5 * i as f32);
            s.wait(&mut self.r, 0.15);
            s.by(&mut self.r, t + 0.7, 0.4, Spot::At(eye + V(0.04, 0.11, 0.06)), Ease::Soft, [0.0; 3]);
        }
        s.say(self.b(from + 3.4), Voice::Head, "it holds");
        let last = self.b(from + 4.0);
        for l in 0..6 { s.shown(self.id(&format!("thread.{l}")), last, 0.15, false); }
        // ---- pinned
        let blow = self.b(21.0);
        let face = Affine3A::from_translation(self.on(wr + V(-0.02, 0.040 * k, 0.0)));
        self.strikes(s, self.b(18.0), blow, face, None, &a, Some(-35.0));
        s.say(blow + 1.0, Voice::Head, "keep it so");
        // ---- the leads, two of them, at the forearm
        let cut = self.b(24.0);
        self.takes_snips(s, self.b(22.6) + 0.55);
        if !a.loose {
            let (seam, _) = self.seam(&a, wr);
            s.point(&self.l, Way::Dir(V(0.30, -0.85, -0.42).normalize()), 0.8);
            s.by(&mut self.l, self.b(23.0), 1.4, Spot::limb(a.wrist(), [0.0, 0.05 * k, 0.0]), Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(&self.l, 0.1, 0.2, Ease::Hit);
            self.bites(s, cut, beats(0.4), 0, 0, self.q.on((seam + V(0.0, 0.02, 0.0)).into()));
            s.deed(cut + 0.02, Deed::Off(a.part, a.n));
            s.shown(self.id("end.b0"), cut, 0.05, true);
            s.rides(rig, self.id("end.b0"), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * 0.115 * k), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        }
        let gone = Arm { loose: true, ..a };
        in_hand(s, self, cut, -35.0, true);
        for i in 0..5 { let b = self.id(&format!("pin{i}")); self.stays(s, b, cut, face * Affine3A::from_translation(V(0.0, 0.004, -0.036 + 0.018 * i as f32)), &gone, None); }
        if !ask.nobody { s.say(cut + 0.4, Voice::Victim, "off"); s.sees(0, cut + 0.1, Some(Spot::thing(a.n))); }
        // ---- it is stood on the cloth; and takes a stitch by itself
        let stands = self.rests_at(&a);
        self.lay(s, &gone, cut + 0.25, beats(1.5), stands, Ease::Soft, [0.0, 0.08, 0.0]);
        s.wait(&mut self.l, 0.2);
        s.by(&mut self.l, cut + 0.25 + beats(1.5), beats(1.5), Spot::Thing(a.n, V(0.0, 0.05 * k, 0.0)), Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        s.by(&mut self.l, self.b(26.6), 0.6, Spot::At(self.on(V(-0.45, 1.50, 0.45))), Ease::Out, [0.0; 3]);
        self.snips_back(s, self.b(26.0));
        for (i, n) in [27.0f32, 28.5, 29.5, 30.2].into_iter().enumerate() {
            let t = self.b(n);
            let step = Affine3A::from_translation(V(-0.022 * i as f32, 0.0, 0.010 * i as f32));
            self.lay(s, &gone, t - 0.22, 0.22, step * Affine3A::from_translation(V(0.0, -0.030, 0.0)) * stands, if i == 0 { Ease::Hit } else { Ease::Snap }, [0.0; 3]);
            for (u, long, deg) in [(t - 0.20, 0.20, -8.0f32), (t + 0.10, 0.35, -35.0)] { s.bends(a.limb, WRIST, u, long, Some(deg), Ease::Soft); in_hand(s, self, u + long * 0.5, deg, true); }
            self.lay(s, &gone, t + 0.10, 0.32, Affine3A::from_translation(V(-0.022, 0.0, 0.010)) * step * stands, Ease::Soft, [0.0, 0.03, 0.0]);
            s.sound(t, "arm.mill.needle", self.q.on([-0.17, 0.80, 0.0]), 0.5, 1.0 + 0.05 * i as f32);
            s.sound(t + 0.25, "arm.mill.thread", self.q.on([-0.17, 0.85, 0.0]), 0.25, 1.3);
        }
        if !ask.nobody { s.say(self.b(27.5), Voice::Victim, "it goes on"); s.cue(self.b(27.2), What::Dread(0.4)); }
        let end = self.b(31.0);
        self.lay(s, &gone, end - 0.3, 0.25, stands, Ease::Soft, [0.0; 3]);
        self.made(s, end, &[a.n]);
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4", "sewing"] { self.given(s, self.id(b), end + 0.05); }
        s.shown(self.id("end.b0"), end + 0.05, 0.05, false);
        self.bows(s, self.b(22.0), 1.2, V(0.28, 1.86, -0.10), self.on(wr), 1.0);
        self.bows(s, self.b(26.4), 1.0, V(0.16, 1.74, -0.16), self.on(V(-0.17, 0.85, 0.0)), 1.1);
        end
    }

    /// *Open. Shut. Open.* For hands that stay on whoever it is: what they are to hold is laid in them, and they do it three times to the word. The third time nobody has said it.
    fn bolt(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v: Vec<Arm> = { let m = self.meant(); let m: Vec<usize> = m.into_iter().filter(|i| self.q.arms[*i]).collect(); m.into_iter().map(|side| Arm { side, part: [Part::ArmL, Part::ArmR][side], limb: Limb::On(0, side), n: 0, loose: false, share: Share::All }).collect() };
        // (whoever has no hands has nothing to learn here)
        if v.is_empty() { return self.looks_on(s); }
        let what = match ware(self.kind) { "wireless" => "knob", "burden" => "hasp", "orderly" => "cup", _ => "toggle" };
        let a = v[0];
        let sg = a.sign();
        let wr = V(0.06, 0.835, -0.09 * sg);
        let ask = self.asks_her(s, 1.0, 5.0, ["your hand", "your hand, again", "your hand, last"]);
        for b in &v {
            let w = V(wr.x, wr.y, wr.z * b.sign() * sg);
            if ask.helped && b.side == a.side { self.helps(s, b, ask.t, 1.0); }
            self.goes_to(s, b, ask.t, 1.0, w, Vec3::X, Vec3::Y, Ease::Soft, [0.0, 0.06, 0.0]);
            self.wrist_is(b, w, Vec3::X, Vec3::Y);
            for (j, d) in [(WRIST, 0.0), (FINGERS, 10.0), (THUMB, 6.0)] { s.bends(b.limb, j, ask.t, 0.7, Some(d), Ease::Soft); }
        }
        if ask.helped { s.open(&self.r, 1.0, 0.2, Ease::Out); s.home(&mut self.r, 1.0); }
        // ---- the thing is laid in it
        let b = self.id(what);
        let (g, seat, turn) = match what {
            // (how it is taken up; where in the palm it is, from the wrist as the arm has it; how it lies there)
            "knob" => (held([0.0, -0.040, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.070 * k * sg, -0.090 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg)),
            "cup" => (held([0.063, 0.004, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]), V(-0.062 * k * sg, -0.088 * k, 0.0), Quat::from_rotation_x(PI * 0.5)),
            "hasp" => (held([0.0, -0.020, -0.018], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.050 * k * sg, -0.088 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg)),
            _ => (held([0.0, 0.090, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]), V(-0.042 * k * sg, -0.084 * k, 0.0), Quat::from_rotation_z(PI * 0.5 * sg) * Quat::from_rotation_y(PI * 0.5)),
        };
        let w = Affine3A::from_translation(self.q.at) * WHERE.with(|q| q.get()[a.side]);
        let in_palm = w * Affine3A::from_rotation_translation(turn, seat);
        s.fetches(rig, &mut self.l, b, g, made_at(rig, b), self.b(2.8), 1.7, "arm.mill.take");
        s.carries(rig, &mut self.l, g, Affine3A::from_translation(V(-0.02, 0.24, 0.06)) * in_palm, self.b(4.8), 1.5, Ease::Soft, [0.0, 0.1, 0.0]);
        s.carries(rig, &mut self.l, g, in_palm, self.b(6.0), 0.8, Ease::Oil, [0.0; 3]);
        s.sound(self.b(6.0), "arm.mill.set", self.q.on(wr.into()), 0.4, 1.0);
        let (spot, q) = (Spot::Limb(a.wrist(), seat), turn);
        s.rides(rig, b, self.b(6.2), 0.06, spot, q, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        self.l.t = self.l.t.max(self.b(6.4));
        s.by(&mut self.l, self.b(7.4), 0.8, Spot::At(self.on(V(-0.48, 1.60, 0.45))), Ease::Out, [0.0; 3]);
        // ---- open, shut, open. Open, shut, open. And open, shut, open
        let shut = match what { "cup" => 44.0, "knob" => 46.0, _ => 70.0 };
        for (i, n) in [8.0f32, 10.0, 12.0, 16.0, 18.0, 20.0, 24.0, 26.0, 28.0].into_iter().enumerate() {
            let t = self.b(n);
            let opens = i % 3 != 1;
            let nobody_says = i >= 6;
            if !nobody_says { s.say(t - 0.15, Voice::Head, if opens { "open" } else { "shut" }); if self.house == 1 { s.sound(t - 0.1, "arm.mill.tap3", self.q.on([-0.2, 0.8, 0.1]), 0.35, if opens { 1.2 } else { 0.9 }); } }
            // (the first time it is she who does it, a little late; the second time it is quicker than she is; the third time she only looks)
            let late = [0.45, 0.45, 0.40, 0.16, 0.10, 0.06, 0.0, 0.0, 0.0][i];
            for b in &v {
                let d = if b.side != a.side { 0.10 } else { 0.0 };
                s.shuts(b.limb, t + late + d, if nobody_says { 0.22 } else { 0.40 }, if opens { 6.0 } else { shut }, if opens { 3.0 } else { shut * 0.62 }, if nobody_says { Ease::Snap } else { Ease::Soft });
            }
            s.sound(t + late + 0.2, if opens { "arm.mill.finger" } else { "arm.mill.grasp" }, self.q.on(wr.into()), if nobody_says { 0.5 } else { 0.3 }, 1.1);
            self.kilos(s, t + late + 0.1, 0.25, if opens { 0.0 } else { 7.0 + i as f32 });
            if what == "hasp" { s.go(self.id("hasp.leaf"), Dof::RX, t + late + 0.15, 0.2, if opens { -70.0 } else { 0.0 }, Ease::Snap); }
            if what == "knob" && nobody_says { s.bends(a.limb, WRIST, t + 0.3, 0.3, Some(if opens { 0.0 } else { 14.0 }), Ease::Soft); }
        }
        s.say(self.b(13.4), Voice::Head, "good");
        if !ask.nobody {
            s.sees(0, self.b(6.4), Some(Spot::On(b, Vec3::ZERO)));
            s.say(self.b(21.4), Voice::Victim, "quicker than me");
            s.sees(0, self.b(23.0), Some(Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2))));
            s.sees(0, self.b(24.3), Some(Spot::limb(a.wrist(), [0.0, -0.08, 0.0])));
            s.say(self.b(27.0), Voice::Victim, "nobody said it");
            s.cue(self.b(26.2), What::Dread(0.5));
            for e in 0..2 { s.lid(0, e, self.b(26.1), 0.2, Some(1.2)); s.lid(0, e, self.b(29.0), 0.4, None); }
        }
        self.bows(s, self.b(22.8), 1.2, V(0.26, 1.80, -0.14), self.on(wr), 1.0);
        self.bows(s, self.b(28.6), 0.9, V(0.24, 1.86, -0.12), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        // ---- a cuff, and four screws. The leads stay on: these hands go with her
        let c = self.id("cuff0");
        let cg = held([-0.052, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        s.fetches(rig, &mut self.r, c, cg, made_at(rig, c), self.b(28.4), 1.4, "arm.mill.clip");
        let at = self.on(wr + V(0.040 * k, 0.0, 0.0));
        let x = |d: f32| stood(at + Vec3::Y * d, Vec3::X, DOWN);
        s.carries(rig, &mut self.r, cg, x(0.14), self.b(29.4), 0.9, Ease::Soft, [0.0, 0.1, 0.0]);
        s.carries(rig, &mut self.r, cg, x(0.0), self.b(29.8), 0.3, Ease::Oil, [0.0; 3]);
        self.stays(s, c, self.b(29.85), x(0.0), &Arm { share: Share::Hand, ..a }, Some(0.0));
        s.go(self.id("cuff0.jaw"), Dof::RY, self.b(29.9), 0.16, 0.0, Ease::Hit);
        s.sound(self.b(30.0), "arm.mill.cuff", Spot::At(at), 0.7, 1.05);
        for (i, n) in [30.0f32, 31.4, 32.6, 34.0].into_iter().enumerate() {
            let t = self.b(n);
            let p = Spot::At(at + V(if i % 2 == 0 { -0.02 } else { 0.02 }, 0.060, if i < 2 { -0.014 } else { 0.014 }));
            s.by(&mut self.r, t - 0.05, 0.35, p, Ease::Hit, [0.0, 0.03, 0.0]);
            let roll = s.rolls(self.r.arm);
            for q in 0..2 { s.roll(&Hand { arm: self.r.arm, t: t + 0.42 * q as f32 }, roll + 70.0, 0.24, Ease::Snap); s.roll(&Hand { arm: self.r.arm, t: t + 0.42 * q as f32 + 0.25 }, roll, 0.16, Ease::Soft); s.sound(t + 0.42 * q as f32, "arm.mill.screw", p, 0.55, 1.0 + 0.05 * i as f32); }
            s.cue(t, What::Hurt(0.25));
            s.wait(&mut self.r, 0.8);
        }
        s.open(&self.r, 1.0, 0.2, Ease::Out);
        // ---- what it held is taken out of it again; and it goes on
        s.point(&self.l, Way::Dir(V(0.0, -1.0, 0.0)), 0.7);
        s.open(&self.l, 1.0, 0.3, Ease::Out);
        s.carries(rig, &mut self.l, g, Affine3A::from_translation(Vec3::Y * 0.12) * in_palm, self.b(34.2), 1.0, Ease::Soft, [0.0; 3]);
        s.carries(rig, &mut self.l, g, in_palm, self.b(34.8), 0.4, Ease::Oil, [0.0; 3]);
        s.holds(rig, self.l.arm, b, g, self.b(34.9));
        s.open(&self.l, 0.12, 0.15, Ease::Hit);
        s.puts_back(rig, &mut self.l, b, g, made_at(rig, b), self.b(37.0), 1.7, "arm.mill.set");
        for (i, n) in [35.4f32, 36.2, 37.0, 37.8].into_iter().enumerate() { for q in &v { s.shuts(q.limb, self.b(n), 0.25, if i % 2 == 0 { shut } else { 6.0 }, if i % 2 == 0 { shut * 0.6 } else { 3.0 }, Ease::Snap); } s.sound(self.b(n) + 0.1, "arm.mill.finger", self.q.on(wr.into()), 0.35, 1.0); }
        if !ask.nobody { s.say(self.b(36.4), Voice::Victim, "it goes on"); }
        let end = self.b(37.8);
        s.deed(end + 0.03, Deed::Serve(self.stop()));
        self.given(s, c, end + 0.10);
        s.go(self.id("cuff0.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        end + 0.3
    }

    /// *Would you mind the draught.* For a lantern: her two hands come round a candle, as anybody's would; and are kept so.
    fn shelter(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = self.arms(s, &[1, 0], Share::Hand, 0.0);
        s.work = Some(v[0].n);
        self.off_the_belt(s, &v);
        let c = V(-0.17, 0.787, 0.0);
        // ---- a candle is set before her, alight
        let (candle, flame) = (self.id("candle"), self.id("flame"));
        let cg = held([0.0, 0.036, 0.120], [0.0, -0.62, -0.78], [-1.0, 0.0, 0.0]);
        let start = if v[0].loose { self.b(1.4) } else { beats(5.4) };
        s.fetches(rig, &mut self.l, candle, cg, made_at(rig, candle), start, 1.4, "arm.mill.take");
        s.shown(flame, start + 0.3, 0.2, true);
        s.sound(start + 0.3, "arm.mill.strike", Spot::On(candle, Vec3::ZERO), 0.5, 1.3);
        s.carries(rig, &mut self.l, cg, Affine3A::from_translation(self.on(c + V(0.0, 0.20, 0.06))), self.b(1.2).max(start + 1.4), 1.5, Ease::Soft, [0.1, 0.1, 0.0]);
        let set = self.b(2.2).max(start + 1.9);
        s.carries(rig, &mut self.l, cg, Affine3A::from_translation(self.on(c)), set, 0.5, Ease::Oil, [0.0; 3]);
        s.rides(rig, candle, set, 0.05, Spot::On(self.q.root, c), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(set, "arm.mill.set", self.q.on(c.into()), 0.4, 1.1);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        s.wait(&mut self.l, 0.1);
        s.sees(0, set - 0.6, Some(Spot::On(flame, Vec3::ZERO)));
        // ---- and a bellows breathes on it, from behind
        let (bel, bag, lid) = (self.id("bellows"), self.id("bellows.bag"), self.id("bellows.lid"));
        let bg = held([0.0, 0.092, 0.088], [0.0, -0.80, -0.60], [-1.0, 0.0, 0.0]);
        s.fetches(rig, &mut self.l, bel, bg, made_at(rig, bel), self.b(3.8), 1.2, "arm.mill.take");
        let blows = Affine3A::from_translation(self.on(c + V(-0.06, 0.155, 0.36))) * Affine3A::from_rotation_y(-0.16);
        s.carries(rig, &mut self.l, bg, blows, self.b(5.0), 1.2, Ease::Soft, [0.0, 0.1, 0.0]);
        for b in [bag, lid] { s.mine(b); }
        let hub = Spot::On(flame, Vec3::ZERO);
        let puff = |s: &mut Score, t: f32, much: f32| {
            s.go(bag, Dof::Long, t - 0.55, 0.5, 0.45, Ease::Soft);
            s.go(lid, Dof::Y, t - 0.55, 0.5, 0.032, Ease::Soft);
            s.go(bag, Dof::Long, t, 0.45, -0.25 * much, Ease::Out);
            s.go(lid, Dof::Y, t, 0.45, -0.018 * much, Ease::Out);
            s.sound(t, "arm.mill.breath", Spot::On(bel, Vec3::ZERO), 0.35 + 0.3 * much, 1.1);
        };
        // (it leans away from it, and grows small, and comes up again; and once there are hands round it, it stands)
        let ask_from = 6.0;
        let mut n = 5.0;
        while n < 26.0 {
            let t = self.b(n);
            let much = s.dice.range(0.55, 0.95);
            puff(s, t, much);
            n += if n < 12.0 { 2.0 } else { 3.0 };
        }
        let ask = self.asks_her(s, ask_from, 17.5, ["the draught", "the draught, again", "the draught, last"]);
        let mut t = self.b(5.0);
        while t < self.b(26.0) {
            let calm = ((t - ask.t - 0.8) / 1.0).clamp(0.0, 1.0);
            let much = (1.0 - 0.85 * calm) * s.dice.range(0.6, 1.0);
            s.go(flame, Dof::RX, t + 0.10, 0.16, -46.0 * much, Ease::Out);
            s.go(flame, Dof::Size, t + 0.10, 0.16, -0.40 * much, Ease::Out);
            s.go(flame, Dof::RX, t + 0.45, 0.4, 8.0 * much, Ease::Soft);
            s.go(flame, Dof::Size, t + 0.45, 0.4, 0.06, Ease::Soft);
            t += beats(if t < self.b(12.0) { 2.0 } else { 3.0 });
        }
        // ---- her hands come over the table and round it, heel to heel. Nobody has told them how
        let at = |a: &Arm, open: f32| c + V(0.105 * k, 0.090 + 0.012 * k, (0.052 * k + open) * -a.sign());
        let palm = |a: &Arm| V(0.0, 0.0, 1.0) * a.sign();
        for (i, a) in v.iter().enumerate() {
            let t = ask.t + 0.22 * i as f32;
            let long = if ask.helped || ask.nobody { 1.5 } else { 1.05 };
            if ask.helped || ask.nobody { self.helps(s, a, t, long); }
            for (j, d) in [(WRIST, 8.0), (FINGERS, 16.0), (THUMB, 10.0)] { s.bends(a.limb, j, t, 0.6, Some(d), Ease::Soft); }
            self.goes_to(s, a, t, long * 0.75, at(a, 0.09), Vec3::X, palm(a), Ease::Soft, [0.0, 0.07, 0.0]);
            self.goes_to(s, a, t + long * 0.75, long * 0.5, at(a, 0.0), Vec3::X, palm(a), Ease::Soft, [0.0; 3]);
            self.wrist_is(a, at(a, 0.0), Vec3::X, palm(a));
            s.bends(a.limb, FINGERS, t + long, 0.6, Some(38.0), Ease::Soft);
            s.bends(a.limb, THUMB, t + long, 0.6, Some(20.0), Ease::Soft);
        }
        if ask.helped || ask.nobody { let t = ask.t + 2.3; s.open(&self.r, 1.0, 0.2, Ease::Out); s.by(&mut self.r, t + 0.5, 0.6, Spot::At(self.on(V(0.62, 1.6, 0.45))), Ease::Out, [0.0; 3]); }
        s.say(ask.t + 2.6, Voice::Head, "how kind");
        if !ask.nobody { s.say(ask.t + 3.6, Voice::Victim, "warm"); }
        self.kilos(s, ask.t + 1.6, 0.6, 3.0);
        // ---- five pins, through the heels, one a beat: the hand at the fire has the pad there, and puts one finger down after the other
        let (pad, pg) = (self.id("pad"), bar(0.135));
        let lead = v[0];
        let face = Affine3A::from_translation(self.on(c + V(0.105 * k, 0.090 + 0.060 * k, 0.0)));
        s.fetches(rig, &mut self.r, pad, pg, made_at(rig, pad), self.b(18.2).max(ask.t + 3.4), 1.3, "arm.mill.take");
        s.carries(rig, &mut self.r, pg, Affine3A::from_translation(Vec3::Y * 0.34) * face, self.b(19.6).max(ask.t + 4.6), 1.3, Ease::Soft, [0.0, 0.1, 0.0]);
        s.carries(rig, &mut self.r, pg, Affine3A::from_translation(Vec3::Y * 0.085) * face, self.b(20.6).max(ask.t + 5.2), 0.6, Ease::Stalk, [0.0; 3]);
        let mut order = [0usize, 1, 2, 3, 4];
        if s.dice.chance(0.5) { order.reverse(); }
        for (n, i) in order.into_iter().enumerate() {
            let t = self.b(21.0 + n as f32);
            let pin = self.id(&format!("pin{i}"));
            let f = self.id(&format!("r.f{i}"));
            s.go(f, Dof::RX, t - 0.30, 0.22, 24.0, Ease::Soft);
            s.go(f, Dof::RX, t - 0.05, 0.06, -26.0, Ease::Hit);
            s.go(f, Dof::RX, t + 0.35, 0.3, 0.0, Ease::Soft);
            s.go(pin, Dof::Y, t - 0.04, 0.05, -0.085, Ease::Hit);
            // (it is in both of them now; it goes with the first)
            self.stays(s, pin, t + 0.03, face * Affine3A::from_translation(V(0.0, 0.085, -0.036 + 0.018 * i as f32)), &lead, Some(8.0));
            let here = self.q.on((c + V(0.105 * k, 0.10, 0.0)).into());
            s.sound(t, "arm.mill.pin", here, 0.8, 0.9 + 0.05 * n as f32);
            s.cue(t, What::Hurt(0.35));
            for a in &v { self.twitches(s, a, t + 0.02, 38.0); }
        }
        s.wait(&mut self.r, 0.2);
        self.r.t = self.r.t.max(self.b(25.4));
        s.carries(rig, &mut self.r, pg, Affine3A::from_translation(Vec3::Y * 0.36) * face, self.b(26.0), 0.6, Ease::Soft, [0.0; 3]);
        s.puts_back(rig, &mut self.r, pad, pg, made_at(rig, pad), self.b(27.4), 1.2, "arm.mill.set");
        if !ask.nobody { s.say(self.b(22.4), Voice::Victim, "pinned"); }
        // ---- the candle is blown out; and the hands go on
        let out = self.b(27.0);
        s.go(bag, Dof::Long, out - 1.1, 1.0, 0.75, Ease::Soft);
        s.go(lid, Dof::Y, out - 1.1, 1.0, 0.052, Ease::Soft);
        s.go(bag, Dof::Long, out - 0.05, 0.22, -0.45, Ease::Hit);
        s.go(lid, Dof::Y, out - 0.05, 0.22, -0.030, Ease::Hit);
        s.go(flame, Dof::RX, out, 0.10, -70.0, Ease::Out);
        s.go(flame, Dof::Size, out, 0.14, GONE - 1.0, Ease::In);
        s.sound(out - 0.02, "arm.mill.hush", hub, 0.8, 0.9);
        s.fx(out + 0.1, 2.4, Fx::Steam, self.q.on((c + V(0.0, 0.10, 0.0)).into()), [0.0, 1.0, 0.0], 0.15);
        s.go(self.needle, Dof::RZ, out + 0.2, 0.8, needle(5.0), Ease::Soft);
        s.say(out + 1.2, Voice::Head, "keep it so");
        if !ask.nobody { s.say(out + 2.6, Voice::Victim, "it is out"); s.cue(out, What::Dread(0.4)); }
        s.go(bag, Dof::Long, out + 1.0, 0.8, 0.0, Ease::Soft);
        s.go(lid, Dof::Y, out + 1.0, 0.8, 0.0, Ease::Soft);
        s.puts_back(rig, &mut self.l, bel, bg, made_at(rig, bel), self.b(29.2), 1.4, "arm.mill.set");
        // ---- the wrists part, first the one, then the other
        self.takes_snips(s, self.b(28.9));
        let cuts = [self.b(30.0), self.b(33.4)];
        for (i, a) in v.iter().enumerate() {
            if a.loose { continue; }
            let (seam, _) = self.seam(a, at(a, 0.0));
            for j in 0..2 { self.bites(s, cuts[i] + beats(j as f32), beats(1.0) - 0.25, i, j, self.q.on((seam + V(0.0, 0.025 - 0.01 * j as f32, 0.0)).into())); }
            let t = cuts[i] + beats(1.0) + 0.03;
            s.deed(t, Deed::Off(a.part, a.n));
            s.shown(self.id(&format!("end.b{i}")), t, 0.05, true);
            s.rides(rig, self.id(&format!("end.b{i}")), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * 0.115 * k), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        }
        self.snips_back(s, self.b(36.2));
        // ---- the candle is lifted out from between them, and an empty glass set in its place
        s.carries(rig, &mut self.l, cg, Affine3A::from_translation(V(0.0, 0.10, 0.03)) * Affine3A::from_translation(self.on(c)), self.b(30.6), 1.0, Ease::Soft, [0.0; 3]);
        s.carries(rig, &mut self.l, cg, Affine3A::from_translation(self.on(c)), self.b(31.0), 0.35, Ease::Oil, [0.0; 3]);
        s.open(&self.l, 0.12, 0.12, Ease::Hit);
        s.holds(rig, self.l.arm, candle, cg, self.b(31.05));
        s.carries(rig, &mut self.l, cg, Affine3A::from_translation(self.on(c + V(0.0, 0.34, 0.06))), self.b(32.0), 0.9, Ease::Soft, [0.0; 3]);
        s.puts_back(rig, &mut self.l, candle, cg, made_at(rig, candle), self.b(33.6), 1.4, "arm.mill.set");
        let glass = self.id("glass");
        let gg = held([0.0, 0.060, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]);
        s.fetches(rig, &mut self.l, glass, gg, made_at(rig, glass), self.b(34.8), 1.0, "arm.mill.glass");
        // (they are stood up meanwhile on what was the end of them, the fingers up)
        for (i, a) in v.iter().enumerate() {
            let t = self.b(35.0) + 0.12 * i as f32;
            self.lay(s, a, t, beats(1.6), self.rests_at(a), Ease::Soft, [0.0, 0.06, 0.0]);
            for (j, q) in [WRIST, FINGERS, THUMB].into_iter().zip(1usize..) { s.bends(a.limb, j, t, 1.0, Some(lies(self.kind).bend[q] - if j == FINGERS { 16.0 } else { 0.0 }), Ease::Soft); }
        }
        let foot = parts(self.rests_at(&v[0])).0 * V(1.0, 1.0, 0.0);
        s.carries(rig, &mut self.l, gg, Affine3A::from_translation(self.on(foot + V(0.0, 0.40, 0.03))), self.b(36.4), 1.2, Ease::Soft, [0.0; 3]);
        s.carries(rig, &mut self.l, gg, Affine3A::from_translation(self.on(foot + V(0.0, 0.02, 0.0))), self.b(38.0), 1.4, Ease::Oil, [0.0; 3]);
        s.sound(self.b(38.0), "arm.mill.glass", self.q.on(foot.into()), 0.6, 0.9);
        s.rides(rig, glass, self.b(38.0), 0.03, Spot::On(self.q.root, foot + V(0.0, 0.02, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.25, Ease::Out);
        for a in &v { s.bends(a.limb, FINGERS, self.b(38.6), 0.9, Some(lies(self.kind).bend[2]), Ease::Soft); }
        s.sound(self.b(39.2), "arm.mill.grasp", self.q.on(foot.into()), 0.35, 1.3);
        if !ask.nobody { s.sees(0, self.b(38.2), Some(self.q.on(foot.into()))); s.say(self.b(39.4), Voice::Victim, "nothing in it"); }
        let end = self.b(41.2);
        self.made(s, end, &[v[0].n, v[1].n]);
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4", "glass"] { self.given(s, self.id(b), end + 0.05); }
        for b in ["end.b0", "end.b1"] { s.shown(self.id(b), end + 0.05, 0.05, false); }
        self.bows(s, self.b(25.0), 1.2, V(0.26, 1.80, -0.12), self.on(c), 1.0);
        self.bows(s, self.b(28.4), 1.0, V(0.28, 1.84, -0.10), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        self.bows(s, self.b(37.6), 1.2, V(0.12, 1.76, -0.16), self.on(foot), 1.0);
        end
    }

    /// *Laced over.* The place where it ended gets leather, nine holes, a bow, and a collar on that.
    fn cuff(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        // (what it is done to came with the table: it lies there as it lies, or hangs behind on the hook)
        let l = lies(self.kind);
        let hangs = matches!(ware(self.kind), "hound" | "orderly");
        let (at, turn) = if hangs { (Vec3::from(cradle::HOOKS[0]) + V(0.0, 0.0, 0.0), Quat::from_rotation_y(PI)) } else { (Vec3::from(l.at), l.turn) };
        s.work = Some(s.making(Spot::On(self.q.root, at), turn));
        // the end of it, and which way the arm runs up from there
        let up = if hangs { Vec3::X } else { l.turn * Vec3::Y };
        let end_at = if hangs { at + V(0.10, -0.30, -0.10) } else { at + up * if l.share == Share::Hand { 0.115 * k } else { 0.0 } } - up * 0.045;
        let lies_ = |d: f32| stood(self.on(end_at + up * d), up, DOWN);
        // ---- a sleeve of leather over it
        let (leather, g) = (self.id("leather"), held([-0.046, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]));
        s.fetches(rig, &mut self.l, leather, g, made_at(rig, leather), beats(6.8), 1.5, "arm.mill.rustle");
        s.carries(rig, &mut self.l, g, Affine3A::from_translation(Vec3::Y * 0.10) * lies_(0.20), self.b(1.8), 1.6, Ease::Soft, [0.0, 0.15, 0.0]);
        s.carries(rig, &mut self.l, g, lies_(0.13), self.b(2.3), 0.5, Ease::Soft, [0.0; 3]);
        s.carries(rig, &mut self.l, g, lies_(0.0), self.b(3.0), 0.7, Ease::Oil, [0.0; 3]);
        s.sound(self.b(2.5), "arm.mill.rustle", self.q.on(end_at.into()), 0.5, 0.9);
        s.rides(rig, leather, self.b(3.05), 0.04, Spot::On(self.q.root, { parts(Affine3A::from_translation(-self.q.at) * lies_(0.0)).0 }), parts(lies_(0.0)).1, Ease::Line, [0.0; 3]);
        s.open(&self.l, 0.9, 0.2, Ease::Out);
        if self.q.she && self.j.awake { s.sees(0, self.b(2.2), Some(Spot::On(leather, Vec3::ZERO))); s.say(self.b(4.0), Voice::Victim, "laced"); }
        // ---- nine holes: left, right, and pulled tight each time
        let tie = self.id("tie");
        for i in 0..2 { for l in 0..4 { s.shown(self.id(&format!("tie{i}.{l}")), self.b(5.2), 0.2, true); } }
        // (the holes look to the hall; the two hands stand before it, the one a little to the street, the other to the fire)
        let hole = |j: f32| self.on(end_at) + up * (-0.036 + 0.011 * j) + V(0.0, 0.0, -0.055);
        let side = |h: usize, out: f32, j: f32| hole(j) + V(if h == 0 { -0.10 - 0.14 * out } else { 0.10 + 0.14 * out }, 0.05 + 0.13 * out, -0.02 - 0.03 * out);
        for (h, x) in [(0usize, 0.42f32), (1, -0.42)] {
            let hand = if h == 0 { &mut self.l } else { &mut self.r };
            s.point(hand, Way::Dir(V(x, -0.80, -0.42).normalize()), 1.0);
            s.open(hand, 0.15, 0.4, Ease::Soft);
            s.by(hand, self.b(5.6), 1.5, Spot::At(side(h, 0.1, 0.0)), Ease::Soft, [0.0, 0.1, 0.0]);
        }
        for j in 0..9 {
            let t = self.b(6.0 + 2.0 * j as f32);
            let lace = self.id(&format!("lace{j}"));
            let first = j % 2;
            for (n, h) in [first, 1 - first].into_iter().enumerate() {
                let u = t + beats(0.75) * n as f32;
                let hand = if h == 0 { &mut self.l } else { &mut self.r };
                s.by(hand, u - 0.10, 0.42, Spot::At(side(h, 0.0, j as f32)), Ease::Stalk, [0.0; 3]);
                let e = *s.dice.pick(&[Ease::Snap, Ease::Hit]);
                let far = s.dice.range(0.75, 1.15);
                s.by(hand, u + 0.20, 0.28, Spot::At(side(h, far, j as f32)), e, [0.0; 3]);
                s.sound(u + 0.12, if n == 0 { "arm.mill.thread" } else { "arm.mill.cord" }, Spot::At(hole(j as f32)), 0.40, 0.9 + 0.04 * j as f32);
            }
            s.shown(lace, t + 0.02, 0.12, true);
            s.go(lace, Dof::X, t, 0.2, if first == 0 { -0.003 } else { 0.003 }, Ease::Out);
            s.go(lace, Dof::X, t + beats(0.75), 0.2, 0.0, Ease::Out);
            s.go(tie, Dof::Y, t + 0.02, 0.2, 0.011 * j as f32, Ease::Soft);
            s.sound(t + beats(0.75) + 0.2, "arm.mill.strap", Spot::At(hole(j as f32)), 0.25, 1.2);
            // (it creaks, and is a little narrower)
            s.go(leather, Dof::Wide, t + beats(0.75), 0.25, -0.008 * (j + 1) as f32, Ease::Soft);
            if j == 4 { s.say(t + 1.0, Voice::Head, "four and five"); }
        }
        // ---- a bow
        let bow = self.b(24.0);
        s.go(tie, Dof::Y, bow - 0.5, 0.3, 0.094, Ease::Soft);
        for h in [&mut self.l, &mut self.r] { let i = if h.arm == rig.arm("l") { 0 } else { 1 }; s.by(h, bow - 0.35, 0.4, Spot::At(side(1 - i, -0.35, 8.6)), Ease::Soft, [0.0, 0.02, if i == 0 { -0.03 } else { 0.03 }]); s.by(h, bow + 0.05, 0.35, Spot::At(side(i, 0.8, 8.6)), Ease::Snap, [0.0; 3]); }
        s.shown(self.id("bow"), bow - 0.12, 0.25, true);
        s.sound(bow, "arm.mill.knot", Spot::At(hole(8.6)), 0.6, 1.0);
        for i in 0..2 { for l in 0..4 { s.shown(self.id(&format!("tie{i}.{l}")), bow + 0.1, 0.12, false); } }
        s.say(bow + 0.8, Voice::Head, "a bow");
        // ---- the end is bitten off, and the collar shuts
        self.takes_snips(s, self.b(25.9));
        let bite = self.b(27.0);
        let p = hole(8.0) + V(0.0, -0.045, -0.02);
        let jaw = self.id("snips.jaw");
        s.go(jaw, Dof::RX, bite - 0.5, 0.3, 32.0, Ease::Soft);
        s.by(&mut self.r, bite - 0.10, 0.9, Spot::At(p + V(0.0, 0.062 + 0.085, 0.0)), Ease::Stalk, [0.0; 3]);
        s.go(jaw, Dof::RX, bite - 0.06, 0.06, -5.0, Ease::Hit);
        s.sound(bite, "arm.mill.snip", Spot::At(p), 0.9, 0.9);
        s.sound(bite + 0.02, "arm.mill.tooth", Spot::At(p), 0.5, 1.2);
        s.shown(self.id("bow.ends"), bite, 0.05, false);
        s.go(jaw, Dof::RX, bite + 0.3, 0.3, 16.0, Ease::Soft);
        if self.q.she && self.j.awake { s.cue(bite, What::Dread(0.3)); s.say(bite + 0.6, Voice::Victim, "bitten"); }
        // (the other one has the collar meanwhile, and pats what it has done)
        s.wait(&mut self.r, 0.2);
        self.snips_back(s, self.b(28.4));
        let a = Arm { side: 1, part: Part::ArmR, limb: Limb::Thing(0), n: 0, loose: true, share: l.share };
        let end = self.b(30.6);
        if hangs { s.sound(end - 0.2, "arm.mill.collar", Spot::At(self.on(end_at)), 0.6, 1.0); } else {
            let high = if l.share == Share::Hand { 0.115 * k } else { self.from_wrist(l.share) } + 0.020;
            self.collar(s, 1, end - 0.1, &a, high);
        }
        s.point(&self.l, Way::Dir(V(0.20, -0.90, -0.38).normalize()), 0.8);
        s.open(&self.l, 0.3, 0.3, Ease::Soft);
        for i in 0..2 { let t = self.b(28.2 + 0.6 * i as f32); s.by(&mut self.l, t - 0.2, 0.5, Spot::At(self.on(end_at) + V(-0.10, 0.12, 0.0)), Ease::Soft, [0.0; 3]); s.by(&mut self.l, t, 0.14, Spot::At(self.on(end_at) + V(-0.10, 0.052, 0.0)), Ease::Hit, [0.0; 3]); s.sound(t, "arm.mill.glove", self.q.on(end_at.into()), 0.4, 1.0); }
        s.by(&mut self.l, self.b(29.8), 0.6, Spot::At(self.on(V(-0.45, 1.55, 0.45))), Ease::Out, [0.0; 3]);
        s.deed(end + 0.03, Deed::Serve(self.stop()));
        for b in ["leather", "cuff1"] { self.given(s, self.id(b), end + 0.08); }
        for j in 0..9 { s.shown(self.id(&format!("lace{j}")), end + 0.05, 0.05, false); }
        s.shown(self.id("bow"), end + 0.05, 0.05, false);
        s.go(self.id("cuff1.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        self.bows(s, self.b(4.6), 1.6, V(0.16, 1.80, -0.12), self.on(end_at), 1.0);
        self.bows(s, self.b(24.6), 0.9, V(0.14, 1.72, -0.16), self.on(end_at), 1.0);
        self.bows(s, self.b(28.0), 0.9, V(0.24, 1.86, -0.12), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        let t = self.q.temper;
        bides(s, &self.q, self.j, t, self.b(5.0), self.b(26.0), Spot::On(leather, Vec3::ZERO), Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2)), [true, true]);
        end
    }
    /// The table stands here for the stroke, for nothing here is wanted of it: whoever is at it is looked at, and her sheet; and a hand is laid on the table for a while, as one does.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let long = if self.j.much > 4.0 { self.j.much.min(100.0) } else { 20.0 };
        let face = self.on(V(-0.55, 1.36, 0.0));
        self.bows(s, self.b(1.4), 1.8, V(0.24, 1.84, -0.12), face, 1.0);
        s.say(self.b(2.0), Voice::Head, "not here");
        self.bows(s, self.b(6.0), 1.2, V(0.20, 1.72, -0.16), self.on(V(-0.27, 0.80, -0.17)), 1.1);
        self.bows(s, self.b(9.0), 1.2, V(0.10, 1.90, -0.08), self.on(V(0.50, 1.0, 0.0)), 1.0);
        self.bows(s, self.b(12.0), 1.4, V(0.24, 1.86, -0.12), face, 1.0);
        // ---- a finger goes along the sheet, from her heel to her hair
        s.point(&self.l, Way::Dir(V(0.22, -0.90, -0.36).normalize()), 1.0);
        s.open(&self.l, 0.35, 0.5, Ease::Soft);
        for (i, p) in [V(-0.36, 0.86, -0.17), V(-0.27, 0.835, -0.15), V(-0.19, 0.835, -0.18)].into_iter().enumerate() { s.by(&mut self.l, self.b(5.0 + 1.5 * i as f32), if i == 0 { 1.5 } else { 1.0 }, Spot::At(self.on(p)), Ease::Stalk, [0.0; 3]); }
        s.sound(self.b(5.0), "arm.mill.paper", self.q.on([-0.27, 0.80, -0.17]), 0.4, 1.0);
        s.by(&mut self.l, self.b(9.4), 1.0, Spot::At(self.on(V(-0.45, 1.55, 0.45))), Ease::Out, [0.0; 3]);
        // ---- and the other one comes to lie beside hers, and stays there, as if they were waiting for the same thing
        let mut t = self.b(8.0);
        s.point(&self.r, Way::Dir(V(-0.20, -0.86, -0.46).normalize()), 1.0);
        s.by(&mut self.r, t, 1.6, Spot::At(self.on(V(0.02, 0.86, 0.02))), Ease::Soft, [0.0, 0.1, 0.0]);
        s.sound(t, "arm.mill.felt", self.q.on([0.02, 0.8, 0.02]), 0.35, 0.8);
        let stop = self.b(long - 2.0);
        while t < stop {
            let f = s.dice.below(4);
            let b = rig.bone(&format!("r.f{f}"));
            s.go(b, Dof::RX, t + 0.6, 0.18, 16.0, Ease::Soft);
            s.go(b, Dof::RX, t + 0.8, 0.10, 0.0, Ease::Hit);
            s.sound(t + 0.88, "arm.mill.tap", self.q.on([0.0, 0.8, 0.0]), 0.18, 1.2);
            t += beats(s.dice.int(1, 4) as f32);
        }
        bides(s, &self.q, self.j, self.q.temper, self.b(0.5), self.b(long - 1.0), Spot::On(self.q.sheet, Vec3::ZERO), Spot::On(self.id("tutor"), V(0.0, 0.2, -0.2)), [true, true]);
        self.b(long - 1.4)
    }
}
/// Where something on the table is, as the table is measured.
fn gap_at(s: Spot) -> Vec3 { if let Spot::On(_, p) = s { p } else { Vec3::ZERO } }

thread_local! {
    /// Where their wrists were told to be last, left and right, measured as the table is: only while a score is being written.
    static WHERE: std::cell::Cell<[Affine3A; 2]> = const { std::cell::Cell::new([Affine3A::IDENTITY; 2]) };
}

/// What it practises while nobody is there, on the beat, a new thing every time: `i`, the how manieth. Whoever looks across from the other side of the hall knows then what it is for.
pub fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let (mut l, mut r) = (s.hand(rig.arm("l")), s.hand(rig.arm("r")));
    let n = rig.bone("needle");
    let hub = Spot::At(HUB.into());
    match (i + s.dice.below(2) as u64) % 5 {
        // ---- it shakes hands with itself. Nine, twelve, sixteen; and lets go
        0 | 3 => {
            let m = V(0.0, 2.05, -0.20);
            for (h, x) in [(&mut l, -1.0f32), (&mut r, 1.0)] {
                s.point(h, Way::Dir(V(-x * 0.94, -0.28, -0.18).normalize()), 1.6);
                s.open(h, 1.0, 0.6, Ease::Soft);
                s.by(h, beats(3.0), 2.4, Spot::At(m + V(x * 0.22, 0.0, 0.0)), Ease::Soft, [0.0; 3]);
                s.by(h, beats(4.0), 0.7, Spot::At(m + V(x * 0.02, 0.0, x * 0.05)), Ease::Oil, [0.0; 3]);
                s.open(h, 0.18, 0.3, Ease::Hit);
                for j in 0..4 { for (u, y) in [(0.0f32, -0.05f32), (0.5, 0.03)] { s.by(h, beats(6.0 + 2.0 * j as f32 + u), 0.3, Spot::At(m + V(x * 0.02, y, x * 0.05)), Ease::Soft, [0.0; 3]); } }
                s.by(h, beats(16.0), 0.4, Spot::At(m + V(x * 0.02, 0.0, x * 0.05)), Ease::Soft, [0.0; 3]);
                h.t = beats(20.0);
                s.open(h, 1.0, 0.5, Ease::Soft);
                s.by(h, beats(21.4), 1.2, Spot::At(m + V(x * 0.26, 0.05, 0.0)), Ease::Soft, [0.0; 3]);
                s.home(h, 2.2);
            }
            s.sound(beats(4.0), "arm.mill.grasp", Spot::At(m), 0.6, 0.8);
            for (j, kg) in [9.0f32, 12.0, 16.0, 16.5].into_iter().enumerate() { s.go(n, Dof::RZ, beats(6.0 + 2.0 * j as f32), 0.35, kg * super::clasp::KILO, Ease::Out); s.sound(beats(6.0 + 2.0 * j as f32), "arm.mill.kilos", hub, 0.3, 0.9 + 0.05 * j as f32); }
            s.go(n, Dof::RZ, beats(20.0), 0.8, 0.0, Ease::Soft);
        }
        // ---- it holds a wooden hand out to whoever may be there. Nobody takes it. It waits as long as one waits
        1 | 4 => {
            let b = rig.bone("wood.a");
            let g = held([0.0, 0.105, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
            s.fetches(rig, &mut l, b, g, made_at(rig, b), beats(3.0), 2.2, "arm.mill.unhook");
            let out = |y: f32| stood(V(-0.10, 1.22 + y, -0.98), Vec3::NEG_X, Vec3::Z);
            s.carries(rig, &mut l, g, out(0.12), beats(5.4), 1.8, Ease::Soft, [0.0, 0.2, 0.0]);
            s.carries(rig, &mut l, g, out(0.0), beats(6.0), 0.5, Ease::Oil, [0.0; 3]);
            for j in 0..3 { let t = 12.0 + 4.0 * j as f32; s.carries(rig, &mut l, g, out(0.05), beats(t), 0.35, Ease::Soft, [0.0; 3]); s.carries(rig, &mut l, g, out(-0.03), beats(t + 0.5), 0.35, Ease::Soft, [0.0; 3]); s.carries(rig, &mut l, g, out(0.0), beats(t + 1.0), 0.4, Ease::Soft, [0.0; 3]); }
            s.puts_back(rig, &mut l, b, g, made_at(rig, b), beats(25.0), 2.4, "arm.mill.hook");
            s.home(&mut l, 2.0);
            // the other one looks for what is keeping them
            s.point(&r, Way::Dir(V(-0.10, -0.55, -0.80).normalize()), 1.0);
            s.by(&mut r, beats(14.0), 1.8, Spot::At(V(0.55, 1.9, -1.0)), Ease::Stalk, [0.0; 3]);
            s.shake(&r, 1.0, 0.004, 6.0);
            s.wait(&mut r, 1.4);
            s.home(&mut r, 1.8);
        }
        // ---- the shaft comes out over the table that is not there, and bends the wrist of nobody, a quarter turn a beat
        _ => {
            let (quill, shoe, wheel) = (rig.bone("quill"), rig.bone("shoe"), rig.bone("wheel"));
            s.go(quill, Dof::Z, beats(2.0), beats(2.0), -1.07, Ease::Soft);
            s.hum(beats(2.0), beats(2.0), "arm.on.mill.screws", Spot::On(quill, Vec3::ZERO), 0.25, 1.0);
            for j in 0..6 { let t = beats(6.0 + j as f32); s.go(wheel, Dof::RZ, t, 0.34, -90.0 * (j + 1) as f32, Ease::Snap); s.go(shoe, Dof::RY, t, 0.34, 13.0 * (j + 1) as f32, Ease::Snap); s.sound(t, "arm.mill.screw", Spot::On(wheel, Vec3::ZERO), 0.45, 0.85 + 0.03 * j as f32); }
            s.go(shoe, Dof::RY, beats(15.0), 1.6, 0.0, Ease::Soft);
            s.go(wheel, Dof::RZ, beats(15.0), 2.0, -720.0, Ease::Soft);
            s.go(quill, Dof::Z, beats(17.0), beats(2.4), 0.0, Ease::Soft);
            // the five fingers of the one try the five pins, as one tries a flute
            for f in 0..5 { let b = rig.bone(&format!("r.f{f}")); let t = beats(21.0 + 0.5 * f as f32); s.go(b, Dof::RX, t, 0.12, -22.0, Ease::Hit); s.go(b, Dof::RX, t + 0.2, 0.25, 0.0, Ease::Soft); s.sound(t + 0.1, "arm.mill.finger", Spot::On(b, Vec3::ZERO), 0.3, 0.9 + 0.08 * f as f32); }
        }
    }
}
