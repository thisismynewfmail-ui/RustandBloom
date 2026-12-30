R='/tmp/claude-0/s/988394540130/scratchpad/copy/house/rust/crates/'
def edit(f,subs):
    t=open(R+f).read()
    for a,b,*n in subs:
        n=n[0] if n else 1
        assert t.count(a)==n,(f,t.count(a),a[:110])
        t=t.replace(a,b)
    open(R+f,'w').write(t)
M='bloom_mill/src/'
edit(M+'gears.rs',[
('''pub const AGAIN: u64 = 32;
''','''pub const AGAIN: u64 = 32;
/// And between two strokes of the same wall there are always so many at least, or nobody could get done what they have begun: whoever has fallen out of step with the others comes back into it with the stroke after the next.
pub const QUICK: u64 = 96;
'''),
('''    /// With which beat it is due next, if so many have gone by.
''','''    /// With which beat, after so many, it is due with all the others.
'''),
('''            let next = q.gangs[a].next(k);
''','''            let next = q.gangs[a].next(k + QUICK - 1);
'''),
])
