CLOCK: THE CLOCKWORK, AND EVERYBODY IN IT. Everything is in the shared tree (last hand-in 85958ba); nothing is left lying in my copy.
S = /tmp/claude-0/s/988394540130/scratchpad. Logs are named by program: t13 = 01:53, t14 = 03:15, t18 = 05:15, t19 = 05:35.

## 1. The tests
- **life::mill, t18** ($S/clock/mill_t18.txt): 91 green, 1 red, 1 ignored. The red one was `lives::somebody_is_let_down`; it is mended and green in t19 ($S/clock/two_t19.txt).
- I left `counters::there_is_somebody_for_every_lever` out of the t18 run; it was green in t13.
- **The two that never had a result**, each run alone on 28 Dec: `it_is_seen_to_or_it_is_put_off` ok (55 s), `forty_days_of_it` ok (411 s).
- **Clockwork** (bloom_mill `works::`, `plan::`, `flow::`, `toy::`, `ride::`): green, with 16 to 60 seeds.
- **The names doing, double, droid and so on**: four were still red in t13 and are not mine any more. What I know of the first three is in asks.txt, 00:50.
  - `doing::they_come_forward_for_a_buyer`
  - `double::nobody_who_was_born_has_changed`
  - `double::one_goes_down_and_two_come_up`
  - `droid::pressed::every_model_fits_its_mould` (perhaps mended since by d4e3812; I have not run it again)
- **The whole suite**: I got through the first part only (344 of 362 green, 16 red, 2 ignored; $S/clock/whole/rest.txt). You stopped the second half and gave it to the guard.

## 2. Alive while somebody looks
Core, half an hour of ours, t13, the same in t19 (`it_is_at_work_while_somebody_looks`, $S/clock/week_t13.txt with waits and reasons for every station). Per cent of the time at work, first / second half hour:

| | municipal | black |
|---|---|---|
| undoer.a | 73 / 64 | 88 / 87 |
| undoer.b | 52 / 57 | has none |
| header | 87 / 100 | 94 / 98 |
| strip | 72 / 74 | 65 / 77 |
| sorter | 73 / 78 | 66 / 93 |
| drain | 62 / 64 | 74 / 71 |
| jaws | 90 / 100 | 91 / 100 |
| shredder | 83 / 98 | 89 / 99 |
| cuber | 77 / 88 | 90 / 100 |
| furnace | 94 / 99 | 89 / 98 |
| ladle | 83 / 92 | 69 / 84 |
| cast | 66 / 74 | 77 / 88 |

- 29 to 35 stations are at work within any five minutes.
- Two bays did the same thing at once for 50 s in one of the four half hours, and not at all in the other three.
- 31 to 46 people hang there at any moment.
- **A week with somebody there day and night** stays level: 35 to 43 hang at the end of each day, 1700 to 1860 jobs, 39 to 66 new people and 7 to 40 ends a day.
- **Cost**: nineteen works far away take 0.019 ms a picture all together, the one somebody stands in 0.034 ms. Of a night's sleep that is 2.4 s out of 45 to 60; the rest is `Society::advance` for everybody else.

**Why the house ran dry on the fifth day:** a cube with somebody in it came out of the yard, went down the press's throat and had nowhere to go on the belt. Everything lay behind it until the careful bays stood still. Found and mended on the way:
- A head out of the copyist's mouth lay there for ever.
- Whoever lay in the yard as a cube and had been paid for never came.
- Whoever was copied stayed in the vault for ever.
- The mangle's and the forge's belts starved beside the press's.
- The black house's belt from the press is 155 m long now and held six cubes.

**The full shaft (your 22:55):**
- 96 and 90 frames, 40 to 46 people from the beginning in a great house and 28 to 34 in a small one.
- A head goes round for nine minutes before the wall takes it.
- An old house gets its missing frames when it is opened.
- So that people hang there and not what is left of them, the header takes longer while many trunks hang.
- From the front to a letter takes eight to ten minutes on the average. A few wait forty or more.

## 3. One of them, from beginning to end
- `whole_way::one_of_them_from_beginning_to_end` prints it ($S/clock/two_t14.txt).
  - Clementine is signed over ("was their mother's") and goes over the scales, down the tongue, through the cloakroom, lost property and Auntie (A), then the interview and the careful bay. Her left arm comes off after 19 minutes. She is found by name, had back for ¤532, and let down again.
  - Prompt gets a D and is in the fire after 12 minutes. The owner writes: "It was too late. They were very civil about it."
- **In the running game**, written down without a window ($S/clock/pics/blind1.log): Millicent from the hall through scales, tongue, cloakroom and lost property as far as Auntie, then the time was over.
- **In pictures**: $S/clock/pics/follow1.png (brought in from the street, hall, scales), follow4.png (hall), bay1.png (the careful bay with somebody in it at all six moments).

## 4. Heard
- In the running game one hears staff, those who hang there, heads on the racks and customers; it stands in the same logs.
- Nobody there says "Hold on, I'm coming!" out of a frame any more, or "Good evening" at nine in the morning.
- The language model is told letter, number, who signed and why, cuffs, who stands on the gallery, and whether the number has been called.

## 5. The player's hand
- The tests in `counters`, `touched` and `lives` are green.
- The nine levers nobody could pull are in through `Works::offers_to(g, s, true)`.
- From pull, strip and graft in the municipal house nobody got away on foot. They stand further out now (`BESIDE` in crew.rs), and `lives::from_every_lever_one_gets_to_the_stairs` asks it of all of them.

## Not done, not seen
- No picture by me of somebody inside from Auntie to the end, none of the shaft with 96 frames, none of the black house, none of a customer at the Store (heard only).
- What the fuller Line costs to draw, I have not measured.
- In the let-down test another hand (Slip) catches them after 22 s, while whoever strips is on the way to the floor below. I have not followed up why.
- Many androids say "Cell at sixteen in the hundred" in the same minute. I left it.
- Sound names nobody sees, for you to judge: `arm.mill.lick`, `kiss`, `groan`, `swallow`.

## New files, a sentence each
- `life/mill/trial.rs`: for whoever wants to see how something comes about; does nothing unless asked for by `TRIAL=owners|size|night|laid|levers`.
- `life/mill/whole_way.rs`: goes along with one of them from beginning to end, and with another who is too late, and writes it all down.
- `bloom_mill/examples/busy.rs`: how much of the time each station is at work, and why not (`FULL=1 FRAMES= LAID= WANT=1 DUMP=`).
- `bloom_mill/examples/lengths.rs`: how long everything a station can do takes.
- `bloom_mill/examples/solids.rs`: what of a station is solid.

## Changed in files that are not mine
- `life/sense.rs` (`has_other_words`), `llm/clockwork.rs` (a test), `life/doing.rs` (a glass stays turned to the door for an hour, and tests), `life/owners.rs`, `life/mind.rs` (giving somebody up).
- `life/double.rs`, `droid/form.rs`, `droid/pressed.rs`: tests only.
- `body.rs::two`: a crash when an arm is missing.
- Single lines in the stations cast, copyist, drain, graft, hopper, jaws, magnet, pull and receive, so that none can be read two ways.
- `works_pages.rs`: two new `#[func]`, `works_follow(lot, no)` and `works_bring(lot)`. They change the EDITION mark.
- `studio_tour.gd`: `follow=front|last|busy|<number>`, `blind=1`, `heard=1`.
- `/target/` added to `.git/info/exclude`.

## New names
- `Works::{offers_to, more_frames}`, `Rules::crowded`, `Low::read`, `Loose::after`.
- Speeds differ from the contract: Line .38, loop .45, spur .50, home 1.0 m/s.

## Traps for the next one
- **Anything put on a belt** needs a place in `Works::next_for`, or it lies there for ever. `nothing_lies_before_a_machine_for_ever` watches for that.
- **When ways are laid anew**: `TRIAL=laid` gives the lengths that `busy.rs` reads as `LAID`. With old lengths the toy says all is well when it is not.
- **When machines are moved**: `TRIAL=levers` says from which lever nobody gets away, and where one could stand instead.
- **The pace of each station** is in `Works::quicker`.