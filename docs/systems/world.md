# Blocks, land, light and weather

**Code:** `world/mod.rs`; `world/map.rs` (the continent) and `world/old.rs` (the one before it), `world/gen.rs` (columns),
`world/deep.rs` (caves), `world/wonders.rs` (landmarks), `world/flora.rs` (trees and undergrowth), `world/block.rs`,
`world/chunk.rs` (storage), `world/light.rs`, `world/lit.rs` (light on whatever moves), `world/tread.rs` (footprints),
`world/mesh.rs`, `world/far.rs` (the horizon), `world/tex.rs` (textures, with `world/tex/build.rs` for what is built,
`world/tex/wild.rs` for what grows, `world/tex/ground.rs` for soil and rock, `world/tex/run.rs` for what runs, creeps and cracks
through it, and `world/tex/cut.rs` for the tools they all have), `world/sight.rs` (what is seen from where), `world/props.rs`
(furniture), `world/things.rs` (things in the hand), `world/weather.rs`, `world/scene.rs` (behind the title), `world/chart.rs`
(maps), `world/glyph.rs`, `world/emblem.rs` and `world/plate.rs` ([the interface](interface.md)), `noise.rs`, `rng.rs`, `time.rs`.
On screen: `bloom_godot/src/terrain.rs`, `bloom_godot/src/sky.rs`, and the shaders `godot/shaders/light.gdshaderinc`,
`godot/shaders/voxel.gdshaderinc` (what all blocks share), `godot/shaders/voxel_solid.gdshaderinc`, `godot/shaders/far.gdshader`,
`godot/shaders/sky.gdshader`, `godot/shaders/clouds.gdshader`, `godot/shaders/fall.gdshader`. With the roofs off, solid blocks are
drawn by `godot/shaders/voxel_open.gdshader`: [the overseer's view](creative-and-switches.md).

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
(`budget_ms`). An edit re-solves only what it touches: up to nine columns of light. A column is lit as soon as its neighbours
are there, and put up as a whole as soon as they are lit. Whatever happens in it before that (a door, a lamp, new snow) is
left to that moment: a single piece of it drawn early would make it count as done, and the street would be missing.

All art is painted by code at 32 texels to the metre, each texel one of a few flat tones that are well apart, with hard edges
(`tones`, `Pieces` and `fleck` in `world/tex/cut.rs`). What stands out of a wall is painted so, light from above and to the left;
no light is worked out for a texel. In a texture's alpha, `TINT` takes a dye or biome colour and `GLOW` shines in the dark.
`shuffles` names the materials that show another part of their picture on every block, so a hillside does not repeat.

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

## Weather

`world/weather.rs` moves the air over the whole continent every six minutes of its own time. `Weather::at` says what it is
doing at one spot (`Local`): warmth, cloud, rain, whether that falls as snow, wind, fog, thunder, lying snow, wet ground, sand
on the wind and falling ash. A gale lifts dry ground (`loose`) and drops it farther on; ash comes down on a burning mountain
and in a plume to leeward of it. People who would rather not be rained on do not go out in either (`Society::choke`).

Nothing on screen takes any of that at once. `BloomSky::ease` reaches every number a little at a time, and the picture of the
whole land (`Weather::picture`: snow, wet, cloud, rain) goes the same way, so a sky clouds over, a shower begins with single
drops, and rain turns to snow flake by flake. One picture serves everybody: the cloud decks are cut from it
(`godot/shaders/clouds.gdshader`), the shadows under them (`under_clouds`), the puddles, the white on the hills.

**Snow** first whitens whatever faces the sky, texel by texel (`settle` in `godot/shaders/voxel.gdshaderinc`). Then
`Column::white` tells the mesher to lay real layers: a few columns at a time (`BloomTerrain::whiten`), so it comes on in
patches while it falls and goes the same way in a thaw. On whole blocks and crowns it is a layer; between grass it lies round
the stalks; on stairs, slabs, rails and posts `cap` in `world/mesh.rs` lays it by the piece. Lamps keep their surroundings
clear, and people tread it off what they walk on. It is only drawn: nobody's column counts as changed by it.

**Prints.** Feet, hooves and wheels press into a picture of the ground round the viewer (`world/tread.rs`), which snow, rain
and wind fill again.

**What falls** is one shader (`godot/shaders/fall.gdshader`) in several swarms: rain and its splashes, snow, sand flying level,
and one for whatever drifts in this country and season, one sort at a time: petals, leaves, pollen, spores, fireflies, ash,
sparks.

## Light

Blocks carry lamplight and sky in their corners (`world/light.rs` floods both, `world/mesh.rs` smooths them). A roof of stairs
and a wall one board thick stop light as they should (`closes`). Whatever moves is lit by the same numbers, read between the
cells round it: `Lit::feel` in `world/lit.rs` says how bright, from which side the lamps shine, whether the sun is on it or a
house in its way, and how wet, snowed on and dusty it has got by being out. The bridge hands that over with `conv::lit`.

**Every shader asks `godot/shaders/light.gdshaderinc`** (`light_on` for walls, `light_round` for whatever moves, `lie_on` for what
has come down on it). That is what keeps a face, a cart and the wall behind them in one picture. A shader with a light of its
own will be right at noon and wrong everywhere else. It is a plain light, and meant to be: the sky from above, less from the sides,
least from below; the sun, where no cloud and no house is in its way; the lamps, warm, falling off as they are flooded. The
colours of a texture come through as they were painted. Nothing glistens but water, glass and wet stone, only what shines has a
halo, and the air is clear until there is fog in it. Beyond the farthest shadow nothing keeps the sun out, not even a roof: there
everything goes by how much open sky is over it (`beyond`), walls and people and the weapons in their hands alike.

`sky.rs` writes a handful of shader globals each frame (`sun_state`, `sun_colour`, `cloud_state`, `sky_ambient`, `weather`, `air`),
and every material reads the same ones, so a cloud, its shadow on the field and the glint on the river agree.

**The eye** opens in a cellar and narrows before a field of snow, not all the way. `lit::glance` looks at a few spots of what is
in front of the viewer, a few a frame, and the exposure follows, more slowly into the dark than out of it. **The grade** is the
last thing: what a printer would do to a photograph of this hour, this weather and this country (`Grade`), handed over as a table.

`finery` is how much of all this the player's machine is asked for (Settings, *Picture*; `BloomSky::dress`): 0 the same light with
rough edges, coarse hard shadows, half the rain and one deck of clouds; 1 the second deck, halos, splashes and puddles; 2 also
smooth edges and light on the bottom of the water, which is how it comes; 3 also mirrors in the water, soft shadows, and edges as
fine as they get.

**What it costs**, and how it is kept low, has [a page of its own](speed.md). Under each picture of a tour stands how much was drawn
for it, shadows and all. A column is made in about 6 ms and lit in 2, a busy section meshed in 7, none of it on the main thread.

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
* **A sort of weather:** it all comes out of pressure, heat and moisture in `world/weather.rs`: a number in `Local`, eased in
  `BloomSky::ease`, and what it looks like in `drive`. Look at it in a time-lapse ([testing](../TESTING.md)).
* **Something that drifts in a country's air:** a sort in `godot/shaders/fall.gdshader` and an arm in `BloomSky::falling`.
* **Something that moves:** `cell_light`, `lamp_from` and `weathered` in its shader, `light_round` and `lie_on` out of
  `godot/shaders/light.gdshaderinc`, a `Lit` beside it in the bridge, and `conv::lit` a few times a second.
* **A texture:** a painter in `world/tex.rs` or beside it, with the tools of `world/tex/cut.rs`: three to six tones of a colour,
  shapes with an edge, nothing blended and nothing finer than a texel. Lines that wander are `veins`, not noise crossing a half.
  What the shader must know of it (it shines, feet mark it, it burns) is in `tex::marks`. Look at it by the dozen (`tiles`) and on
  a wall, from three metres and from thirty: what is only noise from there was too much.

## Do not

* hold a column's lock while asking for another's.
* change `Map` or `gen` lightly: ground nobody has touched is made afresh, so old worlds change shape under people's
  houses. New things on the surface are safe; new heights are not. If heights must change, raise `VERSION` in `save.rs`
  and keep the old recipe, as `world/old.rs` does.
* write 32768, 384 or 12 anywhere. They are `SIZE`, `HEIGHT` and `SECTIONS`.
* trust a mark in alpha (`GLOW`, `TINT`) that was read from a mipmap. In the smaller versions of a picture, and between two of
  them, ordinary texels average to anything, also to the mark: people had burning edges, and dry grass sparkled at night.
  The shaders read it with `textureLod(.., 0.0)`, and only of pictures where something shines (`tex::SPARK`).
* take slopes of a place in the world (`dFdx(wpos)`). Thirty kilometres from the corner of the map it is known to two
  millimetres, and close to a wall that is noise. Take them of the place as seen from the eye (`VERTEX`), and turn them.
* change how solid blocks look in `godot/shaders/voxel_solid.gdshader`. What they look like is in the `.gdshaderinc` of
  the same name, so that they look the same with the roofs off.

## Tests

`cargo test -p bloom_core world::`.
