# Peoples, history, towns and buildings

**Code:** `civ/mod.rs`; `civ/history.rs`, `civ/land.rs` (roads, and everything built), `civ/town.rs` (streets and plots),
`civ/arch.rs` (what there is to build), `civ/plan.rs`, `civ/shell.rs` (walls and roofs), `civ/rooms.rs` (interiors),
`civ/special.rs` and `civ/husk.rs` (what has a shape of its own), `civ/style.rs` (how each people builds),
[facades](facades.md) (the outsides), [own structures](own-structures.md) (what only one people builds), `civ/canvas.rs`, `civ/place.rs`, `civ/ways.rs`, `civ/names.rs`, `civ/atlas.rs`
(keeping them). Builders at work:
`life/build.rs`; a player's own rooms: `life/rooms.rs`.
**Seen in the game:** everywhere; M for the map, and the small one, which lay the streets and houses of `Land` on a chart
([the interface](interface.md)); F6, *Raise a building*. Getting from one town to the next: [the map](map.md).

## From a seed to a bakery

`History::write` runs six centuries: nine peoples settle, trade, invent, fight, and now and then a town is simply empty
one morning. `Land::settle` lays roads and has `plan_town` give each place streets in its people's manner and deal out
buildings along them (`NEEDS`). A building is an `Order` (what, whose, how rich, which seed) and nothing else until somebody comes near;
then `plan::build` draws it: massing, storeys, facade, rooms, furniture. `ways::open_up` walks the drawing from the
street by the rules people walk by, and opens a way to anything that cannot be reached.

Towns are written down with a world, by name: [saves](../SAVES.md).

## Quarters

A town of any size is divided before a street is laid (`civ/ward.rs`). The land decides which side is which: whoever can
afford it lives uphill, the works are downhill and by the water, the garrison sits where the road comes in. Each quarter
is one, two or three neighbourhoods, and each of those has a name, a purse (`tier`), a family of building it keeps to
(`look`, see [facades](facades.md)) and people, who in a *Foreign* quarter are from somewhere else and build as they do at
home. `Town::ward_at` says which one a spot is in; `likes` says which trades belong in which.

`civ/streets.rs` then finds a way in from every road that arrives, going round hills and over water where it is narrow;
a way from each neighbourhood to the next, along what is already there where it can; and fills each neighbourhood in with
streets of its own, as far apart as its kind wants (`Quarter::block`) and as crooked as its people make them (`wander`).
What is joined to nothing is joined or taken up. `Planner::deal` gives every trade the best address in a quarter where it
belongs, `homes` and at the last `squeeze` see to it that there are as many beds as people. Quays, heights and the great
works have their own rules: `civ/site.rs`. So have two quarters, which get their houses before anybody else comes for the
ground: the one that lives at night (`evening`), and the one that people from elsewhere built (`from_home`: some shops, and
roofs over their heads). `folk::settle_town` gives those beds to families of that people, `employ` has one of theirs keep the
shop, and whoever moves in later looks among their own first (`remove_to`).

**Everything has a name.** `ward::christen` names the quarters; the great ways are named as they are laid, and
`Planner::baptise` names the rest: what runs on in a straight line is one street, called as whoever lives in that quarter
would call it. `Town::street_name` and `ward_at` say what a spot is called, and `Society::address` puts it as one says it to
somebody ("on Butter Row, in Cheapacre"). That is what people say when they give directions, what a signpost says, and what
the language model is told. The player sees it under the name of the town on walking in (`godot/scripts/ui/hud.gd`), on the
map when close, and on plates at the corners (`Town::corners`, `Placed::plate`).

A town is added to while everybody is reading it, and nobody waits for a lock to find out where a wall is. Its lots,
streets, lamps and trees are lists that only get longer and never move what is in them, and its ground is a field of small
numbers that can change under anybody's feet (`civ/grow.rs`). A town that outgrows its map is drawn again on a larger one,
and whoever was still reading the old one can finish (`civ::land::Towns`).

## What is left of places

`Order::wear` says how far gone a building is, and `civ/wear.rs` lets a finished drawing go for that long: first moss, cracks
and boarded windows, which is what a poor street has; then the roof, the floors and the tops of the walls, with the rubble
round their feet and a tree in it. A place the chronicle says fell silent (`Kind::Ruin`) is planned as it stood on its last
evening and then aged by the years since (`civ/fallen.rs`). The few whose purpose is `lost` are older than the nine peoples:
all their ways of building at once, in black stone (`style::ELDER`), and nobody knows where they are until somebody goes. What
their people had on them still lies about there (`finds`), and a few things that ought not to have been made. Two or three of them
[are lived in](lost-cities.md).

To look at towns without the game: `cargo run --profile quick -p bloom_core --example town -- 5 out.ppm capital` (or `town`,
`village`, `hamlet`), with `purse` after it to see who has money, or `scan` instead to count beds in every place there is.

## A town that grows

All of the above is only where a place starts from. What it does next, who decides it and out of what it is built:
[settlements](settlements.md). Builders lay everything block by block, and passers-by form an opinion, which the people's eye
learns from.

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
