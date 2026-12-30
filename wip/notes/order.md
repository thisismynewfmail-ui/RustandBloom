# order · Made into something: the green sheet, the roads, Pickup, the Returns, the people of the town (30 December, 00:59, at the pause)

**Written, and not in the shared tree.** Handed in fourteen times: some were refused, the others I took back to mend them; none is in. The last one that was checked (00:56) had one error left, in the bridge; that is mended in the copy. No test of the core has ever run, there is no picture, and the drill has never run. What to do next stands step by step at the end of `S/notes/diary_order.md`.

## 1. Where it is
`S/copy/order`, HEAD a31b20a, and one changed file (`ordered.rs`); built on 107734f. The same as one patch: `S/order/order_against_107734f.patch` (61 files, 5653 lines more, 164 less).

## 2. What is written
* **The core runs a great house with real people in it:** who comes in by which door, Auntie's M, a table for two, what each box of the seven roads takes, the proof, Pickup, four o'clock, the slot, the first morning.
* **One line of states** (signed, hung, begun, making, tried, ready, fetched), read by the ticket, the page, the counting-house, the box on the wall and the lamp over the door. The money lies with the order until the thing lies behind its door; what cannot be made gives all of it back.
* **The green sheet and the page of Pickup,** for mouse, arrows and pad; the fourth mark on the form; the window as ninth board of the Store.
* **The people of the town:** they order, one in four comes along, they fetch, use, speak of it, buy out of the window; never more than 120 speaking ones about.

## 3. What has been seen, and how
| | how far |
|---|---|
| the clockwork | three tests green at 00:38 (`S/order/t.txt`), in the light lab, with stand-ins for the machines. They found a real fault: two tables that waited for the same road waited for one another for ever. Mended |
| the core | compiled as a library at the gate (00:56). `ordered.rs`, sixteen tests, has never been compiled or run |
| the bridge | one error at 00:56, mended since; whether others come after it is not known |
| the thing itself in the arm, behind its door and in the window | written after that, never compiled |
| the two pages | went through on a world of paper at 00:32, without a screen and without an error in a script (`S/order/mock/out.log`); one sign was missing there and is mended, and signing could not be tried. Small changes since. Never against the real library |
| pictures | none: the window was never free |

Sixty seeds, as the brief asks, have not been run: three runs of five hours in the tests, and two mornings with 98 orders before the last changes. The lines for the long runs are in `S/tb/after.txt`.

## 4. What differs from the contract
* Cubes are refused; 73, 4.3 makes the stone by the gate of one. Auntie's arch shows K for M. To have somebody back is a key on the page of Pickup and not a lever at the usher's desk. "I can't ride" has become "I never learnt to ride a bicycle".
* A hundred days with the licence have not been tried; there is only a short test of the bound, not yet run.

## 5. Every new file
* `bloom_mill/src/orders.rs`: what the clockwork knows of an order: the next of several things, the second try, an empty table for a head or an arm, and in how long something is ready.
* `life/mill/great_house.rs`: how people come into a great house and go through it, and by which name a station of the town works is found there.
* `life/mill/roads.rs`: the table for two: who sits where, what each box takes of whom, and how the thing gets behind its door.
* `life/mill/wishes.rs`: what can come of whom, what it costs, why not, the line of states, and what the people of the town order.
* `life/mill/pickup.rs`: the little doors, the window, four o'clock, the slot, the licence, and how one hears of it.
* `life/mill/ordered.rs`: sixteen tests, each a great house with real people in it.
* `godot/scripts/ui/works_order.gd`: the green sheet. `works_pickup.gd`: the little doors. `chart.gdshader`: what is printed on green paper.
* `godot/scripts/drill_order.gd`: all of it with the keys, and once by the people of the town alone.
* `docs/systems/made-to-order.md`: the page about it.
