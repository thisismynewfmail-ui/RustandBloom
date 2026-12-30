#!/bin/bash
# The finished mixes, as sound files one can play anywhere: a little louder than in the game, where the machines are heard as well.
S=/tmp/claude-0/s/988394540130/scratchpad; B=${B:-$S/music/out/band4}; cd $S/music/mixes
one() { nice -n 4 $B play $1.wav $3 moods=$1.txt | tail -1; nice -n 4 $B sheet $1.png $3 moods=$1.txt | tail -1 | cut -c1-160; ffmpeg -v error -y -i $1.wav -af "volume=6dB,alimiter=limit=0.93:level=false,afade=t=in:d=0.6,afade=t=out:st=$4:d=2.5" -ar 48000 -c:a libvorbis -q:a 5 $S/music/$2.ogg; rm -f $1.wav; ls -la $S/music/$2.ogg; }
one one 1_from_the_street_to_the_fires "house=0 seed=3 hall=street from=5 phrases=7" 127.8
one two 2_the_black_house_hunted_and_out "house=1 seed=5 hall=wheels from=9 phrases=7" 127.8
one three 3_the_small_rooms_and_pickup "house=0 town=1 seed=8 hall=intake from=39 phrases=7" 127.8
one four 4_those_who_hang_there_sing_the_words "house=0 seed=4 hall=necks from=1 phrases=5" 90.6
echo done
