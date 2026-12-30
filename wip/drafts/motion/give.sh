#!/bin/bash
# give.sh "what it is, in a sentence" : what stands in motion/work goes into motion's copy, and from there through the gate into the shared tree; and afterwards work has what everybody has
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/motion/work; C=$S/copy/motion; what=${1:?a sentence}
cd $W || exit 1
[ -n "$(git status --porcelain | head -1)" ] && git add -A . && git -c commit.gpgsign=false commit -q -m "motion: $what"
mine=$(git rev-parse HEAD)
cd $C || exit 1
[ -n "$(git status --porcelain | head -1)" ] && { echo "the copy has something of its own"; git status --porcelain | head; exit 1; }
git merge -q --no-edit $mine || { echo "in dispute in the copy"; git status --porcelain | grep '^[UA][UA]'; exit 1; }
$S/bin/takein motion | tail -5
git status --porcelain | grep -E '^(UU|AA|DU|UD)' && { echo "in dispute with the shared tree: settle it in $C"; exit 1; }
$S/bin/handin motion "$what"; e=$?
cd $W && git merge -q --no-edit $(git -C $C rev-parse HEAD) 2>&1 | tail -3
exit $e
