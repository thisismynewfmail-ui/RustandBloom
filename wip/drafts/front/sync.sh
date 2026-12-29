#!/bin/bash
# the newest of everybody else's files into my copy; my own four stay as they are here
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/front; T=/home/user/RustandBloom/rust/crates/bloom_mill
cd $T && for f in $(find src examples -name '*.rs'); do
  case $f in src/station/weigh.rs|src/station/tally.rs|src/station/receive.rs|src/station/hang.rs|src/station/mod.rs|src/station/throat.rs|src/lib.rs|src/works.rs|src/toy.rs|src/plan.rs|src/station/head_*.rs|examples/works.rs|examples/air.rs|examples/quick.rs|examples/sheet.rs) continue;; esac
  mkdir -p $D/$(dirname $f); cmp -s $f $D/$f || { cp $f $D/$f; echo "took $f"; }
done
sed -i 's/tall: figure.build.tall, grade: n(/tall: n("tall", figure.build.tall), grade: n(/' $D/examples/mill.rs
python3 $D/trim.py
