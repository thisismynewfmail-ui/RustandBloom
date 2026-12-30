R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
edit('works_great.rs',[
('''            let c = self.flow.gone(x);
            // (a head off the river sits down there, and is the one from now on; and everything else belongs to the table)
            if c.slip().what == What::Head { self.flow.tok_mut(t).c.sits_down(c); } else { let k = self.flow.tok_mut(t).c.slip_mut(); k.grams += c.slip().grams; k.has |= c.slip().has; out.push(Left::Used(c)); }''','''            let mut c = self.flow.gone(x);
            // (a head off the river sits down there, and is the one from now on; and everything else belongs to the table, with all that it weighs)
            if c.slip().what == What::Head { self.flow.tok_mut(t).c.sits_down(c); continue; }
            let (grams, has) = (std::mem::take(&mut c.slip_mut().grams), c.slip().has);
            let k = self.flow.tok_mut(t).c.slip_mut();
            (k.grams, k.has) = (k.grams + grams, k.has | has);
            out.push(Left::Used(c));'''),
])
