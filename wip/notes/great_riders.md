RIDERS: stopped by the pause of 00:57 (S/tb/PAUSE), NOT finished. Of four pieces one is in the tree, one was sent back with one error found, one has never been compiled, and the fifth step (pages, proofs) is only partly there. **None of my tests has ever been run, and none of my things has been seen in the running game.** Nothing of mine is running. S = /tmp/claude-0/s/988394540130/scratchpad. The full state is at the end of S/notes/diary_riders.md, under "PAUSE 30 December".

## 1. The roadster: in the tree
- Taken 29 Dec 23:55 as aa591e8. It compiles, and so do its tests.
- Seen only in my own workshop: S/shots/riders/r1.png to r4.png.
- The picture it is to be judged by (at a strange door at seven in the morning) does not exist yet.

## 2. Weapons and bodies: NOT in the tree
One piece: sidearm, longeye, hound, burden, scout, orderly, post.
- **Gate, last answer (01:00):** tried by itself, the core and the bridge compile. The core's tests do not: a `match` at rust/crates/bloom_core/src/life/wield.rs:442 has no arm for the new `Pull::Wont`.
- **The mend is one line** and is written: `python3 S/mill/riders/weapons_and_bodies/fix_wield.py <root>`. I have not put it into my copy, because copies were to stay as they are. More errors may follow in my tests, since the compiler has not finished with them.
- **Where it lies:** commit 3933a37 in S/copy/riders (on a16f5de). The draft saver only looks at uncommitted changes and would have missed it. So I put a second copy into S/mill/riders/weapons_and_bodies, and checked that it gives back the same Rust sources.
- **Weapons:** looked at in the workshop and good (S/shots/riders/a1.png, a2.png).
- **Bodies:** the only pictures (b1.png to b3.png) showed faults: slanting hands, a labourer's arms far too long, tails, the scout without shield and hoops, a smile that stays. All of that has been changed in the code since, but not seen again. The picture of a hand flat on the ground with weight on it does not exist.

## 3. The four at home: written, never compiled
Doorward, night watch, journeyman and wireless, with their own arms, their page of the book, two additions to the screens, and townspeople having theirs put up.
- It lies in S/mill/riders (`apply_home.sh <root>`) and needs piece 2 under it.
- At 00:51 it went onto the newest tree (107734f, with proving's machines) without a clash. It parses, but no compiler has seen it.

## 4. Pages and proofs
- docs/systems/made-to-go-about.md is in the tree for the roadster; its parts on weapons and bodies come with piece 2.
- Tests as sentences are written for all four pieces.
- The first runs for pieces 1 and 2 are three lines beginning "riders |" in S/tb/after.txt. Expect some red.

## What comes next
1. Apply `fix_wield.py` to the copy, `takein`, hand in.
2. Draw picture b4 of the bodies and judge the hand on the ground. The program is built; the command is in the diary.
3. Run the three lines in after.txt.
4. `takein`, `apply_home.sh` on the copy, hand in, then its tests.
5. In one window: the roadster at the door, the bodies, the four at home. The words for these pictures come with pieces 2 and 3.
6. The dolls that pages is waiting for (`dolls` is built).

Not begun: the scout's second step, a cube as a night watch, and the hum when a weapon is drawn.

## What the next one must know
- New fields of `Wrought` belong in the middle of the struct. At the end they clash with other people's, and the merge silently drops a line.
- The files in anim/ are motion's. Mine keeps to the 20 lines that pass by themselves, and motion has been told in asks.txt.
- `dups.py` and `calls.py` in S/mill/riders find doubled or unreachable methods in a second, before the gate does.

## New files, one sentence each
**In the tree**
- droid/wrought/roadster.rs: what she looks like.
- life/wrought/ride.rs: what she does by herself.
- life/wrought/given.rs: the one door by which anybody gets one of these things.
- life/wrought/ridden.rs: her tests.

**With piece 2**
- life/wrought/trigger.rs: whether her hand closes, and what she says.
- life/wrought/aimed.rs: the tests of that.
- droid/wrought/weapon.rs: what the two weapons look like.
- life/wrought/beasts.rs: what only those on another body do.
- life/wrought/walked.rs: the tests of that.
- droid/wrought/borne.rs: what of hers is on that body.

**With piece 3**
- life/wrought/home.rs: what the four at home do.
- life/wrought/stood.rs: their tests.
- droid/wrought/fitted.rs: how they look on a card and on the felt.
- bloom_godot/src/lent.rs: an arm that is somebody's, bent by a machine.
- docs/systems/made-to-stay.md: their page of the book.

Best pictures so far, all from the workshop: S/shots/riders/r4.png (roadster), a1.png and a2.png (weapons).