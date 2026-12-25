# Rust & Bloom — architecture

## Premise
Every culture on the map was *planted*. The world is an orchard: a machine ecology,
the **Husbandry**, grafts human populations from different times side by side, lets
them breed, trade and fight, and harvests them. **Rust** is its machinery, **Bloom**
is the flesh it grows through it. That is why a gothic keep, a 2026 metropolis and a
neon arcology share a coastline, and why the same genome engine drives roses, cattle
and people. The people do not know. Some have started to notice.

## Layers
| Layer | Where | Rule |
|---|---|---|
| Simulation | `rust/crates/bloom_core` | No engine types. Deterministic from a seed. Unit tested. |
| Binding | `rust/crates/bloom_godot` | Thin. Converts core data to Godot meshes, textures, events. |
| Presentation | `godot/` | Input, camera, UI, shaders, sound. Never owns game state. |
| Hero assets | `blender/` | Python scripts that build the Husbandry's machines and export GLB. |

### Threads
* **Sim thread** owns all minds, towns, economy and history. 20 Hz near the player,
  progressively coarser away from it.
* **Workers** generate and mesh chunks, and build people (mesh + texture).
* **Main thread** only applies finished results, under a per-frame time budget.
* Main -> sim is a command queue, sim -> main is an event queue plus an immutable
  snapshot that is swapped in whole. The main thread never waits on the sim.

## Conventions
* 1 block = 1 m = 32 texels, for terrain, props, people and items alike.
* Local forward is **-Z**, up +Y, a person's right hand is +X.
* People are modelled in *texels* (`px`), scaled by 1/32 on output.
* Walkable interiors are at least 3 blocks floor to ceiling.
* Faces are painted on a 64x64 canvas at 4x density, everything else at 1x.

## Rules enforced in the core, not in UI
* The underskin includes a base garment that no slot, tool or command can remove.
* `Person::is_adult()` (18+) gates romance, conception, wardrobe toggles, and
  harvesting. Under-18 bodies use a separate neutral body plan.
* Conception is an off-screen event and requires both partners to be willing.
