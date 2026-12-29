# Items, hands and crafting

**Code:** `life/item.rs` (what there is, recipes, bags), `life/hands.rs` (what the player's hands do), `world/things.rs`
(shapes and pictures), `world/rounds.rs` (the shapes of what weapons are fed with, and of what that is made of); the bridge,
`bloom_godot/src/play.rs` and `bloom_godot/src/dash.rs`; the keys, `godot/scripts/player.gd`; the bag,
`godot/scripts/ui/bag.gd`; the belt, `godot/scripts/ui/hud.gd` (`_belts`).
**Seen in the game:** Tab; the belt and the screen at its right.

## Numbers

One number names any item: blocks keep their own, furniture is 1000 and up, things 2000 and up, clothing 3000 and up. They
are what is saved: [the ledger](../SAVES.md).

A `Stack` is some of one thing: how many, its grade (1 fine to 5 ruined), `data` (rounds in a gun, fill of a cup, seed of a
flower, what a sapling was bred from, how much better a bench has been made, whose neck a collar is round, which lot a slip of paper from the
[scrap works](scrap-works.md) is about: half a ticket is enough to find somebody by), a garment, words written
on it, and whose it was before it was stolen; or a part of an [android](androids.md) (`lump`), which is one in particular, like a weapon. A
stack that is `locked` cannot leave the bag.

A block remembers how it has been cut (`cut`, by the numbers of `FORMS` in `life/hands.rs`): a sheet that lined a wall comes off as a
sheet, is a sheet in the bag, in the hand and on the ground (`Stack::look`), and goes back on the wall it is pressed against. Two of
them in a corner are one block and two sheets. Whole blocks are cut when they are laid, to the shape the player has chosen.

## Pointing and doing

`Stage::aim` says what a line of sight meets (`Aim`). `verbs` lists what could be done with it, best first; `enact` does it
and leaves a `Then` for the interface (open a box, sit, sleep, read). `place` in `bloom_godot/src/play.rs` is the other button:
use what is in the hand on what is under the crosshair. What furniture and goods are for, with a verb or in the hand, is
`life/handle.rs`: [props](props.md).

A bench that is taller than its cell is met at its own boards (`first_board`), and not at the air between them: one speaks to whoever minds
a stall over the counter. What grows in the sea is met by the hand too, though a look goes through it.

**What is marked, and how.** Masonry has its edges drawn, just as it is cut and joined (`block::edges`, `aim_frame`). Whatever hangs on
it, stands on it or can be used is a thing (`block::apart`) and has corners of light round the room it really takes up (`Stage::extent`), like
furniture; nothing has both. No edges are drawn for a cell that furniture stands in or before (`Stage::crowded`): they would run right through it.

What can be done with it is on the strip under the compass, the first two verbs with their keys (`_aimed` in
`godot/scripts/ui/hud.gd`). What belongs to somebody says so there, and `Take` is called `Steal`.

**Breaking.** Everything gives to whoever keeps at it, with bare hands if need be: `dig` in the bridge, `Stage::holds_out` and `Stage::undo`
in `life/wreck.rs`. What a thing is made of, and how much of that there is, is read off its own faces; so a new thing can be broken,
sounds right and leaves something behind without anybody writing that down. A new texture has to be put to its material in
`wreck::stuff`: a test says so. What was in it falls out whether anybody had looked into it or not (`Stage::emptied`), what stood on it
comes down. A single blow is `Stage::knock`. A weapon does its work blow by blow, each for as much as it takes to strike (`worked` in
`bloom_godot/src/trigger.rs`). What is there to be hit, a punchbag or an archery target, takes a blow as practice (`Stage::absorbs`): whoever
wants it in pieces keeps the button down, or gathers behind the blow.

**Taking away.** It is no different when a thing is picked up: what was in it is on the floor (`emptied`), what stood on it comes down
(`tumble`), whoever sat on it is on their feet (`unseat`). When the floor goes from under it (`let_down`) it comes down to the next one
with all that is in it. What is special about it goes into the bag and out again with it (`bagged`, `build_with`): a stand that somebody has
taken the coat off is bare wherever it is set down.

**What the right button does** with a thing that is used and not laid (`place` in `play.rs`). The rod throws its line out where there is
water enough and brings it in again (`Stage::angle` in `life/water.rs`): somebody bites after a while, sooner at dusk and where fish
can be seen, and whoever strikes in time has it; it is one of those that swam there, and swims there no longer. The compass says which
way one is looking and where the nearest place is that one has heard of (`by_compass`). Needle and thread sew up what one has on, the
worst first (`sew_up`), and the thread is gone. A press held down counts as one, except for blocks, seed and the hoe, which go on for
as long as the button is down (`on` in `_hands`, `godot/scripts/player.gd`).

## Lying about

What is dropped is a `Thing`: it falls, comes to rest, and is swept up by whoever walks over it. A weapon is not, nor is anybody's arm (`item::stays`). It lies on
its flattest side at its full length (`Thing::lies`: the crosshair, the corners round it and the picture of it all go by
that), and stays there until somebody bends down for it. Litter is gone after half an hour, a plain weapon after an hour and
a half; a fine one lies there until somebody wants it, and so does whatever came off an android.

## The bag

Thirty-six places (`BAG`), of which the first nine are the belt (`BELT`). In creative mode it opens on a page with
[everything there is](creative-and-switches.md). In the window:

| | |
|---|---|
| shift and a press | a stack goes across at once, to the open box or out of it (`send_item`), onto a pile of its like or into an empty place (`Bag::place_for`) |
| the right button | half of it |
| twice | the obvious thing (`use_from`): eat, treat oneself, put on, read, open the map; or take it in the hand |
| outside the window | it is thrown out |
| SORT | `Bag::tidy`: what one reaches for first, like with like, half-empty stacks poured together. A weapon stays the one it is, with what is in it. The belt is left as it is |

What can be made by hand is found by laying things in the four squares (`Stage::lap`) or in the list beside them
(`recipes`); at a bench the same window shows what that bench makes. `stack_dict` in `bloom_godot/src/play.rs` is all a
script ever learns about a thing: name, number, grade, weight, what is in a gun and how much would go in; and which weapon it
is, by a number that everything else about it is asked by (`tell` in `bloom_godot/src/cards.rs`). Furniture has such a number too (`look`), and so its picture is
of that very piece: whose make it is, for which house, which copy (and its card says so, `work`). So has a sapling: it is drawn as the tree it becomes.

## Making and mending

`RECIPES` in `life/item.rs`: a bench (or nought for one's own lap), what it takes, what it makes. Boards are boards: whatever
asks for oak takes any of them (`will_do`, `Bag::enough`, `Bag::spend`), or nobody could make a workbench where only redwoods
grow. In one's lap nothing but what lies there says what is meant: no two recipes there may ask for just the same, and of
two that both fit the larger is meant. A test holds that, and that every log can be split into something to build with.

Weapons that come off a bench are pieces of their own (`smithed`), better with skill and with
the bench. What has been used and is worn can be oiled in one's lap or put right at a bench (`mends`), and brass that has
been fired once can be filled again.

## Adding to it

* **An item, a recipe, a gift for new players:** the recipes in [EXTENDING](../EXTENDING.md). An item is on the page with [everything there is](creative-and-switches.md) by
  itself; where on it, says `SORTED` in `life/plenty.rs`.
* **A use for a double click:** an arm in `use_from` in `bloom_godot/src/dash.rs`, by what kind of thing it is.
* **A new kind of thing (`What`):** also its place in the order `Bag::tidy` puts things in, and its word in `stack_dict`.
* **Something to do with something:** a `Verb` with its words, when it is offered in `verbs`, what it does in `with_person`,
  `handle`, `with_block` or `with_beast`, and what the arms do in `Verb::gesture`.
* **A tool that is held down** (like hauling a chain): the button in `_hands` in `godot/scripts/player.gd`, a `#[func]` to say so,
  and a field in `You` for the simulation to read each step.

## Do not

* move a `Stack` by hand between two places. `shift`, `give`, `drop_at` and `deal` keep theft, weight and locks straight, and whatever is not
  for children away from them; `shift` in both directions, for what has to make room goes somewhere as well.

## Tests

`cargo test -p bloom_core -- life::item life::hands life::wreck world::block`: a bag can be put in order; a weapon lies where it
fell and is not litter, is made and mended, and goes into somebody's hands; everything there is can be broken, and leaves something
behind; whatever was in a thing, on it or sitting on it when it is broken, picked up or let down is seen to; and what one stack pushes out
of its place is looked at as closely as the stack. The collar is tested in `life::leash`, a bench in a room of one's own in `life::rooms`, an errand from the board in
`life::board`. In the game, `drill=things,wreck,pack,frames`. The rest is only tried by the clumsy player of
[the tests](../TESTING.md), who presses everything.
