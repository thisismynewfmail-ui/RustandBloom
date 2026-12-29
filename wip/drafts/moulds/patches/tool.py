"""The picture tool shows castings, and those who are kept in the places of a station. usage: tool.py <root of the crate>"""
import re, sys
root = sys.argv[1]
p = f"{root}/examples/mill.rs"
s = open(p).read()
if "fn in_iron" in s:
    print("already in"); sys.exit()
def sub(a, b):
    global s
    assert s.count(a) == 1, (s.count(a), a)
    s = s.replace(a, b)
sub("""/// The rail that the house brings to whatever has a dock.
""", """/// The same body, cast: the colours of its skin say no more than where it is lighter and where darker. What is thin has cooled further than what is thick: its corners are dealt out to
/// four parts, the first the hottest.
fn in_iron(r: &mut Rig, b: &Body) {
    for p in &mut r.px {
        if p[3] == 0 { continue; }
        let l = (p[0] as f32 * 0.30 + p[1] as f32 * 0.55 + p[2] as f32 * 0.15) / 255.0;
        let v = 16.0 + 120.0 * l * l;
        *p = [v as u8, v as u8, v as u8, 255];
    }
    while r.bones.len() < 4 { r.bones.push(r.bones[0].clone()); }
    use bloom_mill::body::J;
    let (a, c, f) = (b.pos(J::Seat), b.pos(J::Neck), b.pos(J::Face));
    for t in r.idx.chunks_exact(3) {
        let m = t.iter().map(|i| r.verts[*i as usize].p).sum::<Vec3>() / 3.0;
        let k = ((m - a).dot(c - a) / (c - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
        let far = (m.distance(a.lerp(c, k)) - 0.10).min((m.distance(f) - 0.05) * 0.9);
        let n = if far < 0.05 { 0 } else if far < 0.13 { 1 } else if far < 0.24 { 2 } else { 3 };
        for i in t { let v = &mut r.verts[*i as usize]; (v.bone, v.tint, v.polish) = (n, [255; 3], 0.55); }
    }
}
/// How much of its heat each of those four still has.
const COOLED: [f32; 4] = [1.0, 0.90, 0.78, 0.66];
/// The rail that the house brings to whatever has a dock.
""")
sub("""        for (i, (b, h)) in who.iter().zip(&held).enumerate() {
""", """        for (i, (b, h)) in who.iter().zip(&held).enumerate() {
            // (a casting is nobody; before it has been poured it is not there)
            if let Some((has, heat)) = h.iron {
                if heat < 0.0 { continue; }
                let mut b = b.clone();
                b.has &= has;
                if let Some(d) = doll { let mut r = d.rig(&b, None); in_iron(&mut r, &b); hots.push((dolls.len(), heat)); dolls.push(r); } else { loose.extend(Figure { has: b.has, ..st.figure.clone() }.boxes(&b)); }
                continue;
            }
""")
sub("""    let mut loose = vec![];
    let mut dolls = vec![];
""", """    let mut loose = vec![];
    let mut dolls = vec![];
    let mut hots: Vec<(usize, f32)> = vec![];
""")
sub("""self.nth(&None, i).map_or(self.figure.clone(), |d| d.figure.clone())""", """self.nth(&None, if h.iron.is_some() { 0 } else { i }).map_or(self.figure.clone(), |d| d.figure.clone())""")
a = """    rigs.extend(dolls.iter().zip(&lit).map(|(d, l)| (d, &one, Affine3A::IDENTITY, &[][..], &l[..])));
"""
sub(a, """    let four = Frame { bones: vec![Affine3A::IDENTITY; 4], ..Default::default() };
    let warm: Vec<Option<[f32; 4]>> = (0..dolls.len()).map(|i| hots.iter().find(|h| h.0 == i).map(|h| COOLED.map(|k| h.1 * k))).collect();
    rigs.extend(dolls.iter().zip(&lit).zip(&warm).map(|((d, l), h)| match h { Some(h) => (d, &four, Affine3A::IDENTITY, &h[..], &l[..]), None => (d, &one, Affine3A::IDENTITY, &[][..], &l[..]) }));
    // whoever is kept there between jobs, but for the one it is about just now
    let busy = st.score.is_some().then_some(st.job.place as usize);
    rigs.extend(st.kept.iter().enumerate().filter(|(i, _)| Some(*i) != busy).filter_map(|(i, d)| d.as_ref().and_then(|d| station::place(st.make.id, &st.spec, i as u16).map(|x| (&st.stock[*d], &one, x, &[][..], &[1.0f32][..])))));
""")
s, k = re.subn(r"""(    /// the rail of the Line, where it passes through
    rails: Vec<Rig>,
)""", r"""\1    /// a few of those who are kept there, made once; and which of them is in which place
    stock: Vec<Rig>,
    kept: Vec<Option<usize>>,
""", s)
assert k == 1, k
lines = s.split("\n")
at = [i for i, l in enumerate(lines) if "let st = Stage {" in l]
assert len(at) == 2, at
lines[at[1]] = lines[at[1]].replace("let st = Stage {", "let st = Stage { stock: vec![], kept: vec![],", 1)
lines[at[0]] = lines[at[0]].replace("let st = Stage {", "let st = Stage { stock, kept,", 1)
lines.insert(at[0], """            // (`kept=60`: so many are kept there; `gap=31,40`: nobody is in those places)
            let gaps: Vec<usize> = o.get("gap").map(|v| v.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
            let mut stock = vec![];
            if n("kept", 0.0) > 0.0 {
                for d in ["nan", "basic_worn", "labor", "fem", "nan_grey", "misc", "basic", "fem_worn", "nan_worn"] { for has in if d == "misc" || d == "labor" { vec![63u8] } else { vec![63u8, 15, 1] } { if let Some(q) = Doll::load(&format!("{dir}/{d}.doll")) { stock.push(block(&q.finer(0.07), has, 0.25, Affine3A::IDENTITY)); } } }
            }
            let kept = (0..n("kept", 0.0) as usize).map(|i| (!gaps.contains(&i) && !stock.is_empty()).then(|| (bloom_mill::dice::mix(i as u64 * 31 + 5) % stock.len() as u64) as usize)).collect();""")
s = "\n".join(lines)
open(p, "w").write(s)
print("patched")
