cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a; rm -f j_done; mkdir -p seeds
row() { # machine option heads extra...
  m=$1; o=$2; h=$3; shift 3; L=""
  for s in 11 12 13 14; do nice -n 3 $M one $m seeds/$m.$o.$s.png option=$o heads=$h seed=$s light=plain size=210x290 cols=2 n=2 "$@" > /dev/null; L="$L seeds/$m.$o.$s.png"; done
  python3 sheet.py seeds/$m.$o.png 4 $L > /dev/null
}
L1="far=4.8 high=1.85 yaw=40"; L2="far=3.0 high=2.8 yaw=25"; S1="far=5.0 high=1.8 yaw=25"
row lamp in fem $L1 user=1; row lamp out nan $L1 user=1; row lamp torn basic $L1; row lamp dark fem $L2 state=1 night=1; row lamp wake nan $L2; row lamp mend labor $L1 user=1; row lamp wiped fem $L1 user=1
python3 sheet.py j_a.png 1 seeds/lamp.in.png seeds/lamp.out.png seeds/lamp.torn.png seeds/lamp.dark.png seeds/lamp.wake.png seeds/lamp.mend.png seeds/lamp.wiped.png
row lamp lit fem $L2 night=1; row lamp dawn nan $L2 state=1; row lamp pull labor $L2 state=1 night=1; row lamp after fem $L2 state=1 night=1 ax=2 az=-2; row lamp keys nan $L2 state=1 night=1 ax=1 az=-1.2; row lamp warn basic $L2; row lamp thief labor $L2 user=1 state=1 night=1
python3 sheet.py j_b.png 1 seeds/lamp.lit.png seeds/lamp.dawn.png seeds/lamp.pull.png seeds/lamp.after.png seeds/lamp.keys.png seeds/lamp.warn.png seeds/lamp.thief.png
row signal in fem $S1 user=1; row signal out nan $S1 user=1; row signal torn basic $S1; row signal dark fem $S1; row signal wake nan $S1; row signal mend labor $S1 user=1; row signal wiped fem $S1 user=1
python3 sheet.py j_c.png 1 seeds/signal.in.png seeds/signal.out.png seeds/signal.torn.png seeds/signal.dark.png seeds/signal.wake.png seeds/signal.mend.png seeds/signal.wiped.png
row signal stop nan $S1 ax=1 ay=1 az=-1.7; row signal go fem $S1 ax=1 ay=1 az=-1.7; row signal hold labor $S1 ax=2 ay=1 az=-2; row signal slow misc $S1 ax=1 ay=1 az=-2; row signal hit basic $S1 ax=1 ay=1 az=-1.7; row signal pull nan $S1 user=1; row signal empty fem $S1 user=1
python3 sheet.py j_d.png 1 seeds/signal.stop.png seeds/signal.go.png seeds/signal.hold.png seeds/signal.slow.png seeds/signal.hit.png seeds/signal.pull.png seeds/signal.empty.png
echo done > j_done
