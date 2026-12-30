R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''            if toks.iter().any(|t| c.takes & self.d(*t).what.takes() == 0 && self.d(*t).what.takes() != 0) { return None; }''','''            // (whatever stands on a road takes what stands on the table; and only what is asked of nobody else is asked of it there)
            if toks.iter().map(|t| self.d(*t).what).any(|w| w != What::Work && w.takes() != 0 && c.takes & w.takes() == 0) { return None; }'''),
('''        if let Some(x) = slot { x.things = things.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect(); x.kind = stop + 1; }
''','''        if let Some(x) = slot { x.things = things.iter().enumerate().map(|(i, t)| (ASIDE + i as u8, *t)).collect(); x.kind = stop + 1; }
        // (nothing can be done there just now, because something behind it is full: the others on the road do not wait for that)
        if k.v.is_empty() { k.lets_by(t, t0); }
'''),
('''            "WA" => if self.is_worth_washing(d) { "wash.a" } else { "wash.b" },''','''            "WA" => {
                let v = if self.is_worth_washing(d) { [("wash.a", "scullery.a"), ("wash.b", "scullery.b")] } else { [("wash.b", "scullery.b"), ("wash.a", "scullery.a")] };
                v.into_iter().find(|(w, s)| self.room(g, w) && self.runs(g, s)).unwrap_or(v[0]).0
            }'''),
])
edit('toy.rs',[
('What::Work => who.has, What::Frame | What::Table => 0 };','What::Work => if post.make == "graft" { 1 } else { who.has }, What::Frame | What::Table => 0 };'),
])
