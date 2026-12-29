cd /tmp/claude-0/s/988394540130/scratchpad/mill/throat; M=./mill_a
nice $M one lamp o_out.png option=out heads=fem light=plain size=330x480 n=12 cols=6 far=5.0 high=1.75 yaw=62 user=1 state=1 night=1
nice $M one lamp o_lit.png option=lit heads=nan_grey light=mill size=330x420 n=10 cols=5 far=3.6 high=2.5 yaw=28 pitch=-6 night=1
nice $M one lamp o_dawn.png option=dawn heads=basic light=plain size=330x420 n=5 cols=5 far=3.6 high=2.5 yaw=28 pitch=-6 state=1 night=0.5
nice $M one lamp o_pull.png option=pull heads=labor light=plain size=330x420 n=5 cols=5 far=3.6 high=2.5 yaw=28 pitch=-6 state=1 night=1 user=1
nice $M one lamp o_after.png option=after heads=fem light=mill size=330x420 n=5 cols=5 far=4.6 high=2.0 yaw=10 pitch=2 state=1 night=1 user=1 ux=-3 walk=0.9 ax=-3 az=-1.2
nice $M one lamp o_keys.png option=keys heads=fem light=mill size=330x420 n=5 cols=5 far=4.6 high=2.0 yaw=40 pitch=2 state=1 night=1 user=1 ax=1.2 az=-1.4
nice $M one lamp o_warn.png option=warn heads=nan light=mill size=330x420 n=5 cols=5 far=4.2 high=2.4 yaw=20 pitch=-4 state=1 night=1
nice $M one lamp o_thief.png option=thief heads=fem_worn light=mill size=330x420 n=10 cols=5 far=5.0 high=1.9 yaw=40 pitch=2 state=1 night=1 user=1
nice $M check lamp > o_check.txt
nice $M time > o_time.txt
echo done > o_done
