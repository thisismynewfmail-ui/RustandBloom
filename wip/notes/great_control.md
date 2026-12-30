CONTROL (the cabin over the nave and its computer): stopped at the pause, 00:59 UTC, 30 December. NOT FINISHED. Nothing of mine is in the shared tree, and nothing has been handed in.

(S = /tmp/claude-0/s/988394540130/scratchpad)

**PLEASE LOOK AT THIS FIRST: most of the builders' copies would not be saved**
- S/pause/drafts.py takes `git diff HEAD` of every copy. But `takein` commits what is in a copy ("<name>: under way"), so afterwards that diff is empty.
- At 00:58 this stood only in local commits, against 107734f: order 61 files +5643, staff 30 files +3724, riders 54 files +3027, control 7 files +1780, table 11 files +1198, house 29 files +899, and a few lines each in light, music, motion and lead.
- What would catch it: diff each copy against its merge-base with the shared tree instead of HEAD, and mind the 400 KB limit for order's patch.
- I changed nothing in your script. The same is in S/tb/asks.txt (00:59).
- My own work now also lies in S/mill/control/ (20 files), where drafts.py looks.

**What is there, and how far it has been proved**

1. **The machine** (S/copy/control, `station/control.rs`, both houses, twelve scores)
   - It compiled twice, last at 00:48 with exit 0.
   - `mill check control` on that build: 12 of 12 heavy sounds fall on the beat. One fault was left: the rim of the small escape wheel hangs in the air.
   - Changed after that build and never compiled:
     - longer spokes for that wheel;
     - the Foreman now begins every score upright. That is meant to answer your question of 00:35, but nobody has seen it yet; in f0.png, taken before the change, he still lies on his side;
     - three places one can stand to: organ, wheel, mains.
   - Its five tests have never been compiled or run.
   - Weak: when he refuses (option "no", f1.png), the ribs over the keys can hardly be seen from the door.

2. **Core, bridge, page, eye, tube, drill, shaders, documentation** (S/control/)
   - All written, but none of the Rust has ever been compiled and nothing has been run. It was written against order's version by reading, so expect a good many errors.
   - The scripts only pass a syntax check.
   - `apply_core.py` and `apply_bridge.py` put my lines into other people's files. At 00:58 every place was found in order's copy.

3. **None of the proofs the brief asks for has been done**
   - No drill that reaches every station from the desk.
   - No measurement of what an open page costs.
   - Not shown: that nothing that runs by itself waits, or that the eye always comes home.
   - No comparison of four seeds, and no picture in the real house.

**How it goes on** (step by step, with the commands, in S/notes/diary_control.md under "PAUSE 30 December")
1. Build the machine, check it, look at him, run its tests, and hand it in alone. It needs nothing of order's.
2. When order's core is in the tree: takein, copy my files to their places, run both apply scripts, compile and mend.
3. Then tests, library, the five parts of the drill in both houses, and pictures.

**Needed from you:** the lines for S/tb/owners.txt that I asked for at 00:55 in asks.txt. Without the one for `great/numbers.rs` the gate sends even the machine back.

**What the next one must know**
- A command takes effect in the simulation at once. The machine only shows it, a beat later, and nothing may wait for that.
- The machine faces the fires, so whoever sits at it looks at the street and has the right wall on the left hand.
- The new words of `Lever` stand at its end and must stay there, because it is saved in worlds.
- `fall::with_a_wall` (not my file) counts with the fixed beat. Once somebody turns the wheel, the stated speed of a falling row is wrong by up to a fifth; where people are is right.

**New files, one sentence each**
- `station/control.rs`: the master desk, with the Foreman and her who types.
- `life/mill/control.rs`: every command, the paper, sending and letting go, whether he lets one, and what he, the staff and townspeople do when nobody is there.
- `life/mill/board.rs`: where every box, way and person lies on the tube.
- `works_board.rs`: what the page asks of the world.
- `works_tubes.rs`: one flat picture for the ten glasses in the cabin.
- `works_beam.rs`: the lamp on the roof that finds what has been picked out.
- `works_control.gd`: the page.
- `works_eye.gd`: looking out of the eyes of whoever runs a station, and home again.
- `works_tube.gd`: the great tube.
- `drill_control.gd`: the drill, in five parts.
- `works_eye`, `works_heap`, `works_tube`, `works_panes` (.gdshader): the lids of the eye, the points, the glass of the tube, the panes in the cabin.
- `master-desk.md`: its page in docs/.

**Pictures** (picture tool only; drafts.py does not save pictures)
- S/control/pic/b0.png: the desk in the municipal house.
- S/control/pic/b1.png: the same in the black house.
- S/control/pic/f0.png: the latest from the front, with the Foreman still on his side.

I have not written a separate file in notes/reports; the diary holds all of this and more. Nothing of mine is running any more. S/copy/control/target is still there for the next build and can be deleted if the disk is needed.
