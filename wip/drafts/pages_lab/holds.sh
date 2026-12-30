#!/bin/bash
# somebody with one of them: holds.sh <name> <w> <h> <cells..>
S=/tmp/claude-0/s/988394540130/scratchpad; n=$1; shift
cp $S/pages_lab/target/quick/examples/holds $S/pages_lab/holds_prev 2>/dev/null
timeout 100 $S/pages_lab/holds_prev $S/shots/pages/$n.ppm "$@" && python3 -c "
from PIL import Image
Image.open('$S/shots/pages/$n.ppm').save('$S/shots/pages/$n.png')"; rm -f $S/shots/pages/$n.ppm
