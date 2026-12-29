#!/bin/bash
# as soon as the hand-in has answered: ask for a library
S=/tmp/claude-0/s/988394540130/scratchpad
until grep -q "TAKEN\|nothing in it" $S/mill/porter/handin.log; do sleep 3; done
grep -q "^TAKEN" $S/mill/porter/handin.log && $S/bin/lb porter > $S/mill/porter/lb.log 2>&1
