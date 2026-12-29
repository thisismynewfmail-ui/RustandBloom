# the picture tool and the checker: heads stand upright in their collars or where the score has them, whoever uses the machine stands before it, lamps are as bright as they burn, a mask is seen
import sys
root = sys.argv[1]
def edit(path, pairs):
    p = root + '/' + path
    s = open(p).read(); was = s
    for mark, old, new in pairs:
        if mark in s: continue
        assert s.count(old) == 1, (path, mark, s.count(old))
        s = s.replace(old, new)
    if s != was: open(p, 'w').write(s); print('changed', path)
    else: print('nothing to do in', path)

edit('src/check.rs', [
 ('use crate::body::{Body, Figure, Held, Part, J, WHOLE};',
  "use crate::body::{Body, Figure, WHOLE};",
  "use crate::body::{Body, Figure, Held, Part, J, WHOLE};"),
 ('pub fn company(',
  "/// How everything stands at a moment, with somebody in it who is bent as it holds them.\n",
  """/// Whoever is there when a machine runs on heads, in the order in which a score knows them: the heads by place, held as it has them or upright in their collars; and after them whoever
/// uses it, who stands before it (`by`: where, feet and front) and has their hands at a head that is near enough.
pub fn company(rig: &Rig, f: &Frame, held: &[Held], heads: &dyn Fn(usize) -> Figure, by: (&Figure, Option<glam::Affine3A>), t: f32) -> Vec<Body> {
    let mut who = vec![];
    for i in 0..crate::station::throat::places(rig) {
        let g = heads(i);
        let g = Figure { has: Part::Head.bit(), ..g };
        let h = match held.get(i) { Some(h) if h.neck => h.clone(), _ => { let s = rig.socket(&format!("neck.{i}")); Held { seat: f.bones[s.bone as usize] * glam::Affine3A::from_translation(s.at), neck: true, fight: 0.3, ..Default::default() } } };
        who.push(g.pose(&h, t));
    }
    let (fig, Some(at)) = by else { return who };
    let b = &fig.build;
    let mut h = Held { seat: at * glam::Affine3A::from_translation(b.pos(J::Seat)), fight: 0.12, ..Default::default() };
    if let Some(n) = who.iter().min_by(|a, c| a.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))).total_cmp(&c.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))))) {
        h.sees = Some(n.pos(J::Head));
        if n.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))) < 0.62 {
            let side = at.transform_vector3(Vec3::X) * 0.17;
            let p = n.pos(J::Neck) + Vec3::Y * 0.10;
            h.pins = vec![(J::WristL, p - side, 1.0), (J::WristR, p + side, 1.0)];
        }
    }
    who.push(fig.pose(&h, t));
    who
}
/// Where whoever uses a machine stands: before it, looking at it, an arm's length from the front of it.
pub fn before(m: &Make) -> glam::Affine3A {
    glam::Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 0.0, -(m.room[1] * 0.5 + 0.75)))
}
/// How everything stands at a moment, with somebody in it who is bent as it holds them.
"""),
 ('company(rig, &f, &held,',
  "            who = s.held(rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect();\n",
  "            let held = s.held(rig, &p, &f, &who, t);\n            who = if m.sort == crate::station::Sort::Head { company(rig, &f, &held, &|_| fig.clone(), (fig, Some(before(m))), t) } else { held.iter().map(|h| fig.pose(h, t)).collect() };\n"),
 ("fn heads(m: &Make, rig: &Rig, f: &Frame, who: &[Body], said: &str)",
  "fn heads(m: &Make, rig: &Rig, f: &Frame, said: &str) -> Vec<String> {",
  "fn heads(m: &Make, rig: &Rig, f: &Frame, who: &[Body], said: &str) -> Vec<String> {"),
 ('(on its way from hand to hand it is where the score has it)',
  "        let at = f.bones[s.bone as usize] * glam::Affine3A::from_translation(s.at);\n",
  "        // (on its way from hand to hand it is where the score has it)\n        let at = who.get(i).map_or(f.bones[s.bone as usize] * glam::Affine3A::from_translation(s.at), |b| b.at(J::Neck));\n"),
 ('heads(m, &rig, &f, &[], "left alone")',
  'heads(m, &rig, &f, "left alone")', 'heads(m, &rig, &f, &[], "left alone")'),
 ('let (_, f, who) = moment(m, &spec, &rig, Some(&s), &fig, t);\n                    let v = heads(m, &rig, &f, &who,',
  'let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);\n                    let v = heads(m, &rig, &f, &format!',
  'let (_, f, who) = moment(m, &spec, &rig, Some(&s), &fig, t);\n                    let v = heads(m, &rig, &f, &who, &format!'),
])
edit('src/check.rs', [
 ('(whoever asks whether one can see her stands there and looks)',
  "    (m.habit)(rig, spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: s.map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.0, awake: 1.0, seed: 1, ..Default::default() });\n",
  "    let mut now = Now { clock: t, run: t, rate: 1.0, t: s.map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.0, awake: 1.0, seed: 1, ..Default::default() };\n    if m.sort == crate::station::Sort::Head {\n        // (whoever asks whether one can see her stands there and looks)\n        now.heads = [crate::station::Mind { there: true, on: true, size: HEAD[1] - HEAD[0], class: 1, ..Default::default() }; 6];\n        (now.clocks.near, now.clocks.stare, now.eyes) = (6.0, 4.0, Some(Vec3::new(0.2, 1.62, -(m.room[1] * 0.5 + 1.6))));\n    }\n    (m.habit)(rig, spec, &mut p, &now);\n"),
 ('names begin with `lid`',
  "/// names begin with `tip`), and one has to be able to see who it is.\nfn heads(m: &Make, rig: &Rig, f: &Frame, who: &[Body], said: &str)",
  "/// names begin with `tip`), and one has to be able to see who it is. (While something is being done some have lids that they shut: parts whose names begin with `lid`.)\nfn heads(m: &Make, rig: &Rig, f: &Frame, who: &[Body], said: &str)"),
 ('let lids: Vec<bool>',
  "        // from two metres before it, at the height of its eyes, one sees most of its face\n",
  "        // from two metres before it, at the height of its eyes, one sees most of its face\n        let lids: Vec<bool> = rig.bones.iter().map(|b| said != \"left alone\" && b.name.starts_with(\"lid\")).collect();\n"),
 ('m.options[o].takes != crate::station::takes::NOTHING',
  "            if m.sort == crate::station::Sort::Head && seed < 2 {\n", "            if m.sort == crate::station::Sort::Head && seed < 2 && m.options[o].takes != crate::station::takes::NOTHING {\n"),
 ('if lids[rig.verts[t[0] as usize].bone as usize] { return false; }',
  "            let hit = rig.idx.chunks_exact(3).any(|t| {\n",
  "            let hit = rig.idx.chunks_exact(3).any(|t| {\n                if lids[rig.verts[t[0] as usize].bone as usize] { return false; }\n"),
])
edit('src/draw.rs', [
 ('    /// how brightly its part burns\n',
  "    polish: f32,\n    heat: f32,\n}",
  "    polish: f32,\n    heat: f32,\n    /// how brightly its part burns\n    lit: f32,\n}"),
 ('(what has a lamp on it shines as brightly as that burns)',
  "    for (ri, (rig, fr, place, heat, _)) in all.iter().enumerate() {\n",
  "    for (ri, (rig, fr, place, heat, lamps)) in all.iter().enumerate() {\n        // (what has a lamp on it shines as brightly as that burns)\n        let mut lit = vec![f32::NAN; rig.bones.len()];\n        for (l, k) in rig.lamps.iter().zip(lamps.iter()) { lit[l.bone as usize] = lit[l.bone as usize].max(*k); }\n        if rig.lamps.is_empty() { if let Some(k) = lamps.first() { lit.fill(*k); } }\n"),
 ('heat: heat.get(v[0].bone as usize).copied().unwrap_or(0.0), lit:',
  "heat: heat.get(v[0].bone as usize).copied().unwrap_or(0.0) });",
  "heat: heat.get(v[0].bone as usize).copied().unwrap_or(0.0), lit: Some(lit[v[0].bone as usize]).filter(|k| !k.is_nan()).unwrap_or(1.0) });"),
 ('polish: 0.3, heat: 0.0, lit: 1.0 }',
  "polish: 0.3, heat: 0.0 }", "polish: 0.3, heat: 0.0, lit: 1.0 }"),
 ('glow * 2.3 * t.lit',
  "(l[i] * (1.0 - glow) + glow * 2.3)", "(l[i] * (1.0 - glow) + glow * 2.3 * t.lit)"),
])
edit('src/doll.rs', [
 ('pub fn masked(',
  "    /// Where all their corners are.\n",
  """    /// What is done to a face, painted on it: lids that a hook has drawn over what shines, and how much of it still shines. `r` is what [`Doll::rig`] has made of them.
    pub fn masked(&self, r: &mut Rig, m: &crate::body::Mask) {
        let (w, y0) = (r.w as usize, self.body.h as usize);
        let (fw, fh) = (self.face.w as usize, self.face.h as usize);
        // (an eye is whatever shines, on this side of the middle or on that)
        let shines = |p: &[u8; 4]| p[3] == 190 || p[3] == 236;
        let mut eyes = [[usize::MAX, 0, usize::MAX, 0]; 2];
        for y in 0..fh { for x in 0..fw {
            if !shines(&r.px[(y0 + y) * w + x]) { continue; }
            let e = &mut eyes[(x >= fw / 2) as usize];
            *e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)];
        } }
        for (i, e) in eyes.iter().enumerate() {
            let Some(open) = m.lid[i] else { continue };
            if e[0] > e[1] { continue; }
            // the colour of the cheek under it
            let skin = r.px[(y0 + (e[3] + 2).min(fh - 1)) * w + (e[0] + e[1]) / 2];
            let skin = if shines(&skin) || skin[3] == 0 { [96, 88, 82, 255] } else { skin };
            let high = e[3] - e[2] + 1;
            let shut = (high as f32 * (1.0 - open.clamp(0.0, 1.0))).round() as usize;
            for y in 0..shut { for x in e[0]..=e[1] {
                let k = if y + 1 == shut { 0.35 } else { 0.86 };
                let p = &mut r.px[(y0 + e[2] + y) * w + x];
                *p = [(skin[0] as f32 * k) as u8, (skin[1] as f32 * k) as u8, (skin[2] as f32 * k) as u8, 255];
            } }
        }
        if let Some(k) = m.power {
            for y in 0..fh { for x in 0..fw {
                let p = &mut r.px[(y0 + y) * w + x];
                if shines(p) {
                    let white = (k - 1.0).clamp(0.0, 1.0);
                    let dim = 0.10 + 0.90 * k.min(1.0);
                    for c in 0..3 { p[c] = ((p[c] as f32 * dim) * (1.0 - white) + 255.0 * white) as u8; }
                }
            } }
        }
    }
    /// Where all their corners are.
"""),
])
edit('examples/mill.rs', [
 ('use bloom_mill::station::throat;',
  "use bloom_mill::station::{self, Clocks, Job, Make, Mind, Now, Spec};",
  "use bloom_mill::station::throat;\nuse bloom_mill::station::{self, Clocks, Job, Make, Mind, Now, Sort, Spec};"),
 ('    /// where whoever uses it stands',
  "    now: Now,\n    make: &'a Make,\n",
  "    now: Now,\n    job: Job,\n    /// where whoever uses it stands, and how fast they walk by (metres a second, to their right)\n    by: (Affine3A, Vec3),\n    make: &'a Make,\n"),
 ('throat::meanwhile(&mut now',
  "        (self.make.habit)(&self.rig, &self.spec, &mut p, &Now { clock: t, run: t, t: self.score.as_ref().map(|_| t), ..self.now });\n",
  "        let mut now = Now { clock: t, run: t, t: self.score.as_ref().map(|_| t), ..self.now };\n        if let (Some(s), Sort::Head) = (&self.score, self.make.sort) { throat::meanwhile(&mut now, self.make, s, &self.job); }\n        (self.make.habit)(&self.rig, &self.spec, &mut p, &now);\n"),
 ('Sort::Head { self.company(',
  "            who = held.iter().map(|h| Figure { has, ..self.figure.clone() }.pose(h, t)).collect();\n",
  "            who = if self.make.sort == Sort::Head { self.company(&f, &held, t) } else { held.iter().map(|h| Figure { has, ..self.figure.clone() }.pose(h, t)).collect() };\n"),
 ('    /// The heads in their places, and whoever uses it.',
  "    fn pose(&self, t: f32) -> Pose {\n",
  "    /// The heads in their places, and whoever uses it.\n    fn company(&self, f: &Frame, held: &[Held], t: f32) -> Vec<Body> {\n        let at = Affine3A::from_translation(self.by.1 * t) * self.by.0;\n        check::company(&self.rig, f, held, &|i| self.heads.get(i).map_or(self.figure.clone(), |d| d.figure.clone()), (&Figure { has: 63, ..Figure::new(1.7) }, Some(at)), t)\n    }\n    fn pose(&self, t: f32) -> Pose {\n"),
 ('if !nobody && st.make.sort != Sort::Head {',
  "    if !nobody {\n", "    if !nobody && st.make.sort != Sort::Head {\n"),
 ('let seated = if held.is_empty()',
  "    for (i, d) in st.heads.iter().enumerate() {\n",
  "    let seated = if held.is_empty() || st.score.is_none() { st.company(&f, &[], t) } else { who.clone() };\n    let mut burns = vec![];\n    for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort == Sort::Head) {\n        let Some(b) = seated.get(i) else { continue };\n        let mut r = d.rig(b, None);\n        let mut mask = held.get(i).map(|h| h.mask).unwrap_or_default();\n        if !st.now.heads[i].on && held.is_empty() { mask.power = Some(0.0); mask.lid = [Some(0.1); 2]; }\n        d.masked(&mut r, &mask);\n        burns.push((dolls.len(), mask.power.unwrap_or(1.0)));\n        dolls.push(r);\n    }\n    // (whoever uses it, if one wants to see them)\n    if st.make.sort == Sort::Head && st.shows_user { if let Some(b) = seated.last() { loose.extend(Figure::new(1.7).boxes(b)); } }\n    for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort != Sort::Head) {\n"),
 ('    shows_user: bool,', "    /// the rail of the Line, where it passes through\n", "    shows_user: bool,\n    /// the rail of the Line, where it passes through\n"),
 ('let lit: Vec<[f32; 1]> =',
  "    rigs.extend(dolls.iter().map(|d| (d, &one, Affine3A::IDENTITY, &[][..], &[][..])));\n",
  "    let lit: Vec<[f32; 1]> = (0..dolls.len()).map(|i| [burns.iter().find(|b| b.0 == i).map_or(1.0, |b| b.1.max(0.02))]).collect();\n    rigs.extend(dolls.iter().zip(&lit).map(|(d, l)| (d, &one, Affine3A::IDENTITY, &[][..], &l[..])));\n"),
 ('let option = o.get("option")',
  "            let job = Job { option: n(\"option\", 0.0) as u8,",
  "            // (by its number or by its name)\n            let option = o.get(\"option\").map_or(0, |v| v.parse().ok().or_else(|| m.option(v)).unwrap_or_else(|| panic!(\"{} has no {v:?}\", m.id)));\n            let job = Job { option,"),
 ('job, by, shows_user, make: m',
  "let st = Stage { rig, spec, heads, now, make: m, score,",
  "let by = (Affine3A::from_translation(Vec3::new(n(\"ux\", 0.0), 0.0, n(\"uz\", 0.0))) * check::before(m), Vec3::new(n(\"walk\", 0.0), 0.0, 0.0));\n            let shows_user = n(\"user\", 0.0) > 0.5;\n            let st = Stage { rig, spec, heads, now, job, by, shows_user, make: m, score,"),
 ('(each is as large as it is, and of its own class)',
  "            for h in now.heads.iter_mut().take(heads.len()) { *h = mind(&n); }\n",
  "            // (each is as large as it is, and of its own class)\n            let like = |d: &Doll, name: &str| {\n                let c = d.corners(&d.figure.piece(bloom_mill::body::Part::Head));\n                let (lo, hi) = c.iter().fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(*p), a.1.max(*p)));\n                (hi - lo.max(Vec3::new(-9.0, 0.0, -9.0)), [\"basic\", \"fem\", \"nan\", \"labor\", \"misc\"].iter().position(|k| name.starts_with(k)).unwrap_or(2) as u8)\n            };\n            for (i, h) in now.heads.iter_mut().take(heads.len()).enumerate() { *h = mind(&n); (h.size, h.class) = like(&heads[i], who[i]); }\n            let place = (n(\"place\", 0.0) as usize).min(5);\n            let job = if now.heads[place].there && m.sort == Sort::Head { Job { mind: now.heads[place], awake: now.heads[place].on, ..job } } else { job };\n            let score = if m.sort == Sort::Head { score.map(|_| (m.score)(&rig, &spec, &job)) } else { score };\n"),
 ('[user=1 ux= uz= walk=]',
  "[light=plain|mill] [idle=1]", "[light=plain|mill] [user=1 ux= uz= walk=] [idle=1]"),
 ('[option=0|name]', "mill one <station> out.png [option=0]", "mill one <station> out.png [option=0|name]"),
])
