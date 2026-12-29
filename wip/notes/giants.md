# Report: the great machines

## What is there

**In the shared tree:** `6ac8851` (20:00) all seven machines and the lantern, five sounds, the check that looks at both houses, the viewer, the page. `530a439` (20:46) no two go through them alike; a plate may be rolled thinner; how far the blows are heard, and that the band waits for them. THIRD

| id | what it is | options (words for ever) | triangles / parts |
|---|---|---|---|
| `regulator` | the Tongue: somebody in a frame under a pivot, there and back in two beats; an iron at their heels touches a leaf of copper, and that is the beat | beat on off slip motor | 13,273 / 92 |
| `tower` | Monday (`Spec::long` 1, strikes on 0 of 8) and Tuesday (2, on 4 of 8): a head on four legs, 13.6 x 13.8 x 19.2 m, whose lower jaw is the ram; the Ringer in her pulpit | brick bar rest lean egg | 35,152 / 227 and 37,248 / 240 |
| `two` | the Two: grown out of the pier, two heads, three arms | hold let look | 23,827 / 177 |
| `points` | the Pointsman: a cage on a mast, eight arms, eight levers, a dial, a bell | call all ask bell dial | 20,525 / 163 |
| `old` | the old lady: 28 m of masonry, four eyes of fire, a slot, a mouth, two tusks | slot tap blast | 24,436 / 216 |
| `lantern` | the lantern beside her neck, a make of its own (nobody in it) | burn | 1,184 / 9 |
| `hat` | her hat: takes whoever comes up the skip; one lid shuts before the other opens | lid turn | 15,066 / 78 |
| `stand` | the rolls, five that are one (`Spec::long` 1 to 5): .16 .11 .075 .05 .03 m | roll twice iron | 9,049 / 33 |

From fifty metres each has a coarse form out of the game's own `coarse.rs` that reads as itself against fire (`mill/giants/far.png`).

**How they keep time.** Two numbers, both nought as long as nobody says: `Now::beat` (which beat of the house it is, to a hair) and `Job::beat` (on which beat a job began). By them a habit and a score strike on the same beats, so that one cannot see where the one ends and the other begins. Until the bridge and the core fill them in (`house`, `control`) everything works, each by its own time.

**No two alike.** Under the towers: how they sit, two blows or three, one quarter turn between them or two, it jumps from under the die, it goes up with the die and is let fall, a link of the chain catches; elsewhere a hand slips and has them again, a lamp goes out and is shaken, a bolt sits fast, the iron slips off, a lever does not want to go, the wrong lever stirs, a lip opens at the second go, half of the trap lets go before the other, a plate is thrown back, comes out askew, stands still half out. Nothing heavy leaves its beat for it.

**Small things in files of others** (with the lead's word, or by the rule of 18:53): `droid/pressed.rs` (how much room there is counts, and not how long it is; a plate may be rolled thinner), `life/mill/taste.rs`, `heard.rs`, `sound/great/place.rs` (which hall they belong to), `mill_band.rs`, `mill_noise.gd` (REACH), `pulse.rs` (HEAVY), `works.rs` and `heads.rs` (`beat: 0.0`), `examples/mill.rs`.

## How that was seen

* `mill check`, every option, four sorts of people, thirty times a second, both houses (and both towers, all five rolls): nothing wrong with any of the eight.
* Tests of the crate, by name, green: TESTS
* Tests of the core, on a build that holds the first two pieces: `droid::pressed` (12, among them `a_plate_can_be_made_a_thinner_one`), `life::mill::taste` (3), `sound::arms::mill` but for CORE
