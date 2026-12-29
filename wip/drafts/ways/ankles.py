R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
p=R+'bloom_mill/src/station/hanger.rs'; s=open(p).read()
a='''    for (n, x) in [("loop.l", -0.16f32), ("loop.r", 0.16)] {
        let n = &format!("{pre}{n}");
        let c = k.on(swing, |k| k.part(n, [x, -2.12, 0.10], |k| { k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.070, 0.0], [0.080, 0.02], [0.080, 0.06], [0.070, 0.08]], 8, S::HIDE); }));
        k.chain(&format!("{n}.chain"), (swing, [x * 0.6, -1.52, 0.16]), (c, [0.0, 0.02, 0.0]), 0.62, 0.016, S::IRON);
    }
'''
assert a in s
s=s.replace(a,'''    // (ankles together, as one ties up whatever is to be carried)
    for (n, x) in [("loop.l", -ANKLE), ("loop.r", ANKLE)] {
        let n = &format!("{pre}{n}");
        let c = k.on(swing, |k| k.part(n, [x, -2.12, 0.10], |k| { k.lathe([0.0, 0.03, 0.0], [0.0, -1.0, 0.0], &[[0.054, 0.0], [0.063, 0.02], [0.063, 0.06], [0.054, 0.08]], 8, S::HIDE); }));
        k.chain(&format!("{n}.chain"), (swing, [x * 1.5, -1.52, 0.16]), (c, [0.0, 0.02, 0.0]), 0.62, 0.016, S::IRON);
    }
''',1)
s=s.replace('''pub const SEAT: f32 = 1.86;
''','''pub const SEAT: f32 = 1.86;
/// So far to either side of the middle their ankles are held.
pub const ANKLE: f32 = 0.064;
''',1)
open(p,'w').write(s)
p=R+'bloom_godot/src/works_ways.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a
    s=s.replace(a,b,1)
sub("(J::AnkleL, v(-0.16, -2.12, 0.10), 0.7), (J::AnkleR, v(0.16, -2.12, 0.10), 0.7)","(J::AnkleL, v(-hanger::ANKLE, -2.12, 0.10), 0.7), (J::AnkleR, v(hanger::ANKLE, -2.12, 0.10), 0.7)")
sub("(J::AnkleL, Vec3::new(-0.115, 0.081, 0.0) * t, 1.0), (J::AnkleR, Vec3::new(0.115, 0.081, 0.0) * t, 1.0)","(J::AnkleL, Vec3::new(-0.070, 0.081, -0.02) * t, 1.0), (J::AnkleR, Vec3::new(0.070, 0.081, 0.03) * t, 1.0)")
sub("(J::AnkleL, Vec3::new(-0.13, 0.08, -0.24), 0.8), (J::AnkleR, Vec3::new(0.13, 0.08, -0.24), 0.8)","(J::AnkleL, Vec3::new(-0.055, 0.08, -0.24), 0.8), (J::AnkleR, Vec3::new(0.055, 0.08, -0.24), 0.8)")
open(p,'w').write(s)
