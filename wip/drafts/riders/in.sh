#!/bin/bash
# hand my copy in, with a log that ends in "exit N"
S=/tmp/claude-0/s/988394540130/scratchpad
$S/bin/handin riders "$1" > $S/riders/handin.log 2>&1; echo "exit $?" >> $S/riders/handin.log
