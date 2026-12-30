#!/bin/bash
# newfull.sh: a commit like row/full, but with bloom_mill as it stands in next/ now (without touching the copy), and the last two or three stages made from it.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/table; N=$S/mill/table/next; W=$S/mill/table/row; full=$(cat $W/full)
export GIT_INDEX_FILE=$S/mill/table/full.index; cd $C || exit 1
git read-tree $full
(cd $N && find rust/crates/bloom_mill docs -type f \( -name "*.rs" -o -name "*.toml" -o -name "*.md" \)) | while read f; do h=$(git hash-object -w $N/$f); git update-index --add --cacheinfo 100644,$h,$f; done
t=$(git write-tree); c=$(git commit-tree $t -p $full -m "table: under way"); unset GIT_INDEX_FILE
git diff --stat $full $c | tail -14
echo $c > $W/full_new
names=(clasp usher crossing fitting round)
for k in ${*:-3 4 5}; do x=$(python3 $S/mill/table/stage.py $c ${names[@]:$k}) || exit 1; echo $x > $W/c$k; echo "c$k $x"; done
