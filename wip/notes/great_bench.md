BENCH, stopped by the pause of 30 December (00:56 UTC). All five machines are in the shared tree. Not all of them are clean, and a second piece with mends lies in my workshop, uncompiled. Nothing of mine is running. The section "PAUSE 30 December" at the end of S/notes/diary_bench.md has everything needed to go on. I wrote no S/notes/reports/bench.md: this message is the report.

## In the tree
- **Commits:** the heron `husk` is 522111a (29 Dec, 22:34). The cobbler `last`, cricket `rasp`, harp `harp` and saddler `saddler` are f44229c (30 Dec, 00:42).
- **What they have:** every option of 73, 3.2, both houses, all tempers, people with missing parts, a habit, words (245, 299, 312, 162 and 305 lines), dice in every option, and what may go wrong while she waits (the heron only its own slips).
- **My copy:** S/copy/bench stands at 107734f and is clean.

New files in bloom_mill/src:
- `peel.rs`: where each plate of somebody is cut out, and what is left under it.
- `station/<id>.rs`: what each machine is made of, and what it does by itself.
- `station/<id>_score.rs`: what it does with somebody, option by option; the five tests stand at the end of `husk_score.rs`.
- `station/<id>_lines.rs`: what is said there.
- `docs/systems/what-she-was.md`: the page about all five.

Also new: `rhythm` in `phrases.rs`, 13 sounds in `bloom_core/src/sound/arms/mill`, and two rows in `cradle::lies` (umbrella and spine lie from corner to corner).

I read every line of the five once more for second meanings and said 120 lines and several option names more plainly.

## How it was seen
- **Tests:** five passed at 00:25:
  - `a_plate_comes_off_whole_and_once_and_only_where_there_is_one`
  - `what_is_served_is_finished`
  - `none_of_them_is_heavier_than_a_house_can_carry`
  - `people_of_every_temper_have_something_of_their_own_to_say_there`
  - `nothing_goes_by_what_is_worked_out_only_after_it`

  They ran on my copy as it was at 23:53. They have not been run on f44229c itself; that was only compiled at the gate.
- **Beat:** every heavy blow falls on it.
- **Table's questions**, asked with a tool of my own: clean but for the beat of the moment in four shorter options. Table brings those rows in their next piece. Until then `at_the_twenty_seventh_beat_something_strikes` will be red for harp true, saddler net, rasp foot and last spare.
- **Pictures:** I looked at strips of every option. The best are in S/mill/bench/look: `big_rasp.png`, `big_harp.png`, `big_saddler.png`; also `big_last.png`, `big_blank.png`, and `h_all.png` for the heron.

## Not clean in the tree
My diary of 00:22 says `last blank` was mended. That was wrong: I had not yet read the log.

| Machine | Fault | Found by |
|---|---|---|
| `last` | `blank`: the right arm is 6 to 8 cm short just after beat 27 | plain check |
| `harp` | `lash`: a bone jumps 1.7 m; `wheel`: a forearm is whipped round 2 m | `who=2` |
| `rasp` | `point`: a forearm is whipped round 1.7 m | `who=2` |
| `saddler` | `canopy`: a forearm is whipped round 1.7 m; `straps`: twelve stitches jump about 2 m; the threads hang wrongly at the end of nearly every option | `who=2` |

The plain check finds nothing wrong with husk, rasp, harp and saddler. With `who=2` husk is clean too; last was clean with `who=3`, but in an older state.

## Not in the tree
All of this is in S/mill/bench and **has never been compiled as it stands**; `sync4.py` brings it over:
- the mends for the saddler and for `rasp point`
- `Job::tune`, so that the harp and the cricket play her own eight notes; order sets it as soon as the field is there
- my part of the picture tool, `examples/mill.rs`
- a paragraph on my page and a sentence for `table-for-two.md`

`last blank`, `harp lash` and `harp wheel` are not mended there either. The diary says how.

## Never tried
- the newer rule in `check.rs`, that a machine is not torn out of what it was practising when work comes
- `who=6`
- anything in the running game
- pictures of three late changes: the wide net, the seal at the governor, the lacquered mantis of the black house

## For whoever goes on
1. Run `b.sh`, mend the three left over, and run `every`, `asked`, `check` and `check who=3`, then `who=6`, for all five.
2. Look at the pictures not yet seen, then `takein`, `sync4.py`, `handin`.
3. Before standing in line, run `git merge-tree --write-tree HEAD <mine>`. The gate passes over a hand-in that is in dispute without a word until its own turn; mine was passed over twice like that.
4. My line with `who=6` in S/tb/after.txt only holds after step 1.
5. Whoever draws the cloth in the game needs two things from S/tb/asks.txt: at the heron the thing begins as one of her plates and is drawn as that plate until `Serve` (00:17), and an umbrella lies shut there (00:06; order says at 00:13 that theirs has it).
