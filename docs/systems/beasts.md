# Animals and the machines that farm people

**Code:** `life/beast.rs`; bodies, `world/fauna.rs`; on screen, `bloom_godot/src/herd.rs`; the machines' models,
`tools/blender/machines.py` and `tools/blender/kit.py`; their works, `civ/husk.rs`.

## The idea

Creatures share numbers with people from `BEAST0` up, so anything that takes an `Id` can take either; `is_beast` tells
them apart. A `Creature` has a coat bred like any other genes, an `Urge`, hunger, trust and an owner. `stock` fills the
country round the player and lets the rest go; `roam` is a step in the life of all of them.

Machines come at night to towns whose `culled` number is due. They take grown people from the edges, never anybody under
eighteen, and carry them to the works, where a person's `Role` becomes `Stock` until somebody lets them out. `raiders`
sends some for the player now and then, between nine in the evening and half past four, more often the nearer the works
lie; if any set out, there is a sign of it first for whoever stands under the open sky (`forebode`, on
[tidings](tidings.md)). A player who is held can tear free (`struggle`), or hang as still as they can: after five seconds
without turning their head it may lose count of them, set them down and have no use for them for a while (`Kept`, in
`life/keep.rs`), unless they run. One who is carried off wakes in a pen some hours later, without weapons or tools (`tagged` in `bloom_godot/src/ask.rs`).

**The robots and androids of this repository are not touched.** There were none when this was written.

## Adding to it

* **An animal:** a line at the end of `kinds!`, its jointed boxes in `build` in `world/fauna.rs`, where it lives in
  `stock`. If it can be farmed, what it gives in `gather_from`. Then the ledger.
* **A machine:** the same line with `machine` true, a `.glb` of the same name in `godot/assets/machines/` made with
  `tools/blender/machines.py` (joints are found by name and moved by `pose_machine`), and what it does in `roam`.

## Tests

`cargo test -p bloom_core -- life::beast world::fauna`.
