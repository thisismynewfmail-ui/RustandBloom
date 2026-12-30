p='src/squash.rs'
s=open(p).read()
if 'nobody has been folded up)' not in s:
    i=s.index('let from = far.map_or(c.from')
    ind='        '
    s=s[:i]+'// (whoever goes between jaws or rolls was measured by the machine: nobody has been folded up)\n'+ind+'let far = far.filter(|_| c.nip.is_none());\n'+ind+s[i:]
a=s[s.index('    fn gives(&self, from: Vec3) -> Vec3 {'):]
a=a[:a.index('    }\n')+6]
b='''    fn gives(&self, from: Vec3, h: Vec3) -> Vec3 {
        // (in a nip only where it is, and nobody gets longer by it)
        let nip = self.nip.is_some();
        let t = (Vec3::ONE - if nip { h } else { self.now } / from).max(Vec3::ZERO);
        Vec3::ONE + Vec3::new(t.y.max(t.z), if nip { 0.0 } else { t.x.max(t.z) }, t.x.max(t.y)) * BULGE
    }
'''
s=s.replace(a,b)
assert 'let k = self.gives(from);' in s
s=s.replace("let k = self.gives(from);","let k = self.gives(from, h);")
open(p,'w').write(s)
