# the same without the eight notes: a new field in Job wants a word in examples/mill.rs too; both come once my own build has seen them
C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/'; M=C+'rust/crates/bloom_mill/src/station/'
s=open(M+'mod.rs').read()
if 'pub tune:' in s: i=s.index('    /// the eight notes that belong to whoever is in it'); e=s.index('\n}',i); s=s[:i].rstrip('\n')+s[e:]; open(M+'mod.rs','w').write(s)
s=open(M+'harp_score.rs').read()
if 'const OVER' in s:
    a=s.index("    const OVER: f32 = 4.35;\n"); e=s.index("    std::array::from_fn(|n| ([0.0, 0.5, 1.0",a); s=s[:a]+s[e:]
    i=s.index("/// Her eight notes: when, in beats"); e=s.index("\n",i); s=s[:i]+"/// Her eight notes: when, in beats, and how much faster a spoke is to be played for it."+s[e:]
    open(M+'harp_score.rs','w').write(s)
s=open(M+'rasp_score.rs').read()
if 'j.tune' in s:
    i=s.index("    /// Which of her eight notes it climbs to"); e=s.index("        const SCALE",i)
    s=s[:i]+"    /// Which note it climbs to: one of the scale that all the tunes of the house are made of.\n    fn note(&self, n: usize) -> f32 {\n"+s[e:]; open(M+'rasp_score.rs','w').write(s)
d=open(C+'docs/systems/what-she-was.md').read()
if 'Eight notes that are hers' in d: i=d.index('### Eight notes that are hers'); e=d.index('### In step',i); open(C+'docs/systems/what-she-was.md','w').write(d[:i]+d[e:])
