# The map, and getting about

**Code:** the chart, `world/chart.rs`; the signs of settlements, `world/seals.rs` (pictures in `world/glyph.rs`); what the player knows of the country and going
there, `life/bearings.rs`; for the scripts, `bloom_godot/src/bearings.rs`; the screen, `godot/scripts/ui/map.gd`; the small map in the corner,
`godot/scripts/ui/mini.gd` ([the interface](interface.md)).
**Seen in the game:** M for the map, B for the small one; a map from the belt, unfolded in a town; the pins on the compass.

## The idea

A chart shows where the hills are. Who lives between them one has to find out: by walking in, by seeing smoke from a ridge, or by being told (`Ken`).
On the first day one knows one's own neighbourhood and where the great cities are. After that `Stage::get_bearings` looks about once a second, `Ask::Town` and `Ask::Beyond`
in a conversation tell of more, and so does comparing one's map with the one on somebody's wall (`unfold`).

## The chart

`chart::draw` works out every pixel afresh for whatever part of the world is looked at, with four threads, away from the main one: `map_ask` and, a little later, `map_got`.
Until it comes the last one is pushed and stretched to where it belongs. Borders, rivers and roads are bent as the ground bends them (`biome_at`, `on_river`, `unbend`), so that they lie
where one finds them. `signs` draws mountains, trees, dunes and reeds; they are anchored to the land and there are always about as many of them to look at.

## The signs

Three things have to be told apart at the size of a fingernail, and each has a part of the sign to itself: **what sort** of place (the picture, `Sort`), **how large** (the ring), and
**whose** (the colour, `REALM`). A place one has been to is lit from inside and has a yellow stud; one that one has only been told of is faint; one with nobody in it has a broken ring.
`sort_of` decides by what stands there today: a village with a pit is a mining town the week the pit is sunk.

Close enough to see houses, a town's quarters are written where they lie, each in the colour of its kind, and once a street
is as wide as its name is high, that is written along it (`_quarters` in `godot/scripts/ui/map.gd`, from `town_plan`).
On the houses there are pictures of what one goes there for (`house_sign` in `civ/arch.rs`): cuffs on the watch, a bed on an inn with rooms, nothing on
a house somebody only lives in. What only one people builds shows the picture of what it stands for.

Whoever picks a place is told what is told of it (`place_story`), and that includes what its people say of themselves (`folklore`). Of a lost city there is nothing of that kind:
`culture` says in whose style it was built, and not who lived there.

## The key

Five pages (`PAGES` in `godot/scripts/ui/map.gd`), each a list of kinds with how many of them are on the map. Nothing chosen shows everything; a click shows only that kind, more clicks add more, a double click
is that kind alone. The entries come from the same lists the map is drawn from, so a count cannot be wrong without the map being wrong.

On the page *Places* stands what lies about in the country (`map_finds`), and with every town one has heard of its reclamation areas, where androids are taken apart (`yards_known`): each at its door, under the
name that is written over it. Whoever has been inside one has its [works](scrap-works.md) drawn beside it, floor by floor as far as they have been (`works_known`, `godot/scripts/ui/works_house.gd`).

## Going there

`Stage::quote` says how far it is by road, how long on foot, riding or in a coach, what that costs, and why one cannot go, if one cannot. `set_off` begins a `Trip`: everybody who follows the player, or
is on the end of a chain or a rope they hold, is taken along, everybody else goes back to being a long way off, and from then on `Stage::tick` is `travel_on`: the clock runs as
fast as the machine can make it, and the world lives through every hour. The road costs meals and nights (`road_wears`), but it does not kill. At the end `way_in` looks for a level, dry bit of street with the sky
over it, by the ground itself and not by the plan of it; the screen waits for that ground to be there, and `step_down` puts everybody on their feet. Until then one may think better of it (`turn_back`).

Nothing is saved while one is on the road (`godot/scripts/game.gd`, `keep`): there is nowhere to say that one is. As soon as one has arrived, everything is (`_travel_on`).

## Adding to it

* **A sort of settlement:** at the end of `Sort`, its picture in `world/glyph.rs` and `picture`, how it is recognised in `sort_of`, its size in the key (`_entry`).
* **Something to find:** a line in `PLACES` in `godot/scripts/ui/map.gd` and in `map_finds`, and its name in `FINDS` (`bloom_godot/src/bearings.rs`), which the drill holds against the key.
* **A reason not to travel:** a line in `kept_from`, in words one would say to somebody.

## Do not

* draw a chart on the main thread. It takes a fifth of a second.
* move the player without `way_in` or `settle`. There is a cellar under most streets.

## Tests

`cargo test -p bloom_core life::bearings world::seals world::chart`: there and back again to every capital, to a ruin, and to a place that did not exist when the story began. In the game,
`godot --headless --path godot -- play drill=map`. To look at the signs, `cargo run --profile quick -p bloom_core --example seals -- out.ppm 2`; at the chart, `--example map -- 5 out.ppm 4.5 19000 20500 roads`.
