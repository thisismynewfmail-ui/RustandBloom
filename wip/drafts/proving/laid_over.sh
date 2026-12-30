#!/bin/bash
# laid_over.sh <bloom_mill>: my files, and what I change in files of others (once), on to the machines that lie there.
S=/tmp/claude-0/s/988394540130/scratchpad; M=$1; cd $S/proving || exit 1
P="patch -s --no-backup-if-mismatch"
grep -q "mod proof_tests;" $M/src/station/mod.rs || $P $M/src/station/mod.rs over/mod.patch || exit 2
grep -q '"pickup" | "graver" | "parlour"' $M/src/check.rs || $P $M/src/check.rs over/check.patch || exit 3
grep -q 'hand.0`, `hand.1`' $M/examples/mill.rs || $P $M/examples/mill.rs over/mill.patch || exit 4
grep -q 'fn sees_in_order' $M/src/score.rs || $P $M/src/score.rs over/score.patch || exit 5
grep -q '("graver", "once")' $M/src/station/cradle.rs || $P $M/src/station/cradle.rs over/cradle.patch || exit 6
cp new/*.rs $M/src/station/
