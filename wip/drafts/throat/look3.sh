cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f c_done
V="size=520x620 idle=1 t=6 light=plain"
nice -n 5 $M one signal c1.png heads=fem $V yaw=30 far=2.0 high=2.35 state=2
nice -n 5 $M one signal c2.png heads=nan_grey $V yaw=205 far=2.0 high=2.35 state=1
nice -n 5 $M one signal c3.png heads=labor $V yaw=28 far=4.8 high=1.75 house=1 light=mill night=1 near=9
nice -n 5 $M one signal c4.png heads=fem_worn $V yaw=28 far=4.8 high=1.75 variant=1
nice -n 5 $M one signal c5.png heads=nan $V yaw=20 far=14 high=2.0 fov=30 light=mill state=2
nice -n 5 $M one signal c6.png heads=nan $V yaw=60 far=14 high=2.0 fov=30 light=mill
nice -n 5 $M one lamp c7.png heads=nan_grey $V yaw=20 far=14 high=2.0 fov=30 light=mill state=1 night=1
nice -n 5 $M one lamp c8.png heads=nan_grey $V yaw=60 far=14 high=2.0 fov=30 light=mill
nice -n 5 $M one lamp c9.png heads=fem $V yaw=60 far=4.9 high=1.8 state=1 night=1
nice -n 5 $M one lamp c10.png heads=basic $V yaw=30 far=4.9 high=1.8 house=1 light=mill state=1 night=1
nice -n 5 $M one lamp c11.png heads=labor $V yaw=30 far=4.9 high=1.8 variant=1 state=1 night=1
nice -n 5 $M one lamp c12.png heads=fem $V yaw=40 far=1.7 high=3.0 stare=9 near=9
nice -n 5 $M one lamp c13.png heads=nan_grey $V yaw=-30 far=4.4 high=1.9
nice -n 5 $M one lamp c14.png heads=none $V yaw=60 far=4.4 high=1.7 there=0 empty=20 near=5
python3 sheet.py c_a.png 4 c1.png c2.png c3.png c4.png c5.png c6.png c7.png c8.png
python3 sheet.py c_b.png 3 c9.png c10.png c11.png c12.png c13.png c14.png
nice -n 5 $M check signal > c_checks.txt; nice -n 5 $M check lamp >> c_checks.txt
echo done > c_done
