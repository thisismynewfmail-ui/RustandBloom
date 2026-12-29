"""Whoever is kept in a place looks where the machine's part `watch` is, if it has one. usage: eyes.py <root of the crate>"""
import sys
p = f"{sys.argv[1]}/examples/mill.rs"
s = open(p).read()
if "fn with_eyes_on" in s: print("already in"); sys.exit()
def sub(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a)
    s = s.replace(a, b)
sub("""/// How much of its heat each of those four still has.
""", """/// A cube of somebody with their eyes on something: `d` is where that is, from their face, in their own directions. (`face`: how large their face is painted; it is the last there is of
/// the painting.)
fn with_eyes_on(r: &Rig, face: [i32; 2], d: Vec3) -> Rig {
    let mut r = r.clone();
    let (w, y0, [fw, fh]) = (r.w, r.h - face[1], face);
    let is = |p: &[u8; 4]| p[3] == 190 || p[3] == 236;
    let at = |x: i32, y: i32| ((y0 + y.clamp(0, fh - 1)) * w + x.clamp(0, fw - 1)) as usize;
    let was = r.px.clone();
    let z = (-d.z).max(0.12);
    for side in 0..2 {
        let mut e = [i32::MAX, -1, i32::MAX, -1];
        for y in 0..fh { for x in 0..fw { if ((x >= fw / 2) as i32) == side && is(&was[at(x, y)]) { e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)]; } } }
        if e[0] > e[1] { continue; }
        let (dx, dy) = ((-(d.x / z).clamp(-1.3, 1.3) * (e[1] - e[0] + 1) as f32 * 0.24).round() as i32, (-(d.y / z).clamp(-1.1, 1.1) * (e[3] - e[2] + 1) as f32 * 0.24).round() as i32);
        for y in e[2]..=e[3] { for x in e[0]..=e[1] {
            if !is(&was[at(x, y)]) { continue; }
            let (mut sx, sy) = ((x - dx).clamp(e[0], e[1]), (y - dy).clamp(e[2], e[3]));
            let step = if sx * 2 < e[0] + e[1] { 1 } else { -1 };
            while !is(&was[at(sx, sy)]) && sx > e[0] - 1 && sx < e[1] + 1 && (sx * 2 - e[0] - e[1]).abs() > 1 { sx += step; }
            let (a, c) = (was[at(x, y)][3], was[at(sx, sy)]);
            r.px[at(x, y)] = [c[0], c[1], c[2], a];
        } }
    }
    r
}
/// How much of its heat each of those four still has.
""")
a = """    rigs.extend(st.kept.iter().enumerate().filter(|(i, _)| Some(*i) != busy).filter_map(|(i, d)| d.as_ref().and_then(|d| station::place(st.make.id, &st.spec, i as u16).map(|x| (&st.stock[*d], &one, x, &[][..], &[1.0f32][..])))));
"""
sub(a, """    rigs.extend(there.iter().map(|(r, x)| (r, &one, *x, &[][..], &[0.8f32][..])));
""")
sub("""    // whoever is kept there between jobs, but for the one it is about just now
    let busy = st.score.is_some().then_some(st.job.place as usize);
""", "")
sub("""    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let mut rigs = vec![(&st.rig, &f, Affine3A::IDENTITY, &p.heat[..], &p.lamp[..])];
""", """    // whoever is kept there between jobs, but for the one it is about just now; and all of them look where they are told to
    let busy = st.score.is_some().then_some((st.job.place & 127) as usize);
    let watch = st.rig.has("watch").map(|b| Vec3::from(f.bones[b as usize].translation));
    let there: Vec<(Rig, Affine3A)> = st.kept.iter().enumerate().filter(|(i, _)| Some(*i) != busy).filter_map(|(i, d)| {
        let ((r, face), x) = (&st.stock[(*d)?], station::place(st.make.id, &st.spec, i as u16)?);
        Some((match watch { Some(w) => with_eyes_on(r, *face, x.inverse().transform_point3(w) + Vec3::Z * 0.25), None => r.clone() }, x))
    }).collect();
    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let mut rigs = vec![(&st.rig, &f, Affine3A::IDENTITY, &p.heat[..], &p.lamp[..])];
""")
sub("    stock: Vec<Rig>,\n", "    stock: Vec<(Rig, [i32; 2])>,\n")
sub("stock.push(block(&q.finer(0.07), has, 0.25, Affine3A::IDENTITY));", "{ let f = &q.skins(&q.figure.pose(&bloom_mill::body::Held::default(), 0.0))[1]; stock.push((block(&q.finer(0.07), has, 0.25, Affine3A::IDENTITY), [f.w, f.h])); }")
open(p, "w").write(s)
print("patched")
