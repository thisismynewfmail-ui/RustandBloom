# Blocks, land, light and weather

**Code:** `world/mod.rs`; `world/map.rs` (the continent) and `world/old.rs` (the one before it), `world/gen.rs` (columns),
`world/deep.rs` (caves), `world/wonders.rs` (landmarks), `world/flora.rs` (trees and undergrowth), `world/block.rs`,
`world/chunk.rs` (storage), `world/light.rs`, `world/mesh.rs`, `world/far.rs` (the horizon), `world/tex.rs` (textures, with
`world/tex/build.rs` for what is built and `world/tex/wild.rs` for what grows), `world/props.rs` (furniture),
`world/things.rs` (things in the hand), `world/weather.rs`, `world/scene.rs` (behind the title), `world/chart.rs`
(maps), `world/glyph.rs`, `world/emblem.rs` and `world/plate.rs` ([the interface](interface.md)), `noise.rs`, `rng.rs`, `time.rs`. On screen: `bloom_godot/src/terrain.rs`,
`bloom_godot/src/sky.rs`, and the shaders `godot/shaders/voxel.gdshaderinc` (what all blocks share), `godot/shaders/voxel_solid.gdshaderinc`, `godot/shaders/far.gdshader`,
`godot/shaders/sky.gdshader`, `godot/shaders/clouds.gdshader`. With the roofs off, solid blocks are drawn by
`godot/shaders/voxel_open.gdshader`: [the overseer's view](creative-and-switches.md).

## The idea

`Map` is 1024 x 1024 cells of 32 m, thirty-two kilometres on a side. It is made in this order, and each step only reads
the ones before it:

1. `weathered`: where there is land, and how fast it rises. Plates of land lean on one another, and ranges stand along
   some of the seams. Then fourteen long strides of erosion: every cell is worn down towards the one it drains into, by as
   much water as passes through it. That is where the branching valleys come from.
2. `fires` and `hollows`: volcanoes, and basins for lakes.
3. `climate`: a wet westerly that drops its rain on the way up, cold in the north. Rain is then counted by rank, so every
   world has its deserts and its rain woods.
4. `drain`: lakes fill, rivers gather. A `Reach` that drops faster than a boat could go has a `lip`: a waterfall.
5. `classify`: thirty-six countries (`biomes!`), and the soft masks for ground of a special shape: `mesa`, `dune`,
   `cliff`, `bog`. `sicken` spreads the Blight.
6. `wonders::scatter`: about eight hundred landmarks of seventeen kinds.

`Map::ground(x, z)` is the finished height and water of any spot. `Generator::column` makes any 32 x 32 x 384 column
from it: rock in folded layers, skin, falling water, caves, ore, landmarks, plants, and whatever `Overlay` (the towns)
lays on top. Everything is a function of the seed, so only columns somebody has changed are saved (`edited`).

Worlds begun on the first, smaller continent keep it: their card says version 1, and `Map::of` then asks `world/old.rs`,
which must never change again. A test holds it to numbers taken before the change.

A `State` is a block's number and ten bits of meta: shape, facing, open or shut, how grown. `shape` lists the cuts.

Workers generate, light and mesh; the main thread uploads a few finished meshes a frame inside a time budget
(`budget_ms`). An edit re-solves only what it touches: up to nine columns of light.

All art is painted by code at 32 texels to the metre. In a texture's alpha, `TINT` takes a dye or biome colour and `GLOW`
shines in the dark. `tex::relief` works out the lie of every texel from its picture, and `feel` says how deep, how rough
and how metallic a material is; the shader lights each texel by that. `shuffles` names the materials that show another
part of their picture on every block, so a hillside does not repeat.

## Landmarks

A `Wonder` has a kind (`Sight`), a place, a reach, a seed and a name. `Map::sights` finds the ones that touch a rectangle,
`Map::sight_at` says whether a spot belongs to one: nothing is planted, laid or built there. `stamp` sets the part that
falls in a column; `outline` is the same thing in a few boxes for the horizon. A `Cavern` is a hall under the ground with
a passage that can be walked, and a test walks it. What stands in one that can be opened (the black glass in a crater, a
box in a carcass) `Wonder::holders` says, and what is in it `Society::out_there` in `life/armoury.rs`.

## Under the ground

`Caves` hollows the rock, asking only the four-metre cubes that could be open at all. `furnish` then dresses every floor
and roof it finds, by the character of the dark there (`Under`): dripstone, glowing moss, crystal, ice, fire, bone, and
flesh under the Blight.

## What grows

Each `Tree` has fourteen looks, worked out once (`form`) and set down in quarter turns. `tree_for` chooses what grows at a
crossing of the five-metre lattice; the big ones want several crossings to themselves (`elbow`). `OUTLINE` is how each
looks from far away. `cover` is what stands between them, in drifts of one flower at a time.

## Snow

The weather keeps how deep the snow lies (`Weather::snow`). The shader whitens whatever faces the sky as it comes down, and
`Column::white` tells the mesher to lay real layers on it: a few columns at a time (`BloomTerrain::whiten`), so it comes on
in patches while it falls and goes the same way in a thaw. Lamps keep their surroundings clear and people tread it off
what they walk on. It is only drawn: nobody's column counts as changed by it.

## Light and air

`sky.rs` writes a handful of shader globals each frame (`sun_state`, `sun_colour`, `cloud_state`, `sky_ambient`, `weather`),
and every material reads the same ones, so a cloud, its shadow on the field and the glint on the river agree.
`finery` is how much of it the player's machine is asked for: 0 plain, 1 relief and sheen, 2 also mirrors in water and
puddles, 3 also light standing in the air.

## The hour and the season

`Clock` in `time.rs` is one number, the minutes since the year nought. The hour, the date and everybody's age are reckoned
from it. The season is a number beside it, 0 in the middle of spring and 3 in the middle of winter, and whatever goes by
the season asks for that one (`Clock::season`): the height of the sun, the weather, what a field yields, fevers. So a
season can be held, or the seasons can go round faster than the calendar has them (`Clock::race`), and nobody grows older
for it.

## Changing the ground

Always `space::put(&store, x, y, z, state)` and then `stage.changed((x, y, z))`. The first writes it and marks the column
as somebody's; the second tells the mesher, the pathfinder, the water and the people.

## Adding to it

* **A block, a piece of furniture:** the recipes in [EXTENDING](../EXTENDING.md).
* **A biome:** a line at the end of `biomes!` in `world/map.rs`: name, soil, trees, grass, fertility. Then where it falls
  (`classify`), its skin (`Generator::skin`), its trees (`pick`) and its undergrowth (`cover`) in `world/flora.rs`, its beasts in
  `life/beast.rs`.
* **A tree:** a line in `kinds!` in `world/flora.rs` with its outline, and its shape in `form`. It may not spread farther than
  `REACH`; a test says so.
* **A landmark:** `Sight` in `world/wonders.rs`, where it may stand in `scatter`, its shape in `stamp`, its boxes in `outline`,
  its names in `Wonder::name`.
* **A sort of weather:** it all comes out of pressure, heat and moisture in `world/weather.rs`. What it looks like is in
  `bloom_godot/src/sky.rs`.

## Do not

* hold a column's lock while asking for another's.
* change `Map` or `gen` lightly: ground nobody has touched is made afresh, so old worlds change shape under people's
  houses. New things on the surface are safe; new heights are not. If heights must change, raise `VERSION` in `save.rs`
  and keep the old recipe, as `world/old.rs` does.
* write 32768, 384 or 12 anywhere. They are `SIZE`, `HEIGHT` and `SECTIONS`.
* trust a mark in alpha (`GLOW`, `TINT`) that was read from a mipmap. In the smaller versions of a picture two
  ordinary texels average to anything, also to the mark: people had burning edges, and far hillsides glittered at night.
  `godot/shaders/person.gdshader` reads it with `textureLod(.., 0.0)`; block textures have it cleaned out by `unlit` in
  `bloom_godot/src/terrain.rs`, which costs nothing while drawing.
* change how solid blocks look in `godot/shaders/voxel_solid.gdshader`. What they look like is in the `.gdshaderinc` of
  the same name, so that they look the same with the roofs off.

## Tests

`cargo test -p bloom_core world::`.
