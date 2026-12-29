    /// *Give me your hand.* For whatever is to take hold and let go: a wooden hand is laid in hers until hers comes to meet it.
    fn open(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let share = lies(self.kind).share;
        let v = { let m = self.meant(); self.arms(s, &m, share, 0.0) };
        s.work = Some(v[0].n);
        self.off_the_belt(s, &v);
        let k = self.k;
        // ---- where they lie: on the cloth, and then the palm goes up
        let at = |w: &Work, a: &Arm| if a.loose { let (p, _) = parts(w.on_cloth(a)); p } else { w.q.sits.wrists[a.side] };
        let asked = self.asks_her(s, 1.2, 6.0, ["your hand", "your hand, again", "your hand, last"]);
        for a in &v {
            self.wrist_is(a, at(self, a), Vec3::X, Vec3::Y);
            if a.loose { continue; }
            let t = asked.t + if a.side == 0 { beats(0.5) } else { 0.0 };
            if asked.helped { self.helps(s, a, t, 0.9); }
            s.palm(0, a.side, t, 0.8, Some(Vec3::Y));
            s.pin(0, a.wrist(), t, 0.8, self.q.on((at(self, a) + V(-0.03, 0.012, 0.0)).into()), 1.0, Ease::Soft);
            for (j, d) in [(WRIST, 0.0), (FINGERS, 12.0), (THUMB, 8.0)] { s.bends(a.limb, j, t, 0.7, Some(d), Ease::Soft); }
            self.wrist_is(a, at(self, a) + V(-0.03, 0.012, 0.0), Vec3::X, Vec3::Y);
        }
        if asked.helped { s.open(&self.r, 0.9, 0.2, Ease::Out); s.home(&mut self.r, 1.0); }
        s.sees(0, asked.t, Some(self.q.wrist(v[0].side)));
        // ---- nine times, one every two beats, and each time more lightly
        let over = |side: usize| held([0.0, 0.105, 0.0], [if side == 1 { -1.0 } else { 1.0 }, 0.0, 0.0], [0.0, 1.0, 0.0]);
        // (how the wooden one lies in hers: palm to palm, its fingers at her wrist)
        let laid = |w: &Work, a: &Arm, high: f32| { let h = Affine3A::from_translation(w.q.at) * WHERE.with(|q| q.get()[a.side]); Affine3A::from_translation(Vec3::Y * high) * h * Affine3A::from_rotation_translation(Quat::from_rotation_z(PI), V(-0.044 * k * a.sign(), -0.150 * k, 0.0)) };
        let one = v.len() == 1;
        for a in &v {
            let wood = self.id(if a.side == 1 { "wood.a" } else { "wood.b" });
            let g = over(a.side);
            let off = if a.side == 0 && !one { 0.5 } else { 0.0 };
            let n = if a.side == 0 { 8 } else { 9 };
            let from = made_at(rig, wood);
            let first = if one || a.side == 1 { self.b(3.6) } else { self.b(4.0) };
            let (h, sound) = (if a.side == 1 { &mut self.l } else { &mut self.r }, "arm.mill.unhook");
            s.fetches(rig, h, wood, g, from, first, 1.5, sound);
            let mut h = *h;
            for i in 0..n {
                let t = self.b(7.0 + 2.0 * i as f32 + off);
                let light = i as f32 / 8.0;
                let up = 0.24 - 0.13 * light;
                s.carries(rig, &mut h, g, laid(self, a, up), t - 0.30, 0.8, Ease::Soft, [0.0; 3]);
                s.carries(rig, &mut h, g, laid(self, a, 0.0), t, 0.28, if i < 4 { Ease::Oil } else { Ease::Soft }, [0.0; 3]);
                s.sound(t, if i < 3 { "arm.mill.felt" } else { "arm.mill.glove" }, self.q.on([0.05, 0.85, 0.0]), 0.55 - 0.42 * light, 0.95 + 0.05 * light);
                if a.side == v[0].side { self.kilos(s, t + 0.05, 0.15, 6.0 - 5.0 * light); s.go(self.needle, Dof::RZ, t + 0.55, 0.5, needle(0.0) + 1.4, Ease::Soft); }
                // (it shuts after it has been touched; and later on before. In the end it goes up to meet it)
                let early = (i as f32 - 3.0) * 0.09;
                let shut = 16.0 + 5.5 * i as f32;
                s.bends(a.limb, FINGERS, t + 0.22 - early, 0.30, Some(shut), Ease::Soft);
                s.bends(a.limb, THUMB, t + 0.26 - early, 0.28, Some(shut * 0.6), Ease::Soft);
                let rises = ((i as f32 - 4.0) / 4.0).clamp(0.0, 1.0);
                s.bends(a.limb, WRIST, t - 0.45, 0.40, Some(26.0 * rises), Ease::Soft);
                let stays = beats(0.9 - 0.45 * light);
                s.wait(&mut h, stays);
                s.carries(rig, &mut h, g, laid(self, a, up), t + stays + 0.4, 0.38, Ease::Soft, [0.0; 3]);
                s.bends(a.limb, FINGERS, t + stays + 0.05, 0.45, Some(9.0 + 1.5 * i as f32), Ease::Soft);
                s.bends(a.limb, THUMB, t + stays + 0.05, 0.45, Some(8.0), Ease::Soft);
                s.bends(a.limb, WRIST, t + stays + 0.15, 0.5, Some(9.0 * rises), Ease::Soft);
                if a.side == v[0].side { if i == 1 || i == 4 { s.say(t + 0.6, Voice::Head, "again, please"); } if i == 2 { s.say(t + 0.7, Voice::Victim, "a wooden one"); } if i == 6 { s.say(t + 0.4, Voice::Victim, "by itself"); } }
            }
            // (the one at the fire has other things to do now)
            if a.side == 0 { s.puts_back(rig, &mut h, wood, g, from, self.b(24.6 + off - 0.4), 1.4, "arm.mill.hook"); self.back(s, wood, self.b(25.0)); }
            if a.side == 1 { self.l = h } else { self.r = h }
        }
        // ---- the leads are cut
        let cut = self.b(27.0);
        self.takes_snips(s, self.b(26.0) - 0.15);
        if !asked.nobody { s.sees(0, self.b(25.4), Some(Spot::On(self.id("snips"), Vec3::ZERO))); }
        for (i, a) in v.iter().enumerate() {
            let t = cut + beats(0.75) * i as f32;
            if a.loose { continue; }
            let w = parts(WHERE.with(|q| q.get()[a.side])).0;
            let (seam, _) = self.seam(a, w);
            self.bites(s, t, if i == 0 { beats(0.9) } else { beats(0.6) }, i, 0, self.q.on((seam + V(0.0, 0.03, 0.0)).into()));
            s.bends(a.limb, ELBOW, t - 0.02, 0.01, Some(if share == Share::All { self.elbow_at(a.side, w) } else { 0.0 }), Ease::Line);
            s.deed(t + 0.02, Deed::Off(a.part, a.n));
            self.twitches(s, a, t + 0.03, 12.0);
            s.shown(self.id(&format!("end.b{i}")), t, 0.05, true);
            s.rides(rig, self.id(&format!("end.b{i}")), 0.0, 0.0, Spot::Thing(a.n, Vec3::Y * if share == Share::Hand { 0.115 * k } else { 0.0 }), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            self.q.strap(s, a.side, t + 0.35, 0.3, false);
        }
        self.snips_back(s, self.b(29.3));
        // ---- the wooden hand comes once more, and hers takes it
        let a = v[0];
        let (wood, g) = (self.id("wood.a"), over(1));
        if a.side == 0 { s.fetches(rig, &mut self.l, wood, g, made_at(rig, wood), self.b(26.0), 1.6, "arm.mill.unhook"); }
        // (a right hand laid in a left one lies the other way round: its back is up all the same)
        let meets = |w: &Work, x: Affine3A| Affine3A::from_translation(w.q.at) * x * Affine3A::from_mat3_translation(glam::Mat3::from_cols(Vec3::X * -a.sign(), Vec3::NEG_Y, Vec3::Z * a.sign()), V(-0.044 * k * a.sign(), -0.150 * k, 0.0));
        let is = WHERE.with(|q| q.get()[a.side]);
        let takes = self.b(28.5);
        s.carries(rig, &mut self.l, g, Affine3A::from_translation(Vec3::Y * 0.16) * meets(self, is), takes - 0.35, 1.0, Ease::Soft, [0.0; 3]);
        s.carries(rig, &mut self.l, g, meets(self, is), takes, 0.32, Ease::Soft, [0.0; 3]);
        s.bends(a.limb, WRIST, takes - 0.55, 0.45, Some(22.0), Ease::Soft);
        s.shuts(a.limb, takes - 0.02, 0.26, 62.0, 42.0, Ease::Hit);
        s.sound(takes + 0.1, "arm.mill.grasp", self.q.on(parts(is).0.into()), 0.7, 1.2);
        self.kilos(s, takes + 0.1, 0.2, 8.0);
        if !asked.nobody { s.sees(0, takes + 0.2, Some(Spot::thing(a.n))); s.say(takes + 0.9, Voice::Victim, "not me"); s.say(takes + 2.6, Voice::Head, "no"); s.cue(takes + 0.3, What::Dread(0.4)); }
        // ---- and by that hand it is led to where it is to lie
        let to = self.rests_at(&a);
        let go = self.b(30.2);
        s.bends(a.limb, WRIST, go, 0.5, Some(4.0), Ease::Soft);
        if share == Share::All { s.bends(a.limb, ELBOW, go, 0.9, Some(lies(self.kind).bend[0]), Ease::Soft); }
        let hold = |w: &Work, o: Vec3| Spot::Thing(a.n, o - Vec3::Y * w.from_wrist(share));
        let (o, q) = parts(is.inverse() * Affine3A::from_translation(-self.q.at) * meets(self, is));
        s.rides(rig, wood, takes + 0.05, 0.06, hold(self, o), q, Ease::Line, [0.0; 3]);
        s.by(&mut self.l, takes + 0.12, 0.08, hold(self, o + q * V(0.0, 0.105, 0.0)), Ease::Soft, [0.0; 3]);
        self.lay(s, &a, go, beats(1.9), to, Ease::Soft, [0.0, 0.05, 0.0]);
        let turned_by = { let x = |m: Affine3A| (m * Affine3A::from_quat(q)).transform_vector3(Vec3::Y); let (p, r) = (x(is), x(to)); p.cross(r).dot(DOWN).atan2(p.dot(r)).to_degrees() };
        s.roll(&Hand { arm: self.l.arm, t: go }, s.rolls(self.l.arm) + turned_by, beats(1.9), Ease::Soft);
        s.wait(&mut self.l, 0.01);
        s.by(&mut self.l, go + beats(1.9), beats(1.9), hold(self, o + q * V(0.0, 0.105, 0.0)), Ease::Line, [0.0; 3]);
        s.sound(go + beats(1.9), "arm.mill.felt", self.q.on([-0.1, 0.8, 0.0]), 0.4, 0.9);
        // the second one is laid beside it by the other hand
        if let Some(b) = v.get(1) {
            let t = self.b(30.3);
            let mid = Spot::Thing(b.n, Vec3::NEG_Y * (self.from_wrist(share) - 0.10 * k));
            s.point(&self.r, Way::Dir(V(0.0, -0.94, -0.34).normalize()), 0.6);
            s.open(&self.r, 0.9, 0.3, Ease::Out);
            s.by(&mut self.r, t, 0.9, mid, Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(&self.r, 0.1, 0.15, Ease::Hit);
            self.lay(s, b, t + 0.2, beats(1.6), self.rests_at(b), Ease::Soft, [0.0, 0.08, 0.0]);
            if share == Share::All { s.bends(b.limb, ELBOW, t + 0.2, 0.9, Some(lies(self.kind).bend[0]), Ease::Soft); }
            s.wait(&mut self.r, 0.2);
            s.by(&mut self.r, t + 0.2 + beats(1.6), beats(1.6), mid, Ease::Line, [0.0; 3]);
            s.open(&self.r, 0.9, 0.2, Ease::Out);
            s.wait(&mut self.r, 0.15);
        }
        // ---- it is to let go as well: twice it is asked by a tug, and the third time it does it by itself
        for t in [self.b(33.0), self.b(34.0)] {
            s.sound(t, "arm.mill.taut", hold(self, Vec3::ZERO), 0.35, 1.2);
            let pull = Affine3A::from_translation(V(-0.018, 0.004, 0.0)) * to;
            self.lay(s, &a, t, 0.12, pull, Ease::Out, [0.0; 3]);
            self.lay(s, &a, t + 0.16, 0.3, to, Ease::Soft, [0.0; 3]);
        }
        let lets = self.b(35.0);
        s.shuts(a.limb, lets, 0.8, 16.0, 12.0, Ease::Soft);
        s.go(self.needle, Dof::RZ, lets, 0.6, needle(0.0) + 1.4, Ease::Soft);
        s.holds(rig, self.l.arm, wood, g, lets + 0.55);
        let there = Affine3A::from_translation(self.q.at) * to * Affine3A::from_rotation_translation(q, o);
        let (tip, _, _) = crate::phrases::tool_for(rig, self.l.arm, g, there);
        self.l.t = self.l.t.max(lets + 0.6);
        s.to(&mut self.l, Spot::At(tip + V(-0.03, 0.22, 0.0)), 0.6, Ease::Soft);
        s.puts_back(rig, &mut self.l, wood, g, made_at(rig, wood), self.b(38.0), 1.7, "arm.mill.hook");
        // ---- a clock spring is wound in at the wrist
        let (spring, key) = (self.id("spring"), self.id("spring.key"));
        let kg = held([0.0, 0.080, 0.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]);
        s.fetches(rig, &mut self.r, spring, kg, made_at(rig, spring), self.b(33.6), 1.1, "arm.mill.take");
        let (wr, _) = parts(to);
        let palm_up = to.transform_vector3(Vec3::X * -a.sign()).y > 0.5;
        let seat = self.on(wr + V(0.0, 0.040 * k, 0.0));
        s.carries(rig, &mut self.r, kg, Affine3A::from_translation(seat + Vec3::Y * 0.10), self.b(34.4), 0.8, Ease::Soft, [0.0, 0.08, 0.0]);
        s.carries(rig, &mut self.r, kg, Affine3A::from_translation(seat), self.b(34.8), 0.35, Ease::Oil, [0.0; 3]);
        let _ = palm_up;
        let turns = 5;
        for i in 0..turns {
            let t = self.b(35.2 + 0.6 * i as f32);
            let roll = s.rolls(self.r.arm);
            s.go(key, Dof::RY, t, 0.30, -150.0 * (i + 1) as f32, Ease::Snap);
            s.roll(&Hand { arm: self.r.arm, t }, roll + 75.0, 0.30, Ease::Snap);
            s.roll(&Hand { arm: self.r.arm, t: t + 0.32 }, roll, 0.26, Ease::Soft);
            s.sound(t, "arm.mill.wind", Spot::At(seat), 0.5, 0.9 + 0.06 * i as f32);
            s.bends(a.limb, FINGERS, t, 0.25, Some(16.0 + 5.0 * (i + 1) as f32 * if i % 2 == 0 { 1.0 } else { 0.3 }), Ease::Snap);
        }
        let done = self.b(38.4);
        { let (o, q) = parts(to.inverse() * Affine3A::from_translation(-self.q.at) * Affine3A::from_translation(seat)); s.rides(rig, spring, done, 0.03, hold(self, o), q, Ease::Line, [0.0; 3]); }
        s.bends(a.limb, FINGERS, done, 0.5, Some(lies(self.kind).bend[2]), Ease::Soft);
        s.bends(a.limb, THUMB, done, 0.5, Some(lies(self.kind).bend[3]), Ease::Soft);
        s.bends(a.limb, WRIST, done, 0.5, Some(lies(self.kind).bend[1]), Ease::Soft);
        // ---- and the collar goes on
        s.open(&self.r, 0.9, 0.2, Ease::Out);
        s.shown(key, done + 0.1, 0.05, false);
        self.collar(s, 1, self.b(39.9), &a, if share == Share::Hand { 0.095 * k } else { self.from_wrist(share) - 0.02 });
        let end = self.b(40.1);
        for (j, b) in v.iter().enumerate().skip(1) { let l = lies(self.kind).bend; for (n, q) in [(WRIST, 1), (FINGERS, 2), (THUMB, 3)] { s.bends(b.limb, n, done + 0.2 * j as f32, 0.6, Some(l[q]), Ease::Soft); } }
        self.made(s, end, &v.iter().map(|a| a.n).collect::<Vec<_>>());
        for b in ["spring", "cuff1"] { self.given(s, self.id(b), end + 0.05); }
        for i in 0..2 { s.shown(self.id(&format!("end.b{i}")), end + 0.05, 0.05, false); }
        s.shown(key, end + 1.0, 0.05, true);
        s.go(self.id("cuff1.jaw"), Dof::RY, end + 1.0, 0.05, 96.0, Ease::Line);
        if !asked.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(31.5), end, Spot::thing(a.n), Spot::On(rig.arms[self.r.arm].tool, Vec3::ZERO), [!v.iter().any(|a| a.side == 0), !v.iter().any(|a| a.side == 1)]); }
        self.bows(s, self.b(26.2), 1.4, V(0.24, 1.92, -0.08), self.on(V(0.05, 0.85, 0.0)), 1.0);
        self.bows(s, self.b(29.6), 1.0, V(0.22, 1.80, -0.14), self.on(V(-0.60, 1.35, 0.0)), 1.0);
        self.bows(s, self.b(33.4), 1.4, V(0.20, 1.88, -0.10), self.on(V(-0.15, 0.85, 0.0)), 1.0);
        end
    }
    /// A brass collar is let down over a forearm that lies on the cloth, so far up from its wrist, and shuts at that second.
    fn collar(&mut self, s: &mut Score, i: usize, t: f32, a: &Arm, high: f32) {
        let rig = self.rig;
        let c = self.id(&format!("cuff{i}"));
        // (by its hinge, which is on top)
        let g = held([-0.052, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        s.fetches(rig, &mut self.r, c, g, made_at(rig, c), t - 1.15, 0.9, "arm.mill.clip");
        let w = self.rests_at(a);
        let along = w.transform_vector3(Vec3::Y);
        let at = self.on(parts(w * Affine3A::from_translation(Vec3::Y * high)).0);
        // (its axis along the arm, its hinge up)
        let x = |d: f32| stood(at + Vec3::Y * d, if along.x < 0.0 { -along } else { along }, DOWN);
        s.carries(rig, &mut self.r, g, x(0.12), t - 0.40, 0.75, Ease::Soft, [0.0, 0.10, 0.0]);
        s.carries(rig, &mut self.r, g, x(0.0), t - 0.12, 0.28, Ease::Oil, [0.0; 3]);
        let (o, q) = parts(w.inverse() * Affine3A::from_translation(-self.q.at) * x(0.0));
        s.rides(rig, c, t - 0.05, 0.03, Spot::Thing(a.n, o - Vec3::Y * self.from_wrist(a.share)), q, Ease::Line, [0.0; 3]);
        s.go(self.id(&format!("cuff{i}.jaw")), Dof::RY, t, 0.16, 0.0, Ease::Hit);
        s.sound(t + 0.14, "arm.mill.collar", Spot::At(at), 0.8, 1.05);
        s.open(&self.r, 1.0, 0.18, Ease::Out);
    }

    /// *Fold your hands.* For a roadster: both come round the collar in which the steering is going to turn, the one shut over the other, and there they stay.
    fn fold(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = self.arms(s, &[1, 0], Share::All, 12.0);
        // (the iron came with the table, and stands on it: a crank at the street, and in front of her the collar)
        let l = lies(kind_of("roadster"));
        s.work = Some(s.making(Spot::On(self.q.root, Vec3::from(l.at)), l.turn));
        self.off_the_belt(s, &v);
        let collar = Vec3::from(l.at) + V(self.u + self.f + 0.055 * k, 0.0, -l.at[2]);
        // how a wrist is, either side of it; the left one a hand higher
        let at = |side: usize, open: f32| collar + V(0.060 * k + open * 0.6, if side == 0 { 0.060 * k } else { -0.020 * k }, (if side == 0 { 1.0 } else { -1.0 }) * (0.040 * k + open));
        let palm = |side: usize| if side == 0 { V(0.0, 0.0, -1.0) } else { V(0.0, 0.0, 1.0) };
        // ---- both arms are laid along it: the machine has her by the forearms
        for (a, h) in v.iter().zip([1usize, 0]) {
            let _ = h;
            let hand = if a.side == 1 { &mut self.l } else { &mut self.r };
            let hold = if a.loose { Spot::Thing(a.n, Vec3::NEG_Y * (self.u + self.f - 0.11 * k)) } else { Spot::limb(a.wrist(), [0.0, 0.11 * k, 0.0]) };
            s.open(hand, 1.0, 0.3, Ease::Out);
            s.point(hand, Way::Dir(V(if a.side == 1 { 0.32 } else { -0.32 }, -0.90, -0.30).normalize()), 1.0);
            s.by(hand, self.b(1.6), 1.7, hold, Ease::Soft, [0.0, 0.1, 0.0]);
            s.open(hand, 0.12, 0.2, Ease::Hit);
            s.sound(self.b(1.6), "arm.mill.felt", hold, 0.5, 0.9);
            s.by(hand, self.b(6.0), beats(3.6), hold, Ease::Line, [0.0; 3]);
            s.open(hand, 1.0, 0.25, Ease::Out);
            s.wait(hand, 0.2);
        }
        for a in &v { for (j, d) in [(WRIST, 0.0), (FINGERS, 6.0), (THUMB, 4.0)] { s.bends(a.limb, j, self.b(1.8), 0.8, Some(d), Ease::Soft); } self.goes_to(s, a, self.b(2.0), beats(3.4), at(a.side, 0.075), Vec3::X, palm(a.side), Ease::Soft, [0.0, 0.07, 0.0]); }
        for h in [&mut self.l, &mut self.r] { let x = if h.arm == rig.arm("l") { -0.55 } else { 0.62 }; s.by(h, self.b(7.6), 1.4, Spot::At(V(x, 1.75, -0.35)), Ease::Soft, [0.0; 3]); }
        let ask = self.asks_her(s, 6.0, 17.5, ["fold", "fold, again", "fold, last"]);
        // ---- the right one, and over it the left
        for (i, a) in v.iter().enumerate() {
            let t = ask.t + 0.55 * i as f32;
            let long = if ask.helped || ask.nobody { 1.2 } else { 0.8 };
            if ask.helped || (ask.nobody && i == 0) { self.helps(s, a, t, long); }
            self.goes_to(s, a, t, long, at(a.side, 0.0), Vec3::X, palm(a.side), Ease::Soft, [0.0; 3]);
            self.wrist_is(a, at(a.side, 0.0), Vec3::X, palm(a.side));
            s.shuts(a.limb, t + long * 0.75, 0.45, 60.0, 38.0, Ease::Soft);
            s.bends(a.limb, WRIST, t + long * 0.6, 0.4, Some(12.0), Ease::Soft);
            s.sound(t + long, "arm.mill.grasp", self.q.on(collar.into()), 0.4, 1.15 - 0.1 * i as f32);
        }
        if ask.helped || ask.nobody { let t = ask.t + 2.2; s.open(&self.r, 1.0, 0.2, Ease::Out); s.by(&mut self.r, t + 0.6, 0.6, Spot::At(V(0.62, 1.75, -0.35)), Ease::Out, [0.0; 3]); }
        let first = ((ask.t + 1.9 - self.t0) / beats(1.0)).ceil();
        self.kilos(s, self.b(first), 0.5, 11.0);
        s.say(self.b(first) + 0.4, Voice::Head, "beautifully");
        self.kilos(s, self.b(21.0_f32.max(first + 1.0)), 0.5, 16.0);
        self.kilos(s, self.b(23.4), 0.5, 21.0);
        s.say(self.b(24.2), Voice::Head, "another five");
        for a in &v { s.shuts(a.limb, self.b(23.2), 0.8, 72.0, 48.0, Ease::Soft); s.shuts(a.limb, self.b(25.4), 0.7, 80.0, 55.0, Ease::Soft); }
        if !ask.nobody { s.say(self.b(25.6), Voice::Victim, "harder"); }
        // ---- twenty-six, and five pins
        let blow = self.b(27.0);
        let lead = v[0];
        let face = Affine3A::from_translation(self.on(collar + V(0.0, 0.060 * k + 0.045 * k, 0.0))) * Affine3A::from_rotation_y(PI * 0.5);
        self.strikes(s, self.b(21.0), blow, face, None, &lead, Some(12.0));
        self.kilos(s, blow, 0.08, 26.0);
        s.say(blow + 1.1, Voice::Head, "keep it so");
        // ---- the other one leans on it with all it has; and it carries
        s.point(&self.l, Way::DOWN, 0.8);
        s.roll(&self.l, 90.0, 0.8, Ease::Soft);
        s.open(&self.l, 0.30, 0.4, Ease::Soft);
        let top = self.on(collar + V(0.0, 0.060 * k + 0.055 * k + 0.02, 0.0));
        s.by(&mut self.l, self.b(29.0), 1.3, Spot::At(top + Vec3::Y * 0.10), Ease::Soft, [0.0, 0.1, 0.0]);
        for (i, t) in [self.b(29.6), self.b(30.6), self.b(31.6)].into_iter().enumerate() {
            s.by(&mut self.l, t, 0.35, Spot::At(top - Vec3::Y * 0.004 * i as f32), Ease::Hit, [0.0; 3]);
            s.shake(&self.l, 0.5, 0.004, 14.0);
            s.sound(t, "arm.mill.lean", Spot::At(top), 0.6, 0.95 - 0.06 * i as f32);
            s.sound(t + 0.2, "arm.mill.groan", self.q.on([-0.2, 0.6, 0.0]), 0.35, 1.0);
            s.go(self.needle, Dof::RZ, t, 0.12, needle(29.0 + i as f32), Ease::Hit);
            s.go(self.needle, Dof::RZ, t + 0.25, 0.5, needle(26.0), Ease::Soft);
            s.wait(&mut self.l, 0.35);
            s.by(&mut self.l, t + 0.62, 0.25, Spot::At(top + Vec3::Y * 0.07), Ease::Out, [0.0; 3]);
        }
        s.say(self.b(32.2), Voice::Head, "it carries");
        // ---- two bolts at either shoulder; and the balls go into two cups at the crank
        let [rs, _] = self.joints_at(1, at(1, 0.0));
        let [ls, _] = self.joints_at(0, at(0, 0.0));
        let off = [self.b(33.2), self.b(35.4)];
        if !lead.loose {
            s.open(&self.r, 0.5, 0.3, Ease::Soft);
            s.point(&self.r, Way::Dir(V(-0.22, -0.85, -0.48).normalize()), 0.8);
            for (i, p) in [rs, ls].into_iter().enumerate() {
                for j in 0..2 {
                    let t = off[i] - beats(1.0 - 0.8 * j as f32);
                    let q = Spot::At(self.on(p + V(0.0, 0.055 + 0.02 * j as f32, 0.02 - 0.04 * j as f32)));
                    s.by(&mut self.r, t - 0.12, 0.7, q, Ease::Soft, [0.0, 0.08, 0.0]);
                    let roll = s.rolls(self.r.arm);
                    s.roll(&self.r, roll + 80.0, 0.30, Ease::Snap);
                    s.sound(t, "arm.mill.bolt", q, 0.6, 1.0 + 0.1 * j as f32);
                    s.fx(t, 0.12, Fx::Shards, q, [0.0, 1.0, 0.0], 0.3);
                    s.wait(&mut self.r, 0.3);
                    s.roll(&self.r, roll, 0.25, Ease::Soft);
                }
            }
            for (i, a) in v.iter().enumerate() {
                let t = off[i] + 0.15;
                s.bends(a.limb, ELBOW, t - 0.02, 0.01, Some(self.elbow_at(a.side, at(a.side, 0.0))), Ease::Line);
                s.deed(t, Deed::Loose(a.part, a.n));
                s.sound(t, "arm.mill.joint", Spot::limb(a.shoulder(), [0.0; 3]), 0.8, 0.85);
                s.fx(t, 0.5, Fx::Oil, Spot::limb(a.shoulder(), [0.0; 3]), [0.0, -1.0, 0.0], 0.5);
                s.cue(t, What::Hurt(0.6));
            }
        }
        // (they turn about the collar, as oars are shipped, hands where they are: past the hall, and lie along the iron)
        for (i, a) in v.iter().enumerate() {
            let t = off[i] + 0.25;
            let way = |deg: f32| { let q = Quat::from_rotation_y(deg.to_radians()); Affine3A::from_translation(collar) * Affine3A::from_quat(q) * Affine3A::from_translation(-collar) * turned(a.side, at(a.side, 0.0), Vec3::X, palm(a.side)) };
            // (the right one goes round by the hall, the left by the wall)
            let s_ = if a.side == 1 { 1.0 } else { -1.0 };
            s.bends(a.limb, ELBOW, t, 0.7, Some(4.0), Ease::Soft);
            let e = self.lay(s, a, t, beats(0.75), way(88.0 * s_), Ease::In, [0.0, 0.04, 0.0]);
            // (their wrists lie where they were; what goes round is all the rest. And in the end each is on the side it will be on)
            let e = self.lay(s, a, e, beats(0.75), { let r = self.rests_at(a); let w = way(180.0 * s_); Affine3A { matrix3: r.matrix3, translation: w.translation } }, Ease::Out, [0.0, 0.02, 0.0]);
            s.sound(e, "arm.mill.home", self.q.on([-0.45, 0.85, 0.0]), 0.7, 0.9);
            let cap = self.id(&format!("cap{i}"));
            s.rides(rig, cap, 0.0, 0.0, Spot::Thing(a.n, V(0.0, 0.012, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(cap, e, 0.08, true);
            if !a.loose { self.drawn(s, i, e + 0.05, a, (Spot::On(self.q.root, V(-0.52, 0.800, 0.05 * -s_)), Quat::from_rotation_z(0.5))); }
        }
        if !ask.nobody { s.sees(0, off[0] + 0.3, Some(Spot::thing(v[0].n))); s.say(off[0] + 0.9, Voice::Victim, "nothing there"); s.say(self.b(38.2), Voice::Victim, "there they are"); }
        // ---- solder runs into the knuckles
        let (iron, bead) = (self.id("solder"), self.id("bead"));
        let g = held([0.0, 0.0, 0.055], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]);
        s.fetches(rig, &mut self.l, iron, g, made_at(rig, iron), self.b(37.8), 1.6, "arm.mill.take");
        for (i, (dy, t)) in [(0.055f32, 39.0f32), (0.020, 40.2), (-0.020, 41.4)].into_iter().enumerate() {
            let p = self.on(collar + V(-0.045 * k, dy * k + 0.01, -0.050 * k));
            // (its copper end is at -z of it, and looks down there)
            let x = Affine3A::from_translation(p) * Affine3A::from_rotation_x(-0.85) * Affine3A::from_rotation_y(0.5) * Affine3A::from_translation(V(0.0, 0.0, 0.130));
            s.carries(rig, &mut self.l, g, Affine3A::from_translation(V(0.0, 0.07, 0.03)) * x, self.b(t) - 0.3, 0.8, Ease::Soft, [0.0; 3]);
            s.carries(rig, &mut self.l, g, x, self.b(t), 0.28, Ease::Oil, [0.0; 3]);
            s.sound(self.b(t), "arm.mill.solder", Spot::At(p), 0.7, 1.0 + 0.05 * i as f32);
            s.fx(self.b(t), 0.7, Fx::Steam, Spot::At(p), [0.0, 1.0, 0.0], 0.3);
            s.rides(rig, bead, self.b(t) - 0.02, 0.01, Spot::At(p), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(bead, self.b(t), 0.10, true);
            s.go(bead, Dof::Y, self.b(t) + 0.1, 0.5, -0.03, Ease::Oil);
            s.shown(bead, self.b(t) + 0.75, 0.2, false);
            s.go(bead, Dof::Y, self.b(t) + 0.98, 0.01, 0.0, Ease::Line);
            if i == 0 && !ask.nobody { s.say(self.b(t) + 0.3, Voice::Victim, "warm"); }
        }
        s.puts_back(rig, &mut self.l, iron, g, made_at(rig, iron), self.b(43.8), 1.4, "arm.mill.set");
        // ---- six leads, one a beat: first those that move, then those that feel
        self.takes_snips(s, self.b(44.8));
        s.say(self.b(45.0), Voice::Head, "first those that move");
        for i in 0..6 {
            let t = self.b(46.0 + i as f32);
            let (side, j) = (i % 2, i / 2);
            if !v[side].loose { self.bites(s, t, beats(1.0) - 0.25, side, j, self.q.on([-0.48, 0.86, if side == 0 { 0.05 } else { -0.05 }])); }
            if i == 3 { s.say(t + 0.3, Voice::Head, "now those that feel"); }
        }
        for (i, a) in v.iter().enumerate() { if !a.loose { s.deed(self.b(50.0 + i as f32) + 0.05, Deed::Off(a.part, a.n)); } }
        if !ask.nobody { s.say(self.b(50.2), Voice::Victim, "holding on"); s.sees(0, self.b(45.4), Some(self.q.on(collar.into()))); s.sees(0, self.b(51.4), Some(self.q.over_there())); }
        self.snips_back(s, self.b(52.8));
        // ---- does it steer?
        let end = self.b(54.4);
        s.sound(end, "arm.mill.hook_home", self.q.on(collar.into()), 0.7, 0.95);
        self.made(s, end, &[v[0].n, v[1].n]);
        for b in ["pin0", "pin1", "pin2", "pin3", "pin4"] { self.given(s, self.id(b), end + 0.05); }
        for n in ["cap0", "cap1", "end.a0", "end.a1", "end.b0", "end.b1"] { s.shown(self.id(n), end + 0.04, 0.05, false); }
        self.bows(s, self.b(28.6), 1.2, V(0.30, 1.84, -0.10), self.on(collar), 1.0);
        self.bows(s, self.b(34.0), 1.4, V(0.10, 1.95, -0.02), self.on(V(-0.45, 1.3, 0.0)), 1.0);
        self.bows(s, self.b(45.0), 1.6, V(0.30, 1.80, -0.12), self.on(V(-0.55, 1.3, 0.0)), 1.0);
        if !ask.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(41.8), self.b(45.0), self.q.on(collar.into()), Spot::On(rig.arms[self.l.arm].tool, Vec3::ZERO), [false; 2]); }
        end
    }

    /// *Hold this.* For a helve: the iron comes into the palm, and a pin through both.
    fn blade(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let k = self.k;
        let v = { let m = self.meant(); self.arms(s, &m[..1], Share::All, 0.0) };
        let a = v[0];
        s.work = Some(a.n);
        self.off_the_belt(s, &v);
        let sg = a.sign();
        let wr = V(0.02, 0.830, -0.07 * sg);
        let x = Vec3::X;
        // ---- it is laid out for her, palm up; and the iron comes, cold
        self.goes_to(s, &a, self.b(2.4), beats(2.4), wr, x, Vec3::Y, Ease::Soft, [0.0, 0.08, 0.0]);
        self.wrist_is(&a, wr, x, Vec3::Y);
        for (j, d) in [(WRIST, 0.0), (FINGERS, 8.0), (THUMB, 4.0)] { s.bends(a.limb, j, self.b(2.4), 0.8, Some(d), Ease::Soft); }
        let iron = self.id("iron");
        // (its eye at the thumb, which looks to the hall if it is a right one)
        let g = held([0.0, -0.045, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        let across = stood(self.on(wr + V(-0.082 * k, 0.048 * k, 0.0)), Vec3::NEG_Z, Vec3::NEG_X);
        s.fetches(rig, &mut self.l, iron, g, made_at(rig, iron), self.b(3.2), 1.6, "arm.mill.take");
        s.carries(rig, &mut self.l, g, Affine3A::from_translation(V(0.0, 0.30, 0.10)) * across, self.b(5.0), 1.6, Ease::Soft, [0.0, 0.1, 0.0]);
        s.carries(rig, &mut self.l, g, across, self.b(7.0) - 0.2, 0.9, Ease::Oil, [0.0; 3]);
        s.sound(self.b(7.0) - 0.2, "arm.mill.set", self.q.on(wr.into()), 0.5, 0.9);
        s.say(self.b(7.0) + 0.2, Voice::Victim, "cold");
        let ask = self.asks_her(s, 6.6, 17.0, ["hold this", "hold this, again", "hold this, last"]);
        let there = ask.t + if ask.helped || ask.nobody { 1.0 } else { 0.4 };
        if ask.helped || ask.nobody { self.helps(s, &a, ask.t, 0.9); }
        let t = there.max(self.b(7.4));
        s.shuts(a.limb, t, 0.45, 62.0, 44.0, Ease::Soft);
        s.sound(t + 0.3, "arm.mill.grasp", self.q.on(wr.into()), 0.5, 0.95);
        let (o, q) = parts(WHERE.with(|w| w.get()[a.side]).inverse() * Affine3A::from_translation(-self.q.at) * across);
        let on_her = self.at_wrist(&a, Some(0.0), o, q);
        s.rides(rig, iron, t + 0.40, 0.04, on_her.0, on_her.1, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.25, Ease::Out);
        self.l.t = self.l.t.max(t + 0.5);
        s.by(&mut self.l, t + 1.3, 0.7, Spot::At(self.on(V(-0.42, 1.55, 0.50))), Ease::Out, [0.0; 3]);
        if ask.helped || ask.nobody { self.r.t = self.r.t.max(t + 0.6); s.open(&self.r, 1.0, 0.2, Ease::Out); s.by(&mut self.r, t + 1.5, 0.7, Spot::At(self.on(V(0.65, 1.6, 0.45))), Ease::Out, [0.0; 3]); }
        // ---- fourteen, twenty, twenty-five, thirty
        let from = ((t + 0.6 - self.t0) / beats(1.0)).ceil().clamp(8.0, 19.0);
        for (i, kg) in [14.0f32, 20.0, 25.0, 30.0].into_iter().enumerate() {
            let t = self.b(from + (25.0 - from) * i as f32 / 3.0);
            self.kilos(s, t, 0.6, kg);
            s.shuts(a.limb, t - 0.1, 0.7, 66.0 + 7.0 * i as f32, 46.0 + 5.0 * i as f32, Ease::Soft);
            if i == 1 { s.say(t + 0.7, Voice::Head, "another five"); }
            if i == 2 && !ask.nobody { s.say(t + 0.6, Voice::Victim, "harder"); }
        }
        // ---- a pin through fist and iron
        let (nail, ng) = (self.id("nail"), bar(0.030));
        s.fetches(rig, &mut self.r, nail, ng, made_at(rig, nail), self.b(20.2), 1.3, "arm.mill.take");
        let hit = Affine3A::from_translation(self.on(wr + V(-0.082 * k, 0.104 * k, 0.0)));
        let up = |d: f32| Affine3A::from_translation(Vec3::Y * d) * hit;
        s.carries(rig, &mut self.r, ng, up(0.52), self.b(21.8), 1.4, Ease::Soft, [0.0, 0.1, 0.0]);
        for i in 0..4 { s.carries(rig, &mut self.r, ng, up(0.46 - 0.06 * i as f32), self.b(23.0 + i as f32), 0.35, Ease::Notch(2), [0.0; 3]); s.cue(self.b(23.0 + i as f32), What::Dread(0.10)); }
        if !ask.nobody { s.sees(0, self.b(22.0), Some(Spot::On(nail, Vec3::ZERO))); }
        let blow = self.b(27.0);
        s.carries(rig, &mut self.r, ng, up(0.40), blow - 0.18, 0.4, Ease::Out, [0.0; 3]);
        s.carries(rig, &mut self.r, ng, hit, blow, 0.14, Ease::In, [0.0; 3]);
        let here = self.q.on(wr.into());
        s.sound(blow, "arm.mill.blow", here, 1.0, 1.1);
        s.sound(blow + 0.03, "arm.mill.pinned", here, 0.7, 0.8);
        s.cue(blow, What::Jolt(0.18));
        s.cue(blow, What::Hurt(0.8));
        s.fx(blow, 0.2, Fx::Sparks, here, [0.0, 1.0, 0.0], 0.8);
        s.go(self.needle, Dof::RZ, blow, 0.08, needle(34.0), Ease::Hit);
        s.go(self.needle, Dof::RZ, blow + 0.1, 0.9, needle(30.0), Ease::Soft);
        self.stays(s, nail, blow, hit, &a, Some(0.0));
        if !ask.nobody { s.say(blow + 0.3, Voice::Victim, "pinned"); s.fight(0, blow, 0.05, 0.9); s.fight(0, blow + 1.2, 1.5, 0.3); }
        s.open(&self.r, 1.0, 0.2, Ease::Out);
        s.wait(&mut self.r, 0.3);
        // ---- the leads: it is drawn from her by a hand's breadth, and six are bitten through, one a beat
        let part = self.b(29.4);
        let off = self.b(35.0);
        let away = wr + V(-0.10, 0.0, 0.0);
        if !a.loose {
            let hold = Spot::limb(a.wrist(), [0.0, 0.10 * k, 0.0]);
            s.point(&self.l, Way::Dir(V(0.30, -0.88, -0.36).normalize()), 0.8);
            s.by(&mut self.l, self.b(28.9), 1.2, hold, Ease::Soft, [0.0; 3]);
            s.open(&self.l, 0.08, 0.2, Ease::Hit);
            self.takes_snips(s, self.b(28.9));
            s.bends(a.limb, ELBOW, part - 0.02, 0.01, Some(self.elbow_at(a.side, wr)), Ease::Line);
            s.deed(part, Deed::Loose(a.part, a.n));
            s.sound(part, "arm.mill.joint", Spot::limb(a.shoulder(), [0.0; 3]), 0.7, 0.9);
            s.cue(part, What::Hurt(0.6));
            for i in 0..2 { self.drawn(s, i, part, &a, (Spot::limb(a.shoulder(), [0.0; 3]), Quat::from_rotation_x(PI) * Quat::from_rotation_y(0.5 * i as f32))); }
        }
        let gone = Arm { loose: true, ..a };
        // (what is in the hand goes with the thing from here on)
        { let (p, tq) = parts(WHERE.with(|w| w.get()[a.side]).inverse() * Affine3A::from_translation(-self.q.at) * hit); let q2 = self.at_wrist(&gone, None, p, tq); s.rides(rig, nail, part, 0.02, q2.0, q2.1, Ease::Line, [0.0; 3]); let q3 = self.at_wrist(&gone, None, o, q); s.rides(rig, iron, part, 0.02, q3.0, q3.1, Ease::Line, [0.0; 3]); }
        s.bends(a.limb, ELBOW, part, 0.6, Some(0.0), Ease::Soft);
        self.lay(s, &gone, part, 0.6, turned(a.side, away, x, Vec3::Y), Ease::Snap, [0.0; 3]);
        let mid = Spot::Thing(a.n, Vec3::NEG_Y * (self.u + self.f - 0.10 * k));
        s.by(&mut self.l, part + 0.02, 0.02, mid, Ease::Line, [0.0; 3]);
        if !a.loose {
            let gap = self.q.on((away + V(self.u + self.f + 0.05, 0.05, 0.0)).into());
            let mut order = [(0usize, 0usize), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)];
            s.dice.shuffle(&mut order);
            for (n, (i, j)) in order.into_iter().enumerate() { let t = self.b(30.0 + n as f32); self.bites(s, t, beats(1.0) - 0.25, i, j, gap); self.twitches(s, &a, t + 0.03, 87.0); }
            s.deed(off + 0.05, Deed::Off(a.part, a.n));
            for e in ["end.a0", "end.a1"] { s.shown(self.id(e), off + 1.2, 0.1, false); }
            if !ask.nobody { s.sees(0, off + 0.2, Some(Spot::thing(a.n))); s.say(off + 0.4, Voice::Victim, "it won't open"); s.say(off + 2.2, Voice::Head, "no"); }
            self.snips_back(s, self.b(36.8));
        }
        // ---- and it is laid as it will lie from now on
        self.lay(s, &gone, self.b(36.0), beats(2.0), self.rests_at(&a), Ease::Soft, [0.0, 0.10, 0.0]);
        for (j, d) in lies(self.kind).bend.into_iter().enumerate() { s.bends(a.limb, j, self.b(36.0), 0.6, Some(d), Ease::Soft); }
        s.wait(&mut self.l, 0.0);
        s.by(&mut self.l, self.b(38.0), beats(2.0), mid, Ease::Line, [0.0; 3]);
        s.open(&self.l, 1.0, 0.2, Ease::Out);
        let end = self.b(39.4);
        self.made(s, end, &[a.n]);
        for b in ["nail", "iron"] { self.given(s, self.id(b), end + 0.05); }
        for b in ["end.b0", "end.b1"] { s.shown(self.id(b), end + 0.05, 0.05, false); }
        self.bows(s, self.b(28.4), 1.2, V(0.26, 1.86, -0.10), self.on(V(-0.60, 1.3, 0.0)), 1.0);
        self.bows(s, self.b(35.6), 1.2, V(0.16, 1.80, -0.14), self.on(V(-0.60, 1.3, 0.0)), 1.1);
        if !ask.nobody { bides(s, &self.q, self.j, self.q.temper, self.b(37.4), end, Spot::thing(a.n), Spot::On(rig.arms[self.l.arm].tool, Vec3::ZERO), [a.side == 1, a.side == 0]); }
        end
    }
