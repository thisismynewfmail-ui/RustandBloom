#!/bin/bash
# take everybody else's files from the tree, leave mine alone, and keep only the stations I look at (so that it compiles quickly)
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/counter
OTHERS="$(grep -o 'head_[a-z]*::' $R/src/station/throat.rs | tr -d ':' | sort -u | grep -vE '^head_(till|terminal|fortune|bell)$' | tr '\n' ' ')"
KEEP="${KEEP:-belt cup hanger dock throat idle $OTHERS}"
cd $R && for f in $(find src -maxdepth 1 -type f) examples/mill.rs $(for k in $KEEP; do echo src/station/$k.rs; done); do
  [ -f $R/$f ] || continue
  case " $MINE " in *" $f "*) cmp -s $f $P/$f || echo "mine, not taken: $f"; continue;; esac
  cmp -s $f $P/$f || { cp $f $P/$f; echo "took $f"; }
done
python3 - "$KEEP" <<'PY'
import re,sys
keep=sys.argv[1].split()
s=open('/home/user/RustandBloom/rust/crates/bloom_mill/src/station/mod.rs').read()
mine=['head_till','head_terminal','head_fortune','head_bell']
import os
P='/tmp/claude-0/s/988394540130/scratchpad/mill/counter/src/station/'
mine=[m for m in mine if os.path.exists(P+m+'.rs')]
keep=[k for k in keep if os.path.exists(P+k+'.rs')]
s=re.sub(r'pub mod (\w+);\n','',s)
s=s.replace('use glam::Vec3;\n','use glam::Vec3;\n\npub mod copyist;\n'+''.join(f'pub mod {m};\n' for m in keep+mine),1)
a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)+2
s=s[:a]+'pub const ALL: &[Make] = &['+', '.join(f'{m}::MAKE' for m in keep+mine if m not in ("throat","dock","robin","plain","idle"))+'];'+s[b:]
if 'pub const SAID' in s:
    a=s.index('pub const SAID'); b=s.index('];',a)+2
    s=s[:a]+'pub const SAID: &[(&str, &[Line])] = &[];'+s[b:]
s=re.sub(r'match id \{.*?\n    \}\n\}', 'let _ = (id, s, n); None\n}', s, count=1, flags=re.S)
o=P+'mod.rs'
if open(o).read()!=s: open(o,'w').write(s); print('wrote mod.rs with', keep+mine)
PY
# what I do not look at need not be compiled either
python3 - <<'PY'
import re
P='/tmp/claude-0/s/988394540130/scratchpad/mill/counter/src/'
s=open(P+'lib.rs').read(); t=s
for m in ('works','lay','plan','toy','shown','ride','ways'): t=re.sub(r'pub mod '+m+r';\n','',t)
if t!=s: open(P+'lib.rs','w').write(t)
p=P+'station/throat.rs'; s=open(p).read()
a='        "lamp" => head_lamp::face(now),\n'
if a in s and 'head_bell::face' not in s: open(p,'w').write(s.replace(a,a+'        "bell" => head_bell::face(now),\n'))
PY
