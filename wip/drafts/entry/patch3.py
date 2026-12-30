p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/interview.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:90]); 
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
r('text: "Thank you. That will do."','text: "That will do. Thank you."')
r('text: "{name}, I think."','text: "{name}. I think that it was {name}."')
# ---- topics
r('s.sound(t, "arm.mill.snick", Spot::On(q.flap[7], Vec3::ZERO), 0.5, 0.8); s.say(t + 0.1, Voice::Head, "again"); t += 0.7; }','s.sound(t, "arm.mill.snick", Spot::On(q.flap[7], Vec3::ZERO), 0.5, 0.8); s.say(t + 0.1, Voice::Head, "anew"); t += 0.7; }')
r('["same", "same", "same.b", "same.b", "same.b", "same.c", "same.c"][i.min(6)]','["same", "same", "still", "still", "still", "louder", "louder"][i.min(6)]')
r('["begins", "speaks", "speaks.b"][i]','["begins", "speaks", "pours"][i]')
# ---- whoever has the lever, and whoever hangs at the gate
r('''        self.at_work(s, b + 0.8);
        self.t = b +''','''        self.at_work(s, b + 0.8);
        s.say(b + 0.9, Voice::Staff, "ask");
        self.t = b +''')
r('''        s.say(y + 1.2, Voice::Victim, "pink");''','''        s.say(y + 0.2, Voice::Staff, "file");
        s.say(y + 1.4, Voice::Victim, "pink");''')
r('''        self.d.goes(s, t + 0.25)
''','''        s.say(t + 1.9, Voice::Watcher, "next");
        self.d.goes(s, t + 0.25)
''')
# ---- they do not hang their head at the worst of it: one sees their face
r("s.fight(0, from + 0.6, 1.0, 0.0);","s.fight(0, from + 0.6, 1.0, 0.12);")
r("s.fight(0, t + 0.3, 0.8, 0.0);\n                let u = u + long;","s.fight(0, t + 0.3, 0.8, 0.12);\n                self.look(t + 0.9, Spot::At(self.before(0.9, 30.0, 12.0)));\n                let u = u + long;")
r("s.fight(0, t + 0.4, 0.5, 0.0);","s.fight(0, t + 0.4, 0.5, 0.12);")
r("s.fight(0, t - 1.0, 0.8, 0.0);","s.fight(0, t - 1.0, 0.8, 0.12);")
r("for (i, (n, _)) in near.iter().enumerate() { let v = s.dice.range(0.07, 0.15);","for (i, (n, _)) in near.iter().enumerate() { let v = s.dice.range(0.10, 0.26);")
r("k.cube([0.0; 3], [0.055, 0.038, 0.030], z.bulb); }); }","k.cube([0.0; 3], [0.080, 0.050, 0.030], z.bulb); }); }")
# ---- a sheet on which there is nothing
r('''            k.sheet([-0.17, 0.52, 0.10], [0.34, 0.0, 0.0], [0.0, -0.22, -0.10], z.paper).draw(F::Skin, lines);
''','''            k.sheet([-0.17, 0.52, 0.10], [0.34, 0.0, 0.0], [0.0, -0.22, -0.10], z.paper).draw(F::Skin, lines);
            // (the ribbon is dry; and nobody has said so)
            let on = k.bone("sheet.blank", [0.0; 3]);
            k.on(on, |k| for d in [-0.005f32, 0.005] { k.sheet([-0.172, 0.30, d], [0.344, 0.0, 0.0], [0.0, -0.32, 0.0], z.paper); k.sheet([-0.172, 0.522, 0.10 + d], [0.344, 0.0, 0.0], [0.0, -0.222, -0.10], z.paper); });
''')
r('''        k.part_r(COPY[i], at.into(), [0.0, YAW, 0.0], |k| { k.cube([0.0; 3], [0.215, 0.006, 0.30], m)''','''        let on = k.part_r(COPY[i], at.into(), [0.0, YAW, 0.0], |k| { k.cube([0.0; 3], [0.215, 0.006, 0.30], m)''')
i=t.index("        let on = k.part_r(COPY[i]"); j=t.index("\n",i)
t=t[:j]+'''
        if i == 0 { k.on(on, |k| { k.part("copy.blank", [0.0; 3], |k| { k.cube([0.0; 3], [0.217, 0.009, 0.302], m); }); }); }'''+t[j:]
r("strips: Id,\n","strips: Id, blank: [Id; 2],\n")
r('strips: b("strips"), pane:','strips: b("strips"), blank: [b("sheet.blank"), b("copy.blank")], pane:')
r("for b in q.thing.into_iter().chain(q.bead).chain(q.copy).chain([q.strips]) { p.grow[b as usize] = Vec3::splat(GONE); }","for b in q.thing.into_iter().chain(q.bead).chain(q.copy).chain(q.blank).chain([q.strips]) { p.grow[b as usize] = Vec3::splat(GONE); }")
r("        for b in q.flap { s.mine(b); s.set(b, Dof::Size, -1.0); }\n","        for b in q.blank { s.mine(b); s.set(b, Dof::Size, if self.dry { 0.0 } else { -1.0 }); }\n        for b in q.flap { s.mine(b); s.set(b, Dof::Size, -1.0); }\n")
r("    o.dry = c < 0.35 && s.dice.chance(0.4);\n","    o.dry = j.option == 4 && s.dice.chance(0.3);\n    o.jam = s.dice.chance(0.4);\n")
r("    /// nothing of it is ever written: the ribbon is dry, and nobody says so\n    dry: bool,\n","    /// nothing of it is ever written: the ribbon is dry, and nobody says so\n    dry: bool,\n    /// two of the types will hold one another fast before it is over\n    jam: bool,\n")
r("lines: 0.0, dry: false,","lines: 0.0, dry: false, jam: false,")
r('s.say(t + 0.9, Voice::Victim, "not");','s.say(t + 0.9, Voice::Victim, if self.dry { "blank" } else { "not" });')
r('''        while t < end {
            let mut i = s.dice.below(BARS);''','''        while t < end {
            if self.jam && secs > 1.8 && t > end - secs * 0.6 && self.a.t < t { self.jam = false; t = self.jams(s, t); }
            let mut i = s.dice.below(BARS);''')
r("    /// A rib comes over, strikes, and goes back.\n",'''    /// Two of them have come over at the same time, and hold one another fast. It stops; and for a moment there is nothing that asks anything.
    fn jams(&mut self, s: &mut Score, t: f32) -> f32 {
        let q = self.q;
        let i = 4 + s.dice.below(BARS - 9);
        let at = there([NIP[0] + 0.03, NIP[1] + 0.10, NIP[2] + 0.06]);
        for (n, v) in [(i, 0.92f32), (i + 1, 0.87)] { s.go(q.bar[n], Dof::RX, t, 0.05, stroke(n) * v, Ease::Hit); }
        s.sound(t + 0.04, "arm.mill.jaw", Spot::At(at), 0.6, 1.5);
        self.look(t + 0.25, Spot::At(at));
        self.look(t + 1.3, self.eyes());
        let was = [s.now(q.registrar, Dof::RX, t), s.now(q.registrar, Dof::RY, t)];
        s.go(q.registrar, Dof::RX, t + 0.2, 0.4, -40.0, Ease::Soft);
        s.go(q.registrar, Dof::RY, t + 0.2, 0.4, 0.0, Ease::Soft);
        let mut h = self.a;
        h.t = h.t.max(t + 0.55 + 0.5 * self.c);
        s.point(&h, self.way([-0.55, -0.45, -0.70]), 0.4);
        s.open(&h, 0.5, 0.3, Ease::Soft);
        s.to(&mut h, Spot::At(at + there([0.10, 0.16, 0.08]) - Vec3::from(DESK)), 0.55 * self.slow, Ease::Soft);
        s.to(&mut h, Spot::At(at), 0.25, Ease::Oil);
        s.open(&h, 0.12, 0.15, Ease::Hit);
        s.wait(&mut h, 0.30);
        // one; and the other
        for n in [i, i + 1] {
            s.go(q.bar[n], Dof::RX, h.t, 0.16, 0.0, Ease::Out);
            s.sound(h.t + 0.02, "arm.mill.snick", Spot::At(at), 0.5, 1.0 + 0.1 * (n - i) as f32);
            s.to(&mut h, Spot::At(at + there([0.03, 0.05, 0.03]) - Vec3::from(DESK)), 0.28, Ease::Snap);
        }
        s.open(&h, 0.6, 0.2, Ease::Out);
        let t = h.t;
        s.home(&mut h, 0.7);
        self.a = h;
        s.go(q.registrar, Dof::RX, t, 0.4, was[0], Ease::Soft);
        s.go(q.registrar, Dof::RY, t, 0.4, was[1], Ease::Soft);
        self.look(t + 0.1, self.shade());
        t + 0.25
    }
    /// A rib comes over, strikes, and goes back.
''')
# ---- what has been left there
r('''    copies(k, &z);
    k.block(''','''    copies(k, &z);
    left(k, s, &z);
    k.block(''')
r("/// White, yellow, pink. They lie on the desk",'''/// What has been left there: coats that nobody has come for; whatever did not go into the drawers any more; a pot in which something stood once.
fn left(k: &mut Bench, s: &Spec, z: &Dress) {
    let (x, f) = (1.78f32, 1.62f32);
    match s.variant % 3 {
        0 => {
            // (from far off somebody stands there, by the door)
            k.tube([x, 0.0, f], [x, 1.86, f], 0.020, 6, S::IRON);
            for i in 0..3 { let a = i as f32 * 2.094 + 0.4; k.gut(&[(Vec3::new(x, 0.22, f), 0.018), (Vec3::new(x + a.cos() * 0.13, 0.13, f + a.sin() * 0.13), 0.016), (Vec3::new(x + a.cos() * 0.25, 0.01, f + a.sin() * 0.25), 0.020)], 5, S::IRON); }
            for (dx, y, c, w) in [(-0.05f32, 1.70f32, S::HIDE.lit(0.75), 1.0f32), (0.07, 1.62, S::RUBBER.dyed(0x2C3A4A, 0.7).lit(1.2), 0.92)] {
                k.loft(&[([x + dx, y, f - 0.03], [0.10, 0.07], 2.2), ([x + dx, y - 0.10, f - 0.04], [0.34 * w, 0.15], 2.4), ([x + dx * 1.3, y - 0.55, f - 0.04], [0.30 * w, 0.17], 2.4), ([x + dx * 1.5, y - 1.02, f - 0.05], [0.40 * w, 0.21], 2.2)], [0.0, 0.1, -1.0], 9, c);
                for q in [-1.0f32, 1.0] { k.loft(&[([x + dx + q * 0.15 * w, y - 0.11, f - 0.05], [0.10, 0.10], 2.2), ([x + dx + q * 0.20 * w, y - 0.68, f - 0.09], [0.09, 0.09], 2.2)], [0.0, 0.1, -1.0], 7, c.lit(1.1)); }
            }
            k.lathe([x, 1.80, f], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.165, 0.012], [0.095, 0.02], [0.088, 0.10], [0.0, 0.115]], 10, S::RUBBER.lit(1.3));
        }
        1 => {
            for (i, (dx, dz, n)) in [(0.0f32, 0.0f32, 9usize), (-0.42, 0.10, 6), (-0.10, -0.38, 4)].into_iter().enumerate() {
                for j in 0..n { let a = ((i * 31 + j * 17) % 13) as f32 - 6.0; k.cube_r([x + dx + 0.012 * a * 0.4, 0.085 + 0.166 * j as f32, f + dz - 0.02 * (j % 2) as f32], [0.34, 0.165, 0.26], [0.0, a * 1.4, 0.0], if (i + j) % 4 == 1 { S::ENAMEL_RED.lit(0.7) } else { z.tin.lit(0.9) }).band(F::Sides, 0.10, 0.03, z.paper); }
            }
        }
        _ => {
            let p = there([-0.94, 0.94, -0.28]);
            k.lathe(p.into(), [0.0, 1.0, 0.0], &[[0.060, 0.0], [0.085, 0.13], [0.092, 0.13], [0.092, 0.155], [0.070, 0.150]], 9, S::RUSTED);
            for i in 0..5 { let a = i as f32 * 1.257 + 0.3; let o = Vec3::new(a.cos(), 0.0, a.sin()); k.gut(&[(p + Vec3::Y * 0.14, 0.009), (p + o * 0.06 + Vec3::Y * 0.34, 0.007), (p + o * (0.15 + 0.03 * (i % 2) as f32) + Vec3::Y * (0.38 - 0.05 * (i % 3) as f32), 0.005), (p + o * 0.22 + Vec3::Y * (0.24 - 0.06 * (i % 3) as f32), 0.003)], 4, S::HIDE.lit(0.9)); }
        }
    }
}
/// White, yellow, pink. They lie on the desk''')
r("        // one is missing, and there is something in the dark behind it\n        if d.chance(0.035) {","        // one is missing, and there is something in the dark behind it\n        if (i * 5 + j * 11 + s.variant as i32 * 7) % 31 == 9 {")
r("fn board(k: &mut Bench, z: &Dress) {","fn board(k: &mut Bench, z: &Dress) {",1)
open(p,'w').write(t)
