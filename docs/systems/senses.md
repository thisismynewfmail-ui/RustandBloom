# Senses

**Code:** `life/sense.rs`, walls and sight lines in `life/space.rs`.
**Seen in the game:** F7 twice, looking at somebody: the cone of sight, everybody they have noticed, every touch, and
where their eyes are drawn.

## What there is

* **Eyes.** `field(angle)` is sharp for some thirty degrees and fades to the corner of the eye; each eye sees what
  the nose hides from the other, and a lost eye is a blind side. `clarity` takes in distance, light, crouching,
  cover and walls. A look adds to `Seen::sure`; nobody is noticed in an instant.
* **Ears.** A `Noise` has a loudness in metres, and may be a plea. Walls muffle it. (The feet of a loader, and a hammer at night, are a
  `Plea::Weight`: what ears make of that is in [what people make of androids](androids-and-people.md), and so is what the first sight of one does.)
* **Skin.** A `Felt` has a place, a force, a kind (bump, pat, grab, blow, current, heat) and somebody's hand behind it.
  `touched` decides what it means: the same hand is a comfort from one person and an outrage from another.
* **Attention.** `Focus`: whatever pulls hardest has the eyes, for as long as it lasts. Eyes move first, then the
  head, then the body.
* **Knowing where one is:** [awareness](awareness.md).

`notice` runs for everybody on the stage each step, and puts what it finds in `heat` (feeling) and `React` (doing)
before the mind has caught up.

## Adding to it

* **Something that can be seen:** put it in `Shade`, taken of everybody at the start of a step in `life/stage.rs`, and
  read it in `take_stock`. Never have one person read another's `Live` directly in the middle of a step.
* **Something that can be heard:** push a `Noise` where it happens; answer it in `notice`.
* **A new sort of touch:** a `Feel`, and what it means in `touched`.

## Do not

* cast a ray per pair of people per step. `take_stock` spreads its looks over several steps; keep to that.

## Tests

`cargo test -p bloom_core -- life::space life::aware`: one sees through a window and not through a wall; somebody who
calls from inside one is heard outside, and somebody comes. `life/sense.rs` has no tests of its own: look at what it does
with F7.
