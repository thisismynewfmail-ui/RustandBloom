p='/tmp/claude-0/s/988394540130/scratchpad/notes/metro/r_staff.md'
t=open(p).read()
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a)
    t=t.replace(a,b)
r("(M/crew.rs:238-271). None is over 2.32 m.","(M/crew.rs:238-271). None of the three is over 2.32 m.")
r("People of the town come only as far as the counters: they give up one of theirs two nights out of three (M/crew.rs:476, M/desk.rs:518) and buy in the Store (M/shop.rs:277); all the others arrive on the cart.","People of the town come to the counters: they give up one of theirs two nights out of three at most (M/crew.rs:476, M/desk.rs:518), more by day (M/routes.rs:466), and buy in the Store (M/shop.rs:277). All others come on the cart, six people a day in a great house (M/routes.rs:209), and as many as it eats while somebody stands there. The new house eats three times as many, and all of them need a name and a past.")
r("`is_down_there` spares only a player who stands on another lot (M/look.rs:245).","`is_down_there` leaves them out only for a player on another lot (M/look.rs:245).")
r("ask for a floor under 0. In a hall above the street the staff are blind to the player.","ask for a floor under 0. In a hall above the street nobody greets, counts or catches the player.")
r("Genes: nothing, they go by class.\n","Genes: nothing, they go by class. Paws and wheels only in the service class: its macro alone takes a gear (misc.rs:63; `SECOND` in trade.rs:530, :536).\n")
r("One change there, and speech, hearing and what the player points at follow.","One change there, and speech and hearing follow; pointing at it goes by the doll and follows by itself (G/works_hand.rs:91).")
r("**2. The Barrows** (M, wheels, 8, one to a floor; simple, but alive).","**2. The Barrows** (M, service, wheels, 8, one to a floor; simple, but alive).")
r("Takes: `Gear::Wheels`, carrying as anybody carries (C/life/carry.rs); no stairs, so one to a floor, or the lift.","Takes: `Gear::Wheels`; carrying works for whoever cannot walk and weighs under 110 kg (`portable` C/droid/mod.rs:746, `Berth::Held`); no stairs, so one to a floor, or the lift.")
r("arms down to the ankles, for two levers at once; an apron","arms down to the ankles, for a lever at either end of the station; an apron")
r("**4. Fetch** (M, paws, two: head of the west stairs, the gate).","**4. Fetch** (M, service, paws, two: head of the west stairs, the gate).")
r("The only mercy a visitor has is not to look. About 40 lines, and a line in the talk (M/ask.rs).","The only mercy a visitor has is not to look. One more thing the bridge tells the core, one weight, one question in the talk (M/ask.rs).")
open(p,'w').write(t)
