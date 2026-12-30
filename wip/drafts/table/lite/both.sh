#!/bin/bash
# the picture tool and the tests of my machines in one turn: both.sh <words..> (as after -- of cargo test). Logs: ../lite.log, ../litetest.log
S=/tmp/claude-0/s/988394540130/scratchpad; T=$S/mill/table
cd $T/lite && python3 gen.py $(cat $T/src_of) || exit 1
export CARGO_TARGET_DIR=$S/copy/table/target/lite CARGO_TERM_COLOR=never CARGO_BUILD_JOBS=2
: > $T/lite.log; : > $T/litetest.log
cat > $T/lite/turn.sh <<'I'
#!/bin/bash
T=/tmp/claude-0/s/988394540130/scratchpad/mill/table; cd $T/lite
nice -n 2 cargo build --profile quick --offline --message-format short > $T/lite.log 2>&1; r=$?; echo "exit $r" >> $T/lite.log
[ $r = 0 ] || { cp $T/lite.log $T/litetest.log; exit 1; }
cp $CARGO_TARGET_DIR/quick/ttry $T/ttry_now; cp $CARGO_TARGET_DIR/quick/tthru $T/tthru_now
nice -n 2 cargo test --profile quick --offline --lib --message-format short -- "$@" > $T/litetest.log 2>&1; echo "exit $?" >> $T/litetest.log
I
chmod +x $T/lite/turn.sh
$S/bin/mem run ${MB:-700} test $T/lite/turn.sh "$@" 2>&1 | tail -2
grep -hE ": error|^error|^exit|^test |^test result" $T/litetest.log | sed "s|$S/||" | cut -c1-420 | head -${N:-60}
