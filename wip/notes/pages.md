# Report: somebody in a thing (builder "pages", 29 December 16:55 to the pause, 30 December 01:05 UTC)

S = /tmp/claude-0/s/988394540130/scratchpad. The diary, S/notes/diary_pages.md, ends with "PAUSE 30 December": what comes next, step by step.

## 0. In short

* **Built: all five steps of the brief, and all of it is in the shared tree.** Nothing is left in my copy.
* **Not proved as a whole.** Of my 41 tests 23 have been green, and only on the state of 20:40; 18 have never been seen green: 2 fell and are mended but were not run again, 7 ran out of time on a full machine, 9 have never run. The run that was to settle it was still waiting in the line when the pause came.
* **The picture you wanted first is still open.** The lantern by night has been seen in the running game only with its faults (light too hard, one lantern missing). Both are mended; nobody has seen them mended.
* **It can be reached by whoever plays.** All six commits are contained in 9c9d102. Creative mode's page of everything hands these things out (`life/plenty.rs`). The build of the two libraries that went up had begun at about 23:12, before my last two packages; what exactly is in them I do not know.

## 1. What is there

**Commits:** `d6208b1` pages, look round, one door, the shape of thirteen things, limbs and plates, the four small and awake, the bridge, the page of the book · `0fab31b` the shells as they come out of the Intake, eight notes, who knew her, one lot, what lies in a lantern's light, the backbone's crack · `2822c3e` a texture that there was not (a panic, found in the first picture), a goliath's things for a hand · `ecf4d1a` the light of a lantern, the names of the voices · `0f2a768` what people say of the twenty-two · `78b6f84` cells and oil.

**A page to each, and she is where the thing is.** `Society.wrought` (by number), the number on every carrier, `soul_in`, `Berth::Wrought`, `Droid.into`. `whereis.rs` looks round twice a second near by and once a night everywhere: found twice, the farther one gets a page of its own with nobody in it; found nowhere two nights running, a head on the counter and the page closed; in a grave for two days, nowhere; in a child's hand, whoever they live with has it in the morning.

**One door** (`helped`, 21 `Does`): lock, pick, rock, wound, needle, stair, fall, rain, blow, dark, price, bench, door; for the player and for anybody else.

**The shape** (`droid/wrought.rs`): real limbs of that very model, cut clean, with iron, dull brass, leather and zinc. Nothing is on them that was only fastened to her (`husk`); then the rasp, the chalk, the seam. Ten models never had a shell: theirs is beaten out of staves.

**Limbs and plates:** latchkey, helve (four heads), stitch, stick, shellback (three pieces), brolly, backbone (the seventeenth maker). **Small and awake:** lantern (a light one can carry, real for the four nearest), lodestar, hindsight, valuer; besides them shapes and pages of sidearm and longeye, whose trigger is the riders'. They want a cell in twenty-one days, oil in ten, and a word; they notice whose hand they are in and what is done with them; of their own accord they say only what is so just then.

**On the screen** (`bloom_godot/src/goods.rs`): one's own hand, other hands, worn, the ground, the square in the bag, the card, the shelf; one talks to whoever is in what one holds.

**What people say of them** (`words::about`): two lines each for seller, buyer and street. The street's and the buyer's are called; the seller's wait for the counter.

## 2. How it was seen

**Tests.** The one build they ever ran with is that of 21:24, state `d6208b1`; results in S/tb/res/bin.1798577785.2055956900. Five packages have come on top since, so the green ones have not been run with what is there now either.

* *Green (23).* `life/wrought/tests.rs`: nobody_is_in_two_things_or_in_none · nobody_stays_in_a_grave · nothing_with_a_number_is_joined_or_faded_or_melted_or_eaten_by_a_recipe · nobody_under_eighteen_has_one_or_is_told_of_one_or_is_made_into_one · an_old_world_opens_and_is_the_same_and_grows_by_nothing · she_does_for_somebody_what_they_have_done_for_her · it_wears_by_being_used_and_a_bench_puts_that_right · whoever_has_something_for_it_is_helped. `tried.rs`: a_lantern_opens_half_shuts_and_shuts_and_shines_as_far_as_that · a_hand_with_a_needle_mends_what_one_has_on_and_is_never_used_up · a_brolly_opens_by_itself_and_under_it_it_does_not_rain · a_backbone_strikes_as_hard_and_as_far_as_it_is_sold_for · they_have_the_lock_changed · whoever_is_stolen_calls_for_whose_she_is · she_notices_what_is_done_with_her · townspeople_take_out_what_they_have_when_it_is_wanted · whoever_is_not_willing_does_what_the_iron_does. `words.rs`: nobody_is_at_a_loss_and_nobody_says_it_twice. `good.rs`: there_is_one_thing_for_every_model_that_is_sold · a_good_arm_makes_a_better_thing_and_a_clamp_a_worse_one. `droid/wrought.rs`: it_is_the_same_one_every_time_and_grows_while_it_is_made · a_stick_stands_on_the_ground_and_a_lamp_hangs · it_lies_on_what_it_is_put_on.
* *Fell, mended, not run again (2).* every_thing_can_be_made_of_every_model (size of a goliath's things) · whoever_has_plenty_of_everything_has_these_too ("Your bag is full").
* *Out of time after 40 minutes, no verdict (7).* wherever_the_thing_is_there_she_is · a_lantern_shuts_for_whoever_she_likes_when_somebody_draws_and_opens_for_whom_she_cannot_bear · a_lodestar_points_to_one_person_and_lies_for_those_she_is_fond_of · a_pair_of_eyes_at_the_back_of_ones_head_says_who_follows · a_valuer_is_out_by_a_fifth_and_by_a_twentieth_after_years_at_a_till_and_values_nobody · its_card_says_how_it_is_with_it · plates_keep_off_what_they_are_sold_for.
* *Never run (9).* what_one_looks_for_lies_in_her_light_first · two_of_one_lot_know_one_another · a_valuer_says_on_the_first_of_the_month_what_she_would_fetch · a_backbone_cracks_and_has_what_the_other_held · whoever_knew_her_says_so_and_whoever_signed_speaks_of_the_weather · whoever_has_a_cell_or_oil_in_their_hand_looks_after_what_wants_it · nobody_says_anything_of_their_own_accord_that_is_not_so · everybody_goes_on_having_their_own_eight_notes · nothing_is_on_it_that_was_only_fastened_to_her. Nor world::things::tests::everything_has_a_shape_and_a_picture, the sound tests with the new sounds, or what_it_costs_to_look_about (ignored).

**Whoever was born** (`same`; my line of 00:43 in asks.txt gave only the first half of this). The library of 23:48 against that of 16:26, before I began: looks and faces do not differ in one line, moves only by two new lines of an act that is not mine. Against S/h_old, with which `same` itself compares (27 December, before the androids), nearly everything differs: 650 of 650 moves, 588 of 595 faces. That was so at 16:26 already, so it does not come from this work; whether it is as wanted, you have to say. Folk, days and street are not measured.

**In the lab** (without the game): all thirteen things out of all 84 models that have arms pass `wares_prev check`; stripping a shell twice changes nothing for all hundred models.

**Pictures** (S/shots/pages/). The best three: `plates.png`, `limbs.png`, `sheet_shellback.png`, which you took at 22:12. Besides: `hands.png` · `sheet_*.png`, thirteen sheets; those of backbone, lodestar and valuer are of 18:05, before the shells were stripped and marked, and want drawing again · `in_somebodys_hand.png`, `on_somebody.png` · `before_ones_own_eyes.png`, `in_the_bag.png` (00:49). Out of the running game only `game/lantern_hand_night.png` and `game/lantern_given_night.png`, with the library of 21:08, which show the faults named above.

**What it costs:** a stick 16 ms, a lantern 29, a shellback of five limbs 78 to 116, on the thread of the tailors.

## 3. What is not there, and what was not tried

* **Not seen in a window:** the mended lantern; all places at once; the squares of the bag in the game; talking to whoever is in what one holds. Lists are ready: S/pages_lab/three.txt, day.txt.
* **Not cleared:** the hand of the stick stands open in every picture, also in the one you took, while the code bends its fingers by 70 as long as set < 2. A fault, or the lab does not hand `set` on.
* **Lines without a caller:** HungUp, Uncalled, Undone, Blooded. The hooks belong to the house and the order. The five lines each of sidearm and longeye are not said yet.
* **With the riders:** the roadster is in the tree (`aa591e8`); the weapons' refusing, the bodies and the four at home are theirs, see their diary.
* **On the list for afterwards** (S/tb/after.txt, two lines of mine): the neighbours' tests, and `same`.
* **Left as it is:** out of a service body without arms there is no thing with a hand in it; a goliath's helve is a fifth smaller than she was.
* **What I changed outside my own files:** lines in S/tb/asks.txt, two in S/tb/after.txt, 104 pictures in S/mill/wares/ drawn again. **Left lying because of the pause:** S/pages_lab/target (196 MB) and S/pages_lab/check (92 MB), only cargo's output, to be deleted when the lab is not wanted any more.

## 4. What the next one must know

1. **Nobody is put into a thing by hand.** `Society::is_made_into(Making)` writes the page and gives the number; `goods_of(no, shape)` is what it is carried as; `page_is_closed(no)` when somebody is taken out of it.
2. **Ask `soul_in(&stack)`**, never `locked`. `Bag::count`, `take`, `pull` and `spend` pass over a thing with a number.
3. **A new thing** is a function in `droid/wrought.rs` and a word in `shaped`, in `HELD` in its tests, a row in `WARES`, a line in the table of the book. Limbs are stripped by themselves (`Work::limb`).
4. **What moves is heard** (`Stage::one_of_her_notes`), and what somebody says of their own accord has to be so (`When`).
5. **A texture named in `world/things.rs` that there is not** is no error at build time but a panic in the first picture.
6. **Tests of `tried.rs` take 25 to 40 minutes each on a full machine;** ask for them when it is empty. For pictures always `open=works5`: making a world takes up to 18 minutes.

## 5. New files

* `life/wrought/mod.rs` the page about each of them, and how one comes to be · `wares.rs` the twenty-two rows · `good.rs` what somebody is good for · `whereis.rs` where they are, by looking · `helps.rs` the one door · `acts.rs` what they need, notice and say when · `uses.rs` the button, and what they do unasked · `words.rs` what they say, and what is said of them · `tune.rs` their eight notes · `tests.rs`, `tried.rs` the proofs.
* `droid/wrought.rs` the shape of all of them, and in it `husk`, what is left of a shell when everything loose is off it · `droid/of.rs` out of whom a weapon is.
* `bloom_arms/src/of.rs`, `parts/great.rs`, `coats/works.rs` the same for the gunsmith: colours under a number, the parts and the metals of the seventeenth maker.
* `bloom_godot/src/goods.rs` hand, back, ground, square, card and light on the screen · `godot/scripts/ui/good_card.gd` the card.
* `docs/systems/things-with-somebody-in-them.md` the page of the book, with the recipe for one more thing.
