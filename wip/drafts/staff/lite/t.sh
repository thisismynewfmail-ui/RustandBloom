#!/bin/bash
# t.sh words..: the tests of the riders alone, in the small workshop
S=/tmp/claude-0/s/988394540130/scratchpad; L=$S/mill/staff/lite; cd $L && python3 gen.py $(cat $S/mill/staff/src_of) || exit 1
export CARGO_TARGET_DIR=$S/mill/staff/target CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
$S/bin/mem run ${MB:-900} test nice -n 2 cargo test --profile quick --offline --lib --no-run --message-format short > $S/mill/staff/test.log 2>&1; r=$?
echo "exit $r $(date +%H:%M:%S)"; grep -E "error" $S/mill/staff/test.log | cut -c1-300 | head -20; [ $r = 0 ] || exit 1
b=$(ls -t $S/mill/staff/target/quick/build/bloom_mill/*/out/bloom_mill-* $S/mill/staff/target/quick/deps/bloom_mill-* 2>/dev/null | while read f; do case "$f" in *.d|*.rlib|*.rmeta|*.o) ;; *) [ -x "$f" ] && echo "$f" && break;; esac; done)
cp -f "$b" $S/mill/staff/tests_now; echo "$b"
