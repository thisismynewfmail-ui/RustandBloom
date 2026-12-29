#!/bin/bash
# lay.sh: the library that has just been made for handing out, and the scripts of the same commit, into my copy of the game
S=/tmp/claude-0/s/988394540130/scratchpad; R=/home/user/RustandBloom; P=$S/play_porter; c=$(cat $S/final_bin/commit_linux)
cp $S/final_bin/libbloom_godot.so $P/godot/bin/.new && mv -f $P/godot/bin/.new $P/godot/bin/libbloom_godot.so || exit 1
( cd $R && git archive $c godot ':(exclude)godot/bin' ) | tar xf - -C $P || exit 1
echo "laid out from ${c:0:8}"
