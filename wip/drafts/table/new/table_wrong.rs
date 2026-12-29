
    // ------------------------------------------------------------- what may go wrong in between (`cradle_asks::goes_wrong` chooses)

    /// The lamp that burns over the cloth while the table stands, if it is one of those that belong to it.
    pub fn alight(&self, rig: &Rig) -> Option<usize> {
        lamp_on(rig, if self.lit { "cradle.ring" } else { "cradle.over" })
    }
    /// The light goes down to a thread, comes, goes; and for as long as it is away everybody in the hall listens.
    pub fn gutters(&self, s: &mut Score, rig: &Rig, t: f32, lamp: Option<usize>) {
        let Some(l) = lamp.or_else(|| self.alight(rig)) else { return };
        let at = self.on([-0.17, 1.60, 0.0]);
        let dark = s.dice.range(0.40, 0.85);
        for (a, long, v) in [(0.0, 0.05, 0.12), (0.13, 0.04, 0.80), (0.24, 0.05, 0.03), (0.24 + dark, 0.05, 1.10), (0.38 + dark, 0.06, 0.40), (0.52 + dark, 0.35, 1.0)] { s.lamp(l, t + a, long, v); }
        s.sound(t, "arm.mill.crackle", at, 0.35, 0.9);
        s.sound(t + 0.24 + dark, "arm.mill.relay", at, 0.35, 1.0);
        s.cue(t + 0.3, What::Dread(0.15));
        if self.she { for e in 0..2 { s.lid(0, e, t + 0.30, 0.12, Some(1.25)); s.lid(0, e, t + 1.5 + 0.08 * e as f32, 0.35, None); } }
    }
    /// A hand comes out from under its strap, goes up to where she used to be, and feels for her: beside, and over it, and round the rim. Then it lies down again.
    pub fn feels(&self, s: &mut Score, side: usize, t: f32) {
        let (k, x, w) = (self.k(), if side == 0 { -1.0f32 } else { 1.0 }, [J::WristL, J::WristR][side]);
        let near = |a: f32, b: f32, c: f32| Spot::limb(J::Neck, [a * x * k, b * k, c * k]);
        let l = Limb::On(0, side);
        self.strap(s, side, t, 0.12, false);
        s.palm(0, side, t + 0.1, 0.8, Some(Vec3::new(0.0, 0.0, x)));
        for (j, v) in [(WRIST, 6.0), (FINGERS, 10.0), (THUMB, 8.0)] { s.bends(l, j, t + 0.1, 0.6, Some(v), Ease::Soft); }
        s.pin(0, w, t + 0.12, 0.95, near(0.19, 0.08, -0.05), 1.0, Ease::Soft);
        // (it goes right through where she was)
        s.pin(0, w, t + 1.20, 0.42, near(0.06, 0.15, -0.07), 1.0, Ease::Stalk);
        s.pin(0, w, t + 1.75, 0.40, near(0.15, 0.17, -0.01), 1.0, Ease::Soft);
        s.pin(0, w, t + 2.30, 0.55, near(0.125, 0.015, -0.065), 1.0, Ease::Soft);
        s.bends(l, FINGERS, t + 2.60, 0.3, Some(46.0), Ease::Soft);
        s.sound(t + 2.85, "arm.mill.tap3", near(0.05, 0.0, -0.04), 0.22, 1.5);
        s.sees(0, t + 0.7, Some(self.over_there()));
        self.lies(s, side, t + 3.75, 1.15);
    }
    /// Where a hand of theirs can take hold of their other arm, whose wrist is held there while they lean over so far (all of it as the table is measured); if it can.
    pub fn within(&self, side: usize, wrist: Vec3, leans: f32) -> Option<Vec3> {
        let k = self.k();
        let (sn, c) = leans.to_radians().sin_cos();
        // (their left is at the wall)
        let shoulder = |i: usize| self.sits.seat + Vec3::new(-sn * 0.381 * k, c * 0.381 * k, if i == 0 { 0.206 * k } else { -0.206 * k });
        let up = (shoulder(1 - side) - wrist).normalize_or(Vec3::X);
        [0.07f32, 0.10, 0.13, 0.16].into_iter().map(|o| wrist + up * o * k + Vec3::Y * 0.045 * k).find(|p| p.distance(shoulder(side)) < 0.440 * k)
    }
    /// One hand comes out from under its strap and holds on to the other arm, as one holds on to somebody who is being taken away; until its fingers let go, one after another.
    pub fn holds_on(&self, s: &mut Score, side: usize, t: f32, wrist: Vec3, leans: f32) {
        let Some(at) = self.within(side, wrist, leans) else { return };
        let (l, w) = (Limb::On(0, side), [J::WristL, J::WristR][side]);
        self.strap(s, side, t, 0.12, false);
        s.pin(0, w, t + 0.12, 0.55, Spot::On(self.root, at + Vec3::Y * 0.10), 1.0, Ease::Soft);
        s.pin(0, w, t + 0.68, 0.16, Spot::On(self.root, at), 1.0, Ease::Hit);
        s.palm(0, side, t + 0.12, 0.5, Some(Vec3::NEG_Y));
        s.bends(l, FINGERS, t + 0.15, 0.4, Some(4.0), Ease::Soft);
        s.shuts(l, t + 0.80, 0.16, 62.0, 44.0, Ease::Hit);
        s.sound(t + 0.86, "arm.mill.grasp", Spot::On(self.root, at), 0.40, 1.25);
        s.cue(t + 0.9, What::Hurt(0.1));
        // (it pulls. Nobody is holding anything that would give)
        for i in 0..3 { let u = t + 1.25 + 0.42 * i as f32; s.pin(0, w, u, 0.09, Spot::On(self.root, at + Vec3::new(0.014, 0.010, 0.0)), 1.0, Ease::Out); s.pin(0, w, u + 0.11, 0.18, Spot::On(self.root, at), 1.0, Ease::Soft); }
        s.sees(0, t + 0.5, Some(Spot::On(self.root, at)));
        for (i, v) in [48.0f32, 30.0, 12.0].into_iter().enumerate() { s.bends(l, FINGERS, t + 2.55 + 0.30 * i as f32, 0.12, Some(v), Ease::Snap); s.sound(t + 2.60 + 0.30 * i as f32, "arm.mill.finger", Spot::On(self.root, at), 0.18, 1.0 + 0.1 * i as f32); }
        self.lies(s, side, t + 3.45, 0.75);
    }
    /// The lock under her cup slips, and she nods, as if she had dropped off; and is wound up again, a tooth at a time.
    pub fn nods(&self, s: &mut Score, rig: &Rig, t: f32) {
        let deg = s.dice.range(17.0, 25.0);
        s.go(self.nod, Dof::RZ, t, 0.20, -deg, Ease::Drop);
        s.sound(t, "arm.mill.slip", self.cup(rig), 0.45, 1.1);
        s.sound(t + 0.19, "arm.mill.joint", self.cup(rig), 0.30, 1.3);
        for e in 0..2 { s.lid(0, e, t + 0.14, 0.10, Some(1.25)); s.lid(0, e, t + 1.3, 0.4, None); }
        for i in 0..4 {
            let u = t + 1.15 + s.dice.range(0.40, 0.46) * i as f32;
            s.go(self.nod, Dof::RZ, u, 0.13, -deg * (1.0 - (i + 1) as f32 / 4.0), Ease::Snap);
            s.sound(u + 0.05, "arm.mill.pawl", self.cup(rig), 0.30, 0.95 + 0.06 * i as f32);
        }
    }
    /// Their heels on the rest, one and the other, and the strap over them has to put up with it.
    pub fn drums(&self, s: &mut Score, t: f32, has: u8) {
        let feet: Vec<usize> = [Part::LegL, Part::LegR].iter().enumerate().filter(|(_, p)| has & p.bit() != 0).map(|(i, _)| i).collect();
        let mut u = t;
        let mut i = s.dice.below(2);
        while u < t + 1.9 {
            let f = feet[i % feet.len()];
            let (j, at) = ([J::AnkleL, J::AnkleR][f], self.sits.ankles[f]);
            s.pin(0, j, u, 0.08, Spot::On(self.root, at + Vec3::Y * s.dice.range(0.025, 0.055)), 1.0, Ease::Out);
            s.pin(0, j, u + 0.09, 0.06, Spot::On(self.root, at), 1.0, Ease::Hit);
            s.sound(u + 0.14, "arm.mill.sole", Spot::On(self.root, at), s.dice.range(0.22, 0.40), 1.0);
            u += s.dice.range(0.17, 0.34);
            i += 1;
        }
    }
    /// One of the nine arcs at the collar: everything over there shuts at once, and she knows nothing of it.
    pub fn arcs(&self, s: &mut Score, t: f32, g: super::cradle_asks::Gap) {
        let neck = Spot::limb(J::Neck, [0.0, 0.02, -0.03]);
        s.fx(t, 0.28, crate::score::Fx::Crackle, neck, [0.0, 1.0, 0.0], 0.9);
        s.sound(t, "arm.mill.spark", neck, 0.45, 1.0);
        s.cue(t, What::Hurt(0.15));
        for side in 0..2 {
            if !(g.hands[side] && self.arms[side]) { continue; }
            let l = Limb::On(0, side);
            for (j, v) in [(FINGERS, 88.0), (THUMB, 55.0)] { s.bends(l, j, t, 0.06, Some(v), Ease::Hit); }
            for (j, v) in [(FINGERS, LIES[2]), (THUMB, LIES[3])] { s.bends(l, j, t + 0.45, 0.8, v, Ease::Soft); }
        }
        if g.trunk { self.leans_over(s, t, 0.07, g.leans - 8.0); self.leans_over(s, t + 0.16, 1.0, g.leans); }
        if self.she { for e in 0..2 { s.lid(0, e, t + 0.05, 0.05, Some(0.10)); s.lid(0, e, t + 0.24, 0.10, Some(1.25)); s.lid(0, e, t + 1.2, 0.35, None); } }
    }
    /// It goes over forwards, slowly, as whatever is not thought of does; and then she thinks of it, and it sits up straighter than before.
    pub fn lolls(&self, s: &mut Score, t: f32, leans: f32) {
        self.leans_over(s, t, 1.7, leans + s.dice.range(14.0, 20.0));
        s.sound(t + 0.9, "arm.mill.lean", Spot::limb(J::Chest, [0.0; 3]), 0.28, 1.2);
        s.sees(0, t + 2.1, Some(self.over_there()));
        self.leans_over(s, t + 2.7, 0.35, leans - 4.0);
        s.sound(t + 2.75, "arm.mill.jolted", Spot::limb(J::Chest, [0.0; 3]), 0.35, 1.2);
        self.leans_over(s, t + 3.2, 0.7, leans);
    }
}
