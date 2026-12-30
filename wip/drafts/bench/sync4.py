# the second piece: my files as they are in next/, the eight notes in Job, the picture tool, two pages
import shutil,os
B='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/'; C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/'; M=C+'rust/crates/bloom_mill/'
for m in 'husk last rasp harp saddler'.split():
    for x in ('','_score','_lines'): shutil.copy(B+f'next/station/{m}{x}.rs',M+f'src/station/{m}{x}.rs')
s=open(M+'src/station/mod.rs').read()
if 'pub tune' not in s:
    n=open(B+'next/station/mod.rs').read(); i=n.index('    /// the eight notes that belong to whoever is in it'); e=n.index('\n}',i); a='    pub word: [u8; 20],\n}\nimpl Job {'; assert s.count(a)==1
    s=s.replace(a,'    pub word: [u8; 20],\n'+n[i:e]+'\n}\nimpl Job {'); open(M+'src/station/mod.rs','w').write(s)
shutil.copy(B+'examples/mill.rs',M+'examples/mill.rs')
shutil.copy(B+'docs/what-she-was.md',C+'docs/systems/what-she-was.md')
p=C+'docs/systems/table-for-two.md'; s=open(p).read()
if 'what-she-was.md' not in s:
    a="What a machine takes off her is `Deed::Off`, as everywhere."; assert s.count(a)==1
    s=s.replace(a,"Five more stand at the same table and work on what sits there without her: [the five that work on what she was](what-she-was.md).\n\n"+a); open(p,'w').write(s)
print('brought over')
