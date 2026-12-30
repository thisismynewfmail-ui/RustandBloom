R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('ways.rs',[
('            Kind::Rail => y.rail(*t),\n','            Kind::Rail | Kind::Drop => y.rail(*t),\n'),
('            Kind::Line => y.rope(*t),\n','            Kind::Line => y.rope(*t),\n            Kind::Pipe => y.slide(*t),\n'),
])
edit('lay.rs',[
('        Kind::Rail => Girth { side: 0.8, up: 0.3, down: 2.9 },\n','        Kind::Rail | Kind::Drop => Girth { side: 0.8, up: 0.3, down: 2.9 },\n        Kind::Pipe => Girth { side: 0.2, up: 0.2, down: 0.2 },\n'),
])
