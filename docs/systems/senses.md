# Senses

**Code:** `life/sense.rs`, walls and sight lines in `life/space.rs`; what a touch means, `life/touch.rs`.
**Seen in the game:** F7 twice, looking at somebody: the cone of sight, everybody they have noticed, every touch, and
where their eyes are drawn.

## What there is

* **Eyes.** `field(angle)` is sharp for some thirty degrees and fades to the corner of the eye; each eye sees what
  the nose hides from the other, and a lost eye is a blind side. `clarity` takes in distance, light, crouching,
  cover and walls. A look adds to `Seen::sure`; nobody is noticed in an instant.
* **Ears.** A `Noise` has a loudness in metres, and may be a plea. Walls muffle it. (The feet of a loader, and a hammer at night, are a
  `Plea::Weight`: what ears make of that is in [what people make of androids](androids-and-people.md), and so is what the first sight of one does.)
* **Skin.** A `Felt` has a place, a force, a kind (bump, pat, grab, blow, current, heat, and somebody who stays pressed up against them) and somebody's hand behind it.
  `touched` decides what it means: the same hand is a comfort from one person and an outrage from another.
  How much somebody minds (`minds`) goes by where it was: on the arm anybody may have a hand, on the head somebody they know, round the waist somebody dear to them, and at the hips nobody (`near`). Against that stands how fond
  they are of whoever it is, and for it how often it has been, whether anybody is looking, and what sort of person they are. It turns into disgust, and fear or anger; they step aside, say so, or go somewhere else and tell
  somebody (`Deed::Crowded`). On whoever is not grown up a hand lands on the arm, wherever it was going (`lands`).
* **Attention.** `Focus`: whatever pulls hardest has the eyes, for as long as it lasts. Eyes move first, then the
  head, then the body. Nobody who was born looks further round than a neck and eyes go (`ROUND`): whoever has something behind them turns round to it, or looks over their shoulder, or does not see it, and
  so one can come up behind somebody who is on their way somewhere. Whoever is ashamed looks at the floor beside one, and that is what they see (`attend`; the picture is told, `Signs::averted`).
* **Knowing where one is:** [awareness](awareness.md).

Eyes are where one sees them. `Level` says how high they are and how far ahead of the feet, for whoever it is and whatever they are doing: a child on a chair, somebody on all fours. `Live::eye` goes by it, so what somebody sees, the
cone that F7 draws, and the view out of [somebody's head](true-minds.md) are all taken from the face that is drawn. `their_eyes_are_where_they_look_out_of` holds the two against each other.
A body rests on a step as soon as any of it is over that, and the legs under it may still be on the lower one: then they are half a block lower than they are said to be, and are drawn there. `Live::low` says
by how much. Their eyes, their neck and everything that can be hit go by it (`stage::sunk`).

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
calls from inside one is heard outside, and somebody comes. `life::touch life::live life::sense`: whom one lets how near, that the eyes are in the face, and that nobody has any in the back of their head. The rest of `life/sense.rs`
has no tests of its own: look at what it does with F7. `drill=glances` asks everybody in the street in turn whether the eyes in their face are on what they are said to look at.
