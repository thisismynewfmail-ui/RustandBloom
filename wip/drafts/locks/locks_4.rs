
// ------------------------------------------------------------------------------------------------ what can be asked of it

impl Smith<'_> {
    /// What they have in their hand, under a sleeve, sewn in, or behind their back: one after the other. `keeps`: it is only looked at.
    fn others(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let mut v: Vec<Hid> = self.hid.iter().copied().filter(|h| !matches!(h.at, Nook::Wing(_) | Nook::Last)).collect();
        v.sort_by_key(|h| match h.at { Nook::Behind(_) => 0, Nook::Fist(_) => 1, Nook::Sleeve(_) => 2, _ => 3 });
        let mut t = t;
        for h in v { t = self.finds(s, &h, t, keeps); }
        if s.now(self.part("slot"), Dof::Size, t) > 0.01 { self.unslots(s, t); }
        t
    }
    /// One of those.
    fn finds(&mut self, s: &mut Score, h: &Hid, t: f32, keeps: bool) -> f32 {
        let shows = keeps || self.j.things[h.i as usize].dear > 150 || s.dice.chance(0.25 + 0.4 * self.j.cruel);
        let t = match h.at {
            Nook::Fist(x) => {
                // ---- the hand is shut, and has been since they came. The picks take it, one finger after the other
                s.fist(0, x, 0.4, 0.2, Some(1.0));
                let c = self.place_of(h);
                let side = (self.across() * [-1.0f32, 1.0][x]).x;
                let right = Self::on_side(side);
                self.reaches(s, right, t, 0.5, Spot::At(c + Vec3::new(side.signum() * 0.10, 0.03, 0.0)), c, Way::dir([-side.signum() * 0.9, -0.25, 0.1]), Ease::Soft);
                self.answers(s, t + 0.2, "fist");
                let mut q = self.hand(right).t;
                for u in 0..4 {
                    let hh = self.hand(right);
                    let o = Vec3::new(side.signum() * 0.045, 0.012 - 0.014 * u as f32, 0.010 * (u % 2) as f32);
                    s.to(hh, Spot::At(c + o), 0.13, Ease::Soft);
                    s.open(hh, 0.05, 0.08, Ease::Snap);
                    s.to(hh, Spot::At(c + o + Vec3::new(side.signum() * 0.05, 0.03, 0.0)), 0.20 + 0.15 * self.j.cruel, Ease::Notch(3));
                    q = self.hand(right).t;
                    s.fist(0, x, q - 0.22, 0.20, Some(1.0 - 0.25 * (u + 1) as f32));
                    s.sound(q - 0.05, "arm.mill.finger", Spot::At(c), 0.35, 1.0 + 0.07 * u as f32);
                    if u == 1 { s.size(h.i, q, 0.05, 1.0, Ease::Line); }
                }
                s.cue(q, What::Dread(0.2));
                q
            }
            Nook::Sleeve(x) => { let q = self.slots(s, x, t); s.size(h.i, q - 0.10, 0.05, 1.0, Ease::Line); let at = self.nook(h); s.lay(h.i, q - 0.08, 0.20, at.off([[-1.0f32, 1.0][x] * 0.035, 0.0, 0.0]), h.lies, Ease::Snap, [0.0; 3]); q + 0.15 }
            Nook::Lining => {
                // ---- three stitches at the collar; and it comes up by itself, as a letter does that has been pushed under a door
                let c = self.place_of(h);
                let b = self.back();
                let right = Self::on_side(-self.side);
                self.reaches(s, right, t, 0.5, Spot::At(c + b * 0.10 + Vec3::Y * 0.02), c, Way::Body(J::Chest, Vec3::new(0.0, -0.45, -0.9)), Ease::Stalk);
                self.answers(s, t + 0.3, "lining");
                let hh = self.hand(right);
                s.open(hh, 0.12, 0.15, Ease::Soft);
                for u in 0..3 { let o = self.across() * (-0.045 + 0.045 * u as f32); let hh = self.hand(right); s.to(hh, Spot::At(c + b * 0.025 + o), 0.14, Ease::Soft); s.to(hh, Spot::At(c + b * 0.05 + o + Vec3::Y * 0.02), 0.10, Ease::Hit); s.sound(hh.t, "arm.mill.snip", Spot::At(c), 0.30, 1.2); }
                let q = self.hand(right).t;
                s.size(h.i, q, 0.05, 1.0, Ease::Line);
                let up = Quat::from_rotation_x(FRAC_PI_2 - 0.25);
                let at = self.nook(h);
                s.lay(h.i, q, 0.02, at.off([0.0, -h.wide * 0.6, 0.0]), up * h.lies, Ease::Line, [0.0; 3]);
                let q = s.lay(h.i, q + 0.03, 0.42, at.off([0.0, 0.03, 0.03]), up * h.lies, Ease::Soft, [0.0; 3]);
                s.sound(q - 0.3, "arm.mill.rustle", Spot::At(c), 0.35, 1.1);
                q
            }
            Nook::Behind(x) => { let q = t; self.answers(s, q, "behind"); let _ = x; s.size(h.i, q, 0.15, 1.0, Ease::Line); q + 0.1 }
            _ => t,
        };
        if keeps { self.looks_at(s, h, t) } else { self.has(s, h, t, shows) }
    }
    /// The small frame goes on a sleeve, and its lid springs up. Says when.
    fn slots(&mut self, s: &mut Score, x: usize, t: f32) -> f32 {
        let q = self.part("slot");
        let sx = [-1.0f32, 1.0][x];
        let c = self.at([sx * 0.25, 0.78, 0.0]);
        let side = (self.across() * sx).x.signum();
        let on = Spot::limb([J::ElbowL, J::ElbowR][x], [sx * 0.052 * self.k, -0.125 * self.k, 0.0]);
        // (it looks out from the arm)
        let turn = Quat::from_rotation_y(sx * FRAC_PI_2);
        s.set(q, Dof::Size, 0.02);
        let e = s.rides(self.rig, q, t, 0.45, Spot::At(Vec3::new(0.84, 1.40, 0.10)), Quat::from_rotation_y(-1.5), Ease::Soft, [0.0; 3]);
        let e = if side < 0.0 { s.rides(self.rig, q, e, 0.55, Spot::At(Vec3::new(-0.72, 1.55, -1.10)), Quat::from_rotation_y(1.2), Ease::Soft, [0.0, 0.10, -0.55]) } else { e };
        let e = s.rides(self.rig, q, e, 0.35, on, turn, Ease::Oil, [0.0; 3]);
        let right = Self::on_side(side);
        self.reaches(s, right, e - 0.55, 0.5, Spot::At(c + Vec3::new(side * 0.10, 0.03, 0.0)), c, Way::dir([-side * 0.9, -0.3, 0.1]), Ease::Soft);
        s.sound(e, "arm.mill.clip", on, 0.45, 1.2);
        self.answers(s, e, "sleeve");
        let hh = self.hand(right);
        hh.t = hh.t.max(e);
        s.to(hh, Spot::At(c + Vec3::new(side * 0.065, -0.02, 0.0)), 0.16, Ease::Hit);
        s.to(hh, Spot::At(c + Vec3::new(side * 0.13, 0.05, 0.0)), 0.16, Ease::Out);
        let e = hh.t;
        s.go(self.part("slot.lid"), Dof::RX, e - 0.12, 0.14, -125.0, Ease::Snap);
        s.sound(e - 0.05, "arm.mill.latch", on, 0.4, 1.5);
        e
    }
    fn unslots(&mut self, s: &mut Score, t: f32) {
        let q = self.part("slot");
        s.go(self.part("slot.lid"), Dof::RX, t, 0.12, 0.0, Ease::Hit);
        let e = s.rides(self.rig, q, t + 0.15, 0.45, Spot::At(Vec3::new(0.86, 1.45, 0.05)), Quat::from_rotation_y(-1.5), Ease::Soft, [0.0, 0.2, -0.3]);
        s.returns(self.rig, q, e, 0.45, Ease::Soft, [0.0; 3]);
    }
    /// What is in it is only taken up, turned in the light, and put back where it was.
    fn looks_at(&mut self, s: &mut Score, h: &Hid, t: f32) -> f32 {
        let at = self.nook(h);
        let c = self.place_of(h);
        let side = match h.at { Nook::Wing(n) => (self.across() * [-1.0f32, 1.0][n % 2]).x, Nook::Behind(x) | Nook::Fist(x) | Nook::Sleeve(x) => (self.across() * [-1.0f32, 1.0][x]).x, _ => -self.side };
        let right = Self::on_side(side);
        let quick = self.m.secsish(1.0);
        let top = if h.big { Vec3::Y * h.high * 0.42 } else { Vec3::ZERO };
        let way = match h.at { Nook::Wing(_) | Nook::Last => Way::With(self.gate, Vec3::new(0.0, -0.85, -0.45)), Nook::Lining => Way::Body(J::Chest, Vec3::new(0.0, -0.9, -0.4)), Nook::Behind(_) => Way::DOWN, _ => Way::dir([-side.signum() * 0.8, -0.45, 0.15]) };
        self.reaches(s, right, t, 0.40 * quick, Spot::At(c + top + Vec3::Y * 0.13 + self.back() * 0.05), c, way, Ease::Soft);
        let rig = self.rig;
        let hh = self.hand(right);
        s.open(hh, if h.big { 1.0 } else { 0.7 }, 0.15, Ease::Soft);
        s.to(hh, if h.big { Spot::At(c + top) } else { at }, 0.20 * quick, Ease::Soft);
        s.open(hh, if h.big { 0.55 } else { 0.10 }, 0.10, Ease::Snap);
        let hold = Spot::On(rig.arms[hh.arm].tool, Vec3::new(0.0, -PICK - if h.big { h.high * 0.42 } else { 0.004 }, 0.0));
        s.size(h.i, hh.t - 0.05, 0.05, 1.0, Ease::Line);
        s.lay(h.i, hh.t, 0.10, hold, if h.big { Quat::IDENTITY } else { h.lies }, Ease::Soft, [0.0; 3]);
        s.wait(hh, 0.10);
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.20 + self.back() * 0.12), 0.24 * quick, Ease::Soft);
        let hh = self.hand(right);
        let d = s.dice.range(60.0, 150.0) * s.dice.sign();
        s.roll(hh, d, 0.45 * quick, Ease::Soft);
        s.wait(hh, (0.45 + 0.35 * self.j.cruel) * quick);
        let q = hh.t;
        s.roll(hh, 0.0, 0.25 * quick, Ease::Soft);
        if self.j.awake { s.sees(0, q - 0.4, Some(Spot::thing(h.i))); }
        self.blinks(s, q - 0.2, 1.5);
        let hh = self.hand(right);
        s.to(hh, if h.big { Spot::At(c + top) } else { at }, 0.26 * quick, Ease::Soft);
        s.lay(h.i, hh.t - 0.02, 0.08, at, self.lies(h), Ease::Soft, [0.0; 3]);
        let hh = self.hand(right);
        s.open(hh, 0.8, 0.12, Ease::Out);
        s.wait(hh, 0.07);
        s.to(hh, Spot::At(c + top + Vec3::Y * 0.16 + self.back() * 0.08), 0.20 * quick, Ease::Out);
        let end = self.hand(right).t;
        match h.at {
            Nook::Fist(x) => { s.fist(0, x, end - 0.1, 0.25, Some(1.0)); s.size(h.i, end + 0.15, 0.05, 0.0, Ease::Line); }
            Nook::Lining => { let e = s.lay(h.i, end - 0.05, 0.30, at.off([0.0, -h.wide * 0.8, 0.0]), Quat::from_rotation_x(FRAC_PI_2 - 0.25) * h.lies, Ease::Soft, [0.0; 3]); s.size(h.i, e, 0.05, 0.0, Ease::Line); }
            Nook::Sleeve(_) | Nook::Behind(_) => { s.size(h.i, end, 0.12, 0.0, Ease::Line); }
            _ => {}
        }
        end
    }
    /// The one behind all the others. Nobody has said that there is one. The disc is laid between the wings; and it comes, slowly, by itself.
    fn last_one(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let g = self.gate;
        let b = self.part("last");
        let h = self.hid.iter().copied().find(|h| h.at == Nook::Last);
        self.disc.t = self.disc.t.max(t - 0.5);
        s.point(&self.disc, Way::With(g, Vec3::NEG_Z), 0.4);
        s.over(&mut self.disc, Spot::on(g, [0.0, 0.02, 0.22]), 0.50, Ease::Soft, [0.0, 0.12, 0.0]);
        s.to(&mut self.disc, Spot::on(g, [0.0, 0.0, 0.035]), 0.30, Ease::Stalk);
        s.wait(&mut self.disc, 0.35 + 0.6 * self.j.cruel);
        let q = self.disc.t;
        self.pricks(s, q - 0.25, 1.4);
        self.blinks(s, q - 0.2, 2.2);
        s.sound(q - 0.3, "arm.mill.beat", Spot::on(g, [0.0; 3]), 0.35, 1.2);
        s.to(&mut self.disc, Spot::on(g, [0.0, 0.17, 0.34]), 0.28, Ease::Out);
        self.says(s, q, "last");
        let long = 0.9 + 0.8 * self.j.cruel;
        s.shown(b, q, 0.05, true);
        let e = s.go(b, Dof::Z, q + 0.05, long, 0.265, Ease::Notch(3));
        for u in 0..3 { s.sound(q + 0.05 + long * (u as f32 + 0.3) / 3.0, "arm.mill.drawer", Spot::on(b, [0.0; 3]), 0.35, 1.5 - 0.15 * u as f32); }
        s.cue(e, What::Dread(0.35));
        let end = if let Some(h) = h {
            s.size(h.i, q + 0.10, 0.05, 1.0, Ease::Line);
            self.answers(s, q + 0.3, "last");
            if keeps { self.looks_at(s, &h, e + 0.1) } else { self.has(s, &h, e + 0.1 + 0.3 * self.j.cruel, true) }
        } else {
            // ---- it is empty. But something has lain there, and for a long time
            let right = Self::on_side(-self.side);
            self.reaches(s, right, e - 0.3, 0.4, Spot::on(b, [0.0, 0.12, 0.05]), self.at([0.0, 1.1, 0.2]), Way::With(g, Vec3::new(0.0, -0.9, -0.35)), Ease::Soft);
            let hh = self.hand(right);
            s.open(hh, 0.12, 0.2, Ease::Soft);
            for u in 0..3 { s.to(hh, Spot::on(b, [0.0, -0.012, 0.02 - 0.02 * u as f32]), 0.16, Ease::Soft); s.to(hh, Spot::on(b, [0.0, 0.03, 0.02 - 0.02 * u as f32]), 0.16, Ease::Soft); }
            self.answers(s, e + 0.4, "empty");
            let q = self.hand(right).t;
            s.to(self.hand(right), Spot::on(b, [0.0, 0.20, 0.12]), 0.3, Ease::Out);
            q + 0.3
        };
        let q = s.go(b, Dof::Z, end - 0.1, 0.5, 0.0, Ease::Soft);
        s.shown(b, q, 0.05, false);
        end.max(q - 0.2)
    }
    /// What is in the drawers, one after another, now the one hand and now the other.
    fn empties(&mut self, s: &mut Score, t: f32, keeps: bool) -> f32 {
        let mut v: Vec<Hid> = self.hid.iter().copied().filter(|h| matches!(h.at, Nook::Wing(_))).collect();
        s.dice.shuffle(&mut v);
        // (both hands are at it at once: the second does not wait until the first has laid down what it has)
        let mut next = [t; 2];
        let mut end = t;
        let mut before = t - 1.0;
        for (n, h) in v.iter().enumerate() {
            let Nook::Wing(w) = h.at else { continue };
            let right = Self::on_side((self.across() * [-1.0f32, 1.0][w % 2]).x);
            let from = next[right as usize].max(before + 0.75 / self.m.tempo);
            let shows = !keeps && (self.j.things[h.i as usize].dear > 170 || n == 0 && self.j.cruel > 0.4);
            before = from;
            let e = if keeps { self.looks_at(s, h, from) } else { self.has(s, h, from, shows) };
            if n % 3 == 1 || v.len() == 1 { self.says(s, from + 0.5, "this"); }
            if n % 3 == 2 || v.len() < 3 && n == 0 { self.answers(s, from + 1.1, "that"); }
            if !keeps {
                // the drawer is tapped at the back, to see whether that was all
                let b = self.part(WINGS[w]);
                s.go(b, Dof::RX, from + 1.0, 0.10, 11.0, Ease::Hit);
                s.go(b, Dof::RX, from + 1.12, 0.3, 0.0, Ease::Soft);
            }
            next[right as usize] = e;
            end = end.max(e);
        }
        end
    }
    /// There is nothing in any of them. Two are looked into, one is turned over and knocked on; the face comes nearer.
    fn finds_nothing(&mut self, s: &mut Score, t: f32) -> f32 {
        self.looks(s, t, 0.7, 34.0, 0.0, 0.28);
        let mut t = t;
        for (u, w) in [s.dice.below(2), 2 + s.dice.below(2), 4 + s.dice.below(2)].into_iter().enumerate() {
            let b = self.part(WINGS[w]);
            let right = Self::on_side((self.across() * [-1.0f32, 1.0][w % 2]).x);
            let c = self.place_of(&Hid { i: 0, sort: 0, at: Nook::Wing(w), lies: Quat::IDENTITY, half: 0.0, wide: 0.0, high: 0.0, big: false });
            self.reaches(s, right, t, 0.40, Spot::On(b, Vec3::new(0.0, 0.13, 0.03)), c, Way::With(self.gate, Vec3::new(0.0, -0.9, -0.35)), Ease::Soft);
            let hh = self.hand(right);
            s.open(hh, 0.35, 0.2, Ease::Soft);
            s.to(hh, Spot::On(b, Vec3::new(-0.04, 0.0, 0.0)), 0.18, Ease::Soft);
            s.to(hh, Spot::On(b, Vec3::new(0.05, 0.0, 0.0)), 0.30, Ease::Soft);
            s.to(hh, Spot::On(b, Vec3::new(0.0, 0.14, 0.05)), 0.20, Ease::Out);
            let q = hh.t;
            if u == 1 {
                s.go(b, Dof::RX, q, 0.30, 165.0, Ease::Snap);
                for v in 0..2 { s.sound(q + 0.34 + 0.16 * v as f32, "arm.mill.knock", Spot::On(b, Vec3::ZERO), 0.4, 1.5); }
                s.go(b, Dof::RX, q + 0.75, 0.30, 0.0, Ease::Soft);
                t = q + 0.55;
            } else { t = q - 0.15; }
        }
        self.says(s, t, "nothing");
        self.looks(s, t + 0.3, 0.8, 26.0, 0.0, 0.10);
        t + 0.3
    }

    /// Key after key. One of them always fits.
    fn key_after_key(&mut self, s: &mut Score) {
        let t = self.begins(s);
        let t = self.others(s, t, false);
        // (whoever has nothing behind a hatch is gone over all the same: how is it to know?)
        let t = self.sounds(s, t + 0.1, false);
        let mut t = self.frames(s, t + 0.05);
        let here = self.hid.iter().filter(|h| matches!(h.at, Nook::Wing(_) | Nook::Last)).count();
        let mut order = [0usize, 1, 2, 3, 4];
        s.dice.shuffle(&mut order);
        let wrong = if here == 0 { 1 } else { (s.dice.int(1, 3) as usize).min(if self.hid.len() > 5 { 1 } else { 3 }) };
        self.says(s, t, "tries");
        for n in &order[..wrong] { t = self.tries(s, *n, t, false); }
        self.answers(s, t, "tries");
        let t = self.tries(s, order[wrong], t, true);
        self.says(s, t + 0.1, "fits");
        s.open(&self.r, 0.8, 0.15, Ease::Out);
        s.to(&mut self.r, Spot::on(self.gate, [0.30, 0.10, 0.42]), 0.35, Ease::Out);
        let t = self.unfolds(s, t + 0.15 + 0.4 * self.j.cruel, false);
        self.answers(s, t - 1.0, "opens");
        self.settles_up(s, t, order[wrong], "done");
    }
    /// All that comes after the doors have gone back: what is in them, the one behind them, shut, off, and away.
    fn settles_up(&mut self, s: &mut Score, t: f32, key: usize, done: &'static str) {
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, t, false) } else { t };
        let t = if self.hid.is_empty() { self.finds_nothing(s, t) } else { t };
        if s.dice.chance(0.7) { s.say(t, Voice::Watcher, "watches"); }
        let t = self.last_one(s, t, false);
        let t = self.folds(s, t);
        let t = self.unframes(s, t);
        self.hangs_back(s, key, t);
        self.ends(s, t, if self.hid.is_empty() { "empty" } else { done });
    }
    /// The key that is still in the lock comes home by itself, when nobody looks.
    fn hangs_back(&self, s: &mut Score, key: usize, t: f32) {
        let b = self.part(TAKEN[key].0);
        s.shown(b, t + 1.0, 0.25, false);
        s.returns(self.rig, b, t + 1.4, 0.02, Ease::Line, [0.0; 3]);
        s.go(b, Dof::RY, t + 1.4, 0.02, 0.0, Ease::Line);
        s.shown(b, t + 1.7, 0.3, true);
    }

    /// By ear. The rings stand still, the lamp is turned down, the hall is asked to be quiet. A disc of bone beside the lock, and two picks; and when all three have given, the doors open by
    /// themselves, as if they had only waited to be asked properly.
    fn by_ear(&mut self, s: &mut Score) {
        let t = self.begins(s);
        let t = self.others(s, t, false);
        let t = self.sounds(s, t + 0.1, true);
        let t = self.frames(s, t + 0.05);
        self.says(s, t, "ear");
        let g = self.gate;
        let i = light(self.rig, "lamp.tool");
        s.lamp(i, t, 0.8, 0.30);
        s.sound(t + 0.2, "arm.mill.hush", Spot::On(self.part("face"), Vec3::ZERO), 0.4, 1.0);
        self.looks(s, t, 1.0, 34.0, 0.0, 0.34);
        self.disc.t = self.disc.t.max(t);
        s.point(&self.disc, Way::With(g, Vec3::NEG_Z), 0.4);
        s.over(&mut self.disc, Spot::on(g, [-0.060, 0.050, 0.14]), 0.6, Ease::Soft, [0.0, 0.12, 0.0]);
        s.to(&mut self.disc, Spot::on(g, [-0.060, 0.050, 0.030]), 0.35, Ease::Stalk);
        // ---- the left hand has the bent one in it and keeps it pressed; the right one feels about
        let c = self.at([0.0, 1.10, 0.2]);
        let hole = |x: f32, y: f32, z: f32| Spot::on(g, [x, y, 0.030 + z]);
        self.reaches(s, false, t + 0.1, 0.6, hole(-0.10, -0.10, 0.16), c, Way::With(g, Vec3::new(0.45, 0.55, -0.75)), Ease::Stalk);
        self.reaches(s, true, t + 0.3, 0.6, hole(0.12, 0.0, 0.18), c, Way::With(g, Vec3::new(-0.35, 0.10, -0.95)), Ease::Stalk);
        for h in [false, true] { let q = self.hand(h); s.open(q, 0.02, 0.3, Ease::Soft); }
        s.to(&mut self.l, hole(-0.006, -0.012, 0.004), 0.45, Ease::Stalk);
        s.to(&mut self.r, hole(0.004, 0.004, 0.006), 0.45, Ease::Stalk);
        let mut t = self.l.t.max(self.r.t).max(self.disc.t);
        s.fight(0, t - 0.5, 0.5, self.j.fight * 0.15);
        self.answers(s, t, "ear");
        // (each of the rings is one of the pins: it goes round, a tooth at a time, until something in there says yes)
        for q in 0..3 {
            let n = s.dice.int(3, 5 + (self.j.cruel * 3.0) as i32);
            let w = s.dice.sign();
            for u in 0..n {
                let was = s.now(self.part(RINGS[q].name), Dof::RZ, t);
                ring(s, self.rig, q, t, 0.12, was + w * [6.0, 7.5, 10.0][q] * if u + 1 == n { -1.0 } else { 1.0 });
                self.r.t = self.r.t.max(t);
                let o = s.dice.range(-12.0, 12.0);
                s.roll(&self.r, o, 0.10, Ease::Soft);
                let (a, b) = (s.dice.range(-0.004, 0.006), s.dice.range(0.002, 0.012));
                s.to(&mut self.r, hole(0.004 + a, 0.004 + b, 0.004), 0.11, Ease::Soft);
                s.sound(t + 0.10, "arm.mill.points", hole(0.0, 0.0, 0.0), 0.14, 1.2 + 0.05 * u as f32);
                t += s.dice.range(0.16, 0.34) * (1.0 + 0.6 * self.j.cruel);
            }
            // ---- one
            s.sound(t, "arm.mill.snick", hole(0.0, 0.0, 0.0), 0.5, 1.0 + 0.15 * q as f32);
            self.blinks(s, t, 1.9);
            self.blink_seam(s, t, 1.8);
            self.l.t = self.l.t.max(t);
            let d = -14.0 * (q + 1) as f32;
            s.roll(&self.l, d, 0.10, Ease::Hit);
            t += 0.35 + 0.35 * self.j.cruel;
        }
        // ---- the hands go away from it, open, as if they had nothing to do with it
        for (right, x) in [(false, -1.0f32), (true, 1.0)] { let h = self.hand(right); h.t = h.t.max(t); s.roll(h, 0.0, 0.4, Ease::Soft); s.open(h, 1.0, 0.5, Ease::Soft); s.to(h, hole(x * 0.42, 0.02, 0.40), 0.55, Ease::Soft); }
        self.disc.t = self.disc.t.max(t);
        s.to(&mut self.disc, hole(-0.10, 0.26, 0.30), 0.5, Ease::Soft);
        s.lamp(i, t + 0.3, 0.8, 1.0);
        let t = self.unfolds(s, t + 0.35 + 0.5 * self.j.cruel, false);
        self.answers(s, t - 1.0, "opens");
        self.settles_up(s, t, 0, "done");
    }

    /// With the bar. There is a queue.
    fn with_the_bar(&mut self, s: &mut Score) {
        self.m.tempo = 1.45;
        let t = self.begins(s);
        self.says(s, t, "bar");
        let t = self.others(s, t, false);
        let t = self.frames(s, t);
        let g = self.gate;
        // ---- it is set at the seam; three times its whole weight; the third time something gives that was not made to
        let at = Spot::on(g, [0.004, 0.035, 0.030]);
        let ways = [Vec3::new(-0.42, -0.30, -0.86), Vec3::new(-0.78, -0.30, -0.55), Vec3::new(-0.94, -0.24, -0.22)];
        let b = &mut self.bar;
        b.t = b.t.max(t - 1.2);
        s.point(b, Way::With(g, ways[0]), 0.6);
        s.over(b, Spot::on(g, [0.20, 0.16, 0.26]), 0.85, Ease::Soft, [0.35, 0.25, -0.25]);
        b.t = b.t.max(t - 0.2);
        s.to(b, at, 0.24, Ease::Hit);
        s.sound(b.t, "arm.mill.set", at, 0.6, 1.3);
        s.cue(b.t, What::Dread(0.4));
        self.answers(s, b.t, "bar");
        let mut q = self.bar.t;
        for u in 0..3 {
            let b = &mut self.bar;
            let long = [0.30f32, 0.36, 0.42][u];
            s.point(b, Way::With(g, ways[(u + 1).min(2)]), long);
            s.shake(b, long, 0.004 + 0.002 * u as f32, 19.0);
            s.wait(b, long);
            q = b.t;
            s.sound(q - long * 0.6, "arm.mill.strain", at, 0.6 + 0.1 * u as f32, 1.0 - 0.08 * u as f32);
            for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.rig.bone(n), Dof::RY, q - long * 0.5, long * 0.5, x * -[4.0, 9.0, 15.0][u], Ease::Hit); }
            s.fx(q - 0.1, 0.25, Fx::Shards, at, [0.3, 0.2, -1.0], 0.5);
            // (they are pulled back by it, and the cuffs hold them)
            if u < 2 { s.point(&self.bar, Way::With(g, ways[0]), 0.16); s.wait(&mut self.bar, 0.18); for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.rig.bone(n), Dof::RY, q + 0.02, 0.14, x * -[1.5, 4.0, 9.0][u], Ease::Soft); } }
        }
        s.sound(q, "arm.mill.crack", at, 1.0, 1.0);
        s.cue(q, What::Jolt(0.18));
        s.cue(q, What::Hurt(0.12));
        s.fx(q, 0.4, Fx::Shards, at, [0.0, 0.5, -1.0], 1.2);
        s.fx(q, 0.5, Fx::Dust, at, [0.0, 0.3, -1.0], 0.8);
        s.to(&mut self.bar, Spot::on(g, [0.46, 0.28, 0.42]), 0.16, Ease::Out);
        let end = self.unfolds(s, q, true);
        self.answers(s, end + 0.1, "opens");
        self.m.tempo = 1.75;
        let b = &mut self.bar;
        b.t = b.t.max(end);
        s.to(b, Spot::At(Vec3::new(1.55, 2.05, -0.10)), 0.6, Ease::Soft);
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, end, false) } else { end };
        let t = if self.hid.is_empty() { self.finds_nothing(s, t) } else { t };
        let t = self.last_one(s, t, false);
        let t = self.folds(s, t);
        // ---- they do not shut any more as they did. The flat of the bar, twice
        let b = &mut self.bar;
        b.t = b.t.max(t - 0.55);
        s.point(b, Way::With(g, Vec3::new(-0.75, -0.10, -0.62)), 0.4);
        s.to(b, Spot::on(g, [0.10, 0.03, 0.20]), 0.45, Ease::Soft);
        s.go(self.part("leaf.r"), Dof::RY, t - 0.05, 0.10, -11.0, Ease::Out);
        for u in 0..2 { let b = &mut self.bar; b.t = b.t.max(t + 0.08); s.to(b, Spot::on(g, [0.05, 0.03, 0.045]), 0.10, Ease::Hit); let q = b.t; s.sound(q, "arm.mill.hammer", at, 0.7, 1.2 + 0.1 * u as f32); s.cue(q, What::Jolt(0.06)); s.go(self.part("leaf.r"), Dof::RY, q, 0.04, [-5.0, 0.0][u], Ease::Line); s.to(&mut self.bar, Spot::on(g, [0.12, 0.05, 0.17]), 0.15, Ease::Out); }
        let q = self.bar.t;
        s.home(&mut self.bar, 1.0);
        let t = self.unframes(s, q);
        s.say(t + 0.4, Voice::Watcher, "watches");
        self.ends(s, t, if self.hid.is_empty() { "empty" } else { "done" });
    }

    /// The one they looked at. The face comes down to theirs, until the hole is an arm's length from their eyes; and one asks. Nobody can help looking.
    fn looked(&mut self, s: &mut Score) {
        let t = self.begins(s);
        let h = self.hid.iter().copied().find(|h| h.i == self.j.place).or_else(|| self.hid.iter().copied().max_by_key(|h| (self.j.things[h.i as usize].dear, h.i)));
        let eyes = self.at([0.0, 1.47, 0.0]);
        let low = (FACE[1] - eyes.y - 0.02).clamp(-0.35, 0.95);
        self.stoops(s, t - 0.3, 1.1, 0.0, 180.0 - self.deg, 0.62, low);
        s.sound(t + 0.2, "arm.mill.breath", Spot::On(self.part("face"), Vec3::ZERO), 0.3, 1.2);
        self.pricks(s, t + 0.6, 2.0);
        self.says(s, t + 0.7, "where");
        let i = light(self.rig, "iris");
        s.lamp(i, t + 0.6, 0.6, 1.7);
        s.go(self.part("iris"), Dof::Size, t + 0.6, 0.6, 0.4, Ease::Soft);
        // ---- they look straight in front of them. For as long as they can
        let hold = 1.3 + 1.0 * self.j.cruel + s.dice.range(0.0, 0.8);
        let face = Spot::On(self.part("iris"), Vec3::new(0.0, 0.0, -0.05));
        s.sees(0, t, Some(face));
        s.eyes(0, t, Some(face));
        self.answers(s, t + 0.7 + hold * 0.5, "where");
        let q = t + 0.7 + hold;
        let Some(h) = h else {
            // (and there is nothing that they could look at)
            for (u, x) in [0.3f32, -0.3, 0.0].into_iter().enumerate() { let q = q + 0.5 * u as f32; s.go(self.part("iris"), Dof::X, q, 0.12, x * 0.07, Ease::Snap); }
            self.says(s, q + 1.5, "nothing");
            self.answers(s, q + 2.6, "empty");
            s.eyes(0, q + 1.6, None);
            self.looks(s, q + 1.9, 0.9, 20.0, 0.0, 0.0);
            s.lamp(i, q + 1.9, 0.6, 1.0);
            s.go(self.part("iris"), Dof::Size, q + 1.9, 0.6, 0.0, Ease::Soft);
            let t = self.sounds(s, q + 2.3, false);
            self.ends(s, t + 0.2, "empty");
            return;
        };
        // ---- there. It was no longer than a blink
        let c = self.place_of(&h);
        s.eyes(0, q, Some(Spot::At(c)));
        s.sees(0, q + 0.02, Some(Spot::At(c.lerp(eyes, 0.25))));
        s.eyes(0, q + 0.45, Some(face));
        s.sees(0, q + 0.5, Some(face));
        s.eyes(0, q + 1.6, None);
        let to = (c - eyes).normalize_or(Vec3::X);
        s.go(self.part("iris"), Dof::X, q + 0.16, 0.08, to.x * 0.026, Ease::Snap);
        s.go(self.part("iris"), Dof::Y, q + 0.16, 0.08, to.y * 0.030, Ease::Snap);
        s.sound(q + 0.17, "arm.mill.eye", Spot::On(self.part("iris"), Vec3::ZERO), 0.4, 1.0);
        s.cue(q + 0.2, What::Dread(0.45));
        self.blinks(s, q + 0.3, 2.2);
        self.says(s, q + 0.7, "there");
        self.answers(s, q + 1.6, "looked");
        s.go(self.part("iris"), Dof::Size, q + 1.1, 0.6, 0.0, Ease::Soft);
        // ---- and it gets that, and nothing else
        let t = q + 1.0;
        if matches!(h.at, Nook::Wing(_) | Nook::Last) {
            for q in &mut self.hid { if q.i == h.i { q.at = Nook::Last; } else if q.at == Nook::Last { q.at = Nook::Wing(0); } }
            let h = Hid { at: Nook::Last, ..h };
            let at = self.nook(&h);
            s.lay(h.i, 0.05, 0.02, at, self.lies(&h), Ease::Line, [0.0; 3]);
            let t = self.frames(s, t);
            let n = s.dice.below(5);
            let t = self.tries(s, n, t, true);
            s.open(&self.r, 0.8, 0.15, Ease::Out);
            s.to(&mut self.r, Spot::on(self.gate, [0.24, 0.10, 0.40]), 0.3, Ease::Out);
            for (n, x) in [("leaf.l", -1.0f32), ("leaf.r", 1.0)] { s.go(self.part(n), Dof::RY, t + 0.15, 0.55, x * -128.0, Ease::Soft); }
            s.shown(self.part("seam"), t + 0.2, 0.15, false);
            s.sound(t + 0.15, "arm.mill.latch", Spot::on(self.gate, [0.0; 3]), 0.6, 1.1);
            let t = self.last_one(s, t + 0.6, false);
            for n in ["leaf.l", "leaf.r"] { s.go(self.part(n), Dof::RY, t, 0.32, 0.0, Ease::Hit); }
            let sm = light(self.rig, "seam");
            s.lamp(sm, t + 0.2, 0.2, 0.0);
            let t = self.unframes(s, t + 0.35);
            self.hangs_back(s, n, t);
            self.looks(s, t - 1.0, 1.0, 20.0, 0.0, 0.05);
            s.lamp(i, t - 1.0, 0.6, 1.0);
            self.ends(s, t, "done");
        } else {
            self.looks(s, t, 1.0, 24.0, 0.0, 0.10);
            s.lamp(i, t, 0.8, 1.0);
            let t = self.finds(s, &h, t, false);
            if matches!(h.at, Nook::Sleeve(_)) { self.unslots(s, t); }
            self.ends(s, t, "done");
        }
    }

    /// Shut again. Every drawer out, every thing taken up and looked at, and laid in again as it lay. Nothing goes. It only has the key now.
    fn shut_again(&mut self, s: &mut Score) {
        let t = self.begins(s);
        self.says(s, t, "shut");
        let t = self.others(s, t, true);
        let t = self.sounds(s, t + 0.1, true);
        let t = self.frames(s, t + 0.05);
        let n = s.dice.below(5);
        let t = self.tries(s, n, t, true);
        self.says(s, t + 0.1, "fits");
        s.open(&self.r, 0.8, 0.15, Ease::Out);
        s.to(&mut self.r, Spot::on(self.gate, [0.30, 0.10, 0.42]), 0.35, Ease::Out);
        let t = self.unfolds(s, t + 0.2, false);
        self.answers(s, t - 1.0, "opens");
        let some = self.hid.iter().any(|h| matches!(h.at, Nook::Wing(_)));
        let t = if some { self.empties(s, t, true) } else { t };
        let t = if self.hid.is_empty() { self.finds_nothing(s, t) } else { t };
        let t = self.last_one(s, t, true);
        s.deed(t, Deed::Ask);
        for h in self.hid.clone() { if matches!(h.at, Nook::Wing(_)) { s.size(h.i, t + 0.55, 0.05, 0.0, Ease::Line); } else if h.at == Nook::Last { s.size(h.i, t + 0.25, 0.05, 0.0, Ease::Line); } }
        let t = self.folds(s, t);
        s.deed(t, Deed::Serve(0));
        // ---- and now the key: back it is turned, twice; out it comes; and it is not given to them
        let key = self.part(TAKEN[n].0);
        let g = self.gate;
        let bow = Spot::on(g, [0.0, 0.004, 0.030 + 0.205]);
        self.reaches(s, true, t - 0.3, 0.45, Spot::on(g, [0.0, 0.004, 0.36]), self.at([0.0, 1.1, 0.3]), Way::With(g, Vec3::NEG_Z), Ease::Soft);
        let r = &mut self.r;
        r.t = r.t.max(t);
        s.to(r, bow, 0.2, Ease::Soft);
        s.open(r, 0.06, 0.1, Ease::Snap);
        for u in 0..2 { let to = -180.0 + 90.0 * (u + 1) as f32; s.go(key, Dof::RY, r.t, 0.28, to, Ease::Hit); s.roll(r, 90.0 * u as f32 - 90.0, 0.28, Ease::Hit); s.wait(r, 0.32); s.sound(r.t - 0.06, "arm.mill.keyturn", bow, 0.55, 1.1 - 0.12 * u as f32); }
        let hold = Spot::On(self.rig.arms[r.arm].tool, Vec3::new(0.0, -PICK + 0.020, 0.0));
        s.rides(self.rig, key, r.t, 0.04, hold, Quat::from_rotation_x(PI), Ease::Line, [0.0; 3]);
        s.wait(r, 0.06);
        s.to(r, Spot::on(g, [0.02, 0.05, 0.42]), 0.25, Ease::Out);
        // (it is shown to them: look, this one)
        let f = Vec3::new(0.42 + 0.08 * self.k, self.at([0.0, 1.44, 0.0]).y.max(0.9), -0.32);
        let r = &mut self.r;
        s.point(r, Way::dir([-0.4, 0.55, 0.25]), 0.4);
        s.over(r, Spot::At(f), 0.6, Ease::Soft, [0.20, 0.05, 0.0]);
        let q = r.t;
        s.wait(r, 0.6 + 0.8 * self.j.cruel);
        if self.j.awake { s.sees(0, q - 0.3, Some(Spot::On(key, Vec3::new(0.0, 0.1, 0.0)))); }
        self.answers(s, q + 0.4, "shut");
        let r = &mut self.r;
        let e = r.t;
        // ---- and hung on the ring
        let was = s.now(self.rig.bone(RINGS[0].name), Dof::RZ, e);
        let to = -TAKEN[n].1 + ((was + TAKEN[n].1) / 360.0).round() * 360.0;
        ring(s, self.rig, 0, e - 0.5, 0.5, to);
        let r = &mut self.r;
        s.point(r, Way::dir([0.35, 0.0, 0.9]), 0.5);
        s.over(r, Spot::At(Vec3::from(HUB) + Vec3::new(RINGS[0].r - 0.02, 0.0, -0.05)), 0.8, Ease::Soft, [0.2, 0.1, 0.0]);
        s.go(key, Dof::RY, r.t - 0.1, 0.1, 0.0, Ease::Line);
        s.returns(self.rig, key, r.t, 0.12, Ease::Soft, [0.0; 3]);
        s.open(r, 0.8, 0.15, Ease::Out);
        s.sound(r.t + 0.1, "arm.mill.hook", Spot::On(key, Vec3::ZERO), 0.45, 1.4);
        s.wait(r, 0.2);
        let t = r.t;
        let t = self.unframes(s, t);
        self.ends(s, t, "kept");
    }
}
