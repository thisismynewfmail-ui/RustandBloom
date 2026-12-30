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
