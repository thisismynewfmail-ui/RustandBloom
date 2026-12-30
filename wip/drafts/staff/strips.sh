#!/bin/bash
# strips.sh: film strips of those who are machines, eight moments each
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/staff; export DOLLS=$S/mill/dolls WARES=$S/mill/wares
go() { out=$1; m=$2; shift 2; nice -n 9 ./mill_now one $m pics/strip_$out.png cols=4 size=420x420 "$@" > /dev/null 2>&1; echo pics/strip_$out.png; }
go matron_tidy matron option=tidy t=1.5,3.5,5.5,7.5,9.5,11.5,13.5,16 at=0,-2.8,-0.5 far=4.6 yaw=70
go matron_name matron option=name house=1 t=1.5,3.5,5,7,9,11,13,15 at=0,-2.8,-0.5 far=4.6 yaw=60
go tuner_hold tuner option=hold t=0.5,2,4,8,14,17.5,18.3,20 at=0,-0.6,0 far=15 yaw=20 pitch=-20
go points_ask points option=ask t=1,2.5,4,5.5,7,9.5,11,14 at=0,2.4,0 far=5.2 yaw=25 pitch=-8
go two_let two option=let t=1,3,5,7,9,11,13,15 at=0,1.9,-0.4 far=5.4 yaw=30
go tapper tapper option=tap t=0.6,1.4,2.2,3.0,4.0,5.2,6.4,7.6 at=0,-0.9,-0.4 far=2.6 yaw=60 pitch=4
