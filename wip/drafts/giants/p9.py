import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
R=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/'
def edit(f,subs):
    t=open(R+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(R+f,"w").write(t)
# ------------------------------------------------------------------------------------------------ a ring that is open in the middle
edit("src/kit.rs",[('''    /// A flat ring between two rounds of corners, looking up.
''','''    /// A ring that is open in the middle, so that one can look or fall through it (a [`Bench::lathe`] is closed at its ends). The line goes once round its section: how far from the middle, how high.
    pub fn collar(&mut self, at: P3, line: &[[f32; 2]], n: usize, m: Stuff) -> Cut<'_> {
        let c = v(at);
        let rings: Vec<Vec<Vec3>> = line.iter().map(|q| Self::round(c + Vec3::Y * q[1], Vec3::Y, q[0].max(0.002), n)).collect();
        self.lump(rings.iter().flatten().copied());
        if self.dry { return Cut { b: self, of: vec![] }; }
        let mid = line.iter().fold(Vec2::ZERO, |a, q| a + Vec2::from(*q)) / line.len() as f32;
        let mut of = vec![];
        for j in 0..line.len() {
            let l = (j + 1) % line.len();
            let (a, b, p, q) = (&rings[j], &rings[l], Vec2::from(line[j]), Vec2::from(line[l]));
            // (which way this side of it looks: away from the middle of the section)
            let side = (q - p).perp().normalize_or(Vec2::Y);
            let side = if side.dot((p + q) * 0.5 - mid) < 0.0 { -side } else { side };
            let (w, h) = (count(p.x.max(q.x) * std::f32::consts::TAU).max(n as i32), count((q - p).length()));
            let t = self.tile(m, w, h, if side.y.abs() > 0.7 { Vec3::Y * side.y } else { Vec3::NEG_Z });
            for i in 0..n {
                let k = (i + 1) % n;
                let to = (a[i] + a[k] + b[i] + b[k]) * 0.25 - c;
                let out = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z) * side.x + Vec3::Y * side.y;
                let (u0, u1) = (i as f32 / n as f32 * w as f32, (i + 1) as f32 / n as f32 * w as f32);
                self.lay([b[i], a[i], a[k], b[k]], out, [Vec2::new(u0, 0.0), Vec2::new(u0, h as f32), Vec2::new(u1, h as f32), Vec2::new(u1, 0.0)], t, false);
            }
            of.push((if side.y > 0.7 { F::Top } else if side.y < -0.7 { F::Under } else { F::Skin }, t));
        }
        Cut { b: self, of }
    }
    /// A flat ring between two rounds of corners, looking up.
''')])
# ------------------------------------------------------------------------------------------------ the hat: hollow, its lid lined, and the frame goes away from her before it goes up
edit("src/station/hat.rs",[
('''    k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &[[2.34, 0.0], [2.34, 0.10], [2.10, 0.16], [1.72, 0.62], [1.66, 1.10]], 24, S::BLACK_IRON);
    k.lathe([0.0, 1.06, 0.0], [0.06, 1.0, 0.02], &[[1.70, 0.0], [2.86, 0.02], [2.92, 0.05], [2.92, 0.12], [2.84, 0.15], [1.60, 0.17]], 28, felt).band(F::Skin, 0.0, 0.0, S::HAZARD);''','''    // (all of it is open in the middle: one looks down through it, and goes down through it)
    k.collar([0.0, 0.0, 0.0], &[[2.34, 0.0], [2.34, 0.10], [2.10, 0.16], [1.72, 0.62], [1.66, 1.10], [1.40, 1.10], [1.40, 0.0]], 24, S::BLACK_IRON);
    k.turned([0.0, 1.06, 0.0], [1.1, 0.0, -3.4], |k| { k.collar([0.0, 1.06, 0.0], &[[1.46, 0.0], [2.86, 0.02], [2.92, 0.05], [2.92, 0.12], [2.84, 0.15], [1.46, 0.15]], 28, felt); });'''),
('''    k.tube([0.0, 1.20, 0.0], [0.0, 1.225, 0.0], 2.70, 28, S::TREAD);''','''    k.collar([0.0, 1.20, 0.0], &[[1.44, 0.0], [2.70, 0.0], [2.70, 0.025], [1.44, 0.025]], 28, S::TREAD);'''),
('''    k.vessel([0.0, 1.20, 0.0], &[[1.50, 0.0], [1.46, 0.14], [1.40, 0.70], [1.44, 1.10], [1.56, RIM - 1.30], [1.56, RIM - 1.20]], 0.22, 24, felt, S::SOOTED);
    k.lathe([0.0, 1.42, 0.0], [0.0, 1.0, 0.0], &[[1.46, 0.0], [1.50, 0.02], [1.49, 0.24], [1.45, 0.26]], 24, S::HAZARD);''','''    k.vessel([0.0, 0.26, 0.0], &[[1.58, 0.0], [1.56, 0.40], [1.50, 0.94], [1.46, 1.08], [1.40, 1.64], [1.44, 2.04], [1.56, RIM - 0.36], [1.56, RIM - 0.26]], 0.22, 24, felt, S::SOOTED);
    k.collar([0.0, 1.42, 0.0], &[[1.36, 0.0], [1.47, 0.0], [1.50, 0.02], [1.49, 0.24], [1.46, 0.26], [1.36, 0.26]], 24, S::HAZARD);'''),
('''    k.lathe([0.0, 0.30, 0.0], [0.0, 1.0, 0.0], &[[1.30, 0.0], [1.24, 0.10], [1.24, 0.92]], 20, S::SOOTED);
    // ---- the floor in it: two halves, that fall open; below that there is nothing but her. One sees by the seam what there is
    k.tube([0.0, 0.04, 0.0], [0.0, 0.07, 0.0], 1.22, 20, S::EMBER);
    k.part("glow.throat", [0.0, 0.40, 0.0], |k| { k.lathe([0.0, -0.30, 0.0], [0.0, 1.0, 0.0], &[[0.62, 0.0], [0.40, 0.06], [0.10, 0.10]], 10, S::MOLTEN); k.lamp([0.0, 0.55, 0.0], [1.0, 0.50, 0.16], 5.0); });''','''    // ---- the floor in it: two halves on a ledge, that fall open; below that there is nothing but her. One sees by the seam, and round the edge, what there is
    k.collar([0.0, 0.50, 0.0], &[[1.10, 0.0], [1.42, 0.0], [1.42, 0.06], [1.10, 0.06]], 20, S::IRON);
    k.tube([0.0, 0.485, 0.0], [0.0, 0.505, 0.0], 1.30, 20, S::EMBER);
    k.part("glow.throat", [0.0, 0.40, 0.0], |k| { k.tube([0.0, 0.10, 0.0], [0.0, 0.115, 0.0], 0.70, 14, S::MOLTEN); k.lamp([0.0, 0.55, 0.0], [1.0, 0.50, 0.16], 5.0); });'''),
# the two halves are a little smaller than the hole, and leave a seam
('''let a = (i as f32 / 9.0 - 0.5) * PI; [-o * WIDE + o * a.cos() * (WIDE - 0.02), a.sin() * (WIDE - 0.02)] }).collect();''','''let a = (i as f32 / 9.0 - 0.5) * PI; [-o * (WIDE - 0.03) + o * a.cos() * (WIDE - 0.05), a.sin() * (WIDE - 0.02)] }).collect();'''),
# the lid has an inside
('''                k.quad([d, a, b, c], Some(Vec3::new(mid.x, 0.9, mid.z)), felt);
            } }''','''                let out = Vec3::new(mid.x, 0.9, mid.z);
                k.quad([d, a, b, c], Some(out), felt);
                // (and its lining, black from what comes up)
                let [d, a, b, c] = [d, a, b, c].map(|q| q - out.normalize() * 0.045);
                k.quad([c, b, a, d], Some(-out), S::SOOTED);
            } }'''),
# where whoever stands there stands is where they hung
('''    let stand = Spot::at([0.0, LID + 0.772 * k + 0.02, 0.0]);''','''    let deep = match rig.at("dock.seat") { Spot::On(_, at) => at.z, _ => 0.0 };
    let stand = Spot::at([0.0, LID + 0.772 * k + 0.02, deep]);'''),
('''s.pin(0, w, t + 0.2, 0.35, Spot::at([x * k, LID + 0.085 * k, 0.0]), 1.0, Ease::Soft); }''','''s.pin(0, w, t + 0.2, 0.35, Spot::at([x * k, LID + 0.085 * k, deep]), 1.0, Ease::Soft); }'''),
('''    let up = t + 0.3;
    s.go(piece, Dof::Y, up, secs(2.5), 0.0, Ease::Oil);''','''    // (it rolls back a little first, on its piece of the rail, or it would go up through them)
    s.go(d.frame, Dof::Z, t + 0.1, 0.7, 0.50, Ease::Soft);
    let up = t + 0.75;
    s.go(d.frame, Dof::Z, up + secs(2.6), 0.6, 0.0, Ease::Soft);
    s.go(piece, Dof::Y, up, secs(2.5), 0.0, Ease::Oil);'''),
('''    let o = d.rolls(&mut s, shut + secs(0.4), secs(3.0), &GOES''','''    let o = d.rolls(&mut s, shut + secs(0.5), secs(3.0), &GOES'''),
('''    s.seat(0, open + late + 0.05, 0.50, Spot::at([0.0, -1.6, 0.0]), Quat::IDENTITY, Ease::Drop);''','''    s.seat(0, open + late + 0.05, 0.50, Spot::at([0.0, -1.6, deep]), Quat::IDENTITY, Ease::Drop);'''),
])
# ------------------------------------------------------------------------------------------------ the towers: the hands hold them by the upper arms, and go away round the head and not through it
edit("src/station/tower.rs",[
('''    let shoulder = |o: f32| Spot::limb(J::Chest, [o * 0.27 * k, 0.07 * k, 0.02]);
    let inward = |o: f32| Way::Dir(Vec3::new(-o * 0.92, -0.10, -0.36));''','''    // (over the shoulder, and the fingers down along the arm: they are as long as a neck is wide)
    let shoulder = |o: f32| Spot::limb(J::Chest, [o * 0.30 * k, 0.09 * k, 0.02]);
    let inward = |o: f32| Way::Dir(Vec3::new(-o * 0.24, -0.95, -0.14));'''),
('''        s.to(h, shoulder(o).off([o * 0.34, -0.10, 0.10]), 1.25, Ease::Soft);
        s.wait(h, 0.25 * j.cruel);''','''        // (round them on the outside, for they are still turning)
        s.to(h, Spot::at([x0 + o * 1.10, 3.95, OUT + 0.20]), 0.95, Ease::Soft);
        s.to(h, shoulder(o).off([o * 0.30, 0.22, 0.04]), 0.55, Ease::Soft);
        s.wait(h, 0.25 * j.cruel);'''),
('''        s.to(h, c, 0.25, Ease::Soft);
        s.wait(h, 0.2);
    }
''','''        s.to(h, c, 0.25, Ease::Soft);
        s.wait(h, 0.2);
        // (away to the side first)
        s.to(h, c.off([o * 0.42, 0.10, 0.02]), 0.30, Ease::Out);
    }
'''),
])
# ------------------------------------------------------------------------------------------------ the Tongue: the keeper comes from the side with the iron
edit("src/station/regulator.rs",[
('''    s.over(&mut h, place.off([0.0, 0.10, -0.30]), 1.5, Ease::Soft, [0.35, 0.0, -0.25]);''','''    s.over(&mut h, place.off([0.12, 0.06, -0.52]), 1.2, Ease::Soft, [0.40, 0.0, -0.30]);
    s.to(&mut h, place.off([0.0, 0.10, -0.30]), 0.4, Ease::Soft);'''),
])
# ------------------------------------------------------------------------------------------------ the viewer: how high they are
edit("examples/great.rs",[('''    if n("through", 0.0) > 0.5 {''','''    // (how high whoever is in it reaches, at each of the seconds asked for: `high=1 t=..`)
    if n("high", 0.0) > 0.5 {
        for p in &all { for t in o.get("t").map(|v| list(v)).unwrap_or_default() {
            let (_, f, who, held) = p.moment(&hands, &fig, t);
            for (b, h) in who.iter().zip(&held) {
                let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
                let (lo, hi) = fine.corners(&b).into_iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), q| (a.min(q), z.max(q)));
                let jaw = p.rig.bones.iter().position(|b| b.name == "jaw").map(|i| f.bones[i].translation.y);
                println!("   {t:.2}: fold {:.2}, from {lo:.3} to {hi:.3}, head {:.3}, jaw {jaw:?}", h.fold, Vec3::from(b.at[J::Head as usize].translation));
            }
        } }
    }
    if n("through", 0.0) > 0.5 {''')])
print("laid in",R)
