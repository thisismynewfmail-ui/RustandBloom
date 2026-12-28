# the signal's own options and both ways in and out, as they stand now: seven moments each, plain light; other heads than before
cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f h_done
C="light=plain size=260x340 cols=7 n=7 far=5.2 high=1.7"
nice -n 3 $M one signal h1.png option=in heads=basic $C yaw=30 user=1
nice -n 3 $M one signal h2.png option=out heads=labor $C yaw=30 user=1
nice -n 3 $M one signal h3.png option=stop heads=labor $C yaw=20 ax=1 ay=1 az=-1.7
nice -n 3 $M one signal h4.png option=go heads=nan $C yaw=20 ax=-1 ay=1 az=-1.7
nice -n 3 $M one signal h5.png option=hold heads=fem $C yaw=20 ax=2 ay=1 az=-2
nice -n 3 $M one signal h6.png option=slow heads=misc $C yaw=20 ax=1 ay=1 az=-2
nice -n 3 $M one signal h7.png option=hit heads=basic $C yaw=20 ax=1 ay=1 az=-1.7
nice -n 3 $M one signal h8.png option=empty heads=nan $C yaw=20 user=1 there=0
python3 sheet.py h_a.png 1 h1.png h2.png h3.png h4.png; python3 sheet.py h_b.png 1 h5.png h6.png h7.png h8.png
C="light=plain size=260x360 cols=7 n=7 far=4.8 high=1.8"
nice -n 3 $M one lamp h9.png option=in heads=basic $C yaw=60 user=1
nice -n 3 $M one lamp h10.png option=out heads=misc $C yaw=60 user=1
nice -n 3 $M one lamp h11.png option=thief heads=labor $C yaw=50 user=1
nice -n 3 $M one lamp h12.png option=after heads=nan $C yaw=30 ax=1.5 ay=1 az=-2.5 state=1 night=1
python3 sheet.py h_c.png 1 h9.png h10.png h11.png h12.png
nice -n 3 $M one lamp h13.png option=dawn heads=basic $C yaw=30 state=1
nice -n 3 $M one lamp h14.png option=pull heads=labor $C yaw=40 user=1 state=1 night=1
nice -n 3 $M one lamp h15.png option=keys heads=fem $C yaw=30 ax=1 ay=0 az=-1.2 user=1
nice -n 3 $M one lamp h16.png option=warn heads=misc $C yaw=30 ax=2 ay=1 az=-4
python3 sheet.py h_d.png 1 h13.png h14.png h15.png h16.png
echo done > h_done
