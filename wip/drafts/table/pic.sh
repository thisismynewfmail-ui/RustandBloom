#!/bin/bash
# pic.sh out.png <station> words..: a picture of a machine of mine, with the dolls. b=1,2,3 are beats of the job (0: the table stands), t=.. seconds of the score
S=/tmp/claude-0/s/988394540130/scratchpad
export DOLLS=$S/mill/dolls
out=$1; m=$2; shift 2
w=(); for a in "$@"; do case $a in b=*) w+=("t=$(python3 -c "print(','.join('%.3f'%(8.8+1.1*float(x)) for x in '${a#b=}'.split(',')))")");; *) w+=("$a");; esac; done
T=$S/copy/table/target/quick/ttry; [ -x $T ] || T=$S/copy/table/target/quick/examples/mill
nice -n 3 $T one $m $out "${w[@]}"
