R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('flow.rs',[
('''    /// for each switch the ring that comes into it, if one does
    pub(crate) ring: Vec<Tr>,
''','''    /// for each switch the ring that comes into it, if one does
    pub(crate) ring: Vec<Tr>,
    /// for each station the ways into it, and those out of it: asked for at every step
    ins: Vec<Vec<Tr>>,
    outs: Vec<Vec<Tr>>,
'''),
('''        Graph { posts, ways, nodes, way, on, ring, gears: None }''','''        let of = |ok: &dyn Fn(&Stretch, St) -> bool| (0..posts.len()).map(|s| ways.iter().enumerate().filter(|t| ok(t.1, s as St)).map(|t| t.0 as Tr).collect()).collect();
        let (ins, outs) = (of(&|t, s| t.to == End::At(s)), of(&|t, s| t.from == End::At(s) || t.mouths.iter().any(|m| m.0 == s)));
        Graph { posts, ways, nodes, way, on, ring, ins, outs, gears: None }'''),
('''        self.ways.iter().enumerate().filter(move |t| t.1.to == End::At(s)).map(|t| t.0 as Tr)''','''        self.ins[s as usize].iter().copied()'''),
('''        self.ways.iter().enumerate().filter(move |t| t.1.from == End::At(s) || t.1.mouths.iter().any(|m| m.0 == s)).map(|t| t.0 as Tr)''','''        self.outs[s as usize].iter().copied()'''),
('''        if let Some(q) = gears { self.hangs_them(g, q); }
    }''','''        if let Some(q) = gears { self.hangs_them(g, q, false); }
    }'''),
('''                if let Some(q) = gears { went |= self.passes(g, q, i); continue; }''','''                if self.lanes[i].q.is_empty() { continue; }
                if let Some(q) = gears { went |= self.passes(g, q, i); continue; }'''),
('''            if self.now + dt > until { let left = until - self.now; self.advance(g, left); return None; }''','''            if self.now + dt > until {
                let left = until - self.now;
                self.advance(g, left);
                if let Some(q) = gears { self.hangs_them(g, q, true); }
                return None;
            }'''),
('''            for i in 0..self.lanes.len() {
                let End::At(s) = g.ways[i].to else { continue };
                let Some((id, um)) = self.lanes[i].q.first().copied() else { continue };''','''            for i in 0..self.lanes.len() {
                let Some((id, um)) = self.lanes[i].q.first().copied() else { continue };
                let End::At(s) = g.ways[i].to else { continue };'''),
])
edit('gears.rs',[
('''        self.hangs_them(g, q);
        true
    }
    /// A row, or a road, on that beat.''','''        self.hangs_them(g, q, true);
        true
    }
    /// A row, or a road, on that beat.'''),
('''    /// Whoever is on a way that goes with a wall, or on a wheel, is where the clock says that they are.
    pub(crate) fn hangs_them(&mut self, g: &Graph, q: &Gears) {''','''    /// Whoever is on a way that goes with a wall, or on a wheel, is where the clock says that they are. (Where they are on a wheel nobody asks between two beats: `all` of them only on the beat, and when somebody looks.)
    pub(crate) fn hangs_them(&mut self, g: &Graph, q: &Gears, all: bool) {'''),
('''        for (k, w) in q.wheels.iter().enumerate() {
            let n = w.hooks as u64;
            let um =''','''        if !all { return; }
        for (k, w) in q.wheels.iter().enumerate() {
            let n = w.hooks as u64;
            let um ='''),
('''        self.wheels[k].hook[h] = id;
        self.hangs_them(g, q);
        true''','''        self.wheels[k].hook[h] = id;
        self.hangs_them(g, q, true);
        true'''),
])
