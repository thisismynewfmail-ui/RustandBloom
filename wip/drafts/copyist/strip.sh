#!/bin/bash
# strip.sh out option seed from to n [camera and other words..]: so many moments between two times
P=/tmp/claude-0/s/988394540130/scratchpad/mill/copyist; o=$1; opt=$2; seed=$3; a=$4; b=$5; n=$6; shift 6
t=$(python3 -c "a,b,n=$a,$b,$n; print(','.join('%.2f'%(a+(b-a)*i/max(n-1,1)) for i in range(n)))")
$P/target/quick/examples/mill one copyist $P/look/$o option=$opt seed=$seed heads=nan,nan doll=nan class=2 kind=2 t=$t "$@"
