R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/bloom_core/src/'
p=R+'droid/lining.rs'; s=open(p).read()
s=s.replace('''/// Something that was cast round somebody's hips, all the way round: how high it begins to stand off them and how high its hem is, and how far out it is there (to the sides, in front, behind).
#[derive(Clone, Copy, Debug)]
pub struct Hung {
    pub y: [f32; 2],
    pub out: [[f32; 3]; 2],
}
''','''/// Something that was cast round somebody's hips, all the way round: how high it begins to stand off them and how high its hem is, how far out it is there (to the sides, in front, behind), and which corners are
/// its own.
#[derive(Clone, Copy, Debug)]
pub struct Hung {
    pub y: [f32; 2],
    pub out: [[f32; 3]; 2],
    pub own: [usize; 2],
}
''',1)
a=s.index("pub(super) fn darkens("); b=s.index("#[cfg(test)]")
s=s[:a]+'''pub(super) fn darkens(b: &mut Builder, s: &Shape, inside: Range<usize>) {
    let row = drape::row(s);
    let all = b.hung.clone();
    for q in &all {
        for i in inside.clone().filter(|i| all.iter().all(|o| *i < o.own[0] || *i >= o.own[1])) {
            let v = &mut b.v[i];
            let t = (q.y[0] - v.p.y) / (q.y[0] - q.y[1]).max(0.01);
            if t < 0.0 || v.p.y < q.y[1] + HEM * row { continue; }
            let [w, f, h] = std::array::from_fn(|i| q.out[0][i] + (q.out[1][i] - q.out[0][i]) * t);
            if within(&Ring { y: v.p.y, wide: w, fore: f, back: h, round: 0.7 }, v.p) { v.c = BLACK; }
        }
    }
}

'''+s[b:]
open(p,'w').write(s)
p=R+'droid/fem_brush.rs'; s=open(p).read()
a=s.index("    // (half of one, and there is another half:"); b=s.index("    let (uf, ul) = (k.dab(face), k.dab(lining));")
s=s[:a]+s[b:]
a='''    for (f, o) in v {
        if (f[2].p - f[0].p).cross(f[3].p - f[1].p).dot(o) >= 0.0 { k.b.quad(f[0], f[1], f[2], f[3]) } else { k.b.quad(f[3], f[2], f[1], f[0]) }
    }
}
'''
i=s.index("pub fn skirt("); j=s.index(a,i)
s=s[:j]+'''    let first = k.b.v.len();
'''+a[:-2]+'''    // (it may be only half of one, with the other half lying over it: whoever looks up sees what is under neither of them)
    if c1 - c0 > 5.0 {
        let q = k.s.torso(HIP);
        let side = |g: f32| [q.hw, q.hf, q.hb].map(|a| a + (out + flare * drop * g) * u);
        k.b.hung.push(super::lining::Hung { y: [q.y, q.y - drop * u], out: [side(0.0), side(1.0)], own: [first, k.b.v.len()] });
    }
}
'''+s[j+len(a):]
open(p,'w').write(s)
