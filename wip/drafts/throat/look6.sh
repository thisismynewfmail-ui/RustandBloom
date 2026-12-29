cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f g_done
C="light=plain size=260x360 cols=7 n=7"
nice -n 3 $M one lamp g1.png option=torn heads=nan $C far=4.6 high=1.8 yaw=40
nice -n 3 $M one lamp g2.png option=torn heads=basic $C far=4.6 high=1.8 yaw=-50 ax=1 ay=1 az=-1 seed=3
nice -n 3 $M one signal g3.png option=torn heads=nan $C far=4.6 high=1.8 yaw=40
nice -n 3 $M one signal g4.png option=pull heads=fem $C far=4.6 high=1.8 yaw=-30 user=1
python3 sheet.py g_a.png 1 g1.png g2.png g3.png g4.png
i=0; L=""; for m in lamp signal; do for h in basic fem nan labor misc; do i=$((i+1)); o="far=2.4 high=2.95"; [ $m = signal ] && o="far=2.6 high=2.5"; nice -n 3 $M one $m gh$i.png heads=$h light=plain size=360x400 idle=1 t=6 $o yaw=18 near=5; L="$L gh$i.png"; done; done
python3 sheet.py g_b.png 5 $L
echo done > g_done
