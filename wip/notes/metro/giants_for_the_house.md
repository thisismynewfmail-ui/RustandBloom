# The great machines, for whoever puts them into the house (builder `giants` -> `house`, `light`, `music`, `pages`, `control`)

State 19:50, 29 December: all seven, and the lantern, are built, checked (`mill check`: every option, four sorts of people, both houses, nothing wrong) and at the gate. Ids, options and their order are final. **How long a job is differs from one to the next** (two blows or three, somebody who is quicker): go by `Score::long` and never by a number out of these tables; the tables say between what it lies. Numbers below are in the machine's own room: x to its left hand (that is where +x is when it looks along -z), y from the floor it stands on, z towards its back. One beat of a score is 1.1 s; the house plays it at 1.165 s, `Pulse::slow(1.0)`. **Never draw a score of mine out to fill a slot**: the blows would fall between the beats. If a slot is longer, let the next one wait.

## Two numbers every one of them wants to be told

* `Now::beat: f64`, the beat of the house to a hair (`Pulse::at_secs`). Nought: nobody has said; then they count by `Now::run`. By it Monday, Tuesday, the Tongue, the rolls, the lady and the Two keep step while nobody is in them. (bridge: `works.rs`, `stands()`: `beat: 0.0` is there now and waits for the real one.)
* `Job::beat: u32`, the beat on which the job begins. **A job of mine has to begin on a whole beat.** By it a blow in a score falls where it would have fallen anyway. (core: `job_of` in `life/mill/run.rs`.) With 0 in it everything still works, only out of step.

## One by one

**`regulator`, the Tongue** (nobody runs it). `in` (-1.1, 5.05, -.9), `out.0` (-2.8, 5.05, -.5); pivot (0, 5.5, 0). It needs jobs to be offered, or it would only stand there with somebody in it (today your plinth keeps them for a day and offers nothing):
| option | beats | deeds | when |
|---|---|---|---|
| `on` 1 | about 28 | `Keep` at the end | somebody comes: this is the job that takes them in |
| `beat` 0 | 64 | `Keep` at the end | again and again, as long as somebody hangs there; it is what they do. Between two of them they go on by themselves if `Now::state` is over .5 |
| `off` 2 | about 24 | `Pass(0)` | their day is over |
| `slip` 3 | about 26 | `Pass(0)` at about beat 14 | somebody has pulled the ring; for the control's use |
| `motor` 4 | 32 | `Serve(0)` | nobody hangs there and somebody looks |
Whoever is kept there between two jobs is drawn by `regulator::keeps_them(rig, frame, tall, awake) -> Held` (seat, wrists, ankles, where they look).

**`tower`, Monday and Tuesday** (one head each, `neck.0`: the Ringer). `Spec::long` 1 = Monday (`press.w`), 2 = Tuesday (`press.e`). Rail in at y 5.05, z -7.5: x 1.0 | 1.4, out from -1.4 | -1.0. Monday strikes on 0 of 8, Tuesday on 4 of 8.
| option | beats, whatever beat it begins on | deeds | takes |
|---|---|---|---|
| `brick` 0 | 39 to 57: two blows or three (the wait for the first is in it) | `Ask`, `Frame(0)` at about 12, `Crush(.4) (.7) (1)` or `Crush(.4) (1)`, `Pass(1)` | whole people, trunks |
| `bar` 1 | 47 to 57 | `Ask`, `Frame(0)` at about 12, `Crush(.4) (.7) (1)`, `Pass(1)` | whole people, trunks |
| `rest` 2 | 22 to 30 | `Crush(1)`, `Pass(1)` | trunks, limbs, loads, by `in.1` |
| `lean` 3 | 48 to 57 | as `brick` | the same |
| `egg` 4 | 40 to 48 | `Ask`, `Serve(0)`, `Pass(0)` | whole people |
How large it comes out: `tower::comes_out(option, &spec, tall)` = half of it: across, up, back to front. A brick .66 x .33 x .50, face on the long side (over 1.92 m two courses high, over 2.30 four). A bar .30 x .30 x .72 of their height, face at one end; it leaves `out.1` with the face behind. `Now::state` 0 .. 1: how much oil has been let out: they go down on their knees.
It wants room to z -8.8 for its tongue (1.7 m wide, 1.3 high): that is where your rail hangs over. The chute at the back stands at x -1.5 to -.5, z 1.3 to 4.7. **The shaft under Monday's trap** is yours, (-2.0, 0, .75), a metre square; she has a curb round it. Feet of the four shoes: x +-3.6 to 6.2, z -4.35 to -1.65 and 1.9 to 4.4.

**`two`, the Two** (two heads: `neck.0` talks, `neck.1` looks). `in` = `out.0` = (2.8, 5.05, -3.6): the frame hangs there and goes on from there; they lean out to it.
| option | beats | deeds |
|---|---|---|
| `hold` 0 | `Job::much` x 52 (at least 6), and 6 | `Pass(0)` two beats after their own head is over the slot |
| `let` 1 | 5 | `Pass(0)` at 4: for whoever has no head on the river |
| `look` 2 | 10 | `Serve(0)`; nobody |
`Job::much` = seconds until it is over the slot / 60. They turn the frame after the cup, along the river as it is in your table: (4.4, 8.3, -6.6) (-1.3, 8.3, -6.6) (-1.3, 11.3, -9.7) (-16, 11.3, -9.7), at .41 m/s; so the player can see which cup it is.

**`points`, the Pointsman** (one head). `Job::place` = the gate, in this order: 0 G.p1, 1 G.p2, 2 G.p3, 3 G.p4, 4 G.dn, 5 S.up, 6 S.skip, 7 S.drop. The lever goes over on a beat, and `Serve(0)` with it: open the gate in that moment. His wires leave the cage at the sockets `gate.0` .. `gate.7`, which look towards the gates; from there to the gates they are yours if you want them (4 mm, steel). `Now::state` = how many hang on the wheels / all the hooks (his dial). Floor of the cab at y 0, on the head of your mast; one comes in at the back.
| option | beats | deed |
|---|---|---|
| `call` 0 | 8 | `Serve(0)` at 4 |
| `all` 1 | 9 | `Serve(1)` |
| `ask` 2 | 15 | `Ask`, `Serve(0)` at 12 |
| `bell` 3 | 8 | `Serve(2)`: something has been sold out of the window |
| `dial` 4 | 7 | `Serve(3)`; `Job::much` over .5: more, under: fewer |

**`old`, the old lady** (one head: her companion, in a niche to the right of the mouth as one stands before her). Up to y 28; above that her neck is yours. My top ring is 16 corners, 4.3 out, with a hoop at 27.
| option | beats | deeds |
|---|---|---|
| `slot` 0 | 8 | `Melt(1)` on beat 4, `Frame(0)` (the cup, empty) at 6 | 
| `tap` 1 | 40 | `Serve(1)` at 8: it runs; `Serve(2)` at 36: it has been stopped. **Everybody turns their back from 4 to 37** |
| `blast` 2 | 20 | `Serve(3)` |
`in` = `out.0` = (0, 10.6, -5.0): the cup's own nought. The two spouts are built out to (+-1.6, 1.8, -7.7), with troughs and a fall of iron there (sockets `tusk.a`, `tusk.b`): please draw no pipe for `tap.a`, `tap.b`. Her mouth is (0, .9, -4.6): during the tap my lamp there burns white, reach 15; the great shadow (light) may stand in the same place. **The lantern beside her neck is a make of its own: `lantern`** (`old::LANTERN`, sort Carrier, nobody in it, one option `burn`). It burns at its own nought; the masonry it is let into is on -x in Meridian and on +x in the black house, 3.5 m from the light. So set it down without turning it at (8 | -8, 66.5, -6.6) of her room, or wherever your neck has its lantern. For the tap it shuts its leaves and opens them again by itself, if it is told the beat (`Now::beat` mod 512, beats 4 to 37), or if `Now::state` is over .5. Its lamp is `glow.lantern`.

**`hat`** (nobody). `in` (0, 5.0, -3.8), `out.0` (3.6, 5.0, .2), as before; but in between the rail climbs to 6.25 in the rig itself, so that whoever hangs there comes over the shut lid with their feet clear of it: please draw no rail of yours between the two sockets, and keep the air over it free up to 7.3 (the gallows; from z -4.0 to 1.7 and x 0 to 3.7) and up to 9.3 behind (the flame). `lid` 0: 28 to 33 beats, `Melt(1)` at 18 to 24: they are in the old lady from then on; `Frame(0)` one or two beats after that, for the frame waits up there until the lid is shut and goes home over it. `turn` 1: 20 beats, `Pass(0)`: for whoever is to go home after all. Brim 2.9 out.

**`stand`, the rolls** (nobody). `Spec::long` 1 to 5. `in` (-3.2, 1.6, 0), `out.0` (3.2, 1.6, 0): the *middle* of what goes through is at 1.6 all the way; so lay plates on your belts with their middle on the line. `roll` 0: 24 beats, `Crush(1)` at 12, `Pass(0)` at 24. `twice` 1: 60. `iron` 2: 24, a load. The five go in step if each begins 24 beats after the one before it (or any number of beats: they bite on the beat).
What comes out is a *plate*, `stand::lets_out(&spec)` thick: .16, .11, .075, .05, .03 m, as long as they were. How it lies: `stand::lies_long()` (the bar, as it comes in at the first), `stand::lies_flat()` (every plate: on their back, head last). The change from the one to the other is made while they are inside the box, for a second and a half, and nobody can see it; so nothing has to be drawn between two forms. (core: a plate has to be allowed to become a thinner plate: asked, 17:55.)

## For the picture

* `air.steam`, `air.water`, `air.smoke`, `air.embers` are places in the rigs, as with the others.
* What is heard of them with nobody there comes from the parts `falls.1`, `falls.2`, `shuts` (towers), `spark.l`, `spark.r` (Tongue), `hook` (points), as `heard.rs` says; nothing to do.
* New sounds: `tock`, `monday`, `tuesday`, `teeth`, `gulp`. The two blows ought to be heard as far as `press_home`, or farther (REACH in `mill_noise.gd`, music).
* **How often they are worked out** (bridge, `works.rs`, `One::every`): by the distance alone a machine 30 m off gets every sixth picture, at rest or not. The jaw of a tower falls 5.9 m in one beat: in every sixth picture that is a row of jerks, and she is meant to be looked at from there. For whatever is higher than a bay count the distance in heights: `dist * (4.0 / room[2]).min(1.0)`, and likewise `NEAR`, `FAR` and the 11 m in `drawn`. The same for the coarse forms: `tower` and `old` should lose their fine form where they are as small in the picture as others at the same step, not at the same distance.
