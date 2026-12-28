#!/usr/bin/env python3
"""my own blocks in other people's files, brought up to date: rewire.py <root of the project>"""
import sys, os, re
R = sys.argv[1]; P = os.path.dirname(os.path.abspath(__file__))
def put(p, s, was):
    if s != was: open(p, 'w').write(s); print('again', p)
C = R + '/rust/crates/bloom_core/src/'; G = R + '/rust/crates/bloom_godot/src/'
# ---- the rig's tail
p = G + 'rig.rs'; s = was = open(p).read()
mark = '// ------------------------------------------------------------------ in a press (`pressed.rs`, `droid::pressed`)'
tail = open(P + '/bridge/rig_tail.rs').read().strip() + '\n'
i = s.index(mark)
rest = s[i:]
# (whatever somebody else has put after it stays)
end = rest.index('"nip" => c.nip.map_or(-9.0, |n| n.0) }\n    }\n}\n') + len('"nip" => c.nip.map_or(-9.0, |n| n.0) }\n    }\n}\n')
s = s[:i] + tail + rest[end:]
s = s.replace('d.press(how, x("side", 0.0), x("much", 0.5)', 'd.press(how, glam::Vec3::splat(x("side", 0.0)), x("much", 0.5)')
put(p, s, was)
p = C + 'anim/laid.rs'; s = was = open(p).read()
s = s.replace('d.press(how, 0.0, 0.4, 9, 1.0, 0) && !d.press(how, 0.0, 0.4, 9, 1.0, 0)', 'd.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0) && !d.press(how, Vec3::ZERO, 0.4, 9, 1.0, 0)')
put(p, s, was)
p = C + 'life/berth.rs'; s = was = open(p).read()
if 'let flat = |size: Vec3' in s:
    i = s.index('        let flat = |size: Vec3, q: Quat, mid: Vec3| {'); j = s.index('        let mut v: Vec<[f32; 6]> = self.near(c, far + 1.2)')
    s = s[:i] + '        use crate::droid::pressed::box_of;\n' + s[j:]
    s = s.replace('Some(flat(size, l.fall.turn,', 'Some(box_of(size, l.fall.turn,').replace('t.turn.map(|(q, up)| flat(l.bulk()', 't.turn.map(|(q, up)| box_of(l.bulk()').replace('    fn blocks(&self, c: Vec3', '    pub(super) fn blocks(&self, c: Vec3')
put(p, s, was)
