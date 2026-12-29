#!/bin/bash
# oldtest.sh <folder> ..: each of these worlds is opened, goes on for half an hour, is put away and opened once more (life::mill::once::tests::a_world_out_of_a_folder)
cd /home/user/RustandBloom/rust/crates/bloom_core
for w in "$@"; do echo "== $w"; OLD=$w timeout 1500 nice -n 4 /tmp/claude-0/s/988394540130/scratchpad/mill/house2/game/t_core --ignored --exact life::mill::once::tests::a_world_out_of_a_folder --nocapture 2>&1 | tail -70; done
