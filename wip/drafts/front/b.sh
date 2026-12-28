#!/bin/bash
# build only what I look through
cd /tmp/claude-0/s/988394540130/scratchpad/mill/front && cargo build --profile quick --example mill --example when 2>&1 | grep -E "^(error|warning)|^  *-->|Finished" -A8 | head -${1:-60}
