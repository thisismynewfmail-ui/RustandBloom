# Designs that are handed on

**Code:** `civ/guild/mod.rs` (how a house is put together), `civ/guild/gene.rs` (its design), `civ/guild/program.rs` (how large each kind is and what is in it),
`civ/guild/wall.rs`, `civ/guild/roof.rs`, `civ/guild/skin.rs`, `civ/guild/deck.rs`, `civ/guild/art.rs`, `civ/guild/engine.rs`, `civ/guild/works.rs`, `civ/guild/graft.rs`, `civ/guild/kinds.rs`; how each people builds:
`civ/guild/tongue/mod.rs` and `civ/guild/tongue/hearth.rs`, `civ/guild/tongue/crown.rs`, `civ/guild/tongue/metro.rs`, `civ/guild/tongue/kuro.rs`, `civ/guild/tongue/grau.rs`, `civ/guild/tongue/yuki.rs`, `civ/guild/tongue/deep.rs`, `civ/guild/tongue/salt.rs`, `civ/guild/tongue/ossu.rs`.
Great buildings: `civ/guild/grand.rs`, `civ/rooms/grand.rs`, `civ/guild/marks/mod.rs`, `civ/guild/marks/floors.rs`, `civ/guild/marks/cloth.rs`, `civ/guild/marks/common.rs` and a file to each people:
`civ/guild/marks/hearth.rs`, `civ/guild/marks/crown.rs`, `civ/guild/marks/metro.rs`, `civ/guild/marks/kuro.rs`, `civ/guild/marks/grau.rs`, `civ/guild/marks/yuki.rs`, `civ/guild/marks/deep.rs`, `civ/guild/marks/salt.rs`, `civ/guild/marks/ossu.rs`.
**Seen in the game:** every house of a [new world](new-worlds.md), and every one that is built in it afterwards.

## The idea

A house has a design, and the design is a `Gene`: fifteen small numbers, for its colour, its rhythm, its roof, how high it is, what it shows. A town has one, its
quarters have children of it, and each house has a child of its quarter's. So a street is a family, and two towns of the same people are cousins. Nothing is random
that is not also handed on: whoever builds next door begins with the design of the house next door (`Planner::order_at`), strays from it a little, and the council
takes the draft it likes best ([settlements](settlements.md)). What people like is what there is more of ten years later.

`Order::form` is that number. Nought is a house from before there was any of this, and is drawn as it always was.

## How a house is drawn

`guild::draw` asks the program of that kind how large it is, and the tongue of that people for the rest: `mats` (what it is made of), `masses` (wings and storeys),
`skin` (the wall, a bay at a time), `tops` (roofs, gables, chimneys), `heart` (what moves in it). The trade adds what is its own: a tower for the watch, a chimney for the
forge (`trade_tower`, `trade_front`). Rooms come from the same recipes as ever ([towns](towns.md)), and at the end `ways::open_up` walks through it.

`guild::graft` comes last. In some houses something has grown in, and it takes the place of what was there, block for block. Nobody is ever shut in by it.

## Great buildings

Each people has thirteen or more that are its own (`marks!`): the department of records, the spine, the salt warehouses. They are drawn on sheets, a letter to a piece of
ground (`Grand`), and each letter is a wing with so many storeys, a hall, a court or a gate. `own::tests` and `marks::tests` go through all of them: a way in, somebody at work, no
spot nobody gets to. Six are for everybody: two forts, a market place, and what a camp is made of (`civ/guild/marks/common.rs`).

## Adding to it

**A kind of house:** the steps are those of [the guide](../EXTENDING.md); then a line in `program::ground` and one in `program::storeys`, and if it has a tower or a yard of its own, `trade_tower`.

**A great building:** a line in `marks!` at the end of the table of its people, its sheets, and a function that puts the walls round it. Look at it from outside and with
the roof off:

```bash
cargo run --profile quick -p bloom_core --example look -- /tmp/l.ppm arch=department_of_records culture=2 tier=3 cut=y6
```

## Do not

* Do not add a gene in the middle of `Of`: a gene is saved with its house.
* Do not read anything but the `Order` in a drawing. It is drawn again on another thread, in another year, and has to come out the same.
* No jokes. A house may be as large as a mountain and do something terrible, but it has to be something those people need.

## Tests

`cargo test --profile quick -p bloom_core -- civ::guild civ::own::tests`
