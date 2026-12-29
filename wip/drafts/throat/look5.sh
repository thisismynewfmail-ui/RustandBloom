cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f f_done
C="light=plain size=260x360 cols=7 n=7 far=4.6 high=1.8"
nice -n 3 $M one lamp f1.png option=mend heads=labor $C yaw=60 user=1
nice -n 3 $M one lamp f2.png option=wiped heads=fem $C yaw=60 user=1 glad=0.8
nice -n 3 $M one lamp f3.png option=torn heads=nan $C yaw=40
python3 sheet.py f_a.png 1 f1.png f2.png f3.png
V="light=plain size=360x420 idle=1 t=6 far=2.9 high=3.0"
nice -n 3 $M one lamp f4.png heads=fem $V yaw=20 state=1 night=1 rain=1
nice -n 3 $M one lamp f5.png heads=nan_grey $V yaw=20 state=1 night=1 fear=0.9
nice -n 3 $M one lamp f6.png heads=basic $V yaw=20 state=1 night=1 mute=0.85
nice -n 3 $M one lamp f7.png heads=fem $V yaw=20 near=9 stare=9
nice -n 3 $M one lamp f8.png heads=labor $V yaw=20
python3 sheet.py f_b.png 5 f4.png f5.png f6.png f7.png f8.png
echo done > f_done
