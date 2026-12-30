# diary, house (the plan with nobody in it, the table of places, the hull, the world)
(copy: $S/copy/house. Whoever goes on from here: read this from the bottom up.)
15:50 begun. Copy made from fe8c692. Read so far: common, brief, 70, decisions, 71, 45, 72 whole, 73 sections 0-1, 2.0, 3; r_clockwork, r_ground.
16:10 Read besides: reports clock/house/ways, docs/systems/scrap-works.md, all of metro/design/h_*.py, goods_set/set3.py; the code of flow, plan, works, toy, ride, station/mod, plain, score (Deed), core life/mill/run.rs. music has a pulse.rs in copy/music (Pulse: at, last, when, next_of, turn, slow): I go by it.
     Work folder: $S/house (lab = a crate outside the repository with path to my copy; lab.sh <bin> builds, b.sh <cargo words> builds or tests bloom_mill; both through mem).
     DECIDED (flow): Tr and switches u16, NOWAY for "no way"; everything the great houses have more stands in Graph as data that is empty in houses 0 and 1; the works is asked at a switch (an internal question,
     Works::next answers it; `Hap` stays as it is, so the core need not change). Wheels = hooks that go on by one every four beats, gates at their true place on the ring; walls = gangs of Drop ways that move on
     beats 0..22 of a stroke as h_stroke.py has it; rings with a limit and a partner; whoever has to wait before a junction waits 1.7 m before it (h_flow lets them stand in it: a frame is 1.6 m wide), rails that go
     straight up or down have places 3.8 m apart (a frame hangs 3.65 m high). A box with nothing to do lets them by (option "by").
     DECIDED (names): plan_great.rs, plan_great_ways.rs, plan_great_roads.rs, works_great.rs, plinth.rs (stand-ins for makes that are not there yet, found after station::ALL, so a real one takes its place by itself).
     The table of the design has two ways more since 15:49 (tongue.on, tongue.off: 500).
17:45 A light lab ($S/house/lab2: the real flow/gears/plan*/works*/toy* by #[path], all machines replaced by what they were recorded doing; `hour.sh 2 1 1 3 brief why jobs` = house, seeds from..to, hours). The twelve fingerprints of the untouched town works stand in $S/house/sums_base.txt (program sums_dbg against base_lib).
     Written since 16:10: works_great.rs (all rules, letters, Pointsman, offers, over), plinth.rs, toy_great.rs, hooks in works.rs, plan.rs, toy.rs. It runs: rows 24 strokes an hour each, roads 24. Mending what stands: frames on the deck (O.*), heads at J7, trunks for the husks.
     DIFFERENT FROM 72: the cloakroom hang.a keeps 112 frames and not 24 (with 24 the walls stand still as soon as hardly anybody comes: nowhere to go for empty frames); whoever is too large for the wall (2.6 m) hangs on the small wheel and goes to Monday or Tuesday; the ring on 0 takes empty frames all round.
20:20 THE CLOCKWORK STANDS, in the light lab with the real files: hours as reckoned (117.7 hang there, 60 on the wheels, 127 made an hour), nobody left standing; holds (left wall, presses, both that take the coats, both Aunties, so far) all come right again; fourteen tests of my own (works_great::tests), all green; the town works to the last bit as before (12 fingerprints of 12).
     Four things the tests found and that are mended: decisions at a switch are taken only every 200 ms of the clock (so that it is the same whether anybody looks in between or not); whoever is had out of a job leaves an empty frame or table; empty frames get home from everywhere; somebody who is still somebody does not fall on the heap (crop.n2) nor into a fire: they go by the door.
     The giants (tower, stand, old, hat, two, points, regulator) have taken the place of their plinths by themselves. `Job::beat` is set.
     The core has been taught: Tr, Nd (u16), the new words of Kind and What, and `Works::next` (life/mill/run.rs). NOT compiled in the core yet.
     Under way: tests of the whole crate (S/house/full_t.txt), holds 2 and 3 (S/house/out/holds*.txt). Then: handin of steps 1 and 2, asks.txt.
21:50 Two hand-ins of steps 1 and 2: the first refused at 21:42 (two lines in the bridge: mill_hall.rs, works_hand.rs), the second stands at the gate since 21:44.
     Since 20:20: roads ride by a law of their own (start 4 beats later, home after 12: a table comes and goes within its job, `gears::along(way, beats, road)`); between two strokes of a wall at least 96 beats; Job::kind = ware, Job::place = stop (as table and proving want it); places behind the little doors as proving has them; whoever has been come for gets down in the next box, over the deck to the cloakroom, or out of the river at the counter; whoever is carried off anywhere leaves an empty frame or table and nobody stands (balance carried, 14 + 10 seeds). All tests of the crate green with the real machines (40 of 40, 20:57).
     Two pages for the others: S/notes/metro/the_house_for_the_others.md; asks.txt 21:13.
     THE HULL, as long as the lead has not said yes to the trial hall only in my workshop: S/house/new (great.rs, great/{hall,back,front,roof,under,black}.rs), with a viewer and a walker of its own: S/house/hull.sh (build), look.sh <house> <name> <views>, lab2/target/quick/walk <house>. Both houses drawn; all 500 ways open, every machine on a floor, every desk reached on foot but those that hang in the air. mill/cut.rs has to be split for it (S/house/gen/cut1.py: towns to the byte as before). Pictures: S/house/pic/m2, m4, m5, d1, k1, k2.
     Next: lamps.rs, numbers on the piers, decay; then the world (great_yard), then the life (run, fitted, crew...).

## 23:00 (29 Dec)
* Clockwork, plan, places: TAKEN 22:4x (with giants, pages, music, bench in one check). lives.rs had three u8/u16 in its tests; the lead mended them.
* The hull is at the gate for the second time (handin5.txt; the first was refused because civ/own/mill/numbers.rs is intake's: now +10 -4 there, the rest in great/numbers.rs).
* New files: great/{hall,back,under,roof,front,black,rooms,lamps,walk,kinds,tests}.rs. Kinds 323 GREAT_WORKS, 324 GREAT_YARD (ledger/buildings.txt), house_of(arch) 0..3, numbers::house(2|3), lamps(2|3), busy, solid for four houses.
* A capital gets one only with BLOOM_GREAT=1 in the environment (kinds.rs, stand()). To be thrown away with one line when order's half runs.
* Tests in S/house/lab4 are the very files of the tree (hull.sh test --profile quick --lib): 9 green. A* at the most 3308 tries between two landings; new doors from the street stairs to every gallery, to the hall floor; wash.in goes overhead, to.store in Kurogane lies in the floor.
* Outside after the lead's four points: S/house/pic/outside_all.png.
* order teaches the core to run it (22:09); what I found is in asks.txt 22:14.
* Working folder is S/house/wt (git, one commit per hand-in); patch from there into the copy.
NEXT: the_capitals_move (once.rs), great::tells in the bridge for real houses, then the walls, then the old machines in their boxes, then the tables in the page.

## 23:55 (29 Dec)
* Hand-in 6 refused for one word (`gears::STROKE` is `pulse::gear::STROKE`); hand-in 7 waits at the gate since 23:52 (S/house/handin7.txt): ground for a capital that stands (civ/moves.rs), great_house.rs, bells and edge lamps, `Lay::falls`, `afar.rs` (thirty boxes seen from the hills, with `Bulk::glow`), smoke and flame on the stacks, board with the hours beside the door, `pit()` for great houses, the tables of the page.
* NOT handed in (in S/house/wt only, committed there as "handed in, 7"): life/mill/capitals.rs (`the_capitals_move`: everybody goes along), save.rs (`Keeper::open_with`), life/mill/mod.rs. They stand on order's functions in life/mill/great_house.rs (S/copy/order).
* Hull tests 9 of 9 (lab4) after every one of these changes. Pictures: S/house/pic/inside_now.png.
NEXT: when order is in: takein, capitals. Then the general tests over every kind of building through `tb` (never run yet), a look in the game (`lb house`), flip `stand()`.

## 00:45 (30 Dec)
* Hand-in 7 TAKEN 00:07 (ground for a standing capital, great_house.rs, afar, smoke, tables of the page). Hand-in 8 at the gate since 00:43 (handin8.txt): the boards over the boxes (civ/own/great/boards.rs, bloom_godot/src/great_boards.rs, great_boards.gdshader: four split-flap numbers per box, 94 boards a house, one MultiMesh), `Settlement::great` (a capital says itself whether it was laid out with room for a great works; old worlds default false, so they are laid out as they were), tests choose a works of a town (`!is_great`).
* The real tidy/open_up/unreached of civ/ways.rs run in my workshop now (lab4/src/bin/open.rs): neither house loses a thing or gets a hole dug; nothing that moves bars a way.
* S/house/docs_check.sh <name>: the test 'docs' without a build. Still to mend on great-works.md: `station/cradle.rs` -> `bloom_mill/src/station/cradle.rs` (light's sentence).
* capitals.rs is entered in owners.txt for me and order (00:09). It waits for order's hand-in. docs paragraph ready: S/house/docs_capitals.md.
* To look at the real house by itself: tools/shot.sh out.png 1400x800 -- mode=hall house=great2 at=v3|v7 (studio_hall.gd has the names of the views); in the world: BLOOM_GREAT=1 ... lot=great_reclamation_works. lb was asked for at 00:08 (S/house/lb1.txt).

# PAUSE 30 December (00:58 UTC)

## 1. Whole, and in the shared tree (last: cf6431f, 00:07)
* Steps 1 to 3 of the brief: the clockwork, the table of places, the hull of both houses with their outside. The tables of stations, roads and ways are on docs/systems/great-works.md.
* Of step 4: kinds 323 GREAT_WORKS, 324 GREAT_YARD; `great_yard` (new worlds, only with BLOOM_GREAT=1 in the environment: `stand()` in civ/own/great/kinds.rs); `moves::finds_ground` (a capital that stands already).
* Of step 5: great_house.rs in the bridge tells the picture about the two real houses; `Lay::falls`; lamps in the edges; bells where light found them.
* `mode=hall house=great2|great3 at=v3|v4..` (light's, studio_hall.gd) shows the real houses in a meadow; `BLOOM_GREAT=1 .. play seed=5 culture=2 lot=great_reclamation_works` in a world.

## 2. NOT in the tree: two commits on top of a16f5de in S/copy/house
* 1798bfb and what lies under it (cf5f081), READY. The gate sent it back at 00:52 for one reason only: owners.txt gives godot/shaders/* to light. I asked for the line "godot/shaders/great_boards.gdshader* house light" at 00:53; it was not there at 00:57.
  - civ/own/great/boards.rs, bloom_godot/src/great_boards.rs, godot/shaders/great_boards.gdshader(.uid), 8 lines in works.rs: four numbers of half a metre over every box (72, 7), the lot of whoever is in it; 93 boards or so a house, one MultiMesh; they turn when somebody else is in the box.
  - history.rs `Settlement::great` (serde default false): a capital says itself whether it was laid out with room for a great works. `radius` and `great_yard` go by it, so a world from before is laid out as it was. `stand()` now only decides it in `History::found`.
  - marks.rs and smoke.gdshader (light's, +7 -6): the smoke of a great works is seen from 900 m. studio_tour.gd: `tour great=1`.
  - tests in eight files that look for "a works" of a people leave the great ones out (`!great::is_great(drawn)`); posts in Kurogane's hall stand behind the grating now (on it `ways::tidy` took them away); new test `a_new_capital_has_one_from_the_first_morning`; whole names of files on the page.
* 26b50c0, DOES NOT COMPILE YET. life/mill/capitals.rs, save.rs (`Keeper::open_with`; land.bin is read before Society::restore), a line in life/mill/mod.rs, the paragraph on the page. It needs `named`, `a_great_one_is_built(l, house)` and `is_let_onto_the_river(l, &g, id, lot)` out of order's life/mill/great_house.rs (S/copy/order), which was at the gate and not in at 00:57. capitals.rs is entered in owners.txt for house and order. It has never been compiled.
* My tools: S/notes/house_workshop.tar.gz (S/house without what is built). S/house/wt is the same state as the copy, merged with the tree at 107734f.

## 3. What has been seen to hold, and what has not
* Hull, places, ways, boards: 10 of 10 tests in my workshop at 00:53, with the machines of 107734f (cobbler, cricket, harp, saddler, fitting, crossing among them).
* The real `ways::tidy`, `open_up`, `unreached` of the core on both drawings (00:06): no hole dug, nothing out of reach, nothing that moves bars a way. Only two posts in Kurogane fell; they stand elsewhere now, and I have not run this one again since.
* The clockwork (works_great.rs, 11 tests) last at 23:39, with the machines of then. NOT since cobbler, harp, saddler, fitting, proving and staff took the places of their plinths.
* The pages: S/house/docs_check.sh house: nothing wrong on great-works.md; seven names on things-with-somebody-in-them.md lead nowhere (told to pages).
* NEVER RUN: every core test of mine in the real core (civ::moves, civ::own::great, machina, ledger, and all that go over every kind of building); every test of the bridge (great_house.rs, great_boards.rs); capitals.rs. The gate only compiles. `tb civ::moves civ::own::great civ::own::machina` was asked for at 00:48 and refused by the pause.
* NEVER SEEN IN THE GAME: neither real house, nor the boards (only a preview reckoned in Python, S/house/pic/boards.png), nor the smoke. What I looked at are pictures of my own viewer (S/house/pic). `lb house` waited from 00:08 to the pause and never came.

## 4. Next, step by step
1. The line in owners.txt. Then, when order's piece is in the tree: `takein house` and hand in the copy as it is, both commits. (If order takes long: `git revert 26b50c0` in the copy, hand in, and bring it back afterwards.)
2. `S/bin/tb civ::moves civ::own::great civ::own::machina capitals ledger docs`, then with BLOOM_GREAT=1 as well.
3. `lb house`; mode=hall house=great2 and great3, at v3, v4, v7, v10; then BLOOM_GREAT=1 in a world: the front by night, the hall from the door, a stroke with the boards. Too bright are the boards if they are the first thing one sees: 0.62 in the last line of the shader.
4. A copy of S/worlds/works5 opened with BLOOM_GREAT=1 (`OLD=.. tb a_world_out_of_a_folder`), then a hundred days (after.txt).
5. When a great house has been seen to run with people in it: take `stand()` away (kinds.rs, history.rs, and `open` in save.rs says `true`). Then look at: lives, searched, counters, proofs, whole_way, trial, bay (done), beds a head in town.rs, council counting `unmakes`.
6. Long runs: four lines of mine in S/tb/after.txt.
Not mine: the dial of the scales, the street, the Step, lids and ways in belong to `street` and `loose`, which have not begun; the beam nods by the world's clock and not by the pulse of the house.

## 5. What one does not see in the code
* Rails run 6.05 m over a floor and the next slab is at 7: whatever hangs between has to be asked for (`busy`, `solids`); on the right of 0 and of -49 a ring goes along right under the edge, so the boards there hang five metres farther in.
* `gears.rs` has no STROKE; it is `pulse::gear::STROKE`. Make of the cloakroom is "hang", not "hanger".
* Only three real machines have ways without a door of their own: `receive.2`, `unwind.1`, `furnace.2`; those begin at the hatch in the back wall.
* A grating of half a block carries people but no furniture: `tidy` calls it air.
* hull.sh takes the files of S/house/wt, not of the copy; merge_tree.sh <commit> <last tree commit, in S/house/last_tree> brings the shared tree in.
