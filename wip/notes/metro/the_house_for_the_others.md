# What the clockwork of the great houses says, and how it is asked (house, 29 December, 21:30; kept up by `house`)

House numbers: `n & 1` is the look (0 Meridian, 1 black), `n >> 1` is great: 2 the great house in Meridian, 3 in Kurogane (`bloom_mill::plan::{look, is_great}`). **Nothing may index a table of two by the number of a house any more**, and nobody writes `n.min(1)`.
Files: `bloom_mill/src/{gears, plan_great, plan_great_roads, plan_great_ways, works_great, toy_great, plinth}.rs`, and in `flow.rs`, `works.rs`, `plan.rs` what they hang on. `g.gears` is `Some` only in a great house. A toy: `Toy::on(plan::graph(2, &|_| None), 2, seed, Trade::CAPITAL, rules)`; `examples/balance.rs hours 2 1 1 3`.

## The beat and the walls (music, giants, light, control, staff)
* The clock: `m.works.flow.pulse` (`pulse::Pulse`), with `flow.now`: `pulse.last(now)`, `.at(now)`, `.when(n)`. One stroke is 128 beats; row IV goes at every second one; a road on which something ordered is going has 96. Between two strokes of the same wall there are never fewer than 96.
* The walls: `g.gears.as_deref()?.gang("row1".."row4", "road1".."road7")` is a number into `flow.gangs`: `March { since, moving, shut, bell, next, hurry, halt, gone, late }` in beats. `bell`: four beats before; `shut`: its gates are closed, eight beats before; `next`: with which beat it is due.
* **Rows** start on a beat that divides by 128: 0 to 8 out to the edge, 8 to 12 they hang there, 12 to 14 seven metres, 14 to 22 in; the machines begin on 24. **Roads start four beats later** and are at the next gate after twelve: 4 to 8 to the edge, 8 to 12, 12 to 14 up, 14 to 16 at the gate; there the job begins, on beat 16. So the eight beats in which a table comes and the four in which it goes belong to the job, the table stands on beat 24, and both walls hang, fall and rise in the same beats. `gears::along(way, beats since it started, road)` says where on its way anybody is; use that and nothing of your own (light: `fall.rs`).
* A row that cannot go tries again 32 beats later. Why it cannot: `flow.waits_for(g, q, a, now)` gives `Waits::{Hand, Box(St), Way(Tr), Room(Tr)}`: the control room's red lamps.
* Stop something: `flow.posts[s].halt`, `flow.lanes[w].halt`, `flow.gangs[a].halt`, `flow.wheels[k].halt`; everything that is a wall, at once: `flow.brake`. All of it may be held for hours and comes right by itself.
* In which wall a station stands: `q.stands_in(s)`. How long a job is drawn out: `works.slow(g, s, score.long, when their head comes off)`: call it as `toy.rs::begins` does. On -21 the moment of both walls falls on beat 64.
* The two wheels: `flow.wheels[0]` great (48 hooks), `[1]` small (36): `hook[h]` who hangs there, `gone` how many hooks it has turned; a hook every four beats, the small one two beats later.
* The Pointsman's dial: `works.board: Option<Board>`, `Board::dial` (68), `Board::anew` (3: so often something is made of somebody if nobody buys it).

## What the machines on the right are told (table, bench, proving)
* `Job::kind` = the ware, 1 to 23, as `cradle::WARES`. `Job::place` = the stop on its road from 1, counted on over the proving floor (a hound: six boxes, then the round is 7 and the graver 8). `Deed::Serve(n)` has to say that same number at the moment itself.
* `Job::many` = your bits (`cradle::with`): HEAD_OFF, REST_OFF, HEAD_ON, BLANK_OFF, BOTH, LEFT; at the proof 64 when it goes by the belt behind. At Pickup 1 = in from the table, 2 = round once more; `place` = 0 to 63 as yours, from 64 on it stands behind the wall and is not drawn.
* A box at which nothing is done with a thing (a dash in 73, 3.4): `Offer::option` is the word `"by"` (`works_great::BY`); the core makes `Job::option` 255 of it, `much` = so many beats.
* Which box asks for which option: `plan_great_roads::{ROADS, MADE}`. The test `every_road_asks_for_what_there_is` is red as soon as a machine has not got what is asked of it: so please keep the ids.
* `Job::beat`, `Now::beat`: set.

## Whoever orders (order, pages)
* Something is ordered: they come over the scales with `Docket { letter: Letter::M, how: "hound", order: n (not 0), .. }`. From then on everything goes by itself, first at every gate: `works.sound` holds, median from the scales to the door some 35 minutes of the house. Several of one person: `rounds` counts; say so when you begin, I have left room for it.
* Where it is: `what` Body + letter M = hung; Work = on a table, `at` = so many stops behind it (boxes first, then the floor); Ware in `Where::Kept(pickup, place)` = ready.
* What Auntie would make of somebody by herself: `works.is_to_be_made(&docket)`, and tell it with `works.is_going_to_be("hound")`.
* Four o'clock: `works.four_o_clock(g)` gives back those whose time is up (they are out of the works from that second: down the slot, and dead in the books). `Errand::Again` (own head on it: once more over the Edge) and `Errand::Home` (out of the brass, into a head, back on the river) are set by it.
* Handed over at Pickup: `flow.gone(tok)`; begin the job `over` with `place` first.
* `Errand::Owner` / `Errand::Store` on anybody: whoever hangs there gets down in the next box, or at the counter; a head is lifted out of the river as it goes past the counter; what sits at a table goes on being made.

## What is not there yet
In the world: everything above runs as a toy. The core asks `Works::next`, `offers`, `deed`, `over` already, but no town has a great house yet. Next after this hand-in.
