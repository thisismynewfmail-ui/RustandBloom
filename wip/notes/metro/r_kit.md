# The machine kit and its design language, for the great works of Meridian and Kurogane

Read: the kit and the shared station parts whole; undoer, forge, cast and cuber whole, furnace and ladle but for a few passages, the build of the copyist; the bridge that draws them; the building diaries.
State: commit 84d6f0e. Sizes measured with the crate's own trial program (`examples/mill.rs`: `time`, `one`). Nothing was changed. **K** = rust/crates/bloom_mill/src, **ST** = K/station, **C** = rust/crates/bloom_core/src,
**B** = rust/crates/bloom_godot/src, **G** = godot/shaders, **S** = the folder two above this file (`S/mill` has the finished pictures, `S/kit_reader` eleven plain ones that I made).

## 1. How it works today, as far as it matters here

* **A machine is one file** with `MAKE` (ST/mod.rs:348), `LINES`, `build` (parts, joints, arms, lamps), `habit` (what it does by itself, a function of clocks) and `score` (one job, written once out of `Job` (:299) and one seed, then read at
  any second). Nothing runs on by itself, so the same seed at the same second looks the same anywhere.
* **Its room:** y up; the machine looks to -z, the wall is behind it at +z; the right hand of whoever stands before it is -x. One painted square is 1/32 m (K/kit.rs:16).

| machine (metres wide x high x deep) | triangles / parts / arms | painting | longest option |
|---|---|---|---|
| undoer 6.5 x 5.8 x 4.3 | 30,284 / 306 / 5 | 1024x400 | 108 s |
| copyist 5.5 x 5.0 x 4.7 | 36,035 / 258 / 5 | 1024x608 | 178 s |
| furnace 10.5 x 12.6 x 15.5 | 31,820 / 271 / 3 | 1024x1056 (largest of all) | 53 s |
| ladle with 27 m of rail (K/plan.rs:83), 26.9 x 17.3 x 14.0 | 25,187 / 175 / 0 | 1024x976 | 68 s |
| forge 7.6 x 10.7 x 7.1 | 29,759 / 161 / 2 | 1024x848 | 40 s |
| cast 7.2 x 2.5 x 7.8 | 22,873 / 113 / 1 | 1024x368 | 82 s |

All 35 stations together: 948,946 triangles, 6,601 parts (a third never quite still), 69 MB of painting, 11.6 s of one thread to make them (stacker 1.3 s, furnace .9 s).

**The design language, as rules one can follow** (numbers in brackets: in how many of the 35 station files a motif is used)
1. *Posture first.* One body in one attitude that says what it does: the undoer a headless figure bent over whoever lies in its lap, the furnace a vessel that sat down in a corner, the forge something that fell on its fists, the
   cast a hand on its back, the copyist an open chest, the ladle a pot held by a wishbone. It must read as a silhouette at 15 m before any detail, and be asymmetrical for a reason (a repair, another make of arm).
2. *Dark first:* BLACK_IRON, PLATE_DARK, SOOTED for beds, bodies, boilers, posts (a third of all uses of a stuff). STEEL, ROD, BLADE only where something slides, turns or cuts.
3. *Bone carries, spans, holds and reaches; iron bears and turns.* Bone ends in an iron shoe (runway ribs on plates .74 x .12 x .74, ST/foundry.rs:248), a steel pin goes through every joint, vertebrae run over drums, hoses along spines (spine: 29).
4. *Bone is `gut`, never a cylinder:* radius .03-.07 for fingers and holds, .10-.17 for ribs, .24-.34 for legs and toes; 5-8 sides; thinner at the ends, never straight.
5. *In every row one is wrong:* splinted, broken off, replaced by a pipe (undoer rib 3, ST/undoer.rs:133; furnace ribs 3 and 5, ST/furnace.rs:292; copyist rib 4, ST/copyist.rs:244).
6. *What pulls is SINEW:* tendons fan from one point on the mover to a line on the moved (`tendons`: 15). What breathes or swallows is GULLET or HOSE. Where a body is touched: RUBBER, HIDE, felt.
7. *Small things tell their use:* BRASS for instruments, glands, bells, names; COPPER for current and what was mended with it; ENAMEL(_GREEN) for desks and the public; ENAMEL_RED for levers; SHELL is what came off people; FIREBRICK, EMBER, MOLTEN only for fire.
8. *Colour is a warning* (K/stuff.rs:3): only what is hot, what warns and what was once somebody has one. HAZARD is a band of 8-12 cm at every edge that could catch somebody (23). Rust is a spice, never the ground.
9. *Lived with:* something hung on since (zinc plates, a kettle, tally strokes), words stencilled on it (33; letters 3x5, 16 or 31 cm high).
10. *A face is a real head in a `throat`,* where the creature's eye would be (furnace: behind two lids in a socket, ST/furnace.rs:274; forge: on a long neck under a visor). A machine without one has something in its place (an eye on a stalk, a lit cab window).
11. *Lamps are few, each for a reason, each on a part of its own* (`glow.*`): fire 1/.42-.50/.10-.15 reach 7-15 m; work light 1/.66/.30 reach 3-6; a red bead "somebody is in it" reach 1.2. Light is painted in as well, brighter high up (K/paint.rs:285).
12. *At rest it lives:* breath of 5-10 s, heavy things on the beat of 1.1 s (`BEAT`, K/score.rs:19), `stir` drift (35), a drop, a gauge, small acts every 13-26 s (`idle::acts`: 17), and it notices whoever comes (`idle::notices`: 14). Heavy things start and stop late; ropes swing after; the floor feels a blow (`What::Jolt`).
13. *Every option looks different within two seconds; four seeds differ* in order, side, tempo and one accident; there is time in which only waiting happens; the victim's face can be seen in every picture; ankles together (.06 m either side).
14. *The black house* turns BONE to BLACK_IRON, GULLET to HOSE, PLATE_RUST to PLATE_DARK, BRASS to STEEL, amber to cold white and blue, cream signs to red letters on black; and it is lower (furnace x .695 above 4.4 m, ST/furnace.rs:133; forge x .69 above
    2.6 m, ST/forge.rs:112; crane rails 6.4 instead of 7.4 m, ST/foundry.rs:225). 141 tests of `house == 1` do that in the crate. *Variants 0-2* only change what was mended, hung on or painted over (e.g. ST/cuber.rs:257).

**Helpers a builder must know**

| function | what it does | used best in |
|---|---|---|
| `part`, `part_r`, `on` (K/kit.rs:171-183); `cast` + `put` (:251-268) | a joint and what hangs on it; made once, set many times (all copies share the painting) | everywhere; stacker, hopper |
| `gut` (:496), `loft` (:515), `lathe` (:445), `vessel` (:452) | bones, swelling bodies, boilers, pots with an inside | undoer, furnace skin (ST/furnace.rs:130), ladle |
| `Cut`: `clad`, `band`, `inlay`, `panel`, `stencil`, `sign` (:590-659) | what is painted on a face | every machine |
| `spine`, `ribs`, `vertebra`, `teeth`, `talon`, `tendons` (K/shapes.rs:182-283); `flange`, `main_pipe`, `girder`, `gear`, `roller`, `hook` (:26-169) | the anatomy; the ironwork | copyist, forge; magnet, mangle |
| `arm` (K/arm.rs:83) with a `Look` and one of 17 `Tool`s (:13, :36); `strand`, `hose`, `chain`, `cable`, `ram_between` (:350-393) | an arm that finds its place by itself; what hangs, pays out or pushes between two parts | undoer; drain, ladle |
| `go`, `set`, `mine`, `rests`, `leaves` (K/score.rs:394-578); `hand`, `to`, `take`, `give`, `lay` (:514-658) | keyframes and who moves a part; a hand that fetches and sets down | every score; sorter |
| `seat`, `perch`, `pin`, `fold`, `chamber`, `moves_room`, `wall`, `drives`, `rolls`, `nip`, `melts` (:675-858); `Spot::Of(n, ..)` for several people in one score | what is done to whoever is in it | cuber (`pair`, ST/cuber.rs:989, puts two in one block), mangle, furnace |
| phrases `comes_near`, `grips`, `undoes`, `cuts`, `leans`, `closes_like_ribs`, `hands_on`, `turns_to_you` (K/phrases.rs:46-447) | whole gestures with tempo and mood (`Hands`, :12) | undoer, forge |
| `throat_in`, `alive`, `face`, `Limb` (ST/throat.rs:82, :373, :457, :708), seven shared options (:33) | a real head anywhere, and what it does | every machine with a face |
| `Dock` (ST/dock.rs:55-175), `Robin` (ST/robin.rs), `over` (ST/over.rs:26), `Plate` (ST/rattle_plate.rs:55-212) | how somebody comes and goes: hung, as a head, on the carriage, standing in the floor. A second person can come in the same frame later in the same score (`second_comes`, ST/cuber.rs:1087) | undoer, header, cuber, the new row at the Intake |
| `Stream` (ST/foundry.rs:98), `Crane` with its pendulum `swings` (:156-187), `runway`, `crane` (:237-257), `scrap` (:306) | running metal, cranes, what lies about | furnace, ladle, magnet |

**Systems, people through several steps, metal.** One rig can serve several places: the ladle goes by `Job.at` to the cast, the book, the pit or the end of the Line (ST/ladle.rs:363-372; the simulation says where, C/life/mill/deeds.rs:607-611).
Two rigs meet in a *place* fixed by constants (furnace and ladle, ST/furnace.rs:157-159), never in *time*: no code starts two scores on one clock. Inside one score a person goes through many steps, and they stay who they are; from station to
station they travel as a docket, a cube or a plate. The only assembly in the house is the undoer's `remake` (ST/undoer.rs:2087: limbs from two tables, wires one by one, `Deed::Fit`): the model for every product made of somebody.
Metal: MOLTEN, EMBER, `Dof::Heat` on any part, `Stream`, a flood over a lip (ST/ladle.rs:209), a trough that fills (ST/furnace.rs:546), shapes that replace one another as they are struck (forge: 6 hooks, 5 plates, ST/forge.rs:126-131), cooling steps
(ST/cast.rs:97), 15 kinds of sparks, smoke and fire (`Fx`, K/score.rs:123), wire that pays off a drum (`pays`, :493).

**What a machine costs in work.** 28 Dec, eight builders, 11:09-13:59: about 25 minutes to a first complete great machine, 170-220 steps and 28-55 pictures looked at for three to six machines each; then a second round by few hands until 23:12
before every one passed the strict look. Files of 780-2,400 lines (copyist 4,217).

| the ten most frequent mistakes | how it was found | cure |
|---|---|---|
| dice thrown inside a call on the same score | compiler, in all eight diaries | throw them first, into a local |
| arms too short for a place | strict check: more than 6 cm short (K/check.rs:180) | longer bones, or bring the place nearer |
| something jumps: habit and score move the same part, or a target runs after itself | strict check: .75 m in 1/30 s (:174) | `mine`, `rests`, `leaves`; measure from the neck, not from the face |
| triangles or painting over the budget | the trial program | fewer sides, `cast`; count part by part |
| a sound name that nobody has made | a test of the core, late | look it up in K/heard.rs first |
| the sockets the plan wants (`in`, `out.N`) are missing | when the house was put together | read K/plan.rs before `build` |
| a deed too early, or another than the plan expects | the clockwork ran on a stand-in (ST/plain.rs) | say `Deed`s last, at the moment one sees them |
| the victim smiles, looks away, or goes through a part | only by looking from where people stand | look at the face in every picture |
| a lamp inside a thing, hands burning white | pictures in the game's light | a lamp stands before what it lights |
| judging pictures of the old program after a failed build | wasted twice | check the end of the build first |

**Ten pictures that show the design language best** (S/mill/..): docs/pics/sheet.png (all makes side by side) · docs/pics/stations.png (six in the game, both houses) · docs/pics/x_sheet.png (the 49 stuffs) · docs/pics/x_lights.png (the six fixtures) ·
light/after/stations_metro_a1.png, _a2.png, _a3.png (all municipal machines in the game's light) · light/after/stations_kuro_2a1.png, _2a2.png (the black house) · hearth/pics/s.png (metal running in four ways).

## 2. Hard limits, and what they come from

| limit | where | what it means for a giant |
|---|---|---|
| painting at most 2048 x 2048, 60,000 triangles | K/check.rs:153-154 | a body 1.7 times as large each way (furnace -> 21 m) needs about 3,000 m2 of painting and fits; three times as large needs nine times as much and does not |
| a face is painted at most 480 squares = 15 m long | K/kit.rs:134-136 | longer faces are stretched and blur: divide them |
| the strict check sees only the municipal house, variant 0, 6 m long; its jump test only arms and things, never a plain part such as a hammer or a crane | K/check.rs:143, :197-203 | everything of the black house and every blow of a great hammer passes unlooked at |
| one mesh and one box to a station, with the full reach of every arm | B/mill.rs:133-149 | a 25 m machine is drawn whole from anywhere near it |
| the light round a machine: a node every 2 m of its box, asked again for one machine per picture | B/mill.rs:28, B/works.rs:999-1002 | a crane of 40 x 20 x 60 m has 8,400 nodes (the ladle 1,600): a hitch every time its turn comes |
| nothing of a machine is drawn beyond 62 m; ways 58, lamps 44, sparks 46 | B/works.rs:74, B/works_ways.rs:48, B/mill_lamps.rs:46, B/mill_air.rs:48 | an endless hall ends there unless something stands in for it |
| 250 ways, 250 switches, 250 stations to a house (u8) | K/flow.rs:20-23, :179 | today 175 ways and 48 switches (black 169 and 48), counted from the plan: **three times as many ways do not fit** |
| 64 stations in the table of durations; 64 makes on a docket, 34 of them used | C/life/mill/wall.rs:468, K/works.rs:98-147 | beyond that durations are shared and marks go to the wrong make |
| ways out have 6 names, ways in 4 | K/plan.rs:139-140 | a hub with eight mouths needs more |
| a job knows one length, 8 things, 6 heads | ST/mod.rs:123, :252, B/works.rs:434 | a press wants a width and a height; never more than six heads run a machine |
| one dock and one crane to a rig (their part names are fixed) | ST/dock.rs:55, ST/foundry.rs:257 | a machine that takes people on three storeys needs three docks |
| somebody pressed is carried as a cube, one number; only blocks and plates; between rolls nobody gets longer | K/body.rs:111, K/score.rs:700, K/bale.rs:95, K/squash.rs:179 | a bar of 1.2 x .3 x .3 m can be made today, but not sent on as one; a bar longer than the person cannot |
| ropes and chains: hose 40 links, chain 60, cable 24 | K/arm.rs:352, :359, :381 | beyond that each link only gets longer: use `strand`, or the endless chain of K/lights.rs:204 |
| 256 arms to a rig (parts u16, two bytes in the shader) | K/rig.rs:254, :372 | parts are never the limit |
| four fires light anything (the strongest near one's eye); only a make called "furnace" opens and shuts one, always number 0 | K/hall.rs:155, B/mill_air.rs:607, B/works.rs:548-549 | two furnaces fight over one fire, and of more than four fires only the four strongest near the eye shine on anything |
| 10 machine lamps, 2,560 sparks, 1,024 clouds, 190 new sparks a picture | B/mill_air.rs:35-42 | a hall of presses that all throw sparks at once shares these |
| the light out of the shaft takes galleries to be 7 m apart, counted up from the slab; lamps for 6 storeys | G/hearth.gdshaderinc:62, B/mill_lamps.rs:41 | galleries of another height are shaded at the wrong place; the hall under the slab may be as high as it likes |
| one thread makes all models | B/mill.rs:264 | 12 s for 35 stations; three times the machines is half a minute after one enters |

## 3. What has to be generalised or added, file by file

| file | smallest way | right way |
|---|---|---|
| K/check.rs:143-203 | loop over both houses and the lengths of the plan; limits by class (small, bay, giant 120,000 / 4096²); a jump test for every part that is not a drop | check every post of `posts(house)` as it stands in the plan, all variants |
| K/kit.rs:134, :279 | giants out of `cast` modules with faces up to 15 m; `shell` instead of `lathe` for large walls | stock plates: a few tiles per stuff, size and facing, shared by all large faces; density stays 32 to the metre |
| K/rig.rs:779-812 | nothing | group a part's faces by plane before comparing them (now every face with every other: probably why the stacker takes 1.3 s) |
| ST/mod.rs:123, B/mill.rs:41 | one more number (`high`) in `Spec` and in `Kind` | named sizes in `Spec`, hashed into `Kind` |
| ST/dock.rs, ST/over.rs, ST/robin.rs, ST/foundry.rs | a name prefix and a place, as `hanger::frame` has (ST/hanger.rs:36) | the same, and a storey: one rig with several docks and cranes |
| K/body.rs:111, K/score.rs:317, :700, ST/foundry.rs:31, the shader that folds people, rust/crates/bloom_mill/tests/twin.rs | three half sizes instead of one wherever somebody pressed is carried (`Pressed.size` in C/droid/pressed.rs already has three) | plus a bar that is longer than the person, with the face kept |
| ST/mod.rs, K/score.rs, C/life/mill/run.rs:440 | the giant as one rig (the ladle shows that 27 m work) | **ensembles**: a leader and members, each a rig of its own (drawn, culled and lit by itself), all scores written from one seed on one clock, and a helper by which a thing or a person leaves member A and is at member B in the same second |
| K/flow.rs:20-23, K/plan.rs:115, :139-140 | longer loops with more bays, under 250 ways | ways and switches as u16; longer lists of mouths. The save is text: old numbers still read |
| K/works.rs:98, C/life/mill/wall.rs:468 | new makes in the 30 free bits; the table to 255 | the same |
| B/mill.rs:133-149, :471; B/works.rs:999 | cut stations of more than 24,000 triangles into cells, as the ways are (`laid_out`); a wider step of light for giants | the same, and a coarse model beyond 62 m |
| B/mill.rs:264 | two threads; begin while the lift goes down | the same |
| B/works.rs:548, B/mill_air.rs:135-144 | the fires of a house in the plan, each tied to its station by id | the same, and any station may feed any fire |
| G/hearth.gdshaderinc:62, B/mill_lamps.rs:41 | galleries 7 m apart, at most six lit | the height of a storey as a number the shader is told |
| ST/idle.rs:38, K/heard.rs:245-293 | room for 300 small acts instead of 60; an entry for every new make | the same |
| the 13 places with `house.min(1)` (e.g. C/life/mill/run.rs:45, C/civ/own/mill/course.rs:119) | great houses as 2 and 3 there, and `Spec.house` stays 0 or 1 as the *style* | one table that says for each house: plan, numbers, style |

## 4. Ideas that this field makes possible

1. **The press that makes somebody into a bar.** Three storeys, 21 m: a boiler like a chest on four bone columns, its block a lower jaw. Under it a red bar, and the end of the bar is a face that looks at the lamp. A block with three different half
   sizes works today (`chamber`, `wall`, K/score.rs:801-824). Needs: the bar carried on (section 3), the body from modules, a crane over it that never stops.
2. **Six heads in the collar of the ram,** each with one syllable of the count: "one, two, three, now"; between blows they talk to whoever lies there. Needs: `throat_in` six times and a score that gives each line to its own head.
3. **When the great hammer falls, the hall goes dark,** for a blink, as if it drank the current; then only its own light from below. Needs: a blow over a certain weight dims every fire and lamp of the house directly (the fires follow a target only by 2.2
   a second, B/mill_air.rs:622, too slowly for a blink).
4. **Five pairs of rolls in a row.** The same person goes through all five, flatter each time, and looks out of the plate that slides past the visitor; the last pair writes the number. `rolls` and `nip` exist (K/score.rs:840-853). Needs: a nip that goes
   from pair to pair, and a plate that grows longer.
5. **The spine that goes through every floor.** A neck of vertebrae, 28 m, from the roof down through the shaft: it takes somebody off a dock, holds them before the machine they were meant for, thinks better of it, and sets them down three floors lower. The
   picker already hangs as far as it must and is told its goal from outside (ST/picker.rs:83). Needs: a home of its own in the house, a way of its own in the clockwork.
6. **A hall that works like one hand.** Eight presses with the same score, each a beat after the last: a blow runs down the hall like a wave, and the music is on it. Needs: the ensemble clock and a seed from outside (now one is thrown for each station,
   C/life/mill/run.rs:446).
7. **Glass cases in the control room in which the great machines stand small** and do, that very second, what the great ones do, with a small somebody in them. A score is a function of seed and second, so nothing new has to be computed for them. Needs: coarse
   models, and a stand that copies the pose of another.

## 5. Open questions, each with a recommendation

1. *One rig or an ensemble?* An ensemble for the three set pieces (great press, rolling train, line of furnaces and ladles); one rig for everything else.
2. *u8 for ways?* Settle it before the plan is drawn, for 175 of 250 are used. I recommend u16 for ways and switches.
3. *How high is a storey?* Galleries stay 7 m apart, the hall under the slab grows (a press of 21 m in a hall of 28): then the light of the shaft needs nothing new.
4. *How finely painted is a giant?* As finely as everything else, with stock plates: one stands at its foot, and it would be the only blurred thing in the house.
5. *Which products are still somebody?* Cube, bar, plate and brick keep face and voice. Wire, powder and oil do not: there the head comes off first and goes on as a head, so that the real person can always be found.
6. *New options on old machines, or new makes?* New makes with new ids (an id is for ever, K/plan.rs:15); the small towns' works stay exactly as they are.
7. *Does the black house stay lower?* In the great works no: height is what is asked for. The squashes of rule 14 then need a second switch beside `house == 1`.
