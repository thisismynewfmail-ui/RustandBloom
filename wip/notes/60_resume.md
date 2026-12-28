# 60 · Paused. How to go on when the user says "continue..."

Paused on 28 December 2026, 13:59 UTC, at the user's word. All six groups of builders and every helper program were stopped by the lead. No builder had finished, so starting the old runs again with their run IDs would begin every one of them from nothing. Do NOT do that: start new builders, each with the diary and the drafts of the one before.

`S` = /tmp/claude-0/s/988394540130/scratchpad

## 1. First look: is the machine still the same one?
* `ls $S/mill $S/notes` shows folders: yes, the same machine. Everything is where it was; go to 2.
* If not: everything below lies in the history of the branch, in a side commit whose tree has a folder `wip/` (its message begins "Kept for later"). Find it: `git log --all --oneline | grep "Kept for later"`. Take it out with `git archive <commit> wip | tar x -C <a new folder>`: `wip/notes` -> `$S/notes`, `wip/bin` -> `$S/bin` (make them executable), `wip/drafts` -> `$S/mill`, `wip/workflows` (the briefs). The work itself is the parent of that commit: `git checkout -B claude/keen-planck-53i3h2 <commit>^`. What has to be made again: `$S/mill/dolls` (`cargo run --example people`, words in `$S/bin/bodies`), the old world for the test of old saves (`$S/oldworld/bench`: make a world with the libraries that are in godot/bin now, before they are replaced), the build folders.

## 2. Git, before anything else
What the branch has on GitHub (its tip): exactly the files of 9b61704, that is main before pull requests 27 and 28: the last complete version of the game, whose sources and libraries belong together. Our whole work is in its history: the second parent of the tip is the side commit with `wip/`, and the parent of that is our work (9bbecde, "Paused: everything the builders of the scrap works had written until now").
* Here, the local branch stands on our work (its files were never touched by the saving).
* `git fetch origin main claude/keen-planck-53i3h2`, then `git merge -s ours origin/claude/keen-planck-53i3h2`: that takes main and the tip in without changing one of our files. This is right because pull request 27 is about the scrap works and nothing else (three commits, looked through on 28 December: world/rigs, world/rig.rs, droid/crew, droid/press.rs, life/engine.rs, life/gloat.rs, life/mill/*, sound/foundry.rs, civ/own/well.rs, civ/track.rs, ui/engine.gd, ui/plant.gd, docs reclamation.md and machines-with-joints.md, and the lines that hang them in), and the user has said that ours replaces it wholly.
* If main has moved again since 8f1ef8a: after that merge, `git merge origin/main` in the ordinary way.
* Main at 8f1ef8a does NOT start: `sounds.gd:285` calls `foundry()`, which the libraries in godot/bin do not have (they were never rebuilt for pull request 27, whose own message says that its tree does not build). It cannot be built from its sources either: when 28 was merged on GitHub, the places where both had changed something were settled by dropping both sides, and with them `mod mills;` in `bloom_godot/src/lib.rs`, which `world.rs:67` needs (and in the test `it_is_seen_to_or_it_is_put_off` of `life/owners.rs` the loop and what it asserts). c37b3d8 and 9b61704 start without an error (tried on 28 December, 14:10, without a window). The user was told, and told that merging the branch as it is now puts main back to 9b61704.

## 3. Why it went slowly, and how to do it better
Twenty-five builders shared four processors. The shared library was last built at 05:29 and the core's tests at 12:10: every build since fell over something that somebody was in the middle of. Most of the builders spent the last hour waiting. So:
1. **The lead alone, first**: hand in the finished drafts (table below), then get `bloom_mill`, the core, the library to compile, with nobody else at work. Last known errors (13:42 and 13:46, several of them mended since): `life/mill/bargain.rs:327` borrows `self` twice, `bargain.rs:17` imports `Skill` through a private name, `life/mill/wall.rs:257` `is_big`, `life/double.rs:1949` field `left`.
2. **Then the way into the game** (few builders, one at a time at the compiler): flow, people, house, stage, ways, screens, until one real android goes from the Intake to the end of the works in the running game.
3. **Then the machines** in private copies of `bloom_mill` (no shared build needed), six to eight builders at a time.
Helpers: `setsid nohup $S/bin/keep 40000`, `$S/bin/fair 700`, `$S/bin/pool` (each with its output in `$S/tb/`), `$S/bin/how <runs>` shows what builders are doing. `keep` commits every eight minutes; it was stopped too.

## 4. Who was where
Diaries: `$S/notes/diary_<group>_<name>.md` (everything they said and did, in order). Briefs: the workflow scripts scrap-ground-2, scrap-heads-2, scrap-stations, scrap-works, scrap-world.

| builder | own folder in $S/mill | in the shared tree | only in the folder (hand in first) | was busy with |
|---|---|---|---|---|
| ground: held | held | milled.rs, held.rs, laid.rs | | waiting for a build to prove it |
| ground: pressed | pressed | squash, bale, pressed.rs, shader | squash.rs, bale.rs (newer) , core/pressed.rs, shaders/pressed.gdshaderinc | loose bits of whoever is pressed; tests of the crate |
| ground: air | air | mill_air.rs, shaders | | wants to prove fire, smoke and light in the real house |
| ground: sound | sound | mill_noise.gd (same), heard.rs, sound/arms/mill | | recordings: stopped by the lever, from the street, talk beside a press |
| heads: throat | throat | throat, head_lamp, head_signal | throat.rs, head_lamp.rs, head_signal.rs, head_try.rs, kit.rs (all newer) | last jumps: elbow late in `hit`; blades turning at night when a head goes in or out |
| heads: indoors | counter | head_till, head_terminal, head_fortune, head_bell | head_fortune.rs, head_bell.rs (a little newer) | whoever has given up leaves out the same as whoever is quiet |
| heads: rows | racks | head_rack, head_frame, head_post, head_niche, head_heap (13:59) | | handed in; waiting for the core |
| heads: copyist | copyist | copyist, copyist_score | both newer: 1228 and 2989 lines | voices in the glass, pilot flame, eyes that look, her struggle |
| heads: door | door | life/doing.rs, attended.rs, the bridge's heads.rs | | waiting for the library |
| heads: double | $S/double | life/double.rs, another.rs, ui/another.gd | | waiting for the build |
| stations: street | front | weigh, receive | hang.rs 1063, tally.rs 1561 (stand-ins in the tree), weigh.rs, receive.rs (newer) | tally's search as an opera is done; its other options to be looked at |
| stations: entry | auntie | sorter | strip.rs 2347 (stand-in in the tree) | strip in the black house. **gills and interview not begun** |
| stations: apart | takers | undoer | pull.rs 1170, header.rs 1534 (stand-ins in the tree); small additions to rig.rs, score.rs, phrases.rs, idle.rs | check of the header |
| stations: veins | heart | drain, lamps | unwind.rs 1080 (finished, checked), scullery.rs 1165 (first version, stand-ins in the tree) | a second, better scullery: sc_a.rs is its first half |
| stations: skulls | skull | headline, exam, wipe, quiet | | on the roundabout every word went to whoever got on last: to be given to whoever says it |
| stations: hands | gardener | vault, graft, hopper | rebuild.rs 1470 (stand-in in the tree), hopper.rs (newer) | an arm that jumps in the crop |
| stations: break | crush2/b (newest), crush | jaws, shredder, mangle | cuber.rs 1120 (the tree has the old one of 321), jaws.rs, shredder.rs (newer), mangle.rs in crush | an idle act for Grandfather |
| stations: fire | hearth | furnace, ladle, magnet, forge, foundry | all five newer (13:40 to 13:53) | the ladle anew from its measures on; magnet |
| works: iron | moulds | cast, book | stacker.rs 1513 (stand-in in the tree), cast.rs, book.rs | close-ups of the wall; the stacker's tray and hand |
| works: house | building | civ/own/mill.rs and mill/{course,cut,inside,numbers,rails,street}.rs | building/fits.rs, b_fits, b_check, b_view (trials) | tests of the house, asked outside the core |
| works: flow | flow | life/mill/{run,deeds,routes,fitted,ledger,proofs}.rs | flow/core/trial (a trial of the real clockwork, black house) | everything dated by the works' own clock, however long the step |
| works: people | crew | life/mill/{crew,victims,desk,shop,talk,ask,words,taste,bargain,brought,counters,own_hands,wall,slips,loose,lives}.rs | crew/new/say.rs | how often a station asks what there is to do; waiting for the library |
| world: stage | stage | bridge works.rs, works_trial.rs, studio_tour.gd | | a tour through the works of a real town |
| world: ways | ways | works_ways.rs, works_goods.rs | works_many.rs (draws many as one) | the module for many, two functions added to the sheet |
| world: screens | desks | ui/works_*.gd, works_pages.rs | desks/godot/scripts/ui/works_iron.gd (19 lines differ) | had just taken out the old yard's bridge functions |

**Of the 34 stations of the works**: 22 stand complete in the shared tree (weigh receive sorter undoer drain lamps headline exam wipe quiet vault graft hopper jaws shredder mangle furnace ladle magnet forge cast book), 10 more exist as whole drafts (tally hang strip pull header unwind scullery rebuild cuber stacker), 2 are not begun (gills, interview). All eleven kinds of machine that run on a head, and the copyist, have a whole first version in the tree.

## 5. Open, for the last round
* `50_asked_for.md`, line by line, in the running game. Nothing of the new works has been seen in the running game yet, apart from trials in the studio.
* Three older tests (life::bay `the_smith_does_it_for_one_as_well`: green at 11:05 and 13:11; life::owners `it_is_seen_to_or_it_is_put_off` and `forty_days_of_it`: still without a result: the batch they were in ran out of time twice; run them alone, `AGAIN=1`).
* Old worlds with a yard in them; docs (new page scrap-works.md, the pages named in the summary, every new `.rs` named); README; `.uid` files; EDITION mark; both libraries with `$S/bin/final <commit>`; pictures of every station looked at again with fresh eyes; pictures to the user.
* No pull request unless the user asks. Tell the user when it is ready to be merged; until then the tip on GitHub has to be a state that starts.
