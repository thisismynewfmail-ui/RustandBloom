#!/bin/bash
# take everybody else's files from the tree, leave mine alone, and keep only the stations I look at (so that it compiles quickly)
R=/home/user/RustandBloom/rust/crates/bloom_mill; P=/tmp/claude-0/s/988394540130/scratchpad/mill/hearth
MINE="foundry furnace ladle magnet forge ${MORE}"
KEEP="${KEEP:-dock hanger cup robin plain throat idle head_lamp head_bell head_till}"
cd $R && for f in $(find src examples -maxdepth 1 -type f) $(for k in $KEEP; do echo src/station/$k.rs; done); do
  [ -f $R/$f ] || continue
  case " $LOCAL " in *" $f "*) cmp -s $f $P/$f || echo "changed by me, not taken: $f"; continue;; esac
  cmp -s $f $P/$f || { mkdir -p $(dirname $P/$f); cp $f $P/$f; echo "took $f"; }
done
python3 - "$KEEP" "$MINE" <<'PY'
import re,sys,os
P='/tmp/claude-0/s/988394540130/scratchpad/mill/hearth/src/station/'
keep=[k for k in sys.argv[1].split()+['copyist','vault'] if os.path.exists(P+k+'.rs')]
mine=[k for k in sys.argv[2].split() if os.path.exists(P+k+'.rs')]
s=open('/home/user/RustandBloom/rust/crates/bloom_mill/src/station/mod.rs').read()
s=re.sub(r'pub mod (\w+);\n','',s)
s=s.replace('use glam::Vec3;\n','use glam::Vec3;\n\n'+''.join(f'pub mod {m};\n' for m in keep+mine),1)
a=s.index('pub const ALL: &[Make]'); b=s.index('];',a)+2
no=("foundry",'throat','dock','robin','plain','hearth','idle','copyist','vault')
s=s[:a]+'pub const ALL: &[Make] = &['+', '.join(f'{m}::MAKE' for m in keep+mine if m not in no)+'];'+s[b:]
if 'pub const SAID' in s:
    a=s.index('pub const SAID'); b=s.index('];',a)+2
    s=s[:a]+'pub const SAID: &[(&str, &[Line])] = &['+', '.join(f'("{m}", {m}::LINES)' for m in mine if m not in no)+'];'+s[b:]
s=re.sub(r'match id \{.*?\n    \}\n\}', 'let _ = (id, s, n); None\n}', s, count=1, flags=re.S)
o=P+'mod.rs'
if not os.path.exists(o) or open(o).read()!=s: open(o,'w').write(s); print('wrote mod.rs')
PY
