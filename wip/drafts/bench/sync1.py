# the heron into my copy, as long as `check::everybody` is not in the tree
B='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/'; C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/rust/crates/bloom_mill/src/'
s=open(B+'next/station/husk_score.rs').read()
a=s.index("    /// With everybody there might be, in both houses, at every moment: some minutes."); e="        assert!(bad.is_empty(), \"{}\", bad.join(\"\\n\"));\n    }\n"; b=s.index(e,a)+len(e)
open(C+'station/husk_score.rs','w').write(s[:a]+s[b:])
for f in ('husk.rs','husk_lines.rs'): open(C+'station/'+f,'w').write(open(B+'next/station/'+f).read())
c=open(C+'station/cradle.rs').read()
if 'TRUNK_ON' not in c:
    q="    /// the left one is meant, though there is a right one\n    pub const LEFT: u32 = 32;\n"
    assert c.count(q)==1
    c=c.replace(q,q+"    /// nobody sits on the chair yet: a trunk that is nobody's comes in by the flap (`in.2`) before anything else, sitting, and is set down there. (`Job::has` says what there is then)\n    pub const TRUNK_ON: u32 = 64;\n")
    open(C+'station/cradle.rs','w').write(c)
print('synced')
