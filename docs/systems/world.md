# Blocks, land, light and weather

**Code:** `world/mod.rs`; `world/map.rs` (the continent), `world/gen.rs` (columns), `world/block.rs`, `world/chunk.rs` (storage),
`world/light.rs`, `world/mesh.rs`, `world/far.rs` (the horizon), `world/tex.rs` (textures), `world/flora.rs`,
`world/props.rs` (furniture), `world/things.rs` (things in the hand), `world/weather.rs`, `world/scene.rs` (behind the
title), `world/glyph.rs` and `world/plate.rs` (the interface), `noise.rs`, `rng.rs`, `time.rs`. On screen:
`bloom_godot/src/terrain.rs`, `bloom_godot/src/sky.rs`, and the shaders `godot/shaders/voxel.gdshaderinc`,
`godot/shaders/far.gdshader`, `godot/shaders/sky.gdshader`.

## The idea

`Map` is 512 x 512 cells of 32 m: elevation, then rain, then water really run downhill, then biomes. `Generator::column`
makes any 32 x 32 x 256 column from it, with whatever `Overlay` (the towns) lays on top. Everything is a function of the
seed, so only columns somebody has changed are saved (`edited`).

A `State` is a block's number and ten bits of meta: shape, facing, open or shut, how grown. `shape` lists the cuts.

Workers generate, light and mesh; the main thread uploads a few finished meshes a frame inside a time budget
(`budget_ms`). An edit re-solves only what it touches: up to nine columns of light.

All art is painted by code at 32 texels to the metre. In a texture's alpha, `TINT` takes a dye or biome colour and `GLOW`
shines in the dark.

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

## Tests

`cargo test -p bloom_core world::`.
