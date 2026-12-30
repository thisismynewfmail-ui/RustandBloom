#!/bin/bash
# My files into my copy.
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/proving
bash $S/proving/laid_over.sh $C/rust/crates/bloom_mill || exit 1
cp $S/proving/new/tried-and-handed-over.md $C/docs/systems/tried-and-handed-over.md
cd $C && git status --short
