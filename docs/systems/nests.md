# Nests

**Code:** the house, `rust/crates/bloom_core/src/civ/own/nest.rs` with `civ/own/nest/numbers.rs` (where everything is), `civ/own/nest/walk.rs` (how one gets
about in it), `civ/own/nest/yard.rs` (what stands over the ground), `civ/own/nest/under.rs` (the stoke and the combs), `civ/own/nest/site.rs` (where one comes down),
`civ/own/nest/faults.rs` (what is wrong with the drawing, if something is); what it is lined with, `world/tex/nest.rs`; its furniture,
`world/goods/nest.rs`. What goes on in it, `life/nest/mod.rs`, `life/nest/clock.rs` (one moment after the other), `life/nest/held.rs` (where somebody is in it and how
that has them), `life/nest/found.rs` (how it comes to be there, and whom it has by then), `life/nest/ground.rs` (what one cannot walk through), `life/nest/touch.rs` (what one's
own hands can do), `life/nest/desk.rs` (what can be set), `life/nest/craft.rs` (what they came in), `life/nest/hunt.rs` (whoever has no number there), `life/nest/unseen.rs` (creative mode: nobody is there), `life/nest/look.rs` (what whoever
draws it is told), `life/nest/toil.rs` (what whoever is under a helmet carries, and where to), `life/nest/gallery.rs` (the display stands up in the loft), `life/nest/game.rs` (what they play), `life/nest/words.rs` (what is said). What hangs over the altar is modelled in Blender,
`tools/blender/nest.py`. Who lives there: [cuckoos](cuckoos.md). The machines: [nest machines](nest-machines.md).
**Seen in the game:** a horned head on the map, violet, always there, whether one has been near it or not. One walks there. F6, *Cuckoos and
nests*, lets one come down near a town and shows what goes on in each.

## The idea

They came from somewhere else, and what they are here for is people. They want **lines**: what goes from a mother to her daughter and has never been
broken (`Genome::mt`). A line ends in a son, so whom they carry off is women; of a man they have a use for the face, and that they can copy without
taking him along ([cuckoos](cuckoos.md)). Whoever has been read, and is not wanted for that any more, is put to work, for a nest has no fire in it, no
wheel and no coal. It is warm because of the people in its walls, it is light where they look, it is aired by their breathing, it counts with their
heads, and everything in it goes by somebody's heart.

It is a factory, and one that has not been thought up for show: what there is too little of makes everything slower, so that is made next.

## Where one is

`Society::the_nests_come` gives each world none to three of them. Each comes down near a town, **just out of sight of it**, on dry and level ground
(`site::look_for`). Nobody has told it which town that is ([sorties](cuckoos.md#how-they-get-their-people)). Everybody has it on their map from the
first day (`Ken::Told`), under a sign of its own; one cannot travel there before one has been there. A world from before there were nests gets
its own when it is opened.

## What there is of it

| | |
|---|---|
| The yard | A ring of tusks with skin between them, a gate, two rows of cages, four huts, the round place where the craft lies. In the cages: whoever has just come, with what they had on, and nothing else. |
| The head | As high as a house, with horns. One goes in by the mouth. |
| Receiving | The scales, and the table where everything is taken off somebody that they have with them. |
| The hall | Two rows of long tables under the thing that hangs out of the roof; those along the walls, with their mouths open; the pool; the heart on its steps at the end, and over it, out of the wall, the thing they look up at. Its head turns to whoever is in the hall. |
| Ten bays | A machine in each, with an arch to the hall, and a way along behind them. |
| The lofts | Over the bays: niches they sleep in, the coffers, the vessels, the faces, the book of lines, the table with the country on it, the room where they look at some of them, and the one where they play with others. |
| The stoke | The great duct, the furnace it runs to, the wall of warm bricks, and those who breathe for the bellows. |
| The combs | Four walls of cells, five high, one to a cell, lying down. |

There is room for close to six hundred. A fifth to two fifths of that is full when anybody first hears of it (`whom_it_holds`): most of them from far
away, each with people somewhere who miss them, and a few from the next town, whose names stand on its board.

## How it goes on

`Nest::step` is all of it, for the nest one stands in (four times a second) and for one three countries away (every twelve seconds, in steps of
four). Nothing is on a timetable.

| | |
|---|---|
| `runs` | One machine: whoever comes by on the rail and is meant for it is in it; it closes, it opens, and whoever is to carry them off is called. |
| `sends`, `carries` | Bearers, and the crane over the combs: whoever has nothing to carry takes up what has been called for longest. |
| `serves` | Those who have been made into something do what that is for, and wear out. What there is of air, heat, light and counting is `Stock`. |
| `toils` | Whoever has a helmet on goes about the house (`life/nest/toil.rs`): to the racks for rings, bells, crowns and cord, and with those to whichever machine has run out of them (`Bench::parts`: with nothing left it only creeps); with husks to the fire; with stones up into the store. The craft burns those (`FLIGHT`), so whoever empties their coffers keeps it on the ground. |
| `plates_turn` | Their gallery (`life/nest/gallery.rs`). The plates in it are [display stands](display-stand.md) like one's own, let into the floor, each set otherwise (`Nest::plates`), and they open the same page with the same dials. Whoever comes there to look has a taste of its own (`tastes`) and now and then turns something nearer to it; whoever hangs there feels that, whoever does it. One can let her down there, but the plate takes nobody whom the house has not brought. |
| `plays` | When at least two of them are up in the loft with nothing to do, they take somebody who has been closed into a ball out of the bin and roll her from one to the other (`life/nest/game.rs`), and put her back when they have had enough, or when she is wanted. |
| `decides` | Every second and a half somebody is thought of: whoever is worn out is mended, what there is too little of is made, and nobody is taken out of anything there are too few of. |

**What one takes away is missed.** Without breath in the duct everything is slow; without a heart it all but stops; without anybody at the desk a machine
has two thirds of its pace; without somebody to lead them nobody leaves the cages, until a bearer is sent.

**Nobody dies of it.** Whoever wears out is undone and mended. (A line that ends in there is a line lost.)

**Everybody walks, and everybody uses the stairs.** `walk::route` knows the floors, the lanes round each machine, and what stands in the way (`walk::across`: machines, tables, lamps, the pool, the posts under the great duct). The way is looked for
once and remembered (`walk::laid`). `faults::carrying` goes every way that anybody is ever led, carried or walked by a helmet, and says where it runs into something; the tests ask it, and so does `cargo run --example nest -- 3`.

## Getting in, and getting somebody out

The house notices. `Stage::the_house_feels`: whoever has been made into a pillar feels every step on the **patterned plates** near her, hardly at
all on tiptoe, and not at all where the floor is only grown over; the carved ones along the walls look at what goes past them; and the cuckoos have
eyes and ears. What that comes to is how sure the house is that somebody is there, and where it thinks they are (`Sought`). From 0.55 on it sends two after
them, from 0.86 on whoever can be spared; and it forgets.

Whoever is caught and has a line is taken to a cage, and whoever has none is put out at the gate; what they had with them stays in the
coffers in the loft either way. That goes for the player too: one can tear oneself loose on the way (as from a hauler), and between the bars of a cage
an arm goes through, as long as nobody is looking.

**In creative mode (F4) the player is not there for them** (`life/nest/unseen.rs`): not seen, heard or felt by anybody from a nest, with whatever face on, at home or in a town; no pillar, no carved head and no machine of the Husbandry minds them either, whoever has them lets go at once, and whoever one talks to looks
straight through one. As long as it is the turn of one of them the player is taken out of what there is around it (`Stage::you_are_not_there`), so that whatever is added to what people do holds for that as well. Out of creative mode the same can be said of the nests alone, on F6 (*They take no notice of me*, `Stage::let_you_be`).

What only holds somebody can be undone with one's hands. What has closed round them cannot: they have to go back through the one machine that does it all
backwards (`Stage::is_to_be_undone`), which one can see to where they are, or from any desk; and be there when they come out of it. Whoever has been
got out comes along, along the walls and up the stairs. Over the hill they are free: home, to their own bed and their own trade if nobody has those,
and they tell people who it was. From then on that town is on its guard, and the nest finds that out (`Known`, its `heat`).

**Others do that as well.** Whoever misses somebody puts up a notice (`Task::Rescue`, `life/board.rs`), and says in it who has her as far as anybody can tell (`Society::who_has_them`: the machines, something with a man's face on, or nobody knows). Whoever is brave enough, or
fond enough of her, sets out. If that comes off she is at home again; whoever is found in there is kept, if she is somebody they keep, and is otherwise put out at the gate (`is_found_in_there`). And whoever tears somebody off a lead has the one to deal with who had the
other end of it in his hand (`has_an_empty_cord`).

What stands about in there is theirs: nobody they have, and nobody else who has got in, opens a box of theirs, reads in their book or sits down on a stool of theirs (`props::of_a_nest`). The player may, and it is noticed.

## Rules that are never bent

* `Society::has_a_line` is asked before anybody is taken: a woman, grown (eighteen and over), born, alive, **not expecting a child**, and not held by anything
  else. `may_be_held` is asked again by whatever takes hold of her.
* What is done to people in there is **work**, and never anything else. Whoever is in anything keeps on what they had on under everything
  else, and has a shift over that, high at the neck and down to the knee; no hold puts anybody's feet further apart than their shoulders.
* It is a place of horror and is told as one: by what they say, by what it is like, and by whoever is missing at home. Nothing in it is there to be enjoyed
  by anybody but those who live in it.

## Adding to it

The tests are in `civ/own/nest/tests.rs` (what the house is like) and `life/nest/tests.rs` (what goes on in it); what a player does there is tried in `godot/scripts/drill_nest.gd` (`drill=nest`).

* **A room, or something in one:** `civ/own/nest/numbers.rs` first, then the drawing; `cargo run --example nest -- 3` lists what stands in whose way, and the tests ask the
  same. If one is to walk there, a name in `civ/own/nest/walk.rs`; and if it stands on the floor, its box in `ground::still` or `walk::walls`, or people will be led through it.
* **Something they can be made into:** see [nest machines](nest-machines.md).
* **Something one can lay one's hand on:** a `Handle`, its box in `aim_nest`, its verbs, its label, and `with_nest`.

## Do not

* put anybody into a nest by writing `fast`: `is_brought_in` keeps what they had at home, for when they come back; and `is_out_of_there` gives it to them;
* ask where a cuckoo or a captive is by `Person::at`: ask `Society::whereabouts`, which goes by the stairs;
* give a nest a script. If something ought to happen, find out what would make them want it.
