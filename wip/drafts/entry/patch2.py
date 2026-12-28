p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/interview.rs'; t=open(p).read()
def r(a,b,n=1):
    global t
    assert t.count(a)>=1,('missing',a[:90]); 
    if n: assert t.count(a)==n,(a[:90],t.count(a))
    t=t.replace(a,b)
r("        for i in 0..=n { let c = from.lerp(to, i as f32 / n as f32);","        for i in 0..=if w == 3 { 0 } else { n } { let c = from.lerp(to, i as f32 / n as f32);")
r('''        k.part("visor", [0.0, 0.43, -0.20], |k| {''','''        k.part("visor", [0.0, 0.42, -0.14], |k| {''')
r('''let v = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, 0.17 - a.cos() * r); k.quad([v(p, 0.215, 0.015), v(p, 0.375, -0.075), v(q, 0.375, -0.075), v(q, 0.215, 0.015)], None, m); }''','''let v = |a: f32, r: f32, y: f32| Vec3::new(a.sin() * r, y, 0.12 - a.cos() * r * 1.08); k.quad([v(p, 0.265, 0.035), v(p, 0.470, -0.075), v(q, 0.470, -0.075), v(q, 0.265, 0.035)], None, m); }
            // (its rim)
            k.gut(&(0..=8).map(|i| { let a = (-62.0 + 15.5 * i as f32).to_radians(); (Vec3::new(a.sin() * 0.470, -0.075, 0.12 - a.cos() * 0.508), 0.010) }).collect::<Vec<_>>(), 4, S::OIL.polish(0.9));''')
r("(Vec3::new(x * 0.27, 0.22, 0.04), 0.008), (Vec3::new(x * 0.215, 0.445, -0.02), 0.008), (Vec3::new(x * 0.19, 0.445, -0.13), 0.006)]","(Vec3::new(x * 0.29, 0.22, 0.04), 0.008), (Vec3::new(x * 0.275, 0.445, 0.02), 0.008), (Vec3::new(x * 0.235, 0.455, -0.10), 0.006)]")
r('''.band(F::Sides, 0.03, 0.03, z.brass).stencil(F::Front, [0.28, 0.07], "REGISTER", 1, z.ink);''','''.band(F::Sides, 0.03, 0.03, z.brass);
    k.cube_r([0.0, 1.035, -0.712], [0.70, 0.175, 0.020], [-21.0, 0.0, 0.0], S::OIL.polish(0.6)).sign(F::Front, "NAMES", 1, z.ink);''')
r("Spot::On(rig.arms[q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Line, [0.0; 3]);","Spot::On(rig.arms[q.a].tool, Vec3::new(0.0, -0.275, 0.01)), held(), Ease::Line, [0.0; 3]);")
r("Spot::On(self.rig.arms[self.q.a].tool, Vec3::new(0.0, -0.32, 0.02)), Quat::from_rotation_x(PI * 0.5), Ease::Soft, [0.0; 3]);","Spot::On(self.rig.arms[self.q.a].tool, Vec3::new(0.0, -0.275, 0.01)), held(), Ease::Soft, [0.0; 3]);")
r("/// How far the Registrar has to turn its head,","/// How a sheet lies in a hand: by its side, so that one can read it.\nfn held() -> Quat {\n    Quat::from_rotation_x(PI * 0.5) * Quat::from_rotation_y(PI * 0.5)\n}\n/// How far the Registrar has to turn its head,")
t=t.replace("fn typewriter(k: &mut Bench, s: &Spec, z: &Dress) {","fn typewriter(k: &mut Bench, z: &Dress) {").replace("typewriter(k, s, &z);","typewriter(k, &z);")
r("    let _ = s;\n}\n/// How far a rib has to turn to strike","}\n/// How far a rib has to turn to strike")
open(p,'w').write(t)
