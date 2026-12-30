#!/bin/bash
# sheets.sh <prefix> <class> <per sheet> <words..>: all of a class, some to a sheet
S=/tmp/claude-0/s/988394540130/scratchpad; p=$1; c=$2; n=$3; shift 3
all=$(case $c in basic) echo 22;; labour) echo 21;; *) echo 20;; esac)
for ((a=0;a<all;a+=n)); do b=$((a+n-1)); [ $b -ge $all ] && b=$((all-1)); T=40 $S/motion/strip $p$a who=$c:$a-$b "$@"; done
