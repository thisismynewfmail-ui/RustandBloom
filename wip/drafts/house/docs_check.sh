#!/bin/bash
# docs_check.sh <name>: holds the pages in S/copy/<name> against the code there, as the test 'docs' does, but without building the core: half a minute
S=/tmp/claude-0/s/988394540130/scratchpad; C=$S/copy/${1:?whose copy}; T=$S/house/docs_t
mkdir -p $T && cd $T && CARGO_MANIFEST_DIR=$C/rust/crates/bloom_core rustc --edition 2021 --test -C opt-level=1 -o docs_$1 $C/rust/crates/bloom_core/tests/docs.rs && timeout 100 ./docs_$1 2>&1 | grep -v "^stack\|RUST_BACKTRACE\|^$"; rm -f $T/docs_$1
