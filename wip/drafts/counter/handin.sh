#!/bin/bash
# my files into the tree, and their lines in the tables, if they are not there yet
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/counter
for m in head_till head_terminal head_fortune head_bell; do
  [ -f $P/src/station/$m.rs ] || continue
  cmp -s $P/src/station/$m.rs $R/src/station/$m.rs || { cp $P/src/station/$m.rs $R/src/station/$m.rs; echo "handed in $m"; }
done
python3 - <<'PY'
import re
R='/home/user/RustandBloom/rust/crates/bloom_mill/src/station/'
f=R+'mod.rs'; s=open(f).read(); t=s
for m in ('head_bell','head_fortune','head_terminal','head_till'):
    n=m[5:]
    if f'pub mod {m};' not in s:
        s=s.replace('pub mod headline;\n',f'pub mod {m};\npub mod headline;\n',1)
    a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)
    if f'{m}::MAKE' not in s[a:b]:
        q=s[a:b].rstrip()
        if not q.endswith(','): q+=','
        s=s[:a]+q+f'\n    {m}::MAKE,\n'+s[b:]
    a=s.index('pub const SAID'); a=s.index('= &[',a)+4
    b=s.index('\n];',a)
    if f'{m}::LINES' not in s[a:b]:
        s=s[:a]+f'\n    ("{n}", {m}::LINES),'+s[a:]
if s!=t: open(f,'w').write(s); print('mod.rs')
f=R+'throat.rs'; s=open(f).read()
a='        "lamp" => head_lamp::face(now),\n'
if 'head_bell::face' not in s:
    assert s.count(a)==1
    open(f,'w').write(s.replace(a,a+'        "bell" => head_bell::face(now),\n')); print('throat.rs: the bell has a face')
PY
cd $R && grep -n "head_till\|head_terminal\|head_fortune\|head_bell" src/station/mod.rs src/station/throat.rs
