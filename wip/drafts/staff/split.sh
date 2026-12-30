#!/bin/bash
# split.sh: out of all that stands in my copy two pieces, one on top of the other: the bodies (rigs, the four who walk, how they sound and speak), and after that the core and the picture. Prints both.
S=/tmp/claude-0/s/988394540130/scratchpad; R=/home/user/RustandBloom; C=$S/copy/staff; cd $C || exit 1
[ -n "$(git status --porcelain | head -1)" ] && git add -A && git -c commit.gpgsign=false commit -q -m "staff: under way"
FULL=$(git rev-parse HEAD); BASE=$(git -C $R rev-parse HEAD)
git merge-base --is-ancestor $BASE $FULL || { echo "takein first"; exit 1; }
git checkout -q --detach $BASE || exit 1
c=rust/crates; m=$c/bloom_mill/src; b=$c/bloom_core
git checkout $FULL -- $m/station/{tapper,underfoot,matron_kit,matron,tailor,tailor_sheet,tuner,foreman,mod}.rs $m/heard.rs \
  $b/src/droid/{staff,staff_habits,mod,form,labor,misc,basic,basic_face,book}.rs $b/src/anim/habit/{labour,basic,service}.rs $b/ledger/droid_{basic,labor,misc}.txt \
  $b/src/life/makes.rs $b/src/life/plenty.rs $b/src/sound/great/place.rs $b/src/life/mill/own_hands.rs $c/bloom_godot/src/heads.rs docs/README.md docs/systems/who-works-there.md || exit 1
python3 - $FULL <<'P' || exit 1
import subprocess,sys,re
full=sys.argv[1]
def at(p): return subprocess.run(['git','show',f'{full}:{p}'],capture_output=True,text=True).stdout
# the taste of the three who ride, without what they live on
p='rust/crates/bloom_core/src/life/mill/taste.rs'; f=at(p); s=open(p).read()
rows=''.join(l+'\n' for l in f.split('\n') if re.match(r'    "(matron|tailor|tuner)" \{',l)); a='    "points" { "call"'; assert s.count(a)==1 and rows.count('\n')==3,rows
i=s.index('\n',s.index(a))+1; s=s[:i]+rows+s[i:]; open(p,'w').write(s)
p='rust/crates/bloom_godot/src/works_trial.rs'; s=open(p).read(); a='let n = book::models(c).len().max(1);'; assert s.count(a)==1; open(p,'w').write(s.replace(a,'let n = book::anywhere(c).max(1);'))
# the page: only what there is by now
p='docs/systems/who-works-there.md'; s=open(p).read(); i=s.index('\n## Where they are'); j=s.index('\n## How it is seen'); open(p,'w').write(s[:i].rstrip('\n')+'\n')
P
git add -A; git -c commit.gpgsign=false commit -q -m "staff: the bodies"; P1=$(git rev-parse HEAD)
git checkout $FULL -- . && git add -A && git -c commit.gpgsign=false commit -q -m "staff: core and picture"; P2=$(git rev-parse HEAD)
[ -z "$(git diff $FULL $P2 --stat | head -1)" ] || echo "NOT THE SAME AS BEFORE"
git checkout -q --detach $P1; echo "$P1 $P2 $FULL" | tee $S/mill/staff/pieces
