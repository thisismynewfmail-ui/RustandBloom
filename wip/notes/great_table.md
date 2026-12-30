# table · the table for two and its five machines (30 December, 01:00, stopped by the pause)

**The kit, the table and four of the five machines are in the shared tree. The fifth, `round`, is whole but not in it:** its hand-in was waiting at the gate when the pause came. The same piece carries the mends and the liveliness the other four have got since 23:15.

## In the tree

| | options | commit |
|---|---|---|
| the kit and `cradle`, the table for two | | 8da3e21, 976d316 |
| `clasp`, the handshake, with its sounds | 8 | 976d316 |
| `usher`, the ushers | 6 | 003352b |
| `crossing`, the crossing | 6 | b330bac |
| `fitting`, the fitting room | 4 | bc99242 |

## Not in the tree

1. **`round` (5 options) and what the others have learnt since.** One commit, 2d0c70d, in `/tmp/claude-0/s/988394540130/scratchpad/copy/table`, on top of 107734f. The same as a patch: `/tmp/claude-0/s/988394540130/scratchpad/mill/table/pause/round_and_all.patch.md`.
   - **It mends a fault that is in the tree now.** When a table comes to a machine that was practising, its arms can jump by up to a metre, 0.9 seconds into the job. That goes for every machine that uses the table, so also for those of bench and proving. If nothing else goes in, this one number should: `cradle.rs`, line 1019, `s.leaves(a, 1.5)` becomes `0.86`.
   - Two small last changes in it have never been compiled: 9 lines in `doll.rs`, one arc in `round.rs`. Nor has the whole of it on top of the newest tree.
2. **The game does not lift their elbows yet.** The scores ask for it when somebody leans far over the table, and nothing in the core reads it, so there an arm can go through the table's edge. The mend is written with a test and not compiled: `/tmp/claude-0/s/988394540130/scratchpad/mill/table/pause/elbows.patch.md`.

## How it was seen

The build of 00:32, which has everything but the two last changes:

- **`mill check`:** nothing wrong with any of the five, in both houses and all variants. Every heavy blow is on the beat (clasp 30 of 30, usher 64 of 64, crossing 12 of 12, fitting 18 of 18, round 19 of 19).
- **Tests of the table:** 5 passed, 1 ignored (the long one; I ran the same check with the picture tool, see the next line). They are `everybody_reaches_the_cloth`, `what_happens_at_the_table_is_said_once_and_in_its_order`, `at_the_twenty_seventh_beat_something_strikes`, `no_two_at_the_table_are_treated_alike` and `whoever_is_asked_at_the_table_has_something_to_say`.
- **`check who=4`, with many more sorts of people:** nothing wrong with clasp, crossing (build of 00:02) and fitting. In `round load` the arm was whipped round behind her; that is the arc I have taken out, and it has not been checked again. At the ushers only the loops of the empty frame jump, in the moment it vanishes. That belongs to the dock.
- **With my own eyes:** every option of all five, eight moments each (build of 00:02), five of the accidents from near, and four seeds beside each other. In four of the machines the four seeds now differ. **At the crossing they still look nearly the same from eight metres**; that is not solved.

## Not tried

- **Nobody has seen any of it in the running game.** All pictures are the workshop's own.
- The tests of the shared tree for my lines and sounds in the core (`talk`, `taste`, `sound::arms::mill`, `heard`, `docs`) have not been run by me. The gate has compiled them.
- My tests ask every machine with the table in it, so also those of bench and proving. Together they have not run.

## What the next one must know

The order of work and what cannot be seen in the code stand at the end of `/tmp/claude-0/s/988394540130/scratchpad/notes/diary_table.md`. In short: hand in the copy, then the elbows, then `check round who=4`, then the tests of the tree, then look at the machines in the game. After that the crossing needs something that differs from table to table.

This report is also in `/tmp/claude-0/s/988394540130/scratchpad/notes/reports/table.md`.

## The new files

All in `rust/crates/bloom_mill/src/station/`, but for the page.

- `cradle.rs`: the table itself, how whoever sits at it is measured and held, how it comes and goes, and the tests every machine with a table is put to.
- `cradle_asks.rs`: how something is asked of her three times, what she does with herself meanwhile, and what goes wrong.
- `clasp.rs`: the handshake, its two arms, its wooden head and its lines.
- `clasp_score.rs`: its eight options, second by second.
- `usher.rs`: the glove, the torch and the ring that seat somebody opposite herself, or have her back.
- `crossing.rs`: the reading lamp, the lens and the sheet, and the eleven beads that go over.
- `fitting.rs`: the revolving door, the bodies in its wings, and the floor of rollers on which the first step is taken.
- `round.rs` (not in the tree yet): the wheel in which whoever has another body learns to go on it.
- `docs/systems/table-for-two.md`: how the table works, and how one adds a machine to it.

## The pictures that show it best

- `/tmp/claude-0/s/988394540130/scratchpad/mill/table/look/h1_all.png`: all five at their moment, in the black house.
- `/tmp/claude-0/s/988394540130/scratchpad/mill/table/e_hands.png`: the fitting room, standing on her own hands.
- `/tmp/claude-0/s/988394540130/scratchpad/mill/table/look/usher_options.png`: the ushers, every option. The other four lie beside it as `<machine>_options.png`.