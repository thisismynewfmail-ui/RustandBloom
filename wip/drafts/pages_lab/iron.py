p='/tmp/claude-0/s/988394540130/scratchpad/copy/pages/rust/crates/bloom_core/src/droid/wrought.rs'; t=open(p).read()
def rep(a,b,n=1):
    global t
    assert t.count(a)>=1, a[:160]
    t=t.replace(a,b) if n==0 else t.replace(a,b,n)
# ---- the metals of the house
a=t.index('/// The eight materials of a thing:'); b=t.index('/// Whatever is on the bench while a thing is put together.')
t=t[:a]+'''// The metals of the house, as its machines are made of them (`bloom_mill::stuff`): dark, dull and heavy, so that whatever has a colour is hers.
/// what nearly all of it is
const BLACK_IRON: Mat = Mat::new([0x141315, 0x1E1D1F, 0x2A292C, 0x39383B, 0x4B494B, 0x625F60]).fall(0.14).belly(0.2).grain(0.9).fleck((0x3C2A22, 0.12)).sheen(0.4);
/// collars, where a limb ends; and whatever has always been of brass
const DULL_BRASS: Mat = Mat::new([0x2E2210, 0x483617, 0x665021, 0x846A30, 0xA28645, 0xC2A766]).fall(0.12).belly(0.2).edge(0.2).sheen(0.55);
/// plates with something on them, and rivets
const ZINC: Mat = Mat::new([0x2E3033, 0x424549, 0x595D61, 0x71767A, 0x8B9094, 0xA9AEB1]).fall(0.12).belly(0.2).grain(0.8).sheen(0.35);
const PINS: Mat = Mat::new([0x2B2D31, 0x3E4246, 0x565B60, 0x70767B, 0x8F9599, 0xB2B7BA]).fall(0.2).belly(0.3).sheen(0.7);
const HIDE: Mat = Mat::new([0x1C120D, 0x2B1C14, 0x3D2A1E, 0x51392A, 0x684B38, 0x816049]).fall(0.12).belly(0.2).clump(2.0).sheen(0.15);

/// The materials of a thing: iron with a breath of the shell in it, dull brass (or steel), leather, cord in the colour of the hair, the second coat, zinc, and the light behind an eye.
fn look_of(d: &Drawn) -> Look {
    let l = d.parts.first().or(d.head.as_ref());
    let t = l.map(|l| shell::tints(l, &l.model().paint));
    let (own, second) = t.map_or((0x8A8478, 0x4A4C52), |t| (hex(t.shell), hex(t.second)));
    Look {
        metal: BLACK_IRON.stained(own, 0.07),
        dark: look::PITCH.fall(0.2).belly(0.2),
        trim: if d.steel { PINS } else { DULL_BRASS },
        wood: HIDE,
        wrap: look::CORD.stained(d.hair, 0.90),
        blade: PINS,
        accent: paint(second, 0.22),
        glow: paint(blend(d.iris, 0xFFF4DC, 0.45), 0.4).glow(0.85),
        bare: ZINC,
        ..BARE
    }
    .sorted()
}

'''+t[b:]
# ---- cord in the colour of her hair, wound round something
rep('''/// A band round it, thin.''','''/// Cord wound round a limb, in the colour of the hair: of two that are alike it is what tells the one from the other.
fn wound(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.22), lo * T, hi * T, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);
}
/// (what stands on end is painted lying down, and one turn after the other goes across it)
fn turns(t: &mut Tile, _: &mut Dice) {
    for u in (0..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } }
}
/// A band round it, thin.''')
rep('''fn grip_on(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.30), lo * T, hi * T, k.wood).draw(F::Round, |t, _| for u in 0..t.w { if u % 3 == 0 { for v in 0..t.h { t.lift(u, v, -1) } } });
    for y in [lo, hi] { b.post(&ring(r * T + 0.55), y * T - 0.35, y * T + 0.35, k.trim); }
}''','''fn grip_on(b: &mut Bench, k: &Look, r: f32, lo: f32, hi: f32) {
    b.post(&ring(r * T + 0.30), lo * T, hi * T, k.wood).draw(F::Round, |t, _| for u in 0..t.w { if u % 3 == 0 { for v in 0..t.h { t.lift(u, v, -1) } } });
    // (and at either end some turns of cord hold it)
    let n = (hi - lo) * 0.16;
    for (a, c) in [(lo, lo + n), (hi - n, hi)] { wound(b, k, r + 0.006, a, c); }
}''')
# ---- staples: hers, and those of the thing
rep('for i in 0..w.d.mended.min(6) {','let hers: u8 = w.d.parts.iter().map(|l| l.mended).fold(0, |a, m| a.saturating_add(m));\n    for i in 0..w.d.mended.saturating_add(hers).min(7) {')
# ---- the number: on zinc
rep('''[wide * T + 0.4, down as f32 * q + 0.4, 0.5], k.trim);''','''[wide * T + 0.4, down as f32 * q + 0.4, 0.5], k.metal);''')
rep('''[0.0, -q, 0.0], &rows, k.trim);''','''[0.0, -q, 0.0], &rows, k.bare);''')
rep("""if rim { 'b' } else if first || second { 'g' } else { 'e' }""","""if rim { '2' } else if first || second { '0' } else { '4' }""")
# ---- the lantern
rep('w.b.post(&ring(r + 0.35), hi, hi + 0.7, l.trim);','w.b.post(&ring(r + 0.35), hi, hi + 0.7, l.metal);')
rep('[0.4, hi - lo, 0.4], l.trim);','[0.36, hi - lo, 0.36], l.blade);')
rep('b.post(&ring(r * 0.46), lo, (mid - glass * 0.70) * T, l.trim);','b.post(&ring(r * 0.46), lo, (mid - glass * 0.70) * T, l.dark);')
rep('w.b.post(&ring(r), low * T, rim * T, l.trim);','w.b.post(&ring(r), low * T, rim * T, l.metal);\n        w.b.post(&ring(r + 0.18), rim * T - 0.42, rim * T - 0.02, l.trim);')
rep('[1.0, 1.5, 1.9 * k.max(0.9)], l.trim);','[0.8, 1.2, 1.7 * k.max(0.9)], l.bare);')
rep('[0.7, 0.8, 1.7 * k.max(0.9)], l.trim);','[0.62, 0.6, 1.6 * k.max(0.9)], l.bare);')
rep('[0.080 * T, 1.0, 1.5 * k.max(0.9)], l.wood).draw(F::All, |t, _| for u in (1..t.w).step_by(3) { for v in 0..t.h { t.lift(u, v, -1) } });','[0.080 * T, 1.0, 1.5 * k.max(0.9)], l.wrap).draw(F::All, |t, _| for u in (1..t.w).step_by(2) { for v in 0..t.h { t.lift(u, v, -1) } });')
# ---- pins, caps and cups
rep('[0.85 * g, 0.85 * g, 0.4], k.trim);','[0.85 * g, 0.85 * g, 0.4], k.bare);')
rep('b.post(&ring(r * T * 0.92 + 0.3), top - 0.6, top + 1.6, k.trim);','b.post(&ring(r * T * 0.92 + 0.3), top - 0.6, top + 1.6, k.metal);')
rep('w.iron(to * q.wrist(), |b| band(b, k.trim, r, 0.018, 0.010));','w.iron(to * q.wrist(), |b| wound(b, &k, r, 0.012, 0.100));')
rep('b.post(&ring(c * T * 0.86), 0.012 * T, 0.036 * T, k.trim);','b.post(&ring(c * T * 0.86), 0.012 * T, 0.026 * T, k.trim);')
rep('[g * 2.4, g * 2.4, 0.9], k.trim); }','[g * 2.2, g * 2.2, 0.8], k.blade); }')
rep('[3.6 * s, 1.0 * s, 1.3], k.trim);','[3.6 * s, 1.0 * s, 1.3], k.metal);')
rep('w.iron(to * q.at[FARM], |b| band(b, k.trim, e, 0.0, 0.014));','w.iron(to * q.at[FARM], |b| band(b, k.metal, e, 0.0, 0.014));')
rep('w.b.cube([0.0, -1.5, 0.0], [1.6, 1.4, 1.6], k.trim);','w.b.cube([0.0, -1.5, 0.0], [1.6, 1.4, 1.6], k.metal);')
rep('[0.86 * g, 0.75 * g, 0.92 * g], k.trim);','[0.80 * g, 0.55 * g, 0.86 * g], k.metal);')
rep('w.b.cube(a.into(), [0.9 * big, 0.9 * big, 0.9 * big], k.trim);','w.b.cube(a.into(), [0.8 * big, 0.8 * big, 0.8 * big], k.metal);')
# (the key: cord round the wrist)
rep('''        w.iron(to * q.end, |b| collar(b, &k, r, 0.018 * big));
        // ---- the ring one has it by''','''        w.iron(to * q.end, |b| collar(b, &k, r, 0.014 * big));
        let c = girth(&q, HAND, 0.0, 0.02);
        w.iron(to * q.wrist(), |b| wound(b, &k, c, -0.004, 0.022 * big));
        // ---- the ring one has it by''')
# ---- the stitch
rep('w.b.post(&ring(r + 0.9), 0.0, 0.7, k.trim);','w.b.post(&ring(r + 0.9), 0.0, 0.7, k.metal);')
rep('w.b.post(&ring(r + 0.55), 0.7, 1.0, k.metal);\n        for (i, g)','w.b.post(&ring(r + 0.55), 0.7, 1.0, k.trim);\n        for (i, g)')
rep('1.42 + i as f32 * 0.42, k.trim); }','1.42 + i as f32 * 0.42, k.metal); }')
rep('[0.040 * s, 0.7, 0.052 * s], k.trim);','[0.040 * s, 0.7, 0.052 * s], k.metal);')
rep('b.post(&ring(0.011 * s), -0.013 * s, 0.013 * s, k.wrap);\n            for y in [-0.015f32, 0.015] { b.post(&ring(0.015 * s), y * s - 0.35, y * s + 0.35, k.wood); }','b.post(&ring(0.0155 * s), -0.015 * s, 0.015 * s, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);\n            for y in [-0.017f32, 0.017] { b.post(&ring(0.018 * s), y * s - 0.3, y * s + 0.3, k.wood); }')
# ---- the brolly
rep('b.post(&ring(0.9), crown - 0.25 * T, crown - 0.215 * T, k.trim);','b.post(&ring(0.9), crown - 0.25 * T, crown - 0.215 * T, k.metal);')
rep('b.post(&ring(0.95), foot * T, foot * T + 1.6, k.trim);','b.post(&ring(0.95), foot * T, foot * T + 0.7, k.trim);\n            b.post(&ring(0.85), foot * T + 0.7, foot * T + 4.6, k.wrap).draw(F::Flanks, turns).draw(F::Ends, turns);')
# ---- lodestar and valuer
rep('w.b.cube([0.0, 0.0, -r - 0.5], [1.3, 0.5, 1.2], k.trim);','w.b.cube([0.0, 0.0, -r - 0.5], [1.1, 0.5, 1.0], k.blade);\n        // (on a cord, so that nobody drops it)\n        let c = |a: f32| [a.sin() * 1.5, -0.1, -r - 2.2 - a.cos() * 1.7];\n        for i in 0..7 { let a = |i: i32| i as f32 / 7.0 * std::f32::consts::TAU; w.b.rod(c(a(i)), c(a(i + 1)), 0.42, false, k.wrap); }')
rep('strap(&mut w.b, &v, Vec3::Z * 1.35, 0.36, k.wood);','strap(&mut w.b, &v, Vec3::Z * 1.35, 0.30, k.wood);\n    // (stitched down both its edges)\n    for s in [-1.0f32, 1.0] { let e: Vec<Vec3> = v.iter().map(|p| *p + Vec3::Z * s * 0.0105).collect(); strap(&mut w.b, &e, Vec3::Z * 0.34, 0.44, k.wrap); }')
rep('w.b.cube(b.into(), [1.1, 0.6, 1.8], k.trim);','w.b.cube(b.into(), [1.1, 0.6, 1.8], k.bare);')
rep('w.b.cube([at[0] + cx, at[1] + 0.35, cz], [sx, 0.7, sz], k.trim); }','w.b.cube([at[0] + cx, at[1] + 0.35, cz], [sx, 0.7, sz], k.metal); }')
rep('[1.2, 0.5, 0.2], k.trim);','[1.2, 0.5, 0.2], k.metal);',0)
# ---- the backbone as a thing
rep('w.b.post(&ring(1.15 * s), -9.4 * s, -8.6 * s, k.trim);','w.b.post(&ring(1.15 * s), -9.4 * s, -8.6 * s, k.metal);')
# ---- the longeye
rep('(r * 2.0 + 0.02) * T * 0.72, 1.4], k.trim);','(r * 2.0 + 0.02) * T * 0.72, 1.2], k.metal);')
rep('w.b.cube([elbow.x * T + 3.4, over * T - 1.2, (elbow.z + 0.10) * T], [1.1, 1.1, 1.1], k.trim);','w.b.cube([elbow.x * T + 3.4, over * T - 1.2, (elbow.z + 0.10) * T], [1.1, 1.1, 1.1], k.blade);')
# ---- plates and helm: zinc for buckles and rivets, cord round the rim
rep('w.b.cube((v[0] * T).into(), [2.3, 1.5, 0.9], k.trim);','w.b.cube((v[0] * T).into(), [2.1, 1.3, 0.8], k.bare);')
rep('w.b.cube((v[0] * T).into(), [0.8, 2.3, 1.4], k.trim);','w.b.cube((v[0] * T).into(), [0.7, 2.1, 1.2], k.bare);')
rep('w.b.cube((v[3] * T).into(), [0.6, 1.8, 1.2], k.trim);','w.b.cube((v[3] * T).into(), [0.5, 1.6, 1.1], k.bare);')
rep('w.b.post(&oval(1.02), -0.5, 0.6, k.trim);','w.b.post(&oval(1.02), -0.5, 0.6, k.wrap);')
rep('a.cos() * 0.082 * T], [1.0, 0.8, 0.8], k.trim); }','a.cos() * 0.082 * T], [0.9, 0.7, 0.7], k.bare); }')

# ---- (2) a cane is straight, and has a foot: of somebody who was built to lift only the forearm
a=t.index('/// A whole arm on end, its hand at the top: so bent at the elbow'); b=t.index('/// A pin through the knuckles')
t=t[:a]+'''/// An arm on end, its hand at the top, straight as a rod between where it ends and the palm, the palm side of it to `palm`: all of it, if it is no longer than `most` metres so; and if it is, from the
/// elbow on. Back come the limb, where it goes, and how long it is.
fn upended(l: &Limb, mut bend: [i16; 4], most: f32, palm: Vec3) -> (Bit, Affine3A, f32) {
    bend[0] = 0;
    let far = |q: &Bit| (palm_of(q) - Vec3::from(q.end.translation)).length();
    let all = bit(l, bend, Share::All);
    let q = if far(&all) > most { bit(l, bend, Share::Lower) } else { all };
    let (a, b) = (Vec3::from(q.end.translation), palm_of(&q));
    let long = (b - a).length();
    // the line from its end to the palm is upright, and the inside of the forearm looks where it is to look
    let u = (b - a) / long;
    let side = { let v = q.at[FARM].transform_vector3(Vec3::X * -q.side); (v - u * v.dot(u)).normalize_or(u.any_orthonormal_vector()) };
    let own = Mat3::from_cols(side, u, side.cross(u));
    let p = { let v = palm - Vec3::Y * palm.y; v.normalize_or(Vec3::NEG_Z) };
    let want = Mat3::from_cols(p, Vec3::Y, p.cross(Vec3::Y));
    let m = want * own.transpose();
    let to = Affine3A::from_mat3_translation(m, -(m * b));
    (q, to, long)
}
'''+t[b:]
rep('let (q, to, long) = upended(l, p, HIGH - 0.09, Vec3::NEG_Z);','let (q, to, long) = upended(l, p, HIGH - 0.15, Vec3::NEG_Z);')
rep('''    let r = girth(&q, 0, -0.05, 0.02);
    if w.at(1) {
        // the ball of the shoulder sits in a cup, and out of that goes as much iron as there is wanting to the ground
        let (x, z) = { let s = (to * q.at[0]).translation; (s.x, s.z) };''','''    let r = q.r;
    if w.at(1) {
        // the end of it sits in a cup, and out of that goes as much iron as there is wanting to the ground
        let (x, z) = { let s = (to * q.end).translation; (s.x, s.z) };''')
rep('b.post(&ring(0.62), foot, top - 1.8, k.metal);','b.post(&ring(0.62 * r.max(0.04) / 0.04), foot, top - 1.8, k.metal);')

# ---- (3) the sidearm: the hand is what one sees first
a=t.index('/// A forearm that houses a barrel; the wrist is bent down'); b=t.index("/// A whole arm: the ball of the shoulder lies against one's own")
t=t[:a]+'''/// A forearm that houses a barrel; the wrist is bent down under a hood of brass, and the hand, shut, is what one holds on to: nothing is in its way. Where others wear a watch sits the eye, and its
/// lid is the hammer (`set` 2: cocked).
fn sidearm(w: &mut Work) {
    let Some(l) = w.arms().first().copied() else { return };
    let q = bit(l, w.bend(l), Share::Lower);
    let k = w.k;
    let d = w.d.clone();
    let big = (q.hand / 0.134).clamp(0.8, 1.6);
    // ---- the elbow in front, and the inside of the forearm down, so that the hand hangs from the back of it
    let x = laid(&q, Vec3::ZERO, Vec3::Z, Vec3::NEG_Y) * q.at[FARM].inverse();
    let to = Affine3A::from_translation(-x.transform_point3(q.at[HAND].transform_point3(Vec3::new(0.0, -q.hand * 0.42, 0.0)))) * x;
    w.limb(&q, to);
    let wrist: Vec3 = (to * q.at[HAND]).translation.into();
    let r = girth(&q, HAND, -0.012, 0.010);
    if w.at(1) {
        // (y goes on out of the elbow: that is where it shoots to. A lid no wider than the arm, and a barrel, thin and dark)
        let c = if l.class == super::Class::Labor { 1.05 } else { 0.60 };
        w.iron(to * q.end, |b| {
            let r = q.r * T;
            b.post(&ring(r - 0.10), -0.5, 0.25, k.trim);
            b.post(&ring(r - 0.60), 0.25, 0.8, k.metal);
            b.post(&ring(c + 0.30), 0.8, 2.6 * big, k.metal);
            b.post(&ring(c), 2.6 * big, 5.6 * big, k.dark);
            b.post(&ring(c + 0.12), 5.0 * big, 5.6 * big, k.metal);
            b.post(&ring(c * 0.60), 5.55 * big, 5.72 * big, look::PITCH.toned(0.3, 0.3));
        });
    }
    let up = wrist + Vec3::Y * (r + 0.002);
    if w.at(2) {
        // ---- a hood over the bent wrist, no wider than that, and on it the eye
        w.b.cube([wrist.x * T, up.y * T + 0.22, wrist.z * T - 0.5 * big], [1.9 * big, 0.55, 3.2 * big], k.trim);
        for s in [-1.0f32, 1.0] { w.b.cube([wrist.x * T + s * 0.98 * big, up.y * T - 0.35 * big, wrist.z * T - 0.6 * big], [0.34, 1.2 * big, 1.5 * big], k.trim); }
        let open = d.set == 2;
        // (it looks where the barrel does, and a little up)
        let e = up + Vec3::new(0.0, 0.017 * big, 0.0);
        w.iron(Affine3A::from_translation(e) * Affine3A::from_rotation_x(0.22), |b| eye(b, &d, 0.0125 * big, if open { 0.2 } else { 0.6 }, 0.35));
        for s in [-1.0f32, 1.0] { w.b.cube([e.x * T + s * 0.74 * big, e.y * T, e.z * T + 0.1], [0.3, 1.1 * big, 1.1 * big], k.metal); }
        w.b.turned([e.x * T, e.y * T, e.z * T + 0.3], [if open { 70.0 } else { 0.0 }, 0.0, 0.0], |b| {
            b.cube([e.x * T, e.y * T + 0.68 * big, e.z * T - 0.05], [1.7 * big, 0.3, 1.5 * big], k.metal);
            b.cube([e.x * T, e.y * T + 0.88 * big, e.z * T + 0.7 * big], [0.7, 0.45, 0.6], k.blade);
        });
        // a blade of steel in front to look along
        let f: Vec3 = (to * q.end).translation.into();
        w.b.cube([wrist.x * T, (f.y + q.r) * T + 0.2, f.z * T + 0.9], [0.4, 1.0, 0.8], k.blade);
    }
    if w.at(3) {
        // ---- the days, round the wrist, before the hood; and cord in the colour of the hair behind them
        let c = girth(&q, HAND, 0.020, 0.045);
        w.iron(to * q.wrist(), |b| wound(b, &k, c, 0.026 * big, 0.048 * big));
        beads(w, 0..11, 0.0066 * big, |i| { let a = 1.05 + i as f32 / 10.0 * (std::f32::consts::TAU - 2.1); wrist + Vec3::new(a.sin() * (r + 0.007), a.cos() * (r + 0.007), -0.016 * big) });
    }
    if w.at(4) {
        let side = girth(&q, HAND, 0.07, 0.12);
        let m = Affine3A::from_translation(Vec3::new(wrist.x + side + 0.003, wrist.y, wrist.z - 0.095 * big)) * Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2);
        number(w, m, 0.042 * big);
        staples(w, to * q.at[FARM], q.r);
    }
    w.grip = Affine3A::IDENTITY;
}

'''+t[b:]
open(p,'w').write(t)
