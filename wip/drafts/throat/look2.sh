cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f q_done
C="light=plain size=300x400 cols=6 n=12 far=5.4 high=1.7 heads=fem"
nice -n 5 $M one signal q_in.png option=in $C yaw=50 user=1 empty=20
nice -n 5 $M one signal q_out.png option=out $C yaw=50 user=1
nice -n 5 $M check signal > q_check.txt
nice -n 5 $M one signal q_stop.png option=stop $C n=6 yaw=20 user=1 uz=-0.5 ax=0.3 ay=1 az=-1.6
nice -n 5 $M one signal q_go.png option=go $C n=6 yaw=20 ax=1.5 ay=1 az=-1.6
nice -n 5 $M one signal q_hold.png option=hold $C n=6 yaw=20 ax=-3 ay=1 az=-5
nice -n 5 $M one signal q_slow.png option=slow $C n=6 yaw=10 user=1 walk=0.6 ux=-2 uz=-0.7 ax=-2 ay=1 az=-1.7
nice -n 5 $M one signal q_hit.png option=hit $C n=12 yaw=-20 ax=3 ay=1 az=-1
nice -n 5 $M one signal q_empty.png option=empty $C n=6 yaw=24 there=0 heads=none empty=90000 night=1
nice -n 5 $M check lamp > q_checkl.txt
nice -n 5 $M one lamp q_lin.png option=in heads=nan_grey light=plain size=300x440 n=12 cols=6 far=4.6 high=1.8 yaw=75 user=1 empty=200
nice -n 5 $M one lamp q_l1.png idle=1 heads=fem t=1 light=plain size=450x700 far=4.6 high=1.8 yaw=75 state=1 night=1
nice -n 5 $M one lamp q_l2.png idle=1 heads=fem t=1 light=plain size=450x700 far=1.9 high=3.0 yaw=30 state=1 night=1
nice -n 5 $M one lamp q_l3.png idle=1 heads=nan_grey t=1 light=plain size=450x700 far=1.9 high=3.0 yaw=200 state=1 night=1
echo done > q_done
