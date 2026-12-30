R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('gears.rs',[
('''    /// Will everybody be done in all its boxes by then, does everybody hang where they wait, and does its end give?
    pub fn is_ready(&self, g: &Graph, q: &Gears, a: usize, by: Ms) -> bool {
        let r = &q.gangs[a];
        !self.brake && !self.gangs[a].halt
            && r.posts.iter().all(|s| self.runs(g, *s as usize) && self.posts[*s as usize].run.as_ref().is_none_or(|r| by > self.now && r.long.saturating_sub(r.t) < by - self.now))
            && r.ways.iter().all(|t| {
                let (l, w) = (&self.lanes[*t as usize], &g.ways[*t as usize]);
                let Some(x) = l.q.first() else { return self.moves(g, *t as usize) };
                self.moves(g, *t as usize) && x.1 == 0 && match w.to { End::At(_) => true, End::Node(n) => { let on = q.out[n as usize][0]; q.gang_of[on as usize] == a as u8 || self.room(g, on) } }
            })
    }
''','''    /// Will everybody be done in all its boxes by then, does everybody hang where they wait, and does its end give?
    pub fn is_ready(&self, g: &Graph, q: &Gears, a: usize, by: Ms) -> bool {
        self.waits_for(g, q, a, by).next().is_none()
    }
    /// What a row, or a road, would have to wait for if it were to move at that moment; the lamps in the control room say the same.
    pub fn waits_for<'a>(&'a self, g: &'a Graph, q: &'a Gears, a: usize, by: Ms) -> impl Iterator<Item = Waits> + 'a {
        let r = &q.gangs[a];
        let done = move |s: usize| self.posts[s].run.as_ref().is_none_or(|r| by > self.now && r.long.saturating_sub(r.t) < by - self.now);
        (self.brake || self.gangs[a].halt).then_some(Waits::Hand).into_iter()
            .chain(r.posts.iter().copied().filter(move |s| !self.runs(g, *s as usize) || !done(*s as usize)).map(Waits::Box))
            .chain(r.ways.iter().copied().filter(move |t| !self.moves(g, *t as usize) || self.lanes[*t as usize].q.first().is_some_and(|x| x.1 != 0)).map(Waits::Way))
            .chain(r.ways.iter().copied().filter_map(move |t| {
                let End::Node(n) = g.ways[t as usize].to else { return None };
                let on = q.out[n as usize][0];
                (!self.lanes[t as usize].q.is_empty() && q.gang_of[on as usize] != a as u8 && !self.room(g, on)).then_some(Waits::Room(on))
            }))
    }
'''),
('''/// How a wheel stands.
#[derive''','''/// What a row or a road waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// somebody has stopped it, or all of them
    Hand,
    /// that box: something is still being done in it, or it has been stopped itself
    Box(St),
    /// somebody is not where they should be on that way, or it does not move
    Way(Tr),
    /// there is no room for whoever comes out at its end: that way is full
    Room(Tr),
}

/// How a wheel stands.
#[derive'''),
])
P='/tmp/claude-0/s/988394540130/scratchpad/house/lab2/src/bin/hour.rs'
t=open(P).read()
t=t.replace('''            for (_, w, secs) in t.stands(''','''            if let Some(q) = t.g.gears.as_deref() { let f = &t.w.flow; for a in 0..q.gangs.len() { if f.gangs[a].late > was[a] { was[a] = f.gangs[a].late; for w in f.waits_for(&t.g, q, a, f.now) { *why.entry(format!("{}: {}", q.gangs[a].id, match w { bloom_mill::gears::Waits::Hand => "a hand".into(), bloom_mill::gears::Waits::Box(s) => { let p = &f.posts[s as usize]; format!("[{}]{} {}", t.g.posts[s as usize].id, if p.stuck { " stuck" } else { "" }, t.w.did_last(s)) } bloom_mill::gears::Waits::Way(w) => format!("way {} {:?} moves {}", t.g.ways[w as usize].id, f.lanes[w as usize].q, f.moves(&t.g, w as usize)), bloom_mill::gears::Waits::Room(w) => format!("room on {}", t.g.ways[w as usize].id) })).or_insert((0u32, m)); let e = why.get_mut(&format!("{}: {}", q.gangs[a].id, "")).map(|_| ()); let _ = e; } } } }
            for (_, w, secs) in t.stands(''')
t=t.replace("        let mut seen = HashMap::new();\n","        let mut seen = HashMap::new();\n        let mut was = [0u32; 16];\n        let mut why: BTreeMap<String, (u32, u64)> = BTreeMap::new();\n")
t=t.replace("        let ran = (t.w.flow.now","        if word(\"why\") { let mut v: Vec<_> = why.iter().map(|(k, x)| (x.1, k.clone())).collect(); v.sort(); println!(\"seed {seed}: first late because of (minute): {:?}\", &v[..v.len().min(24)]); }\n        let ran = (t.w.flow.now")
open(P,'w').write(t)
