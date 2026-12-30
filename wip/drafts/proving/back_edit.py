def load(p): return open(p).read()
def save(p,s): open(p,'w').write(s)
s=load('pickup.rs')
def r(a,b,n=1):
    global s
    assert s.count(a)==n,(s.count(a),a[:140])
    s=s.replace(a,b)
r('const BLANK: P3 = [3.88, 1.06, 0.70];','''const BLANK: P3 = [3.88, 0.92, 0.70];
/// So wide and high it is, and so far from its middle its hinge; and how high her hand takes it.
const HATCH: [f32; 3] = [0.74, 1.76, 0.37];
const PUSH: f32 = 1.26;''')
r('    k.socket("out.1", [m * BLANK[0], BLANK[1], 1.6], [0.0, 0.0, 1.0]);','    k.socket("out.1", [m * BLANK[0], 1.06, 1.6], [0.0, 0.0, 1.0]);')
r('''    k.cube([x, 1.72, 0.86], [0.90, 3.10, 0.10], w.case).panel(F::Front, 0.05);
''','''    k.cube([x, 2.555, 0.86], [0.90, 1.43, 0.10], w.case).panel(F::Front, 0.05);
    for q in [-0.415f32, 0.415] { k.cube([x + q, 0.92, 0.86], [0.07, 1.84, 0.10], w.case); }
''')
a=s.index('    // ---- the door nobody asks about\n'); b=s.index('    // ---- what comes in from next door: five tapes over a roller')
s=s[:a]+'''    // ---- the door nobody asks about, a little higher than whoever goes through it; it opens inwards, and there it is dark
    for q in [-0.395f32, 0.395] { k.cube([x + q, 0.93, 0.80], [0.05, 1.86, 0.05], w.iron); }
    k.cube([x, 1.835, 0.80], [0.84, 0.05, 0.05], w.iron);
    for q in [-0.445f32, 0.445] { k.cube([x + q, 0.92, 1.25], [0.02, 1.88, 0.70], S::OIL); }
    k.cube([x, 0.92, 1.61], [0.90, 1.88, 0.02], S::OIL.lit(0.6));
    k.cube([x, 1.87, 1.25], [0.90, 0.02, 0.70], S::OIL);
    k.part("blank", [x + HATCH[2], BLANK[1], 0.775], |k| {
        k.cube([-HATCH[0] * 0.5, 0.0, 0.0], [HATCH[0], HATCH[1], 0.050], S::PLATE_RUST).panel(F::Front, 0.05);
        for y in [-0.62f32, 0.24, 0.66] { k.beam([-0.05, y, -0.030], [-0.69, y, -0.030], 0.030, 0.014, w.iron); }
        k.tube([-0.62, 0.08, -0.06], [-0.62, 0.24, -0.06], 0.014, 6, w.brass);
        for y in [0.08f32, 0.24] { k.tube([-0.62, y, -0.02], [-0.62, y, -0.06], 0.011, 5, w.brass); }
    });
    // (before it a tray, on a frame with wheels of its own: for what is too large for it that goes aside)
    let rails = k.bone("rails", [x, 0.0, 0.0]);
    k.on(rails, |k| {
        for q in [-0.20f32, 0.20] { k.beam([q, TRAY[1] - 0.045, 0.70], [q, TRAY[1] - 0.045, -0.16], 0.026, 0.026, S::STEEL); }
        for q in [-0.20f32, 0.20] { k.gut(&[(V(q, TRAY[1] - 0.05, -0.14), 0.022), (V(q, 0.55, -0.06), 0.017), (V(q * 1.3, 0.03, -0.10), 0.032)], 6, w.bone); }
        for q in [-0.26f32, 0.26] { k.lathe([q - 0.012, 0.028, -0.10], [1.0, 0.0, 0.0], &[[0.012, 0.0], [0.028, 0.002], [0.028, 0.022], [0.012, 0.024]], 9, S::RUBBER); }
        k.beam([-0.20, TRAY[1] - 0.045, 0.69], [0.20, TRAY[1] - 0.045, 0.69], 0.026, 0.026, S::STEEL);
        k.part("tray", [0.0, TRAY[1], TRAY[2]], |k| {
            k.cube([0.0, 0.0, 0.0], [0.54, 0.016, 0.44], S::ENAMEL.rust(0.03, 3.0));
            for (a, b, c, d) in [(0.0f32, 0.218f32, 0.54f32, 0.016f32), (0.0, -0.218, 0.54, 0.016), (0.268, 0.0, 0.016, 0.44), (-0.268, 0.0, 0.016, 0.44)] { k.cube([a, 0.016, b], [c, 0.034, d], S::ENAMEL.rust(0.10, 3.0)); }
            for x in [-0.20f32, 0.20] { for z in [-0.16f32, 0.16] { k.tube([x - 0.012, -0.018, z], [x + 0.012, -0.018, z], 0.014, 6, S::STEEL); } }
        });
    });
'''+s[b:]
r('    k.cube([x0, 0.05, z], [HALF * 2.0 + 0.10, 0.10, 0.10], w.iron).band(F::Sides, 0.0, 9.0, S::HAZARD);','    k.cube([x0, 0.014, z], [HALF * 2.0 + 0.10, 0.028, 0.14], w.iron).band(F::Sides, 0.0, 9.0, S::HAZARD).band(F::Top, 0.0, 9.0, S::HAZARD);')
r('a sill as high as a shin, a board above','a sill that one goes over, a board above')
r('''        let tray = self.id("tray");
        let on_tray''','''        let (rails, tray) = (self.id("rails"), self.id("tray"));
        let on_tray''')
r('''            // (what is too large for a tray goes round behind by itself, or is wheeled there: the door is as high as a chest, and it stoops)
''','''            // (what is too large for a tray goes in by itself, or is pushed: round the end of the counter; and the tray has gone aside by then)
''')
r('''            let end = V(self.m * TRAY[0], 0.0, -0.95);
            let face = ''','''            let (corner, end) = (V(self.m * 3.52, 0.0, -1.90), V(self.m * TRAY[0], 0.0, -0.95));
            let (a, b) = ((corner - start).length(), (end - corner).length());
            let there = beats(4.4) * a / (a + b);
            s.go(rails, Dof::X, beats(9.6), beats(1.6), -self.m * 0.98, Ease::Oil);
            s.hum_to(beats(9.6), beats(1.6), "arm.on.mill.rollers", Spot::On(tray, Vec3::ZERO), [0.35, 0.25], [0.9, 1.1]);
            let face = ''')
r('s.paces(0, beats(4.0), 0.4, (end - start).length() / beats(4.4));','s.paces(0, beats(4.0), 0.4, (a + b) / beats(4.4));')
r('s.goes(0, beats(4.0), 0.5, g, self.j.tall, Spot::At(start), face(end - start), Ease::Soft);','s.goes(0, beats(4.0), 0.5, g, self.j.tall, Spot::At(start), face(corner - start), Ease::Soft);')
r('''                s.goes(0, beats(4.0) + 0.5, beats(4.4), g, self.j.tall, Spot::At(end), face(end - start), Ease::Line);
''','''                s.goes(0, beats(4.0) + 0.5, there, g, self.j.tall, Spot::At(corner), face(corner - start), Ease::Line);
                s.goes(0, beats(4.0) + 0.5 + there, beats(4.4) - there, g, self.j.tall, Spot::At(end), face(end - corner), Ease::Line);
''')
r('''                self.w.g.brings(s, &mut h, self.held.lies, x(end), down, beats(4.4), Ease::Soft, [0.0; 3]);
''','''                self.w.g.brings(s, &mut h, self.held.lies, x(corner), beats(4.6) + there, there, Ease::Soft, [0.0; 3]);
                self.w.g.brings(s, &mut h, self.held.lies, x(end), down, beats(4.4) - there, Ease::Oil, [0.0; 3]);
''')
r('self.hand(s, open - 0.1, beats(1.6), gloves::wrist([self.m * TRAY[0] - 0.23, BLANK[1] + 0.20, 0.48], [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]), Ease::Soft, [0.0, 0.1, -0.1]);','''let on_it = |z: f32| gloves::wrist([self.m * TRAY[0] - 0.27, PUSH, z], [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]);
        let (shut_in, pushed) = (on_it(0.50), on_it(0.66));
        self.hand(s, open - 0.1, beats(1.6), shut_in, Ease::Soft, [0.0, 0.1, -0.1]);''')
r('''        s.go(blank, Dof::RY, open + 0.1, beats(1.3), -100.0, Ease::Oil);
''','''        // (she gives it a push, and it goes on by itself)
        self.hand(s, open + 0.40, 0.35, pushed, Ease::Soft, [0.0; 3]);
        s.go(blank, Dof::RY, open + 0.05, beats(1.4), 86.0, Ease::Oil);
        s.sound(open + 0.30, "arm.mill.chain", Spot::On(blank, V(-0.3, 0.7, 0.0)), 0.40, 0.8);
''')
r('gloves::wrist([self.m * TRAY[0] + 0.42, BLANK[1] + 0.22, 0.06], [0.0, -0.50, 0.86], [0.8, -0.4, 0.0])','gloves::wrist([self.m * TRAY[0] + 0.42, PUSH + 0.02, 0.06], [0.0, -0.50, 0.86], [0.8, -0.4, 0.0])',2)
r('Spot::At(V(self.m * TRAY[0], 0.0, 0.95)), Quat::from_rotation_y(PI), Ease::Soft);\n                s.paces(0, gone, 0.3, 0.0);','''Spot::At(V(self.m * TRAY[0], 0.0, 1.10)), Quat::from_rotation_y(PI), Ease::Soft);
                // (and on, to where nobody sees it any more)
                s.goes(0, gone, 0.9, gait(self.kind), self.j.tall, Spot::At(V(self.m * TRAY[0], 0.0, 2.60)), Quat::from_rotation_y(PI), Ease::Line);
                s.paces(0, gone + 0.7, 0.3, 0.0);''')
r('let q = Affine3A::from_translation(V(self.m * TRAY[0], 0.04 + self.held.low, 0.95)) * Affine3A::from_quat(self.held.up);','let q = Affine3A::from_translation(V(self.m * TRAY[0], 0.04 + self.held.low, 1.10)) * Affine3A::from_quat(self.held.up);')
r('''                s.lay(self.i, beats(14.9), beats(2.0), Spot::At(p), turn, Ease::Oil, [0.0; 3]);
                self.w.h = h;
            }
            s.go(tray, Dof::Z, beats(12.6), 0.01, 0.0, Ease::Line);
''','''                s.lay(self.i, beats(14.9), beats(2.0), Spot::At(p), turn, Ease::Oil, [0.0; 3]);
                s.lay(self.i, gone, 0.7, Spot::At(p + Vec3::Z * 1.5), turn, Ease::In, [0.0; 3]);
                self.w.h = h;
            }
            s.go(rails, Dof::X, beats(20.4), beats(1.6), 0.0, Ease::Oil);
''')
r('''            self.hand(s, beats(16.0), beats(1.1), gloves::wrist([self.m * TRAY[0], TRAY[1] + 0.10, TRAY[2] + 0.02], [0.0, 0.3, 0.95], [0.0, -0.95, 0.3]), Ease::Oil, [0.0; 3]);
''','''            self.hand(s, beats(16.0), beats(1.1), gloves::wrist([self.m * TRAY[0], TRAY[1] + 0.10, TRAY[2] + 0.02], [0.0, 0.3, 0.95], [0.0, -0.95, 0.3]), Ease::Oil, [0.0; 3]);
            // (in there something takes it off; and the tray comes out again with nothing on it)
            let (_, q, p) = (Affine3A::from_translation(V(0.0, -0.10, 1.40)) * to).to_scale_rotation_translation();
            s.lay(self.i, gone, 0.40, Spot::At(p), q, Ease::In, [0.0; 3]);
            s.go(tray, Dof::Z, gone + 0.30, beats(1.0), 0.0, Ease::Soft);
            s.hum_to(gone + 0.30, beats(1.0), "arm.on.mill.rollers", Spot::On(tray, Vec3::ZERO), [0.30, 0.30], [1.0, 1.2]);
''')
r('''        if !goes { s.size(self.i, gone + beats(2.6), 0.05, 0.0, Ease::Line); }
''','''        if !goes { s.size(self.i, gone + 0.72, 0.05, 0.0, Ease::Line); }
''')
r('''        s.go(blank, Dof::RY, beats(18.0), beats(1.4), 0.0, Ease::Oil);
        self.hand(s, shut, beats(1.4), gloves::wrist([self.m * TRAY[0] - 0.23, BLANK[1] + 0.20, 0.48], [0.0, -0.45, 0.89], [0.0, -0.89, -0.45]), Ease::Oil, [0.0, 0.0, -0.12]);
''','''        s.go(blank, Dof::RY, beats(18.3), beats(1.1), 0.0, Ease::Oil);
        self.hand(s, shut, beats(1.4), shut_in, Ease::Oil, [0.0, 0.0, -0.12]);
''')
r('''        s.go(tray, Dof::Z, beats(22.0), beats(1.6), 0.0, Ease::Soft);
''','')
save('pickup.rs',s)
print('all of it')
