#!/bin/bash
# try.sh: the tests of the pages, out of my copy, without the core (they use nothing of it).
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/docs
export CARGO_MANIFEST_DIR=$C/rust/crates/bloom_core
[ $S/mill/docs/t -nt $C/rust/crates/bloom_core/tests/docs.rs ] || rustc --edition 2021 --test -O -o $S/mill/docs/t $C/rust/crates/bloom_core/tests/docs.rs || exit 1
$S/mill/docs/t 2>&1
