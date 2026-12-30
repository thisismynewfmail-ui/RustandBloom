R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('plan_great.rs',[('w.cap = ((w.um / w.pitch) as u8 + 2).min(hooks as u8);','w.cap = ((w.um / w.pitch) as u8 + 1).min(hooks as u8);')])
edit('works_great.rs',[
('''    pub oil: u32,
    pub coils: u32,
    pub cells: u32,
}''','''    pub oil: u32,
    pub coils: u32,
    pub cells: u32,
    /// so many grams of cloth have come out of the Store to be sewn on to something
    pub cloth: u64,
}'''),
('tapped: 0, oil: 0, coils: 0, cells: 0 }','tapped: 0, oil: 0, coils: 0, cells: 0, cloth: 0 }'),
('if let Some(t) = t { self.flow.tok_mut(t).to = g.find("saddler.b"); } }','if let Some(t) = t { self.flow.tok_mut(t).to = g.find("saddler.b"); self.boards().cloth += 1_200; } }'),
('''    /// So many frames and tables there ought to be.''','''    /// What it has taken in or given out besides all that has a docket, in grams: what has run together in its tanks, less the cloth out of the Store.
    pub fn holds(&self) -> i64 {
        self.board.as_ref().map_or(0, |b| (b.oil + b.coils + b.cells) as i64 - b.cloth as i64)
    }
    /// So many frames and tables there ought to be.'''),
])
edit('toy.rs',[('self.w.flow.toks.iter().map(|t| t.c.0.grams as i64).sum::<i64>() + self.grams[1] as i64 - self.grams[0] as i64','self.w.flow.toks.iter().map(|t| t.c.0.grams as i64).sum::<i64>() + self.w.holds() + self.grams[1] as i64 - self.grams[0] as i64')])
