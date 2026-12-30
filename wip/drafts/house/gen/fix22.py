R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''        if self.flow.kept(s).next().is_some() || self.on(g, "tongue.on") > 0 ||''','''        if self.flow.kept(s).next().is_some() || self.flow.posts[s as usize].run.is_some() || self.on(g, "tongue.on") > 0 ||'''),
])
