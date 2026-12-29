#!/bin/bash
# draw.sh <name> args..: builds the little workshop on my own copy of the drawings and draws
S=/tmp/claude-0/s/988394540130/scratchpad/mill/crew
export ATELIER=$S/tree
cd $S/atelier && CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=$S/target nice -n 5 cargo build -q --bin sheet 2>&1 | grep -E "^(error|warning: unused)" -A8 | head -${LINES_MAX:-60}
[ "${PIPESTATUS[0]}" -ne 0 ] && exit 1
o="$1"; shift; "$S/target/debug/sheet" "$S/pics/$o.png" "$@"
