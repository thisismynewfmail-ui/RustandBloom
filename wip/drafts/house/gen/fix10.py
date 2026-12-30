R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''                What::Work => d.at == 0,
''','''                What::Work => self.is_before_its_road(g, t),
'''),
('''    /// Does the place before the first box of that road belong to somebody?
    fn has_a_seat(&self, r: u8) -> bool {
        self.flow.toks.iter().any(|t| { let d = t.c.slip(); d.what == What::Work && d.at == 0 && d.begun && Made::by_id(&d.how).is_some_and(|m| m.road == r) })
    }''','''    /// Has that table not gone in at the first box of its road yet?
    fn is_before_its_road(&self, g: &Graph, t: &Token<C>) -> bool {
        let walls = |w: Tr| g.gears.as_deref().is_some_and(|q| q.goes_with(w).is_some());
        t.c.slip().at == 0 && !matches!(t.at, Where::On(w) if walls(w)) && !matches!(t.at, Where::In(s) if roads::stop_of(g.posts[s as usize].id).is_some())
    }
    /// Does the place before the first box of that road belong to somebody?
    fn has_a_seat(&self, g: &Graph, r: u8) -> bool {
        self.flow.toks.iter().any(|t| { let d = t.c.slip(); d.what == What::Work && d.begun && self.is_before_its_road(g, t) && Made::by_id(&d.how).is_some_and(|m| m.road == r) })
    }'''),
])
t=open(R+'works_great.rs').read()
import re
n=len(re.findall(r'self\.has_a_seat\((?!g)',t)); t=re.sub(r'self\.has_a_seat\((?!g)','self.has_a_seat(g, ',t); print('seats',n)
open(R+'works_great.rs','w').write(t)
edit('works_great.rs',[
('''/// So many trunks that are nobody's''','''/// One job in so many sticks: in the walls hardly ever, for there everybody would have to wait for it.
pub const STICKS: [f32; 2] = [1.0 / 1500.0, 1.0 / 300.0];
/// So many trunks that are nobody's'''),
('''    /// So many times longer a job takes there than it was written''','''    /// How likely it is that a job there sticks, and somebody has to come with an iron bar.
    pub fn sticks(&self, g: &Graph, s: St) -> f32 {
        STICKS[g.gears.as_deref().is_none_or(|q| q.stands_in(s).is_none()) as usize]
    }
    /// So many times longer a job takes there than it was written'''),
])
edit('toy.rs',[('        let jam = (r.f() < 0.005).then_some(long / 2);','        let jam = (r.f() < if self.g.gears.is_some() { self.w.sticks(&self.g, s) } else { 0.005 }).then_some(long / 2);')])
P='/tmp/claude-0/s/988394540130/scratchpad/house/lab2/src/bin/hour.rs'
t=open(P).read()
t=t.replace("let _ = e; } } } }","let _ = e; } } } }\n            if word(\"rings\") && m % 20 == 0 { let mut v: BTreeMap<String, u32> = BTreeMap::new(); for k in &t.w.flow.toks { if let Where::On(w) = k.at { let id = &t.g.ways[w as usize].id; if id.starts_with(\"ring7\") || id.ends_with(\"strip.a\") || id.contains(\"hang.c\") || id.contains(\"sorter\") || id.contains(\"interview\") || id.contains(\"strip\") { *v.entry(format!(\"{:?}:{}{}{}\", k.c.0.what, k.c.0.letter.letter(), if k.c.0.how.is_empty() { String::new() } else { format!(\"/{}\", k.c.0.how) }, if k.c.0.order > 0 { \"!\" } else { \"\" })).or_default() += 1; } } } println!(\"  minute {m} ring7: {v:?}\"); }")
open(P,'w').write(t)
