# The two great works

**Code:** the plan: `bloom_mill/src/plan_great.rs`, its ways one by one in `bloom_mill/src/plan_great_ways.rs`, and what is made on which road in `bloom_mill/src/plan_great_roads.rs`. What moves
by the beat: `bloom_mill/src/gears.rs`, on the clock of `bloom_mill/src/pulse.rs`. What becomes of whom: `bloom_mill/src/works_great.rs`. What stands in a box until there is a machine for it:
`bloom_mill/src/plinth.rs`. A house of that size with nobody in it, to try things out: `bloom_mill/src/toy_great.rs` and `bloom_mill/examples/balance.rs`.
Where all of it stands: `civ/own/great.rs`, with `civ/own/great/numbers.rs`, `civ/own/great/rails.rs` and `civ/own/great/course.rs` beside it, and every way as points in `civ/own/great/ways.txt`.
What it is built of: `civ/own/great/hall.rs` (the hall with its two walls, and what hangs in it), `civ/own/great/back.rs` (the second house behind the boxes: alleys, towers, stairs), `civ/own/great/under.rs`,
`civ/own/great/roof.rs`, `civ/own/great/front.rs`, `civ/own/great/black.rs` (roof and front in Kurogane), `civ/own/great/rooms.rs` (racks, counters, desks), `civ/own/great/lamps.rs`, `civ/own/great/afar.rs` (what one
sees of it from the hills). How one gets about in it: `civ/own/great/walk.rs`.
Its two lines in the table of all buildings, and who has one: `civ/own/great/kinds.rs`. What has to hold of all that: `civ/own/great/tests.rs`.
Where a capital that stands already gets ground for one: `civ/moves.rs`.
How it looks: `rust/crates/bloom_godot/src/great.rs` (what is known of such a house), `rust/crates/bloom_godot/src/great_house.rs` (how that is put together out of all of the above), `rust/crates/bloom_godot/src/great_stroke.rs` (the moment in which its walls move, heard and felt),
`rust/crates/bloom_godot/src/great_shade.rs` (its great lamp), `rust/crates/bloom_mill/src/fall.rs` (when who falls), `Dusk` in `rust/crates/bloom_mill/src/hall.rs` (its light), `rust/crates/bloom_mill/src/coarse.rs` (what is seen of a
machine from afar). To try that in: `rust/crates/bloom_godot/src/mill_hall.rs`, `godot/scripts/studio_hall.gd`.
**Seen in the game:** one in each of the two metropolises. Every other town has a works as it always was, and that is on [its own page](scrap-works.md); read it first, for nearly
everything that is said there holds here as well.

## The idea

A town works is a shaft with a rail in it. A great works is **a pair of scales**. Down its left wall go those who have been given up, a storey and a box at every stroke; up its right wall comes what
has been made of them. Between the two walls there is air, seventy metres of it, with two wheels under the roof on which whoever waits goes round, a deck as narrow as a street over the middle, and
three fires at the bottom. Heads go down the one wall and up the other on a river of cups, through the shop window and through the street.

Three things are different from a town works, and the rest follows from them:

* **It goes by one clock.** A beat is 1.165 seconds, and whatever is heavy there falls on one (`Pulse`). A hundred and twenty-eight beats are a *stroke*, and with every stroke all that hangs on a wall
  goes on by one box, in the same moment: out to the edge, a breath in which nothing is done, seven metres in two beats, and in again.
* **Nothing is stored.** Nobody hangs on a peg and nobody stands on a shelf. Whoever waits goes round, and whatever has come off travels. So there is no heap in which something could be lost, and no
  corner in which somebody could be forgotten; there are only rings.
* **Nobody is called; they are asked.** In a town works somebody is bound for a station and goes there by the shortest way. Here everybody is asked at every switch by which way they go on (`Ask`), as
  things stand at that moment. That is why it does not matter if something is stopped: whoever comes to a switch is told of another way, or goes round once more.

It is the same clockwork, the same dockets and the same functions as in a town works. A plan that has wheels and walls in it has them in `Graph::gears`; where that is empty nothing of all this is ever
looked at, and a town works runs to the last bit as it did before there were any others.

## Which house is which

`plan::graph(n, ..)` hands out all four: 0 and 1 are the municipal town works and the black one, 2 stands in Meridian's metropolis and 3 in Kurogane's. `plan::look(n)` is how a house looks (0 or 1:
whoever has a table of two asks with that), `plan::is_great(n)` whether it is a great one. The two great plans are the same to the letter; only the ways are a little longer or shorter, because the black
house draws its storeys in under the overhang.

Who takes whose place when a town works is drawn anew as a great one stands in `HEIRS`: whoever is built into the `drain` of the old house runs `drain.a` in the new one. There is somebody for every
station of both, and a test counts them.

## Where it all is

The lot is ninety-two metres square, and the hall in it goes from the floor of the fires, forty-nine metres under the street, to the roof. One counts from three edges: metres from the left wall, metres from the
street, metres over the pavement (`numbers::at` makes of that a place in the house's own room). Both walls have boxes of eight metres by seven in them, columns A to G, A by the street; the rows go down
away from the street, the roads slant up towards it. The black house is the same with its upper storeys drawn in (`Great::inset`), and whatever else is different between the two stands in `Great`.

* **A machine stands** where `numbers::place` says. The walls take their stations from the plan (`LEFT`, `RIGHT`), so whoever moves one there has moved it here.
* **What is solid** gives `numbers::solids`: floors, piers, stairs, wells, whatever stands in the hall. Whoever draws the house asks there, and so does the test.
* **A way goes** through the points that stand under its name in `ways.txt`, and its ends are led to the mouths of the machines as they are (`rails::lies`): a frame that comes off a dock goes along it, round the
  corner and out to its gate, as in a town works. Where one goes straight up or down on it says `rails::falls`.
* **All together** is `course::lay`, in the same shape as the layout of a town works. `mill::layout(2)` and `mill::layout(3)` hand it out.

## The building

`great::draw(k, 2)` and `draw(k, 3)` draw it, and there is one drawing for both, not four: one says everything of the left wall, in metres from there (`Pen`), and draws the right one as in a mirror (`Pen::side`); in the black house
every storey stands further in by `Pen::inset`. Only the roof and the front are two (`roof.rs` and `front.rs`, `black.rs`). It goes in this order, and that matters: first whatever has a place for a head in it, because whoever is in a
rack is remembered by its number; rock everywhere; what lies under the floor; the second house; the hall; roof and front; the stairs, which go through floors that are there; what stands in the hall; then the holes for whatever goes
through a wall or a floor (`pierce`: where that takes away a floor on which people walk there is a grating in its place); then lamps and furniture.

From the street Meridian's is a pair of scales: its beam lies on the ridge and nods once in sixteen beats, its hand hangs before the round window, and from either end a rod goes down into a tower (`beam`, `rods` in `front.rs`). The
word over the long window is a row of holes with fire behind them. Kurogane's is a black slab with a slit in it, and behind the slit it burns from the plinth to the roof. Nothing on a roof there is pale: tar, cinders, soot (`tar`).

It is a kind of building of its own, `GREAT_WORKS` in Meridian and `GREAT_YARD` in Kurogane, and counts as a `RECYCLER` for everybody who asks what a house is good for (`kin`). `house_of` says which of the four houses a lot is. A
capital has it **in place of** the works that every town has, never beside it, and it chooses its ground before anybody else (`Planner::great_yard`, `civ/lately.rs`): it takes as much as fifteen houses, and so the two capitals are a
little larger than they were (`radius`, `civ/town.rs`). Nobody ever builds a second one.

A capital that was laid out before there were any gets ground for one afterwards (`moves::finds_ground`): farther out than anything else in town, on a larger sheet if it has to be, on nobody's lot, garden, road or landmark, and under
the number of the works that stood there until then, so that whoever has to do with that house has to do with it still. The street round it is joined to the others, and where the old one stood there is grass.

## How one gets about

There are four stairs, two to a wall: one at the back, one by the street, and all four go from the lowest floor to the street. From one wall to the other one gets on five floors only: through the front rooms, round under the
square or over the Knife Edge, over two bridges, and over the floor before the fires. Nobody finds that out by trying every square metre of eight storeys, and a path in this world is only looked for over a few thousand of them;
so whoever wants to get somewhere in there is told the landings they come by (`walk::route`, which `Society::by_the_stairs` hands on), and looks for a way only from one of those to the next. A test walks to every desk and says how
many places had to be tried at the most.

Whoever lays a belt anew should look at that test as well: a belt at the height of one's chest is a wall for whoever walks. Where one has to cross an alley it goes over people's heads, or it lies in the floor.

## Where everybody stands

Both walls are seven boxes wide, columns A to G from the street to the fires, and eight storeys high. An empty box is taken by its neighbour, which is larger than one, or by the room of a press, which is three storeys high. `.a`, `.b` are
several of the same make; whoever is built into one of a town works runs its heir here.

The left wall: down it go those who have been given up. Read it from the top, and from the left to the right.

| | A | B | C | D | E | F | G |
|---|---|---|---|---|---|---|---|
| **street** | `porter` | `magpie` | `rattle` | `locks` | `broker` | `receive` | `hang.a` |
| **-7** | `strip.a` | `strip.b` | `sorter.a` | `sorter.b` | `interview.a` | `interview.b` | `hang.c` |
| **-14** | `undoer.a` | `undoer.b` | `undoer.c` | `pull` | `exam.b` |  |  |
| **-21** | `headline` | `header.a` | `header.b` | `header.c` | `header.d` | `copyist` |  |
| **-28** | `exam.a` | `wipe.a` | `drain.a` | `drain.b` | `drain.c` | `drain.d` | `quiet` |
| **-35** |  |  | `wipe.b` | `lamps.a` | `lamps.b` | `lamps.c` | `unwind.d` |
| **-42** |  |  | `scullery.a` | `scullery.b` | `unwind.a` | `unwind.b` | `unwind.c` |
| **-49** |  |  | `cuber.a` | `cuber.b` | `mangle` | `jaws` | `shredder` |

The right wall: up it comes what has been made of them. Read it from the bottom.

| | A | B | C | D | E | F | G |
|---|---|---|---|---|---|---|---|
| **street** | `graver.b` | `graver.a` | `round` | `proof.b` | `proof.a` |  | `crossing.d` |
| **-7** | `rasp.c` | `saddler.a` | `saddler.e` | `rasp.e` | `clasp.h` |  | `rebuild.a` |
| **-14** | `parlour` | `saddler.b` | `clasp.a` | `rasp.d` | `saddler.d` | `rasp.b` | `scullery.c` |
| **-21** | `saddler.c` | `graft.a` | `crossing.a` | `fitting` | `crossing.b` | `crossing.c` | `clasp.g` |
| **-28** | `graft.b` | `harp` | `clasp.c` | `last.b` | `last.d` | `rasp.a` | `clasp.f` |
| **-35** |  |  | `clasp.d` | `last.c` | `husk.b` | `last.a` | `clasp.e` |
| **-42** |  |  | `wipe.c` | `husk.d` | `husk.c` | `clasp.b` | `husk.a` |
| **-49** |  |  | `stand.1` | `stand.2` | `stand.3` | `stand.4` | `stand.5` |

Nowhere on the walls: the scales `weigh.a` (for whoever is brought by the door) and `weigh.b` (in the lane, for the lorries), `hang.b`, `pickup`, `store`, `tally` at the street; `gills` under the square; the three ushers on the Knife Edge;
`hat` on the roof; `points` on the mast, `regulator` in the window; `matron.a`, `matron.b`, `tailor` and `tuner` on rails of their own; `control` in the cabin; `hopper.a` and `hopper.b` in the second house, over the presses' oil; and on
the floor `press.w` and `press.e` (Monday and Tuesday), `book`, `forge.a`, `forge.b`, `magnet`, the two `ladle` and the two `cast`, `furnace.a`, `furnace.b`, `old` between them, and `two` in a corner by itself. `lane`, `lorry`, `tank` and `lock`
are only places.

## Who goes where

| on the zinc | from Auntie on | an hour |
|---|---|---|
| A with care, B fast, and trunks (X) | `rise`, a wheel, a pier, down one of the four rows, and into the teeth or by the door of the fire | 71 |
| C pressed, and whoever is too large for the machines on the wall | the small wheel, `drop`, the ring of the floor, one of the presses | 18 |
| D fire | the small wheel, `skip` out through the roof, the hat, and down the old lady's throat | 5 |
| W whole | the bath under the square, the express, `hang.b`, the Store | 4 |
| M made into something | over the Knife Edge: out of the frame, on to a table for two; down the shaft; up one of the seven roads; the proving floor; the little doors of Pickup | 29 |

Before that everybody hangs on the ring of -7: once round under the square in their own coat, then coat and shoes, then Auntie, and more than every second is asked something as well. About 120 hang
there at any moment, 145 at the most; there are 160 frames and 48 tables, and never one more.

**A row** is four or five machines one below the other, each a column further from the street than the last: limbs, neck, veins, light, wire. **A road** is the same on the other side, upwards: it is a
workshop, and what is made on it says which of its machines have something to do (`Made::stops`). Where there is nothing to be done the table stands there for the stroke all the same, and the machine
looks at it.

**What comes off goes straight on.** Heads into a cup and on to the river: past everybody who wants to look at them, over the three fires, up the other wall, where a road takes one if somebody is wanted
for a table at which nobody sits yet; the third time round they go by the slot. Good arms hold on to a rope and come over the hall by it, to whoever needs a hand. Everything else goes down the slide, is
washed, and is worth something or goes into the crop.

**What nobody buys** goes round again: at four o'clock whatever stands in the window and has not been sold goes back on a table (`four_o_clock`). Whoever is in the brass is told back out of it, and
whoever has kept her own head goes over the Edge once more and up another road. How often, is a number on the board of the house (`Board::anew`).

## The seven roads

Each begins at the fires and goes up a storey and one box nearer to the street with every stroke, and each is a workshop that looks like no other. A table for two stops in every box that has anything to do for what is being made, and is let by at the others.

| road | its boxes, from the bottom up | what is made there, an hour |
|---|---|---|
| 1, the Kennels | Backs (`husk.a`), Flanks (`last.a`), Blanks (`last.d`), The Fitting Room (`fitting`), Lids (`clasp.a`), Baskets (`saddler.a`) | hound 4, burden 3, scout 2, orderly 2, post 1 |
| 2, the Plate Room | Handles (`clasp.b`), Plates (`husk.b`), The Lasts (`last.b`), Eyes Behind (`crossing.a`), Seams (`saddler.b`), Gloss (`rasp.c`) | shellback 8, brolly 7, hindsight 3 |
| 3, the Parlour | Shoulders (`husk.c`), Little Roofs (`last.c`), Bolts (`clasp.c`), The Pots (`graft.a`), The Show House (`parlour`) | doorward 4, nightwatch 3, journeyman 2, wireless 3 |
| 4, the Mews | Spines (`husk.d`), Folded Hands (`clasp.d`), The Harp (`harp`), Saddles (`saddler.c`) | roadster 6, backbone 8 |
| 5, the Proof House | Grips (`clasp.e`), Triggers (`rasp.a`), Sights (`crossing.b`), The Governor (`rasp.d`), Oil and Cell (`saddler.e`) | sidearm 6, longeye 2, helve 8 |
| 6, the Lamp Room | Shelter (`clasp.f`), The Crossing (`crossing.c`), Cases (`saddler.d`), Glass (`rasp.e`) | lantern 5, lodestar 3, valuer 2 |
| 7, the Glovers | Handshake (`clasp.g`), The File (`rasp.b`), Thimbles (`clasp.h`) | latchkey 7, stitch 5, stick 6 |

What each of them asks of every box stands in `MADE` (`plan_great_roads.rs`): one option for every stop, or none; which places of the proving floor it goes to; whether somebody's head or their glass goes into it.

## The ways

Five hundred, by what goes along them:

| | how many | metres | |
|---|---|---|---|
| Belt | 82 | 1,132 | limbs, plates, what is made of them |
| Chute | 34 | 448 | the same, downwards |
| Cups | 80 | 1,293 | heads: the river, and what leads to it and away from it |
| Drop | 37 | 507 | the rows and the piers: they go with the left wall |
| Drop | 40 | 671 | the roads: they go with the right wall |
| Lift | 18 | 219 | the same, upwards |
| Lift | 4 | 17 | on the Knife Edge, up and down |
| Lift | 3 | 21 | under it, down the shaft |
| Line | 2 | 237 | hands and washing on a line |
| Pipe | 3 | 203 | cells and coils, through a tube |
| Plate | 8 | 89 | whoever stands on their own feet, and is taken along |
| Rail | 33 | 173 | the switches and crossings that both have in common |
| Rail | 115 | 1,433 | people in frames |
| Rail | 35 | 173 | tables for two |
| Wire | 6 | 193 | coats, tickets, what somebody had with them |

## The stroke

| beat | |
|---|---|
| -8 | the gates shut: where somebody will fall or rise through a track nobody goes past any more |
| -4 | a bell |
| 0 to 8 | on the left out of the box, along the slab, to the edge; on the right with the last four of them, for a table has less far to go |
| 8 to 12 | they hang there, on both walls, and nothing is done |
| 12 to 14 | seven metres: six falling, and the last on the brake; opposite the tables rise in the same two beats |
| 14 to 22 | in, to the next machine. The tables are at their gates on beat 16, and come in with the first eight beats of what is done there |
| 24 | the gates open; everybody hangs, sits or stands where they are to be worked on |

`along` says where somebody is at which beat; `March` how a wall stands (its last stroke, its next one, whether the bell has gone, whether somebody has stopped it); `Flow::waits_for` what it is waiting
for if it does not go. Row 4 goes at every second stroke, and a road on which something goes that has been ordered every 96 beats instead of 128, so that it climbs out of step with everything else.
Between two strokes of the same wall there are never fewer than ninety-six (`QUICK`): whoever has fallen out of step comes back into it with the stroke after the next.

**Whoever wants something on the beat** asks `m.works.flow.pulse` for the beat, and `m.works.flow.gangs` for the walls; `Gears::gang("road3")` is the number of one, and `Gears::stands_in` says to which
of them a station belongs. How long a job takes there is `Works::slow`: off the walls it keeps to the beat, in them it is drawn out so that it is over when the stroke comes, and on -21 what is the
moment of it on both walls falls on the sixty-fourth beat.

## The rules

They stand at the head of `works_great.rs`, each as a sentence, and with all of them nothing has ever locked. Most of them were learnt from a lock, so whoever takes one out should run `balance holds`
first. The four that matter most:

* **The limit of a ring holds for whoever is new.** Whoever comes back to it out of one of its own machines is always let on, and nobody ever stands at one of its switches: whoever finds their way off
  full goes round once more. And every ring has a way out that is always open.
* **Whoever has been come for gets down in the next box.** Nobody is turned round in a fall. Out of a row they step down on to the gallery, on their way to the tables they go up with the frame and over the deck to
  the counter, and a head is lifted out of the river as it rides past there. What sits at a table already goes on being made.
* **Empty frames and empty tables are called, not sent.** Those that nobody has called hang behind the cloakroom like coats, or stand behind the little doors.
* **Before every gate there is room for whoever comes off the wall behind it.** One place there is never taken by anybody else (`Gears`, `theirs`), or a road could not move because of the people it has
  let through itself.

## What is seen of it

Nothing hides anything in there, so everything has to be cheap from afar, and every light has to have a reason.

**Which house it is.** `great::black` is what a house looks like, `great::is` whether it is a great one. Whoever makes a lamp, a rail or a machine for it asks for the first; only the names of models have the whole number.

**Who knows it.** Whatever draws a works asks the tables of the town houses (`civ/own/mill/numbers.rs`). Of a great one somebody says it all at once, `great::tells`: what stands in it, its
ways, where it is solid, its lamps, what it is to the air, which fire burns behind which door, and where its great lamp hangs. From then on `works.rs`, `works_ways.rs`,
`mill_lamps.rs` and `mill_air.rs` go by that.

**How far one sees** is a matter of the house as well (`Sight`): in a town machines are drawn to 62 metres, in a great hall to its end.

**Who hangs there.** In a town whoever hangs in the works has a doll first, and is one of a dozen only when they are far off ([speed](speed.md)). Here there are a hundred and fifty, and one comes near to three. So whoever is
far off gets none: the tailor has made what they are made of, and how they hang in the frame is worked out once, by the same body in the same way, on the thread on which the dozens are put together
(`rust/crates/bloom_godot/src/great_far.rs`). Who comes
near has a doll in the next picture. Four of them are asked for in one picture, and a dozen are those who hang nearest to one another: neighbours on a rail stay neighbours.

At every hook there is a small lamp, before and over the head of whoever hangs there: from far off it is a point of light with a face under it, and lights nothing else (`Floor::hooked` in `mill.rs`, `godot/shaders/mill.gdshaderinc`);
from near by it is a lamp. While somebody goes with a wall it burns brighter than ever: so a row that comes down is a string of faces, and from the other side of the hall the one thing there that moves.

**Who sits at a table.** Four dozen tables for two (`station/cradle.rs`) go on the same rails as the frames, each under a trolley of its own (`Ways::sits` in `works_ways.rs`): on the chair what she was, and she herself in the
cup opposite, looking at that. Along the right wall a table always stands as it does in the boxes, with its side to the hall; everywhere else its street end goes first.

**The left wall is warm and the right one cold.** Over the boxes on the left hang lamps that burn amber, on the right such as burn white, in either house; only where somebody is taken apart it is as light as day on both
sides. In the hall one sees them from the one end to the other, and the engine has not got as many lamps as that: so each of them is besides a block that is nothing but light (`LAMPLIGHT`, `LIMELIGHT`), which floods its box
and costs nothing in a picture.

**Distance ends in black.** The smoke in there is seen only where a lamp or a fire stands in it; between two lights it is dark (`Dusk::MERIDIAN`, `Dusk::KUROGANE`: `haze` and `column` are a tenth of what they are in a town).

**The stroke.** `fall.rs` has it in beats of the house (`rust/crates/bloom_mill/src/pulse.rs`): a bell at -4; out to the edge by 8; there they hang until 12, and nothing is done; at 14 they are all home, seven
metres lower, with one knock; in by 22. Nobody asks how fast somebody falls, only where they are (`Leg::along`): so none of them comes home a hair later than the next.
What it is like (`great_stroke.rs`): in the four beats before it the whole house holds its breath, and with the knock the lamps over their boxes go out and come up again one by one.
Every wall goes by itself: `Look::walls` says with which beat each of them has set out last, so one that is late is heard when it moves, and not when it ought to have. A road of tables is a small thing beside a row of people:
its lamps hardly sink, and it comes home with a click.

**Eight fires** in place of four, two of which are carried about (`Air::carries`): a ladle that goes over the hall lights storey after storey, and burns over its lip as high as somebody. The shaders take the second four only where there are any
(`hearth_far_too` in `godot/shaders/hearth.gdshaderinc`). Half way up hangs a bank of smoke (`works_bank`), lit from underneath.

**What is in the air.** Some hundreds of embers go up through all of the hall, and nobody flies them: where one is follows from its number and the clock (`godot/shaders/mill_embers.gdshader`). Light comes in
slanting through the windows, as the sun stands, with the bars of the panes in it (`mill_shaft.gdshader`, `Works::rays`), and whoever goes by in a frame cuts it. Fires of which there is much have tongues as high as
somebody (`Stuff::Blaze` in `rust/crates/bloom_mill/src/fly.rs`). The iron of the floor is wet, and whatever burns stands in it upside down (`godot/shaders/voxel_solid.gdshaderinc`). And when something very heavy
comes down, every ember in the hall jumps and the lamps give way for a moment (`Air::blow`).

**The great shadow** (`great_shade.rs`) is one lamp with a shadow picture of its own. It hangs behind the wheels, and whoever goes by before it goes by on the bare wall too, as high as a house. When the furnace is
tapped it goes on in her mouth instead. The street does not see into the hall, and from there it is not even loaded: the window is told where sixteen of those are who hang on the wheels, and draws them itself
(`rust/crates/bloom_godot/src/great_window.rs`, `godot/shaders/great_window.gdshader`).

**The house breathes.** Its blowers go on the beat, and all fires with them (`Hearth::blown` in `hall.rs`): with every beat a push, so that one knows even in the farthest box which beat it is.

**Without current** (`Look::power` nought) the bells over the hall die one after another, from the street to the fires, one in every bar; what is left is the fire, and the eyes of whoever hangs there. When it comes
back they come up again the other way round (`Walls::dark` in `great_stroke.rs`).

**In a glass case** stands one of the machines once more, a twentieth as large (`Great::cases`, `Floor::twin` in `mill.rs`). It reads the numbers of the great one, and so does in the same moment what that one does,
with the same person in it; it is not worked out, and costs one thing more to draw.

**To look at it:** `tools/shot.sh /abs/out.png 1280x720 -- mode=hall house=great2 at=v3` puts the house of Meridian into a meadow (`great3` is Kurogane's), with everything that goes on in it, and looks at it from one of the
great views (`v3` to `v13` in `godot/scripts/studio_hall.gd`); `house=meridian` is a hall of the same size with old machines in it and one row that falls, to try things in (`mill_hall.rs`). `beats=-4,6,11,12.6,13.3,14.1` shows the
stroke beat by beat; `out=112` takes the current from all of that hall with that beat; `cost=1` says what a picture costs; `live=` and a folder keeps it open (`godot/scripts/studio_live.gd`).

## Adding to it

**Something that can be made.** Its line in `MADE`: on which road, what is asked of each box, what of the proving floor, how many an hour, and where somebody is in it afterwards (`Within`). What it asks
for has to be an option of the machine that stands there; a test looks.

**A machine.** Its make in `station::ALL`, as [everywhere](machines-that-move.md). As long as there is none, `plinth.rs` puts a plinth in the box that takes as long and says the same `Deed::Serve` at the same
moment; a make with that `id` takes its place by itself, and its line in `plinth.rs` can go. On the right wall the job is told in `Job::kind` what is being made and in `Job::place` at which stop of its way it
is, counted from one over the boxes and then on over the proving floor; and it says that number back with `Deed::Serve(place)` when the thing is so far.

**A way.** Its line in `plan_great_ways.rs`; and in `works_great.rs`, by the name of the switch at which it begins, who goes by it. A switch with more than one way on at which nobody says anything keeps
whoever comes there for ever.

## Do not

* **Do not wait in a through way.** Whoever waits has to have a place of their own to do it in: off the ring, off the shaft, off the deck. The four innocent waits in a circle by which the house once
  stood for good were each of them reasonable.
* **Do not let a wall wait for something that may never come.** A box in which nothing can be done lets whoever is in it by (`BY`).
* **Do not reckon the beat with `%`.** Somebody may turn the wheel, and then a beat is longer than it was.
* **Do not ask `house == 1`.** The black great house is 3, and would come out brown. A test compares their colours (`hall.rs`).
* **Do not give somebody who falls a speed of their own**, or a spring at the end. One of them would come home late, and it would be a row of lifts.
* **Do not put a second lamp with a long shadow into the hall.** The picture of the shadows has one large tile, and the great shadow has it.

## Tests

`cargo test -p bloom_mill --lib great`, in `works_great.rs`:

* `both_plans_hold`, `every_station_has_an_heir`, `every_road_asks_for_what_there_is`: the plan itself.
* `in_one_piece_or_in_twentieths`: it does not matter whether anybody looks.
* `an_hour_brings_what_was_reckoned`: how many are hung up, hang there, and what is made of them.
* `a_row_moves_as_one_or_not_at_all`, `the_brake_holds_the_walls_and_nothing_else`: the stroke.
* `what_was_held_for_two_hours_comes_right_again`, `the_lid_of_the_scales_is_shut_in_time`, `whoever_is_carried_off_leaves_an_empty_frame_or_table`: what becomes of it when somebody meddles.
* `whatever_is_ordered_goes_first`.

`cargo test -p bloom_core great`:

* `nothing_runs_into_anything`: every frame, table, cup, belt and chute along the whole of its way, against every machine, every wall and stair, and every other way; what may touch stands in three short lists
  there, each line with its reason.
* `nobody_touches_anybody_in_a_stroke`: all that hangs on both walls, at every eighth of a beat.
* `everything_has_its_place`, `every_way_is_written_down`, `whoever_goes_with_a_wall_falls_seven_metres`.
* The house as it is built: `everything_is_open_that_goes_by`, `every_machine_stands_on_a_floor_and_in_no_wall`, `whatever_stands_about_is_in_nobodys_way`, `one_gets_to_every_desk_on_foot_and_knows_the_way`. (And
  `FLOOR=-49 cargo test -p bloom_core a_plan_of_a_floor -- --ignored --nocapture` draws where one can stand on a floor, and what is in one's way there.)

And by the hour, with the real machines or without: `cargo run --profile quick -p bloom_mill --example balance -- hours 2 1 60 8` (sixty houses, eight hours each), `hands` (the same, and every ten minutes
somebody stops something), `holds 3` (every single station, row, road and way, and some of them together, held for two hours), `walls 2 1` (beat by beat, and what a wall waits for).

`cargo test -p bloom_mill -- fall:: hall:: coarse::`: a storey in two beats, all at once; the great houses have the colours of their people; from afar a machine is a fraction of itself, and its rails are still there; the fires go on the beat.
`cargo test -p bloom_godot great`: every machine has its turn, and never more than fourteen in one picture; the dark comes
down the hall from the street; a road by itself is a small thing; whoever goes by on the window is larger the nearer they are to the lamp; the great lamp is in one place at a time.
