import re,sys
p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/strip.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:100]); 
    if n: assert t.count(a)==n,(a[:100],t.count(a))
    t=t.replace(a,b)
def cut(a,b,new):
    global t
    i=t.index(a); j=t.index(b,i); t=t[:i]+new+t[j:]
# ------------------------------------------------ what it says of itself
r('about: "Shears up the back seams, and into the sack."','about: "The coat in two with the shears, and all of it into the sack."')
r('about: "Hands opened finger by finger, hems felt, seams tapped."','about: "Hands opened finger by finger, the collar turned up, the cuffs shaken out."')
cut("//! over a small round stage","//! order in which it was worn",'''//! over a small round stage under the only honest lamp on the floor something like a crab climbs up and down a spine. It has the hands of a valet. Whoever stands there is relieved of
//! hat and bag, letter, coat and apron, shoes and spectacles, one after another, most politely, and what was theirs goes up into the light on a wire, very fast; or it is hung on an empty hanger in the
''')
# ------------------------------------------------ the apron hangs from its neck
cut("fn pinafore(k: &mut Bench) {","/// What does the work: a shell",'''fn pinafore(k: &mut Bench) {
    let m = cloth(LINEN);
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let w = -0.34;
    k.both(|k| { k.gut(&[(p(0.0, 0.0, 0.03), 0.008), (p(0.055, -0.03, 0.01), 0.008), (p(0.085, -0.15, 0.0), 0.007)], 4, m); });
    k.quad([p(-0.095, -0.15, 0.0), p(-0.115, w, 0.0), p(0.115, w, 0.0), p(0.095, -0.15, 0.0)], None, m.lit(0.94));
    for (a, b, c, d) in [(-0.15f32, -0.05f32, -0.21f32, -0.08f32), (-0.05, 0.05, -0.08, 0.07), (0.05, 0.15, 0.07, 0.21)] { let z = -0.02 - 0.05 * (1.0 - (c + d).abs() * 2.0); k.quad([p(a, w, 0.0), p(c, w - 0.58, z), p(d, w - 0.58, z), p(b, w, 0.0)], None, m); }
    k.beam([-0.17, w, 0.0], [0.17, w, 0.0], 0.012, 0.05, m);
    k.both(|k| { k.gut(&[(p(0.17, w, 0.0), 0.010), (p(0.23, w - 0.12, 0.03), 0.008), (p(0.22, w - 0.34, 0.02), 0.007)], 4, m); });
}

''')
# ------------------------------------------------ the letter is in their cuff
r("""    /// What was in their pocket. It is held up to the lamp.""","""    /// Where somebody has a letter who does not want it to be found: in the cuff of a sleeve; or in the collar, whoever has no sleeve on that side.
    fn pocket(&self, x: f32) -> Vec3 {
        if self.j.has & if x > 0.0 { 8 } else { 4 } != 0 { self.cuff(x) + Vec3::new(-x * 0.035, -0.10, 0.03) } else { self.on([x * 0.09, 0.47, 0.03]) }
    }
    /// What was in their cuff. It is held up to the lamp.""")
r("""        let x = s.dice.sign();
        let h = if s.dice.chance(0.8) { C } else { A };
        let id = self.part(ITEM[PAPER]);
        self.hands[h].t = self.hands[h].t.max(t);
        let at = [x * 0.185, 0.085, -0.045];
        let e = self.takes(s, h, id, Spot::limb(J::Seat, [at[0] * self.big, at[1] * self.big, at[2] * self.big]), Quat::IDENTITY, self.on(at), Vec3::new(x * 0.55, 0.75, -0.35), [0.0; 3]);""","""        let h = if s.dice.chance(0.8) { C } else { A };
        let x = if h == A { 1.0 } else { -1.0f32 };
        let id = self.part(ITEM[PAPER]);
        self.hands[h].t = self.hands[h].t.max(t);
        let at = self.pocket(x);
        let e = self.takes(s, h, id, Spot::At(at), Quat::IDENTITY, at, Vec3::new(x * 0.65, 0.60, -0.45), [0.0; 3]);""")
# ------------------------------------------------ a coat hangs open, and is lifted off by its collar
r("""        self.looks(s, t, Spot::At(self.on([0.0, 0.30, 0.0])));
        // ---- buttons, from the top. (One has to hold still for that)
""","""        self.looks(s, t, Spot::At(self.on([0.0, 0.46, 0.06])));
        // ---- first the collar is turned up, at the nape: one wants to know where it was bought
""")
i=t.index("        s.point(&q, Way::Dir(Vec3::new(-x * 0.55, -0.55, 0.45).normalize()), 0.5);\n        s.open(&q, 0.35, 0.3, Ease::Soft);\n        for i in 0..4 {"); j=t.index('        self.says(s, q.t - 0.4, "coat");',i)
t=t[:i]+'''        let label = Spot::At(self.on([x * 0.045, 0.485, 0.105]));
        s.point(&q, Way::Dir(Vec3::new(-x * 0.35, -0.60, -0.55).normalize()), 0.5);
        s.open(&q, 0.35, 0.3, Ease::Soft);
        s.to(&mut q, label.off([x * 0.10, 0.12, 0.12]), m.secsish(0.9), Ease::Soft);
        s.to(&mut q, label, m.secsish(0.25), Ease::Oil);
        s.open(&q, 0.10, 0.10, Ease::Snap);
        s.sound(q.t + 0.05, "arm.mill.felt", label, 0.4, 1.2);
        s.wait(&mut q, 0.15);
        s.to(&mut q, label.off([0.0, 0.035, 0.045]), m.secsish(0.30), Ease::Soft);
        self.leans_over(s, q.t - 0.3, 0.7, 9.0, 4.0 * x);
        let w = m.secsish(0.5) + 0.8 * j.cruel;
        s.wait(&mut q, w);
        s.to(&mut q, label, 0.14, Ease::Hit);
        self.leans_over(s, q.t, 0.7, 0.0, 0.0);
        s.open(&q, 0.35, 0.10, Ease::Out);
'''+t[j:]
# ------------------------------------------------ the apron: a bow at the nape
r("    /// The bow at their back is undone; the apron is taken off them and folded, and patted.","    /// The bow at their nape is undone; the apron is lifted away by its strap, and folded, and patted.")
r("        let bow = self.on([0.0, 0.165, 0.150]);","        let bow = self.on([0.0, 0.475, 0.115]);")
r("""        // ---- off, from the front
        let e = self.takes(s, C, id, Spot::limb(J::Seat, [0.0, 0.175 * self.big, -0.135 * self.big]), Quat::IDENTITY, self.on([0.0, 0.175, -0.135]), Vec3::new(-0.65, 0.25, -0.70), [0.0; 3]);""","""        // ---- off, by its strap
        let e = self.takes(s, C, id, Spot::limb(J::Seat, self.strap()), Quat::IDENTITY, self.on(STRAP), Vec3::new(-0.70, 0.45, -0.40), [0.0; 3]);""")
r("""        let show = Vec3::new(-0.34, 1.98, -1.06);
        self.brings(s, C, m.secsish(0.8), show, [0.0, -12.0, 0.0], Ease::Oil);""","""        let show = Vec3::new(-0.52, 2.16, -1.06);
        self.brings(s, C, m.secsish(0.8), show, [0.0, -12.0, 0.0], Ease::Oil);""")
r("    /// The bow at their nape is undone;","""    /// Where the strap of an apron lies on them, by which it is held.
    fn strap(&self) -> P3 {
        STRAP.map(|v| v * self.big)
    }
    /// The bow at their nape is undone;""")
r("""/// Parts that are only there when they are wanted.""","""/// The side of the neck, measured from the seat: there the strap of an apron is.
const STRAP: P3 = [-0.085, 0.475, -0.035];
/// Parts that are only there when they are wanted.""")
# ------------------------------------------------ the search: hands, collar, shoulder blades, hair, cuffs
r("                    let place = self.on([x * 0.24, 0.42, -0.27]);","                    let place = self.on([x * 0.33, 0.62, -0.36]);")
r("    /// A fist is opened, finger by finger; fingers go round their collar, and down every seam. Something is always found.","    /// A fist is opened, finger by finger; a collar is turned up, cuffs are shaken out, the shoulder blades are knocked at. Something is always found.")
r("                // ---- round the collar, from the nape to the throat, with two fingers of each hand","                // ---- the collar, from the nape as far as the shoulders, with two fingers of each hand")
r("for p in [[0.085f32, 0.470, 0.050], [0.105, 0.455, -0.030], [0.060, 0.430, -0.110]] {","for p in [[0.075f32, 0.478, 0.070], [0.110, 0.468, 0.025]] {")
r("                // ---- down the back, knock by knock. One of them sounds otherwise","                // ---- between the shoulder blades, knock by knock. One of them sounds otherwise")
r("self.on([0.03 * (i % 2) as f32, 0.38 - 0.10 * i as f32, 0.150])","self.on([0.09 * (i % 2) as f32 - 0.045, 0.40 - 0.036 * i as f32, 0.150])")
r("let at = [0.02f32, 0.38 - 0.10 * bad as f32, 0.12];","let at = [0.02f32, 0.40 - 0.036 * bad as f32, 0.12];")
i=t.index("                // ---- along both arms at once, from the shoulder to the wrist, pinching as it goes"); j=t.index('                    self.says(s, t - 0.7, "arms");',i)
t=t[:i]+'''                // ---- both cuffs at once: turned back, and shaken out. A crumb falls; or a coin
                _ => {
                    for (h, x) in [(A, 1.0f32), (C, -1.0)] {
                        let i = if h == A { 1 } else { 0 };
                        if !arms.contains(&i) { continue; }
                        let cuff = self.cuff(x);
                        let mut q = self.hands[h];
                        q.t = q.t.max(t);
                        s.point(&q, Way::Dir(Vec3::new(-x * 0.9, -0.3, -0.25).normalize()), 0.4);
                        s.open(&q, 0.6, 0.3, Ease::Soft);
                        s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.17, 0.0, 0.08)), m.secsish(0.8), Ease::Soft);
                        s.to(&mut q, Spot::At(cuff + Vec3::new(x * 0.03, -0.08, 0.0)), m.secsish(0.25), Ease::Soft);
                        s.open(&q, 0.12, 0.12, Ease::Snap);
                        s.wait(&mut q, 0.14);
                        for _ in 0..s.dice.int(2, 3) { s.shake(&q, 0.32, 0.012, 13.0); s.sound(q.t, "arm.mill.strap", Spot::At(cuff), 0.4, 1.3); s.wait(&mut q, 0.32); s.wait(&mut q, 0.12); }
                        s.fx(q.t - 0.4, 0.4, Fx::Dust, Spot::At(cuff - Vec3::Y * 0.10), [0.0, -1.0, 0.0], 0.4);
                        s.open(&q, 0.6, 0.12, Ease::Out);
                        self.hands[h] = q;
                        t = t.max(q.t);
                    }
                    if s.dice.chance(0.5) { let x = s.dice.sign(); self.scatters(s, t - 0.5, self.cuff(x) - Vec3::Y * 0.08, 1); }
'''+t[j:]
# ------------------------------------------------ one thing: from where such things are
r("let mut two: Vec<usize> = [SPECS, PAPER, HAT, SHOES, BAG].into_iter()","let mut two: Vec<usize> = [SPECS, PAPER, HAT, BAG].into_iter()")
r("                SHOES => (Spot::limb(J::Seat, [x * 0.2 * b, 0.05, -0.05]), Quat::IDENTITY, self.on([x * 0.2, 0.05, -0.05]), Vec3::new(x * 0.6, 0.6, -0.3)),\n","")
r("                _ => (Spot::limb(J::Seat, [x * 0.185 * b, 0.085 * b, -0.045 * b]), Quat::IDENTITY, self.on([x * 0.185, 0.085, -0.045]), Vec3::new(x * 0.55, 0.75, -0.35)),","                _ => (Spot::At(self.pocket(x)), Quat::IDENTITY, self.pocket(x), Vec3::new(x * 0.65, 0.60, -0.45)),")
t=t.replace("let high = if i == BAG { 0.96 } else if i == SHOES { 0.84 } else { 0.60 };","let high = if i == BAG { 0.96 } else { 0.60 };")
# ------------------------------------------------ and back: the collar is laid straight. Nobody buttons anything
i=t.index("            // buttoned, by somebody who has unbuttoned a great many"); j=t.index("            self.hands[A] = q;\n            self.home(s, A, 0.9);\n            t = q.t;",i)
t=t[:i]+'''            // the collar is laid straight; and once more; and it looks whether it lies
            let mut q = self.hands[A];
            s.open(&q, 0.35, 0.2, Ease::Out);
            s.point(&q, Way::Dir(Vec3::new(-0.45, -0.60, -0.45).normalize()), 0.4);
            for k in 0..3 { let at = Spot::At(self.on([0.10 - 0.02 * k as f32, 0.485, 0.05 - 0.02 * k as f32])); s.to(&mut q, at.off([0.05, 0.07, 0.03]), m.secsish(if k == 0 { 0.7 } else { 0.25 }), Ease::Soft); s.to(&mut q, at, 0.14, Ease::Soft); s.sound(q.t, "arm.mill.felt", at, 0.35, 1.2); }
'''+t[j:]
# ------------------------------------------------ all in one
i=t.index("    /// Turned about, so that they have its face before them; and behind them the shears go down"); j=t.index("        // tied, and patted: one would think that somebody was in it",i)
t=t[:i]+'''    /// No list. Their coat is drawn off them from behind in one pull and held up before them, by both its shoulders; and there it is cut in two, from the collar to the hem, so that it goes into
    /// the sack. The rest goes after it.
    fn sack(&mut self, s: &mut Score) {
        let (m, j, rig, d) = (self.m, self.j, self.rig, self.d);
        let t = self.stands(s);
        self.says(s, t, "sack");
        self.climbs(s, t, 1.0, 2.70);
        self.leans_over(s, t + 0.1, 0.9, 6.0, 0.0);
        self.looks(s, t, Spot::At(self.on([0.0, 0.46, 0.06])));
        let (coat, halves) = (self.part(ITEM[COAT]), [self.part(MORE[3]), self.part(MORE[4])]);
        let (sack, basket) = (self.part(MORE[2]), self.part(BASKET[0]));
        let mouth = Vec3::from(WIRE[0]) + Vec3::new(BESIDE[0], 0.10, 0.0);
        s.rides(rig, sack, 0.0, 0.0, Spot::On(basket, Vec3::Y * 0.10), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(sack, 0.2, 0.05, true);
        s.go(sack, Dof::Wide, 0.0, 0.01, -0.45, Ease::Line);
        let rest: Vec<usize> = [HAT, BAG, APRON].into_iter().filter(|i| self.has & 1 << i != 0).collect();
        let some = (rest.len() + if self.has & 1 << COAT != 0 { 2 } else { 0 }).max(1) as f32;
        let mut full = 0.0;
        if self.has & 1 << COAT != 0 {
            // ---- two hands at the collar, behind them: they only hear it
            self.answers(s, t + 0.9, "back");
            if j.awake { for (dt, x) in [(0.5f32, 0.55f32), (1.1, -0.55)] { s.sees(0, t + dt, Some(Spot::limb(J::Chest, [x, 0.28, -0.12]))); } s.sees(0, t + 1.8, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
            let nape = self.on([0.0, 0.455, 0.085]);
            for (h, x) in [(A, 1.0f32), (C, -1.0)] {
                let mut q = self.hands[h];
                q.t = q.t.max(t + 0.2);
                s.point(&q, Way::Dir(Vec3::new(-x * 0.25, -0.45, -0.85).normalize()), 0.4);
                s.open(&q, 0.7, 0.2, Ease::Soft);
                s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.13, 0.05, 0.16)), m.secsish(0.7), Ease::Soft);
                s.to(&mut q, Spot::At(nape + Vec3::new(x * 0.12, 0.0, 0.0)), m.secsish(0.25), Ease::Soft);
                s.open(&q, 0.08, 0.15, Ease::Snap);
                s.wait(&mut q, 0.20 + 0.7 * j.cruel);
                self.hands[h] = q;
            }
            let t0 = self.hands[A].t.max(self.hands[C].t);
            // ---- both wrists are let go for as long as it takes, and are fetched back
            for i in 0..2 {
                let (x, w) = if i == 0 { (-1.0f32, J::WristL) } else { (1.0, J::WristR) };
                if j.has & [4u8, 8][i] == 0 { continue; }
                d.lets_go(s, w, t0 - 0.05);
                let was = s.pinned(0, w).unwrap_or(Spot::At(self.cuff(x)));
                s.pin(0, w, t0 - 0.05, 0.05, was, 1.0, Ease::Soft);
                let q = s.pin(0, w, t0 + 0.02, 0.30, Spot::At(self.on([x * 0.40, 0.20, 0.10])), 1.0, Ease::Out);
                let q = s.pin(0, w, q + 0.12, m.secsish(0.55), Spot::On(d.cuffs[i], Vec3::ZERO), 1.0, Ease::Soft);
                s.sound(q, "arm.mill.cuff", Spot::At(self.cuff(x)), 0.5, 1.0);
            }
            self.put(s, A, t0 - 0.03, nape, [0.0; 3]);
            for (h, x) in [(A, 1.0f32), (C, -1.0)] { self.hands[h].t = t0; let mut q = self.hands[h]; s.to(&mut q, Spot::On(self.carry[A], Vec3::new(x * 0.12, 0.0, 0.0)), 0.04, Ease::Line); self.hands[h] = q; }
            s.rides(rig, coat, 0.0, 0.0, Spot::limb(J::Chest, [0.0, 0.193 * self.big, 0.075 * self.big]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(coat, t0, 0.02, true);
            s.rides(rig, coat, t0, 0.12, Spot::On(self.carry[A], Vec3::ZERO), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            s.sound(t0 + 0.05, "arm.mill.strap", Spot::On(self.carry[A], Vec3::ZERO), 0.7, 0.8);
            s.cue(t0 + 0.05, What::Hurt(0.08));
            s.deed(t0 + 0.06, Deed::Strip(SHARE[COAT]));
            self.strains(s, t0, 0.8);
            self.brings(s, A, 0.35, nape + Vec3::new(0.0, 0.42, 0.34), [-16.0, 0.0, 0.0], Ease::Snap);
            // ---- over their head with it, and down before them: a good coat. One can see that it was a good coat
            let show = Vec3::new(-0.40, 2.32, -1.12);
            self.looks(s, self.hands[A].t, Spot::On(self.carry[A], Vec3::Y * -0.3));
            self.brings(s, A, m.secsish(0.55), Vec3::new(-0.16, self.on([0.0, 1.36, 0.0]).y.min(2.86), -0.62), [-6.0, 0.0, 0.0], Ease::Soft);
            self.brings(s, A, m.secsish(0.60), show, [0.0, 0.0, 0.0], Ease::Soft);
            self.climbs(s, self.hands[A].t - 1.2, 1.1, 2.86);
            self.watches(s, self.hands[A].t - 0.9, self.hands[A].t + 1.0, Spot::On(self.carry[A], Vec3::Y * -0.25));
            self.wait(s, A, 0.25 + 1.4 * j.cruel);
            let t1 = self.hands[A].t;
            self.says(s, t1 - 0.3, "good");
            // ---- the shears try the air, once; twice; and then down the middle of it
            let mut q = self.hands[D];
            q.t = q.t.max(t1 - 0.9);
            s.point(&q, Way::DOWN, 0.5);
            s.open(&q, 0.2, 0.2, Ease::Soft);
            s.to(&mut q, Spot::At(show + Vec3::new(0.0, 0.26, 0.02)), m.secsish(0.9), Ease::Stalk);
            for v in [1.0, 0.0, 1.0] { s.open(&q, v, 0.10, Ease::Hit); s.wait(&mut q, 0.17); }
            s.sound(q.t - 0.2, "arm.mill.snick", Spot::At(show), 0.7, 1.0);
            s.cue(q.t, What::Dread(0.35));
            if j.awake { s.sees(0, q.t - 0.2, Some(Spot::On(rig.arms[q.arm].tool, Vec3::NEG_Y * 0.1))); }
            let from = q.t;
            let n = s.dice.int(6, 8);
            for i in 0..=n {
                let y = -0.02 - 0.92 * i as f32 / n as f32;
                let at = Spot::At(show + Vec3::new(0.012 * (i % 2) as f32, y, 0.01));
                s.open(&q, 0.9, 0.07, Ease::Out);
                s.to(&mut q, at.off([0.0, 0.05, 0.0]), m.secsish(if i == 0 { 0.4 } else { 0.10 }), Ease::Soft);
                s.to(&mut q, at, 0.07, Ease::Hit);
                s.open(&q, 0.0, 0.07, Ease::Hit);
                s.sound(q.t + 0.05, "arm.mill.snip", at, 0.7, 0.95 + 0.03 * i as f32);
                s.fx(q.t, 0.12, Fx::Dust, at, [0.0, 0.0, -1.0], 0.5);
                s.wait(&mut q, 0.07 + 0.08 * j.cruel);
                // (something hard: a seam that somebody has sewn twice)
                if i == n / 2 && s.dice.chance(0.4) { for _ in 0..2 { s.open(&q, 0.6, 0.06, Ease::Out); s.wait(&mut q, 0.07); s.open(&q, 0.0, 0.05, Ease::Hit); s.wait(&mut q, 0.07); } s.sound(q.t, "arm.mill.snip", at, 0.9, 0.75); }
            }
            self.answers(s, from + 0.9, "cut");
            let t2 = q.t;
            s.to(&mut q, Spot::At(show + Vec3::new(0.05, -0.55, -0.30)), 0.3, Ease::Out);
            s.home(&mut q, 1.0);
            self.hands[D] = q;
            // ---- it comes apart in its hands
            self.hands[A].t = t2;
            self.hands[C].t = t2;
            self.put(s, C, t2 - 0.01, show, [0.0; 3]);
            for (i, h) in [(0usize, C), (1, A)] {
                s.rides(rig, halves[i], 0.0, 0.0, Spot::On(self.carry[h], Vec3::ZERO), Quat::IDENTITY, Ease::Line, [0.0; 3]);
                s.shown(halves[i], t2, 0.02, true);
            }
            s.shown(coat, t2, 0.02, false);
            for (h, x) in [(A, 1.0f32), (C, -1.0)] { let mut q = self.hands[h]; s.to(&mut q, Spot::On(self.carry[h], Vec3::new(x * 0.10, 0.0, 0.0)), 0.04, Ease::Line); self.hands[h] = q; self.hands[h].t = t2; }
            self.brings(s, A, 0.35, show + Vec3::new(0.34, 0.02, 0.02), [0.0, 0.0, -9.0], Ease::Snap);
            self.brings(s, C, 0.35, show + Vec3::new(-0.26, 0.02, 0.06), [0.0, 0.0, 9.0], Ease::Snap);
            s.sound(t2 + 0.1, "arm.mill.tear", Spot::At(show), 0.5, 1.2);
            // (one button is left over. It rolls, and nobody looks at anything else)
            if s.dice.chance(0.7) { self.scatters(s, t2 + 0.05, show + Vec3::new(0.05, -0.3, 0.10), 1); }
            self.watches(s, t2 + 0.1, t2 + 2.2, Spot::On(self.carry[A], Vec3::Y * -0.3));
            self.says(s, t2 + 0.9, "stuff");
            self.climbs(s, t2 + 0.4, 1.0, 2.45);
            // each half by itself; and the second waits before their eyes until there is room for it
            full += 1.0;
            self.stuffs(s, &[halves[0]], mouth, full / some);
            self.passes(s, A, C, halves[1]);
            full += 1.0;
            self.stuffs(s, &[halves[1]], mouth, full / some);
        } else { self.climbs(s, t + 1.0, 1.0, 2.45); self.says(s, t + 1.2, "stuff"); }
        // ---- and whatever else there is, one after another, without a look at it
        for (n, item) in rest.into_iter().enumerate() {
            let id = self.part(ITEM[item]);
            let b = self.big;
            let (at, lies, world, way, rot): (Spot, Quat, Vec3, Vec3, P3) = match item {
                HAT => (Spot::limb(J::Head, [0.0, 0.265 * b, 0.01]), Quat::IDENTITY, self.on([0.0, 0.943, 0.0]), Vec3::new(-0.15, 0.95, 0.20), [0.0; 3]),
                BAG => (Spot::limb(J::Chest, [-0.20 * b, 0.145 * b, 0.0]), Quat::from_rotation_y(FRAC_PI_2), self.on([-0.20, 0.407, 0.0]), Vec3::new(-0.5, 0.75, -0.35), [0.0, 90.0, 0.0]),
                _ => (Spot::limb(J::Seat, self.strap()), Quat::IDENTITY, self.on(STRAP), Vec3::new(-0.70, 0.45, -0.40), [0.0; 3]),
            };
            // (an apron is tied. There is no time for that)
            if item == APRON {
                let mut q = self.hands[D];
                let bow = self.on([0.02, 0.485, 0.115]);
                q.t = q.t.max(self.hands[C].t - 0.6);
                s.point(&q, Way::DOWN, 0.4);
                s.open(&q, 1.0, 0.2, Ease::Snap);
                s.to(&mut q, Spot::At(bow + Vec3::Y * 0.14), m.secsish(0.7), Ease::Soft);
                s.to(&mut q, Spot::At(bow + Vec3::Y * 0.02), 0.12, Ease::Hit);
                s.open(&q, 0.0, 0.07, Ease::Hit);
                s.sound(q.t + 0.05, "arm.mill.snip", Spot::At(bow), 0.8, 1.0);
                s.wait(&mut q, 0.15);
                self.hands[C].t = self.hands[C].t.max(q.t - 0.9);
                s.home(&mut q, 0.8);
                self.hands[D] = q;
            }
            let e = self.takes(s, C, id, at, lies, world, way, rot);
            if n == 0 { self.watches(s, e, e + 1.4, Spot::On(self.carry[C], Vec3::Y * -0.1)); }
            self.brings(s, C, m.secsish(0.4), world + way.normalize() * 0.28, rot, Ease::Snap);
            full += 1.0;
            self.stuffs(s, &[id], mouth, full / some);
        }
        s.deed(self.hands[C].t, Deed::Strip(SHARE[SHOES]));
'''+t[j:]
r('''        self.hands[C] = q;
        self.home(s, C, 0.8);
        let t = self.turns_them(s, up + 0.2, 1.6, 0.0);
        if j.awake { s.sees(0, t - 0.9, Some(Spot::On(self.part("gaze"), Vec3::ZERO))); }
        self.climbs(s, t - 1.0, 1.2, CRAB[1]);
        self.dismisses_with(s, t, s.dice.clone().chance(0.4), 0.0);''','''        self.hands[C] = q;
        self.home(s, C, 0.8);
        self.listens_after(s, up - 0.1, -2.4, 1.3);
        self.climbs(s, up + 0.3, 1.2, CRAB[1]);
        self.dismisses_with(s, up + 0.9, s.dice.clone().chance(0.4), 0.0);''')
r('''        // one button is left over. It rolls, and nobody looks at anything else
        if s.dice.chance(0.6) { let t = q.t - 0.1; let e = self.scatters(s, t, Vec3::new(-0.10, 0.9, STAGE[2] - 0.30), 1); let w = (e - self.hands[C].t).max(0.0) * j.cruel; self.wait(s, C, w); }
''','')
r("    fn wait(&mut self, s: &mut Score, h: usize, secs: f32) {",'''    /// They are pulled backwards for a moment, hanger and all.
    fn strains(&self, s: &mut Score, t: f32, much: f32) {
        let b = self.d.swing;
        for (dt, long, v) in [(0.0f32, 0.12f32, 5.0f32), (0.12, 0.35, -3.0), (0.47, 0.35, 1.4), (0.82, 0.4, 0.0)] { s.go(b, Dof::RX, t + dt, long, v * much, Ease::Soft); }
        s.sound(t + 0.02, "arm.mill.chain", Spot::On(b, Vec3::ZERO), 0.4, 1.0);
    }
    fn wait(&mut self, s: &mut Score, h: usize, secs: f32) {''')
# ------------------------------------------------ what is said there: nothing that could be meant in two ways
R=[
('"Now, what have we got? Don\'t tell me. I like to look."','"Now, what have we got? Don\'t tell me. I like to guess."'),
('"Stand still. The sooner it\'s off you, the sooner it\'s off my sheet."','"Stand still. The sooner it\'s on the sheet, the sooner I\'m at my tea."'),
('"Oh, you\'ve dressed for it. How nice."','"Oh, you\'ve put your good coat on. For this!"'),
('"I\'ll take it off quite slowly."','"I\'ll mind your hair."'),
('"Coat, one. Buttons, six. I count them as I go."','"Coat, one. Buttons, five. There ought to be six."'),
('"Let me. One shouldn\'t have to do one\'s own buttons."','"Let me. That\'s how one ruins a sleeve, by doing it oneself."'),
('"It\'s warm in here. You won\'t need it. It\'s really quite warm."','"It\'s warm down here. You won\'t need a coat. It\'s really quite warm."'),
('"A good one. Feel that. No, you can\'t, can you."','"That\'s real wool. Somebody saved up for that."'),
('"Little finger in, dear. That\'s how it always sticks."','"It\'s caught on your little finger, dear. It always is the little finger."'),
('"Turn round, please. We\'ll do it in one."','"Everything into one sack today."'),
('"There isn\'t time for buttons. Turn round."','"There isn\'t time for hangers."'),
('"It goes quicker this way. You needn\'t see it."','"I\'d have folded it. There isn\'t time today. I would have folded it."'),
('"I do like it when there\'s no time."','"No time? Then I may use the shears!"'),
('"All of it. In."','"Into the sack with it."'),
('"It\'ll fit. It has always fitted."','"It fits, now that it\'s two."'),
('"Search, by the book. Hands, collar, back, hair."','"Search, by the book. Hands, collar, cuffs, hair."'),
('"Now we play a little game. Which hand?"','"Which hand is it in? Don\'t say! I want to guess!"'),
('"Open it, please."','"Open your hand, please."'),
('"Open up, dear. One finger. And one more."','"Let go of it, dear. One finger. And the next."'),
('"Open it. I\'ve got all day and you haven\'t."','"Open your hand. I\'ve got all day and you haven\'t."'),
('"There it is. Oh, there it is. You should see your face."','"I knew it! In the hand! They think that one can\'t see a fist!"'),
('"Oh, why did you have to have it there. I\'d have looked the other way."','"Oh, why did it have to be a key. I\'d have looked the other way."'),
('"And you thought we wouldn\'t look there. Everybody thinks that."','"The left hand! Everybody thinks of the left hand!"'),
('"Chin up. I\'m only feeling whether somebody has sewn something in."','"People sew things into collars. One wouldn\'t believe what."'),
('"There\'s something in there."','"That one sounds hollow."'),
('"Arms."','"And the cuffs."'),
('"Sleeves, both at once. Pinch and move on."','"Cuffs, two. Turned back, shaken out. Crumbs."'),
('"Does that tickle? It\'s never written down whether it tickles."','"Nothing up this one! And nothing up that one!"'),
('"In you go. It\'s a little cold from hanging."','"There\'s your coat again. It\'s a little cold from hanging."'),
('"There. Can you feel it? That\'s yours."','"There. That\'s yours again. It\'s all there."'),
('"There. You can have it back in a moment."','"There. You\'ll have your hand back in a moment."'),
('"Take your hands off. Take that off me. Take it off!"','"Leave my things alone! Do you hear? Those are my things!"'),
('"I can undress myself, thank you."','"I can hang up my own coat, thank you."'),
('"That\'s enough now. That\'s enough!"','"That\'s my coat! Give me back my coat!"'),
('"You\'ve buttoned it up wrong. It goes the other way."','"You\'ve hung it up wrong. It goes the other way."'),
('"What\'s behind me? What have you got behind me?"','"What have you got there? What are you doing to my coat?"'),
('"Do it from the front. Please. So that I can see."','"Mind the lining. Please. It\'s the only one that I have."'),
('"What\'s that noise? What is that behind me!"','"What\'s that noise? What do you want with shears?"'),
('"Oh. It\'s cold."','"But that was a good coat."'),
('"I could have taken it off. You only had to ask."','"I\'d have given it to you. One only has to ask."'),
('"I sewed that seam twice. So that it would hold."','"I sewed that seam twice. So that it would hold."'),
]
for a,b in R:
    assert t.count(a)>=1,('no line',a); t=t.replace(a,b)
i=t.index('    Line { who: Voice::Staff, about: "stuff", temper: Temper::Any')
G=[("Any","It was a good coat."),("Exact","Coat, one. After this: two."),("Fond","Look at the lining. Somebody has mended that by lamplight."),("Sour","It\'ll never go in there in one piece."),("Soft","It\'s a lovely coat. I\'m sorry. It\'s a lovely coat."),("Keen","Hold it still! Right down the middle!")]
t=t[:i]+''.join('    Line { who: Voice::Staff, about: "good", temper: Temper::%s, text: "%s" },\n'%x for x in G)+t[i:]
open(p,'w').write(t); print('ok')
