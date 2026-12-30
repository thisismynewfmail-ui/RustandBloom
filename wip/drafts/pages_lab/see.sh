#!/bin/bash
# see.sh <name> <w> <h> <cells ...>: a picture of things, as a png
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift
timeout 110 $S/pages_lab/target/quick/examples/wares $S/shots/pages/$n.ppm "$@" && python3 -c "
from PIL import Image
Image.open('$S/shots/pages/$n.ppm').save('$S/shots/pages/$n.png')" && rm -f $S/shots/pages/$n.ppm && echo $S/shots/pages/$n.png
