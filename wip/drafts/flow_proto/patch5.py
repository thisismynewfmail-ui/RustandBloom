p='src/main.rs'
s=open(p).read()
def rep(a,b,n=1):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b) if n==0 else s.replace(a,b,n)
rep("""if self.free("h-up", 1) { self.begin(s, vec![a], 16.0, 22.0, 0, &[("h-up", 1)]); return; }""","""if self.free("h-up", 1) && self.free("6-h", 1) { self.begin(s, vec![a], 16.0, 22.0, 0, &[("h-up", 1), ("6-h", 1)]); return; }""")
rep("self.f.tok_mut(fr).by = up; self.f.put(fr, up); }","self.f.tok_mut(fr).by = up; self.f.emit(fr, up); }")
open(p,'w').write(s)
