import re
B='/tmp/claude-0/s/988394540130/scratchpad/copy/riders/rust/crates/bloom_core/src/life/wrought/'
p=B+'acts.rs'; t=open(p).read()
t=re.sub(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [0-9a-f]+\n', lambda m: m.group(1)+m.group(2), t, flags=re.S)
open(p,'w').write(t)
p=B+'mod.rs'; t=open(p).read()
t=re.sub(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [0-9a-f]+\n', lambda m: m.group(2).replace('missed: 0, tells','fond: 0.0, missed: 0, tells'), t, flags=re.S)
open(p,'w').write(t)
