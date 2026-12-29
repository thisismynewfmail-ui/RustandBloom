import re
p='/tmp/claude-0/s/988394540130/scratchpad/copy/entry/rust/crates/bloom_mill/src/station/interview.rs'; t=open(p).read()
i=t.index("impl Interview<'_> {")
head,body=t[:i],t[i:]
for w in ('lid','lips','fist'): body,n=re.subn(r"\bs\.%s\(0, "%w,"self.%s(s, "%w,body); print(w,n)
body=body.replace("    /// Something that is not an answer.\n",'''    // (whoever is not at home does nothing with their face, or their hands)
    fn lid(&self, s: &mut Score, eye: usize, t: f32, long: f32, to: Option<f32>) {
        if self.wakes { s.lid(0, eye, t, long, to); }
    }
    fn lips(&self, s: &mut Score, t: f32, long: f32, to: Option<f32>) {
        if self.wakes { s.lips(0, t, long, to); }
    }
    fn fist(&self, s: &mut Score, side: usize, t: f32, long: f32, to: Option<f32>) {
        if self.wakes { s.fist(0, side, t, long, to); }
    }
    /// Something that is not an answer.
''',1)
body=body.replace('''        s.hum_to(from + 0.2, long - 0.2, "arm.on.mill.song"''','''        if self.wakes { s.hum_to(from + 0.2, long - 0.2, "arm.on.mill.song"''').replace('''Spot::Limb(J::Neck, Vec3::new(0.0, 0.2, -0.2)), [0.35, 0.6], [1.02, 1.0]);''','''Spot::Limb(J::Neck, Vec3::new(0.0, 0.2, -0.2)), [0.35, 0.6], [1.02, 1.0]); }''')
a="            let gets = if last { if c < 0.4 { s.dice.int(4, 7) } else { 7 } } else { s.dice.int(2, 4) };"
assert body.count(a)==1
body=body.replace(a,"            let gets = if !self.wakes { 0 } else if last { if c < 0.4 { s.dice.int(4, 7) } else { 7 } } else { s.dice.int(2, 4) };")
t=head+body
open(p,'w').write(t)
