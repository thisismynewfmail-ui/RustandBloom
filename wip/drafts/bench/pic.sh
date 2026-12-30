#!/bin/bash
# pic.sh out.png <station> words..: a picture of a machine of mine, with the dolls. b=1,2,3 are beats of the job (0: the table stands), t=.. seconds of the score
S=/tmp/claude-0/s/988394540130/scratchpad
export DOLLS=${DOLLS:-$S/mill/dolls} WARES=$S/mill/wares
out=$1; m=$2; shift 2
kindof() { case $1.$2 in husk.all|husk.show|last.suit|last.spare|saddler.straps) echo 6;; husk.caps|last.arc) echo 9;; husk.spine|harp.lash|saddler.grip) echo 14;; husk.*|last.flank|last.blank) echo 1;; last.helm|saddler.cap) echo 8;;
 rasp.bit) echo 21;; rasp.trigger|rasp.governor) echo 15;; rasp.edge) echo 17;; rasp.point) echo 22;; rasp.foot) echo 23;; rasp.gloss) echo 18;; harp.*|saddler.saddle) echo 13;; saddler.canopy) echo 7;; saddler.baskets) echo 2;; saddler.net) echo 3;; saddler.bag) echo 4;; esac; }
o=""; for a in "$@"; do case $a in option=*) o=${a#option=};; esac; done; case "$*" in *kind=*) ;; *) k=$(kindof $m "$o"); [ -n "$k" ] && set -- "$@" kind=$k;; esac
w=(); for a in "$@"; do case $a in b=*) w+=("t=$(python3 -c "print(','.join('%.3f'%(8.8+1.1*float(x)) for x in '${a#b=}'.split(',')))")");; *) w+=("$a");; esac; done
nice -n 3 ${BTRY:-$S/mill/bench/btry_c} one $m $out "${w[@]}"
