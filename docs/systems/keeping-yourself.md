# Keeping yourself: warmth, rest, fear, fevers and pay

**Code:** `life/keep.rs`; the body itself, `life/med.rs`; what the bridge tells it, `player_tell` in
`bloom_godot/src/play.rs`; the cards and small plates, `godot/scripts/ui/hud.gd`; sleeping and the cell,
`godot/scripts/ui/rest.gd`.
**Seen in the game:** the window over the left console, and the small plates over it.

## The idea

Everybody has an errand, and an errand says what it does for them: a meal fills, a bed rests. The player has none. What
they are doing is read off them instead: whether they sit, how deep they stand in water, how dark it is, what they wear,
who is near. The ten needs and the body are the same as anybody's, and so is what happens when they run out.

## How it works

`Stage::keep_you` runs once a step, and twice a second it looks round (`Kept`).

* **Warmth.** `Stage::air` is what the air is to the skin, in degrees: the weather, as far as it gets in (a house is never
  quite as cold as the street, nor quite as hot); rain and rivers; the nearest fire that is lit, up to six metres; and
  what one has on, each garment by its `warm`. Soaked, clothes are half as warm. Between 10 and 27 degrees a body looks
  after itself. Outside that it drifts from its 36.8, over hours and not minutes, and below 34 the mind begins to go.
* **Rest.** Sitting and lying down give comfort, standing about does not, and freezing takes it away.
* **Water.** Standing in a river does for a bath. Wells and fountains never run dry.
* **Fear.** `threat` adds up who is after one, a weapon held on one, the dark when one is alone in it, a price on one's head in
  the town one is in, and bad wounds. Safety falls to what is left at once and comes back slowly.
* **Company.** Each answer one gets in a conversation counts (`jot` in `life/face.rs`).
* **Fevers.** Once an hour chance has its say (`ail`): what somebody close by has, or a chill if one is cold. It goes in a
  day or so if one eats, drinks, sleeps and keeps warm, and hangs about if one does not.
* **Pay.** Whoever has been given a post ("Work for me?") is paid for each full hour they are at the place between six and
  nine in the evening, by the same rule as everybody's there (`Society::toil`): out of the till, or by the town.
* **Sleep.** `sleep` lets the body live through the hours first: wounds knit, drink wears off, blood comes back. Whoever
  bleeds too much for it wakes before morning. Then the world goes on (`hours_go_by`), and whoever goes about with the
  player is beside them when they wake (`gather`).
* **The cell.** Whoever cannot pay a fine owes the rest in hours. `serve` lets them go by, on bread and water, and one is
  let out at the door.

In creative mode and in one's own God Mode none of this happens.

## Adding to it

* **Something that warms or cools:** in `air`. A new prop that burns only has to be `Use::Warm`.
* **Something to be afraid of:** a line in `threat`. It should be something one can get away from.
* **Another way of resting, or of being uncomfortable:** in `keep_you`, by the hour and not by the step.
* **A place to catch something:** a chance in `ail`. What it does to a body is in [med.rs](health-and-fighting.md).

## Do not

* pass the weather's degrees to `Body::live` for the player: it has no notion of clothes. `ambient` turns what the skin
  feels into what it asks for.
* let hours go by for the world and not for the body, or the other way round.

## Tests

`cargo test -p bloom_core life::keep`: clothes, fires, roofs and rivers; a night mends, and nobody sleeps through bleeding
to death; a chair, a river and the dark; somebody with a pistol, and where it points; work is paid once an hour; hours behind
bars; fevers come and go.
