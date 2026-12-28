#!/bin/sh
# pic.sh house name words.. : a picture into pics/name.png
cd /tmp/claude-0/s/988394540130/scratchpad/mill/building
h=$1; n=$2; shift 2
nice -n 5 timeout ${T:-280} ./${V:-view} $h pics/$n.ppm "$@" 2>pics/$n.log && python3 -c "
from PIL import Image
import os
Image.open('pics/$n.ppm').save('pics/$n.png'); os.remove('pics/$n.ppm')"
tail -2 pics/$n.log
