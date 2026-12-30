#!/bin/bash
# up.sh: what stands in next/ into my copy, the newest of the shared tree into that; and, if nothing is in dispute, all of it back into next/. Run it again after settling a dispute in the copy.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/table; N=$S/mill/table/next; cd $C || exit 1
if [ -z "$(git diff --name-only --diff-filter=U)" ] && [ "$1" != back ]; then
  (cd $N && find rust/crates/bloom_mill docs -type f \( -name "*.rs" -o -name "*.toml" -o -name "*.md" \)) | while read f; do cmp -s $N/$f $f || { cp $N/$f $f; echo "copied $f"; }; done
fi
$S/bin/takein table 2>&1 | tail -12
[ -n "$(git diff --name-only --diff-filter=U)" ] && { echo "settle them, then: up.sh back"; exit 1; }
(cd $C && { find rust/crates/bloom_mill -type f \( -name '*.rs' -o -name '*.toml' \); echo docs/systems/table-for-two.md; }) | while read f; do mkdir -p $N/$(dirname $f); cmp -s $C/$f $N/$f || { cp $C/$f $N/$f; echo "back $f"; }; done
cd $S/mill/table/lite && python3 gen.py $(cat $S/mill/table/src_of) && echo "the small crate is told"
