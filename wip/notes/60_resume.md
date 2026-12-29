# 60 · STATE, 29 December, 15:30 UTC (this first; everything below is older)

* **16:42, THE USER, BINDING:** as soon as the Metropolis works are done, push the finished parts BEFORE any extensive or final tests; the user plays and tries to break it as well (70, point 19). The same goes for every upload from now on.
* **16:49: upload 2 is being made from 8876fca** (metro/up2_commit; message metro/up2_message.txt): `bin/now` (background bdydcvy1k), then eng/up2.sh prep on 4.6.2, 4.7.1, 4.8 and a run on 4.6.2 (background bsvroy48r, eng/logs/up462.log). Then: `bin/upload 8876fca "$(cat metro/up2_message.txt)" dry`, then really; remove tb/only and tb/upload_first, open the tree in news.txt. NOT in it: porter's mending of the jump at the beginning of a job (next upload).
* **16:51: pages (wf_fe48e4cb-15e) and giants (wf_049afc9c-0d6) started.**
* For the final testing, ended by me for the upload: heads' four days in the running game (drill=attended_day hours=17, both capitals, new world and works5), locks' film works_k2 (black house). heads' day without the game: ten of eleven sorts used by townspeople by themselves, in both capitals.
* **The user answered: they start the game with a Godot of their own.** That fits the crash that was found (engine 4.5 to 4.7.1). **The user has merged the fix (PR #46, e9473d8, about 15:59): main has it.** Asked now: does it still fall with the new version. If theirs is 4.8 or it still falls: `logs/ended_early.txt`, then section P3 below.
* **heads is through** (reports/heads.md; 70 of 71 green, the last one, a heap of 96 at the edge of a town, waits for its build). **Open from it, and the lead's:** in a day of Kurogane townspeople used only five of the eleven sorts by themselves, because hardly any till, terminal or answering box has anybody AWAKE in it (1 to 2 of 14, 0 to 3 of 16, 0 to 2 of 9). The user wants most of them switched on.
* **copyist is through** (reports/copyist.md, 15:39): film shown to the user at 15:27; 87 tests green. **For the final testing, not played through in the running game yet:** `drill=double_below kinds=moved,gentle,knows,other,voice fast=8` (settles what stopped run12), `drill=double_kept`, `drill=double_others`, and all of it with `culture=3`. Handed in by the lead: README, carts-and-boats, .uid of drill_double, drill_intake, drill_plenty, plenty.
* **`tb/upload_first` exists since 16:33** (the tests of the upload go before all, the builders of the great works last; `bin/fair` reads it): REMOVE IT when upload 2 is out, and `tb/only` as well (since 16:42 only porter, intake, locks, heads may hand in), and say in news.txt that the tree is open.
* **Upload 2, the last steps:** intake says the commit in asks.txt -> `bin/edition lead` (writes the new mark into lib.rs and game.gd), hand in -> `bin/now <commit>` -> start on 4.6.2, 4.7.1, 4.8 and Wine -> old worlds -> `bin/upload <commit> "..." dry`, then really. The user plays with a Godot of their own: 4.6.2 and 4.7.1 come first.
* **Six briefs for the great works are written** (notes/metro/briefs: common, table (begun 15:33), bench, proving, pages, riders, staff, order, control, light; started with workflows/scripts/great-build.js and the names in args); `house.md` is written when 72_house.md is there.
* **The row of five** (intake, porter, locks): all in the tree behind `WITH=row`; whoever has 15 things goes through all of it in the running game and nothing is left with them. Waiting for: the switch out, then the libraries of upload 2.
* **Begun 15:25:** wf_6c03e702-e1a (metropolis-early.js, motion and music). `light` is ready in the same script and waits for a free place.
* **Giant works:** both contracts are done and read by the lead: 73_goods.md (22 things, 7 workshops, 13 machines; its seven questions: yes to all) and **72_house.md, "the Balance"** (15:46; everything it asks otherwise: yes). Decisions 33 to 44. **At work:** motion, music (wf_6c03e702-e1a), table (wf_38b7d707-f39), house (wf_ea867889-b7c, first the plan with nobody in it, in bloom_mill; hands nothing in that touches flow/plan/works/toy before upload 2 is out). **Next, as places get free, in this order:** light (needs a window: after the upload), pages, giants, bench, proving, staff, riders, order, control. Start: Workflow great-build.js, args ["name"].

# 60 · STATE, 29 December, 11:12 UTC (this first; everything below is older)

* **The crash fix is out: 11:08, 0b83477 on the branch, on top of main a0e9091, can be merged as it is.** Cause: the engine, 4.5 to 4.7.1 (`instance_set_layer_mask` leaves a lamp in the books of a body; mended in 4.8). Shown: with 20 lines and the engine alone (falls on 4.6.2 and 4.7.1, never with our way round it), and in the game: old version on 4.6.2 falls right after "one of them opens the page" (eng/logs/was462.log), the new one goes on for minutes (fix462.log), 4.7.1 goes on (fix471.log; four checks of dragging with the mouse failed there because a picture took a second), Windows version under Wine without a window 56 checks, 0 failed (win/fix_heads.log). On 4.8, with which the game is delivered, there never was this fault. Not known: which engine the user starts it with, whether it still falls.
* On the way: the black box had a function `_press` like the talk window and the page of the switches: both did not open any more in the work line from 08:28 to 10:42; mended (c186a15 and in the fix); since then the gate opens every script once (`bin/scripts <folder>`).
* **At work (five builders):** wf_cad78a58-dfe (intake-row-2: intake, porter, locks), wf_9e271b40-08e (heads-copyist-finish: heads, copyist). **At work (readers, designers, no builds):** wf_61af3c4f-670 (reports notes/metro/r_*.md: music and light still to come), wf_0d494403-b1f (metropolis-design-1.js: house_{engineer,stage,player}.md, goods_{use,body,sound}.md, judged, then 72_house.md and 73_goods.md in notes/metro).
* **Next, as soon as heads and copyist are through:** Workflow metropolis-early.js with args ["motion","music"] (briefs are in it; owners.txt has their lines). Then UPLOAD 2 (heads, copyist, the new row, black box, page with everything there is), then the waves of the great works:
  1. plan and clockwork as a toy (plan_great, works_great, roads, flow changes, houses 0 and 1 unchanged to the last bit); house and ground (civ/own/great.rs, new worlds, old worlds move, skyline); the common ground of the goods (Of, soul, Berth::Made, Ware::Made; bodies, tools that are limbs, armour); first machines.
  2. machines by three; staff (riders, Matron, Glassmen, Tappers, Fetch); order, Pickup and control pages; light of the great halls.
  3. weapons, bicycle, things awake in the hand, furniture; the rest of the staff; the cabin; music tied in.
  4. everything together in the running game, both peoples, old worlds, speed, docs, upload, final tests.
* What is decided: notes/metro/decisions.md. What is asked: notes/70_metropolis_asked.md. The nine reports in notes/metro are excellent and are the contract for their fields (staff, motion, counter, products, kit, clockwork, ground).
* Disk: 7 GB free; memory: bin/mem.

# 60 · PAUSED on 29 December 2026 at 08:38 UTC, at the user's word. How to go on when they say "continue..."

`S` = /tmp/claude-0/s/988394540130/scratchpad. Everything below this section is older and holds where this does not say otherwise.

## P1. First look
* `ls $S/mill $S/notes` shows folders: the machine is the same, everything is where it was. If not: section 1 further down says how to take it out of the history of the branch (folder `wip`; `wip/drafts/copy_<name>/changes.patch` is what was unfinished in the copy of that helper, `wip/drafts/hunt` the crash hunt, `wip/drafts/talk` what the helpers had agreed on).
* Nothing is running. Helper programs to start again, all with `setsid nohup .. &`: `$S/bin/pool`, `$S/bin/fair 900`, `$S/bin/trim`, `$S/bin/doze`, `$S/bin/peaks`, `$S/bin/keep 80000`. (`guard 1200` was asleep already since 07:00; start it only when the uploads are through.) `$S/tb/mem/*.json` of programs that are gone is thrown out by `mem` itself; if not, `mem free <pid>`.
* Swap: a file of 4 GB helps a good deal when six are at work: `fallocate -l 4G $S/swapfile && chmod 600 $S/swapfile && mkswap $S/swapfile && swapon $S/swapfile`. `bin/mem` counts it by itself.
* The shared tree stands at a770957 or later. The runs that were stopped (their agents had not finished, so starting them again with their run id begins from nothing: new helpers, with diary and draft of the one before): wf_2b6ba606-f69 (heads), wf_e77a8c2a-705 (copyist), wf_95921f1a-445 (crash hunt: hunt_real, hunt_reader), wf_331d373f-310 (the new row: intake, porter, locks). Their diaries: `notes/diary_{int_heads,int_copyist,hunt_real,hunt_reader,intake,porter,locks}.md`. Scripts: workflows/scripts/{scrap-integration,crash-hunt-..,intake-row-..}.js.
* Never more than five helpers at a time.

## P2. The order of things now
1. **The crash the user has in the game** (task 30). It comes before everything else; as soon as it is found it is mended, proven and uploaded by itself, without waiting for the rest. If it is not found within a reasonable time, the black box (P3) goes out with the next upload all the same.
2. **The new row of machines behind the Intake** (task 31): `61_intake_set.md` is the contract.
3. heads and copyist to their ends, then UPLOAD 2, then the final testing (`scrap-final.js`), mending, last upload.

## P3. The crash: what is known
What the user says: the game ends when they have to do with androids or their heads: taking one out of a lamp post or the like by the entry in the menu, buying one in the showroom, opening such a menu; some of it was so before this branch. Not known: their system (Windows, most likely) and card, whether it still happens with what is in main since 06:42, and what the engine's log says. They have been asked.
**Tried without bringing it about:**
* Windows version of the engine and OUR WINDOWS LIBRARY run here now, under Wine 10 (never possible before): `$S/win/w.sh` (Wine), `$S/win/runv.sh <play|old0|old1> <name> -- play open=.. drill=..` (play: as handed out at 06:41; old0: main of 28 December 04:04, mark 440eb80f; old1: main of 29 December 01:08, mark ff38a81b); ENG="--rendering-driver vulkan .." for a window. Heads without a window: 0 failed; heads with a window (Vulkan): no crash; heads, palms, works with a stand-in for a language model (tools/stand_in.py, 756 questions): no crash; old0 heads and works without a window: 0 failed. old1 and both old ones with a window: NOT tried yet.
* Linux with everything real (`$S/real/go.sh`: window, Vulkan with the validation layer, PulseAudio): heads and palms clean, not one line of the layer; the showroom with real mouse clicks 21 rounds with view=2 clean, memory steady; with a player's own settings (view=8, 120 people, 1600x900; every run before had view=2) two rounds clean, 3.5 GB of memory, 555 MB on the card. Taking heads out with the real mouse (`real=heads`): begun, not done.
* Without a window more than a hundred times out of all eleven sorts of machine, in both peoples' towns (heads).
* Numbers that are none (nan, inf) for cameras, bodies, bones: the engine survives them all (`$S/real/nan`). Stacks: never more than 50 KB of 2 MB. Slots for numbers of their own per figure: 32 used of 4096. No `await` on the pages of androids.
**Leads that are left, in this order:**
1. A shader that reads beyond its memory: real cards end the game, the software card here forgives it. `$S/real/go_av.sh` is made for that (the layer watches every access on the card itself): `real=heads`, then `real=shop`, then `drill=palms`, small window. Not run yet.
2. The memory trap (`$S/leak/trap.c`, `trapped.sh`) and Scudo with GWP-ASan have only ever watched the scrap works, never the pages of androids: `drill=droids,heads,works,palms,attended` in them, sizes 48 to 200 as well.
3. Much on the picture: from 1000 things on the engine sorts with several threads, from 500 on it writes its lists with several (only with view=8): hours of that with heads and showroom.
4. The older versions with a window, Windows and Linux: if one of them falls and the new one does not, it is something that has been mended since (the sound that goes round, de8563d, is in main since 06:42; places that were no number, 1f369bc, as well).
5. In the engine (texture_storage.cpp, `texture_proxy_update` copies the raw pointer to the render target into every proxy, `render_target_free` clears it only in the original): whoever draws the picture of a small window after that window has gone writes into memory that has been given back. Our pages let go in the right order as far as I can see; to be proven with the guard on `ui/droid_page.gd`, `ui/showroom.gd`, `ui/canister.gd`, `player.gd` portrait.
6. Only on Windows: the reading aloud of pages for blind people (accessibility, on by itself if some program asks for it); capturing the mouse; the picture's own slowing-down measures (`smooth.gd`: scale 0.85 switches on FSR).
**The black box** is in the tree (a770957): `godot/scripts/black_box.gd` writes every page, key and deed at once to `user://logs/doings.txt`; a game that ended early leaves `ended_early.txt` with the end of the engine's own log, and the title page says so. Tried by killing the game. Still wanted: a line in README.md and docs/TESTING.md (where it lies: on Windows `%APPDATA%\Godot\app_userdata\Rust & Bloom\logs`), a check in a drill, and it seen once on the title page.

## P4. The new row behind the Intake
* Contract: `61_intake_set.md` (five machines: porter, magpie, rattle, locks, broker; ground floor, in the hall over the shaft, bays 3 to 8, where no machine stands). The words for things are in the tree since a770957: `Job::things`, `Thing {size mass sort to}`, `station::sort`, `COMMON`, `Thing::common`, `Deed::Take`; the picture tool takes `things=bag,letter,key to=1,3`.
* What the three had settled among themselves (`tb/asks.txt`, 08:27 to 08:36, binding): soles at (0 .14 -.55), in from +x at (2.30 .14 -.55), out at -x (-2.30 .14 -.55), front at -z; `out.1` for the things at (-2.30 .80 1.95) looking to -x, so that one belt along the wall takes all; `in.1` of the broker at (2.30 .80 1.95); one plate for all four in `station/rattle_plate.rs` (locks makes it: `Plate::comes`, `Plate::goes`, a cuff); the place of a thing is the MIDDLE of its box. porter wants to add `Thing::from` and `Thing::dear` at the end (0: not said). Options, for ever: porter: one all hold carry back; magpie: eye magnet last dear nest; rattle: softly quiet blow note listen; locks: keys ear bar looked shut; broker: piece heap aloud whose back. `back` and `nest` give back: the second at which a thing is theirs again is `Deed::Fit(n)`.
* locks: first `rattle` in its copy (`mill/locks/rattle_a.rs`, `copy/locks` broker.rs, locks.rs, rattle.rs, rattle_plate.rs as first empty ones). porter: `copy/porter` (check.rs, mill.rs and mod.rs with things in them). intake: had read everything and printed the floors of both houses (`mill/intake/house`); section 7 of the contract is still empty.
* `copy/porter` and `copy/locks` both carry the lead's first patch by hand: `takein` first, take the tree's version of `Thing`.

## P5. heads and copyist
* heads: everything on its list has been gone through in both peoples' towns without a window (mill/heads/live/{a,b,c,k,k2}: logs); was at: a count over a day in the Kurogane town once more, what six of them cost, the towns of the others; then one set of pictures (`attended_album`, drill_attended.gd, also for docs/img/android_night.jpg), then its report. Unfinished in its copy: drill_attended.gd.
* copyist: the second head is put together piece by piece and painted (bloom_godot/src/second.rs), one waits in the hall no longer than anybody (a045303), somebody minds the machine (0372a97). Open: the film (`double/film1`: both heads in view, two metres off at the most, twelve moments, somebody of every class), two lines to be put otherwise (news.txt 07:38), its tests with everything in (`life::double life::twins life::mill::copies`), its report. Unfinished in its copy: drill_double.gd, double.rs, copies.rs.
* Speed inside the works (release library, machine busy): works 2.8 to 4.5 ms a picture, people 4 to 8.8 ms, longest 43 ms.

## P6. Not to be forgotten
* `$S/win/pre10` and `$S/win/pre10b` are half-finished folders of Wine; a safety check did not let me delete the first, the user knows of it. They are not needed.
* What was saved until 07:03 had a whole saved world in it by mistake (16,000 small files, `wip/drafts/ways/worlds`); from now on it is left out.
* The two questions to the user (their system and card; the log or the file of the black box) are asked again if they have not answered.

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

**The user, 22:02 and 22:03, binding:** (what was asked for: notes/50_asked_for.md)

* Section 3 A is done since 16:35 (everything builds together; the gate `bin/copy takein handin` stands: notes/45_the_gate.md). No round of making machines finer any more.
* **At work** (never more than five): run wf_1939a707-cc7 (script scrap-into-the-game..js): clock (clockwork and people, tests), house (tests of the house, on foot, lift, old worlds), light (skirts and legs, speed, noise), ways (seams, the hand, the pressed ones, speed); run wf_57363d67-c1e (script scrap-integration.js, args name the jobs): screens. **Next, as places come free:** heads, copyist, slips, docs (same script).
* **Nobody breaks anybody:** `tb/owners.txt` says who may change which file, the gate refuses the rest; `bin/guard` (running) runs every test that has been green again after hand-ins and tells everybody what has turned red (`guard show`), and holds everybody who was born against the approved version 9b61704 (`h_lock`, made by `bin/locked`). What builders need from others: `tb/asks.txt`. What the lead tells them: `tb/news.txt`, `tb/banner.txt`.
* **Memory:** `bin/mem` is the ledger (13200 MB); `lb tb handin room final guard` book through it. There is no leak in the game (measured, fourteen games).
* **The user, 29 December, 00:20:** (what was asked for: notes/50_asked_for.md) The subagent 'map' makes it twice: A on top of origin/main (worktree copy/map_main, own commit, new EDITION mark), B in the work line through the gate. When A is ready: `bin/final <commit A>` (both libraries), then a commit on top of the branch's tip with main's files + A + the two libraries, pushed to claude/keen-planck-53i3h2, its number into `pause/published` (so that `save` goes on showing it until main has it); tell the user.
* **01:00: the map addition is PUBLISHED:** 87c07bd on the branch (on top of main fd7e431, with both libraries, mark ff38a81b); its number stands in `pause/published`. `bin/now <commit>` builds both libraries at once and before everybody; `bin/publish <commit> "message"` checks them and pushes (also a later commit with scripts only). Version B is in the work line (d57744c). Still to come from 'map': the picture, and the overlap of the signs (scripts only): publish it as well. The work line has its own new mark to be given at the end (tests/bridge.rs says which).
* **THE USER, 29 December, 03:42 (binding, newest):** (what was asked for: notes/50_asked_for.md) So TWO uploads: (1) when clock, house, ways and screens have reported: EDITION, .uid, Cargo.lock, both libraries, `bin/upload`; tell the user what is in it and has not been gone through yet (machines in the towns, the copyist from counter to street, the book); (2) after heads, copyist, docs the second. Then the last trials (scrap-final.js), mend, upload.
* The crash (03:26, ways, KURO, _mill_feet, "malloc(): smallbin double linked list corrupted", library 02:04): leak/dbg.sh hunts it with tcmalloc_debug; leak/dbg.log.
* **THE USER, 29 December, 04:2x: (what was asked for: notes/50_asked_for.md)** (shown: mill/house2/pics/a_metro2.png and g_m1.png: spines, ribs, soot, the fronts on bones, 7e0fdb2). So the look of both houses as it is now is approved and locked, like that of the machines: only faults are mended.
* Finished with report (notes/reports/): light, house. What house leaves open for the last trials: no picture of the black house out of the running game; ordinary furniture in the works looks new (mill/house2/next/apply6.py: not to be used, the look is locked); whoever moves a wall, stair, machine or piece of furniture adds one to `numbers::DRAWN`.
* **THE ORDER AT THE END (the user, 22:45, binding): (what was asked for: notes/50_asked_for.md)** So: (1) all jobs of the integration are in (clock house light ways screens heads copyist docs); (2) EDITION mark, `.uid` files, `Cargo.lock`, both libraries of exactly that source (`bin/final <commit>`), the game starts with them; (3) `git merge -s ours --no-ff origin/claude/keen-planck-53i3h2` and `git push origin claude/keen-planck-53i3h2`: the branch shows the whole new game; tell the user that it is up; (4) only then the final testing: whole suite, 50_asked_for.md line by line, old worlds, memory and speed; (5) whatever that brings is mended and uploaded again. No pull request unless the user asks for one.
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
