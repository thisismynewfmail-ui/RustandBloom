p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/interview.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:90]); 
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
r("const DESK: P3 = [-1.74, 0.0, 0.42];","const DESK: P3 = [-1.74, 0.0, 0.10];")
r("const ASIDE: f32 = 0.46;\nconst LOOKS: f32 = 82.0;","const ASIDE: f32 = 0.44;\nconst LOOKS: f32 = 56.0;")
r("const OPENS: [[i32; 2]; 13] = [[0, 3], [1, 6], [2, 4], [2, 8], [3, 2], [4, 7], [5, 5], [6, 3], [7, 6], [8, 2], [8, 8], [9, 4], [10, 6]];","const OPENS: [[i32; 2]; 13] = [[0, 3], [1, 6], [2, 5], [2, 8], [3, 2], [5, 8], [5, 5], [6, 1], [7, 6], [8, 1], [8, 8], [10, 2], [10, 6]];")
r("/// The one that comes right out to them: where it is in the wall, and how far that is.\nconst FAR: P3 = [-0.26, 1.86, WALL[2]];\nconst COMES: f32 = 2.92;","/// The one that comes right out to them (the fifth, in the eighth row): where it is in the wall, and how far that is.\nconst FAR: P3 = [-0.169, 1.882, WALL[2]];\nconst COMES: f32 = 3.10;")
r("    let at = [0.02f32, 3.62f32, WALL[2] - 0.30];\n","    let at = BOARD;\n")
r("    k.cube([at[0], at[1], at[2] + 0.09], [3.06, 0.58, 0.12], z.iron)","    k.cube([at[0], at[1], at[2] + 0.09], [2.92, 0.58, 0.12], z.iron)")
r("for x in [-1.40f32, 1.40] { k.gut(&[(Vec3::new(at[0] + x, at[1] + 0.20, at[2] + 0.12), 0.040), (Vec3::new(at[0] + x, at[1] + 0.52, at[2] + 0.20), 0.034), (Vec3::new(at[0] + x * 0.96, 4.72, WALL[2] - 0.14), 0.046)], 6, z.bone); }",
  "for x in [-1.34f32, 1.34] { k.gut(&[(Vec3::new(at[0] + x, at[1] + 0.20, at[2] + 0.12), 0.040), (Vec3::new(at[0] + x, at[1] + 0.75, at[2] + 0.18), 0.032), (Vec3::new(at[0] + x * 0.96, 4.72, WALL[2] - 0.14), 0.046)], 6, z.bone); }")
r("    for (i, b) in BEAD.into_iter().enumerate() { k.part(b, [at[0] + 0.60 - 0.15 * i as f32,","    k.lamp([at[0], at[1] - 0.10, at[2] - 0.55], if z.letters[2] > 200 { [0.35, 0.55, 0.75] } else { [0.85, 0.52, 0.20] }, 3.0);\n    for (i, b) in BEAD.into_iter().enumerate() { k.part(b, [at[0] + 0.60 - 0.15 * i as f32,")
r("/// What can stand on the board.","/// The middle of the board. (It hangs so low that whoever has been let down does not hang before it.)\nconst BOARD: P3 = [-1.55, 3.17, WALL[2] - 0.30];\n/// What can stand on it.")
r('''    k.part_r("chair", [ASIDE + 0.02, 0.0, dock::DOCK[2]], [0.0, 90.0 - 8.0, 0.0], |k| {''','''    let x = Affine3A::from_rotation_translation(Quat::from_rotation_y((LOOKS + 4.0).to_radians()), Vec3::new(ASIDE, 0.0, dock::DOCK[2]));
    // (two rails in the floor. Whoever comes does not have to pull it up for himself)
    k.within(x, |k| { k.both(|k| { k.cube([0.19, 0.012, 0.22], [0.050, 0.024, 1.10], S::STEEL.rust(0.2, 7.0)); }); for z in [-0.30f32, 0.74] { k.cube([0.0, 0.010, z], [0.52, 0.020, 0.07], S::IRON); } });
    k.part_r("chair", [ASIDE, 0.020, dock::DOCK[2]], [0.0, LOOKS + 4.0, 0.0], |k| {''')
r("k.beam([x * 1.12, 0.0, d * 1.12], [x, 0.44, d], 0.040, 0.040, wood); }","k.beam([x * 1.05, 0.0, d * 1.12], [x, 0.44, d], 0.040, 0.040, wood); }")
r("k.spine(&[[0.0, 0.62, 0.44], [0.0, 1.15, 0.54], [0.0, 1.62, 0.48], [0.0, 1.92, 0.26], [0.0, 2.02, 0.04]]","k.spine(&[[0.0, 0.62, 0.44], [0.0, 1.12, 0.55], [0.0, 1.55, 0.50], [0.0, 1.82, 0.28], [0.0, 1.90, 0.04]]")
r('let r = k.part("registrar", [0.0, 2.02, 0.02]','let r = k.part("registrar", [0.0, 1.90, 0.02]')
r("let d = to - there([0.0, 2.35, -0.10]);","let d = to - there([0.0, 2.23, -0.10]);")
r('''    /// A place before their face: so far off, so many degrees round to the gallery from the way they look, so many up.
    fn before(&self, far: f32, round: f32, up: f32) -> Vec3 {
        let (a, b) = ((LOOKS - round).to_radians(), up.to_radians());''','''    /// A place before their face: so far off, so many degrees round from the gallery to the desk (they hang at [`LOOKS`]), so many up.
    fn before(&self, far: f32, round: f32, up: f32) -> Vec3 {
        let (a, b) = (round.to_radians(), up.to_radians());''')
r("let (near, up) = (self.before(0.86 - 0.14 * c, 34.0, 12.0), self.on_them());","let (near, up) = (self.before(0.86 - 0.14 * c, 46.0, 16.0), self.on_them());")
r("self.shines(s, u + 1.6, self.before(0.52, 20.0, 4.0), self.on_them(), 2.4, Ease::Oil);","self.shines(s, u + 1.6, self.before(0.52, 40.0, 20.0), self.on_them(), 2.4, Ease::Oil);")
r("self.shines(s, t, self.before(0.92, 38.0, 20.0), self.on_them(), 1.5,","self.shines(s, t, self.before(0.92, 40.0, 22.0), self.on_them(), 1.5,")
r("self.shines(s, t - 0.5, self.before(0.95, 36.0, 26.0), self.on_them(), 1.0, Ease::Soft);","self.shines(s, t - 0.5, self.before(0.95, 42.0, 28.0), self.on_them(), 1.0, Ease::Soft);")
r("let x = Spot::At(self.before(0.36 * self.k, if side == 0 { -12.0 } else { 20.0 }, -14.0));","let x = Spot::At(self.before(0.36 * self.k, if side == 0 { 68.0 } else { 38.0 }, -14.0));")
r("let up = Spot::At(self.before(0.34 * self.k, if side == 0 { -10.0 } else { 18.0 }, 2.0));","let up = Spot::At(self.before(0.34 * self.k, if side == 0 { 66.0 } else { 40.0 }, 2.0));")
r("self.look(t + 0.2, Spot::At(self.before(1.2, 10.0, 34.0)));","self.look(t + 0.2, Spot::At(self.before(1.2, 36.0, 34.0)));")
r("self.shines(s, t + 0.6, self.before(1.25, 52.0, 24.0), self.on_them(), 1.6, Ease::Soft);","self.shines(s, t + 0.6, self.before(1.22, 34.0, 28.0), self.on_them(), 1.6, Ease::Soft);")
r("self.look(from + 1.2, Spot::At(self.before(1.6, 60.0, 6.0)));","self.look(from + 1.2, Spot::At(self.before(1.6, 24.0, 6.0)));")
r("self.look(from + 3.4, Spot::At(self.before(1.6, 30.0, 22.0)));","self.look(from + 3.4, Spot::At(self.before(1.6, 44.0, 22.0)));")
r("let round = |i: usize| 24.0 + 16.0 * side * (1.0 - i as f32 / 8.0) - 14.0 * (i as f32 / 8.0);","let round = |i: usize| 46.0 + 12.0 * side * (1.0 - i as f32 / 8.0);")
r("let up = |i: usize| 30.0 - 26.0 * i as f32 / (real - 1) as f32;","let up = |i: usize| 14.0 + 26.0 * i as f32 / (real - 1) as f32;")
r("self.shines(s, t, self.before(1.45, 58.0, 30.0), Way::To","self.shines(s, t, there([0.10, 1.95, -0.98]), Way::To")
r("self.shines(s, end - 0.4, self.before(1.4, 60.0, 34.0), Way::To","self.shines(s, end - 0.4, there([0.10, 1.95, -0.98]), Way::To")
r("self.shines(s, t - 0.5, self.before(1.22, 40.0, 24.0), self.on_them(), 1.1, Ease::Soft);","self.shines(s, t - 0.5, self.before(1.18, 40.0, 26.0), self.on_them(), 1.1, Ease::Soft);")
r("self.look(t + d * 0.45, Spot::At(self.before(1.3, [26.0, -20.0, 40.0][i], [16.0, 8.0, -6.0][i])));","self.look(t + d * 0.45, Spot::At(self.before(1.3, [30.0, 70.0, 22.0][i], [16.0, 8.0, -6.0][i])));")
r("Spot::At(self.before(0.20 * self.k, if side == 0 { -34.0 } else { 40.0 }, -46.0))","Spot::At(self.before(0.20 * self.k, if side == 0 { 90.0 } else { 16.0 }, -46.0))")
r("let (a, b) = (self.before(1.0, 42.0, 0.0), self.before(1.0, -38.0, 0.0));","let (a, b) = (self.before(1.0, 16.0, 0.0), self.before(1.0, 92.0, 0.0));")
r("[2usize, 5, 7][s.dice.below(3)]","[2usize, 5, 8][s.dice.below(3)]")
r("        self.drawer(s, [2usize, 5, 7][0], e, 0.0, 0.0);\n        for n in [2usize, 5, 7] {","        for n in [2usize, 5, 8] {")
a=t.index("    // ---- and a brass mouth with a lid, from which a tube goes up along the wall"); b=t.index("}\nconst NEEDLE",a)
t=t[:a]+'''    // ---- a brass mouth with a lid; and beside it the tube comes out of the desk again ([`tube`])
    k.lathe([1.0, 0.92, -0.40], [0.0, 1.0, 0.0], &[[0.100, 0.0], [0.085, 0.05], [0.070, 0.10], [0.070, 0.34], [0.088, 0.36], [0.088, 0.40]], 9, z.brass);
    k.part("lid", [1.0, 1.33, -0.315], |k| { k.lathe([0.0, 0.0, -0.085], [0.0, 1.0, 0.0], &[[0.090, 0.0], [0.090, 0.015], [0.030, 0.035]], 9, z.brass); });
    k.part("capsule", [1.0, 1.20, -0.40], |k| { k.lathe([0.0, -0.09, 0.0], [0.0, 1.0, 0.0], &[[0.030, 0.0], [0.050, 0.02], [0.050, 0.16], [0.030, 0.18]], 8, z.brass); k.tube([0.0, -0.05, 0.0], [0.0, 0.05, 0.0], 0.0535, 8, S::WARNING.lit(1.2)); });
'''+t[b:]
r('''lamp(k, s, &z); });
''','''lamp(k, s, &z); });
    tube(k, &z);
''')
r("/// The Registrar: a backbone that has bent over its work","""/// The way a letter takes: up out of the desk, to the wall, and along it to the room behind the door.
fn way_up() -> [Vec3; 5] {
    let a = there([1.0, 0.95, -0.12]);
    [a, Vec3::new(a.x, 2.86, a.z), Vec3::new(a.x, 2.86, WALL[2] - 0.13), Vec3::new(2.56, 2.86, WALL[2] - 0.13), Vec3::new(2.56, 2.86, WALL[2] + 0.30)]
}
/// Three rods and a ring every hand's breadth, so that one sees it go by.
fn tube(k: &mut Bench, z: &Dress) {
    let p = way_up();
    for w in 0..4 {
        let (a, b) = (p[w], p[w + 1]);
        let d = (b - a).normalize();
        let (u, v) = d.any_orthonormal_pair();
        let long = a.distance(b);
        let (from, to) = (a + d * if w == 0 { 0.0 } else { 0.10 }, b - d * if w == 3 { 0.0 } else { 0.10 });
        if w < 3 { for i in 0..3 { let q = i as f32 * 2.094 + 0.5; let o = (u * q.cos() + v * q.sin()) * 0.066; k.tube((from + o).into(), (to + o).into(), 0.008, 4, z.brass); } }
        let n = (long / 0.42).round().max(1.0) as usize;
        for i in 0..=n { let c = from.lerp(to, i as f32 / n as f32); k.lathe((c - d * 0.016).into(), d.into(), &[[0.058, 0.0], [0.078, 0.0], [0.078, 0.032], [0.058, 0.032]], 8, z.brass); }
        // (at the corners it is all of brass)
        if w > 0 { let q = (p[w] - p[w - 1]).normalize(); k.gut(&[(a - q * 0.11, 0.066), (a - q * 0.03 + d * 0.03, 0.068), (a + d * 0.11, 0.066)], 7, z.brass); }
    }
    // it is held to the wall
    for x in [-0.55f32, 0.75, 1.75] { k.beam([x, 2.86, WALL[2] - 0.10], [x, 2.86, WALL[2] + 0.02], 0.05, 0.05, S::IRON); }
}

/// The Registrar: a backbone that has bent over its work""")
a=t.index("    /// It is rolled up, put into the brass mouth; and gone."); b=t.index("    /// Behind the pane a light goes on.",a)
t=t[:a]+'''    /// It is rolled up, put into the brass mouth; and gone. One sees it go by along the wall. Says when it is there.
    fn up_the_tube(&mut self, s: &mut Score, copy: usize) -> f32 {
        let (q, mut h, rig) = (self.q, self.a, self.rig);
        let mouth = there([1.0, 1.34, -0.40]);
        s.go(q.lid, Dof::RX, h.t, 0.4, 84.0, Ease::Soft);
        s.point(&h, Way::Dir(Vec3::NEG_Y), 0.5);
        s.to(&mut h, Spot::At(mouth + Vec3::Y * 0.34), 0.60 * self.slow, Ease::Soft);
        let c = q.copy[copy];
        s.go(c, Dof::Size, h.t - 0.25, 0.25, -1.0, Ease::Soft);
        let up = Quat::IDENTITY;
        s.rides(rig, q.capsule, 0.0, 0.0, Spot::At(mouth + Vec3::Y * 0.12), up, Ease::Line, [0.0; 3]);
        s.go(q.capsule, Dof::Size, h.t - 0.15, 0.15, 0.0, Ease::Soft);
        s.rides(rig, q.capsule, h.t, 0.32, Spot::At(mouth - Vec3::Y * 0.24), up, Ease::Drop, [0.0; 3]);
        s.open(&h, 0.8, 0.2, Ease::Out);
        s.returns(rig, c, h.t + 0.2, 0.02, Ease::Line, [0.0; 3]);
        s.wait(&mut h, 0.3);
        s.go(q.lid, Dof::RX, h.t, 0.22, 0.0, Ease::Hit);
        s.sound(h.t + 0.20, "arm.mill.lid", Spot::At(mouth), 0.5, 1.2);
        // (for a moment nothing happens)
        let p = way_up();
        let t = h.t + 0.55 + 0.7 * self.c;
        s.sound(t, "arm.mill.tube", Spot::At(mouth), 0.8, 1.0);
        s.rides(rig, q.capsule, h.t + 0.30, 0.05, Spot::At(p[0]), up, Ease::Line, [0.0; 3]);
        let mut x = s.rides(rig, q.capsule, t, 0.50, Spot::At(p[1]), up, Ease::In, [0.0; 3]);
        for i in 1..4 { let d = p[i + 1] - p[i]; x = s.rides(rig, q.capsule, x, d.length() / 6.5, Spot::At(p[i + 1]), Quat::from_rotation_arc(Vec3::Y, d.normalize()), Ease::Line, [0.0; 3]); }
        s.go(q.capsule, Dof::Size, x - 0.03, 0.03, -1.0, Ease::Line);
        s.returns(rig, q.capsule, x + 0.05, 0.02, Ease::Line, [0.0; 3]);
        s.sound(x, "arm.mill.knock", Spot::At(p[4]), 0.6, 0.8);
        s.go(q.registrar, Dof::RX, t, 0.35, 14.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t + 0.4, 0.45, 40.0, Ease::Soft);
        s.home(&mut h, 1.0);
        self.a = h;
        self.look(t - 0.2, Spot::On(q.capsule, Vec3::ZERO));
        x
    }
'''+t[b:]
r('''        self.look(up - 0.45, Spot::On(q.lid, Vec3::ZERO));
        self.look(up - 0.1, Spot::at([-0.9, 3.8, 1.9]));
        s.sound(up + 0.5, "arm.mill.tube", Spot::at([1.6, 4.6, 2.3]), 0.5, 0.8);
''','')
r("let out = self.puts_a_coat_on(s, up + 0.9);","let out = self.puts_a_coat_on(s, up + 0.7);")
r('''        s.say(b - 0.4, Voice::Head, "sit");
''','''        let back = Quat::from_rotation_y((LOOKS + 4.0).to_radians()) * Vec3::Z * 0.52;
        for (d, v) in [(Dof::X, back.x), (Dof::Z, back.z)] { s.go(q.chair, d, 0.6, 1.4, v, Ease::Soft); s.go(q.chair, d, b - 0.75, 0.6, 0.0, Ease::Hit); }
        s.hum(0.6, 1.4, "arm.on.mill.rollers", Spot::On(q.chair, Vec3::ZERO), 0.25, 0.8);
        s.sound(b - 0.18, "arm.mill.stop", Spot::On(q.chair, Vec3::ZERO), 0.5, 1.1);
        s.say(b - 0.4, Voice::Head, "sit");
''')
open(p,'w').write(t)
print('written')
