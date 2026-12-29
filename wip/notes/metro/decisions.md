# Decisions of the lead, 29 December, out of the nine reports. BINDING for whoever draws or builds the great works

Where a report leaves a question open, this is the answer. Where a drawing needs something else, it says so and why, in one paragraph, and the lead decides.

## Where and how large
1. **Two great works, one in each metropolis** (`Kind::Capital` of METRO and of KURO), and no small one beside them. Lot **92 x 92** for both. Two new kinds of building at the end of a table of their own (`civ/own/great.rs`; numbers 323, 324; never `Cat::Mega`; `like` RECYCLER, so that whatever asks for the trade finds them).
2. **Down to about -56, up as well.** The world gives 62 metres under these streets: lowest floor of a hall -56, pits to -60. **Floors at multiples of seven metres** (.. -56 -49 -42 -35 -28 -21 -14 -7 0 7 14 21 28 ..), because the light of the shaft, the lamps and the names go by that. Over the street as much as the picture outside wants (up to 90 to 100 for stacks, the head of the furnaces, the slanting bridge); rooms and machines up there too, not only a shell.
3. **New worlds:** dealt right behind the two great buildings of the capital, before all other houses. **Old worlds: the works moves** (r_ground 3 C): same number in the town, new ground at the edge, everybody and every page goes along; the old lot becomes free ground with four stumps of iron. On opening, once.
   *(11:20, after the corrected report on the ground, r_ground 3 B, 3 C:)* the circle of these two capitals grows from 205 to 220 metres in NEW worlds, so that nobody is short of a bed; in OLD ones the sheet of the town is made one to four steps of 24 metres larger until there is a place, and the road comes by `rejoin`. **Every station of the town works has a named successor in the great plan** (a table old name -> new name in the plan itself, `vault`, `pegs`, `stacker`, `yard` and the nineteen or twenty with somebody built in above all), or whoever is in it is lost without a word.
4. **Large halls are seen to their end**: 58 / 62 / 46 / 44 metres (ways, machines, air, lamps) are raised for the great house as far as the light report allows; beyond that something stands in for what is there.

## Numbers and names
5. Houses 0 and 1 stay byte for byte. **2 = the great works of Meridian, 3 = that of Kurogane.** `n & 1` is the *look*, `n >> 1` is *great*. Nothing indexes a table of two with `min(1)` any more.
6. Ways get a u16. Stations stay a byte (at most 200 to a house). Makes: count them; if there are more than 64 altogether the clips become two words now, before anything has been saved.
7. The great works have **a plan, a drawing and a file of jobs of their own** (`plan_great.rs`, `works_great.rs`, `civ/own/great/`), and share `flow`, the machines, the people, the books, the pages. What is asked of a station is asked **by number of the way**, not by its name, so that there may be three of anything.
8. First of all the plan runs as a toy with nobody in it, sixty seeds, until nothing ever waits for ever; then walls.

## How it works
9. **As many come in as in a town works at full stretch: 90 to 130 an hour; 120 to 150 hang there at a time.** They stay longer because the ways are longer and more is done. Books must not grow faster than today.
10. **Rows for taking apart and for making** (they cannot lock and look best), **a ring for each hall**, **three or four Lines that only carry**, joined in **one yard of points under the roof** (a station that keeps hung frames, any of them to be had at any time). One express.
11. **Nothing is stored**: no wall of heads, no pegs, no stack as a store. Heads ride a river of cups through every hall; at the third time round one goes into the fire. A closed pool of carriers limits what is begun. Every ring has a way out that is always open. (Cubes and metal are still made; they go straight up to the Store, into the yard, out by lorry or into the fire.)
12. Kept for an owner is not offered here. Whoever is wanted back comes up by the express.
13. **One beat for the whole house: 1.165 seconds**, half a swing of a hung frame (2.33 s), so that a bar of four at 103 a minute is one swing. Heavy things strike on it, points change on it, rows move on it, the music is written to it, and a wheel in the control room moves it (a field of its own, not a fourth dial).
14. Set pieces are **ensembles**: a leader and members, each a rig of its own, all scores out of one seed and one clock; a thing or a person that leaves one is at the next in the same second.
15. A person can be **cube, bar, plate or brick** and is still somebody. Wire, powder, oil: there the head has come off before, and goes on as a head. Whoever is there can always be found, or it is known when it was over.

## What is made
16. The five ways of being in a thing (r_products 1.1): on another body, in furniture, on wheels, only a limb, and new: **awake in something carried or worn** (`Stack.soul`, `Berth::Made`, the thing is the truth and the berth is read off it). Section 3.1 there is the common ground and is built first.
17. Sorts of output: **bodies, things that ride, weapons, tools, armour and clothes, furniture with a mind, lights and voices**; beside them cubes and metal, and by weight: oil, wire, charge.
18. The list to begin with: hound, finger that is a key, bicycle, sidearm in her hand, pack animal, flying eye, armour, compass, door, lantern, tools on her forearm, helm with eyes behind, sewing hand, night watch, appraiser, whip of a spine; then nurse, long rifle, bench with two more hands, strongbox, radio. Fifteen must be certain, more are welcome.
19. What is never made: section 3.4 there. No bed, sofa, chair with arms that close, underwear, corset, doll, mask of a face, mouth for a muzzle. A saddle is a plain saddle. Limbs singly. Nothing for or with anybody under age.
20. The look comes from the person: class chooses the shape, model is the real part, colours as they are now, hair, eyes, marks, holes, the number stamped. A face is only ever the own head.

## Order, Pickup, control
21. A **fifth way of giving somebody up** at the Intake: made into something (`Way::Make`), nothing is paid for them, a fee for the thing; a sheet on which *this* person is drawn as that thing. Fees: half of the list 12 or less, bodies and furniture 15 to 30, weapons their value, the bicycle 45 to 60. If it cannot be made the fee comes back at once.
22. **Pickup** is a station of its own by the street, in sight of the scales: a wall of small doors with a lamp each, stands for what is large, an arm with a head that hands over against half a ticket. After a fortnight it goes to the Store. Townspeople order and fetch as well.
23. **The control room** is a cabin on stilts in the middle of the nave, all windows, and it is somebody: the Foreman, whose head is in the ceiling over the master desk. From it every station can be looked at, held, set going, given other orders; every switch, ring, main, the beat; every point on the drawing taken and sent elsewhere. One eye: the picture goes there and comes back. Glass cases in it show the great machines small, doing that second what the great ones do. The desks on the floors stay. It is the way on which one does not have to look anybody in the face.

## Who works there
24. The twelve of r_staff section 4, in that order of building: riders in general and the Matron, the Glassmen, the Tappers, Fetch and the hunt, the Pointsman, the Tuner, the Tailor, Underfoot, the Notary, the Barrows, the Two, the Foreman. The three makes of the town works do not work here. Staff on foot: at most 24, counted by themselves. They may lift and carry the player out, never hurt.
25. The staff live on fear, have favourites, remember; looking on makes it worse; whoever is put into one of those bodies becomes like it.

## How they move
26. A habit for every one of the 103 models (r_motion 3.3), in all works and everywhere else; row 0 of each class changes nothing but its own gesture. Cuffs with play and faster turns in the books only in the great works. The skirt rule stays. Heads and lamps move as far as one can see.

## Music
28. **Made while it plays** (r_music): a band of ten layers in Rust, a bar at a time, on a thread of its own, handed to the engine as it comes; endless, never the same, written round the blows that are foreseen. Its key is that of the iron (94.4 Hz). Section 3.1 there, **one clock for the house (`pulse.rs`), comes first**, because rows, points, lamps, the Tuner and the picture need it as much as the music. New machines write their heavy blows on the beat (`on_beat`), and `mill check` counts them.
29. All eight answers of its section 5 are taken as recommended; all seven ideas of section 4 are wanted. The people on the Line are the choir, and nobody sings who does not hang there. Whoever is given up has eight notes of their own, and what is made of them has them too.

## Light, air, cost (r_light)
30. All answers of its section 5 are taken as recommended. The budget in 3 J is binding for whoever draws; the distances of 3 D and the numbers "to begin with" of 3 F are the first ones to try. **150 hung, not 350. Bays 10 to 14 m deep, open to the nave over their whole width.** Coarse forms inside the models, one lattice of light to a hall, far people who never were a doll, ceilings on how much is worked out in one picture: built first, in the trial hall, before a wall of the house is drawn.
31. Of the new things all six are wanted, in the order given (floors that mirror fire, flames as high as somebody, shafts of light, the great shadow, embers through the whole hall, windows seen from the town), and of the ideas above all: they pass before the fire and their shadows go by on the wall; the ladle is the sun of the place; the great machines small in glass cases; the house breathes on one beat; the hammer makes every ember jump; blackout bay by bay.
32. The first sight of the nave lies behind a door that is some twenty seconds from the street.

## What stays as it is
27. The look of the machines there are, the town works, people who were born. The rules about what is never shown (41_working_rules.md, 61_intake_set.md section 2).

## What is made of them: 73_goods.md (read whole by the lead, 29 December, 15:30)
33. **73_goods.md is the contract for everything that is made there**: the twenty-two things, the seven workshops on seven roads, the thirteen new machines with every option, the table for two, the page to each thing, the green sheet, Pickup, the Returns, the licence. Its seven questions (section 0): **yes to all seven.** Where it differs from decisions 16, 18, 20 and 22 above, 73 holds.
34. **Nothing of it is cut beforehand.** The order in which it may give way (its section 6) is only for the case that one of them fails at its first picture. All twenty-two are wanted; fifteen (the ones with a star, and in their order the others) have to work before anything is uploaded that has the sheet in it.
35. **Its six pictures come first** (section 6), each looked at by the lead before the next machine of that kind is begun.
36. The rule (f) there is the first one: *it must not become funny.* Every hat, card and line is read by somebody who has just come from the left wall. The found object that each machine has (a soup spoon among the hammers) stays small, where one finds it by oneself.
37. **What is not in it and still asked for:** oil, wire and charge by weight (decision 17) are what the kitchen, the unwinder and the drain make in the town works already; in the great ones they go to the Store by the goods hoist like there. Cubes and bars as before.
38. Nobody under eighteen is made into anything, orders, buys, holds, rides or is lent any of it. The weapon never goes off at a child, whoever pays. (As it is written there; it is repeated here because it holds for every later thing as well.)

## The house: 72_house.md, "the Balance" (read whole by the lead, 29 December, 15:55)
39. **72_house.md is the contract for the house**, its measures, stations, flow, ways, views, light, air and order of building; `metro/design/h_table.json` is its table, point by point. Wherever its first paragraph says that it needs something otherwise than decided or framed (the yard under the roof is two wheels; the lamp of the great shadow hangs beside the old lady's neck; the lines of making are flights of boxes; the Knife Edge; 96 beats only while something ordered is on a road; the slag lock on the left; `hat`): **yes to all of it.** Where it differs from decisions 9, 10, 13, 14, 23, 31 and 32 above, 72 holds. From the scales to the lamp it is some thirty minutes and not twenty: so be it, and the ticket never prints a number of its own.
40. **The order of its section 9 is binding, and above all its step 2:** the trial hall as this very hall, with one falling row, both wheels, the lantern and the great shadow, is looked at by the lead before a wall is drawn. Meanwhile the plan runs with nobody in it (step 3) and the table of places is typed (step 4): neither draws anything.
41. **Hands:** `light` has steps 2 and 7; `house` has 3, 4, 5 and 12, then 6 and 8; `music` has step 1 (pulse.rs) already; `table`, `bench`, `proving` have step 11 (73); a further one, `giants`, has step 10; `staff` and `loose` have 13; `street` has 9; `control` has the cabin; 14 is everybody's, and in the end the lead's.
42. Nothing of its list "If it has to be less" is left out from the start: row IV, Under, the rolls, the Tailor and the Tuner are wanted. They may come last.
43. **What is held for two hours, one thing at a time** (its last paragraph of section 5) is a test in the crate from the first day of the clockwork, for both houses. The way somebody hung for ten hours in the worst of the runs is not to happen to a townsperson's own: whoever is ordered or called for goes first at every gate (rule 11), and the wall says so.
44. The pendulum in the round window, the loop under the pavement, the river through the shop window: people of the town know of them, talk of them, and go on. Children do not stop there and have no line about it.
45. **The right wall is to be as alive as the left** (the doubt of both who drew it: 18 of its 33 boxes have a table in them, nine are at work). What nobody has bought is made anew up to **three** times and not two, if the clockwork bears it (`house` tries it with sixty seeds; the number is one dial in the plan); a machine without a table rehearses on the beat, with its own props, so that one sees from across the hall what it is for; and the lamp of an empty box burns at half.
46. 72 has **500 ways** since 16:12 (two more, to the Tongue and off it), and `h_table.json` with it. 73 says nine minutes from the scales to the table: it is twelve, and nobody prints either.
47. Where 160 frames would all be full at once (only in the worst of the hold tests), the scales shut at 142 and nobody is hung up: the light is reckoned for 150.
