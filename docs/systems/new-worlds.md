# The table a world is made on

**Code:** `world/genesis.rs` (every dial there is, the ready-made worlds), `civ/terms.rs` (how many places and people a history may have, and what each place
lives by), `bloom_godot/src/genesis.rs` (the same for the menu, and a look at the land beforehand), `godot/scripts/ui/genesis.gd` (the page).
**Seen in the game:** *New world*, from the front page.

## The idea

A world is a seed and a `Genesis`: a list of numbers somebody has settled before there was anything. The list is one table (`knobs!`): a key, what it is
called, how far it goes, and a sentence. The menu is drawn from that table, so a dial that is added there is on the menu. What a dial does stands where it is
read, as `map.set.peaks`, and nowhere else.

In the middle of its range a dial changes nothing, to the last digit. That is not for tidiness. The ground and the history of a world are made afresh out of its
seed whenever it is opened, and what is saved is only what has become of them since: [saves](../SAVES.md).

## Worlds from before

`Genesis::plans` is 1 in every world that is made now and 0 in those that were begun before one could choose (`Genesis::before`). With 0 towns are laid out
by `town::Planner` alone, houses have no design of their own (`Order::form` is 0), and the history goes by the old numbers (`Terms::of`). Every block of such a
world is where it was. `cargo run --profile quick -p bloom_core --example hist` prints a number for the history and for two dozen towns of two old worlds: it
is to print the same before and after whatever you have done.

## What the page shows

On the left what somebody has thought out already (`PRESETS`). In the middle the land, and it is the real one: `genesis_look` makes it on a thread of its
own, writes its history, and the places on it with their names and their people are those one will find there. It takes one or two seconds, and is asked for when
nobody has touched a dial for a third of a second. On the right the size (4,000 to 48,000 metres), how the land lies in the sea (`Shape`), which of the nine
peoples were set down there, and the dials: a dozen that matter, or all of them on six pages.

What it says about memory is reckoned from how many places and people there are (`genesis_seen`), and was measured with
`cargo run --profile quick -p bloom_core --example crowd -- 5 size=32000`, which makes a whole world, puts everybody into it and lets them live for two days.

## What a place lives by

`terms::calling` gives every town, village and hamlet something to live by, out of the land it stands on and what its neighbours do already: fish, ore,
timber, pilgrims, soldiers, a bridge. It decides which quarters there are (`Calling::quarters`), what is built besides what people need (`Calling::wants`), which
of the great buildings stand there, and, for soldiers and for people with tents, how the whole place is laid out: [town plans](town-plans.md).

## Adding a dial

1. A line in `knobs!` in `world/genesis.rs`: page, key, how its value is written, least, usual, most, step, name, the words at both ends, a sentence.
2. Read it where it does something, and see to it that at its usual value nothing whatever is different: compare with `1.0` before you multiply if there is
   any rounding.
3. Say what it does in a ready-made world or two, if it suits them.

## Do not

* Do not change what a dial does in the middle of its range, or what `Genesis::default` is for a world that is already there.
* Do not read `Genesis` while a house is drawn. A house knows its `Order` and nothing else; what the world says about houses is in their genes by then
  (`scheme::tuned`).

## Tests

`cargo test --profile quick -p bloom_core -- world::genesis civ::terms`. Tests that need a town make a small world of the new sort (`Map::to_try`); `BLOOM_WORLD=before`
has them try an old one, and `BLOOM_WORLD="size=32000 preset=orchard"` any other.
