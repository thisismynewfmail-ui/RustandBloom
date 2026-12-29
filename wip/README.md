# 60 · NEWEST STATE, 29 December, 06:00 UTC (this first; everything below is older)

* **Finished and in the shared tree:** house, light, clock, screens, docs (reports in notes/reports/). **Still at work:** ways (wf_1939a707-cc7, told at 06:00 to report within 15 minutes), heads (wf_2b6ba606-f69, long tests only after upload 1). **Not begun:** copyist (scrap-integration.js, args ["copyist"], after upload 1).
* **Critical tests** (`guard show`): 376 green, 2 red, both `double::` and for the copyist.
* **UPLOAD 1 IS DONE:** 06:41, 4d2beb5 on claude/keen-planck-53i3h2 (made of 1c8d432 plus the keyhole; libraries of 069e4bd: Linux 80.8 MB, Windows 86.4 MB; mark e00010af). Start checks with exactly that: black house in works5 (23 ok), new world municipal with the counting-house (56 ok), old world bench (16 ok), 0 failed, no engine error, no nan. Old worlds bench and works5 opened, half an hour on, saved, opened again: ok. **Merged by the user at 06:42 as pull request 41: main is 1c3101a and has all of it.** (The start check of the municipal house ended at my time limit after 60 ok, 0 failed, while somebody was being put together again.)
* **At work for UPLOAD 2:** heads (wf_2b6ba606-f69), copyist (wf_e77a8c2a-705: bloom_godot/src/second.rs, the second head piece by piece; first part in at ec6e085; mark will be b2c0b446 or later).
* **UPLOAD 2:** heads, copyist, and: `courses` as an example with a line in docs/systems/scrap-works.md; docs/img/android_night.jpg shows the old lantern and rack (wants pictures of `attended_album`); sound names `arm.mill.lick` and `arm.mill.kiss` get plain ones; clock: "more is due / less is due" change next to nothing (700 kilos due, 4,000 go through). Then scrap-final.js (testing), mending, upload again.
* **Places that were no number (nan):** found and mended (1f369bc): `Animator::hit` divided by the height of the shoulders, and a head by itself has none.
* **The rare crash (task 29): SETTLED.** It was the workshop tool alone: `ResourceLoader.load(.., CACHE_MODE_IGNORE)` of a GDScript reads the very script anew that is waiting, and throws away its functions while they run (mill/ways/engine/c.gd ignore_kept: falls at once at main+fe6be3, with the engine alone). Nothing in godot/ does that. mill/screens/live/lib.gd:15 has the same line (workshop only).
* **sim.rs / laps.rs:** the picture is let in between two steps of the world on a computer that cannot keep up (`Gate::lets_in`).

# 60 · State on 28 December, 22:10 (read this first; what stands below it is older, sections 0, 1, 2 and 5 still hold)

**The user, 22:02 and 22:03, binding:** "Stop rebuilding what is done, and begin the actual integration / rest of the work, the visuals are perfect as they are. MAKE SURE THE SUBAGENTS ARE CORRECTLY WORKING ON THIS AND ARE NOT ALTERING/BREAKING EACH OTHER."

* Section 3 A is done since 16:35 (everything builds together; the gate `bin/copy takein handin` stands: notes/45_the_gate.md). No round of making machines finer any more.
* **At work** (never more than five): run wf_1939a707-cc7 (script scrap-into-the-game..js): clock (clockwork and people, tests), house (tests of the house, on foot, lift, old worlds), light (skirts and legs, speed, noise), ways (seams, the hand, the pressed ones, speed); run wf_57363d67-c1e (script scrap-integration.js, args name the jobs): screens. **Next, as places come free:** heads, copyist, slips, docs (same script).
* **Nobody breaks anybody:** `tb/owners.txt` says who may change which file, the gate refuses the rest; `bin/guard` (running) runs every test that has been green again after hand-ins and tells everybody what has turned red (`guard show`), and holds everybody who was born against the approved version 9b61704 (`h_lock`, made by `bin/locked`). What builders need from others: `tb/asks.txt`. What the lead tells them: `tb/news.txt`, `tb/banner.txt`.
* **Memory:** `bin/mem` is the ledger (13200 MB); `lb tb handin room final guard` book through it. There is no leak in the game (measured, fourteen games).
* **The user, 29 December, 00:20:** "Have a subagent also add the reclamation areas to the map as a type of place, then push that addition/fix when that fix is done." The subagent 'map' makes it twice: A on top of origin/main (worktree copy/map_main, own commit, new EDITION mark), B in the work line through the gate. When A is ready: `bin/final <commit A>` (both libraries), then a commit on top of the branch's tip with main's files + A + the two libraries, pushed to claude/keen-planck-53i3h2, its number into `pause/published` (so that `save` goes on showing it until main has it); tell the user.
* **01:00: the map addition is PUBLISHED:** 87c07bd on the branch (on top of main fd7e431, with both libraries, mark ff38a81b); its number stands in `pause/published`. `bin/now <commit>` builds both libraries at once and before everybody; `bin/publish <commit> "message"` checks them and pushes (also a later commit with scripts only). Version B is in the work line (d57744c). Still to come from 'map': the picture, and the overlap of the signs (scripts only): publish it as well. The work line has its own new mark to be given at the end (tests/bridge.rs says which).
* **THE USER, 29 December, 03:42 (binding, newest):** "Once you finish 'Clockwork, house, pages and hand controls are on their last checks.' upload to github before the heads and the rest, push once the reclamation center is fully done." So TWO uploads: (1) when clock, house, ways and screens have reported: EDITION, .uid, Cargo.lock, both libraries, `bin/upload`; tell the user what is in it and has not been gone through yet (machines in the towns, the copyist from counter to street, the book); (2) after heads, copyist, docs the second. Then the last trials (scrap-final.js), mend, upload.
* The crash (03:26, ways, KURO, _mill_feet, "malloc(): smallbin double linked list corrupted", library 02:04): leak/dbg.sh hunts it with tcmalloc_debug; leak/dbg.log.
* **THE USER, 29 December, 04:2x: "The visuals pass!"** (shown: mill/house2/pics/a_metro2.png and g_m1.png: spines, ribs, soot, the fronts on bones, 7e0fdb2). So the look of both houses as it is now is approved and locked, like that of the machines: only faults are mended.
* Finished with report (notes/reports/): light, house. What house leaves open for the last trials: no picture of the black house out of the running game; ordinary furniture in the works looks new (mill/house2/next/apply6.py: not to be used, the look is locked); whoever moves a wall, stair, machine or piece of furniture adds one to `numbers::DRAWN`.
* **THE ORDER AT THE END (the user, 22:45, binding): "Once everything is done and integrated and before final tests make another upload to the github branch once everything is integrated into the software, then do final testing."** So: (1) all jobs of the integration are in (clock house light ways screens heads copyist docs); (2) EDITION mark, `.uid` files, `Cargo.lock`, both libraries of exactly that source (`bin/final <commit>`), the game starts with them; (3) `git merge -s ours --no-ff origin/claude/keen-planck-53i3h2` and `git push origin claude/keen-planck-53i3h2`: the branch shows the whole new game; tell the user that it is up; (4) only then the final testing: whole suite, 50_asked_for.md line by line, old worlds, memory and speed; (5) whatever that brings is mended and uploaded again. No pull request unless the user asks for one.
* (older, in that order now) the whole suite of the core once; `50_asked_for.md` line by line in the running game (by drills); docs and README; EDITION mark; both libraries (`bin/final <commit>`); `git merge -s ours --no-ff origin/<branch>`, push the work line itself; tell the user that it is ready to be merged.

---

# 60 · Paused. How to go on when the user says "continue..."

Paused on 28 December 2026 at 13:59 UTC, and again at 15:42, at the user's word. All builders and every helper program are stopped. No builder had finished, so starting the old runs again with their run IDs would begin every one of them from nothing. Do NOT do that: new builders, each with the diary and the drafts of the one before.

`S` = /tmp/claude-0/s/988394540130/scratchpad

## 0. What holds for everything (said by the user on 28 December, three times, the last time at 15:42)
1. **Leftovers.** Whatever another session or branch has left about the scrap works, the reclamation plant or the yards is not looked for and not taken into account: neither its instructions nor its code, finished or not. If one runs into it, it is wholly removed and replaced by ours. In every conflict of files, versions or branches ours is the one that stays. (Main is clean since pull request 29. If a merge ever brings it back: ours.)
2. **First everything builds together, by one hand. Then fewer builders at a time.** That is section 3, and it is not to be skipped because one is in a hurry.
3. **Progress is saved all the time**: here every eight minutes (`$S/bin/keep`), on GitHub every hour, at every step of section 3, and before every pause (`$S/bin/save "what has been done"`). `save` sends the work, the notes, the tools, the drafts and the briefs; what the branch shows on GitHub stays exactly what main shows, so the user can merge it at any time and nothing in the game changes.
4. As before: `41_working_rules.md` (nothing sexual, no nudity, grown androids only, the user's human models untouched, humans not changed), no pull request unless the user asks, never `git stash`, never `cargo fmt`, no name of a model anywhere but in the lines of attribution, nobody's address anywhere.

## 1. First look: is the machine still the same one?
* `ls $S/mill $S/notes` shows folders: yes. Everything is where it was; go to 2.
* If not: it is all in the history of the branch, in a side commit whose tree has a folder `wip/`. Newest one: `git fetch origin claude/keen-planck-53i3h2 && git log FETCH_HEAD --format='%H %s' | grep "Kept for later" | head -1`. Take it out with `git archive <commit> wip | tar x -C <a new folder>`: `wip/notes` -> `$S/notes`, `wip/bin` -> `$S/bin`, `wip/drafts` -> `$S/mill`, `wip/workflows` = the briefs. The work itself is the parent of that commit: `git checkout -B claude/keen-planck-53i3h2 <commit>^`. To be made again: `$S/pause/by` (the lines of attribution, from the reminder in the conversation), `$S/pause/not_out.txt` (a few of the user's phrases that must not go out), `$S/pause/seen_main` (`git rev-parse origin/main^{tree}`), `$S/pause/drafts.py`, `plain.py`, `stations.py`, `diaries.py` (they are in `wip/bin`), `$S/mill/dolls` (`cargo run --example people`, words in `$S/bin/bodies`), the old world for the test of old saves (`$S/oldworld/bench`: a world made with the libraries that are in godot/bin now, before they are replaced), the build folders.

## 2. Git
* The local branch stands on our work. Main (2dcff78, after pull request 29) is taken in already, without one of our files being changed: from here on `git merge origin/main` is an ordinary merge and right. `save` says LOOK when main holds something new.
* Main starts (tried at 15:44, forty seconds without a window, no error). It has the old small yards; the unfinished plant of the other session is out of it.
* **When all is finished**: `git merge -s ours --no-ff origin/claude/keen-planck-53i3h2` (takes in what the branch shows), then push the work line itself: `git push origin claude/keen-planck-53i3h2`. Only then does the branch show the new works. Then tell the user that it is ready to be merged.

## 3. How to go on: one hand first, then few
What went wrong: twenty-five builders on four processors, all writing into one tree. The shared library was last built at 05:29 and the core's tests at 12:10; every build after that fell over something that somebody was in the middle of, and everybody waited.

**A. One hand, until everything builds together.** The lead alone; no builder is started before A is done.
1. `$S/bin/keep` on (not `fair`, not `pool`: there is nothing to share out yet).
2. The drafts go into `bloom_mill`, in a private copy first (`$S/mill/lead`, three seconds a check), in this order: what all of them share (`kit.rs` from throat; `rig.rs`, `score.rs`, `phrases.rs`, `station/idle.rs` from takers and gardener, joined by hand line by line, because the tree has moved on since; `squash.rs`, `bale.rs` from pressed), then the stations of the table in section 4, one folder after another. `python3 $S/pause/stations.py` shows which version of what is the newest. After each folder: `mill check` for its stations. Then the whole crate into the tree.
3. `cargo check` for the core, then for the bridge, until both are clean. Known last errors (some mended since): `life/mill/bargain.rs:327` borrows `self` twice, `bargain.rs:17` `Skill` by a private name, `life/mill/wall.rs:257` `is_big`, `life/double.rs:1949` field `left`.
4. `tb --check`, `lb lead`; the game starts out of `$S/play_lead` without an error; one picture from the street and one from inside the works; the tests of `life::mill`, `civ::own::mill`, `anim`, `droid`; the two older tests that never had a result, each alone.
5. `$S/bin/save "Everything builds together"`.

**The gate, from then on.** Nobody writes into the shared tree by hand any more. Everybody works in a copy of the sources of their own (`git worktree`, sources only, no build folder of the core) and hands in with one tool, to be written and tried as the last thing of A: `$S/bin/handin <copy>`: one at a time (a lock); lays the difference over the tree (three-way); `cargo check` for `bloom_mill`, core and bridge; clean: commits it, and whoever asked goes on; not clean: takes it out again whole and gives the errors back. So the tree builds at every moment, and every shared build is one that everybody can use.

**B. Into the game: at most four builders.** (1) flow and people, (2) house and ways, (3) stage, air and light, (4) screens. Done when one real android goes from the Intake to the end of the works in the running game, seen in pictures, and is found again by name.

**C. The machines: at most four at the same time**, in private copies of `bloom_mill`, without any shared build: first the two that are not begun (gills, interview), then what each was busy with (last column of the table), then a round with fresh eyes over pictures of every station and every option.

**D. The last round**: section 5.

At no time more than five builders altogether, one compiler of the core, two pictures being drawn. If a shared build fails twice running, everybody stops until it is mended.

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
