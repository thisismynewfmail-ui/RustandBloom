cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; cp target/quick/examples/mill ./mill_a; M=./mill_a; rm -f e_done
C="light=plain size=260x340 cols=7 n=7"
nice -n 3 $M one lamp e1.png option=dark heads=nan_grey $C far=2.6 high=3.0 yaw=25 state=1 night=1
nice -n 3 $M one lamp e2.png option=wake heads=nan_grey $C far=2.6 high=3.0 yaw=25
nice -n 3 $M one lamp e3.png option=mend heads=labor $C far=3.0 high=2.9 yaw=150 user=1
nice -n 3 $M one lamp e4.png option=wiped heads=fem $C far=2.8 high=3.0 yaw=15 glad=0.8
nice -n 3 $M one lamp e5.png option=torn heads=basic $C far=3.4 high=2.6 yaw=60
nice -n 3 $M one signal e6.png option=dark heads=fem_worn $C far=3.6 high=2.1 yaw=20
nice -n 3 $M one signal e7.png option=mend heads=misc $C far=3.2 high=2.3 yaw=140
nice -n 3 $M one signal e8.png option=wiped heads=nan $C far=3.6 high=2.1 yaw=20 user=1
nice -n 3 $M one signal e9.png option=torn heads=nan $C far=3.6 high=2.1 yaw=50
python3 sheet.py e_a.png 1 e1.png e2.png e3.png e4.png e5.png; python3 sheet.py e_b.png 1 e6.png e7.png e8.png e9.png
for s in 1 2 3 4; do nice -n 3 $M one signal es$s.png option=stop seed=$s heads=fem light=mill size=260x320 cols=5 t=0.25,0.5,1.4,2.6,4.2 far=5 high=1.8 yaw=15 ax=$((s-2)) ay=1 az=-1.7; done
for s in 1 2 3 4; do nice -n 3 $M one lamp el$s.png option=lit seed=$s heads=nan_grey light=mill size=260x320 cols=5 t=0.9,1.4,1.8,2.1,2.7 far=3.2 high=2.8 yaw=20 night=1; done
python3 sheet.py e_c.png 2 es1.png el1.png es2.png el2.png es3.png el3.png es4.png el4.png
echo done > e_done
