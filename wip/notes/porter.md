PORTER AND MAGPIE: both are finished and in the tree (last hand-in e83ca44, 17:48), and in the upload of 18:45 (libraries from 3a447a6). S below is /tmp/claude-0/s/988394540130/scratchpad.

**WHAT IS THERE**
- **The porter** has the options one, all, hold, carry and back. Six arms ride on a rail, and he has two of his own; no two came from the same person. He has 185 moving parts, 41,600 triangles and 231 lines. By himself he rings, counts, knocks, rehearses and looks out, while the arms on the rail do other things. When somebody comes he lifts his cap to them.
- **The magpie** has the options eye, magnet, last, dear and nest. She has 141 parts, 33,000 triangles and 169 lines. By herself she sorts, whets, admires, scolds, dozes and strolls.
- Both come in both houses and three variants. They have eleven sounds of their own that are heard once and one that goes on.
- **Today's last piece** came from measuring the motion picture by picture instead of looking at stills. Mended:
  - Jumps of up to 4 m whenever a job began in the middle of an idle act.
  - The porter's elbows, which turned over within one picture (1 to 2 m) when a hand passed right under its own shoulder.
  - The bird's neck and the porter's spine, which turned about themselves (560 and 44 times in one set of test runs).
  - A cap that snapped round.
  - Arms on the rail that passed close before whoever stands there; now only the glove that opens a fist comes near.

**HOW THAT WAS SEEN**
- **Tests**, on exactly the files handed in, in my trial crate against a frozen copy of the rest. All green:
  - mine: `station::magpie_score::tests::what_they_have_is_taken_once_and_goes_on` and `there_is_always_something_to_say`, each for both machines;
  - the row's: `every_thing_is_taken_once_while_the_machine_has_it_and_goes_on_to_the_belt`, `the_belt_and_the_slot_are_free`, `nobody_is_too_large_or_too_small_for_the_row`.
- **The strict check** (`mill check`), widened to every option, both houses, all variants and ten people each (0.95 to 2.6 m, some without arms or legs): nothing wrong with either.
- **rig.rs, before and after:** all 55 makes in the frozen copy, every option, both houses, and idle. Every part is in the same place to the bit (S/mill/porter/sums_old.txt, sums_new.txt). Only porter and magpie ask for the new behaviour.
- **Film strips** of every option in both houses, made again between 17:17 and 17:33. I looked at all but porter_all_0 in this last state: S/mill/porter/strips/.
- **Running game with real people and things** (upload library, METRO): S/mill/porter/lg/sheet.png. An astronaut with a bag stands before the porter ("hold"), and a woman stands under the magnets.
- **Running game, a METRO town without pictures** (older library): Marigold, awake, went through the porter ("all", 11 s) and the magpie ("eye", 13 s) and on to the end (S/mill/porter/walk/blind.log).
- **Seen by others, not by me:**
  - locks: 14 of 14 things on the belt and nothing left with her; `every_machine_asks_only_for_what_there_is` green.
  - intake: 15 of 15 things in the black house; every lever of the five pulled; the two long tests of the row green.

**WHAT IS NOT DONE, OR WAS NOT TRIED**
- In the running game I saw only the first 7.5 s of "hold" and about 7.5 s of "magnet", in METRO. The machine was too busy for more, so the bag being emptied, the finger-by-finger fight and the black house I know only from the strips.
- The tests of the real crate ran on an earlier state of today (9 of 10 green; the red one was about the other three machines), not again on the last one. `the_script_knows_them_by_name` I did not run.
- Small things left:
  - an elbow still goes up to 0.5 m within one picture;
  - the bird's neck still turns a little in quick swings (some 130 times, mostly 25 to 45 degrees);
  - both stand rather dark in the house, lit mostly by their own lamps.
- `porter_idle::plays` does the same job as `rattle_plate::plays`. Mine also handles parts an act has claimed for itself (`Score::mine`), so the two could become one.

**FILES**, all in /home/user/RustandBloom/rust/crates/bloom_mill/src/station/
- porter.rs: his body, his lines, his options and how he stands there.
- porter_hands.rs: the eight arms, the gloves, and how a glove holds anything from a needle to a sack.
- porter_score.rs: everything he does, in a job and by himself.
- porter_idle.rs: how what both do by themselves gives way to a job and comes back.
- magpie.rs: the bird, nest, tree, looking glass and magnets, and her lines.
- magpie_score.rs: everything she does, and my two tests.
- Changed besides: ../rig.rs (`fn string`), mod.rs, the core's sound/arms/mill.rs with mill/once.rs and mill/going.rs, and one line in godot/scripts/mill_noise.gd.

**FOR BENCH AND PROVING**
- **Measure motion; stills hide it.** My tools are in S/mill/porter/try/src/main.rs: `speeds`, `seams`, `flips`, `crosses`, `writes`.
- **Elbows:** an arm turns about the up and down of its foot. A hand that passes right under or over that turns the elbow over, so bow round it.
- **A neck (`Look::Spine`)** needs `k.shortest.push(arm)`, or its joints turn about themselves.
- **`Score::heeds`** needs its calls in the order of time.
- **`check::moment`** works each picture out afresh. For motion, use `solve_into` with a frame that stays, as the game does.

**THE BEST PICTURES**
- S/mill/porter/lg/sheet.png (the running game)
- S/mill/porter/hero_magpie.png
- S/mill/porter/hero_porter.png

My build folder is deleted and nothing of mine is running.