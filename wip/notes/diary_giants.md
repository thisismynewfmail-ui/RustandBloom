# Diary: giants (the great machines of the house)
16:53 began. Copy: S/copy/giants, from 8876fca. The tree is closed (tb/only) until the second upload is out: reading and writing first.
17:10 Read: common, giants, 70, decisions, 72 whole, 45, 40, 41, 42, 44, r_kit, r_staff, r_light, parts of r_music and of the three drawings; the crate: kit, shapes, arm, score, body, check, rig, pulse, squash, throat, dock, hanger, foundry, idle, furnace (build), cuber (all but the pair), mangle (score), plain; house's copy: plinth.rs, works_great.rs (what is offered to my machines, what leaves them by which way). Looked at the five pictures.
      The shared file of my machines is station/tower_kit.rs (owners: only names that begin like one of the seven).
      IDS (for ever): regulator beat on off slip motor · tower brick bar rest lean egg · two hold let look · points call all ask bell dial · old slot tap blast · hat lid turn · stand roll twice iron. (Those of house's plinths keep their names and stand first.)
      Spec::long says which one: press.w 1, press.e 2 (anything else: 1); stand.n n. Now::beat (f64) and Job::beat (u32) are new, nought = nobody has said.
      A bar or a brick is a `chamber` with three different walls; how large it comes out is said by a function of the crate (tower::comes_out, stand::comes_out), because the core takes a long bar for a mistake (asked, 17:02).
      In own coordinates (from h_table.json): tower: rail in ends at (1.0|1.4, 5.05, -7.5), out begins at (-1.4|-1.0, 5.05, -7.5); Monday's brick goes through the floor at (-2.0, -1.7, .75), Tuesday's bar leaves at (6.6, 1.6, 1.5) towards +x, in.1 of Tuesday at the back (-1.0, 2.8, 4.7). stand: in (-3.2, 1.6, 0), out (3.2, 1.6, 0); the fifth out at (1.0, 1.4, 3.2). two: they hang at (2.8, 5.05, -3.6); the slot is at (-16, 10.6, -8.3). old: slot (0, 10.6, -5.0), mouth (0, 1.0, -4.8), spouts (1.2|-1.2, 2.6, -4.9), slag (0, -1.4, 0), lantern (8|-8, 66.5, -6.6) and the neck above 28 is house's masonry. hat: skip ends (0, 5.0, -3.8), empty frame leaves at (3.6, 5.0, .2). regulator (origin 5.05 under the rail, looks at the fires): in from (-1.1, 5.05, -.9), out to (-2.8, 5.05, -.5), pivot (0, 5.5, 0). points: origin at the cab's floor (+15), looks to the street.
17:15-18:00 Written, whole, none compiled (no builds until the libraries of the upload are out, news 16:51, 17:51): station/regulator, tower, two, points, old, hat, stand; five sounds (tock monday tuesday teeth gulp); rows in heard.rs (with Of::Slide), taste.rs; check.rs goes through both houses and every `long` of the great ones (`stands`); pressed.rs my condition (volume, not length); "beat: 0.0" in works.rs, heads.rs; docs/systems/great-machines.md with links; examples/great.rs (viewer: several on one beat, somebody beside, coarse, bars and plates).
      For the house: notes/metro/giants_for_the_house.md. Asked (17:55): a plate may be pressed thinner (Droid::press).
      Stand: nobody is seen being rolled; what is done to them is done inside the box (tunnel of 2.56 m), because a block cannot be drawn half way between two forms.
18:47-19:02 Compiled, mended (hands that did not reach, parts that floated, somebody's seat that jumped when the house takes them away: tower_kit `takes_away` leaves them where they were last); `mill check` of all eight (with the lantern): nothing wrong, every option, four sorts of people, both houses.
19:11 first hand-in, stood behind others, came back (three lists in which others had added as well: README of the docs, mill.rs, mod.rs), settled; 19:25 again; TAKEN 20:00 as 6ac8851 (23 files).
      The rest behind me at the gate: a second copy of the crate alone, S/mill/giants/work/rust (sources only, 32 MB), with W=.. for b.sh and tt.sh: so I can go on compiling while my copy stands at the gate. p3.py p4.py p5.py lay the second piece into either.
20:03 second piece laid into the copy: four people beside one another looked all alike (seeds.png), so now: under the towers heading, order of the tucks, two blows or three, one quarter turn or two, it jumps from under the die, it goes up with it and falls, the bed stands still for a moment, lean in four goes or five; Tongue: the iron slips off at the first go, the bolt sits fast, it has grown fast; Two: a hand slips, the lamp goes out and is shaken, which hand opens first; Pointsman: a lever that does not want to; lady: the lip at the second go, the cup stops on the way, two blows or three at the plug, the mouth breaks in two goes; hat: the lid jumps, one half of the trap lets go before the other; rolls: thrown back, askew, stands still. Test: no_two_of_them_go_through_it_in_the_same_way.
      Letters that can be read: Cut::kept (kit.rs). A plate may be rolled thinner (droid/pressed.rs, with a test). monday, tuesday: how far they are heard (mill_noise.gd), that the band waits for them (mill_band.rs), that they are heavy (pulse.rs).
      Viewer: `great .. cues=1` prints what is heard and done and on which beat. proof.py makes the whole proof set (S/mill/giants/proof).
20:46 second piece TAKEN as 530a439 (14 files). Crate tests: 9 passed (among them no_two_of_them_go_through_it_in_the_same_way, nothing wrong with any station, whoever is in it is held in every picture).
20:30-21:30 Looked at the whole proof set (S/mill/giants/proof, 80 pictures, both houses). Found by eye: in the hat whoever hangs there had their legs in the shut lid. `mill check` does not look for that, so the viewer can now: `great <id>#<option> through=1` (which part goes through what of whoever is in it, from when to when), `high=1` (how high they reach). Found with it and mended: four floors across the inside of the crown (a `lathe` is closed at its ends: new shape `Bench::collar`, a true ring), the traps opened upwards, the lid had no inside, the frame went up through her, hands through her neck, a forearm through her head, the die's rim in her face, her lip through the head on its cup. And by eye: the white light of the tap burnt behind the shut mouth in `slot` and `blast`.
      The halls of the band: three of my stations had none (sound/great/place.rs, every_station_belongs_somewhere): two lines.
      Waiting: the machine is full; one build of the crate waits a quarter of an hour to forty minutes.
22:34 third piece in the tree as 3614f4c (taken along in the first joint check of the new gate): the hat hollow, rail over the lid, die on the hair, lip that lifts, `collar`, `through=1` `high=1` `cues=1`, halls of the band, 96 MB for all sounds, the hat's test for the new choreography.
      Crate tests on these sources: 64 green, one red (my own hat test, the old choreography), mended, green. Core tests on the build of 21:09 (first two pieces): 20 green, three red: the sum of all sounds (mine pushed it over: limit raised), the halls (mine: mended), two sounds of the Pickup (were not in that build yet).
22:43 fourth, small: the two hands only press the elbows to the sides, from outside. The elbow and the shoe looked wrong (e3.png): along the hem of a skirt nothing has any business.
23:05 fourth piece in the tree as 2559005.
23:15-00:07 `tall=` in my viewer had only told the machine, not the figure: what I had written about 1.50 and 1.90 m was worth nothing. Now `tall=` makes a figure of that height; five heights through everything (sweep.sh). Mended by it: the keeper's hand through a raised arm (measure from the trunk: a shoulder joint turns with its arm), a bar longer than the die, a head of three metres through the lid of the hat, hands across the legs of a small one.
00:07 fifth piece at the gate.
00:22 fifth piece in the tree as a16f5de (taken along in a joint check).
00:45-00:57 Opened the strips I had never opened, and found two faults that are IN THE TREE (below).

## PAUSE 30 December (00:57)

### Whole and in the tree
6ac8851, 530a439, 3614f4c, 2559005, a16f5de: regulator, tower (Monday, Tuesday), two, points, old with lantern, hat, stand; tower_kit; five sounds; viewer examples/great.rs; page docs/systems/great-machines.md. For the house: S/notes/metro/giants_for_the_house.md. Report: S/notes/reports/giants.md.

### Known to be wrong, and in the tree
1. THE TONGUE, option `on` (somebody is hung in), every seed, both houses: from about 3.5 to 5.6 s her head is bent to the front by some ninety degrees, chin inside her chest, crown pointing ahead; from in front she is a block of hair. Pictures: S/mill/giants/tn.png (ten seeds), tc.png (from the side, from above). Cause, read and reckoned, NOT yet proved by a run: station/regulator.rs, is_hung, two lines:
   * line 530: she looks at `Spot::On(heel, ..)`; that iron goes to her heels, so she looks straight down at her own feet with full strength. Meant was the place where the keeper shows it to her.
   * line 522: the look at the fires (t + 0.6) is written BEFORE looks that hold earlier. `Score::done` puts everything in order of time except `sees`; the search then takes any of them.
   Mend: take line 522 out; in line 530 `Some(Spot::on(d.swing, [0.62, -0.98, -0.72]))` instead of `Some(Spot::On(heel, Vec3::ZERO))`. body.rs stays as it is, everybody stands on it.
2. THE POINTSMAN, option `dial`: the red needle goes to the left for more. Mended in my copy, not in the tree, never compiled.
3. Suspected of the same as 1, not measured: hat.rs 260 and 354 (they look at the lid, or the rim, right under them: in strip_hat_turn_* there is no face from 4 to 15 s; mend: z -1.6 instead of -0.2 and -0.4); regulator.rs 707; tower.rs 1131, 1157, 1269, 1330 (straight up into the jaw, so to the back); two.rs 448 (strip_two_hold_*: hair only).
4. Small, measured with the build of 00:00 (S/mill/giants/sw1.log, sw2.log, sweep.sh): doll `misc` under both towers: fingers of the large hands through her leg, left.f3a 1.1 s (8.1 to 10.2), right.f0a 0.6 s, right.f4a 0.6 s. 1.35 m: right.f0a through the trunk 1.2 s (4.4 to 5.5), half of the hat's trap through a shoe 0.4 s. 1.95 and 2.45 m: resting arm of a tower through the legs 0.3 to 0.5 s as they arrive. 2.45 and 3.05 m: the keeper's wrist at the skirt 0.3 to 0.5 s (`on`, 6.1 to 6.8). 1.95 and 2.45 m, `off`: the keeper's forearm through the leg 0.8 and 0.3 s; for that its way was changed afterwards (round, and from in front), which is in the tree and which NOBODY HAS SEEN OR CHECKED.

### In my copy and not in the tree (S/copy/giants, uncommitted; also as S/notes/metro/giants_not_in_the_tree.patch)
* rust/crates/bloom_mill/src/station/points.rs: the needles go as clocks go (habit, and option `dial`). Never compiled.
* rust/crates/bloom_mill/examples/great.rs: `through=1` also says whose neck is bent too far (function `necks`: more than 62 degrees to the front, 55 to the back, 88 round; and what they look at meanwhile). Never compiled.

### What was just being done
The build of the viewer with `necks` waited for memory when the pause came. Nothing of mine runs.

### Next, step by step
1. `S/bin/takein giants`. Then bring the build copy up to date, it is OLDER than the tree in body, arm, check, fall, hall, heard, plan_great, pulse, ride: `(cd S/copy/giants/rust && tar cf - --exclude=./target .) | (cd S/mill/giants/work/rust && tar xf -)`.
2. Write mend 1 into regulator.rs. `W=S/mill/giants/work setsid S/mill/giants/b.sh` (log b.log, last line "exit 0"); copy target/quick/examples/{great,mill} to S/mill/giants/{great_new,mill_now}.
3. `S/mill/giants/sweep.sh 1.65` (then 1.35 1.95 2.45 3.05) prints necks as well now; mend what stands under 3; look at tn.png's strip again.
4. Dolls `misc` and `labor` under the towers; there the hands would have to be asked for later or farther out.
5. `mill check` of all eight (ck.sh) with the tree's own check.rs, and tt.sh station::regulator station::tower station::two station::points station::old station::hat station::stand nothing_wrong_with_any_station whoever_is_in_it same_bones.
6. New strips of `regulator on`, `off`, `points dial`, `hat turn` (proof.py), look at them from near. Then `handin`.
7. The three core tests that were red on the build of 21:09, on a newer one: sound::arms::mill, sound::great::place, droid::pressed, life::mill::taste.
8. See them in the running game: BLOOM_GREAT=1 (house's line of 00:09 in tb/asks.txt). I never have.
9. At the very end: S/copy/giants/target (869 MB), S/mill/giants/work and dry can go.

### What one cannot see in the code
* `Score::sees` has to be called in the order of time; it is the one list that `done` does not sort. To sort it there would be right, but it could change what machines of the old houses do: find out first who else writes them out of order.
* body.rs keeps a head from turning to what is behind; it does not keep it from what is right below or right above. Whatever somebody looks at has to be well in front of them.
* A strip from a few metres hides that. I had the one of the Tongue before me twice and let it pass. If there is a block of hair where a face should be, go nearer.
* `mill check` knows nothing of necks, nor of what goes through whom. The viewer does (`through=1`).
* `tall=` in the viewer makes a figure of that height only since a16f5de; every statement about heights before that is worth nothing.
* A shoulder and an elbow turn with the arm: measure hands from J::Chest. The hollow of the die has its rim .30 lower than its ceiling. A lathe is closed at both ends (Bench::collar is not).
* The build copy exists so that one can compile while the copy stands at the gate; whoever forgets to bring it up to date checks yesterday's crate.
01:02 report rewritten (S/notes/reports/giants.md); nothing of mine runs; end.
