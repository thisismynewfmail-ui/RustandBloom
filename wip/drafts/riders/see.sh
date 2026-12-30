#!/bin/bash
# see.sh <name> <w> <h> <cells ...>: a picture, as a png in shots/riders
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift
timeout 110 $S/riders/target/quick/examples/${EX:-ride} $S/shots/riders/$n.ppm "$@" && python3 -c "
from PIL import Image
Image.open('$S/shots/riders/$n.ppm').save('$S/shots/riders/$n.png')" && rm -f $S/shots/riders/$n.ppm && echo $S/shots/riders/$n.png
