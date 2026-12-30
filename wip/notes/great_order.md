# order · Made into something: the green sheet, the roads, Pickup, the Returns, the people of the town (at the pause, 30 December 00:59)

**Everything is written, but none of it is in the shared tree and most of it is unproven.** I handed in fourteen times. Some were refused, the others I took back to mend them.
- The last checked hand-in (00:56) had one error left, in the bridge: `Mill::page` was private. That is mended in my copy.
- No core test has ever run, there is no picture, and the drill has never run.

## Where it is (S = the scratchpad)
- **Copy:** `S/copy/order`, HEAD a31b20a, plus one uncommitted file, `ordered.rs`. It is built on 107734f.
- **The same as one patch:** `S/order/order_against_107734f.patch` (61 files, 5653 lines more, 164 less).
- **What to do next**, step by step, is at the end of `S/notes/diary_order.md` under "PAUSE 30 December". This report is also in `S/notes/reports/order.md`.
- Nothing of mine is running.

## What is written
- **The core runs a great house with real people in it:** who comes in by which door, Auntie's M, the table for two, what each box of the seven roads takes, the proof, Pickup, four o'clock, the slot, the first morning.
- **One line of states** (signed, hung, begun, making, tried, ready, fetched). The ticket, the page, the counting-house, the box on the wall and the lamp over the door all read it. The money lies with the order until the thing is behind its door, so whatever cannot be made gives all of it back.
- **Two pages, the green sheet and Pickup,** for mouse, arrows and pad. With them come the new mark on the form and the window as ninth board of the Store.
- **The people of the town** order, one in four comes along, they fetch, use and speak of it, and buy out of the window. Never more than 120 speaking ones are about from one works.
- **Wishes of others that are met in the copy:**
  - `Look` has a `Default` and `pulse`.
  - Handing over goes through the riders' `Stage::is_given`.
  - A brolly lies shut on the cloth.
  - The eight notes are now her own: `Wrought::notes` is her number.

## How far each part has been seen
| Part | State |
|---|---|
| Clockwork | Three tests green at 00:38 (`S/order/t.txt`), in my light lab with stand-ins for the machines |
| Core | Compiled as a library at the gate at 00:56. `ordered.rs` (sixteen tests) has never been compiled or run |
| Bridge | One error at 00:56, mended since. I do not know whether others come after it |
| The finished thing drawn in the arm, behind its door and in the window | Written after that, never compiled |
| The two pages | Went through at 00:32 on a mock world without a screen, with no script error (`S/order/mock/out.log`). Signing could not be tried there. Never run against the real library |
| Pictures | None; the window was never free |

**The clockwork tests found a real fault, now mended.** Several tables that waited for the same road waited for one another for ever. It showed only after about three hours of the house's clock, in Kurogane.

**The sixty seeds you asked for have not been run.** There are three runs of five hours in the tests, and two mornings with 98 orders from before the last changes. The commands for the long runs are in `S/tb/after.txt`.

## What differs from the contract, or is missing
- Cubes are refused; 73 §4.3 makes the stone by the gate out of one.
- Auntie's arch shows K where it should show M.
- Having somebody back before the first cut is a key on the page of Pickup, not a lever at the usher's desk.
- "I can't ride" is now "I never learnt to ride a bicycle", so that it has no second meaning.
- The hundred days under the licence have not been tried. There is only a short test of the limit, and it has not run.

## What the next one must know
- **First step:** `S/bin/takein order`, settle the disputes, then `S/order/again.sh` hands in. `staff` changes look.rs, cast.rs, mill_hall.rs and works_trial.rs as well. `S/order/clash.sh` names whoever in the line one would be in dispute with.
- **Then** `S/bin/tb life::mill::ordered`. Expect faults: those tests were written blind.
- **Never commit the edition mark** in game.gd or lib.rs. It puts you in dispute with every joint check at the gate, and you are left behind without a word.

## Every new file
- `bloom_mill/src/orders.rs`: what the clockwork knows of an order: the next of several things, the second try, and how long until it is ready.
- `life/mill/great_house.rs`: how people come into a great house and go through it.
- `life/mill/roads.rs`: the table for two: who sits where, what each box takes, and how the thing gets behind its door.
- `life/mill/wishes.rs`: what can come of whom, what it costs, why not, and the line of states.
- `life/mill/pickup.rs`: the little doors, the window, four o'clock, the slot, the licence, and how one hears of it.
- `life/mill/ordered.rs`: sixteen tests, each a great house with real people in it.
- `godot/scripts/ui/works_order.gd`: the green sheet.
- `godot/scripts/ui/works_pickup.gd`: the page of the little doors.
- `godot/scripts/ui/chart.gdshader`: what is printed on the green paper.
- `godot/scripts/drill_order.gd`: does all of it with the keys, and once by the people of the town alone.
- `docs/systems/made-to-order.md`: the page about it.