#!/bin/bash
# film.sh <out name> said=.. [more words of play.gd]: the real player onto a tape, wav/play/<name>~0.wav, however busy the computer is
cd /tmp/claude-0/s/988394540130/scratchpad/mill/sound; B=$PWD; n=$1; shift; rm -rf wav/film_$n; mkdir -p wav/film_$n wav/play
cp ${NOISE:-/home/user/RustandBloom/godot/scripts/mill_noise.gd} empty/mill_noise.gd
cd empty && XDG_DATA_HOME=$B/data LP_NUM_THREADS=1 timeout ${T:-560} nice -n 3 xvfb-run -a -s "-screen 0 320x240x24" godot --rendering-driver opengl3 --path . --resolution 64x64 --write-movie $B/wav/film_$n/f.png --fixed-fps ${FPS:-60} res://play.tscn -- wavs=$B/wav/all syl=$B/wav/syl "$@" 2>&1 | grep -v "^$\|shader cache\|rasterizer_gles3\|OpenGL API\|^---\|render time\|Encoding\|Movie Maker\|Done rec\|^Godot" | cut -c1-260
mv $B/wav/film_$n/f.wav $B/wav/play/$n~0.wav; rm -rf $B/wav/film_$n
