#!/bin/bash
# a sheet of a hundred small ones for each thing
S=/tmp/claude-0/s/988394540130/scratchpad
for k in "$@"; do n=$(echo $k | tr '?=,' '___'); $S/pages_lab/see_prev.sh sheet_$n 1900 1140 "all:$k"; done
