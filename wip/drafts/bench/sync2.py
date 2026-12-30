# my machines into my copy: sync2.py last rasp ..   (as long as the table's goes_wrong is not in the tree, she only bides her time)
import re,sys,os
B='/tmp/claude-0/s/988394540130/scratchpad/mill/bench/next/station/'; C='/tmp/claude-0/s/988394540130/scratchpad/copy/bench/rust/crates/bloom_mill/src/'
there='pub fn goes_wrong' in open(C+'station/cradle_asks.rs').read()
for m in sys.argv[1:]:
    for x in (m,m+'_lines',m+'_score'):
        s=open(B+x+'.rs').read()
        if x.endswith('_score') and not there and 'goes_wrong' in s:
            s=s.replace("use super::cradle_asks::{bides_between, goes_wrong, Gap};","use super::cradle_asks::bides;")
            q=re.search(r"        let wrong = if s\.dice\.chance\(0\.5\).*?\n        bides_between\(s, &c\.q, c\.j, c\.temper, from, to, (.*), &wrong\);\n",s); assert q,m
            s=s[:q.start()]+"        bides(s, &c.q, c.j, c.temper, from, to, "+q[1]+");\n"+s[q.end():]
            s=s.replace("    /// She bides her time from beat to beat; and now and then something goes wrong meanwhile, as it does wherever anything is done by hand.\n","    /// She bides her time from beat to beat.\n")
            s,k=re.subn(r"    /// The lamp it works by\.\n    fn light\(&self\).*\n","",s); assert k==1,m
        open(C+'station/'+x+'.rs','w').write(s)
    t=open(C+'station/mod.rs').read()
    if f'pub mod {m}_score;' not in t: t=t.replace(f'pub mod {m};\n',f'pub mod {m};\npub mod {m}_score;\npub mod {m}_lines;\n'); open(C+'station/mod.rs','w').write(t)
if 'last' in sys.argv:
    h=open(C+'heard.rs').read(); r=re.search(r'        "last" => .*\n',h); print(r[0][:200])
    n=r[0].replace('arm.on.mill.gasring','arm.on.mill.coals'); h=h.replace(r[0],n); open(C+'heard.rs','w').write(h)
print('synced',sys.argv[1:],'with' if there else 'without','what goes wrong')
