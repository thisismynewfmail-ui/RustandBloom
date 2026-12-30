REPORT, ways (06:16 by the machine's clock)

Everything of mine is handed in. The last Rust is 984c8d3; 069e4bd after it is only the drill. No game, build or test of mine is running.
All my tests, and those I touched, are green in the guard's round at dc0e9a6 (05:53). The two still red there are in double.rs and are not mine.

## Done, and how it was seen

**1. Everybody once (seams)**
- `mill_seams` looks at every picture without a window, at 20 pictures a second, and goes by what is drawn.
- Municipal house, library 02:04, 1200 pictures: nobody twice. Four things moved too fast. The one real jump was a limb, 3.39 m from a peg behind a wall to a tray. That is mended in e518e33.
- Black house, library 03:55, 800 pictures: nobody twice, nothing moved more than 0.53 m at once. What was left:
  - limbs that snapped round at the bends of a belt: mended in 96c967b;
  - limbs tumbling in chutes;
  - a head that comes up the hatch of the vault too fast when the station itself is out of sight: left as it is;
  - one false line from the tool itself: mended.
- Also mended this night:
  - whoever is called out of the hall is taken to the scales from where they stood;
  - what falls in a chute no longer lags behind and then jumps;
  - an arm across the bay waits for the hand over the pegs.
- Tests: `ride::what_lies_on_a_belt_turns_with_it`, `ride::nothing_jumps`, `ride::everybody_is_seen_exactly_once`, `shown::what_nobody_has_seen_go_does_not_fly`, `shown::whoever_is_called_up_comes_from_where_they_stood`, `picker::it_reaches_where_it_is_told`.

**2. The shaft**
- The flow gave too few. With 96 and 90 frames (clock, e97f09f) it now has 40 to 49 people hanging in either house, 33 to 40 of them on the Line, and 21 to 23 heads in cups.

**3. The hand, in the running game**

| | municipal | black |
|---|---|---|
| line (read, talk, undo the cuffs) | keys, pad | keys, pad |
| cups (out, back in) | keys, pad | pad |
| pegs and belts | keys, pad | pad |
| belts, frames, jumping under one, tearing loose | keys, pad | keys, pad |
| being pushed by whoever hangs there | pad, 0.21 m | pad, 0.43 m |
| wall of blocks (take, talk, set down, stack) | keys, pad | keys, pad |
| sold, bought back, cut open | keys | pad |

- The last run in the black house (library 04:38) had no failure in cups, limbs and cubes. It was ended by memory at the beginning of feet.
- In the municipal house one check failed at the end: talking to the lower of two stacked blocks. The drill stood on the wrong side of them. It goes round them now, and that passed in the black house.

**4. The pressed**
- Carried, talking, set down, stacked, sold (2.80 and 4.00), bought back (7 and 10), and cut open again as themselves, in both houses.
- Mended:
  - a block with a ticket lay at the bottom of a well, and now stands in the shop;
  - whoever buys one has it under their arm;
  - a block is no longer for sale among the heads as well;
  - words hang over the block and not a pace beside it (984c8d3).
- Test: `touched::whoever_is_a_block_is_sold_as_one_and_is_who_they_were`, with the other seven in `touched.rs`.

**5. Your questions**
- **Crash:** the cause was our own way of trying things out, `CACHE_MODE_IGNORE`. You have it.
- **Graft:** in the running game somebody was there at all four moments I looked (option pot). In light's trial these stations had nothing to do, because `Toy::tries` finds no offer for them.
- **Rebuild:** I have not seen it at work in the running game.

**6. For others**
- The town first orders somebody for whatever sort of thing nobody at all is in (heads' request). Test: `proofs::what_nobody_is_in_at_all_is_ordered_first`.
- `lives::a_fortnight_over_the_counter` no longer depends on luck.

## Not done or not seen (second upload)

- **Speed is not where the brief wants it, by the last figures I have.** They are milliseconds of the main thread, before and after people are drawn, municipal house. The aim was under 1.5 together.

| place | before | after | together | library |
|---|---|---|---|---|
| gallery, -14 | 1.86 | 1.05 | 2.9 | 00:06, 20 pictures a second |
| deck, up the shaft | 1.26 | 0.96 | 2.2 | 01:05, 60 a second |
| before the stack | 0.65 | 0.70 | 1.35 | 01:05, 60 a second |

  8efefad, 25a1e14 and 4166ec0 came after that and are not measured. With `laps.own` each piece says what it costs ("ways: under way", "kept", "the hand", "set up", "laid out", "far off"). I have not looked for hitches or at what other floors cost on their own.
- **Nothing of this night has been seen in a window.** That means the hand over the pegs in the game, stacked blocks, and words over a plate. 984c8d3 was in no library I ran.
- Seams have not been run again since 96c967b.
- `drill=pad` has not been run again. Line and feet in the black house are with you.
- **Small fault, not mended:** `droid_room` of a plate says 3.3 x 0.7 x 3.4 m, probably measured by the bones of the body as it was. The camera in the window about what they are made of may stand too far off.
- `under_a_skirt.patch` stays out, as you decided.

## What the next one has to know

- **Drills:** `drill=mill_line,mill_cups,mill_limbs,mill_feet,mill_cubes,mill_sold,mill_seams`; `pad=1` for the controller, `culture=2` or `3` for the house, `secs=` for the seams. Load scripts for a question only with `GDScript.new()` and the source, never with `CACHE_MODE_IGNORE`.
- **Staff clear up:** a plate I had set down by the stacker was in the Outfitter's hands some minutes later. Whoever puts somebody down there may find them gone.
- **Too heavy:** a labour robot is too heavy to lift. The same button then opens the window about what it is made of, and with a window open one aims at nothing.
- **`works_ways.rs`, `Rider`:**
  - `among`: one of many far off;
  - `asks`: waits for the hand;
  - `mouth`: lies in a machine's mouth until its place on the belt comes by;
  - `anew`: nobody saw it go, so it is not brought.
- **`works_there()`** says `seen` for each person now.

## New files

Under `rust/crates/`:
- `bloom_core/src/life/mill/touch.rs`: what one reads on anybody and anything there, takes, and puts back.
- `bloom_core/src/life/mill/touched.rs`: its eight tests.
- `bloom_godot/src/works_hand.rs`: what the crosshair meets in a works, where things can go, belts and frames that carry or push one, and the tool that finds seams.
- `bloom_godot/src/works_many.rs`: hundreds far off, drawn a dozen at a time.
- `bloom_mill/src/station/picker.rs`: the hand on a spine that brings limbs from the pegs.

Under `godot/scripts/`:
- `pad.gd`: which button of the controller does what.
- `drill_mill.gd`: the self-test of the hands.

Changed in files that are not mine: `cast.rs`, `works.rs`, `shown.rs`, `routes.rs`, `run.rs`, `bargain.rs`, `scrap.rs`, `lives.rs`, `proofs.rs`.

## Pictures

All are from libraries of the evening of 28 December, in `/tmp/claude-0/s/988394540130/scratchpad/mill/ways/pics/`:
- `strip_1.png`: one person followed down the shaft.
- `m1_across14.png` to `m14_down14.png`: municipal house. `m13_store.png` was taken from inside a wall and is no use.
- `k1_across14.png` to `k7_stack.png`: black house. `k6_pegs.png` is too dark.
- `k_hand.png`: somebody read and speaking overhead.
- `picker.png`, `hanger.png`, `vault_pass.png`: single machines.
