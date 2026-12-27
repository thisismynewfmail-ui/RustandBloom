# Peoples, history, towns and buildings

**Code:** `civ/mod.rs`; `civ/history.rs`, `civ/land.rs` (roads, and everything built), `civ/town.rs` (streets and plots),
`civ/arch.rs` (what there is to build), `civ/plan.rs`, `civ/shell.rs` (walls and roofs), `civ/rooms.rs` (interiors),
`civ/special.rs` and `civ/husk.rs` (what has a shape of its own), `civ/style.rs` (how each people builds),
`civ/canvas.rs`, `civ/place.rs`, `civ/ways.rs`, `civ/names.rs`, `civ/atlas.rs` (keeping them). Builders at work:
`life/build.rs`; a player's own rooms: `life/rooms.rs`.
**Seen in the game:** everywhere; M for the map, and the small one, which lay the streets and houses of `Land` on a chart
([the interface](interface.md)); F6, *Raise a building*. Getting from one town to the next: [travelling](travelling.md).

## From a seed to a bakery

`History::write` runs six centuries: nine peoples settle, trade, invent, fight, and now and then a town is simply empty
one morning. `Land::settle` lays roads and has `plan_town` give each place streets in its people's manner and deal out
buildings along them (`NEEDS`). A building is an `Order` (what, whose, how rich, which seed) and nothing else until somebody comes near;
then `plan::build` draws it: massing, storeys, facade, rooms, furniture. `ways::open_up` walks the drawing from the
street by the rules people walk by, and opens a way to anything that cannot be reached.

Towns are written down with a world, by name: [saves](../SAVES.md).

## A town that grows

`Society` notices what a town lacks and opens a `Site`. Builders (`life/build.rs`) lay it block by block, each choosing
the next with a small network, drawn by the scent of what was just laid. Passers-by form an opinion, and the people's
eye learns from it.

## A player's own building

Four walls, a roof, a door and a bench: `rooms::reckon` sees what it is, names it, and from then on it has a till,
shelves, customers and work for people. Better benches make better goods (`upgrade`).

## Adding to it

A kind of building, a room, a people: the recipes in [EXTENDING](../EXTENDING.md). A megastructure is an arm in
`civ/special.rs`: draw on the `Canvas` with `strut`, `fill` and `walls`, mark benches and beds, and let `ways` finish it.

## Do not

* give a building a bench without a `role_at` for it. It will stand empty.
* draw a room without marks. A room nobody can use is a corridor.

## Tests

`cargo test -p bloom_core civ::` builds every building for every people. Then
`cargo run --release -p bloom_core --example floors -- 5 0 capital`, and look at it:
`tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play lot=bakery back=9`.
