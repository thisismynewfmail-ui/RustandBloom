R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
import re
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('flow.rs',[
('    way: Vec<Vec<Tr>>,\n    /// for each switch the way on, for whoever is not called anywhere\n    on: Vec<Tr>,\n    /// for each switch the ring that comes into it, if one does\n    ring: Vec<Tr>,','    way: Vec<Vec<Tr>>,\n    /// for each switch the way on, for whoever is not called anywhere\n    pub(crate) on: Vec<Tr>,\n    /// for each switch the ring that comes into it, if one does\n    pub(crate) ring: Vec<Tr>,'),
])
edit('toy.rs',[
('let long = self.w.flow.pulse.beat() * crate::works_great::BYS;','let long = self.w.flow.pulse.beat() as Ms * crate::works_great::BYS;'),
('    lot: u32,\n    order: u32,\n','    pub(crate) lot: u32,\n    pub(crate) order: u32,\n'),
])
edit('works_great.rs',[
('                let b = g.st("usher.b");\n','                let next = g.st("usher.b");\n'),
('self.flow.runs(g, b as usize) && self.flow.posts[b as usize].run.is_none() && self.flow.kept(b).next().is_none()','self.flow.runs(g, next as usize) && self.flow.posts[next as usize].run.is_none() && self.flow.kept(next).next().is_none()'),
('for (_, c) in run.things.iter().copied().filter(|x| there(self, x.1)) { let c = self.flow.gone(c); out.push(Left::Used(c)); }','for (_, c) in run.things.iter().copied() { if there(self, c) { let c = self.flow.gone(c); out.push(Left::Used(c)); } }'),
('for (_, x) in run.things.iter().copied().filter(|x| there(self, x.1)) { if self.flow.tok(x).c.slip().framed { self.unframes(g, s, x); } let c = self.flow.gone(x); grams += c.slip().grams; }','for (_, x) in run.things.iter().copied() { if !there(self, x) { continue; } if self.flow.tok(x).c.slip().framed { self.unframes(g, s, x); } let c = self.flow.gone(x); grams += c.slip().grams; }'),
])
