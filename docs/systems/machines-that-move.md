# Machines that move

**Code:** a crate of its own that knows nothing of the world, `rust/crates/bloom_mill`. What things are made of:
`rust/crates/bloom_mill/src/paint.rs`, `rust/crates/bloom_mill/src/stuff.rs`. The bench:
`rust/crates/bloom_mill/src/kit.rs`, larger shapes `rust/crates/bloom_mill/src/shapes.rs`, arms, hoses, chains and rams
`rust/crates/bloom_mill/src/arm.rs`. A machine as it moves: `rust/crates/bloom_mill/src/rig.rs`; whoever is in it:
`rust/crates/bloom_mill/src/body.rs`; what it does with them: `rust/crates/bloom_mill/src/score.rs`, and the ways hands have of
doing things `rust/crates/bloom_mill/src/phrases.rs`. What presses make of somebody: `rust/crates/bloom_mill/src/squash.rs`. Ways
that things travel on: `rust/crates/bloom_mill/src/track.rs`, `rust/crates/bloom_mill/src/line.rs`. One file for each machine in
`rust/crates/bloom_mill/src/station`, and the table of them in `rust/crates/bloom_mill/src/station/mod.rs`.
**Drawn by:** `rust/crates/bloom_godot/src/mill.rs` (all of them, from one sheet of numbers), `rust/crates/bloom_godot/src/mill_show.rs`
(one by itself, for the studio).
**Seen without the game:** `mill one undoer out.png`, see below.

## The idea

A machine here is not an animation. It is three things:

* a **rig**: up to some two hundred and fifty rigid parts with joints; arms that find their own way to wherever they are told to
  put their tool; hoses, chains and rams that follow from what they are fastened to;
* a **habit**: what it does by itself, always, out of a few clocks: it breathes, drips, looks about, and notices you;
* a **score**, as for music: everything it does with somebody from the first twitch to the last, written anew each time out of a
  seed, an option and who is in it, and then only read. `Score::pose` says how everything stands at any moment, forwards or
  backwards.

So all that has to be kept of a machine at work is which it is, what was asked, a seed, and how far it has got. The simulation and
the picture each write the same score and read it at their own pace: when the score says that an arm comes off, the simulation
takes it off, and the picture shows it in the gripper at the same second (`Cue`, `Deed`).

Variety is not laid over it; it is in the writing. Dice (`rust/crates/bloom_mill/src/dice.rs`) choose the order of the work, which
hand, which tool, how it comes near, what slips and has to be done again, how long it waits, and how cruel whoever works it is
decides what is thrown. No two runs are alike.

## Whoever is in it

A machine sees a person as a `Body`: where their joints are. It says how it holds them (`Held`): where their seat is, which joints
are pinned and where, how much they may still move, what they cannot help looking at, what is being done to their face (`Mask`) and
to their shape (`Crush`). The game bends the real person accordingly and hands back where their joints have got to, and the arms
reach for that. Nobody is ever swapped for a prop: a limb in a gripper is the limb, and whoever has been pressed into a cube is in
it, by the same function for every corner of them (`Press::inside`).

Their left is at -x when they look along -z, and that is how they stand in nearly everything.

## Coming and going

Whole people hang on an overhead rail and come into a station by its **dock** (`rust/crates/bloom_mill/src/station/dock.rs`): the next one
waits at the gate, looking in. Heads come on a chain of cups and are taken round by the **robin**
(`rust/crates/bloom_mill/src/station/robin.rs`), a table with three places: one comes, one is worked on, one goes. Everything else has
sockets of its own (`in`, `out.0`, `out.1`), and whoever builds the house brings belts and chutes to them.
`rust/crates/bloom_mill/src/station/plain.rs` stands in for a machine that nobody has built yet: a plinth that does what is owed and
nothing else, so that the works runs all the same.

## Looking at them

The crate compiles in seconds, and draws pictures by itself (`rust/crates/bloom_mill/src/draw.rs`, `rust/crates/bloom_mill/src/fly.rs` for
what flies about), with real androids in the machines if there are any in files (`rust/crates/bloom_mill/src/doll.rs`;
`cargo run --profile quick -p bloom_core --example doll -- folder` writes some, and `DOLLS=folder` says where).

```
$ cd rust && cargo build --profile quick -p bloom_mill --examples
$ target/quick/examples/mill list
$ target/quick/examples/mill one undoer out.png option=0 seed=3 n=6 cruel=0.8
$ target/quick/examples/mill film undoer out.mp4 from=0 to=20
$ target/quick/examples/mill check undoer
```

`check` (`rust/crates/bloom_mill/src/check.rs`) runs every option with four seeds and four sorts of people and says what is wrong: a part
that hangs in the air, an arm that is too short, a wrist that is not where it is held, something that jumps.

## Adding a machine

1. A file in `rust/crates/bloom_mill/src/station` with `pub const MAKE`, `LINES` and four functions: `build`, `habit`, `score`, and whatever
   they share. Take `rust/crates/bloom_mill/src/station/undoer.rs` as the pattern. Its `id` and the ids of its options are saved, so
   they are for ever.
2. Its line in `ALL` and in `SAID` (`rust/crates/bloom_mill/src/station/mod.rs`).
3. In the score use the phrases before you write a movement of your own: they already have several ways of doing everything.
4. `mill check` until nothing is wrong; then look at it, from where somebody would stand, in the dark.

## Do not

* Do not keep anything between two moments. A habit is a function of clocks, a score of its seed: whoever comes round the corner in
  the middle of it must see what somebody sees who has stood there from the start.
* Do not throw `k.dice` for paint, or paint dice for parts: the simulation asks for a machine without its skin (`Make::bones`), and it has
  to have the same joints.
* Do not write a second score for the case that nobody is looking. There is only one.

## Tests

`cargo test --profile quick -p bloom_mill`: nothing is wrong with any station, a machine has the same bones with and without its skin,
nothing goes through the walls of a press.
