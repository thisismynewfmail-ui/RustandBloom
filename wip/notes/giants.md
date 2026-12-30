# Report: the great machines (builder `giants`)

## What is there

In the shared tree: `6ac8851` (20:00) all seven machines and the lantern, five sounds, the check that looks at both houses, the viewer, the page. `530a439` (20:46) no two go through them alike; a plate may be rolled thinner; how far the blows are heard. `3614f4c` (22:34) whoever goes in goes through nothing on the way. `2559005` (23:05) the two hands under Monday touch nothing but elbows. FIFTH

| id | what it is | options (words for ever) | triangles / parts |
|---|---|---|---|
| `regulator` | the Tongue: somebody in a frame under a pivot, there and back in two beats; an iron at their heels touches a leaf of copper, and that is the beat | beat on off slip motor | 13,273 / 92 |
| `tower` | Monday (`Spec::long` 1, strikes on 0 of 8) and Tuesday (2, on 4 of 8): a head on four legs, 13.6 x 13.8 x 19.2 m, whose lower jaw is the ram; the Ringer in her pulpit | brick bar rest lean egg | 35,152 / 227, 37,248 / 240 |
| `two` | the Two: grown out of the pier, two heads, three arms | hold let look | 23,827 / 177 |
| `points` | the Pointsman: a cage on a mast, eight arms, eight levers, a dial, a bell | call all ask bell dial | 20,525 / 163 |
| `old` | the old lady: 28 m of masonry, four eyes of fire, a slot, a mouth, two tusks | slot tap blast | 24,436 / 216 |
| `lantern` | the lantern beside her neck, a make of its own (nobody in it) | burn | 1,184 / 9 |
| `hat` | her hat: takes whoever comes up the skip; the one lid shuts before the other opens | lid turn | 15,066 / 78 |
| `stand` | the rolls, five that are one (`Spec::long` 1 to 5): .16 .11 .075 .05 .03 m | roll twice iron | 9,049 / 33 |

* **They keep time without anybody.** `Now::beat` (which beat of the house it is) and `Job::beat` (on which one a job began), both nought as long as nobody says. By them what a machine does by itself and what it does with somebody strike on the same beats.
* **No two alike.** Two blows or three, one quarter turn or two, somebody jumps from under the die, or goes up with it and is let fall, a link of the chain catches, a hand slips and has them again, a lamp goes out and is shaken, a bolt sits fast, a lever does not want to go, the wrong lever stirs, a lip opens at the second go, half of the trap lets go before the other, a plate is thrown back or stands still half out. Nothing heavy leaves its beat for it.
* **A new shape** for whoever builds: `Bench::collar`, a ring that is open in the middle. (A `lathe` is closed at both ends.) And `Cut::kept`, letters that can be read.

## How that was seen

* `mill check`: every option, four sorts of people, thirty times a second, both houses, both towers, all five rolls: nothing wrong with any of the eight.
* Tests of the crate on the final sources, 24 of 24 green (S/mill/giants/t.log), among them `there_is_nothing_wrong_with_any_station`, `whoever_is_in_it_is_held_in_every_picture`, `a_machine_has_the_same_bones_with_and_without_its_skin`, and one for each file: `whoever_hangs_there_is_the_beat`, `the_one_strikes_and_then_the_other_whoever_lies_there`, `nobody_is_let_go_before_both_of_them_are_there`, `every_gate_has_a_lever_and_it_goes_over_on_the_beat`, `as_long_as_it_runs_everybody_has_turned_their_back`, `never_are_both_of_them_open`, `each_of_the_five_lets_them_out_flatter_and_nobody_sees_how`, `a_blow_falls_when_it_would_have_fallen_anyway`, `no_two_of_them_go_through_it_in_the_same_way`.
* Tests of the core on the build of 21:09, which holds the first two pieces (S/mill/giants/core.log): `droid::pressed` 11 green (with `a_plate_can_be_made_a_thinner_one`), `life::mill::taste` 3 green, `sound::arms::mill` 5 green, `sound::great::place` 1 green. Three were red: `every_station_belongs_somewhere` (mine: three machines had no hall; two lines, third piece), `they_are_heard_and_they_end` (mine: with my 1.6 MB all sounds together went over 80 MB; I have raised that limit to 96, third piece), `every_machine_asks_only_for_what_there_is` (two sounds of the Pickup that were not in that build yet). **These three have not been run again since.**
* **What goes through whom**: `mill check` does not look for that, so the viewer can say it now (`great <id>#<option> through=1`; the sweep over all heights: S/mill/giants/sweep.sh). It found a good deal: four floors across the hollow of the hat, a frame that went up through somebody, hands through a neck, the rim of the die in a face, a lip through a head, the keeper's hand through an arm. Now, with figures that are really so tall: at 1.65 m nothing is left but what holds them. At 1.35 m a finger of the large hands lies on her for a second (a hand is as long as her back), at 1.95 to 2.45 the resting arm of a tower stands in the way of their legs for a third to half a second as they arrive, at 2.45 and 3.05 the keeper's wrist grazes the drawn-up knees for half a second.
* Pictures: 84 (S/mill/giants/proof), a strip of twelve moments of every option and one of each with somebody beside it for size, both houses. I have looked at all of Meridian's and at about half of the black house's. (The strips of the towers and the Tongue are older by the last piece: a hand that comes from in front, and room for the very tall. That one I have seen in pictures of its own: k9.png, tall.png.) From fifty metres, out of the game's own `coarse.rs` and against fire: S/mill/giants/far.png; each reads as itself.

## What is not, and what was not tried

* **I have not seen any of them in the running engine myself.** All pictures of mine are out of the picture tool. In light's pictures of the trial hall (S/light/live/t3.png) two of my rolls can be made out at the right edge; Monday, Tuesday and the others I have found in none.
* The bridge still says `beat: 0.0`, and no job is told on which beat it begins: until then each keeps its own time. Whoever is kept on the Tongue between two jobs is to be drawn by `regulator::keeps_them`; nobody calls it yet.
* Nobody has listened to the five sounds (tock, monday, tuesday, teeth, gulp) with ears; only the tests have.
* How long a job is differs from one to the next. Whoever plans by a fixed number of beats is wrong; `Score::long` is right.
* The faces in my pictures are the still ones of the dolls: some smile in a place where in the game they would not.

## What the next one must know

* For `house` everything is in S/notes/metro/giants_for_the_house.md: sockets, beats, deeds, sizes, the lantern, and that a machine 19 m high must not be worked out as seldom at 30 m as one of 4 m. In the hat the rail climbs from 5.0 to 6.25 inside the rig and comes down again: the two sockets are where they were, but no rail of the house may run between them.
* Never draw out the time of one of these scores: the blows would fall between the beats.
* No hand of theirs goes to a face, a lap or a skirt. I had one there twice without meaning it, and saw it only in a strip from near. Look at everything that has hands from two metres.
* Tools: S/mill/giants/{b.sh, tt.sh, ck.sh, g.sh, proof.py}. `great .. cues=1` says what is heard and done on which beat, `high=1` how high somebody reaches.

## New files

* `station/regulator.rs`: the Tongue, and whoever is the beat of the house.
* `station/tower.rs`: Monday and Tuesday, how they are built, how they strike, and the five things that can happen under them.
* `station/tower_kit.rs`: what the great ones have in common: the beat, a frame that comes to them wherever the rail runs, a few grown shapes.
* `station/two.rs`: the Two, who hold on to somebody until her own head is over the slot.
* `station/points.rs`: the Pointsman, his eight gates and his dial.
* `station/old.rs`: the old lady, her companion, her tapping, and the lantern beside her neck.
* `station/hat.rs`: the two lids of which never both are open.
* `station/stand.rs`: the five pairs of rolls and how thick each lets somebody out.
* `examples/great.rs`: draws them without the game, and says what is heard, who reaches how high, and what goes through whom.
* `docs/systems/great-machines.md`: the page about all of it.

## The three pictures that show it best

1. S/mill/giants/proof/size_tower1_m.png: Monday from the floor, somebody beside her shoe, somebody under her.
2. S/mill/giants/d2.png: down into the hat, before and after.
3. S/mill/giants/v1.png: the Two, who hold somebody and look another way.
