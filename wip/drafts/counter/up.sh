#!/bin/bash
cd /tmp/claude-0/s/988394540130/scratchpad/mill/counter
if [ -f /home/user/RustandBloom/rust/crates/bloom_mill/src/station/throat.rs ]; then echo "THE THROAT IS IN THE TREE"; ./sync.sh; else ./sync.sh >/dev/null; ./take_throat.sh; fi
