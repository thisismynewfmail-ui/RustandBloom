#!/bin/bash
# strips.sh: every option of both machines in both houses, sixteen moments each
S=/tmp/claude-0/s/988394540130/scratchpad; cd $S/mill/porter/try; mkdir -p $S/mill/porter/strips
for h in 0 1; do
  for o in one all hold carry back; do ./pic.sh $S/mill/porter/strips/porter_${o}_$h.png porter option=$o house=$h variant=$((h+1)) things=letter,key,loaf,@0.20x0.04x0.18,bottle,@0.06x0.52x0.03 in=2,1,3,3,3,3 dear=200,30,0,90,0,0 seed=$((h*3+7)) n=16 size=460x390 cols=4 yaw=14 pitch=3 far=4.9 high=1.75 fight=0.8 doll=$([ $h = 0 ] && echo fem || echo basic); done
  for o in eye magnet last dear nest; do ./pic.sh $S/mill/porter/strips/magpie_${o}_$h.png magpie option=$o house=$h variant=$((h+1)) things=@0.03x0.28x0.03,@0.20x0.04x0.18,@0.06x0.52x0.03,@0.10x0.02x0.10 in=2,1,3,0 dear=60,220,0,0 seed=$((h*3+4)) n=16 size=460x390 cols=4 yaw=13 pitch=3 far=4.4 high=1.95 fight=0.6 state=0.8 doll=$([ $h = 0 ] && echo fem || echo basic); done
done
