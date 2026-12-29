import re
p='src/station/tally.rs'
s=open(p).read()
def sub(a,b,n=1):
    global s
    assert s.count(a)>=1, a[:160]
    s=s.replace(a,b,n)
def args(txt,i):
    d=0; out=[]; b=i+1
    for q in range(i,len(txt)):
        ch=txt[q]
        if ch in '([{': d+=1
        elif ch in ')]}':
            d-=1
            if d==0: out.append(txt[b:q].strip()); return out,q
        elif ch==',' and d==1: out.append(txt[b:q].strip()); b=q+1
i=0
while True:
    i=s.find('c.looks(',i)
    if i<0: break
    a,e=args(s,i+7)
    assert len(a)==8,a
    tip=a[3]
    if tip.startswith('c.by('): tip='c.near('+tip[5:]
    elif tip.startswith('Spot::At('): tip='('+tip[9:-1]+').into()'
    elif tip=='mid': tip='[0.0, 2.30, 1.20]'
    call=lambda x:'c.looks('+', '.join([a[0],a[1],a[2],x,a[5],a[6],a[7]])+')'
    if tip.startswith('c.near('):
        # the cart's place is asked for beforehand
        j=s.rfind('\n',0,i)+1
        ind=re.match(r' *',s[j:]).group(0)
        s=s[:j]+ind+'let tip = '+tip+';\n'+s[j:i]+call('tip')+s[e+1:]
        i=j+len(ind)+len(tip)+12+(i-j)+8
    else:
        s=s[:i]+call(tip)+s[e+1:]; i+=8
sub("    let mid = Spot::at([0.0, 2.30, 1.18]);\n","")
a=s.index("    fn heeds(&self, s: &mut Score"); b=s.index("    /// All the wheels of these rows run from")
s=s[:a]+'''    fn heeds(&self, s: &mut Score, t: f32, at: Option<Spot>) { s.heeds(self.seat, t, 0.35, at, 82.0, 4.0); }
    /// A place beside the cart, wherever that is going to stand.
    fn near(&self, p: P3) -> P3 { [p[0] + self.x, p[1], p[2]] }
    /// The end of the neck goes there, and the face looks at that, up or down as well. The way from the desk to the wall leads round by the side.
    #[allow(clippy::too_many_arguments)]
    fn looks(&mut self, s: &mut Score, t: f32, secs: f32, tip: P3, at: Spot, back: bool, e: Ease) -> f32 {
        self.neck.t = t.max(self.neck.t);
        let t = self.neck.t;
        let side = if s.dice.chance(0.5) { 1.0 } else { -1.0 };
        let arc = if back != self.back { [side * 0.72, 0.16, 0.0] } else { [0.0, 0.06, 0.0] };
        self.back = back;
        let eye = match at { Spot::At(p) => p, Spot::On(b, p) if b == self.cart => p + Vec3::new(self.x, 0.0, RAIL), _ => Vec3::new(self.x * 0.5, 1.62, -3.0) };
        let d = eye - (Vec3::from(tip) + Vec3::Y * 0.24);
        let far = Vec3::new(d.x, 0.0, d.z);
        let nod = far.normalize_or(Vec3::NEG_Z) * (-d.y / far.length().max(0.15)).clamp(-0.42, 0.70);
        s.point(&self.neck, Way::dir([nod.x, 1.0, nod.z]), secs * 0.9);
        let tip = self.by([tip[0] - self.x, tip[1], tip[2]]);
        s.over(&mut self.neck, tip, secs, e, arc);
        self.heeds(s, t + secs * 0.35, Some(at));
        self.neck.t
    }
    /// The nose at a wheel of the wall, so far off.
    #[allow(clippy::too_many_arguments)]
    fn reads(&mut self, s: &mut Score, t: f32, secs: f32, r: usize, c: usize, off: f32, e: Ease) -> f32 {
        let (p, way) = wheel_at(r, c);
        let at = p + way * BIG;
        let mut tip = at + way * (off + 0.22) - Vec3::Y * 0.24;
        // (as high as the neck goes, and never over its own foot)
        tip.y = tip.y.min(3.05);
        tip.z = tip.z.max(RAIL + 0.32);
        self.looks(s, t, secs, tip.into(), Spot::At(at), true, e)
    }
    /// Along a whole row, from the side on which the cart stands: whoever stands before the desk sees it do so.
    fn glances(&mut self, s: &mut Score, t: f32, secs: f32, r: usize, e: Ease) -> f32 {
        let left = self.x > 0.0;
        let (p, way) = wheel_at(r, if left { 10 } else { 1 });
        let tip = [self.x - if left { 0.95 } else { -0.95 }, (row(r) - 0.20).min(3.0), RAIL + 0.34];
        self.looks(s, t, secs, tip, Spot::At(p + way * BIG), true, e)
    }
    /// An ear at a pipe, and the eyes on whoever stands there.
    fn hears(&mut self, s: &mut Score, t: f32, secs: f32, pipe: usize, e: Ease) -> f32 {
        let m = pipe_at(pipe).1;
        self.looks(s, t, secs, [m.x - 0.40, m.y - 0.22, m.z - 0.10], self.you(), false, e)
    }
    /// The mouth at it.
    fn tells(&mut self, s: &mut Score, t: f32, secs: f32, pipe: usize, e: Ease) -> f32 {
        let m = pipe_at(pipe).1;
        self.looks(s, t, secs, [m.x - 0.44, m.y - 0.22, m.z - 0.16], Spot::At(m), false, e)
    }
    /// Bowed over the desk.
    fn bows(&mut self, s: &mut Score, t: f32, secs: f32, over: P3, high: f32) -> f32 {
        let tip = self.near([(over[0] - self.x).clamp(-0.5, 0.5) * 0.6, 1.58 + high, 0.42]);
        self.looks(s, t, secs, tip, Spot::at(over), false, Ease::Soft)
    }
    /// Up, and out over the desk, to whoever stands before it.
    fn faces(&mut self, s: &mut Score, t: f32, secs: f32, out: f32, e: Ease) -> f32 {
        let tip = self.near([0.0, 1.98 - 0.42 * out, 0.02 - 0.85 * out]);
        self.looks(s, t, secs, tip, self.you(), false, e)
    }
'''+s[b:]
sub('const GLOW: [&str; ROWS] = ["glow0", "glow1", "glow2", "glow3", "glow4", "glow5", "glow6"];','/// A blind for each row: it falls over it when there is nothing more to be said about that floor.\nconst BLIND: [&str; ROWS] = ["blind0", "blind1", "blind2", "blind3", "blind4", "blind5", "blind6"];')
sub("""    for (r, name) in GLOW.iter().enumerate() {
        k.part(name, [0.0, row(r), 0.0], |k| for l in 0..3 { k.within(leaf(l), |k| { k.cube([0.0, 0.0, 0.225], [1.77, 0.384, 0.02], lamp); }); });
    }
""","""    for (r, name) in BLIND.iter().enumerate() {
        for l in 0..3 { k.within(leaf(l), |k| { k.cube([0.0, row(r), 0.225], [1.77, 0.384, 0.02], lamp); }); }
        k.part(name, [0.0, row(r) + STEP[1] * 0.5 - 0.012, 0.0], |k| for l in 0..3 { k.within(leaf(l), |k| { k.cube([0.0, -0.190, -0.186], [1.775, 0.380, 0.012], S::SOOTED); k.cube([0.0, -0.372, -0.196], [1.775, 0.022, 0.018], brass); k.cube([0.0, -0.366, -0.212], [0.16, 0.012, 0.020], brass); }); });
    }
""")
a=s.index("    fn dark(&self, s: &mut Score, r: usize, t: f32) {"); b=s.index("    /// A pipe: its flap is lifted;")
s=s[:a]+'''    /// The blind comes down over a row; goes up again.
    fn dark(&self, s: &mut Score, r: usize, t: f32) {
        s.go(self.b(BLIND[r]), Dof::Long, t, 0.20, 0.0, Ease::Hit);
        s.sound(t + 0.16, "arm.mill.flapdown", Spot::At(wheel_at(r, 5).0), 0.6, 1.1 - 0.04 * r as f32);
    }
    fn lit(&self, s: &mut Score, r: usize, t: f32) {
        s.go(self.b(BLIND[r]), Dof::Long, t, 0.26, -1.0, Ease::Soft);
        s.sound(t, "arm.mill.wind", Spot::At(wheel_at(r, 5).0), 0.4, 1.1 + 0.04 * r as f32);
    }
    /// It comes loose, and is caught again.
    fn blinks(&self, s: &mut Score, r: usize, t: f32, deep: f32) -> f32 {
        let b = self.b(BLIND[r]);
        s.go(b, Dof::Long, t, 0.07, -1.0 + deep, Ease::In);
        s.sound(t + 0.05, "arm.mill.snick", Spot::At(wheel_at(r, 5).0), 0.5, 1.0);
        s.go(b, Dof::Long, t + 0.10, 0.10, -1.0, Ease::Snap)
    }
'''+s[b:]
sub("""        if stands >> r & 1 == 1 { p.grow[rig.bone(GLOW[r]) as usize] = Vec3::splat(GONE); }
""","""        p.grow[rig.bone(BLIND[r]) as usize].y = if stands >> r & 1 == 1 { 1.0 } else { GONE };
""")
sub("""    for l in LIDS { s.mine(rig.bone(l)); }
""","""    for l in LIDS { s.mine(rig.bone(l)); }
    for r in 0..ROWS { let b = rig.bone(BLIND[r]); s.mine(b); s.set(b, Dof::Long, if j.many >> r & 1 == 1 { 0.0 } else { -1.0 }); }
""")
sub("//! `Now::state`: which floors stand still, a bit each, the street first: they are dark on the wall, and their levers are down.","//! `Now::state`, and `Job::many`: which floors stand still, a bit each, the street first: on the wall their blinds are down, and so are their levers.")
s=re.sub(r"            c\.looks\(s, q - 0\.45, 0\.85, [^\n]*\n","            c.tells(s, q - 0.45, 0.85, pipe, Ease::Soft);\n",s,count=1)
sub("            c.heeds(s, up, Some(Spot::At(m + Vec3::new(0.6, 0.2, -1.6))));\n","            c.hears(s, up - 0.3, 0.45, pipe, Ease::Soft);\n")
sub("            let x = [-0.6, 0.0, 0.6][s.dice.below(3)];\n            c.goes(s, q, 0.8, x, Ease::Soft);","            c.goes(s, q, 0.6, 0.62, Ease::Soft);")
sub("            let m = pipe_at(pipe).1;\n            c.goes(s, q - 0.5","            c.goes(s, q - 0.5")
sub("""        c.dark(s, *r, q + 0.55);
        let col = s.dice.int(4, 7) as usize;
        c.reads(s, q - 0.35, 0.42, *r, col, 0.52, Ease::Snap);""","""        c.dark(s, *r, q + 0.50);
        c.glances(s, q - 0.35, 0.42, *r, Ease::Snap);""")
sub("""    // in what order they give up:""","""    let from = if s.dice.chance(0.5) { 0.66 } else { -0.66 };
    c.goes(s, t0 + 0.2, 0.8, from, Ease::Soft);
    // in what order they give up:""")
sub("""    c.goes(s, last - 0.5, 0.6, 0.3, Ease::Soft);
    c.reads(s, last - 0.3, 0.6, floor, 1, 0.36, Ease::Stalk);
    c.goes(s, last + 0.2, gap * 11.0, -0.75, Ease::Oil);
    c.reads(s, last + 0.35, gap * 10.0, floor, 10, 0.30, Ease::Oil);""","""    // (from the left to the right, as one reads: it goes along with them, wheel by wheel)
    c.goes(s, last - 0.6, 0.65, 1.55, Ease::Soft);
    c.glances(s, last - 0.5, 0.6, floor, Ease::Stalk);
    c.goes(s, last + 0.15, gap * 11.0, 0.10, Ease::Oil);
    s.wait(&mut c.neck, gap * 10.0);""")
sub("""        s.shown(c.b(GLOW[floor]), t + 0.9, 1.1, false);
        s.sound(t + 1.9, "arm.mill.breaker_off", Spot::At(wheel_at(floor, 6).0), 0.7, 0.8);""","""        s.go(c.b(BLIND[floor]), Dof::Long, t + 0.9, 1.1, 0.0, Ease::Notch(4));
        for i in 0..4 { s.sound(t + 1.02 + 0.275 * i as f32, "arm.mill.ratchet", Spot::At(wheel_at(floor, 6).0), 0.4, 0.9 - 0.05 * i as f32); }
        s.sound(t + 1.98, "arm.mill.flapdown", Spot::At(wheel_at(floor, 6).0), 0.8, 0.8);""")
sub("// ---- too late, or nobody: the last row goes back to noughts, and then its light goes, from the outside to the middle, as eyes close","// ---- too late, or nobody: the last row goes back to noughts, and then the blind comes down over it as well, tooth by tooth")
sub("    for (i, r) in rows.iter().enumerate() { if j.kind >= 2 || *r != floor && !order[order.len() - keep..].contains(r) { c.lit(s, *r, on + 0.13 * i as f32); } }","    for (i, r) in rows.iter().enumerate() { if j.many >> *r & 1 == 0 && (j.kind >= 2 || *r != floor && !order[order.len() - keep..].contains(r)) { c.lit(s, *r, on + 0.13 * i as f32); } }")
sub("""    let glow = c.b(GLOW[faulty]);
    let mut f = found + 0.1;
    for _ in 0..s.dice.int(3, 5) { s.shown(glow, f, 0.03, false); let w = s.dice.range(0.05, 0.16); s.shown(glow, f + w, 0.03, true); s.sound(f, "arm.mill.crackle", Spot::At(wheel_at(faulty, 5).0), 0.4, 1.3); f += w + s.dice.range(0.1, 0.4); }""","""    let mut f = found + 0.1;
    for _ in 0..s.dice.int(3, 5) { let deep = s.dice.range(0.25, 0.75); f = c.blinks(s, faulty, f, deep) + s.dice.range(0.05, 0.35); }""")
sub("the light of that row will not hold still","the blind of that row will not stay up")
sub("""        s.shown(c.b(GLOW[*r]), t + 0.05, 0.04, false);
        s.shown(c.b(GLOW[*r]), t + 0.20, 0.06, true);
""","""        c.blinks(s, *r, t + 0.22, 0.45);
""")
sub("    let col = 7 - (j.much > 0.55) as usize;","    let col = 7 - (j.much > 0.55) as usize;\n    c.goes(s, 0.0, 0.5, -0.55, Ease::Soft);")
sub("let high = on.y.min(2.95);","let high = on.y.min(2.56);")
sub("    let mut rows: Vec<usize> = (1..ROWS).collect();\n    s.dice.shuffle(&mut rows);\n    rows.truncate","    let mut rows: Vec<usize> = (3..ROWS).collect();\n    s.dice.shuffle(&mut rows);\n    rows.truncate")
# quota: and they are told
a=s.index("    let t = c.right.t;\n    c.goes(s, t - 0.1, 0.7, 1.25, Ease::Soft);"); b=s.index("    let mut order: Vec<usize> = (0..5).collect();")
s=s[:a]+'''    s.home(&mut c.right, 0.6);
    let t = c.right.t - 0.35;
    c.goes(s, t - 0.1, 0.7, 1.42, Ease::Soft);
    let m = pipe_at(2).1;
    c.tells(s, t, 0.7, 2, Ease::Snap);
    s.to(&mut c.left, Spot::on(c.cart, [-0.35, DESK + 0.03, -0.55]), 0.6, Ease::Soft);
'''+s[b:]
sub("else { s.shown(c.b(GLOW[r]), q, 0.05, false); s.shown(c.b(GLOW[r]), q + 0.14, 0.08, true); } }","else { c.blinks(s, r, q, 0.8); } }")
sub("    let (lever, glow) = (c.b(LEVER[r]), c.b(GLOW[r]));\n    for b in [lever, glow] { s.mine(b); }","    let (lever, blind) = (c.b(LEVER[r]), c.b(BLIND[r]));\n    s.mine(lever);")
sub("    s.shown(glow, 0.0, 0.0, !on);","    s.set(blind, Dof::Long, if on { 0.0 } else { -1.0 });")
sub("        for (q, yes) in [(0.10, true), (0.16, false), (0.30, true)] { s.shown(glow, e + q, 0.03, yes); }","        for (q, long, v) in [(0.10, 0.12, -0.55), (0.24, 0.08, -0.35), (0.36, 0.20, -1.0)] { s.go(blind, Dof::Long, e + q, long, v, Ease::Soft); }\n        s.sound(e + 0.1, \"arm.mill.wind\", Spot::At(wheel_at(r, 5).0), 0.6, 1.0);")
sub("        s.shown(glow, e + 0.03, 0.10, false);","        c.dark(s, r, e + 0.03);")
# ---- form 9: the ear at the pipe
s,n=re.subn(r"        let tip = c\.near\(\[0\.16, 1\.90, 0\.40\]\);\n        c\.looks\([^\n]*\n","        c.heeds(s, t - 0.2, Some(mouth));\n",s); assert n==1
s,n=re.subn(r"            c\.looks\(s, t - 0\.1, 0\.45, [^\n]*\n","            let tip = c.near([0.42, 1.80, 0.10]);\n            c.looks(s, t - 0.1, 0.45, tip, mouth, false, Ease::Snap);\n",s); assert n==1
sub("""    s.open(&c.right, 0.9, 0.2, Ease::Out);
    // ---- it is said into the pipe; what comes back is short
    c.goes(s, t + 0.1, 0.9, 1.25, Ease::Soft);""","""    s.open(&c.right, 0.9, 0.2, Ease::Out);
    s.home(&mut c.right, 0.8);
    let t = t + 0.65;
    // ---- it is said into the pipe; what comes back is short
    c.goes(s, t + 0.1, 0.9, 1.42, Ease::Soft);""")
s,n=re.subn(r"    c\.looks\(s, t \+ 0\.1, 0\.9, [^\n]*\n","    c.tells(s, t + 0.1, 0.9, pipe, Ease::Soft);\n    c.hears(s, t + 2.2, 0.5, pipe, Ease::Soft);\n",s); assert n==1
# ---- listening, idle
s,n=re.subn(r"            let m = pipe_at\(i\)\.1;\n            c\.looks\(s, 0\.9, 1\.3, [^\n]*\n","            c.hears(s, 0.9, 1.3, i, Ease::Stalk);\n",s); assert n==1
sub("            c.heeds(s, g + 3.4, Some(Spot::at([0.0, 1.6, -4.0])));\n","            c.heeds(s, g + 3.4, Some(Spot::at([-2.0, 1.2, -4.0])));\n")
# ---- slips come up out of the desk through a neck of brass
sub("const POST: P3 = [-1.35, 1.90, 0.22];","const POST: P3 = [-1.36, 1.66, 0.20];")
a=s.index("    k.tube([POST[0], 1.66, POST[2]], [POST[0], 5.40, POST[2]], 0.100, 9, brass);"); b=s.index("    k.vessel([POST[0], DESK, POST[2]], &[[0.060, 0.0]")
s=s[:a]+'''    k.gut(&[(Vec3::new(-1.50, 0.05, 0.58), 0.10), (Vec3::new(-1.50, 0.90, 0.58), 0.085), (Vec3::new(-1.50, 0.97, 0.58), 0.115), (Vec3::new(-1.50, 1.04, 0.58), 0.085), (Vec3::new(-1.50, 1.60, 0.57), 0.085), (Vec3::new(-1.48, 1.84, 0.51), 0.092), (Vec3::new(-1.44, 1.96, 0.40), 0.092), (Vec3::new(-1.39, 1.94, 0.27), 0.094), (Vec3::new(POST[0], 1.82, POST[2]), 0.096), (Vec3::new(POST[0], 1.56, POST[2]), 0.096), (Vec3::new(POST[0], 1.53, POST[2]), 0.118), (Vec3::new(POST[0], 1.49, POST[2]), 0.118)], 9, brass);
    for (y, z, d) in [(1.30f32, 0.58f32, 0.0f32), (1.62, 0.57, 0.0)] { k.tube([-1.50, y, z + d], [-1.50, y + 0.05, z + d], 0.105, 9, bone); }
'''+s[b:]
sub("let e = s.go(capsule, Dof::Y, 0.55, 0.30, -0.80, Ease::In);","let e = s.go(capsule, Dof::Y, 0.60, 0.25, -0.56, Ease::In);")
sub("s.go(capsule, Dof::Y, e, 0.09, -0.75, Ease::Out);","s.go(capsule, Dof::Y, e, 0.09, -0.51, Ease::Out);")
sub("s.go(capsule, Dof::Y, e + 0.09, 0.08, -0.80, Ease::In);","s.go(capsule, Dof::Y, e + 0.09, 0.08, -0.56, Ease::In);")
sub('s.sound(0.15, "arm.mill.tube", Spot::at([POST[0], 3.6, POST[2]]), 0.8, 1.0);','s.sound(0.15, "arm.mill.tube", Spot::at([-1.5, 0.6, 0.58]), 0.8, 1.0);')
sub('s.sound(t + 0.5, "arm.mill.tube", Spot::at([POST[0], 3.0, POST[2]]), 0.5, 1.2);','s.sound(t + 0.5, "arm.mill.tube", Spot::at([-1.5, 0.9, 0.58]), 0.5, 1.2);')
# ---- the middle leaf stands on something
sub("            if l != 1 { k.cube([0.0, 1.13, 0.24], [1.78, 0.34, 0.12], S::BLACK_IRON); }","            k.cube([0.0, 1.20, 0.27], [1.80, 0.40, 0.07], S::BLACK_IRON);")
# ---- fewer rings
sub("0.072, 0.105, gullet);","0.072, 0.155, gullet);")
sub("    k.gut(&line, 7, m);\n}\n/// Paper","    k.gut(&line, 6, m);\n}\n/// Paper")
sub("[0.0, 0.0, 1.0], 0.34, 0.20, bone);\n        for (i, (x, y, z))","[0.0, 0.0, 1.0], 0.40, 0.26, bone);\n        for (i, (x, y, z))")
sub("    k.hose_still(&[[-2.13, 4.27, 0.74], [-2.20, 4.10, 1.05], [-2.90, 3.90, 1.12], [-3.06, 3.0, 1.06], [-3.06, 0.05, 1.02]], 0.050, gullet);","    windpipe(k, &[Vec3::new(-2.13, 4.27, 0.74), Vec3::new(-2.20, 4.10, 1.05), Vec3::new(-2.90, 3.90, 1.12), Vec3::new(-3.06, 3.0, 1.06), Vec3::new(-3.06, 0.05, 1.02)], 0.055, 0.17, gullet);")
sub("&FIGS[i % 4], 1, card","&FIGS[i % 4], 1, card") 
sub("            k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.018, -0.052], [0.044, -0.034], [0.056, 0.0], [0.044, 0.034], [0.026, 0.048]], 8,","            k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[0.018, -0.052], [0.046, -0.030], [0.056, 0.004], [0.026, 0.048]], 7,")
open(p,'w').write(s)

p='src/station/hang.rs'
s=open(p).read()
sub("""/// What the hand does while nobody is there.""","""/// Where the empty frame behind the plate hangs while nobody is there. (In a job the wheel takes it along, and the hand is not to go after it.)
fn waits(p: P3) -> Spot {
    let [x, y] = pin(LOW + REST);
    Spot::At(Vec3::from(AXLE) + Vec3::new(x + p[0], y + p[1], p[2]))
}
/// What the hand does while nobody is there.""")
sub("let on = |x: f32, y: f32| Spot::on(rig.bone(PINS[0]), [x, y, -0.36]);","let on = |x: f32, y: f32| waits([x, y, -0.36]);")
sub("let on = Spot::on(rig.bone(PINS[0]), [0.30, -1.28, -0.30]);","let on = waits([0.30, -1.28, -0.30]);")
open(p,'w').write(s)
