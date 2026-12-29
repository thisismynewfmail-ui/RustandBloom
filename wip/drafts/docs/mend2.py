D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
import re
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)
def cut(f, first, last, new):
    """Everything from the heading `first` up to the heading `last`, exchanged."""
    p=D+f
    t=open(p,encoding='utf-8').read()
    a=t.index(first); b=t.index(last, a)
    open(p,'w',encoding='utf-8').write(t[:a]+new+t[b:])

sub('systems/androids-parts.md',[
("""(the works: benches, tickets, new ones, the window), `life/scrap.rs` (the yard: scales, shelves, belt and press),
`life/owners.rs` (what everybody else has to do with it).""",
"""(the house that makes and mends them: benches, tickets, new ones, the window), `life/scrap.rs` (the shop over the scrap works: what is given for
a part and asked for one, the pegs, the shelves; what goes on below it has [a page of its own](scrap-works.md)),
`life/owners.rs` (what everybody else has to do with it)."""),
("**Seen in the game:** at the android works and the recycling yard of every town and capital of Meridian and Kurogane; in a",
 "**Seen in the game:** at the android factory and the scrap works of every town and capital of Meridian and Kurogane; in a"),
("""post; when there is nobody left who could be, and money, one is made (`on_its_own_account`). At half of what they are worth they are sent to the
yard. Who buys them:""","""post; when there is nobody left who could be, and money, one is made (`on_its_own_account`). At half of what they are worth they are sent to the
scrap works. Who buys them:"""),
("""be rid of somebody, to buy one, to sell what is in the bag, or to lift an arm off somebody at night. It goes by money,""",
 """be rid of somebody, to give an old one for a new one, to have somebody back from the scrap works, to have one made a second time,
to buy one, to sell what is in the bag, or to lift an arm off somebody at night (`Aim`). It goes by money,"""),
("""Every coin goes out of one purse and into another. What the works takes in is in its till; the yard belongs to the town, and the
town pays.""","""Every coin goes out of one purse and into another. What the factory takes in is in its till; the scrap works belongs to the town, and the
town pays."""),
("""house with somebody standing beside it, `whatever_lies_on_it_goes_in` runs a belt, `what_one_has_less_another_has_more` counts
the money,""","""house with somebody standing beside it, `whatever_lies_on_a_belt_goes_along` runs a belt, `what_one_has_less_another_has_more` counts
the money,"""),
])
cut('systems/androids-parts.md','### The yard\n','### Everybody else\n',"""### Where they go in the end

The scrap works gives money for anything and does not ask. What it gives for a part is always less than half of what that is worth (`gives_for`), a little more for what it
is short of this week, and that is what the board by the gate says (`short_of`). Somebody whose papers are handed over the counter (`is_scrapped` for the player, `sent_to_the_yard` for
anybody) stands in the hall until the scales are free, awake if they were awake; one in whom nothing does as it is told any more may be gone before
anybody has turned round. What becomes of them after that is not to be seen from up there: [the scrap works](scrap-works.md).

What comes up again comes up here. A part that can still be sold is hung on a peg, and the rest goes down the mouth (`kept_or_not`). A head that is worth the room is put on a shelf
with a price on it (`onto_a_shelf`), and there is somebody in it. There it waits. Somebody may buy it, and has bought somebody (`Stage::buy_droid`): it is fetched down for them and put
into their hands. When the shelves are full it goes down again.

At midnight (`yard_at_night`) whoever has lain in the street with nobody in them, and is nobody's, may be fetched in; the two best pieces go over to the factory in the
same town, that asks twice as much for them; the cart brings what else has come to an end somewhere; the town orders somebody for a lamp or a till that nobody is in
(`the_town_orders`); and every ticket on the shelves is written again and is a little lower. What is still good about anybody who was made and has died somewhere is hung up as well (`gather_the_fallen`).

A belt is what it looks like, wherever there is one (`Stage::belts`): it has a bed and two cheeks (`bed_of`), things fall on it as they fall on anything (`life/tumble.rs`), come to
lie between two of its bars, and are carried to the end of it and off, whoever put them there. The switch stops it. (The belts below the street are the works' own.)

And whoever is out of work and not too proud goes through the heap by hand (`heap_for`, `gleaned`; the player: `through_the_heap`).

""")

sub('systems/androids-windows.md',[
("""The pages: `godot/scripts/ui/droid.gd` (one of them), `godot/scripts/ui/works.gd` (a machine at a works), `godot/scripts/ui/showroom.gd`,
`godot/scripts/ui/yard.gd`. What they have in common,""","""The pages: `godot/scripts/ui/droid.gd` (one of them), `godot/scripts/ui/works.gd` (a machine at a factory), `godot/scripts/ui/showroom.gd`,
`godot/scripts/ui/another.gd` (somebody made a second time). What they have in common,"""),
("""*Parts* in the talk window and in F2; the machines, plinths, racks and the press of the
[two houses](androids-places.md); F6, *Androids*.""","""*Parts* in the talk window and in F2; the machines, plinths and racks of the
[two houses](androids-places.md); F6, *Androids*. The four pages of the scrap works are with [the scrap works](scrap-works.md), and stand on the same `DroidPage`."""),
("""`Stage::opens` says which piece of furniture opens which page, and with which verb: benches, frames and booths of a works *See what can be mended*, plinths *See who is for sale*, racks, heaps and
the press of a yard *See what there is*. It is always the first of the verbs there. The others (`Verb`) are still to be had with the second key.""",
"""`Stage::opens` says which piece of furniture opens which page, and with which verb: benches, frames and booths of a factory *See what can be mended*, plinths *See who is for sale*, racks and
bins *See what there is*; and in a scrap works a desk *Stand to the levers* (`counter_at`). It is always the first of the verbs there. The others (`Verb`) are still to be had with the second key."""),
("""* **The yard** has loose parts, heads that look back, what it is short of this week (`Stage::wanted_here`, the same as on the board by the gate), and the belt.

Selling one is the same everywhere:""","""* **Twice.** Where they are made another one is made of somebody as well: the last tab of a machine's page leads to a form (`godot/scripts/ui/another.gd`, `bloom_godot/src/another.rs`), on which stands whose it is, what is wanted and what
  that costs; one can ask her what she makes of it, which nobody has to; and while it is being done one looks on and sees what is on the wire. What it is, and what becomes of the two: [machines that run on somebody's head](machines-with-heads.md).
* **The racks and bins** open the Store, in the factory as over the scrap works (`godot/scripts/ui/works_store.gd`): what hangs there, whose it was, heads that look back, and what the house is short of this week (`Stage::wanted_here`, the same as on the board by the gate).

Selling one is the same everywhere:"""),
("""* reckon a price on a page. What a grade costs, what a yard gives and what a house pays is asked of the library each time,""",
"""* reckon a price on a page. What a grade costs, what a scrap works gives and what a house pays is asked of the library each time,"""),
("""-- shot=out.png play seed=5 culture=2 screen=yard page=1
```""","""-- shot=out.png play seed=5 culture=2 screen=works page=1
```"""),
])
