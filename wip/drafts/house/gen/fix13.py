R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''        // (they hang on the great wheel now, where he wanted them)
''','''        // (they have come past the station they were bound for, and there was no room before it: they are bound for it no longer, or it would keep a place for somebody who is on the other side of the house)
        if let Some(s) = at.strip_prefix('@').and_then(|s| g.find(s)).filter(|s| t.to == Some(*s)) { if g.ways[w as usize].to != End::At(s) { self.flow.tok_mut(id).to = None; return; } }
        // (they hang on the great wheel now, where he wanted them)
'''),
])
edit('toy.rs',[
('                (_, Deed::Quiet) => if let Some(t) = first','                ("copyist", Deed::Copy | Deed::Begin) if option == "moved" && self.g.gears.is_some() => if let Some(t) = first { self.moves_over(s, t); },\n                (_, Deed::Quiet) => if let Some(t) = first'),
])
edit('toy_great.rs',[
('''    /// Something is finished in that moment''','''    /// Somebody goes over into a new head, and the old one is empty from then on. (In a town works there is only one docket for both.)
    pub(crate) fn moves_over(&mut self, s: St, t: Tok) {
        if self.w.flow.posts[s as usize].run.as_ref().is_none_or(|r| r.toks.len() > 1) { return; }
        let old = &mut self.w.flow.tok_mut(t).c.0;
        let d = Docket { grams: 0, ..old.clone() };
        (old.some, old.on, old.errand) = (false, false, Errand::None);
        self.w.flow.born(s, None, Bare(d));
    }
    /// Something is finished in that moment'''),
])
