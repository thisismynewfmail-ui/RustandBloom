# motion: how all androids move (29 December)

In the shared tree in four pieces: 348a38a (20:14), 9bfe255 (20:35), ba5090c (22:34), b267516 (23:11).

## 1. What is there now

**Every model is somebody.** All 103 have a row (`anim/habit.rs`; the rows by class in `anim/habit/`) and one thing that only it does, told beside the row in a few lines (`anim/own.rs` is the language for it). The row says: pace and size, what it would rather do about it when something has it, how it hangs and how still, what it has eyes for and how long, what fear makes of it (freezes, shakes, fights, turns to whoever is there, goes on as always, grows calm), how it walks, stands, blinks, idles, sleeps, goes dark, and how the frame swings that it hangs in. The first model of every class changes nothing but its gesture. The head decides whose manner it is.

**Where it is seen.** On the rail (a good third of all that they do, the likelier the longer it has not been done); as a head alone in a cup or on a shelf (every ten seconds or so); standing with nothing to do (`Act::Own`, in `Make::idles`: chores, between two jobs, the works' staff too); and by whoever stands about anywhere with no act at all, once in 12 to 40 s: shops, kerbs, kitchens. Broken parts stick half way and begin again. An arm that comes off goes on for eight seconds with what its hand always did.

**New efforts for everybody** (`anim/common.rs`): a hand towards the next one, a look behind, a held breath before a gate, going slack and coming to with a start, one ear to something, holding tight, leaning out to see past the one in front.

**What can be asked for:** `Held.asks` (`bloom_mill::body::Ask`, 23 of them), in a score `Score::asks(who, t, Ask::Nod)`: done at once, once, by each in a way of their own, by a head alone too.

**One cause.** `Animator::tug` is what somebody does to their cuffs and their frame; the rail draws the cuff that gives and the frame that swings by that, and the dice of its own are gone. Whoever swings far enough holds against it (15 degrees or so).

**They know what goes on** (`Animator::hears`, `own::About`): who looks on, who hangs before and after them, what is being done near by, where it is warm, and in how many seconds the next blow falls. Cordelia opens her eyes a second and a half before it, T5 makes himself fast, of the others one in three holds their breath or holds on. A switch is thrown, and heads turn to it one after another down the rail, eight metres in a second (`Ways::clack`).

**The books are seen** (`Look::does`): what `Inside.last` says somebody has done is done by their body, on the rail, in the cups and on the belts.

**Far off** (beyond 17 m, heads beyond 13): the head of each has a line of its own on the sheet and goes on looking about and blinking by its row (`works_many.rs`; `light` builds on it).

**At work, asleep, dark.** Everybody gets from one stroke to the next in a way of their own, and strikes when it is heard (`Works::feels`). Asleep on the mains the lids come down after the head, and what burns behind them goes up and down slowly; whoever is spoken to is there again at once. What floats comes down when its current goes (until today it stayed up there, dark).

**On belts and trays.** Nobody's head is in the belt any more; whoever is one to make themselves small lies on their side; whoever has wheels stands on them. On the tray of a hoist whoever wears a skirt kneels and sits on their heels, whoever has a stiff one kneels up (Rosalind, Juno: `Habit::skirted`); in the strips, with the numbers of the bridge, their legs had hung through the tray.

**For the great works.** `Held.play` (a cuff on a chain, `Score::gives`) and `Held.lifts`. Of what `table` asked for all is drawn that concerns bodies (`notes/metro/table_for_the_bridge.md` 1 to 4): `bent`, `palm`, `sits` in `anim/held.rs`; somebody in two halves, her head here and the rest of her there, both alive (`Held.apart`, `Parted::lives` in milled.rs); an arm that stays as it was set when it comes off (`Shed::holds`); somebody whom nothing holds and who goes on the spot by the steps they have in the street (`Held.goes`, `Goer` in milled.rs, used by cast.rs and mill_show.rs).

## 2. How that was seen

**Tests**, each a sentence. In my small workshop (the same sources, built without the towns): at 21:24 to 23:00 all of held, own and grasp (39 of 39 in the last run), and what is new or had been red in servo and gait. Not run again in one go since: `anim::` as a whole; that stands in tb/after.txt, by the rule of 21:59.
own.rs: what_only_this_one_does_is_seen, no_two_of_a_class_do_the_same, the_same_twice_and_never_the_same, a_head_does_what_it_can_of_it, what_they_are_asked_for_they_do, whoever_waits_has_seen_it, whoever_stands_about_does_it_too, some_of_them_see_it_coming, a_cuff_with_play_gives_as_far_as_it_goes. habit.rs: nobody_is_forgotten_and_nobody_is_in_it_twice, the_first_of_a_class_is_as_its_class_is, rows_are_within_reason. held.rs: whoever_has_a_seat_sits_on_it, a_hand_that_has_been_set_stays_so, nobody_goes_through_a_tray, whoever_lies_there_lies_on_it, and the old ones for clamps, hems and jumps, for all 103. servo.rs: asleep_on_their_feet, they_strike_together_and_each_in_its_own_way, and nobody_born_is_any_different with its 147 numbers as they were. gait.rs: nothing_dark_stays_in_the_air. grasp.rs: whoever_rolls_stands_on_a_belt. look.rs: what_the_books_say_is_seen (this one and the three of habit.rs also out of the shared build of 21:24). body.rs: whoever_is_asked_is_asked_once (compiled at the gate, NOT RUN).

**Pictures** (S/motion/pics, `.jpg`): all 103 on the rail, five to a sheet: bq0 .. bq20, fq0 .. fq15, nq0 .. nq15, lq0 .. lq20, sq0 .. sq15; standing st1 .. st7, sf1, sf2, sn1, sn2; walking w1, w2; afraid fr1; the new efforts one by one e1 .. e4; heads in cups cb, cf, c1; belt b1, b3; tray b2, r1; asleep a1; going dark d1, d2, d3; broken g1. Everybody dressed, knees together, nobody upside down.
