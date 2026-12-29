#!/bin/bash
# proof.sh <name> <seconds> [key=value ..]: every page is opened with somebody on it, and what stands on it is looked through (reads), without a picture
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; t=$2; shift 2
kv=""; for a in "$@"; do kv="$kv	game.args[\"${a%%=*}\"] = \"${a#*=}\"
"; done
sed "s/^func go() -> void:$/func go() -> void:\n\treads = true\n\td._late = 300.0/" $S/mill/screens/src/pics.gd | python3 -c "
import sys
s=sys.stdin.read(); kv='''$kv'''
print(s.replace('\td._late = 300.0\n','\td._late = 300.0\n'+kv,1))" | $S/mill/screens/ask.sh $n $t
