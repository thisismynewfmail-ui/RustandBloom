#!/bin/bash
# does everything that I have changed read as Rust at all? (nothing is written)
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/copy/pages
for f in $(git diff --name-only | grep '\.rs$') $(git ls-files --others --exclude-standard | grep '\.rs$'); do
  timeout 20 rustfmt --check --edition 2021 --config skip_children=true $f > /dev/null 2> $S/pages_lab/fmt.err
  if grep -q '^error' $S/pages_lab/fmt.err; then echo "== $f"; grep -A6 '^error' $S/pages_lab/fmt.err | head -${1:-20}; fi
done; echo parsed
