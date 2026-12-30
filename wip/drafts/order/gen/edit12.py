import sys,re
R='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
def edit(name, pairs):
    p=R+name; s=open(p).read()
    for a,b in pairs:
        if s.count(a)==0:
            if b in s: continue
            sys.exit(f'{name}: not there: {a[:110]!r}')
        if s.count(a)>1: sys.exit(f'{name}: {s.count(a)} times: {a[:110]!r}')
        s=s.replace(a,b)
    open(p,'w').write(s)
W='bloom_core/src/life/mill/'
edit(W+'pickup.rs',[
 ("""            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.it = It::Work(Box::new(Table { who, step: 8, times: self.times_made(who), ..Table::default() })); }""",
  """            let table = Table { who, step: 8, times: self.times_made(who), ..Table::default() };
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.it = It::Work(Box::new(table)); }"""),
])
edit(W+'run.rs',[
 ("""        if g.gears.is_some() && self.waits_for_whoever_asks(l, g, s, &v) { return; }
""","""        if g.gears.is_some() && self.waits_for_whoever_asks(l, g, s, &v) { return; }
        let Some(m) = self.works.mills.at(l) else { return };
"""),
])
p=R+W+'wishes.rs'; s=open(p).read()
n=s.count('comes_to(')
s=s.replace('soc.comes_to(','soc.is_to_cost(').replace('fn comes_to(&self, l: Place, s: &Stuff','fn is_to_cost(&self, l: Place, s: &Stuff').replace('self.comes_to(l','self.is_to_cost(l')
print(n, [m.group(0) for m in re.finditer(r'.{30}comes_to\w*\(.{10}',s)])
i=s.index('pub struct Row'); j=s.rfind('#[derive',0,i); print(s[j:i+20])
s=s[:j]+s[j:i].replace('#[derive(Clone, Debug, PartialEq)]','#[derive(Clone)]')+s[i:]
i=s.index('pub struct Sheet'); j=s.rfind('#[derive',0,i); print(s[j:i+20])
s=s[:j]+s[j:i].replace('#[derive(Clone, Debug, PartialEq)]','#[derive(Clone)]')+s[i:]
open(p,'w').write(s)
