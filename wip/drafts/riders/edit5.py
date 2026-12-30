p='/tmp/claude-0/s/988394540130/scratchpad/copy/riders/rust/crates/bloom_core/src/droid/wrought/roadster.rs'
t=open(p).read()
def r(a,b,n=1):
    global t
    c=t.count(a)
    if c!=n: print('!!',c,a[:90])
    t=t.replace(a,b)
r("""    let end = at[0] * Affine3A::from_translation(o1 * off);
    let s = clipped(&q.body, &end, 0.0);
    let r = round(&s, &end, -0.022, 0.004);
""","""    let end = at[0] * Affine3A::from_translation(o1 * off);
    // (nothing is on it any more that was only fastened to it)
    let joint = |i: usize| Vec3::from(at[i].translation);
    let (body, mut holes) = husk::of_a_limb(&q.body, &[(ua.i() as u8, joint(0), joint(FARM)), (fa.i() as u8, joint(FARM), joint(HAND))]);
    let s = clipped(&body, &end, 0.0);
    let there = end.inverse();
    holes.retain(|g| there.transform_point3(g.at).y < -0.012);
    let r = round(&s, &end, -0.022, 0.004);
""")
r("""at, side, hand, thick, end, r, ids: [ua, fa, ha, fi, th].map(|b| b.i() as u8) }, to }""","""at, side, hand, thick, end, r, ids: [ua, fa, ha, fi, th].map(|b| b.i() as u8), holes }, to }""")
r("""    let q = loose_as(&Lump::from(*l), &Bent::default());
    let s = halved(&q.body, Vec3::Y * (q.hi.y - 0.25 * (q.hi.y - q.lo.y)), Vec3::NEG_Y);
    if s.idx.is_empty() { return 0.0 }""","""    let q = bit(l, [0; 4], Share::All);
    let (lo, hi) = boxed(&q.s);
    let low = hi.y - 0.25 * (hi.y - lo.y);
    let s = halved(&q.s, Vec3::Y * low, Vec3::NEG_Y);
    if s.idx.is_empty() { return 0.0 }""")
r("""    let to = at * Affine3A::from_rotation_x(back) * Affine3A::from_translation(Vec3::Y * out / 32.0) * m * Affine3A::from_translation(-inside);
    put_there(&mut s, &to);
    w.bits.push((s, q.atlas));""","""    let to = at * Affine3A::from_rotation_x(back) * Affine3A::from_translation(Vec3::Y * out / 32.0) * m * Affine3A::from_translation(-inside);
    let mid = (lo.x + hi.x) * 0.5;
    for g in q.holes.iter().filter(|g| g.at.y > low + 0.01 && (g.at.x - mid) * o > 0.0) { w.hole(to * husk::at_a_hole(g), g.wide) }
    let (from, up_to) = (Vec3::new(mid, low, inside.z), Vec3::new(mid, hi.y, inside.z));
    let atlas = husk::marked(&mut s, &q.atlas, hash(w.d.no as u64, &[0xCA9, back.to_bits() as i64]), from, up_to, None, &[]);
    put_there(&mut s, &to);
    w.bits.push((s, atlas));""")
open(p,'w').write(t)
