#!/bin/bash
cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat
nice -n -5 cargo build --profile quick --examples > build.log 2>&1; r=$?
grep -E "^(error|warning)|-->|Finished|^  *\|" build.log | grep -v "mod.rs\|unused variable\|fix --lib\|if this is int" | head -70
exit $r
