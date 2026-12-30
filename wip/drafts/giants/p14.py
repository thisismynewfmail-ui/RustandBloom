import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
f=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/tower.rs'
t=open(f).read()
i=t.index("    // ------------------------------------------------------------------ tucked in: this elbow, that shoe\n")
j=t.index("    let t = s.meet(&mut [&mut l, &mut r]);\n    s.fold(0, t - 0.9",i)
print(t[i:j])
t=t[:i]+'''    // ------------------------------------------------------------------ tucked in: this elbow, that elbow. With the back of a hand that is half shut and points down, from outside: nobody has anything to do at
    // their skirt or their lap, and their feet they draw in themselves
    l.t = t2 + 0.15;
    r.t = t2 + 0.30;
    let mut out: Vec<(f32, J, Part)> = [(-1.0, J::WristL, Part::ArmL), (1.0, J::WristR, Part::ArmR)].into_iter().filter(|q| j.has & q.2.bit() != 0).collect();
    if s.dice.chance(0.5) { out.reverse(); }
    // (now and then one of them has to be pressed in once more)
    if out.len() > 1 && s.dice.chance(0.4) { out.push(out[0]); }
    for (n, (o, wrist, _)) in out.into_iter().enumerate() {
        let h = if o < 0.0 { &mut l } else { &mut r };
        // (beside them, as high as an elbow is, so far from it)
        let at = |far: f32| Spot::limb(J::Chest, [o * (0.37 * k + far), -0.04 * k, -0.04]);
        s.point(h, Way::Dir(Vec3::new(-o * 0.10, -0.98, 0.12)), 0.4);
        s.open(h, 0.2, 0.3, Ease::Soft);
        s.over(h, at(0.24), 0.60, Ease::Soft, [o * 0.20, 0.02, 0.0]);
        s.to(h, at(0.0), 0.30, Ease::Soft);
        s.sound(h.t, "arm.mill.tap", at(0.0), 0.3, 0.8);
        // (and their hands come to lie on their knees)
        if n < 2 {
            let to = Spot::on(it.bed, [o * 0.10 * k, low + 0.28 * k, -0.24 * k]);
            s.pin(0, wrist, h.t - 0.2, 0.55, to, 0.9, Ease::Soft);
            s.pin(0, wrist, h.t + 0.8, 0.5, to, 0.0, Ease::Out);
        }
        s.wait(h, 0.5);
        s.to(h, at(0.24), 0.25, Ease::Out);
    }
'''+t[j:]
open(f,'w').write(t); print("elbows",f)
