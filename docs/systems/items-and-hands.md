# Items, hands and crafting

**Code:** `life/item.rs` (what there is, recipes, bags), `life/hands.rs` (what the player's hands do), `world/things.rs`
(shapes and pictures); the bridge, `bloom_godot/src/play.rs`; the keys, `godot/scripts/player.gd`; the bag,
`godot/scripts/ui/bag.gd`.

## Numbers

One number names any item: blocks keep their own, furniture is 1000 and up, things 2000 and up, clothing 3000 and up. They
are what is saved: [the ledger](../SAVES.md).

A `Stack` is some of one thing: how many, its grade (1 fine to 5 ruined), `data` (rounds in a gun, fill of a cup, seed of a
flower, whose neck a collar is round), a garment, words written on it, and whose it was before it was stolen. A stack that
is `locked` cannot leave the bag.

A block remembers how it has been cut (`cut`, by the numbers of `FORMS` in `life/hands.rs`): a sheet that lined a wall comes off as a
sheet, is a sheet in the bag, in the hand and on the ground (`Stack::look`), and goes back on the wall it is pressed against. Two of
them in a corner are one block and two sheets. Whole blocks are cut when they are laid, to the shape the player has chosen.

## Pointing and doing

`Stage::aim` says what a line of sight meets (`Aim`). `verbs` lists what could be done with it, best first; `enact` does it
and leaves a `Then` for the interface (open a box, sit, sleep, read). `place` in `bloom_godot/src/play.rs` is the other button:
use what is in the hand on what is under the crosshair. What furniture and goods are for, with a verb or in the hand, is
`life/handle.rs`: [props](props.md).

**What is marked, and how.** Masonry has its edges drawn, just as it is cut and joined (`block::edges`, `aim_frame`). Whatever hangs on
it, stands on it or can be used is a thing (`block::apart`) and has corners round the room it really takes up (`Stage::extent`), like
furniture. No edges are drawn for a cell that furniture stands in or before (`Stage::crowded`): they would run right through it.

**Breaking.** Everything gives to whoever keeps at it, with bare hands if need be: `dig` in the bridge, `Stage::holds_out` and `Stage::undo`
in `life/wreck.rs`. What a thing is made of, and how much of that there is, is read off its own faces; so a new thing can be broken,
sounds right and leaves something behind without anybody writing that down. A new texture has to be put to its material in
`wreck::stuff`: a test says so. What was in it falls out, what stood on it comes down. A single blow is `Stage::knock`.

## Making

`RECIPES` in `life/item.rs`: a bench (or nought for one's own lap), what it takes, what it makes. Boards are boards: whatever
asks for oak takes any of them (`will_do`, `Bag::enough`, `Bag::spend`), or nobody could make a workbench where only redwoods
grow. In one's lap nothing but what lies there says what is meant: no two recipes there may ask for just the same, and of
two that both fit the larger is meant. A test holds that, and that every log can be split into something to build with.

## Adding to it

* **An item, a recipe, a gift for new players:** the recipes in [EXTENDING](../EXTENDING.md).
* **Something to do with something:** a `Verb` with its words, when it is offered in `verbs`, what it does in `with_person`,
  `handle`, `with_block` or `with_beast`, and what the arms do in `Verb::gesture`.
* **A tool that is held down** (like hauling a chain): the button in `_hands` in `godot/scripts/player.gd`, a `#[func]` to say so,
  and a field in `You` for the simulation to read each step.

## Do not

* move a `Stack` by hand between two places. `shift`, `give`, `drop_at` and `deal` keep theft, weight and locks straight.

## Tests

`cargo test -p bloom_core life::item life::wreck world::block`; in the game `drill=things,wreck`.
