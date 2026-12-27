# Blocks, land, light and weather

**Code:** `world/mod.rs`; `world/map.rs` (the continent), `world/gen.rs` (columns), `world/block.rs`, `world/chunk.rs`
(storage), `world/light.rs`, `world/mesh.rs`, `world/far.rs` (the horizon), `world/tex.rs` (textures), `world/flora.rs`,
`world/props.rs` (furniture), `world/things.rs` (things in the hand), `world/weather.rs`, `world/scene.rs` (behind the
title), `world/chart.rs` (maps), `world/glyph.rs`, `world/emblem.rs` and `world/plate.rs` ([the interface](interface.md)),
`noise.rs`, `rng.rs`, `time.rs`. On screen: `bloom_godot/src/terrain.rs`, `bloom_godot/src/sky.rs`, and the shaders
`godot/shaders/voxel.gdshaderinc` (what all blocks share), `godot/shaders/voxel_solid.gdshaderinc`,
`godot/shaders/far.gdshader`, `godot/shaders/sky.gdshader`. With the roofs off, solid blocks are drawn by
`godot/shaders/voxel_open.gdshader`: [the overseer's view](creative-and-switches.md).

## The idea

`Map` is 512 x 512 cells of 32 m: elevation, then rain, then water really run downhill, then biomes. `Generator::column`
makes any 32 x 32 x 256 column from it, with whatever `Overlay` (the towns) lays on top. Everything is a function of the
seed, so only columns somebody has changed are saved (`edited`).

A `State` is a block's number and ten bits of meta: shape, facing, open or shut, how grown. `shape` lists the cuts.

Workers generate, light and mesh; the main thread uploads a few finished meshes a frame inside a time budget
(`budget_ms`). An edit re-solves only what it touches: up to nine columns of light.

All art is painted by code at 32 texels to the metre. In a texture's alpha, `TINT` takes a dye or biome colour and `GLOW`
shines in the dark.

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
* **A biome:** `Biome` in `world/map.rs` (saved nowhere, but `ALL` is indexed: at the end), its soil, trees, grass,
  fertility and where it falls; its undergrowth in `cover` in `world/flora.rs`.
* **A tree:** `Tree`, drawn in `grow`.
* **A sort of weather:** it all comes out of pressure, heat and moisture in `world/weather.rs`. What it looks like is in
  `bloom_godot/src/sky.rs`.

## Do not

* hold a column's lock while asking for another's.
* change `Map` or `gen` lightly: ground nobody has touched is made afresh, so old worlds change shape under people's
  houses. New things on the surface are safe; new heights are not.
* trust a mark in alpha (`GLOW`, `TINT`) that was read from a mipmap. In the smaller versions of a picture two
  ordinary texels average to anything, also to the mark: people had burning edges, and far hillsides glittered at night.
  `godot/shaders/person.gdshader` reads it with `textureLod(.., 0.0)`; block textures have it cleaned out by `unlit` in
  `bloom_godot/src/terrain.rs`, which costs nothing while drawing.
* change how solid blocks look in `godot/shaders/voxel_solid.gdshader`. What they look like is in the `.gdshaderinc` of
  the same name, so that they look the same with the roofs off.

## Tests

`cargo test -p bloom_core world::`.
