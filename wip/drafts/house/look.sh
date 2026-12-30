#!/bin/bash
# look.sh <house> <name> <view>..: a picture of the building; views by name or as a,b,y,a,b,y,fov
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; o=$S/house/pic/$2; shift 2; v=()
for x in "$@"; do case $x in
 v3) v+=(46,28.5,9.6,46,80,-18,80);; v4) v+=(46,62,-25.4,22,50,-18,80);; v5) v+=(24.5,40,2.6,60,56,-6,80);; v6) v+=(46,41,18.9,46,70,17,85);; v7) v+=(46,29,-46.4,46,80,-38,80);; v8) v+=(36,47,-46.4,48,58,-26,80);;
 v9) v+=(40,62,-25.4,70,50,-18,80);; v10) v+=(29.5,78,-39.4,50,80,-46,80);; v11) v+=(46,71.6,-4.4,46,80,-7,80);; v12) v+=(46,46,-11.4,30,62,-20,80);; v13) v+=(24,66,-33,46,26,-36,80);;
 left) v+=(60,54,-14,20,54,-20,85);; right) v+=(32,54,-14,72,54,-20,85);; street) v+=(46,-14,1.7,46,26,12,75);; town) v+=(130,-60,40,46,46,20,60);; under) v+=(16,48,-52.5,60,48,-53,80);;
 *) v+=($x);; esac; done
W=${W:-640}; H=${H:-360}
nice -n 2 $S/house/lab2/target/quick/look $n $o.ppm $W $H "${v[@]}" 2>&1 | tail -3; python3 -c "
from PIL import Image; Image.open('$o.ppm').save('$o.png')"; rm -f $o.ppm
