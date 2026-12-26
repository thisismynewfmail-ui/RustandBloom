# Knowing where one is, and noticing that one is held

**Code:** `life/aware.rs`. **Seen in the game:** F2 page *Mind*, F7 (second press), the chips in
the talk window. **With a language model:** `straits` in `llm/prompt.rs` tells it the same.

## Taking stock

Every two to five seconds `Stage::look_round` fills in a `Scene` for each person near the player:

* how much floor they could walk over from here (`Space::roam`, up to `ROAM` squares; reaching
  that many means `free`), whether there is sky, which doors will not open for them, and where
  the walls would give soonest (`edges`, using `effort`: seconds to get through a block with what
  is in their pockets; iron does not notice fingernails);
* who is within arm's reach, at talking distance, in the room, in sight; how many of them are
  strangers, friends, tied, frightened, or **dressed exactly as they are** (`matched`, which
  leaves out uniforms); who is only standing there watching, and for how long;
* whether they know this place (their memory of places decides).

## From signs to a belief

`reasons` turns the scene into a list of `Sign`s with a strength; `judge` adds them up and moves
`Plight::sure` toward the answer, faster for the anxious and slower for the steady. Signs against
count too: *it is their own house*, *they came because they wanted to*, *friends are here*. At
three levels it *dawns* on them, and is said aloud.

`Plight` also holds `hope`, what has been tried, whom they blame, and the weak place in the wall.

## Doing something about it

`scheme` weighs every `Ploy` afresh from who they are, what they found, who is watching and how
much hope is left: look, listen, try the door, feel along the walls, dig, pound, shout, confer
with the others, plead with whoever is watching, rush them, bolt when a way opens, pace, sit,
weep, pray, sleep. Nothing is in a fixed order. Those outside who hear may answer, break in, or
go for the watch (`heed_help`, `rescue`). Out of sight, a captive stays where they are (`Goal::
Captive`).

## Adding to it

* **Something new to notice:** one line in the `signs!` table (weight and words), one line in
  `reasons` saying when it holds and how plainly, 0 to 1. The words must follow "because": they
  are shown to the player and to the language model.
* **Something new to try:** a `Ploy` variant, a line in `scheme` with its weight, and what it does
  each step in `try_it`. End it by setting `a.ploy_t = 0.0`; if it failed, `toll_on(a, -0.05)`.
* **A wall that should hold better or worse:** its `hard` in `world/block.rs`, and the materials in
  `effort`.

## Do not

* look round more often than `Scene::due` says. It is the dearest thing a person does.
* make somebody a captive by writing to `plight`. Call `Stage::taken(id, by)` when they are moved
  against their will, and let the signs do the rest.

## Tests

`cargo test -p bloom_core life::aware`: a room with no door (they realise, and most get out of a
wooden one); steel, where nobody does and hope runs down; an open field, where nothing happens;
three strangers in the same smock; being heard through the wall. In the game: F6, lay a floor
plan of blocks round somebody, and press F7 twice.
