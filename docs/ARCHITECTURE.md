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
| Hero assets | `tools/blender/` | Python scripts that build the Husbandry's machines and export GLB. |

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

## Where things live in the core
| Module | What it does |
|---|---|
| `genome`, `body`, `anim` | Genes to looks; body, face, hair, clothes and skins (`body/guise.rs`) painted and meshed; every pose worked out from physics and intent, no recorded clips. |
| `civ` | Six centuries of history, towns, and plans for every building. `civ/ways.rs` walks each finished plan from the street and opens a way into any room that has none. |
| `life/society.rs` | Everybody out of sight: a diary of errands, needs, work, love, births and deaths. |
| `life/stage.rs`, `sense.rs`, `mind.rs` | Everybody within about 90 m: bodies, senses, a small neural net that weighs what to do next, reactions. |
| `life/space.rs` | The rules of walking, climbing, crawling, swimming. Pathfinding and `civ/ways.rs` share them, so a drawing and the world cannot disagree. |
| `life/market.rs`, `trade.rs`, `estate.rs`, `rooms.rs` | Goods and prices, carters and taxes, what can be owned, and a player's bench becoming a business. |
| `life/build.rs` | Crews that put a building up block by block, together. |
| `life/talk.rs`, `patter.rs`, `llm` | What people say without a model, and with one. |
| `save.rs` | A world as a folder: one JSON file for each person, and the land that was changed. |

## Checking it
* `cargo test -p bloom_core`: the whole simulation, no engine needed.
* `cargo run --release --example years -- 5 48 0`: a year goes by; how people and trades do.
* `cargo run --release --example floors -- 5 0 capital`: can every bed and bench be reached?
* `godot --headless --path godot -- play soak=200 seed=5`: a clumsy player presses everything,
  and saves, leaves and comes back once a minute.
