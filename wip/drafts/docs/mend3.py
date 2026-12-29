D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)

sub('systems/own-structures.md',[
("""The tenth table is not one people's: `civ/own/machina.rs` has the two houses that Meridian and Kurogane both have, each in
its own manner ([where androids are made, kept and taken apart](androids-places.md)). It comes after the other nine""",
"""The tenth table is not one people's: `civ/own/machina.rs` has the two houses that Meridian and Kurogane both have, each in
its own manner ([where androids are made, kept and taken apart](androids-places.md)). One of the two goes down under the street as far
as others go up, is full of machines, and is drawn in files of its own, beginning with `civ/own/mill.rs`: how that is done, and how
something is changed in it, is on the page about [the scrap works](scrap-works.md). The table comes after the other nine"""),
])

sub('systems/props.md',[
("""nobody remembers buying), `world/goods/found.rs` (what stands where nobody lives), `world/goods/heads.rs`,
`world/goods/fitter.rs`, `world/goods/limbs.rs` ([what came with the androids](androids-places.md)); who does what with it,""",
"""nobody remembers buying), `world/goods/found.rs` (what stands where nobody lives), `world/goods/heads.rs`,
`world/goods/fitter.rs`, `world/goods/limbs.rs` ([what came with the androids](androids-places.md)), `world/goods/mill.rs` (desks, pegs and
shelves of the [scrap works](scrap-works.md)), `world/goods/slips.rs` (what is printed there); who does what with it,"""),
("""**What moves** is left out of the ground's mesh (`still`) and drawn part by part near the player (`quick` in the core, and
`rust/crates/bloom_godot/src/quick.rs`), the nearest hundred or so pieces for their size. `Motion::pose` says where a part is at
any moment: no mesh is built twice for a pendulum.""",
"""**What moves** is left out of the ground's mesh (`still`) and drawn part by part near the player (`quick` in the core, and
`rust/crates/bloom_godot/src/quick.rs`), the nearest hundred or so pieces for their size. `Motion::pose` says where a part is at
any moment: no mesh is built twice for a pendulum.

**What runs on somebody's head** is only a foot here (`world/goods/heads.rs`). All of it that moves is a machine that has been grown on to it, with a
rig and a score, and is used in another way than furniture: [machines that run on somebody's head](machines-with-heads.md)."""),
])

sub('systems/items-and-hands.md',[
("""flower, what a sapling was bred from, how much better a bench has been made, whose neck a collar is round), a garment, words written
on it, and whose it was before it was stolen;""",
"""flower, what a sapling was bred from, how much better a bench has been made, whose neck a collar is round, which lot a slip of paper from the
[scrap works](scrap-works.md) is about: half a ticket is enough to find somebody by), a garment, words written
on it, and whose it was before it was stolen;"""),
])

sub('systems/speed.md',[
("""`bloom_godot/src/flock.rs` (who is worth drawing); `godot/scripts/smooth.gd`""",
"""`bloom_godot/src/flock.rs` (who is worth drawing), `bloom_godot/src/works_many.rs` (many of a kind, drawn as one); `godot/scripts/smooth.gd`"""),
("""**The thread that draws waits for nobody.** The simulation has the stage""",
"""**A scrap works** has some thirty-five machines in it, a hundred and seventy ways with something on them, forty people on the rail, a wall of heads and a stack of cubes, and
costs what can be seen of it. A machine of which nothing is to be seen (one looks for its corners a few times a second, and believes the second time that there is nothing)
goes on in its own time, and nobody works out where its arms are. All machines are drawn from **one sheet of numbers**, a line to each part, and only those pages of it go to the
card on which something has changed. Many of a kind are one model: all ways of a floor with everything on them that is alike, and from a dozen metres off a dozen heads, bodies, arms or cubes
(`bloom_godot/src/works_many.rs`, put together on a thread; whoever comes near has a doll of their own again in the same picture). Nothing that flies is touched again after
it has set out: the card works out the rest. And what has gone to the card is not kept a second time beside it; that was seven hundred megabytes.

**The thread that draws waits for nobody.** The simulation has the stage"""),
("""**Memory.** A world takes about 1.3 GB,""",
"""**In a scrap works** `tour descent cost=1` goes down through all of it on foot and says floor by floor what it has taken, and which picture took longest and over what
(the head of `godot/scripts/studio_descent.gd`). In the municipal house, full of people, the works itself took 3.8 to 5.7 ms of a picture in walking and 4.1 to 4.8 ms in standing on the gallery, the longest 9 to 11 ms, with a
library that was only half optimised (`--profile quick`); the machines are some 1.7 times as fast in a finished one, and how fast all of it is in that has not been measured yet. The fronts, what has grown there and the lamps are
0.04, 0.18 and 0.25 ms of it. The people in it come on top, as people do everywhere, and here there are more of them in sight than in any street. Compare such numbers only with `tune=laps.own:1`, which counts what the
thread itself has worked and not how long it was kept waiting. For the simulation twenty works cost next to nothing: a test holds them to half a millisecond a picture (`twenty_works_cost_next_to_nothing`).

**Memory.** A world takes about 1.3 GB,"""),
])

sub('systems/interface.md',[
("""`godot/scripts/ui/canister.gd` (the capsules). A finished window to learn from: `godot/scripts/ui/bag.gd`.""",
"""`godot/scripts/ui/canister.gd` (the capsules). A finished window to learn from: `godot/scripts/ui/bag.gd`. What the desks of the [scrap works](scrap-works.md) are
made of, `godot/scripts/ui/works_iron.gd`."""),
("""## What is where
""","""**One place has metal of its own.** A desk in a scrap works is not one of the player's instruments, it stands there, and has been held by a great many people: enamel, brass and bone in the
municipal house, lacquer and steel in the black one. Levers in their slots, a dial, wheels with figures, the red one, plates of zinc and paper that comes out of a slot are painted in `godot/scripts/ui/works_iron.gd`, and
only the pages of the works use them. What is read there is still read on glass, in the same colours as everywhere.

## What is where
"""),
("""* The small one (`mini_draw`, `mini_drawn`) is a larger picture than its glass, made ahead of time on a thread and slid
  along as one walks, so that one never comes to the edge of it.""",
"""* The small one (`mini_draw`, `mini_drawn`) is a larger picture than its glass, made ahead of time on a thread and slid
  along as one walks, so that one never comes to the edge of it.
* Beside a scrap works stands a drawing of the house seen from the side (`godot/scripts/ui/works_house.gd`), with those floors on it that one has been on. It is the same drawing as on the wall down there; only that nobody
  can be seen to move on a map."""),
])

sub('systems/androids-carried.md',[
("""**Seen in the game:** any town of Meridian or Kurogane after dark. The lamps that burn are the ones with somebody in them. In the recycling centre there is a wall of them.""",
"""**Seen in the game:** any town of Meridian or Kurogane after dark. The lamps that burn are the ones with somebody in them. In the [scrap works](scrap-works.md) there is a wall of them, three floors down."""),
("""`Society::trade_there` is what they are to a place, by the kind of thing they are in (`world/berths.rs`):""",
"""They have been given back the one limb that the work wants, and one sees them do it: [machines that run on somebody's head](machines-with-heads.md) says how
a use of one goes. What it comes to is here. `Society::trade_there` is what they are to a place, by the kind of thing they are in (`world/berths.rs`):"""),
("""And the yard of a town has its own: eight to fourteen, and twenty to thirty in a capital, one rack after another from the door on, so that whoever comes in is looked at. Each is an android like any other who has come down to a head (`come_down_to`), mostly those""",
"""The scrap works of a town has its own, those on the shelves of the Store and those on the wall below (`life/mill/fitted.rs`). Each is an android like any other who has come down to a head (`come_down_to`), mostly those"""),
("""* **A thing with a place for a head:** `spots` and `trade_of` in `world/berths.rs`. If it is something new they do there: a `Trade`, a line in `at_it` (`life/plaint.rs`), and what comes of it.""",
"""* **A thing with a place for a head:** [machines that run on somebody's head](machines-with-heads.md) has the recipe. If it is something new they do there: a `Trade` in `world/berths.rs`, a line in `at_it` (`life/plaint.rs`), and what comes of it."""),
])

sub('systems/animation.md',[
("""`anim/links.rs` (iron chain), `anim/expr.rs` (faces); whoever was put together and not born has [two more](androids-moving.md). On screen:""",
"""`anim/links.rs` (iron chain), `anim/expr.rs` (faces); whoever was put together and not born has [two more](androids-moving.md), and whomever a machine has hold of
[three](#in-the-hold-of-a-machine). On screen:"""),
("""## Adding to it

* **A way of taking a blow:**""","""## In the hold of a machine

Whoever hangs in the [scrap works](scrap-works.md) is moved by the same animator, only that something stronger than they are has a say in it. In every picture the machine says how it holds them: by which
point it has them for good, which joints are clamped and where, how much life is left in the rest. `anim/grasp.rs` puts that into the animator's words (`Hold`), and tells the machine afterwards where their joints have got to, for
the tool that is after a shoulder has to go where the shoulder is. `anim/held.rs` does the rest: a clamp is done last of all, for it does not ask a motor (`Pin`); a limb with nothing in it is two weights on two strings (`Swing`);
and a limb with something in it does what it can, one thing after another and never the same twice running (`Bout`): wrenches at the cuff, kicks, tries with the free hand to get the other one loose, holds it out against whatever is coming.
How much of that, and which, is who they are (`MANNERS`), what they feel, and how much is left in them.

What is done to a face from outside, a hook at a lid, wires at the corners of a mouth, is laid over it at the very end (`anim/mask.rs`). They go on feeling what they feel, and as soon as the hook lets go there is their own face again.

Skirts hang by other rules there: the cloth goes along with the hips, and thighs are lifted no further than leaves it decent (`under_the_hem`). `nobodys_skirt_goes_up_in_here` runs every station with somebody in a skirt and measures.

## Adding to it

* **A way of taking a blow:**"""),
])

sub('SAVES.md',[
("""| `society.json` | the `Books`: clock, towns, minds, errands, ropes, leashes, capsules, switches, the places one has been to; every letter there is (`desk`), and whatever has been read (`library`)... | name |""",
"""| `society.json` | the `Books`: clock, towns, minds, errands, ropes, leashes, capsules, switches, the places one has been to; every letter there is (`desk`), and whatever has been read (`library`); every [scrap works](systems/scrap-works.md) as it stands, with everybody in it and its ledger... | name |"""),
("""what that was: `armed` for weapons that are one in particular, `droids` for androids. Where that is not set,""",
"""what that was: `armed` for weapons that are one in particular, `droids` for androids, `heads` for whoever is in a lamp, `mills` for the scrap works under what used to be a yard (`life/mill/once.rs`). Where that is not set,"""),
("""Where a number does move on, it is put right when the world is opened,""",
"""**One house is drawn anew in every world.** The scrap works is the same in every town, and full of machines and ways that have to fit it, so a world does not keep an old drawing of it. `DRAWN` in `civ/own/mill/numbers.rs` says which drawing this
is; a world that was saved with another number has the newest one put in its place when it is opened, once, and everybody and everything that was there is somewhere afterwards (`the_works_are_drawn_anew` in `life/mill/once.rs`). Whoever moves a wall, a stair,
a machine or a piece of furniture in it adds one. What goes on in it is saved by the **names** of stations, ways and options, never by their numbers (`Mill::names`): those names are for ever. A way that is shorter than it was when somebody
was put away on it has them at its end.

Where a number does move on, it is put right when the world is opened,"""),
])
