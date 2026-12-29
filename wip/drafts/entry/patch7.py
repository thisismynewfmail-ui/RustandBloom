S='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/'
p=S+'station/interview.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:110])
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
# ---- the same question: four ways in which a lamp can come nearer
r('''        // how far off the lamp is, how far round, how far up, each time
        let far = |i: usize| 1.28 - (1.28 - 0.30) * (i as f32 / (real - 1) as f32).powf(1.15);
        let side = s.dice.sign();
        let round = |i: usize| 46.0 + 12.0 * side * (1.0 - i as f32 / 8.0);
        let up = |i: usize| 14.0 + 26.0 * i as f32 / (real - 1) as f32;
''','''        // how far off the lamp is, how far round, how far up, each time: straight on; from the one side and from the other; down from above, as if on a thread; or up from below, so that they
        // have a face that they have never seen themselves
        let way = s.dice.below(4);
        let side = s.dice.sign();
        let near = |i: usize| i as f32 / (real - 1) as f32;
        let far = |i: usize| { let (a, b) = [(1.28f32, 0.30f32), (1.10, 0.32), (0.92, 0.34), (1.05, 0.40)][way]; a - (a - b) * near(i).powf(1.15) };
        let round = |i: usize| match way { 1 => 42.0 + 44.0 * side * if i % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - near(i)), 3 => 36.0 + 14.0 * side * (1.0 - near(i)), _ => 46.0 + 12.0 * side * (1.0 - near(i)) };
        let up = |i: usize| match way { 0 => 14.0 + 26.0 * near(i), 1 => 16.0 + 14.0 * near(i), 2 => 56.0 - 18.0 * near(i), _ => -36.0 + 14.0 * near(i) };
''')
# ---- particulars: the one first, or the other
r('''        // ---- your name
        t = self.asks(s, t, 1);
        s.say(t, Voice::Head, "name");''','''        // ---- your name; or where you were last
        let (one, two) = if s.dice.chance(0.35) { ((2usize, "address"), (1usize, "name")) } else { ((1, "name"), (2, "address")) };
        t = self.asks(s, t, one.0);
        s.say(t, Voice::Head, one.1);''')
r('''        self.says(s, t, "name", d, 0.75);''','''        self.says(s, t, one.1, d, 0.75);''')
r('''        t = self.asks(s, e - 0.15 + 0.7 * c, 2);
        s.say(t, Voice::Head, "address");
        self.look(t - 0.1, Spot::On(q.flap[2], Vec3::ZERO));''','''        t = self.asks(s, e - 0.15 + 0.7 * c, two.0);
        s.say(t, Voice::Head, two.1);
        self.look(t - 0.1, Spot::On(q.flap[two.0], Vec3::ZERO));''')
r('''        self.says(s, t, "address", d, 0.8);''','''        self.says(s, t, two.1, d, 0.8);''')
# ---- what it can do: the sum and the figures in either order, the song last
i=t.index("        // ---- twice seventeen\n"); j=t.index("        // ---- seven figures. The beads count along; and back\n",i); k=t.index("        t = self.types(s, t + 0.2, 0.7, 10.0, 0.5);\n        if self.out {",j)
sum_,fig=t[i:j],t[j:k]
t=t[:i]+'''        if s.dice.chance(0.65) { t = self.sum(s, t); t = self.figures(s, t + 0.25); } else { t = self.figures(s, t); t = self.sum(s, t + 0.35); }
'''+t[k:]
m=t.index("    /// One question. The board falls again and it is the same one;") if False else t.index("    /// A sum, seven figures backwards, a song.")
fig=fig.replace("t = self.asks(s, t + 0.25, 7);","t = self.asks(s, t, 7);")
new='''    /// Twice seventeen. A hand is let go for it, and is fetched back when it has been used.
    fn sum(&mut self, s: &mut Score, t: f32) -> f32 {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = t;
'''+sum_.replace("        // ---- twice seventeen\n","")+'''        t
    }
    /// Seven figures. The beads count along; and back.
    fn figures(&mut self, s: &mut Score, t: f32) -> f32 {
        let (q, c, k) = (self.q, self.c, self.slow);
        let mut t = t;
'''+fig.replace("        // ---- seven figures. The beads count along; and back\n","")+'''        t
    }
'''
t=t[:m]+new+t[m:]

# ---- for whoever is too long there is no chair: it stays where it was, behind them
r("""s.go(q.chair, d, 0.6, 1.4, v, Ease::Soft); s.go(q.chair, d, b - 0.75, 0.6, 0.0, Ease::Hit); }""","""s.go(q.chair, d, 0.6, 1.4, v, Ease::Soft); if self.fits() { s.go(q.chair, d, b - 0.75, 0.6, 0.0, Ease::Hit); } }""")
r("""        s.sound(b - 0.18, "arm.mill.stop", Spot::On(q.chair, Vec3::ZERO), 0.5, 1.1);""","""        if self.fits() { s.sound(b - 0.18, "arm.mill.stop", Spot::On(q.chair, Vec3::ZERO), 0.5, 1.1); }""")
r("""    /// So far they are let down: until their feet are over the chair, whatever their size.""","""    /// Is there a chair for somebody of that size? (Whoever is longer than most stands before it.)
    fn fits(&self) -> bool {
        self.k < 1.12
    }
    /// So far they are let down: until their feet are over the chair; or over the floor, whoever is too long for it.""")
r("""        s.go(q.carriage, Dof::X, t + 0.8, 0.5, 0.0, Ease::Soft);
        s.go(q.sheet,""","""        if !self.fits() { for d in [Dof::X, Dof::Z] { s.go(q.chair, d, t + 1.2, 1.3, 0.0, Ease::Soft); } }
        s.go(q.carriage, Dof::X, t + 0.8, 0.5, 0.0, Ease::Soft);
        s.go(q.sheet,""")
open(p,'w').write(t); print('ok')
