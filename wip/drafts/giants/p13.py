f='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/rust/crates/bloom_core/src/sound/arms/mill.rs'
t=open(f).read()
x='''        assert!(kb < 80_000, "it takes {kb} KB");'''
if t.count(x)==1:
    t=t.replace(x,'''        // (the works of the towns had 79 megabytes of them; the great houses and their workshops may bring a fifth more)
        assert!(kb < 96_000, "it takes {kb} KB");''')
    open(f,'w').write(t); print("budget")
else: print("somebody has changed it already:",[l for l in t.split("\n") if "kb <" in l])
f='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/rust/crates/bloom_mill/src/station/hat.rs'
t=open(f).read()
x='''        k.socket("air.smoke.1", [x - 0.05, 2.80, z - 0.20], [0.0, 0.5, -0.5]);
'''
assert t.count(x)==1
t=t.replace(x,'').replace('''    // cut off, and has a cowl from another roof
''','''    // cut off, and has a cowl from another roof. (Nothing comes out of it: it would stand between her and whoever looks)
''')
open(f,'w').write(t); print("the cowl is blind")
