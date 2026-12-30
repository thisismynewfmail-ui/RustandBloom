#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/light/see; export CARGO_TARGET_DIR=$S/copy/light/target/see CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
$S/bin/mem run 900 test nice -n 4 cargo build --message-format short --bin forms > build.log 2>&1; grep -E "^src|error" build.log | head -12 | cut -c1-260; tail -1 build.log
$S/bin/mem run 300 test nice -n 4 $CARGO_TARGET_DIR/debug/forms "$@"
