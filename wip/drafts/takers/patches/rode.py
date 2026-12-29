import sys
root = sys.argv[1]; bad = 0
def edit(path, pairs):
    global bad
    p = root + '/' + path; s = open(p).read(); q = s
    for a, b in pairs:
        if b in s: continue
        if a not in s: print('NOT FOUND in', path, ':', a[:110].replace('\n', ' | ')); bad += 1; continue
        s = s.replace(a, b, 1)
    if s != q and not bad: open(p, 'w').write(s)
edit('src/rig.rs', [
('''    pub rides: Vec<(Id, Rests)>,
''','''    pub rides: Vec<(Id, Rests)>,
    /// where such a part was by itself before it was told that, and how much of it is left, 1 .. 0: as `was` for arms
    pub rode: Vec<(Id, Rests, f32)>,
'''),
('''rides: vec![], cords:''','''rides: vec![], rode: vec![], cords:'''),
('''was, things, heeds, rides, cords, rate, now, says } = p;''','''was, things, heeds, rides, rode, cords, rate, now, says } = p;'''),
('''        rides.clear();
''','''        rides.clear();
        rode.clear();
'''),
('''                Role::Plain if rides.get(i).is_some_and(|r| *r > 0) => out.bones[i] = self.between(&p.rides[rides[i] as usize - 1].1, p, who, &out.bones, 0) * own(i),''','''                Role::Plain if rides.get(i).is_some_and(|r| *r > 0) => {
                    let mut x = self.between(&p.rides[rides[i] as usize - 1].1, p, who, &out.bones, 0);
                    if let Some((_, r, k)) = p.rode.iter().find(|r| r.0 as usize == i && r.2 > 0.0) {
                        let ((_, qa, a), (_, qb, b)) = (x.to_scale_rotation_translation(), self.between(r, p, who, &out.bones, 0).to_scale_rotation_translation());
                        x = Affine3A::from_rotation_translation(qa.slerp(qb, *k), a.lerp(b, *k));
                    }
                    out.bones[i] = x * own(i);
                }'''),
])
edit('src/score.rs', [
('''            p.rides.retain(|q| q.0 != *b);
            p.rides.push((*b, r));''','''            // (from wherever it was by itself, and back there at the end)
            let left = { let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; 1.0 - s(t / 0.7).min(s((self.long - t) / 0.7)) };
            p.rode.retain(|q| q.0 != *b);
            if left > 0.0 { if let Some(was) = p.rides.iter().find(|q| q.0 == *b) { p.rode.push((*b, was.1, left)); } }
            p.rides.retain(|q| q.0 != *b);
            p.rides.push((*b, r));'''),
('''            if let Some(l) = &q.long { o.long = Some(l.at(t)); }''','''            if let Some(l) = &q.long {
                let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
                let (to, k) = (l.at(t), s(t / 0.7).min(s((self.long - t) / 0.7)));
                o.long = Some(o.long.map_or(to, |was| was + (to - was) * k));
            }'''),
])
edit('src/station/idle.rs', [
('''    if k > 0.5 { for r in q.rides { p.rides.retain(|w| w.0 != r.0); p.rides.push(r); } }''','''    for r in q.rides {
        // (and a part that was where it was made goes over from there)
        let was = p.rides.iter().find(|w| w.0 == r.0).map(|w| w.1).unwrap_or_else(|| { let b = &rig.bones[r.0 as usize]; let (_, turn, at) = b.rest.to_scale_rotation_translation(); let s = (crate::rig::Spot::On(b.on, at), turn); crate::rig::Rests { from: s, to: s, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 } });
        p.rides.retain(|w| w.0 != r.0);
        p.rode.retain(|w| w.0 != r.0);
        if k < 1.0 { p.rode.push((r.0, was, 1.0 - k)); }
        p.rides.push(r);
    }'''),
])
print('rode:', 'all in' if not bad else f'{bad} not found')
sys.exit(1 if bad else 0)
