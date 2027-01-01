# The scrap works

**Code:** who is in it, what is done to them, and what is written down about it: `life/mill/mod.rs` and the files beside it, which are listed at its head. The clockwork under
that, which knows nobody: `bloom_mill/src/plan.rs`, `bloom_mill/src/flow.rs`, `bloom_mill/src/works.rs`. The building: `civ/own/mill.rs`, and the folder that goes with it. The
picture: `bloom_godot/src/works.rs` and `bloom_godot/src/works_ways.rs`. The pages: whatever begins with *works_* in `godot/scripts/ui`. How a single machine is made is on
[another page](machines-that-move.md).
**Seen in the game:** one in every town and capital of Meridian and Kurogane. By day one sees the chimneys, by night the flares; on the map (M) it stands under *Places*. The
counters are upstairs. The rest goes down forty-seven metres.

## The idea

When nobody wants an android any more somebody brings it here, and is paid for it. What becomes of it then is not a scene, and nobody has written it down beforehand. There is a
house with rails, belts and forty machines in it, and everything that happens there follows from what hangs on the rail, which letter it has, and who has the lever.

Four things hold everywhere, and most of what is odd about the code follows from one of them.

* **Nobody in it is a prop.** Whoever hangs there is a `Person` with a name, somebody they belonged to, and a reason that somebody wrote down. An arm on a peg came off somebody,
  and it can be looked up whom. If they are fetched before it is too late, they are who they were, and have not forgotten it.
* **The clockwork knows nobody.** It moves *dockets*: plates of zinc with a number, a weight and a letter on them. Who wears one is known one floor up, in `life/mill`. So the
  clockwork is small, runs with whole numbers only, can be tried in a second without the game, and comes to the same end whether a day is reckoned in one piece or a twentieth of
  a second at a time.
* **What a machine does with somebody is written once and read twice.** The simulation writes a score when a job begins, and does what stands in it at the second at which it
  stands there. The picture writes the same score from the same few numbers. When the arm is off in the books it is in the gripper.
* **It goes on when nobody looks.** The works one stands in is run at every step, all the others when two of the world's minutes have come together, by the same function. What is
  different is only how busy a house is: where the player has been within the last half hour it is at full stretch, where they have been in the last three days the carts come as
  to a great house, and everywhere else it is on short time.

It is grim, and it is meant to be. It is lewd: undressed for anybody to look at, nobody in it is under age, and nobody who
is under age gets past the door, to look, to fetch somebody or with a note (`is_let_in`). These are robots so go ALL OUT as the scrapworks owners are sadistic robophiles.

## The two houses

They are the same works in two shapes. `bloom_mill/src/plan.rs` says what stands on which floor, `civ/own/mill/numbers.rs` where exactly.

| | Meridian: the municipal one | Kurogane: the black one |
|---|---|---|
| on the lot | 33 by 37 metres, black brick, a round window full of fire in the gable | 27 by 33, a black slab with a slit of fire in it, and a chest that bulges out over the street |
| in the street | the Intake with the scales (`weigh`), the Store (`store`), the yard (`yard`), an office over them | the same, wall to wall |
| in the hall behind the counters | the row: `porter`, `magpie`, `rattle`, `locks`, `broker`, round the mouth of the shaft | the same, and closer together |
| -7 Receiving | `receive`, `hang`, `strip`, `sorter`, `gills`; a room with lockers; `interview`, `tally` | `receive`, `hang`, `strip`, `sorter`, `gills`, `tally` |
| -14 Taking apart | `pull`, `header`, `drain`, `lamps`, `unwind`; where the staff mend one another; `undoer.a`, `undoer.b` | `header`, `drain`, `lamps`, `unwind`, `undoer.a`, `pull` |
| -21 Heads | `headline`, `exam`, `wipe`, `quiet`, `vault` | the same; the comb and the Nurse share a bay |
| -28 Making | `scullery`, `pegs`, `rebuild`, `graft`, `copyist`, `hopper` | `interview`, `rebuild`, `graft`, `copyist`, `pegs`, `scullery` |
| -35 the Crop | | `hopper` |
| the breaking deck, hung in the foundry | -40: `book`, `mangle`, `cuber`, `shredder`, `jaws` | -41: `mangle`, `jaws`, `cuber`, `shredder`; there is no book |
| -47 the foundry | `furnace`, `ladle`, `cast`, `forge`, `stacker`, `magnet` | the same |
| frames on the rail | 96, once round in twelve and a half minutes | 90, in ten |

A shaft goes down through the middle of it, round that run the galleries, and along those are the bays. There are two stairs with a door on every floor; one of them comes up in
the watchman's hut in the yard. The municipal house has a **cage** besides (`House::cage`, drawn by `bloom_godot/src/works_cage.rs`): it goes by itself, stops at every floor but
the breaking deck for nine seconds, and waits for nobody. The doors behind the counters are bolted: a bolt keeps people out and not in, so whoever has got behind them can open
them (`only_looks_in`). But the gate of the yard has stood open since they lost the key, and at the back of it, through strips of black rubber, one is in the hall over the shaft.
In the black house there is no cage: one takes the stair, or the Line.

`pegs`, `store` and `yard` are in the plan as well, and are no machines: ninety-six pegs with a hand over them, the shop, and a heap.

**What the house is made of.** Each file does one thing, and they come in this order (`draw` in `civ/own/mill.rs`): `civ/own/mill/inside.rs` puts the racks down first, because
whoever is in one is remembered by its number; then come rock, foundry, floors, the street front (`civ/own/mill/street.rs`), stairs and shaft; `civ/own/mill/cut.rs` cuts a hole
wherever one of the ways goes through a wall, and says what each way hangs from; `civ/own/mill/decay.rs` goes over the whole of it with soot, rust and what shows through the
plaster by now (the paintings for that are in `world/tex/soot.rs`); and last of all `civ/own/mill/lamps.rs` hangs every light there is, out of one table in which each has a
reason. Where spines and ribs have come through is worked out in `civ/own/mill/growth.rs`. What only stands there, a desk before every station, the frames with the pegs, the
shelves, is ordinary furniture (`world/goods/mill.rs`).

**What the town has put over it.** In a world where [houses have designs](designs-of-houses.md), the works in an ordinary town is clad on the outside as the street is: brick and
stone in Meridian, panels and a strip of light in Kurogane (`civ/own/mill/clad.rs`). It is a sheet against the wall and no more. Not a rack, a bench or a door is anywhere else for it, and a
test holds it to that. The two great ones are never clad.

**Where everything is** is asked of one function, `layout` in `civ/own/mill/course.rs`: each machine in its bay, and for each way its course through the building. The simulation
reckons with the length of those, the picture draws them, the house cuts its holes for them. The rail and the rings of cups are drawn with a ruler (`civ/own/mill/rails.rs`);
everything else was laid once by something that knows how to find its way through a full building (`bloom_mill/src/lay.rs`) and is written down in `civ/own/mill/courses.txt`.

**For whoever walks about in it** there is `life/mill/house.rs`. Nobody finds the way from the street to the breaking deck by trying every square of a shaft, so it is looked for
from landing to landing (`by_the_stairs`); nobody walks through a machine, for what is solid of them lies on the ground as boxes (`set_up_the_machines`); and whoever has only
come in to the counter has no key to the rest.

## Who comes in, and where they come out again

**In.** Whoever is brought over the counter waits in the hall until the scales are free (`sent_to_the_yard`, `stands_in_the_hall`), is weighed, gets a number and a page, and goes
out through the back wall on a plate: along the row, where everything is taken off them that they have with them, and then down through the floor. A town alone would be eaten in a month, so there is also the cart, all day (`the_cart_comes`): scrap by the hundredweight goes down the
mouth in the yard into the crop, trunks that are nobody's are hung up like anybody else, and now and then somebody comes with them. When the house runs low while somebody looks a
lorry stands in the yard (`a_lorry_comes`): some of those on it have come from another works that has no time for them (`is_sent_on`), and have been through their pockets
already.

**The row behind the Intake.** Behind the wall there is no floor. A slot runs out over the shaft on a backbone of iron, and in it stand round plates no larger than a tray, and on each of
them somebody, with their bag and their hat, one behind the other. From there they can see what is done to the one in front. Four machines take off them whatever they have with them, each
its own sort (`ROW` in `bloom_mill/src/works.rs`), and behind the last of them they have two hands and nothing in them. Nothing that they wear is touched: hat, coat and shoes come off a
floor further down, in `strip`.

| | what it finds | where that was |
|---|---|---|
| `porter` | whatever they are holding, and the bag with everything in it | in their hands, over their shoulder |
| `magpie` | whatever shines, and the money | in their pockets, where it sees it through the cloth |
| `rattle` | whatever is small and loose | in the other pockets, until it lets go |
| `locks` | whatever nobody was to know of | behind a hatch in a shoulder, a forearm, a shin; in a lining; in a fist |

Where somebody has a thing follows from what it is and from who they are (`kept_in` in `life/mill/belongings.rs`): whoever is afraid, or sly, or has one thing that matters has more of it
behind a hatch. And a thing is itself all the way. The hammer that was in the bag is in the glove of the machine, lies on the belt as large as it is, with their number on it, and can be
taken off there like anything on a belt. It is theirs up to the second in which it is taken (`is_taken_off`), so whoever is let loose before that has it still.

The belt runs along behind the four, and ends before a fifth, who is a head behind a grille and says what it is worth (`is_bound_for`):

| | |
|---|---|
| up on a wire, into the Store | whatever somebody would give something for. It hangs there under their number, and anybody can buy it |
| the money box | money. It is in the till from then on, and on their page how much it was |
| the stove | letters, once he has read them; and what is dear to somebody and worth nothing |
| the crate | everything of whoever is kept for an owner (K), or has been paid for upstairs |
| a shelf | now and then something that one of the staff has taken a liking to. It is not written down |
| a flap in the floor | crusts, rags, and what is of no use to anybody |
| up on another wire, to the scales | somebody. A head that was in a bag gets a number of its own, and is weighed like anybody who comes |

Whoever cannot stand does not go through it, nor does a head or a limb by itself: they sink through the floor with the plate, as everybody does behind the row. Whoever is to be fetched goes
past the four without being touched, and gets back whatever is there still: off the belt, out of the crate, out of the Store, out of the till (`has_it_back`).

*What they do about it* (`life/mill/row.rs`). For half a minute each of them is next, and knows it, and does one thing about the one thing they mind most (`Parting`): begs for it, shuts a
hand on it, gives it to whoever stands behind them, throws it down the shaft so that nobody has it, says who gave it to them, or says nothing. Whoever has seen how it goes holds the rest out,
or hides it better. What went is in them afterwards (`Inside::lost`), and stays there if they get out (`Marks::pocket`): weeks later a hand goes to a pocket. If somebody has looked for the
thing upstairs, and has bought it, and puts it into their hand, that is over.

**The letter.** On the first floor down they are hung up, hat, coat and shoes are taken off them, and Auntie looks at them. She says a letter (`which_letter`: what they would fetch, what
somebody has ordered, what has been ticked and paid for upstairs, how far behind the shift is, and which bays stand about). It is written on the docket, and from then on the
house goes by that and never by the face.

| | what it means | where that leads |
|---|---|---|
| A | apart, with care | `undoer`, `header`, `drain`, `lamps` (six in ten), `unwind` |
| B | apart, fast | `pull`, `header`, `drain`, `unwind`; one in five goes to the deck as they are |
| C | into the cube | some to the `drain` first, one in four to the `mangle`, the rest to the `cuber`; while somebody looks half of them lose their arms and legs before that, for those are worth more than what they weigh |
| D | into the fire | `furnace` |
| H | the head is wanted | `header` first, and then like an A |
| S | for the staff | `interview`, `rebuild`: they are offered a post |
| K | kept for an owner | nowhere. They go round and round, for as long as has been paid for |
| X | a load, or nobody's | wherever such things end |
| W | to be sold whole | `gills`, to be polished, `hang`, and up to the Store |

What comes next is worked out anew each time out of the docket (`next_for`, `course` and `ends` in `bloom_mill/src/works.rs`), so it does not matter what has happened in between:
somebody who has lost an arm on the way is somebody with one arm.

```
somebody     the street door > weigh > porter > magpie > rattle > locks > receive > hang > THE LINE > strip > sorter: the letter > THE LINE >
                                                                                        gills, if they are filthy; interview, one in three
               A, H   undoer > header > drain > lamps > unwind      a good trunk > pegs; one that is no good, and whoever is still on theirs:
               B      pull   > header > drain > unwind              jaws, shredder, hopper, cuber
               C      (drain) > cuber, or mangle > stacker
               D      in.furnace, the hoist over the pit > furnace
               S      interview > rebuild > a post in the house
               W      gills > hang > hang.store > Store
               K      THE LINE, round and round

a head       header, or by itself over the scales > riser, weigh.riser >
               ring21, past   headline > exam > wipe (one in three) > quiet (few) > vault: the wall
               ring28, past   rebuild, graft, copyist                             when somebody has ordered one
               out again      vault.store, graft.store, rebuild.store, header     to whoever has paid
               and down       chute.breaking > jaws, shredder, cuber, furnace, forge     when nobody has

arms, legs   undoer > parts.wash > scullery > pegs > Store, rebuild, forge          the good ones
             pull   > pull.mouth > hopper                                           and the others

scrap        the cart > yard > hopper > jaws, shredder, cuber, furnace              jaws, shredder > magnet > furnace
cubes        cuber, mangle > stacker > Store, yard, forge (a hoop), furnace (the oldest)
iron         furnace > ladle > cast > Store; forge > hang (new hooks); mangle (plates)
                             > book > Store
their things porter, magpie, rattle, locks > row.belt > broker > broker.store, the wire > Store; the till, the stove, the crate, a shelf, the flap
             (and whoever was in somebody's bag: broker.hall, the other wire > weigh, like anybody)
coats        strip > strip.store, the wire > Store
```

**The Line** is a ring. It winds down round the shaft past every floor, goes once round over the pit, and comes up again nearly three times as fast (`up`). On every floor with
work for whole people there is a switch off it on to a loop along the gallery, and on that a switch before every bay. Whoever is not called goes on and comes round again; so the
Line is where they wait. Before a gate there is room for two who look in and see what is done to the one before them.

Heads ride in cups on two rings of their own (`ring21`, `ring28`), limbs lie on belts and slide down chutes, what goes far up goes by hoist, coats go along a wire and washing
along a rope, and behind the Intake people stand on plates that run in a slot: eight sorts of way (`Kind` in `bloom_mill/src/flow.rs`), a hundred and eighty-three of them in the municipal house and a hundred and seventy-seven in the black one. A
way has one name for ever, and is called after what it joins: `hopper.jaws`, `cast.forge`.

**Out again.** There is one place where that happens (`leaves_there` in `life/mill/routes.rs`), and four ways:

* over the scales, to somebody who has paid for them (`is_handed_over`). While somebody on the Line has been paid for a bell rings all the way down, and the whole of it goes
  three times as fast until they are up;
* up in the Store, with a ticket: whole, as a head, as a cube, or as parts of what they were (`is_up_in_the_store`); from there with whoever buys them;
* on their own feet with a broom in their hands, if they have taken the offer;
* loose. A cuff has given, or somebody has undone it (`life/mill/loose.rs`), and if they get as far as the street they are out, and nobody's.

And there is one door for whoever does not come out again (`ends` in `life/mill/deeds.rs`): jaws, hooks, fire. Everybody who was fond of them hears of it from somebody. **Whoever
is pressed does not go through that door.** They are half a metre each way or as flat as a door, and awake; the Mason lays them in his wall, they can be bought or fetched, and at
a factory they can be cut open again, a limb at a time (`life/pressed.rs`, `droid/pressed.rs`).

## What stands there

Forty sorts of station. What is in backticks is what they are called in the plan and in saved worlds, and is for ever; in italics is what people there call them; and the
last column is the levers on the desk.

**In the street**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `weigh`, *the scales* | street | Cashier, a head | Whoever is given up stands on one pan. They are weighed, given a number and a page in the ledger, and paid for; then they go down through the wall behind them. It is the only station at which anybody who was born signs anything. | `sell` Give up · `trade` The old for the new · `leave` Leave it here · `keep` Keep it for me · `back` Have it back |

**In the hall behind the counters: the row**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `porter`, *the porter* | the hall | Boots, of the staff | A hotel's porter who has grown together with his trolley. Six gloves go round on a rail over whoever stands in it; he asks "May I?", and takes what is in their hands, and the bag, and turns that out over a grating. | `one` One by one · `all` All of it at once · `hold` Whoever holds on · `carry` They carry it themselves · `back` Give back |
| `magpie`, *the magpie* | the hall | nobody | A bird of vertebrae and brass. It puts its head on one side, sees through the cloth what shines, and has it out with a beak that is a pair of tweezers. | `eye` By the eye · `magnet` By the magnet · `last` To the last one · `dear` What is it to you? · `nest` Turn the nest over |
| `rattle`, *the tremble* | the hall | nobody | The plate shakes, up and down, no further than a finger is thick, and trumpets of bone listen for the note at which something in a pocket answers. What lets go falls on a fan, and is swept together. | `softly` Softly · `quiet` Until it is quiet · `blow` In one blow · `note` One note · `listen` Only listen |
| `locks`, *the locksmith* | the hall | Tumbler, of the staff | Three rings of keys and a face that is a keyhole. A frame of brass is set between their shoulder blades, one of the keys fits, and drawers come out of their back like those of a sewing box. Behind the last drawer is one more. | `keys` Key after key · `ear` By ear · `bar` With the bar · `looked` The one they looked at · `shut` Shut again |
| `broker`, *the broker* | the hall | Broker, a head | A head behind a grille past which every single thing comes. It is held to the light, named, weighed, and sent where it is of use. | `piece` Piece by piece · `heap` In a heap · `aloud` Read aloud · `whose` Whose is this? · `back` Back upstairs |

**On Receiving (-7)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `receive`, *the tongue* | -7 | Usher, a head | The plate has let them down before it. It takes them on its tongue and swallows them, as far as the cloakroom. | `lay` Lay down · `walk` Walk in · `floor` By the floor · `back` Back |
| `hang`, *the cloakroom* | -7 | Slip, of the staff | The wheel with the empty frames. Whoever lies on the couch is stood up, measured, and closed into a frame; the same one lets somebody down again who is fetched. | `upright` Upright · `narrow` Narrow · `basket` In a basket · `down` Let down |
| `strip`, *lost property* | -7 | Attendant, of the staff | Takes off them what they have on: hat, coat and shoes, and whatever has come into their pockets since. All of it goes up to the Store along a wire, under their number. | `list` By the list · `sack` All in one · `search` Search · `keep` One thing · `return` Give back |
| `sorter`, *Auntie* | -7 | Auntie, a head | Looks at every part of them and says the letter. What becomes of them follows from that and from nothing else. | `full` By every part · `glance` At a glance · `wanted` For an order · `plead` Tell Auntie why |
| `gills`, *the gills* | -7 | nobody | The rail runs through a dip, and they with it. Soil comes off, and paint; whoever is to be sold whole is polished. | `rinse` Rinse · `lye` Lye · `polish` Polish |
| `interview`, *the interview* | -7; Kurogane -28 | Registrar, a head | One in three of them is asked something first: who else is at home, whether they are quite well. Whoever has an S on them goes there before they are offered anything. | `particulars` Particulars · `else` Who else · `skills` What can it do · `sane` The same question · `statement` A statement |
| `tally`, *the counting-house* | -7 | Clerk, a head | The counting-house. Nobody is ever in it. It is asked where somebody is; it hears objections, sets what is due in a shift, and stops floors. | `find` Find somebody · `close` Close the books · `quota` What is due · `appeal` Form 9 · `hooter` The hooter · `stop` Stop a floor |

**Taking apart (-14)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `undoer`, *the careful bay* | -14; Meridian has two | Valet, and Dresser at the second, a head | The careful bay. Arms and legs come off somebody who is worth it, in order, one grade the worse and no more. (`remake` it can do, but there is no lever for it: what comes off is gone by the belt at once, and people are put together two floors down.) | `whole` Take everything apart · `quick` Cut · `one` One limb · `drawing` Like the drawing · `asleep` Asleep · `remake` Together again |
| `pull`, *the pull* | -14 | Lever, of the staff | The same for whoever is not worth it, with four chains. What comes off goes straight down the mouth. | `four` All four · `turns` One after another · `stretch` Taut · `bet` A bet · `bolts` Undone first |
| `header`, *the collar* | -14 | Barber, a head | Takes the head off. The head is who they are, and goes on to a cup; what stays in the frame is a trunk. It can also set one on again. | `clean` Unscrewed · `ring` Cut round · `blade` The blade · `draw` Drawn · `rejoin` Put back |
| `drain`, *the heart* | -14 | Count, a head | Takes the oil out of somebody, or out of what is left of them. Every ram in the house is driven by it. | `oil` Oil · `low` Low · `dry` To the last · `give` From one to the other · `fill` Fill up |
| `lamps`, *the lamps* | -14 | Sister, of the staff | Takes what is left in their cell, and lights the bay with it. What nobody reads by goes into the lamps of the house. | `cell` The charge · `slow` Slowly · `hall` For the hall · `fill` Charge |
| `unwind`, *the bobbins* | -14 | Seamstress, of the staff | Winds the wire out of their limbs, and out of a trunk. Whatever has no wire in it any more hangs. | `hands` The hands · `all` All of it · `still` Only what moves · `numb` Only what feels · `rewind` Wound back |

**Heads (-21)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `headline`, *the roundabout* | -21 | nobody | First thing for every head: rinsed, brushed, dried, a chart, a price. It keeps eight at a time, and every job is one step for all of them. | `round` Round · `rinse` Water · `express` Two at a time · `again` Again |
| `exam`, *the oculist* | -21 | Doctor, a head | Looks into a head, tries its eyes and its voice, and asks what it remembers best. That goes ahead of it to the comb. | `sight` Sight · `voice` Voice · `past` What do you remember best? · `price` What it is worth |
| `wipe`, *the comb* | -21 | Reader, a head | Combs memories out of a head, on to a reel that is for sale. A reel can be wound back. | `days` What it has seen here · `name` One person · `trade` All but the work · `all` Down to the name · `show` A showing · `back` Wound back |
| `quiet`, *Nurse* | -21 | Nurse, a head | Switches a head off, half off, or on again. | `sleep` Good night · `key` The key · `doze` Half way · `wake` Wake · `tell` How long it was |
| `vault`, *the ossuary* | -21 | Librarian, a head | The wall of faces. Puts away, fetches, reads, turns to the wall, puts apart. | `put` Put away · `fetch` Fetch · `call` Call the row · `part` Put them apart · `wall` Face to the wall · `dark` Put out a row |

**Making (-28), and the Crop**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `scullery`, *the scullery* | -28 | nobody | Washes arms, legs and trunks, and hangs them on the line: up to the Store, or next door on to a peg. | `wash` Wash · `boil` Boil · `gloss` For the window · `paint` Another colour |
| `rebuild`, *new hands* | -28 | Outfitter, of the staff | Puts somebody together out of a head, a trunk and whatever hangs on the pegs; puts one new limb on somebody; or offers somebody a post in the house. | `own` All that was theirs · `odd` Whatever there is · `limb` One limb · `offer` An offer |
| `graft`, *the potting shed* | -28 | Gardener, of the staff | Plants a head in whatever it has been ordered for: a till, a lantern, a signal. It can take one out again. | `pot` Pot · `works` For the house · `two` Two pots · `out` Take out |
| `copyist`, *the copyist* | -28 | nobody | Makes a second one out of a head, and the first one watches ([its own page](machines-with-heads.md)). | `true` A true copy · `gentle` Without the pain · `knows` One that knows what it is · `other` Into another head · `voice` The voice, for a machine · `part` Unfinished · `moved` Moved into a new head · `turn` Once round, in the dark |
| `hopper`, *the crop* | -28; Kurogane -35 | Cook, a head | The crop. What nobody wants on a peg falls in here, and is let down to the belts under it, by sorts. Now and then there is somebody among it. | `gulp` Swallow · `bolt` Bolt · `pick` Pick over · `cough` Cough · `hold` Hold |

**The breaking deck (-40, in Kurogane -41)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `shredder`, *the twins* | -40; Kurogane -41 | the Twins, two heads | Two shafts of hooks, and two heads that run them, who were sold as a pair. It is the end of whoever goes through. | `feet` Feet first · `head` Head first · `knees` To the knees · `spare` To the collar · `load` Load |
| `jaws`, *grandfather* | -40; Kurogane -41 | nobody | Teeth, one stroke to a beat. It takes whoever is too large for anything else, and is the end of them. | `chew` Feet first · `first` Head first · `crack` Crack · `gum` Shims in · `feed` Feed |
| `book`, *the book* | -40; Kurogane has none | Pattern, of the staff | Takes a mould of somebody in sand, in which nothing happens to them, and pours it full: a likeness, for the Store. | `likeness` A likeness · `bust` A bust · `iron` Railings · `zincs` Dockets |
| `mangle`, *the mangle* | -40; Kurogane -41 | Laundress, of the staff | Two rolls. Whoever goes through is as flat as a door afterwards, and is somebody, and awake. | `once` Once · `thrice` Three times · `sheet` A sheet · `limbs` What is loose |
| `cuber`, *the cube* | -40; Kurogane -41 | Packer, a head | The press. Whoever has been in it is half a metre each way, and is somebody, and awake. So is nearly everybody in the stack. | `cube` Cube · `slow` By stages · `twice` Twice over · `blind` Face inward · `bits` What is loose · `pair` Two in one |

**The foundry (-47)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `furnace`, *the belly* | -47 | Stoker, a head | Melts what is put in. It is the end of whoever goes in by the door, and the beginning of whatever the house casts. | `door` By the door · `bell` By the bell · `turn` Not today · `tap` Tap · `bank` Bank it |
| `ladle`, *the bearer* | -47 | Kettleman, of the staff | Carries the iron from the furnace to the wheel or, where there is one, to the book, or empties itself into the pit. | `pour` Pour · `likeness` For the book · `dump` Dump · `over` Past the end of the Line |
| `cast`, *the clock* | -47 | nobody | Twelve moulds on a wheel. What falls out has the numbers stamped on it of all who are in it. | `pigs` Ingots · `hooks` Hooks · `blanks` Blanks · `weights` Weights |
| `forge`, *old Tom* | -47 | Smith, a head | Hooks for the Line, plates for the rolls, a hoop round a cube, a bent limb made straight; and the egg, which is a joke of his. | `hook` Hooks · `hoop` Hoop a cube · `plate` Plate · `true` Straighten · `egg` The egg |
| `stacker`, *the mason* | -47 | Mason, of the staff | Lays the cubes in a wall with their faces outward, and draws one out of it when it is asked for. | `wall` Lay · `blind` Face inward · `fetch` Fetch a lot · `yard` To the front · `fire` The oldest |
| `magnet`, *the moon* | -47 | Crane, a head | Carries what lies on the heap to the furnace or, in a basket, up to the crop. | `grab` Grab · `one` One of them · `sweep` Sweep · `shake` Shake · `keep` Keep |

## From the clockwork to the picture

Follow one second of it.

1. **The clockwork moves.** `Flow::next` (`bloom_mill/src/flow.rs`) looks for whatever happens next in the whole house and says what it is (`Hap`): somebody has gone past a
   switch, stands at a gate, a station has nothing to do, a deed is due, something has stuck, a job is over, five seconds have gone by. Times are thousandths of a second and
   places are thousandths of a millimetre, all of them whole numbers. Two rules keep it from ever locking: nothing begins before there is room for everything that will come out
   of it (`owe`), and whoever finds no room before a bay goes on round.
2. **It is answered.** `the_mills` in `life/mill/run.rs` is called out of `Society::advance`, and for each of these there is an arm in `it_happens`. While it answers, the world's
   own dice are laid aside: every single thing has dice of its own, thrown out of the house, the hour and what it is about. So a works never changes what anybody else in the
   world does by chance.
3. **A station with nothing to do is given something.** The clockwork writes down what could begin just now, with whom, and how much there is to be said for it in kilos and coins
   (`offers`). Whoever has the lever then chooses (`picks_among` in `life/mill/crew.rs`), by how much they like it, how far behind they are, what they did last and who it is
   about. If a head runs the thing, that is the one who chooses.
4. **The job begins** (`has_begun`). All that is kept of it is a `Task`: which option, a seed, and some numbers read off whoever is in it. Out of that the score is written
   (`Going::of`): how long it takes, what is done at which second, when it hurts, and when somebody may say something.
5. **A deed is due** (`does` in `life/mill/deeds.rs`). An arm comes off by the same function by which arms come off anywhere (`comes_off`), so it is a grade the worse, has its
   number, and she knows whose hand that was. The docket is read off her again afterwards. What passes for a deed is a short list, `Deed` in `bloom_mill/src/score.rs`.
6. **It is over** (`lets_go`): whoever was in it is on the way out, and what comes next for them is worked out from their docket.
7. **It is looked at.** Once a step the simulation writes down everything there is to be seen of the house that is near (`look_at` in `life/mill/look.rs`): where everybody is
   along which way, what is going on in which station and how many seconds into it, what lies on the walls. That goes to the screen with everything else (`Out::mills` in
   `bloom_godot/src/sim.rs`), and nothing ever comes back by that road.
8. **It is drawn**, in two halves, with the people between them. `Works::before` puts every machine that can be seen as it stands now and says how it holds whoever is in it; then
   people are drawn where they are held, each of them alive in there; then `Works::after` lets the machines reach for where that has got them, and adds what flies, what is heard
   and what shakes. `bloom_godot/src/works_ways.rs` does the same beside it for everything that is under way or put away.
   A frame swings, and a cuff gives, because of what whoever hangs there does (`Animator::tug`): there is one cause for both. What goes on about them it tells them (`Animator::hears`): who looks on, who hangs before and after them, where it is
   warm, and in how many seconds something is done to somebody near by (`Look::next`); some of them know what to do with that second and a half.

Who draws what:

| | |
|---|---|
| `bloom_godot/src/mill.rs` | all machines there are: a mesh and a painting to each make, and one sheet of numbers for the lot |
| `bloom_godot/src/milled.rs`, `anim/held.rs` | somebody whom a machine has hold of: how they are held, and a limb that comes off in that very picture without anybody being built again. A head that is stood somewhere else goes on being that of the rest of them, and both of them live (`Held::apart`); and whom nothing holds goes on the spot, on rollers or in a wheel, as they go in the street (`Goer`) |
| `bloom_godot/src/pressed.rs`, `droid/pressed.rs` | somebody between the walls of a press, and what they are afterwards. Their own shape is bent, every corner of it: nobody is swapped for a block |
| `bloom_godot/src/works_goods.rs` | what lies about and is nobody. It has one node for as long as it is in sight, whoever has hold of it |
| `bloom_godot/src/works_many.rs` | a wall of eighty heads: from a dozen metres off, a dozen of them are one model, and their heads go on looking about and shutting their eyes, each as long and as far as is its way. Whoever comes near has a face of their own again in the same picture |
| `bloom_godot/src/mill_air.rs` | sparks, steam, fire, running iron, soot in the air, haloes. What the shaders do with that is in `godot/shaders/hearth.gdshaderinc` and in `bloom_mill/src/hall.rs`, with the same numbers |
| `bloom_godot/src/mill_lamps.rs` | the lamps that hang there as things: they swing, are turned up when somebody is brought, and throw shadows. What they look like is in `bloom_mill/src/lights.rs` |
| `bloom_godot/src/mill_growth.rs` | spines, ribs and cords; and the bones on which the front stands, for whoever only comes along the street |
| `bloom_godot/src/mill_ear.rs`, `godot/scripts/mill_noise.gd` | what is heard: every movement of an arm, the hum of what is running, voices. Sixteen things may happen at once and fourteen go on, the nearest and the loudest. How each is made: `sound/arms/mill.rs`, with `sound/arms/mill/once.rs` (what happens), `sound/arms/mill/going.rs` (what goes on), `sound/arms/mill/air.rs` (the halls) and `sound/arms/mill/bench.rs` (what they are made with) |
| `bloom_godot/src/works_cage.rs`, `bloom_godot/src/works_hand.rs` | the cage; and one's own hands and feet down there |

**The hours of the house** (`keeps_the_hours` in `life/mill/routes.rs`). There are three shifts, that change at six, at two and at ten, and with the hooter whoever chews has
their dinner: for forty seconds the jaws stand still, whoever is in them. So many kilos are due in a shift: with somebody there
six thousand six hundred in the municipal house and seven thousand in the black one, which is about what goes through (`TRIAL=kilos` in `life/mill/trial.rs` measures it), a tenth of
that where nobody has been for days, and a fifth more or less, or two, if somebody has asked for it. How far behind the shift is makes everybody quicker, and more careless. What somebody has stopped is turned
on again after a minute or so by whoever of the staff comes past and wonders why it stands, and one of them remembers who that was.

**Three numbers say how a house is run** (`Rules` in `bloom_mill/src/works.rs`): how much mercy there is in it, how much of a hurry it is in, and what it gives. The more mercy,
the oftener is chosen what hurts less, and the more of them are asleep for it; it goes by what the town thinks of those who were made, a little every night (`is_as_the_town_is`).
Whoever owns the house can set all three (`turns_a_dial`, for a script `works_dial`), and so can the overseer: they are three dials under the drawing on the page of the counting-house
(`_dials` in `godot/scripts/ui/works_tally.gd`), behind a pane that is locked for everybody else. With the other mouse button, or a notch past the last one, a dial is let go of and goes by itself again.

**What it costs** is what can be seen of it. A machine behind a wall goes on in its own time, and nobody works out where its arms are. [What a picture costs](speed.md) has the
numbers.

## Who is in there

**How many.** On the first morning of a world some hang in every works, enough for it to run on (`life/mill/fitted.rs`). When somebody first comes near enough to look it is as
full as it has always been (`is_full_of_people`): in a great house forty to forty-six on the Line, three quarters of the wall, some forty cubes in the stack; in a small one about
thirty, and less of the rest. Each of them has a name, a past, somebody they belonged to who goes about in the town, a day on which they were given up and a reason; and it stays
as full as that. None of it costs anybody who was born a hair: all of it is thrown with dice of its own.

**Those who hang there** know it. What goes on in each of them is an `Inside` (`life/mill/victims.rs`): what they have seen from near by, what they think comes next and how sure
they are of it, how much hope there is and how far they have given up, how far a cuff has given, who hangs beside them, whom they would like told. Every minute or so each of them
does something, if it is only nothing (`Does`), and it is seen (`Look::does`: the rail, the cups and the belts ask it of their body, each does it in [a way of its own](androids-moving.md#nobody-is-only-their-class)): pulls at the cuff, begs, offers something they know, talks so as not to hear, warns the next one, learns the others by heart,
sings, counts, makes a friend, asks somebody with a coat on to tell somebody. Which of them it is follows from who they are (`leanings`). If they get out it stays with them
(`Marks`): a hand at the back of the neck, two clicks, a certain orange. Weeks later, at the other end of the town, one of them stops in the middle of a sentence (`it_comes_back`
in `life/mill/talk.rs`).

**Those who work there** were put together out of what came in: a trunk, a face, whichever arms still closed (`life/mill/crew.rs`; what such a one looks like,
`droid/knackers.rs`). There are ten to fourteen of them, by how good a street it is. Each has a post, a second one to lend a hand at, a way of going about it (`Bent`: exact,
fond, sour, soft, keen) and so much liking for the work. Two in three like it. The Mason does not care, and would like to go home, and has none. And the Sister at the lamps
cannot bear it: it gathers in her, and once in some weeks she does something about it, a cuff not quite shut, a K on the zinc, a word to somebody, and is afraid for a fortnight.
They wear out. Then they are on the list like anybody, have read it, and go up the Line three days later (`is_on_the_list`).

How somebody comes to do the one thing and not the other stands in `life/mill/taste.rs`: a row for each option, with how cruel it is, how long it takes, how much there is to be
seen, how much care it wants. `Humour::leans` weighs that against how they are just now.

**Those whose heads run a station** are built into it (`RUNS` in `life/mill/fitted.rs`): the Cashier, Auntie, the Barber, the Librarian, the Twins. They are people as well,
choose, say things, and may be cruel or kind; what they cannot do is leave.

**Those who come.** People of the town bring theirs, by day, on foot, for a reason of their own (`life/owners.rs`, and `life/mill/desk.rs` for what is agreed on over the scales):
worn out, the rent, a newer one, it was their mother's, it said no. Some think better of it and come back within the week (`fetches_back`), and some of those are too late. What
it does to them afterwards is with everything else they remember. Others come to the Store for a coat or a hundredweight of iron (`a_day_in_the_store`). And whoever comes down to
look is looked at: the house remembers who has been there, how often, and whom they have let down (`Guest`).

**What is said** is never made up on the spot. Every station has its own lines (`LINES` in its file), and what is said between stations, over the counter and afterwards is in
`life/mill/words.rs`. `pick` in `life/mill/talk.rs` takes one that goes with how somebody is and has not just been said, and `fill` puts the names in; **a line of which somebody
does not know a part is not said by them**. The player can say something as well (`life/mill/ask.rs`): ask who ought to know, where they are being taken, promise to get them out;
ask one of the staff to spare somebody, with something in one's hand; and over the counter ask after somebody by name.

## What one can do there

Everything is done through the same functions by which the house does it to itself. A lever is a lever, whoever has it in their hand; what is different is that somebody may have
something to say about it, and that whoever is in the thing has seen who pulled. And **nothing on any page is refused without a sentence**: a function that will not do it returns
why.

| where | page | what is behind it |
|---|---|---|
| the scales in the Intake | `godot/scripts/ui/works_intake.gd` | `life/mill/desk.rs` for everybody, `life/mill/bargain.rs` for whoever has a form before them |
| the counter and the racks of the Store | `godot/scripts/ui/works_store.gd` | `life/mill/shop.rs`, `life/mill/bargain.rs` |
| the desk before a station | `godot/scripts/ui/works_desk.gd` | `life/mill/own_hands.rs` |
| the wall of drums on the first floor down, or the files upstairs | `godot/scripts/ui/works_tally.gd` | `life/mill/wall.rs` |
| the map (M), *Places*, a reclamation area | `godot/scripts/ui/works_house.gd` draws the house beside it | `works_known` in `bloom_godot/src/works_pages.rs` |

They all go through `bloom_godot/src/works_pages.rs`, and what they have in common is in `godot/scripts/ui/works_page.gd` and `godot/scripts/ui/works_iron.gd`.

**The Intake.** One puts somebody on the scales, or a part out of the bag, and there are four ways of leaving them there (`Way`): *for money*; *for a new one* out of the window
of the works in the same town, and the difference is paid; *without a name*, for nothing, and then there is no ticket either; or *kept*, for a day up to a fortnight. What may be
ticked is on the board by the door and costs extra (`BOARD`): off before the fire, the days here cut out, nobody is shown them, whole and not in parts, so much a day for keeping.
One writes down a reason and signs. What one is given is one's half of the ticket.

**The Store** has eight boards (`BOARDS`): parts, heads, whole, cubes, plates, metal, clothes, odds. Everything has a number on it, and the card says what it was before it was a
thing: off whom, who signed, which machine had it. The price comes down by a seventh, or it does not, three times a day. An arm can be tried on whoever stands beside one.

**A desk.** The levers are what the station can do (its options), and one that will not go down has a pin in it and says why. The dial is how slowly it is done, which is in the
score, and she feels it. The handle pulls. *Hold* stops it in the middle with whoever is in it, and lets it go on from there. The red one stops the whole floor; nobody is asked
first, and nobody can take it out of one's hand. When something is between its teeth there are three ways of dealing with that (`JAM`): the bar, which goes through whatever is
there and costs whoever is in it a grade; turning it back; or ringing for somebody. While one stands at a desk the house does nothing at that station by itself. Whoever has the
lever there may not have it: the exact ones do not let a stranger near it before he has come on three days, and those from whom one has let somebody get away do not either.

**The counting-house.** Ask the wall for a name, a number, what they looked like or whose they were. The drums run through everybody who has ever come over the scales, which
takes as long as it takes, and where there is no current they do not turn at all (`Search`). Beside that is the drawing of the house with everybody in it as a point that moves;
and there one can object (form nine), have more asked of a shift or less, pull the hooter, stop a floor or all of it, throw one of the mains, leave something in an envelope so
that somebody is off before it begins, and close the books.

**With one's bare hands** (`life/mill/touch.rs`, `life/mill/loose.rs`; what one points at is known to `bloom_godot/src/works_hand.rs`, because by now it has swung to one side):

* read the plate of whoever goes by: their number, their letter, how they are;
* undo somebody's cuffs. They come down on their feet, if they have any, and run for the street or stay behind one. Whoever works on that floor and likes it comes after them, has
  them by the wrists, and holds them until a frame comes by with nobody in it;
* take a head out of its cup, an arm off a belt, off a peg or off the washing line, a cube out of the wall, a basket with somebody's coat in it, somebody's locket off the belt behind the row;
  the frame goes on without them, and it is written down that they are missing;
* give somebody back what was theirs. They have it, and know who has brought it; the next door they come to takes it off them again;
* put something there: whatever one likes on to the belt behind the row, an arm between two others, a head into a cup that goes by empty, somebody without legs into an empty frame. The house does not ask who that was. It reads
  the zinc;
* hold on to an empty frame that goes by, or be caught by one if one jumps up among the hooks, and go where it goes, along the gallery, out over the shaft, down past every floor.
  One can tear oneself loose.

## The ledger; and having somebody back

Every lot has a page (`Ticket`, in `life/mill/ledger.rs`): the number, the name, the head they came with, who brought them, why, what was paid, what was ticked, up to
fourteen things that were done, the last thing last, and up to a dozen things that they had with them, and where each of those is now (`what_became_of_it`): that one can also ask the broker, or over the
counter. A number is given once in the whole world, so half a ticket is enough to find somebody by, whoever has it (`lot_on` in
`life/mill/slips.rs`; what is printed there are things one can carry, lose and find). A limb that has come off has the number of whoever it came off. When there are more than
nine hundred pages in a house those go of whom nothing is left there, the oldest first.

What has been found is a `Card`: where they are, how much there is of them, what comes next and in about how many seconds, where the rest of them has got to, and what it would
cost. That is what was paid for them and a third on top, less for what has gone in the meantime, a coin for every day up to thirty, and thirty-eight more if they are to be put
together again out of whatever has their number on it. `Still` says how things stand: hanging, kept, pressed, built in, gone with somebody, or ended. As long as it is not the
last of these, somebody can be had back: a hanger is called up, the bell rings, and they stand on the scales. After that the ledger says when it was over, and that is all it
says.

An objection is granted now and then, oftener on some grounds than on others (`GROUNDS`), and it stands nowhere on which. It stops everything for three days.

## Adding to it

Words first: an `id` of a station, an option, a way or a clip is saved in somebody's world. It is for ever, and lists that are saved by place (`CLIPS`, the racks in
`civ/own/mill/inside.rs`) only grow at the end.

**An option for a station there is.**
1. In its file in `bloom_mill/src/station`: a line in its list of options, an arm in its score. When something is really done to somebody in it, say so with a `Deed`; when
   somebody may say something, with `say`. Then `mill check` until nothing is wrong ([machines that move](machines-that-move.md)).
2. In `bloom_mill/src/works.rs`: when it can begin, with what in it and what comes out of it, in the arm for its station in `offers_to`; and a row in `HOW` for how quick, how
   cruel and how kind it is.
3. In `life/mill/taste.rs` a row for it. `somebody_has_thought_about_all_of_it` asks.
4. If it does something to somebody that no other option does: an arm in `is_seen_to` or `goes_through` in `life/mill/deeds.rs`. Call what the rest of the game calls
   (`comes_off`, `goes_on`, `wake`); do not write to a limb by hand.
5. In `needs` in `life/mill/own_hands.rs`: what has to stand at the gate for it. Then `there_is_somebody_for_every_lever` tries it, and so does the drill.

**A station.** Its machine first, with a line in `ALL` and in `SAID`. Then:
1. its line in `posts` in `bloom_mill/src/plan.rs`, with the bay in either house (99: this one has none), and its ways in `graph`; at the end of `CLIPS` in
   `bloom_mill/src/works.rs` its name;
2. who is sent there and when (`next_for`, `course`), what it can begin (`offers`), what a deed makes of a docket (`deed`);
3. where it stands, in `civ/own/mill/numbers.rs`. A desk comes by itself, and so does the lamp over whoever is in it (`over` in `civ/own/mill/lamps.rs` says which sort, and why);
4. who has the lever: a row in `OPENINGS` in `life/mill/crew.rs` for one of the staff, or one in `RUNS` in `life/mill/fitted.rs` for a head that is built in;
5. its ways are laid (below), and `DRAWN` goes up by one.

**A way.** A line in `graph`, with the name of the station it leaves and the number of the way out that the scores mean by it. It is as long as is written there until it has a
course. Rails and rings follow the ruler in `civ/own/mill/rails.rs`; for everything else `lay_all` in `civ/own/mill/course.rs` finds one through the bare house (`bare`), round
everything that is there already, and writes the lines for `civ/own/mill/courses.txt`:

```bash
LAY=metro WAYS='weigh.receive,belt*' cargo test --profile quick -p bloom_core --lib the_ways_are_laid_anew -- --nocapture
```

(`LAY=kuro` for the black house; without `WAYS` all of them are laid anew, which takes some minutes.) Then the tests
`every_way_has_been_laid` and `no_way_goes_through_anything_without_a_hole`, and `DRAWN` goes up by one. The hole in the wall comes by itself.

**Something that somebody may have with them.** Nothing: every item there is goes through the row. What a thing is to a machine that has never seen one is worked out from what it is for
(`sort_of`: a bottle is held upright, paper is read, somebody has a face), how large it is from its own model (`form_of`), and where they have it from both. For what does not come out right there
is one line to add in each of those.

**Something in the house: a wall, a stair, a machine moved.** Whatever has a place for a head stays where it is in the order. Add one to `DRAWN` in `civ/own/mill/numbers.rs`:
worlds that were saved with an older drawing are drawn anew when they are opened (`life/mill/once.rs`), and nobody is in a wall afterwards.

**A lamp.** A row in one of the tables in `civ/own/mill/lamps.rs`: which sort (`Make`), where, and why. If you cannot say why, there is none. Few lamps and black between them;
whatever glows down there and is neither a machine nor furniture stands in that file.

**Something that is said.** At a station: a line in `LINES` of its file. Between stations, by the staff, over the counter, afterwards: a line in the table for whoever says it in
`life/mill/words.rs`, under the moment it belongs to and the way of whoever says it (`Temper`). A new moment needs a line for everybody (`Any`), and somebody who calls `may_say`
or names it in `topic`. Up to a hundred and thirty letters, a whole sentence, short and dry; they are polite there. What stands in braces has to be so, or it is not said. The
word *machine* is not used by anybody: it means something else in this world.

**Somebody for the staff.** A row in `OPENINGS`: the post, a second one, the make, the name that goes with the post, how they go about it and how much they like it. A small house
has the first eight.

**A page.** A script that extends `godot/scripts/ui/works_page.gd`, its name in `SCREENS` in `godot/scripts/game.gd`; a `Counter` in `life/mill/own_hands.rs` with the page and
the verb that go with it, and which piece of furniture opens it (`counter_at`); what it asks for as a `#[func]` in `bloom_godot/src/works_pages.rs`, which hands on to
`life/mill`. The pad and the keys come with the page, if every key on it is a `button` or `hot`. Then a round of it in `godot/scripts/drill_desks.gd`.

**A sound.** An arm in `sound/arms/mill/once.rs` or `sound/arms/mill/going.rs` and its name in the list in `sound/arms/mill.rs`; a test says if it is too much like another.

## Do not

* move anybody by writing to their berth. Whoever is in the works is where the clockwork has their docket (`Berth::Line`), and `is_there_now` writes the one down from the other.
* do something in `bloom_godot` or in a script that ought to be so. The picture may be behind, or not there at all.
* throw the world's dice in there. Every single thing has its own (`by_other_dice`), and a test holds everybody who was born to what they were before there was a works.
* keep something to yourself between two steps that is not saved. A works is put away in the middle of a cut and goes on between the same two seconds.
* let anything wait for something on a way that stands as a whole. That is how it locks.
* read a face for a number. The docket says what the house knows, and the person says what is so; where they have come apart, the docket is read again (`reads_again`).
* put a light somewhere because it is dark there.
* let anybody in who is not grown, or have anybody undressed for the sake of it.

## Tests, and how to look at it

```bash
cd rust
cargo test --profile quick -p bloom_mill                     # the machines, the plan, the clockwork: without the game
cargo test -p bloom_core -- life::mill civ::own::mill        # everybody in it, and the building
cargo test -p bloom_core -- life::mill::whole_way --nocapture   # one of them from the street to the end, line by line
```

`life/mill/proofs.rs` has the works as a clockwork: a day in one piece is a day in steps, it is saved in the middle of a cut, nobody is in two places or in none for four days,
whatever is done to it works again next day, twenty works cost next to nothing. `life/mill/lives.rs` is about those in it, `life/mill/counters.rs` about the pages,
`life/mill/touched.rs` about bare hands, `life/mill/searched.rs` about the row and every single thing, and `life/mill/whole_way.rs` goes along with one of them from beginning to end. In `life/mill/trial.rs` are those that only show
something and are asked for by name: `TRIAL=levers cargo test -p bloom_core -- life::mill::trial::levers --nocapture` says from which lever one gets to the stairs. The tests of
the building (`civ/own/mill.rs`) walk through it on foot.

In the real game, with real keys and nobody looking:

```bash
godot --headless --path godot -- play drill=mill_line,mill_cups,mill_limbs,mill_feet,mill_cubes,mill_sold,mill_seams seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=mill_door,mill_map,mill_keeper,mill_scales,mill_levers,mill_shelves,mill_wall,mill_follow,mill_keys,mill_pads,mill_odd seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=house_cage seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=intake_row,intake_town,intake_hands seed=5 culture=2 patience=400
```

`culture=3` is the black house. The first row is what the hands do and whether anything jumps (`godot/scripts/drill_mill.gd`), the second is the counters and the desks
(`godot/scripts/drill_desks.gd`), the third is the cage (`godot/scripts/drill_house.gd`), the fourth the row behind the Intake, with a bag full of real things (`godot/scripts/drill_intake.gd`).

**To see it**, in a running town, from places in the house's own room or from in front of its machines (the head of `godot/scripts/studio_tour.gd` has all of it). Every frame is
a twentieth of a second, however long it takes to draw:

```bash
SHOT_FPS=20 tools/shot.sh /tmp/a.png 960x540 res://scenes/main.tscn -- shot=/tmp/a.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3
SHOT_FPS=20 tools/shot.sh /tmp/a.png 960x540 res://scenes/main.tscn -- shot=/tmp/a.png play seed=5 culture=2 hour=14 tour follow=front hud=1
```

The second goes along with one of them, from the counter to wherever the letter sends them; with `blind=1` it only says what is seen, and needs no window. `tour descent` goes
down through all of it and says what each floor costs. The house by itself in a meadow, with its whole clockwork in it, comes sooner (`mode=works`:
`godot/scripts/studio_works.gd`, `bloom_godot/src/works_trial.rs`), and with `live=` a folder it stays open while one tries things (`godot/scripts/studio_live.gd`). One machine
by itself: `mode=mill` (`godot/scripts/studio_mill.gd`). The hall of [a great one](great-works.md): `mode=hall`. Only what is
heard: `mode=noise` (`godot/scripts/studio_noise.gd`). Numbers of the light can be turned while one plays (`godot/scripts/knobs.gd`).
