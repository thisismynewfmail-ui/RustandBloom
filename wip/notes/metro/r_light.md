# Light, air, speed and size: what the giant works may cost, and what has to be built for it
`G/` = rust/crates/bloom_godot/src, `M/` = rust/crates/bloom_mill/src, `C/` = rust/crates/bloom_core/src, `K/` = C/civ/own/mill, `L/` = C/life/mill, `S/` = godot/shaders. Read at c186a15, 29 December. Nothing changed, nothing compiled.
*Measured* = out of a log or a run of a finished tool. *Reckoned* = a sum. *Guess* = neither. This machine has no graphics card: **no millisecond of a card has ever been measured here.** Whatever is said about the card is a guess and says so.

**In one breath.** Today's house can be paid for because its floors hide it. In an open nave nearly everything is seen at once, and nothing in the works but hung people has a coarser form. Drawn as today, a nave with 100 machines is 9 to 13 million triangles and 20 to 29 ms on the drawing thread, where there are 16.6 for everything; for the first two minutes it is worse. Five things make it possible, none of them large: (1) coarse forms inside every model, among which the engine chooses by itself; (2) one lattice of light for a whole hall; (3) far people who never were a doll; (4) a ceiling on how much is worked out in one picture; (5) distances that belong to the house. The air is nearly all there and costs the same at any length, but **today's numbers for it turn a nave into an orange wall** (3 F has better ones). Missing for the mood: slanting shafts of light, floors that mirror fire, flames as high as a person, embers through the whole hall, one great shadow.

## 1. How it works today
**1.1 One picture** (measured: drawing thread, finished library, the whole way down through both houses, default settings; milliseconds)

| | municipal | black | longest |
|---|---|---|---|
| the works, all of it | 2.8 street, 3.5 to 3.9 on the galleries, 2.9 foundry | 2.8, 3.5 to 4.5, 3.4 | 4.8 to 9.6 |
| of that: ways (88 / 85) | 1.7 | 2.0 | |
| machines (36 / 34, some ten of them seen) | 1.4 | 1.5 | 4.5 when one arrives |
| the sheet of parts goes to the card | .5 | .5 | 8 to 24 pages of 64 KB each time |
| lamps, growth, air, fronts | .4 | .4 | |
| people, all on the stage; heads | 4.7 to 8.5; .3 to 1.0 | 4.1 to 8.8; same | 9 to 43 |

To the card go 229 to 663 draw calls and 1.6 to 5.0 million triangles, shadows with them (measured). 163 models stand on the sheet with 4.66 million triangles, 3.9 of them not hidden: **34 racks 529 thousand**, the four heaviest models of ways 345 to 404 thousand each. (Nothing is stored in the great house: the racks are saved.)

**1.2 What things weigh.** Machine: 26.5 thousand triangles (16 to 36), 184 parts (78 to 306), 2.6 MB of painting and 2.0 MB of corners on the card; made in .05 to .6 s, by one thread; one moment of it worked out in 75 µs (measured, all 36, half-optimised tool). Hung person: 14.2 thousand (8.6 to 22.2), 2.9 MB on the card (reckoned). Frame 6.9 thousand, 54 parts. Cup .8. Ways: about 650 triangles a metre (reckoned), 3.6 and 4.0 km.
**If everything finer than a grain is left out** (measured on ten real bodies): 2.5 cm leaves 58 %, 6 cm 22 %, 13 cm 5 %. One dot of a picture with 1080 lines is distance / 540: 3.7 cm at 20 m, 8 at 45, 16 at 84.

**1.3 What is left out, and when**

| what | drawn to | worked out | how it is found hidden | where |
|---|---|---|---|---|
| machine | 62 m | busy: every picture to 20 m, every 2nd to 34, every 4th beyond; idle every 1, 2, 3, 6; behind one x4 | 7 rays through the blocks every .09 to .18 s; hidden after two blind looks; under 11 m always there | G/works.rs:74, 392, 402-409 |
| ways | 58 m; models by marks, 60 m | near every picture, 3rd at the most; who rides on them 1, 2, 4, 8 at 15, 28, 42 m | 3 rays each .11 to .38 s | G/works_ways.rs:46-48, 317, 327, 474, 1250 |
| hung people | doll to 17 m, then 12 in one model without a grain finer than 2.5 cm, painting halved | one rigid part a person | one of them looked for, he speaks for all | G/works_many.rs:33-45, 172, 247 |
| lamps that hang | light **and** cone end at 44 m | | worth by distance, a floor up or down counts half more | G/mill_lamps.rs:46, 261, 270 |
| flames, sparks, smoke | 46 m; a machine further off than 54 m sends out nothing, whatever burns in it | | | G/mill_air.rs:48, 486 |
| lamps on machines | 28 to 32 m | | | G/mill_air.rs:715 |
| blocks | sections of 32 m, open or shut; furniture 42 m | | **an open hall hides nothing** | C/world/sight.rs:29, G/terrain.rs:84 |

**1.4 Where light comes from.** (a) Flood through the blocks, 15 cells, no further (C/world/light.rs:11). (b) **Four fires** for all shaders together, place, reach, power, each wavering; on blocks to the dot, on machines to the corner; they go through walls, only round the shaft they fade over 4.5 m (S/hearth.gdshaderinc:6-13, 47, 93). (c) Light out of the shaft from below (:55). (d) Real spots of the engine for the lamps that hang: 6, 10, 16, 22 by finery, of them 0, 0, 3, 5 with a shadow within 17 m (G/mill_lamps.rs:43-44, 293). (e) 3, 5, 8, 10 lamps on machines, no shadow (G/mill_air.rs:712). (f) One spot with a shadow at the furnace: 34 m, reach 30 (:678, 744). (g) The haze: one sheet before the picture, no marching, any length of hall for the same price (S/mill_haze.gdshader). (h) 112 cards for cones and haloes (G/mill_air.rs:734). Pools: 2,560 sparks, 1,024 flames and puffs, flown by the card (:35-36).

**1.5 Step, coming near, memory.** Clockwork .02 to .03 ms a picture; for a house of 117 stations and 525 ways .2 to .3 (r_clockwork). Not measured: `look_at`, which writes the whole house down anew 20 times a second (L/look.rs:166). Coming near: models are asked for from 90 m on; one millwright, one machine hung up, one body dressed, one far person asked, three faces painted **a picture**; two tailors, 37 to 163 ms a body. Stood before a busy machine 16 s after arriving, on a crowded computer (measured). Memory of the whole program in a works without a card 3.0 to 3.2 GB: models of machines and ways 520 MB, ground 410, bodies 300, sounds 100.

**1.6 What was asked for: what is there, what is not**

| | there | missing |
|---|---|---|
| running iron | threads that pour (G/mill_air.rs `flows`), a melt that grows a skin (S/mill_melt), a bath with ripples (S/mill_bath) and shimmer (S/mill_shimmer) | no house has a bath (`Works::of`, G/mill_air.rs:123); a bath cannot move |
| a ladle that burns over the lip | the trial hall has one (G/mill_hall.rs:132-158), pots of slag have places for fire, embers, smoke (M/lights.rs:178) | flames are 10 cm high (M/fly.rs:83); a fire of the hall that travels with it |
| embers through a whole hall | born round the eye in the shaft (G/mill_air.rs:576) | a field that fills 84 m; sparks bounce in mid-air more than 20 m above the floor (:71) |
| smoke, haze | haze, roof layer, column over the fires | a bank half way up; numbers for a nave |
| cones | every hood has one | gone at 44 m; pushed out by haloes of machines, which come first (:735) |
| glowing windows | lit panes as blocks (C/world/block.rs:783); from afar a whole box can glow (S/far.gdshader:67) | no house asks for that (C/civ/place.rs:107); no light falls through panes |
| wet floors | oil pools with fire and lamps in them (S/mill_pool), a glint on polished machines (S/hearth.gdshaderinc:109) | blocks under a roof never shine (S/voxel_solid.gdshaderinc:35): **every floor is black and dead** |
| fire light that moves over walls | yes, to the dot | nothing throws a shadow in it but what stands within 22 m of the furnace |

## 2. Hard limits
| limit | from | in the great house |
|---|---|---|
| 62 / 58 / 46 / 44 / 60 m | 1.3 | become numbers of the house (3 D) |
| 4 fires | S/hearth.gdshaderinc:6-13, G/mill_air.rs:607, 847 | 8 (3 F) |
| storeys of 7 m, counted from the slab | S/hearth.gdshaderinc:62, S/voxel.gdshaderinc:123 | keep to it; lowest floor -56 fits |
| one box, one slab, one shaft, one hall over the street | G/mill_air.rs:88-111 | enough, if told so (3 F) |
| 6 storeys of lamps | G/mill_lamps.rs:41 | 17 |
| a floor is looked for 20 m down | G/mill_air.rs:71 | 64 |
| 1,024 puffs and flames, **30 born a picture** | G/mill_air.rs:36, 42 | one furnace (28) and one ladle (13) of today's size fill it alone; fewer and larger flames |
| 112 cards of light; 512 lights to the engine | G/mill_air.rs:38; asked of the engine | 224; no trouble |
| shadows: 4 tiles of 1024, 4 of 1024, 16 of 512, 64 of 256 | asked of the engine | one of 2048 if the first quarter is left whole |
| sheet of parts: pages of 64 KB, made anew whole whenever it grows by 24; every card has 256 layers | G/mill.rs:22-26, 296, 432 | reserve 192 at once |
| **light of a model: a node every 2 m in its whole room** | G/mill.rs:28, 328 | nave 28,000 nodes, with bays 44,000 = 11 pages for each model of ways and each crowd (3 B) |
| 65,535 parts a model; **32 models of ways**; 250 ways | M/kit.rs:20, G/works_ways.rs:536 (and a byte, :91), M/flow.rs:179 | 128 models; ways u16 (decision 6) |
| machine 60,000 triangles, painting 2048 x 2048 | M/check.rs:153 | larger things are ensembles |
| people exist to 92 m on the flat, 24 new ones a step | C/life/stage.rs:32, G/sim.rs:164 | enough; 150 hung are there after .4 s |
| the flood ends after 15 cells | C/world/light.rs:11 | a hood 14 m up lights the floor only as a real lamp of the engine |

**2.1 The great house, if nothing is done** (reckoned; nave 40 x 84 x 60, 100 machines, 70 of them in bays, people at random; angle 90)

| from | people of 350 in the picture (within 17 m all round) | machines |
|---|---|---|
| street door, along the nave | 257 (6) | 82 |
| bridge half way up | 263 (17) | 76 |
| gallery, across | 197 (28) | 51 |
| middle of the floor / cabin | 102 (11) / 103 (29) | 36 / 29 |

With 150 hung (decision 9) take .43 of the people. Triangles in the picture, millions: people 1.4 (150) or 3.3 (350), machines 2.2, ways 4 to 5 of 7 that stand, blocks .3, shadows 1 to 2: **9 to 13.** Drawing thread: ways 6 to 10 ms, machines 5, sheet 2 to 3, people 5 to 9, heads and the rest 2: **20 to 29**, and until the crowds stand up to 150 dolls more, 20 ms again. **And that takes long:** a crowd is drawn only when each node of its room has its light, 60 nodes a picture, one crowd after another (G/works_many.rs:343): 2 s for one of a floor of bays, 8 to 12 s for one of a Line that goes through the nave; for thirteen of these two minutes. A model of ways gets all its nodes in the one picture in which it is hung up (G/works_ways.rs:1262): 28,000 to 44,000 looks into the blocks, a jerk one feels. On the card: machines .5 GB (25 new, larger ones among them), ways .5, bodies .4 to 1.0.

## 3. What has to be made more general, or added
**A. Measure before a wall is drawn.** The trial hall (`mode=hall`, G/mill_hall.rs:31-33: 33 x 19 x 37) becomes 40 x 60 x 84 with bays on both sides; `makes=` already sets up rows "for counting what they cost" (:206). Fill it with 100 machines and 150 hung, print the laps and triangles: that decides more than this paper. Then a way through the great house beside the two in godot/scripts/studio_descent.gd:12-21.

**B. Coarse forms inside the model, and one light for a hall** (G/mill.rs, S/mill.gdshaderinc)
* *Coarse forms, smallest way, and I think the right one.* The engine takes lists of our own for coarser steps in the same mesh and picks by the size in the picture: **tried in an empty project with exactly our slots, engines 4.6.2, 4.7.1 and 4.8 keep them.** G/mill.rs:198 gets `.lods({.025, .06, .13})`: `coarser` (G/works_many.rs:172) moves to mill.rs and works part by part, its corners are appended to the full ones, its lists go in, smallest grain first. `lod_bias` .62 on the node: 2.5 cm from 8 m on, 6 cm from 20, 13 cm from 43 (at 1080 lines; the engine corrects for size and angle itself). No node more, no draw call more, nothing on the thread, and shadows take the same step. Costs .27 more of the corners, .85 with the 2.5 cm step (leave that one out for machines). Holds for machines, ways, crowds, lamps, growth alike.
* *Three traps.* (1) Round each part on each axis so that its two outer faces stay, or rails, chains and bars vanish at 43 m. (2) The engine measures to the **box** of the piece, and whoever stands in the box gets everything fine. Ways are cut into pieces of 11 x 7 x 11 m already (:471-490), but what travels on them (cups, trays, links) is one piece as large as the hall: deal it out by stretch of way, or give it the 2.5 cm form for good. (3) Without a card nobody sees it work; `mesh_get_surface(..)["lods"]` proves it is there.
* *One light.* Smallest: a step of 4 m for whatever is higher than 14 m. The shader reads the step from the model already (S/mill.gdshaderinc:26), only `STEP` in `put_in` (:328, 348) is fixed: 3,900 nodes in place of 28,000, a crowd ready in 1 s. Right: **one lattice for each hall**, worked out by the surveyor on his thread, shared by all ways, crowds, lamps and growth in it; the one free number in a model's head (:348, the last 0) says where it begins. 120 nodes of it are looked at anew in each picture.
* *The sheet* is laid out once with 192 pages; what is far has pages of its own, written on every 3rd picture. *Millwrights:* three threads in place of one (:264); order: light, ways, machines nearest first. Machines in rows are one `Kind`: the second costs nothing.

**C. People far off** (G/works_many.rs, G/cast.rs)
* Smallest: ask 4 a picture in place of 1 (:304), and put twelve together who are **neighbours on the rail**, not of one height (:389), or the box of a crowd is the whole nave: always in the picture, always fine. Neighbours stay neighbours, the rail moves them all alike.
* Right: whoever is farther than 17 m never becomes a doll. The gatherer gets the body from the tailor and lets it hang in the pose of its habit; no nodes, no 99 bones, no face painted at each change. Three parts to a person, trunk, head and legs, in place of one (:247): heads turn as far as one can see (decision 26) for 192 bytes a picture, lamps blink through the number `glow` for nothing.
* For the first seconds: **a figure of each of the 103 models at 13 cm**, 80 thousand triangles and some 10 MB for all of them, made once and kept. The nave is full from the first look on, and each is replaced by who they really are.
* Shadows are given by the origin of a model (G/mill.rs:405), and that of ways and crowds is the corner of the house: they never throw one. Take the box.

**D. Distances belong to the house**: one struct `Sight` in place of the constants; houses 0 and 1 have today's numbers, the great one these:

| machines, ways, crowds | cones | real lamps | haloes of machines | flames, pours | smoke | sparks | jolts | whole house kept |
|---|---|---|---|---|---|---|---|---|
| 120 m (= all) | 120 | 60, hoods of the nave always | 60 | 120 | 80 | 60 | 60 | to 90 from its walls, as today |

G/works.rs:74, 355, 948; works_ways.rs:46-48, 1250; works_many.rs:39-43; mill_air.rs:48, 486, 734; mill_lamps.rs:46; works_cage.rs (70). Also G/works.rs:548: **every furnace in the house stokes fire number 0**; it has to be told which. And :816, the middle of the house is fixed at 12, 0, 14.

**E. Ceilings, not only distances.** `every` (G/works.rs:402) knows how far a machine is but not how many there are. Sort by worth (near, before one, somebody in it): the first ten in every picture, the next fourteen in every 2nd, the rest in every 6th; never more than 14 worked out in one picture (1.8 ms). The same for hung dolls (G/cast.rs:883, G/works_ways.rs:317): 24 a picture. Right: beyond 28 m worked out by threads and shown one picture later; score, pose and frame are pure functions. *Rooms and doors* are not needed at first: all rays together are some 220 a picture, .3 to .5 ms (reckoned). A table of at most 40 rooms with what sees what is worth it only if the laps say so; blocks gain nothing by it.

**F. The air, told the truth about a nave** (`Works::of` G/mill_air.rs:123, `Dusk` M/hall.rs:109)
* **No shader has to change for the first picture.** Box = everything under the street; slab = floor of the nave; shaft = the nave itself; lid = its roof; hut = the hall over the street. Then the bays go dark behind their first 4.5 m, the undersides of all galleries are lit from the nave, haze stands in the whole of it.
* **But with other numbers.** Worked through with the formulas of S/mill_haze.gdshader for 40 x 84 x 60 and four fires (reckoned, without its folds): how much of the far end is left, and how bright the air before it is (red)

| | thickness, column, climb, hides | floor, along | bridge, along | gallery, across | from the cabin |
|---|---|---|---|---|---|
| today's | .016 .022 18 .034 | **9 %, .80** | 17 %, .34 | 26 %, .42 | 27 %, .46 |
| **to begin with** | **.014 .005 28 .008** | 25 %, .35 | 28 %, .13 | 46 %, .13 | 47 %, .19 |
| thinner | .010 .004 30 .006 | 36 %, .31 | 40 %, .11 | 57 %, .11 | 58 %, .16 |

  All are numbers of `Dusk` but the last: the .034 stands in the shader (S/mill_haze.gdshader:103) and becomes one more. The black house for the same reason: column .018 to .004, climb 15 to 24.
* *Eight fires:* six more global names (G/mill_air.rs:847, godot/project.godot:101), two loops, the sums of S/hearth.gdshaderinc twice. A fire that moves is then only a place that is said anew: a ladle over the nave lights every floor it passes. The 4.5 m become 9.
* *Order of cards:* cones first, then haloes; 224. *Sparks* look 64 m down. *A bank of smoke* half way up: the three lines of the roof layer again with other heights (S/mill_haze.gdshader:62-66).

**G. New, in the order of what each gives.** Held against the five pictures for the mood, today's glow and haze are good enough. What those have and we have not: floors that mirror, fire as large as a person, light that comes in slanting, one huge shadow, sparks everywhere, and a far end that is full of small lights (that one is 3 D).
1. **Floors that mirror fire.** S/voxel_solid.gdshaderinc: for whatever looks up inside the box, puddles by noise in squares of paint, `glint` as machines have it, and in `light()` a stepped gleam of lamps, added to the diffuse part because the other is switched off. Some 15 lines, no pass, finery 1. Nothing else changes a hall so much for so little.
2. **Flames as high as somebody.** A stuff `Blaze` in M/fly.rs:83-143: .45 to .12 m, .5 to 1.1 s, 12 a second where today's are 52; `kinds[72]` (S/mill_air.gdshaderinc:12).
3. **Shafts of light.** One slanting box each, drawn from inside, with the length of the line in it as `mill_haze` reckons it, stripes for the panes, slow dust; a card on the floor where it ends, as the oil pools are. One MultiMesh of at most 14, no light of the engine. 90 lines of shader.
4. **The great shadow.** One spot behind the furnace doors: reach 95, half angle 50, 2048, hard edges (they are cheaper and fit blocks; today they are soft by the engine's own choice, G/sky.rs:959 sets only the sun). Thrown only by coarse forms: crowds, rails, bridges, the ladle. At 60 m one dot of it is 7 cm.
5. **Embers through the whole hall.** 900 cards whose place is a function of seed and clock in the box of the nave (S/fall.gdshader does it round the viewer, but not under a roof, :65). No processor at all.
6. **Seen from the town.** The lantern on the roof of the nave as a box of its own whose `glow` is true (C/civ/place.rs:107); lit panes in the upper halls that shine on the works' own beat.

**H. Coming in, and the eye that goes away.** 60 sorts of machines and the ways are 15 to 20 s for one millwright, 5 to 8 for three; 150 bodies 7 s for two tailors (reckoned). So: **the first sight of the nave lies behind a door that is 20 s of walking or riding from the street**, and loading begins at 90 m as today. In the control room the picture flies to a station and does not jump: 1.2 s through the hall, and what it will see (six people, the machine; the rays are asked at once already, G/works.rs:846) is ordered as it sets out.

**I. Tables of their own for 2 and 3**: K/lamps.rs:150-187, K/growth.rs:20, K/decay.rs, G/works.rs:733, G/mill_lamps.rs:62-70 (all others in r_ground and r_clockwork). **And the look is asked for as `== 1`, so house 3 would be amber and bone:** M/hall.rs:119, M/lights.rs:48, 77, 180, 196, M/growth.rs:123, M/cage.rs:21, 65, M/line.rs:86, 127, 223, M/ways.rs:152, 763, G/works.rs:323, G/mill_air.rs:689, G/works_cage.rs:122. Hand `n & 1` to all of them, the whole number only to the keys of models, and let a test compare the colours of 1 and 3. godot/scripts/smooth.gd:8-9 needs a step of its own for a works (solves, near dolls, lamps): "folk" does nothing there, whoever hangs is on the stage whatever the number.

**J. The budget** (what a drawing may ask for; the card's column of thousands is a guess until somebody with a card has stood in the trial hall)

| finery | 0 | 1 | 2 (default) | 3 |
|---|---|---|---|---|
| fires of the hall, reach 60, wavering | 4 | 8 | 8 | 8 |
| hoods of the nave, always lit, no shadow: two rows, one every 14 m, 14 m up, reach 26, 34 degrees | 6 | 12 | 16 | 16 |
| other hung lamps, nearest first | 4 | 8 | 14 | 20 |
| lamps on machines | 3 | 6 | 10 | 12 |
| cones and haloes / shafts | 0 / 0 | 96 / 6 | 160 / 10 | 224 / 14 |
| shadows | none | none | great 2048, a ladle 1024, two near within 24 m | great, two ladles, four near |
| haze / bank / wet floors | fog / - / - | yes / - / fires | yes / yes / fires and lamps | same |
| flames and puffs / sparks / embers | 512 / 1,024 / - | 1,024 / 2,560 / 300 | 1,536 / 2,560 / 600 | 1,536 / 2,560 / 900 |

In the whole house about 170 lamps: one for each station, 16 hoods, stairs and landings; not more than three circles of light on one place. **Ceilings:** 2.2 million triangles in the picture and .8 in shadows; ways 350 a metre in place of 650; drawing thread works 5 ms, people 4.5, heads .5; 1.2 GB on the card. With B to E it comes to 1.5 to 2.4 million (people .15 to .29 for 150, .36 to .68 for 350, machines .2 to .6 if they thin out like bodies, which nobody has measured, ways .9, blocks .3). Card at 1080 lines, finery 2, guess: blocks 3.5, models 3, shadows 1.8, air and cards 3.1, glow 1, pages .5: 13 ms of 16.6.

## 4. What this makes possible
1. **They pass before the fire.** The Line runs once behind the light of the furnace doors, and on the opposite wall their shadows go by, twenty metres high, one on every beat. Takes G 4, a wall kept bare for it, a bend of the rail. The best thing for its price in the whole house.
2. **The ladle is the sun of this place.** It goes along the nave under the crane, and floor by floor the galleries grow bright, everybody's face with them, and dark again. Takes eight fires, one of which moves; Blaze at its lip; one shadow lamp that hangs from it.
3. **The great machine in a glass case.** In the control room the same model stands at 1:20 with the *same* lines on the sheet: it does that very second what the great one does, with the same person in it, and costs one draw call and no reckoning. Takes `first` of the great one on a second, small node; the cases need no clock, no score, nothing.
4. **The house breathes.** Fires, haze, bank of smoke, embers, presses, music on the one beat of 1.165 s; today's bellows go at 1.1 (M/hall.rs:41), a twentieth off and never together. Takes one number.
5. **When the great hammer falls, every ember in the hall jumps** and the lamps dip. One number to all shaders, `blow`, that dies away in half a second: embers, cones, puddles and dust answer. No processor.
6. **Blackout, bay by bay.** The mains go, sixteen hoods die one after another down the nave, and what is left is fire, and a hundred and fifty pairs of eyes. The eyes are there (`glow` of each part), circuits too. Takes an order of going out.
7. **Whoever hangs cuts the light.** The frames go through the slanting shafts, and each is dark for a second and leaves a streak behind in the dust. Takes G 3 and a row of up to 16 frame places told to its shader.
8. **Seen from the town by night:** panes that glow in time, a crown of fire over the stack when a furnace is tapped, smoke lit from below. Whoever lives there can tell by the sky what is being done just now. Takes G 6 and what stacks have today.

## 5. To be decided
1. *For which card, how many dots?* Mine: finery 2 at 1080 lines on a middling card, finery 1 under it; nothing of what happens may depend on finery, only how it looks. Somebody with a card has to stand in the trial hall once.
2. *Coarse forms by the engine, or nodes that take turns by distance?* By the engine: fewer nodes, no work, right at any angle. Turns only where a box cannot be made small.
3. *Eight fires, or more lamps?* Eight fires: they light people, blocks, machines, haze and puddles together, and cost no shadow.
4. *The engine's own marched fog?* No. It blurs at blocks, knows nothing of our flood of light, and costs more than the whole of ours. Boxes that are reckoned stay.
5. *Daylight in the nave?* None under the street. In the upper halls shafts by the hour of the day, at night from the lamps of the yard.
6. *150 hung, or up to 350?* Build for 150; the ceilings hold for 350 if nobody asks for more than 30 within 17 m. A bend where thirty hang close is the dearest place in the house: one or two of those, on purpose.
7. *Galleries every seven metres?* Keep. Another height means two shader numbers and every lamp's storey.
8. *Do the town works get the new forms too?* The coarse steps and the shared light yes, they only gain; distances and air stay as they are, byte for byte.
9. *Open bays, how deep?* 10 to 14 m, open to the nave over their whole width; what lies deeper has a wall before it. A wall is still the cheapest thing in this house.
