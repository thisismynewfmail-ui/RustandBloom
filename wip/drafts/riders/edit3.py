p='/tmp/claude-0/s/988394540130/scratchpad/copy/riders/rust/crates/bloom_core/src/droid/wrought/roadster.rs'
t=open(p).read()
def r(a,b,n=1):
    global t
    c=t.count(a)
    if c!=n: print('!!',c,a[:80])
    t=t.replace(a,b)
r("guard(w, hub, [-34.0, 78.0], k.metal);","guard(w, hub, [-34.0, 58.0], k.metal);")
r("""            arc(WHEEL - 0.95, WHEEL, 0.80, look::RUBBER);""","""            // (plain, and the same all the way round)
            arc(WHEEL - 0.95, WHEEL, 0.80, tyre);""")
r("""    let k = w.k;
    w.iron(at, |b| {
        const N: i32 = 20;""","""    let k = w.k;
    let tyre = Mat::new([0x1B1A1C, 0x1F1E20, 0x222124, 0x252427, 0x28272A, 0x2C2B2E]);
    w.iron(at, |b| {
        const N: i32 = 20;""")
r("""    FaceState { smile: -0.10, furrow: [-0.30; 2], lid: [0.94; 2], brow: [0.05; 2], ..FaceState::default() }""","""    FaceState { smile: -0.42, wide: 0.12, furrow: [-0.45; 2], lid: [0.90; 2], brow: [0.04; 2], ..FaceState::default() }""")
r("""        for (_, r) in &hands { let e = girth(&r.q, FARM, -0.03, 0.03); staples(w, at * r.to * r.q.at[FARM], e); }""","""        for (s, r) in &hands {
            let e = girth(&r.q, FARM, -0.03, 0.03);
            staples(w, at * r.to * r.q.at[FARM], e);
            // ---- what she still feels of that arm runs along the outside of it, from the collar to the crank, under two clips
            let put = |j: usize, up: f32, out: f32| -> Vec3 { let m = r.to * r.q.at[j]; let c = m.transform_point3(Vec3::Y * up); c * 32.0 + (Vec3::X * *s * 0.86 + Vec3::Y * 0.5).normalize() * (out * 32.0 + 0.25) };
            let (lower, upper) = (girth(&r.q, HAND, 0.05, 0.10), girth(&r.q, 0, -0.16, -0.10));
            let v = [Vec3::from(STEM.0) + axis() * 2.6 + Vec3::X * *s * 0.9, put(HAND, 0.02, lower * 0.9), put(HAND, 0.10, lower), put(FARM, 0.0, e), put(0, -0.13, upper), Vec3::from((r.to * r.q.end).translation) * 32.0 + Vec3::X * *s * (r.q.r * 32.0 + 0.4)];
            w.iron(at, |b| {
                for p in v.windows(2) { b.rod(on(p[0]), on(p[1]), 0.40, false, look::GREAT_WIRE); }
                for p in [v[2], v[4]] { b.cube(on(p), [0.9, 0.9, 1.1], k.trim); }
            });
        }""")
open(p,'w').write(t)
