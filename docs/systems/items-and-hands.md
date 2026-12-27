# Items, hands and crafting

**Code:** `life/item.rs` (what there is, recipes, bags), `life/hands.rs` (what the player's hands do), `world/things.rs`
(shapes and pictures), `world/rounds.rs` (the shapes of what weapons are fed with, and of what that is made of); the bridge, `bloom_godot/src/play.rs`; the keys, `godot/scripts/player.gd`; the bag,
`godot/scripts/ui/bag.gd`.

## Numbers

One number names any item: blocks keep their own, furniture is 1000 and up, things 2000 and up, clothing 3000 and up. They
are what is saved: [the ledger](../SAVES.md).

A `Stack` is some of one thing: how many, its grade (1 fine to 5 ruined), `data` (rounds in a gun, fill of a cup, seed of a
flower, whose neck a collar is round), a garment, words written on it, and whose it was before it was stolen. A stack that
is `locked` cannot leave the bag.

## Pointing and doing

`Stage::aim` says what a line of sight meets (`Aim`). `verbs` lists what could be done with it, best first; `enact` does it
and leaves a `Then` for the interface (open a box, sit, sleep, read). `place` in `bloom_godot/src/play.rs` is the other button:
use what is in the hand on what is under the crosshair. What furniture and goods are for, with a verb or in the hand, is
`life/handle.rs`: [props](props.md).

## Lying about

What is dropped is a `Thing`: it falls, comes to rest, and is swept up by whoever walks over it. A weapon is not. It lies on
its flattest side at its full length (`Thing::lies`: the crosshair, the corners round it and the picture of it all go by
that), and stays there until somebody bends down for it. Litter is gone after half an hour, a plain weapon after an hour and
a half; a fine one lies there until somebody wants it.

## Making and mending

A bench offers what is in `RECIPES`. Weapons that come off one are pieces of their own (`smithed`), better with skill and with
the bench. What has been used and is worn can be oiled in one's lap or put right at a bench (`mends`), and brass that has
been fired once can be filled again.

## Adding to it

* **An item, a recipe, a gift for new players:** the recipes in [EXTENDING](../EXTENDING.md).
* **Something to do with something:** a `Verb` with its words, when it is offered in `verbs`, what it does in `with_person`,
  `handle`, `with_block` or `with_beast`, and what the arms do in `Verb::gesture`.
* **A tool that is held down** (like hauling a chain): the button in `_hands` in `godot/scripts/player.gd`, a `#[func]` to say so,
  and a field in `You` for the simulation to read each step.

## Do not

* move a `Stack` by hand between two places. `shift`, `give`, `drop_at` and `deal` keep theft, weight and locks straight.

## Tests

`cargo test -p bloom_core life::item life::hands`.
