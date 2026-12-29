#!/usr/bin/env python3
# my few lines in files that are not mine: laid over whatever stands there, once. patch.py <root of the crate>
import sys
P=sys.argv[1].rstrip('/')+'/'
def do(f, pairs):
    s=open(P+f).read(); was=s
    for name, mark, old, new in pairs:
        if mark in s: continue
        if old not in s: print(f"!! {f}: {name}: there is no place for it any more"); continue
        s=s.replace(old,new,1); print(f"{f}: {name}")
    if s!=was: open(P+f,'w').write(s)

do('src/rig.rs', [
 ('was','pub was: Vec<Option<(Reach, f32)>>', "    pub reach: Vec<Option<Reach>>,\n    pub things: Vec<Rests>,\n",
  "    pub reach: Vec<Option<Reach>>,\n    /// what the habit wanted of an arm, and how much of that is still in it: while a score begins, and as it ends\n    pub was: Vec<Option<(Reach, f32)>>,\n    pub things: Vec<Rests>,\n"),
 ('still','was: vec![None; self.arms.len()]', "reach: vec![None; self.arms.len()], things: vec![]", "reach: vec![None; self.arms.len()], was: vec![None; self.arms.len()], things: vec![]"),
 ('bend','let want = |r: &Reach|', """        let (tip, mut d, roll, open) = match &p.reach[k] {
            None => (home, foot.transform_vector3(a.home.1).normalize_or(Vec3::NEG_Y), 0.0, 0.4),
            Some(r) => {
                let (s, e) = (Vec3::from(self.frame(r.from, p, who, bones, 0).translation), Vec3::from(self.frame(r.to, p, who, bones, 0).translation));
                let tip = s.lerp(e, r.mix) + r.arc * (4.0 * r.mix.clamp(0.0, 1.0) * (1.0 - r.mix.clamp(0.0, 1.0))) + r.shake;
                let root = foot.transform_point3(Vec3::Y * a.lift);
                let (w0, w1) = (self.way(r.way.0, tip, root, p, who, bones), self.way(r.way.1, tip, root, p, who, bones));
                (tip, turned_to(w0, w1, r.way.2), r.roll, r.open)
            }
        };
""", """        let want = |r: &Reach| {
            let (s, e) = (Vec3::from(self.frame(r.from, p, who, bones, 0).translation), Vec3::from(self.frame(r.to, p, who, bones, 0).translation));
            let tip = s.lerp(e, r.mix) + r.arc * (4.0 * r.mix.clamp(0.0, 1.0) * (1.0 - r.mix.clamp(0.0, 1.0))) + r.shake;
            let root = foot.transform_point3(Vec3::Y * a.lift);
            let (w0, w1) = (self.way(r.way.0, tip, root, p, who, bones), self.way(r.way.1, tip, root, p, who, bones));
            (tip, turned_to(w0, w1, r.way.2), r.roll, r.open)
        };
        let (tip, mut d, roll, open) = match (&p.reach[k], &p.was[k]) {
            (None, _) => (home, foot.transform_vector3(a.home.1).normalize_or(Vec3::NEG_Y), 0.0, 0.4),
            (Some(r), None) => want(r),
            // (what the habit had it do is not broken off: it sets out from there)
            (Some(r), Some((w, k))) => { let (a, b) = (want(r), want(w)); (a.0.lerp(b.0, *k), turned_to(a.1, b.1, *k), a.2 + (b.2 - a.2) * k, a.3 + (b.3 - a.3) * k) }
        };
"""),
])
do('src/score.rs', [
 ('long','/** longer or shorter along its own y', "/** 0 cold .. 1 white hot */ Heat }", "/** 0 cold .. 1 white hot */ Heat, /** longer or shorter along its own y, from 0: a bellows, a column of oil */ Long, /** thicker or thinner across it, from 0: what is wound up */ Wide }"),
 ('long2','Dof::Long =>', "                Dof::Heat => p.heat(*b, v),\n", "                Dof::Heat => p.heat(*b, v),\n                Dof::Long => p.grow[i].y *= (1.0 + v).max(crate::station::GONE),\n                Dof::Wide => { let k = (1.0 + v).max(crate::station::GONE); p.grow[i].x *= k; p.grow[i].z *= k; }\n"),
 ('was','let gives = ', """        for (i, a) in self.arms.iter().enumerate() {
            if a.tip.len() < 2 && a.way.len() < 2 {
                continue;
            }
""", """        // (an arm that its habit has kept busy sets out from there, and goes back to it at the end)
        let gives = { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; 1.0 - s(t / 0.55).min(s((self.long - t) / 0.60)) };
        for (i, a) in self.arms.iter().enumerate() {
            if a.tip.len() < 2 && a.way.len() < 2 {
                continue;
            }
            p.was[i] = p.reach[i].filter(|_| gives > 0.0).map(|r| (r, gives));
"""),
])
do('examples/mill.rs', [
 ('mask','(what is done to their face is seen here as well)', "                (Some(d), None) => dolls.push(d.rig(&b, None)),\n                _ => loose.extend(st.figure.boxes(&b)),\n", "                // (what is done to their face is seen here as well)\n                (Some(d), None) => { let mut r = d.rig(&b, None); d.masked(&mut r, &h.mask); burns.push((dolls.len(), h.mask.power.unwrap_or(1.0))); dolls.push(r); }\n                _ => loose.extend(st.figure.boxes(&b)),\n"),
 ('burns','    let mut dolls = vec![];\n    let mut burns = vec![];\n', "    let mut loose = vec![];\n    let mut dolls = vec![];\n", "    let mut loose = vec![];\n    let mut dolls = vec![];\n    let mut burns = vec![];\n"),
 ('burns2','{ st.company(&f, &[], t) } else { who.clone() };\n    for (i, d)', "{ st.company(&f, &[], t) } else { who.clone() };\n    let mut burns = vec![];\n", "{ st.company(&f, &[], t) } else { who.clone() };\n"),
])
do('src/phrases.rs', [
 ('seen','(measured from the neck: from the face it would run after itself, and turn the head right over)', "        self.sees(0, h.t + long * 0.4, Some(Spot::limb(J::Face, [0.0, 0.0, -0.35])));\n", "        // (measured from the neck: from the face it would run after itself, and turn the head right over)\n        self.sees(0, h.t + long * 0.4, Some(Spot::limb(J::Neck, [0.0, 0.24, -0.55])));\n"),
 ('shown','Some(Spot::limb(J::Neck, [0.0, 0.22, -0.60]))', "        self.sees(0, h.t - 0.3, Some(face.off([0.0, 0.0, -0.42])));\n", "        self.sees(0, h.t - 0.3, Some(Spot::limb(J::Neck, [0.0, 0.22, -0.60])));\n"),
])
