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
| Gunsmith | `rust/crates/bloom_arms` | No engine and no people. Any weapon follows from a handful of numbers. |
| Millwright | `rust/crates/bloom_mill` | No engine and no people. Machines that move and take hold of somebody, and the clockwork of a scrap works. |
| Sculptor | `rust/crates/bloom_sculpt` | No engine, and it knows nobody. Smooth figures and what they wear, told in centimetres, for the [realism mode](systems/realism.md). |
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
* `Person::adult` (18 and over) gates romance, conception, hugs, collars and cuffs, wardrobe toggles, imported
  skins, and harvesting. Under-18 bodies use a separate neutral body plan.
* Conception is an off-screen event and requires both partners to be willing. Nobody who is bound, collared,
  held or afraid is ever asked for anything of the kind (`Person::at_ease_with`).
* No guard is spawned or summoned. Somebody has to tell them ([law](systems/law.md)).

## Two halves of one life
Everybody has a `Person` (what lasts, saved in a file of their own). Within `REACH` metres of the player they also
have a `Live` (what is true only while watched). `Society` runs the first by arithmetic, `Stage` the second by steps;
`muster` and `retire` hand people across. Almost every system has a half on each side, and they must agree.

```
          what they sense, remember, feel, need
                         |
     mind::weigh  ->  Goal  ->  Society::arrange  ->  Errand
                                                    /        \
                              out of sight: the diary        in sight: Stage::script -> Steps
                                                    \        /
                          Society::finish_after: what came of it, and what they learned
```

## Where things live in the core
Everything is reached from `bloom_core/src/lib.rs`.

| Module | What it does | Page |
|---|---|---|
| `genome.rs`, `body/` | genes to looks; body, face, hair, clothes and skins | [bodies](systems/bodies.md) |
| `anim/` | every pose worked out from intent, feeling and terrain; the iron chain | [animation](systems/animation.md), [emotion](systems/emotion.md) |
| `world/mod.rs` and beside it | blocks, land, light, weather, furniture, textures | [world](systems/world.md) |
| `world/plate.rs`, `world/emblem.rs`, `world/glyph.rs`, `world/chart.rs` | the metal, the icons and the maps of the interface | [interface](systems/interface.md) |
| `civ/mod.rs` and beside it | six centuries of history, towns, and plans for every building | [towns](systems/towns.md) |
| `life/society.rs`, `life/mind.rs` | everybody out of sight; why anybody does anything | [minds](systems/minds.md) |
| `life/stage.rs`, `life/live.rs`, `life/sense.rs` | everybody in sight: bodies, senses, reactions | [minds](systems/minds.md), [senses](systems/senses.md) |
| `life/recall.rs` | what people know of where things are | [memory of places](systems/memory-of-places.md) |
| `life/law.rs` | how word reaches the watch | [law](systems/law.md) |
| `life/hours.rs`, `life/lamps.rs`, `life/nights.rs` | when places shut and who locks them; who has a light on; evenings, feasts and market days | [day and night](systems/day-and-night.md) |
| `life/attire.rs` | what everybody has on, what the place asks for, and what they make of the difference | [attire](systems/attire.md) |
| `life/aware.rs` | noticing that one is held, and trying to get out | [awareness](systems/awareness.md) |
| `life/presence.rs` | how much company somebody can take, and how little | [company](systems/company.md) |
| `life/passion.rs` | feelings that get out | [emotion](systems/emotion.md) |
| `life/leash.rs`, `life/ropes.rs` | the collar and its chain; ropes | [the collar](systems/collar-and-chain.md) |
| `life/plenty.rs`, `life/capsule.rs`, `life/garden.rs` | everything there is, sorted; people in capsules; the overseer's hand: pose, dress, move, switches | [creative mode](systems/creative-and-switches.md) |
| `life/face.rs`, `life/talk.rs`, `life/patter.rs` | hugs, thoughts, words, and the page they are kept on | [talking](systems/talking.md) |
| `life/space.rs` | walking, climbing, crawling, swimming, finding the way. `civ/ways.rs` walks finished drawings by the same rules, so a drawing and the world cannot disagree | [walking](systems/walking.md) |
| `life/market.rs`, `life/trade.rs`, `life/estate.rs`, `life/rooms.rs`, `life/board.rs` | goods, wages, property, a player's business, work wanted | [economy](systems/economy.md) |
| `life/hands.rs`, `life/item.rs` | what the player's hands do; what there is, recipes, bags | [items](systems/items-and-hands.md) |
| `life/wield.rs`, `life/bolts.rs`, `life/fight.rs`, `life/med.rs` | a weapon in somebody's hands, what comes out of it, a fight, a wound | [weapons](systems/weapons.md), [health](systems/health-and-fighting.md) |
| `life/arms.rs`, `life/awe.rs`, `life/after.rs` | what people know of weapons, and what one does to a mind | [weapons](systems/weapons.md) |
| `life/armoury.rs`, `life/counter.rs` | weapons in the world: dealt in, lent, left behind, found | [economy](systems/economy.md) |
| `life/keep.rs` | the player's own body: warmth, rest, fear, fevers, pay, sleep, the cell | [keeping yourself](systems/keeping-yourself.md) |
| `life/tidings.rs` | what the player is told, and what can be read off somebody at a glance | [tidings](systems/tidings.md) |
| `life/council.rs`, `life/yard.rs`, `life/build.rs`, `life/groundwork.rs`, `life/settle.rs`, `civ/growth.rs` | what a place wants, what it has to build with, the crews that put it up together, and new villages | [settlements](systems/settlements.md) |
| `life/trek.rs` | explorers: going to see what is there, and telling | [explorers](systems/explorers.md) |
| `life/elders.rs`, `civ/fallen.rs` | cities older than anybody, and the few of them that were never empty | [lost cities](systems/lost-cities.md) |
| `droid/`, `life/made.rs`, `life/works.rs`, `life/bay.rs` | those who were made: what one is, whose, its parts, and who mends them | [androids](systems/androids.md), [parts](systems/androids-parts.md) |
| `life/mill/mod.rs` and beside it, `civ/own/mill.rs` | the scrap works: who is in it, what is done to them, what is written down about it; and the building | [the scrap works](systems/scrap-works.md) |
| `life/doing.rs`, `life/attended.rs`, `life/double.rs` | whatever runs on somebody's head; and somebody made a second time | [machines with heads](systems/machines-with-heads.md) |
| `life/bearings.rs`, `world/chart.rs`, `world/seals.rs` | what the player knows of the country; the map; going there | [the map](systems/map.md) |
| `civ/annals.rs`, `civ/telling.rs`, `civ/creed.rs`, `civ/phrase.rs` | what is remembered of those six centuries, and by whom | [what is remembered](systems/lore.md) |
| `life/pen.rs`, `life/inkwell.rs`, `life/post.rs`, `life/papers.rs` | everything that can be read, who wrote it and why; letters; what hangs on walls | [whatever is written](systems/written-things.md) |
| `llm/`, `life/advice.rs` | a language model as somebody's voice; and as a word in the ear of whoever has to decide | [the language model](systems/language-model.md) |
| `llm/agent/mod.rs` and beside it, `life/adverts.rs`, `life/host.rs` | a language model as one person's whole mind, with memory, aims and plans; what people sell one another; whose eyes the world is seen with | [whose mind is a model's](systems/true-minds.md) |
| `save.rs`, `ledger.rs` | a world as a folder; what must never be renumbered | [saves](SAVES.md) |

To add to any of it, read [EXTENDING](EXTENDING.md) first. To check it, [TESTING](TESTING.md).
