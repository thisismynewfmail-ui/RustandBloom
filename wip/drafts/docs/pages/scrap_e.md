## Adding to it

Words first: an `id` of a station, an option, a way or a clip is saved in somebody's world. It is for ever, and lists that are saved by place (`CLIPS`, the racks in `civ/own/mill/inside.rs`) only grow at the end.

**An option for a station there is.**
1. In its file in `bloom_mill/src/station`: a line in its list of options, an arm in its score. When something is really done to somebody in it, say so with a `Deed`; when somebody may say something, with `say`. Then `mill check` until nothing is wrong ([machines that move](machines-that-move.md)).
2. In `bloom_mill/src/works.rs`: when it can begin, with what in it and what comes out of it, in the arm for its station in `offers_to`; and a row in `HOW` for how quick, how cruel and how kind it is.
3. In `life/mill/taste.rs` a row for it. `somebody_has_thought_about_all_of_it` asks.
4. If it does something to somebody that no other option does: an arm in `is_seen_to` or `goes_through` in `life/mill/deeds.rs`. Call what the rest of the game calls (`comes_off`, `goes_on`, `wake`); do not write to a limb by hand.
5. In `needs` in `life/mill/own_hands.rs`: what has to stand at the gate for it. Then `there_is_somebody_for_every_lever` tries it, and so does the drill.

**A station.** Its machine first, with a line in `ALL` and in `SAID`. Then:
1. its line in `posts` in `bloom_mill/src/plan.rs`, with the bay in either house (99: this one has none), and its ways in `graph`; at the end of `CLIPS` in `bloom_mill/src/works.rs` its name;
2. who is sent there and when (`next_for`, `course`), what it can begin (`offers`), what a deed makes of a docket (`deed`);
3. where it stands, in `civ/own/mill/numbers.rs`. A desk comes by itself, and so does the lamp over whoever is in it (`over` in `civ/own/mill/lamps.rs` says which sort, and why);
4. who has the lever: a row in `OPENINGS` in `life/mill/crew.rs` for one of the staff, or one in `RUNS` in `life/mill/fitted.rs` for a head that is built in;
5. its ways are laid (below), and `DRAWN` goes up by one.

**A way.** A line in `graph`, with the name of the station it leaves and the number of the way out that the scores mean by it. It is as long as is written there until it has a course. Rails and rings follow the ruler in `civ/own/mill/rails.rs`; for everything else `lay_all` in `civ/own/mill/course.rs` finds one through the bare house (`bare`), round everything that is there already, and gives back the lines for `civ/own/mill/courses.txt`; give it the lines that are to stay as they are. Then the tests `every_way_has_been_laid` and `no_way_goes_through_anything_without_a_hole`, and `DRAWN` goes up by one. The hole in the wall comes by itself.

**Something in the house: a wall, a stair, a machine moved.** Whatever has a place for a head stays where it is in the order. Add one to `DRAWN` in `civ/own/mill/numbers.rs`: worlds that were saved with an older drawing are drawn anew when they are opened (`life/mill/once.rs`), and nobody is in a wall afterwards.

**A lamp.** A row in one of the tables in `civ/own/mill/lamps.rs`: which sort (`Make`), where, and why. If you cannot say why, there is none. Few lamps and black between them; whatever glows down there and is neither a machine nor furniture stands in that file.

**Something that is said.** At a station: a line in `LINES` of its file. Between stations, by the staff, over the counter, afterwards: a line in the table for whoever says it in `life/mill/words.rs`, under the moment it belongs to and the way of whoever says it (`Temper`). A new moment needs a line for everybody (`Any`), and somebody who calls `may_say` or names it in `topic`. Up to a hundred and thirty letters, a whole sentence, short and dry; they are polite there. What stands in braces has to be so, or it is not said. The word *machine* is not used by anybody: it means something else in this world.

**Somebody for the staff.** A row in `OPENINGS`: the post, a second one, the make, the name that goes with the post, how they go about it and how much they like it. A small house has the first eight.

**A page.** A script that extends `godot/scripts/ui/works_page.gd`, its name in `SCREENS` in `godot/scripts/game.gd`; a `Counter` in `life/mill/own_hands.rs` with the page and the verb that go with it, and which piece of furniture opens it (`counter_at`); what it asks for as a `#[func]` in `bloom_godot/src/works_pages.rs`, which hands on to `life/mill`. The pad and the keys come with the page, if every key on it is a `button` or `hot`. Then a round of it in `godot/scripts/drill_desks.gd`.

**A sound.** An arm in `sound/arms/mill/once.rs` or `sound/arms/mill/going.rs` and its name in the list in `sound/arms/mill.rs`; a test says if it is too much like another.

## Do not

* move anybody by writing to their berth. Whoever is in the works is where the clockwork has their docket (`Berth::Line`), and `is_there_now` writes the one down from the other.
* do something in `bloom_godot` or in a script that ought to be so. The picture may be behind, or not there at all.
* throw the world's dice in there. Every single thing has its own (`by_other_dice`), and a test holds everybody who was born to what they were before there was a works.
* keep something to yourself between two steps that is not saved. A works is put away in the middle of a cut and goes on between the same two seconds.
* let anything wait for something on a way that stands as a whole. That is how it locks.
* read a face for a number. The docket says what the house knows, and the person says what is so; where they have come apart, the docket is read again (`reads_again`).
* put a light somewhere because it is dark there.
* let anybody in who is not grown, or have anybody undressed for the sake of it.

## Tests, and how to look at it

```bash
cd rust
cargo test --profile quick -p bloom_mill                     # the machines, the plan, the clockwork: without the game
cargo test -p bloom_core -- life::mill civ::own::mill        # everybody in it, and the building
cargo test -p bloom_core -- life::mill::whole_way --nocapture   # one of them from the street to the end, line by line
```

`life/mill/proofs.rs` has the works as a clockwork: a day in one piece is a day in steps, it is saved in the middle of a cut, nobody is in two places or in none for four days, whatever is done to it works again next day, twenty works cost next to nothing. `life/mill/lives.rs` is about those in it, `life/mill/counters.rs` about the pages, `life/mill/touched.rs` about bare hands, and `life/mill/whole_way.rs` goes along with one of them from beginning to end. In `life/mill/trial.rs` are those that only show something and are asked for by name: `TRIAL=levers cargo test -p bloom_core -- life::mill::trial::levers --nocapture` says from which lever one gets to the stairs. The tests of the building (`civ/own/mill.rs`) walk through it on foot.

In the real game, with real keys and nobody looking:

```bash
godot --headless --path godot -- play drill=mill_line,mill_cups,mill_limbs,mill_feet,mill_cubes,mill_sold,mill_seams seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=mill_door,mill_map,mill_keeper,mill_scales,mill_levers,mill_shelves,mill_wall,mill_follow,mill_keys,mill_pads,mill_odd seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=house_cage seed=5 culture=2 patience=400
```

`culture=3` is the black house. The first row is what the hands do and whether anything jumps (`godot/scripts/drill_mill.gd`), the second is the counters and the desks (`godot/scripts/drill_desks.gd`), the third is the cage (`godot/scripts/drill_house.gd`).

**To see it**, in a running town, from places in the house's own room or from in front of its machines (the head of `godot/scripts/studio_tour.gd` has all of it). Every frame is a twentieth of a second, however long it takes to draw:

```bash
SHOT_FPS=20 tools/shot.sh /tmp/a.png 960x540 res://scenes/main.tscn -- shot=/tmp/a.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3
SHOT_FPS=20 tools/shot.sh /tmp/a.png 960x540 res://scenes/main.tscn -- shot=/tmp/a.png play seed=5 culture=2 hour=14 tour follow=front hud=1
```

The second goes along with one of them, from the counter to wherever the letter sends them; with `blind=1` it only says what is seen, and needs no window. `tour descent` goes down through all of it and says what each floor costs. The house by itself in a meadow, with its whole clockwork in it, comes sooner (`mode=works`: `godot/scripts/studio_works.gd`, `bloom_godot/src/works_trial.rs`), and with `live=` a folder it stays open while one tries things (`godot/scripts/studio_live.gd`). One machine by itself: `mode=mill` (`godot/scripts/studio_mill.gd`). A hall to try fire and air in: `mode=hall` (`godot/scripts/studio_hall.gd`, `bloom_godot/src/mill_hall.rs`). Only what is heard: `mode=noise` (`godot/scripts/studio_noise.gd`). Numbers of the light can be turned while one plays (`godot/scripts/knobs.gd`).
