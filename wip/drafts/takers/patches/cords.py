import sys
root = sys.argv[1]; bad = 0
p = root + '/src/rig.rs'; s = open(p).read()
def put(a, b):
    global s, bad
    if b in s and (a not in s or a in b): return
    if a not in s: print('NOT FOUND:', a[:100].replace('\n', ' | ')); bad += 1; return
    s = s.replace(a, b, 1)
put('''        let rests = |i: usize| p.turn[i] == Quat::IDENTITY && p.slide[i] == Vec3::ZERO && p.grow[i] == Vec3::ONE;
        for i in 0..self.bones.len() {''','''        let rests = |i: usize| p.turn[i] == Quat::IDENTITY && p.slide[i] == Vec3::ZERO && p.grow[i] == Vec3::ONE;
        let mut rides = vec![0u16; if p.rides.is_empty() { 0 } else { self.bones.len() }];
        for (k, r) in p.rides.iter().enumerate() { rides[r.0 as usize] = k as u16 + 1; }
        for i in 0..self.bones.len() {''')
put('''        let gap = (b - a).length();
        let sag = Vec3::NEG_Y * c.hang * (c.long - gap).max(0.0) * 0.75;''','''        let gap = (b - a).length();
        // (some of it may be wound up)
        let now = p.cords.get(seed as usize).copied().unwrap_or_default();
        let all = now.long.map_or(c.long, |l| l.max(0.0));
        let sag = Vec3::NEG_Y * c.hang * (all - gap).max(0.0) * 0.75;''')
put('''if was > least && (run(was) - c.long).abs() < c.long * 0.002 { 0.0 } else { h = least; run(least) - c.long };''','''if was > least && (run(was) - all).abs() < all * 0.002 { 0.0 } else { h = least; run(least) - all };''')
put('''            let (mut lo, mut hi) = (least, c.long * 1.5);
            let mut over = run(hi) - c.long;''','''            let (mut lo, mut hi) = (least, all * 1.5);
            let mut over = run(hi) - all;''')
put('''                    let q = run(h) - c.long;
                    if q.abs() < c.long * 0.002 { break; }''','''                    let q = run(h) - all;
                    if q.abs() < all * 0.002 { break; }''')
put('''        let live = c.live * p.rate;
        let mut stirs''','''        let live = c.live * p.rate + now.live;
        // (its links keep their size, and come out of the drum one after the other)
        let pitch = (c.long / n as f32).max(long / n as f32);
        let mut stirs''')
put('''            let s = (i as f32 + 0.5) / n as f32 * long;
            while k + 1 < M''','''            let s = if now.long.is_some() { long - (n as f32 - i as f32 - 0.5) * pitch } else { (i as f32 + 0.5) / n as f32 * long };
            if s < -0.5 * pitch {
                bones[*link as usize] = Affine3A::from_scale_rotation_translation(Vec3::splat(crate::station::GONE), Quat::IDENTITY, a);
                continue;
            }
            while k + 1 < M''')
put('''            if live > 0.0 {
                let t = i as f32 / n as f32;
                let on = i as f32 * 0.4;''','''            let t = (s / long.max(0.01)).clamp(0.0, 1.0);
            if now.wave[1] != 0.0 {
                let u = 1.0 - ((t - now.wave[0]) / 0.16).abs();
                if u > 0.0 { q += (Vec3::Y - d * d.y).normalize_or(across(d).1) * now.wave[1] * u * u * (3.0 - 2.0 * u) * (t * (1.0 - t) * 14.0).min(1.0); }
            }
            if live > 0.0 {
                let on = i as f32 * 0.4;''')
if not bad: open(p, 'w').write(s)
print('cords:', 'all in' if not bad else f'{bad} not found')
