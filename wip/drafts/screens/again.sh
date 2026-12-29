#!/bin/bash
# again.sh <name> [culture]: the open game of that name ends, and begins anew with the scripts and the library as they are now
S=/tmp/claude-0/s/988394540130/scratchpad; D=$S/mill/screens/live/$1; [ -n "$2" ] && echo $2 > $D/culture
touch $D/again; cp $D/log $D/log.old
pkill -f "^godot --.*by_file=$D( |$)"
