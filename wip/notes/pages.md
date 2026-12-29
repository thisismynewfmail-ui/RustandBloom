# Report: somebody in a thing (builder "pages", 29 December, 16:55 to the end)

(DRAFT, written while the gate and the window were waited for; the lines with "??" are filled in at the end)

## 1. What is there

**In the shared tree** (through the gate): `d6208b1` pages, look round, one door, the shape of thirteen things, limbs and plates, the four who are small and awake, the bridge, the page of the book (86 files) · ?? the second package.

**A page to each, and she is where the thing is.** `Society.wrought` (a map by the number), the number on every carrier (`Stack`, `Garment`, `Piece`, `Vehicle`; furniture has it as its seed), `soul_in`, `Berth::Wrought` with its arms in all eighteen places, `Droid.into`. `whereis.rs` looks round twice a second near by and once a night everywhere; found twice: the farther one gets a page of its own with nobody in it; found nowhere two nights running: a head on the counter, the page closed; in a grave for two days: nowhere; in a child's hand: whoever they live with has it in the morning.

**One door** (`helped`, 21 `Does`), asked at the lock, the pick, the rock, the wound, the needle, the stair, the fall, the rain, the blow, the dark, the price, the bench, the door; for the player and for anybody else.

**The shape** (`droid/wrought.rs`): real limbs of that very model in a bend, cut clean, with iron, dull brass, leather and zinc off the bench of the weapons. Thirteen things out of a hundred models. Since the lead's four points nothing is on them that was only fastened to her: `husk` finds what goes round the bone and is the shell, takes the rest off, leaves the holes; then the rasp, the chalk, the seam; a plate has an edge of black iron with rivets, and one sees the ends of the ribs. Ten models never had a shell: theirs is beaten out of staves.

**Limbs and plates:** latchkey, helve (four heads), stitch, stick, shellback (three pieces, fitted to whoever wears them), brolly, backbone (the seventeenth maker, `bloom_arms/src/parts/great.rs`). The backbone cracks (beasts go, a crowd steps back) and has what the other held, 35 in 100.

**Small and awake:** lantern (the first light one can carry, real for the four nearest), lodestar, hindsight, valuer; besides them the shapes and pages of sidearm and longeye, whose trigger is the riders'. They notice whose hand they are in, who gave them up, what is done with them, whom they knew; they say of their own accord only what is so just then (`When`); they are known by whoever knew them, and whoever signed speaks of the weather; their eight notes are in every lid and at the foot of the stick, and with a full cell they hum all eight; two of one lot know one another.

**On the screen** (`bloom_godot/src/goods.rs`): one's own hand (before one's own eyes it rests on the fist or is so much smaller), other hands, worn, the ground, the square in the bag, the card `ui/good_card.gd`, the shelf; one talks to whoever is in what one holds with the key with which one talks to anybody.

**The page of the book:** `docs/systems/things-with-somebody-in-them.md`, with the recipe for one more thing.

## 2. How it was seen

**Tests** (bloom_core; `S/bin/tb life::wrought droid::wrought`): ?? results

* *that nobody is ever lost* (`life/wrought/tests.rs`): wherever_the_thing_is_there_she_is · nobody_is_in_two_things_or_in_none · nobody_stays_in_a_grave · nothing_with_a_number_is_joined_or_faded_or_melted_or_eaten_by_a_recipe · nobody_under_eighteen_has_one_or_is_told_of_one_or_is_made_into_one · an_old_world_opens_and_is_the_same_and_grows_by_nothing · she_does_for_somebody_what_they_have_done_for_her · it_wears_by_being_used_and_a_bench_puts_that_right · whoever_has_something_for_it_is_helped
* *that each does what it is sold for* (`tried.rs`): a_lantern_opens_half_shuts_and_shuts_and_shines_as_far_as_that · what_one_looks_for_lies_in_her_light_first · two_of_one_lot_know_one_another · a_lantern_shuts_for_whoever_she_likes_when_somebody_draws_and_opens_for_whom_she_cannot_bear · a_lodestar_points_to_one_person_and_lies_for_those_she_is_fond_of · a_valuer_is_out_by_a_fifth_and_by_a_twentieth_after_years_at_a_till_and_values_nobody · a_valuer_says_on_the_first_of_the_month_what_she_would_fetch · a_pair_of_eyes_at_the_back_of_ones_head_says_who_follows · a_hand_with_a_needle_mends_what_one_has_on_and_is_never_used_up · a_brolly_opens_by_itself_and_under_it_it_does_not_rain · a_backbone_strikes_as_hard_and_as_far_as_it_is_sold_for · a_backbone_cracks_and_has_what_the_other_held · plates_keep_off_what_they_are_sold_for · they_have_the_lock_changed · whoever_has_plenty_of_everything_has_these_too · whoever_is_stolen_calls_for_whose_she_is · she_notices_what_is_done_with_her · whoever_knew_her_says_so_and_whoever_signed_speaks_of_the_weather · townspeople_take_out_what_they_have_when_it_is_wanted · its_card_says_how_it_is_with_it · whoever_is_not_willing_does_what_the_iron_does
* *how they look* (`droid/wrought.rs`): every_thing_can_be_made_of_every_model · nothing_is_on_it_that_was_only_fastened_to_her · it_is_the_same_one_every_time_and_grows_while_it_is_made · a_stick_stands_on_the_ground_and_a_lamp_hangs · it_lies_on_what_it_is_put_on
* *what they say, and how they sound*: nobody_is_at_a_loss_and_nobody_says_it_twice · nobody_says_anything_of_their_own_accord_that_is_not_so · everybody_goes_on_having_their_own_eight_notes · there_is_one_thing_for_every_model_that_is_sold · a_good_arm_makes_a_better_thing_and_a_clamp_a_worse_one

**Pictures** (S/shots/pages/): `hands.png` the six hands · `sheet_*.png` thirteen sheets of a hundred, every one looked at, the last time after the lead's four points · `plates.png`, `limbs.png` · `in_somebodys_hand.png`, `on_somebody.png` people of the game with the real animator · `before_ones_own_eyes.png` · `in_the_bag.png` the squares in three sizes · ?? `game/`.

**What it costs** (the processor's own time, S/pages_lab/wares_prev): a stick 16 ms, a lantern 29, a shellback of five limbs 78 to 116 on the thread of the tailors; paintings 128x96 to 512x192, 40 to 5,300 triangles. ?? what_it_costs_to_look_about.

## 3. What is not there, and what was not tried

* **For the riders** (as agreed in asks.txt, 22:09 and 22:14): the weapons' refusing (`trigger`), the roadster, the four bodies and the post, the four at home and the piece of furniture they are; `is_given` and those seven on the page of creative mode. The five lines of the sidearm and the longeye are said only on their occasions (`Never` in `of_the_five`), and nobody says them yet.
* **Occasions that nobody calls yet:** HungUp, Uncalled, Undone, Blooded, Ridden have their lines (`words.rs`), but the hooks belong to the house, the order and the riders.
* **The counter's side** (order): `Making` is all that `is_made_into` wants to know; `Ticket.doors` is read off the houses in which she lived, not off a ticket; `clerk_would_say` has one reason for each model and life.
* **Not seen in a window:** ?? what is left. Not run: everything on the list for afterwards (S/tb/after.txt: the neighbours' tests, `same`).
* **Known and left as it is:** out of a service body with no arms there is no thing with a hand in it (the sheet leaves them out; `is_had_for_nothing` says so). The painting of a goliath's helve is a fifth smaller than she was: nobody could hold it otherwise.

## 4. What the next one must know

1. **Nobody is put into a thing by hand.** `Society::is_made_into(Making)` writes the page and gives the number; `goods_of(no, shape)` is what it is carried as; the look round does the rest. `page_is_closed(no)` when somebody is taken out of it.
2. **Ask `soul_in(&stack)`**, never `locked`. A thing with a number is to be sold, lent, lost and put away; `Bag::count`, `take`, `pull`, `spend` pass over it.
3. **What she looks like** is `Wrought::drawn(step)` -> `droid::wrought::shape`; `for_a_picture` turns it for a square. A new thing is a function there and a word in `shaped`, in `HELD` in its tests, a row in `WARES`, a line in the table of the book. A limb comes out of the Intake by itself (`Work::limb`); for a trunk or a cap ask `husk::bare` and `husk::marked`.
4. **What moves is heard:** `Stage::one_of_her_notes(no, at, loud)`. What somebody says of their own accord has to be so: `When`.
5. **The plain shapes** in `world/things.rs` are what is seen until the very one has been drawn, a second or so. A texture named there that there is not is a panic in the first picture: `world::things::tests::everything_has_a_shape_and_a_picture` finds it. (That is how I learnt it: from the first picture.)
6. **The lab:** `S/pages_lab/goh.sh` builds it, `see_prev.sh <name> <w> <h> kind:class/model:yaw=,set=,shape=,step=,steel=1`, `sheets_prev.sh kind`, `holds.sh` people with the real animator, `wares_prev check` every thing out of every model, `wares_prev dolls <dir>` for the machines. It is mine and goes away; the example is easily written anew out of `droid/wrought.rs`.
7. **Pictures out of the game** go quickly with a world that is there already: `play open=works5 view=2`, two words of an album (`good=`, `given=`, `laid=`, `talk=1`, `screen=bag`).

## 5. New files, one sentence each

* `life/wrought/mod.rs` the page about each of them, and how one comes to be · `wares.rs` the twenty-two rows · `good.rs` what somebody is good for, and how good that gets · `whereis.rs` where they are, by looking · `helps.rs` the one door · `acts.rs` what they need, notice and say when · `uses.rs` the button, and what they do unasked · `words.rs` what they say · `tune.rs` their eight notes · `tests.rs`, `tried.rs` the proofs.
* `droid/wrought.rs` the shape of all of them, and in it `husk`, what is left of a shell when everything loose is off it · `droid/of.rs` out of whom a weapon is.
* `bloom_arms/src/of.rs`, `parts/great.rs`, `coats/works.rs` the same for the gunsmith: seven colours under a number, the parts and the metals of the seventeenth maker.
* `bloom_godot/src/goods.rs` hand, back, ground, square, card and light on the screen · `godot/scripts/ui/good_card.gd` the card.
* `docs/systems/things-with-somebody-in-them.md` the page of the book.
