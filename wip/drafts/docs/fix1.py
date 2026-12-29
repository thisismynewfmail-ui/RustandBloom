import re
P='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/pages/'
def sub(f, pairs):
    t=open(P+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:70])
        t=t.replace(a,b)
    open(P+f,'w',encoding='utf-8').write(t)
sub('scrap_a.md',[
("When the arm is off in the books it's off in the gripper.","When the arm is off in the books it is in the gripper."),
("It is grim, and it's meant to be. It is never lewd:","It is grim, and it is meant to be. It is never lewd:"),
("""`civ/own/mill/lamps.rs` hangs every light there is, out of one table in which each has a reason; and last of all `civ/own/mill/decay.rs` goes over the whole of it with soot, rust and what has grown there
since (the paintings for that are in `world/tex/soot.rs`).""","""`civ/own/mill/decay.rs` goes over the whole of it with soot, rust and what shows through the plaster by now (the paintings for that are in `world/tex/soot.rs`); and last of all `civ/own/mill/lamps.rs`
hangs every light there is, out of one table in which each has a reason."""),
("""are bolted: a bolt keeps people out and not in, so whoever has got behind them can open them (`only_looks_in`). But the gate of the yard has stood open since they lost the key, and behind it, through strips
of black rubber, is the hall over the shaft.""","""are bolted: a bolt keeps people out and not in, so whoever has got behind them can open them (`only_looks_in`). But the gate of the yard has stood open since they lost the key, and at the back of it, through strips
of black rubber, one is in the hall over the shaft. In the black house there is no cage: one takes the stair, or the Line."""),
])
sub('scrap_b.md',[
("(`the_cart_comes`): scrap by the hundredweight and trunks that are nobody's fall into the yard and down its mouth into the crop, and now and then somebody comes with them.","(`the_cart_comes`): scrap by the hundredweight goes down the mouth in the yard into the crop, trunks that are nobody's are hung up like anybody else, and now and then somebody comes with them."),
("nobody's     the cart > yard > hopper >","scrap        the cart > yard > hopper >"),
])
sub('scrap_c.md',[
("Months later, at the other end of the town,","Weeks later, at the other end of the town,"),
])
sub('scrap_d.md',[
("whoever has it in their hand; what's different is that","whoever has it in their hand; what is different is that"),
("As long as it's not the last of these,","As long as it is not the last of these,"),
])
sub('scrap_e.md',[
("in the arm for its station under `offers`;","in the arm for its station in `offers_to`;"),
("That is how it locks, and it did, eleven times.","That is how it locks."),
])
