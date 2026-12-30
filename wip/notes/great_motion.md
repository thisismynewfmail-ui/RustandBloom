# motion: how all androids move (29 December)

(S = /tmp/claude-0/s/988394540130/scratchpad. The same text is in S/notes/reports/motion.md.)

I stopped at 00:57 on 30 December, at the pause. Four pieces are in the shared tree and on GitHub since 00:54 (9c9d102): 348a38a, 9bfe255, ba5090c, b267516. A FIFTH, small, is written and NOT in the tree (see 4). Nothing of mine is running any more. Where to go on: S/notes/diary_motion.md, "PAUSE 30 December".

## 1. What is there now

**Every model is somebody.** All 103 have a row (`anim/habit.rs`; the rows by class in `anim/habit/`) and one gesture that only it does, told beside the row in a few lines (`anim/own.rs` is the language for it).
- The row says: pace and size; what it would rather do when something has it; how it hangs and how still; what it looks at and for how long; what fear makes of it; how it walks, stands, blinks, idles, sleeps and goes dark; how its frame swings.
- The first model of every class changes nothing but its gesture. The head decides whose manner it is.

**Where the gesture is seen.**
- On the rail: about a third of all they do, likelier the longer it has not been done.
- As a head alone in a cup or on a shelf: every ten seconds or so.
- With nothing to do (`Act::Own` in `Make::idles`: chores, between two jobs, the works' staff too).
- By whoever stands about anywhere without an act, once in 12 to 40 s: shops, kerbs, kitchens.
- Broken parts stick half way and begin again. An arm that comes off goes on for eight seconds with what its hand always did.

**New efforts for everybody** (`anim/common.rs`): a hand towards the next one, a look behind, a held breath before a gate, going slack and coming to with a start, one ear to something, holding tight, leaning out to see past the one in front.

**What can be asked for:** `Held.asks` (`bloom_mill::body::Ask`, 23 of them), in a score `Score::asks(who, t, Ask::Nod)`. It is done at once, once, by each in their own way, by a head alone too.

**One cause.** `Animator::tug` is what somebody does to their cuffs and frame. The rail draws the cuff that gives and the frame that swings by that; its own dice are gone. Whoever swings beyond 15 degrees or so holds against it.

**They know what goes on** (`Animator::hears`, `own::About`): who looks on, who hangs before and after them, what is done near by, where it is warm, in how many seconds the next blow falls.
- Cordelia opens her eyes a second and a half before it, T5 makes himself fast, and of the others one in three holds their breath or holds on.
- When a switch is thrown, heads turn to it one after another down the rail, eight metres in a second (`Ways::clack`).

**The books are seen** (`Look::does`): what `Inside.last` says somebody has done is done by their body, on the rail, in the cups and on the belts.

**Far off** (beyond 17 m, heads beyond 13): each head has a line of its own on the sheet and goes on looking about and blinking by its row (`works_many.rs`; `light` builds on it).

**At work, asleep, dark.** Everybody gets from one stroke to the next in their own way and strikes when it is heard (`Works::feels`). Asleep on the mains the lids come down and what burns behind them glows slowly; whoever is spoken to is there again at once. What floats comes down when its current goes (until now it stayed up there, dark).

**On belts and trays.** Nobody's head is in the belt any more. Whoever makes themselves small lies on their side; whoever has wheels stands on them. On the tray of a hoist whoever wears a skirt kneels and sits on their heels, and whoever has a stiff one kneels up (Rosalind, Juno: `Habit::skirted`). In the strips, with the numbers of the bridge, their legs had hung through the tray.

**For the great works.** `Held.play` (a cuff on a chain, `Score::gives`) and `Held.lifts`. Sections 1 to 4 of S/notes/metro/table_for_the_bridge.md are written, as far as they concern bodies:
- `bent`, `palm`, `sits` in `anim/held.rs`.
- Somebody in two halves, both alive (`Held.apart`, `Parted::lives` in milled.rs).
- An arm that stays as it was set when it comes off (`Shed::holds`).
- Somebody whom nothing holds, going on the spot by their steps in the street (`Held.goes`, `Goer` in milled.rs, used by cast.rs and mill_show.rs).

## 2. How that was seen

**Tests**, each a sentence, in my small workshop (the same sources, built without the towns).
- At 23:00 all of held, own and grasp: 39 of 39. What is new in servo and gait, or had been red there, was green when last run, between 21:13 and 21:24.
- `anim::` as a whole has not been run in one go since; that stands in S/tb/after.txt, by the rule of 21:59.
- own.rs: what_only_this_one_does_is_seen, no_two_of_a_class_do_the_same, the_same_twice_and_never_the_same, a_head_does_what_it_can_of_it, what_they_are_asked_for_they_do, whoever_waits_has_seen_it, whoever_stands_about_does_it_too, some_of_them_see_it_coming, a_cuff_with_play_gives_as_far_as_it_goes.
- habit.rs: nobody_is_forgotten_and_nobody_is_in_it_twice, the_first_of_a_class_is_as_its_class_is, rows_are_within_reason.
- held.rs: whoever_has_a_seat_sits_on_it, a_hand_that_has_been_set_stays_so, nobody_goes_through_a_tray, whoever_lies_there_lies_on_it, and the old ones for clamps, hems and jumps.
- servo.rs: asleep_on_their_feet, they_strike_together_and_each_in_its_own_way, and nobody_born_is_any_different with its 147 numbers unchanged.
- gait.rs: nothing_dark_stays_in_the_air. grasp.rs: whoever_rolls_stands_on_a_belt.
- look.rs: what_the_books_say_is_seen (this one and the three of habit.rs also out of the shared build of 21:24).
- body.rs: whoever_is_asked_is_asked_once compiled at the gate and was NOT RUN.

**Pictures** (S/motion/pics, `.jpg`). Everybody dressed, knees together, nobody upside down. You looked at sf1, sn1, st7 and lq0 (22:02).
- All 103 on the rail, five to a sheet: bq0 .. bq20, fq0 .. fq15, nq0 .. nq15, lq0 .. lq20, sq0 .. sq15.
- Standing st1 .. st7, sf1, sf2, sn1, sn2; walking w1, w2; afraid fr1; the new efforts e1 .. e4.
- Heads in cups cb, cf, c1; belt b1, b3; tray b2, r1; asleep a1; going dark d1, d2, d3; broken g1; one cuff on a longer chain k1, k2, k3.

**In the engine** there were only two looks, both in a town's works:
- S/shots/motion/gallery.png, straight down the shaft: the Line goes, and a labour robot that comes along has turned its lamp to whoever stands there.
- S/shots/motion/rail1.png, a badly chosen place: a machine, and nobody on the rail.

So the bridge runs and draws them. The frame that swings with whoever hangs in it, the look along the rail and the far heads HAVE NOT BEEN LOOKED AT CLOSELY IN THE ENGINE.

## 3. What it costs

Measured while some thirty programs shared four processors, so only proportions count.
- Whoever is held: 68 and 64 microseconds with it, 45 and 69 in the shared build without it, two runs each.
- The skirt of somebody who hangs beyond 8 m: about a twelfth of a near one (0.14 against 1.6 to 2.1 ms), because it only follows the hips there (`Under::far`).
- NOT MEASURED: a whole works on a quiet machine. The command stands in S/tb/after.txt (the tour with its cost line, to be held against 3.8 to 5.7 ms in walking).

## 4. What is not there, or not seen yet

- **The fifth piece**: in the frames of the great houses one of the two cuffs hangs on a longer chain (20 cm, `CHAIN` in works_ways.rs) and goes along with the hand, up to the cheek. Nothing changes for the houses of the towns.
  - It stood in line at the gate from 00:23, and its works_ways.rs has never been compiled.
  - It is committed in S/copy/motion (4533fe6; also S/motion/piece5.patch). One line is in dispute with the tree; the diary says how to settle it.
- **Somebody in two halves, and somebody on a wheel** (b267516) compile, are uploaded, and have NEVER BEEN SEEN in the engine: the first look was under way when everything stopped. No machine of the towns uses either. First thing to do: `mode=mill make=husk droid=nandroid model=13 who=1 t=16,30`.
- **One change that reaches into the finished machines**: Rosalind and Juno wear a skirt that is a part of their body, and since ba5090c their legs keep to the rule for skirts. Where a machine clamps their ankles further out or ahead than that, the clamp closes on nothing, as with any skirt. I have not looked at this machine by machine.
- At work the models of one class differ in posture and size; from stroke to stroke one sees the class rather than the model.
- Lamps on the chest of far people do not blink, only their heads.
- Not built, and not asked for: the Line that pulls together, the staff that mocks them, two Morse heads that talk by lamp (ideas of r_motion 4). The first two need only `Look::does`.

## 5. What the next one must know

- **A new model gets its row the day it is drawn**, in the file of its class under `anim/habit/`, at the same place in the list as in `droid`; a test says so. The recipe is in docs/systems/androids-moving.md, "Adding to it". `staff` has already written the four rows for its new ones: 107 models, 107 rows, counted.
- **Look before you believe a number**: `cargo run --profile quick -p bloom_core --example droids -- out.ppm hold=rail who=clementine,kestrel tries=Own frames=9 span=5 mood=fear:0.3` (also hold=cup, belt, rack, tray; act=, dark=1, grade=1; the head of the file has all of it).
- **My small workshop** builds that in a minute on a quiet machine: S/motion/b.sh; tests S/motion/t.sh <words>; sheets S/motion/strip <name> <words>. When bloom_mill has changed it takes ten, so do not merge the tree into S/motion/work more often than you must.
- **Never two causes for one thing**: the frame swings and the cuff gives because the body does something (`tug`), and nothing else may shake them.
- **`Held.floor`** keeps heads out of belts and legs out of trays. A machine that gives none has everybody lying and sitting as before; one that puts somebody down on something flat should give it.
- **`Held.asks` is said once.** The same again does nothing until something else, or for a moment nothing, has been asked in between.
- **The first model of each class is the measure**: whoever changes a class sees it there, and only there.
- **What I have left lying about**: S/motion/work and S/copy/motion are worktrees of the shared repository, and for the first of them `extensions.worktreeconfig=true` stands in its `.git/config`. Do not remove them before the fifth piece is in.

## 6. New files

- `bloom_core/src/anim/habit.rs`: what a row is, and the tests that everybody has one and nobody two.
- `bloom_core/src/anim/habit/basic.rs`, `fembot.rs`, `nandroid.rs`, `labour.rs`, `service.rs`: the rows and the gesture of every model of that class.
- `bloom_core/src/anim/own.rs`: the words in which a gesture is told, how it is carried out by whoever has what it takes, and what somebody knows of what goes on about them.
- `bloom_core/src/anim/common.rs`: what everybody does in their own way when something has hold of them, and what can be asked of anybody.