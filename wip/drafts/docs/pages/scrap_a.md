# The scrap works

**Code:** who is in it, what is done to them, and what is written down about it: `life/mill/mod.rs` and the files beside it, which are listed at its head. The clockwork under that, which
knows nobody: `bloom_mill/src/plan.rs`, `bloom_mill/src/flow.rs`, `bloom_mill/src/works.rs`. The building: `civ/own/mill.rs`, and the folder that goes with it. The picture:
`bloom_godot/src/works.rs` and `bloom_godot/src/works_ways.rs`. The pages: whatever begins with *works_* in `godot/scripts/ui`. How a single machine is made is on [another page](machines-that-move.md).
**Seen in the game:** one in every town and capital of Meridian and Kurogane. By day one sees the chimneys, by night the flares; on the map (M) it stands under *Places*. The counters are upstairs.
The rest goes down forty-seven metres.

## The idea

When nobody wants an android any more somebody brings it here, and is paid for it. What becomes of it then is not a scene, and nobody has written it down beforehand. There is a house with rails, belts and
three dozen machines in it, and everything that happens there follows from what hangs on the rail, which letter it has, and who has the lever.

Four things hold everywhere, and most of what is odd about the code follows from one of them.

* **Nobody in it is a prop.** Whoever hangs there is a `Person` with a name, somebody they belonged to, and a reason that somebody wrote down. An arm on a peg came off somebody, and it can be looked up
  whom. If they are fetched before it is too late, they are who they were, and have not forgotten it.
* **The clockwork knows nobody.** It moves *dockets*: plates of zinc with a number, a weight and a letter on them. Who wears one is known one floor up, in `life/mill`. So the clockwork is small, runs with
  whole numbers only, can be tried in a second without the game, and comes to the same end whether a day is reckoned in one piece or a twentieth of a second at a time.
* **What a machine does with somebody is written once and read twice.** The simulation writes a score when a job begins, and does what stands in it at the second at which it stands there. The picture writes
  the same score from the same few numbers. When the arm is off in the books it is in the gripper.
* **It goes on when nobody looks.** The works one stands in is run at every step, all the others when two of the world's minutes have come together, by the same function. What is different is only how busy a
  house is: where the player has been within the last half hour it is at full stretch, where they have been in the last three days the carts come as to a great house, and everywhere else it is on short time.

It is grim, and it is meant to be. It is never lewd: nobody here is undressed for anybody to look at (a shell is what they are made of), nobody in it is under age, and nobody who is under age gets past the
door, to look, to fetch somebody or with a note (`is_let_in`).

## The two houses

They are the same works in two shapes. `bloom_mill/src/plan.rs` says what stands on which floor, `civ/own/mill/numbers.rs` where exactly.

| | Meridian: the municipal one | Kurogane: the black one |
|---|---|---|
| on the lot | 33 by 37 metres, black brick, a round window full of fire in the gable | 27 by 33, a black slab with a slit of fire in it, and a chest that bulges out over the street |
| in the street | the Intake with the scales (`weigh`), the Store (`store`), the yard (`yard`), an office over them | the same, wall to wall |
| -7 Receiving | `receive`, `hang`, `strip`, `sorter`, `gills`; a room with lockers; `interview`, `tally` | `receive`, `hang`, `strip`, `sorter`, `gills`, `tally` |
| -14 Taking apart | `pull`, `header`, `drain`, `lamps`, `unwind`; where the staff mend one another; `undoer.a`, `undoer.b` | `header`, `drain`, `lamps`, `unwind`, `undoer.a`, `pull` |
| -21 Heads | `headline`, `exam`, `wipe`, `quiet`, `vault` | the same; the comb and the Nurse share a bay |
| -28 Making | `scullery`, `pegs`, `rebuild`, `graft`, `copyist`, `hopper` | `interview`, `rebuild`, `graft`, `copyist`, `pegs`, `scullery` |
| -35 the Crop | | `hopper` |
| the breaking deck, hung in the foundry | -40: `book`, `mangle`, `cuber`, `shredder`, `jaws` | -41: `mangle`, `jaws`, `cuber`, `shredder`; there is no book |
| -47 the foundry | `furnace`, `ladle`, `cast`, `forge`, `stacker`, `magnet` | the same |
| frames on the rail | 96, once round in twelve and a half minutes | 90, in ten |

A shaft goes down through the middle of it, round that run the galleries, and along those are the bays. There are two stairs with a door on every floor; one of them comes up in the watchman's hut in the yard. The municipal house has a
**cage** besides (`House::cage`, drawn by `bloom_godot/src/works_cage.rs`): it goes by itself, stops at every floor but the breaking deck for nine seconds, and waits for nobody. The doors behind the counters
are bolted: a bolt keeps people out and not in, so whoever has got behind them can open them (`only_looks_in`). But the gate of the yard has stood open since they lost the key, and at the back of it, through strips
of black rubber, one is in the hall over the shaft. In the black house there is no cage: one takes the stair, or the Line.

`pegs`, `store` and `yard` are in the plan as well, and are no machines: ninety-six pegs with a hand over them, the shop, and a heap.

**What the house is made of.** Each file does one thing, and they come in this order (`draw` in `civ/own/mill.rs`): `civ/own/mill/inside.rs` puts the racks down first, because whoever is in one is remembered by
its number; then come rock, foundry, floors, the street front (`civ/own/mill/street.rs`), stairs and shaft; `civ/own/mill/cut.rs` cuts a hole wherever one of the ways goes through a wall, and says what each way
hangs from; `civ/own/mill/decay.rs` goes over the whole of it with soot, rust and what shows through the plaster by now (the paintings for that are in `world/tex/soot.rs`); and last of all `civ/own/mill/lamps.rs`
hangs every light there is, out of one table in which each has a reason. Where spines and ribs have come through is worked out in `civ/own/mill/growth.rs`. What only stands there, a desk before every station, the frames
with the pegs, the shelves, is ordinary furniture (`world/goods/mill.rs`).

**Where everything is** is asked of one function, `layout` in `civ/own/mill/course.rs`: each machine in its bay, and for each way its course through the building. The simulation reckons with the length of those,
the picture draws them, the house cuts its holes for them. The rail and the rings of cups are drawn with a ruler (`civ/own/mill/rails.rs`); everything else was laid once by something that knows how to find its way
through a full building (`bloom_mill/src/lay.rs`) and is written down in `civ/own/mill/courses.txt`.

**For whoever walks about in it** there is `life/mill/house.rs`. Nobody finds the way from the street to the breaking deck by trying every square of a shaft, so it is looked for from landing to landing (`by_the_stairs`); nobody walks
through a machine, for what is solid of them lies on the ground as boxes (`set_up_the_machines`); and whoever has only come in to the counter has no key to the rest.

