# my few lines in files that are not mine, laid over whatever stands there just now: the picture tool shows where eyes look and what a mouth does, and several people at once
import sys
base=sys.argv[1] if len(sys.argv)>1 else '.'
def edit(p,subs):
    s=open(f'{base}/{p}').read(); was=s
    for a,b in subs:
        if b in s: continue
        if a not in s: print('NOT FOUND in',p,':',a[:90]); sys.exit(1)
        s=s.replace(a,b,1)
    if s!=was: open(f'{base}/{p}','w').write(s); print('patched',p)
faced=open('/tmp/claude-0/s/988394540130/scratchpad/mill/skull/faced.rs.txt').read()
mark="    /// Where all their corners are.\n    pub fn corners("
edit('src/doll.rs',[(mark,faced+mark)])
edit('examples/mill.rs',[
 ("    fine: Option<Doll>,\n    far:","    fine: Option<Doll>,\n    /// whoever is in it besides, if several are at once: the second, the third, and round again\n    crew: Vec<Doll>,\n    far:"),
 ("    fn fine(&self) -> Option<&Doll> {","    /// Whoever is the n-th in it.\n    fn nth<'b>(&'b self, first: &'b Option<Doll>, n: usize) -> Option<&'b Doll> {\n        if n == 0 || self.crew.is_empty() { first.as_ref() } else { self.crew.get((n - 1) % self.crew.len()) }\n    }\n    fn fine(&self) -> Option<&Doll> {"),
 ("held.iter().map(|h| Figure { has, ..self.figure.clone() }.pose(h, t)).collect() };","held.iter().enumerate().map(|(i, h)| Figure { has, ..self.nth(&None, i).map_or(self.figure.clone(), |d| d.figure.clone()) }.pose(h, t)).collect() };"),
 ("        for (b, h) in who.iter().zip(&held) {\n            let b = if","        for (i, (b, h)) in who.iter().zip(&held).enumerate() {\n            let b = if"),
 ("(Some(d), None) => { let mut r = d.rig_with(&b, fist, None); d.masked(&mut r, &h.mask);","(Some(_), None) => { let d = st.nth(doll, i).expect(\"there is one\"); let mut r = d.rig_with(&b, fist, None); d.faced(&mut r, &b, h);"),
 ("            let st = Stage { rig, spec, heads, now, job, by, shows_user,","            let crew: Vec<Doll> = o.get(\"crew\").map(|v| v.split(',').filter_map(|d| Doll::load(&format!(\"{dir}/{d}.doll\"))).collect()).unwrap_or_default();\n            let st = Stage { crew, rig, spec, heads, now, job, by, shows_user,"),
 ("let st = Stage { rig, spec, heads: vec![],","let st = Stage { crew: vec![], rig, spec, heads: vec![],"),
 ("[heads=nan,basic,..|none]","[heads=nan,basic,..|none] [crew=fem,basic,..: whoever is in it besides] [many=255]"),
])
