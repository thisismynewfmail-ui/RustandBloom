cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f i_done
C="size=300x340 cols=6 n=6"
nice -n 3 $M one lamp i1.png option=after heads=fem $C light=mill far=5.5 high=1.7 yaw=20 state=1 night=1 user=1 ux=-2.6 uz=-2.2 walk=0.9 ax=-2.6 ay=0 az=-2.2
nice -n 3 $M one lamp i2.png option=after heads=nan_grey $C light=mill far=10 high=1.7 yaw=-15 state=1 night=1 user=1 ux=2.6 uz=-1.8 walk=-0.7 ax=2.6 ay=0 az=-1.8 much=1.2 seed=5
nice -n 3 $M one signal i3.png option=slow heads=nan $C light=plain far=5.5 high=1.7 yaw=0 user=1 ux=-1.9 uz=-2.0 walk=0.5 ax=-1.9 ay=1 az=-2
nice -n 3 $M one signal i4.png option=slow heads=basic $C light=mill far=10 high=1.7 yaw=-20 user=1 ux=1.9 uz=-2.0 walk=-0.5 ax=1.9 ay=1 az=-2 seed=7
python3 sheet.py i_a.png 1 i1.png i2.png i3.png i4.png
echo done > i_done
