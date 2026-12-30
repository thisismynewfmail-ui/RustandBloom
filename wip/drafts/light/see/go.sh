#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/light/see; python3 take.py; export CARGO_TARGET_DIR=$S/copy/light/target/see CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
$S/bin/mem run 900 test nice -n 2 cargo build --message-format short > build.log 2>&1; grep -E "^src|error" build.log | head -${N:-12} | cut -c1-260; tail -1 build.log
