#!/bin/bash
S=/tmp/claude-0/s/988394540130/scratchpad; W=$S/mill/takers; cd $W
./redo.sh | grep -v "copyist\|station/mod.rs"
python3 patches/rode.py . ; python3 patches/free.py . ; python3 slim.py
