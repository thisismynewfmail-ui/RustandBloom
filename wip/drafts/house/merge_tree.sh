#!/bin/bash
# merge_tree.sh <commit of the shared tree> <commit in wt that is the last tree merged>: brings the newest tree into my working folder by merging
set -e
S=/tmp/claude-0/s/988394540130/scratchpad; T=$1; B=$2; cd $S/house/wt
rm -rf $S/house/tree_x; mkdir -p $S/house/tree_x; (cd /home/user/RustandBloom && git archive $T rust) | tar xf - -C $S/house/tree_x
export GIT_INDEX_FILE=$S/house/wt/.git/index_tree; git read-tree $B; git --work-tree=$S/house/tree_x add -A .; TREE=$(git write-tree); unset GIT_INDEX_FILE; rm -f .git/index_tree
C=$(echo "the tree at $T" | git -c user.name=house -c user.email=house@localhost commit-tree $TREE -p $B); echo "tree commit $C"; echo $C > $S/house/last_tree
git -c user.name=house -c user.email=house@localhost merge -m "with the tree at $T" $C 2>&1 | grep -v "create mode" | tail -4
rm -rf $S/house/tree_x
