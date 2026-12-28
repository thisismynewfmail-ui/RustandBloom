#!/bin/bash
# go.sh <group name> [takes=2] [pps=170] names.. : build, make, measure, draw
cd /tmp/claude-0/s/988394540130/scratchpad/mill/sound
g=$1; shift; k=2; case "$1" in takes=*) k=${1#takes=}; shift;; esac
pps=170; case "$1" in pps=*) pps=${1#pps=}; shift;; esac
(cd quick && cargo build --profile quick --example hear 2>&1 | grep -E "^error|^  *-->|^[0-9 ]+\|" | head -${ERR:-40}); 
rm -rf wav/$g; mkdir -p wav/$g pic
n=(); for w in "$@"; do case "$w" in *.*) n+=("$w");; *) n+=("arm.mill.$w");; esac; done
quick/target/quick/examples/hear wav/$g $k "${n[@]}" | tail -1
python3 tools/ear.py table wav/$g | sed 's/mill\.//'
python3 tools/ear.py sheet wav/$g pic/$g.png takes=1 pps=$pps "${n[@]}"
