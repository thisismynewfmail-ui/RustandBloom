#!/usr/bin/env python3
# my own picture tool out of the common one: several people in one station, each with a doll of their own; racks with heads in them; heads on a shelf
P='/tmp/claude-0/s/988394540130/scratchpad/mill/gardener/'
s=open(P+'examples/mill.rs').read()
def sub(a,b,c=1):
    global s
    assert s.count(a)>=1, a[:80]
    s=s.replace(a,b,c)
sub("    kept: Vec<Option<usize>>,\n}\nimpl Stage<'_> {", """    kept: Vec<Option<usize>>,
    /// the n-th of whoever is in it: a doll of their own, and what is on them
    whos: Vec<(Doll, u8)>,
    /// and whose the n-th thing was
    whose: Vec<Doll>,
    /// what stands about: racks, and whoever is in them (their place, a doll, awake?)
    about: Vec<Rig>,
}
impl Stage<'_> {
    fn one(&self, i: usize) -> (&Figure, u8) {
        match self.whos.get(i) { Some((d, h)) => (&d.figure, *h), None => (&self.figure, self.figure.has) }
    }""")
sub("let has = self.score.as_ref().map_or(self.figure.has, |s| s.left(self.figure.has, t));", "let has = |i: usize| if i == 0 { self.score.as_ref().map_or(self.one(0).1, |s| s.left(self.one(0).1, t)) } else { self.one(i).1 };")
sub("Figure { has, ..self.nth(&None, if h.iron.is_some() { 0 } else { i }).map_or(self.figure.clone(), |d| d.figure.clone()) }.pose(h, t)", "Figure { has: has(i), ..if self.whos.is_empty() { self.nth(&None, if h.iron.is_some() { 0 } else { i }).map_or(self.figure.clone(), |d| d.figure.clone()) } else { self.one(i).0.clone() } }.pose(h, t)")
sub('let d = st.nth(doll, i).expect("there is one");', 'let d = st.whos.get(i).map(|w| &w.0).or(st.nth(doll, i)).expect("there is one");')
sub("for (part, k) in st.score.as_ref().map(|s| s.apart(t)).unwrap_or_default() {", "for (part, k) in st.score.as_ref().filter(|_| i == 0).map(|s| s.apart(t)).unwrap_or_default() {")
sub("            let b = st.figure.piece(part).moved(*x);\n            match doll {", "            if let Some(d) = st.whose.get(i % st.whose.len().max(1)) { dolls.push(d.rig(&d.figure.piece(part).moved(*x), None)); continue; }\n            let b = st.figure.piece(part).moved(*x);\n            match doll {")
sub("    rigs.extend(dolls.iter().zip(&lit)", "    rigs.extend(st.about.iter().map(|r| (r, &one, Affine3A::IDENTITY, &[][..], &[][..])));\n    rigs.extend(dolls.iter().zip(&lit)")
sub("let st = Stage { stock, kept, crew, rig,", """let load = |d: &str| Doll::load(&format!("{dir}/{d}.doll")).unwrap_or_else(|| panic!("no such doll: {d}"));
            let whos: Vec<(Doll, u8)> = o.get("who").map(|v| v.split(',').map(|w| { let (d, h) = w.split_once(':').unwrap_or((w, "63")); (load(d), h.parse().unwrap()) }).collect()).unwrap_or_default();
            let whose: Vec<Doll> = o.get("parts").map(|v| v.split(',').map(load).collect()).unwrap_or_default();
            let mut about = vec![];
            if m.id == "vault" && n("racks", 1.0) > 0.5 {
                let busy: Vec<u16> = o.get("gaps").map(|v| v.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
                about = furnished(&spec, &dir, &busy, n("few", 0.0) > 0.5);
            }
            for (i, d) in o.get("done").map(|v| v.split(',').collect::<Vec<_>>()).unwrap_or_default().into_iter().enumerate() {
                let Some(q) = rig.sockets.iter().find(|q| q.name == format!("done.{i}")) else { continue };
                let f = rig.solve(&rig.still(), &[]);
                let d = load(d);
                about.push(d.rig(&d.figure.piece(bloom_mill::body::Part::Head).moved(f.bones[q.bone as usize] * Affine3A::from_translation(q.at)), None));
            }
            let st = Stage { whos, whose, about, stock, kept, crew, rig,""")
sub("/// How a head feels, by words.", '''/// Racks as they stand in the vault, and heads in all their places but some: made roughly, so that one sees what is mine beside them.
fn furnished(spec: &Spec, dir: &str, gaps: &[u16], few: bool) -> Vec<Rig> {
    use bloom_mill::{kit::Bench, stuff as S};
    let mut k = Bench::new(7);
    let at = bloom_mill::station::vault::racks(spec);
    for q in &at {
        k.moved((*q).into(), |k| {
            k.stand([0.0, 0.0, 0.0], [2.06, 0.50, 0.56], S::ENAMEL_GREEN).panel(bloom_mill::kit::F::Front, 0.06);
            k.stand([0.0, 0.50, 0.24], [2.06, 1.66, 0.05], S::PLATE_DARK);
            for x in [-1.0f32, 1.0] { k.stand([x, 0.50, 0.0], [0.05, 1.66, 0.05], S::PLATE_RUST); }
            k.beam([-1.03, 2.14, -0.28], [1.03, 2.14, -0.28], 0.05, 0.05, S::PLATE_RUST);
            for y in [0.7875f32, 1.519] { k.beam([-1.0, y - 0.16, 0.10], [1.0, y - 0.16, 0.10], 0.05, 0.06, S::BONE); for x in [-0.644f32, 0.0, 0.644] { k.lathe([x, y - 0.15, -0.019], [0.0, 1.0, 0.0], &[[0.05, 0.0], [0.09, 0.08], [0.115, 0.13]], 8, S::GULLET); k.cube([x, y - 0.20, -0.16], [0.20, 0.10, 0.02], S::ENAMEL); } }
        });
    }
    let mut out = vec![Rig::of(k)];
    let dolls: Vec<Doll> = ["nan", "basic", "nan_grey", "fem", "labor", "nan_worn", "misc", "fem_worn", "basic_worn"].iter().filter_map(|d| Doll::load(&format!("{dir}/{d}.doll"))).collect();
    for n in 0..at.len() as u16 * 6 {
        if gaps.contains(&n) || (n * 7 + 3) % 11 == 0 || few && n % 3 != 0 { continue; }
        let d = &dolls[(n as usize * 5 + n as usize / 4) % dolls.len()];
        let mut r = d.rig(&d.figure.piece(bloom_mill::body::Part::Head).moved(bloom_mill::station::vault::place(spec, n)), None);
        if (n * 5 + 2) % 7 == 0 { d.masked(&mut r, &bloom_mill::body::Mask { power: Some(0.0), lid: [Some(0.2); 2], ..Default::default() }); }
        out.push(r);
    }
    out
}
/// How a head feels, by words.''')
import re
sub("let st = Stage { stock: vec![], kept: vec![], crew: vec![], rig,", "let st = Stage { whos: vec![], whose: vec![], about: vec![], stock: vec![], kept: vec![], crew: vec![], rig,")
open(P+'examples/see.rs','w').write(s)
