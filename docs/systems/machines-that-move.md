# Machines that move

**Code:** a crate of its own that knows nothing of the world, `rust/crates/bloom_mill`. What things are made of:
`rust/crates/bloom_mill/src/paint.rs`, `rust/crates/bloom_mill/src/stuff.rs`. The bench:
`rust/crates/bloom_mill/src/kit.rs`, larger shapes `rust/crates/bloom_mill/src/shapes.rs`, arms, hoses, chains and rams
`rust/crates/bloom_mill/src/arm.rs`. A machine as it moves: `rust/crates/bloom_mill/src/rig.rs`; whoever is in it:
`rust/crates/bloom_mill/src/body.rs`; what it does with them: `rust/crates/bloom_mill/src/score.rs`, and the ways hands have of
doing things `rust/crates/bloom_mill/src/phrases.rs`. What presses make of somebody: `rust/crates/bloom_mill/src/squash.rs`, and what
they are afterwards, `rust/crates/bloom_mill/src/bale.rs`. Ways that things travel on: `rust/crates/bloom_mill/src/track.rs`,
`rust/crates/bloom_mill/src/line.rs`. One file for each machine in `rust/crates/bloom_mill/src/station`, and the table of them in
`rust/crates/bloom_mill/src/station/mod.rs`.
**Drawn by:** `rust/crates/bloom_godot/src/mill.rs` (all of them, from one sheet of numbers), `rust/crates/bloom_godot/src/mill_show.rs`
(one by itself, for the studio).
**Seen in the game:** nearly all of them in the [scrap works](scrap-works.md), and those that [run on somebody's head](machines-with-heads.md) in the streets and
houses of Meridian and Kurogane.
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

A hand of theirs shuts as far as it is told to, joint by joint, and so does one that lies on a tray by itself (`Score::shuts`, `Score::bends`). A part of them may be somewhere else without
ceasing to be theirs (`Score::parted`, `Score::joins`). And they may have been put on another body than the one they came with, on four legs, on wheels or on nothing: that is stood somewhere, the ground is
drawn away under it, and its feet come after by themselves (`Score::goes`, `Score::paces`). All of that was made for [the table for two](table-for-two.md), and any machine may do it.

Something can be wanted of them as well (`Score::asks`): a nod, a hand held out, or what only this one does, at that moment and once; [every model does it in a way of its
own](androids-moving.md). And a cuff can hang on a chain and not be bolted on (`Score::gives`): so far their hands are their own.

Their left is at -x when they look along -z, and that is how they stand in nearly everything.

They are as good or as bad as the real one is: a grade, a class, how frightened, how awake. How a machine holds somebody becomes a pose in `anim/grasp.rs` and `anim/held.rs`
of the core ([in the hold of a machine](animation.md#in-the-hold-of-a-machine)).

## With nobody in it

Idle hands are as much to write as busy ones. What a machine does with nothing to do is a small score as well, a new one each time, one after the other for as long as there is current
(`rust/crates/bloom_mill/src/station/idle.rs`), and it goes over from there into a job and back again by itself. Whoever stands nearest is a part of the machine, called `you`, wherever they go, so that any hand can point there.

What is heard follows from the same two things: a score says what is heard at which moment, and whatever goes without saying, an arm that moves, steam that hisses, iron that runs, is found out from
how everything stands (`rust/crates/bloom_mill/src/heard.rs`).

## Coming and going

Whole people hang on an overhead rail and come into a station by its **dock** (`rust/crates/bloom_mill/src/station/dock.rs`): the next one
waits at the gate, looking in. Where something stands open behind the rail, jaws or rolls, a carriage takes them on over it
(`rust/crates/bloom_mill/src/station/over.rs`). Heads come on a chain of cups and are taken round by the **robin**
(`rust/crates/bloom_mill/src/station/robin.rs`), a table with three places: one comes, one is worked on, one goes. What the great ones at the bottom have in common, metal that
runs and cranes that let down a load, is in `rust/crates/bloom_mill/src/station/foundry.rs`; and what holds a head wherever one has been built in, in `rust/crates/bloom_mill/src/station/throat.rs`. Everything else has
sockets of its own (`in`, `out.0`, `out.1`), and whoever builds the house brings belts and chutes to them.

In the row behind the Intake nobody hangs. They come **standing, on a round plate** that runs in a slot (`rust/crates/bloom_mill/src/station/rattle_plate.rs`), in on the one side and out on the other, their feet in a
shoe of felt; and two posts with a cuff come up out of it if a machine wants their hands still. What those machines are about is not whoever stands there but **what they have with them**. `Job::things` says of up to
eight things how large each is, how heavy, what sort (`station::sort`), where they have it (`station::from`), how much they mind, and where it goes from there. The n-th thing of a score is the n-th of those: `Deed::Take`
says from which second on it is not theirs any more, `Deed::Out` when it lies on the belt, or has gone where the broker sends it, and `Deed::Fit` when it is in their hand again. The score only knows how large it is. The game
draws the very thing, whatever it is, wherever the score has it.
Seven are too large for a bay, and strike on the beat of the house whether anybody lies under them or not: [the great machines](great-machines.md).

`rust/crates/bloom_mill/src/station/plain.rs` stands in for a machine that nobody has built yet: a plinth that does what is owed and
nothing else, so that the works runs all the same.

## A whole house of them

The crate has more in it than single machines, and all of that can be tried without the game as well. What it does in a works is on [that page](scrap-works.md).

| in `rust/crates/bloom_mill/src` | |
|---|---|
| `bloom_mill/src/plan.rs`, `bloom_mill/src/flow.rs`, `bloom_mill/src/works.rs` | which machines stand where, by which ways everything gets from one to the next, what happens next, and to whom |
| `bloom_mill/src/toy.rs` | the same with nobody in it, to see whether the plan holds: what locks there locks in the game, and it takes a second to find out |
| `bloom_mill/src/lay.rs` | finds a course for a way through a building that is already full |
| `bloom_mill/src/ways.rs`, `bloom_mill/src/ride.rs` | those ways as one sees them, all of a floor in one model; and where whoever is on them is between two words from the simulation, and how they swing |
| `bloom_mill/src/hall.rs`, `bloom_mill/src/lights.rs` | the light and the air of the works in numbers, the same as in `godot/shaders/hearth.gdshaderinc`; and the lamps it hangs up |
| `bloom_mill/src/growth.rs`, `bloom_mill/src/cage.rs` | what has grown in it, and the cage in which one goes up and down |
| `bloom_mill/src/shown.rs` | what whoever draws a works keeps in mind from one picture to the next: its clock, and who has just handed whom to whom |

## Looking at them

The crate compiles in a minute or two, and in seconds after that, and draws pictures by itself (`rust/crates/bloom_mill/src/draw.rs`, `rust/crates/bloom_mill/src/fly.rs` for
what flies about), with real androids in the machines if there are any in files (`rust/crates/bloom_mill/src/doll.rs`;
`cargo run --profile quick -p bloom_core --example doll -- folder` writes some, and `DOLLS=folder` says where).

```
$ cd rust && cargo build --profile quick -p bloom_mill --examples
$ target/quick/examples/mill list
$ target/quick/examples/mill one undoer out.png option=0 seed=3 n=6 cruel=0.8
$ target/quick/examples/mill film undoer out.mp4 from=0 to=20
$ target/quick/examples/mill all sheet.png
$ target/quick/examples/mill check undoer
$ target/quick/examples/works 1 0
$ target/quick/examples/lengths till sale
```

`works` runs a house for so many days with nobody in it and says what has become of everything, `busy` how much of the time each station is at work and why it is not when it is not, `lengths` how long each thing takes, `quick` what a
machine costs a picture; `air`, `lights` and `sheet` draw what flies, the lamps, and every stuff there is. Each says at its head what it can be told.

`check` (`rust/crates/bloom_mill/src/check.rs`) runs every option with four seeds and four sorts of people and says what is wrong: a part
that hangs in the air, an arm that is too short, a wrist that is not where it is held, something that jumps.

## Adding a machine

1. A file in `rust/crates/bloom_mill/src/station` with `pub const MAKE`, `LINES` and three functions, `build`, `habit` and `score`, and whatever
   they share. Take `rust/crates/bloom_mill/src/station/undoer.rs` as the pattern. Its `id` and the ids of its options are saved, so
   they are for ever.
2. Its line in `ALL` and in `SAID` (`rust/crates/bloom_mill/src/station/mod.rs`).
3. In the score use the phrases before you write a movement of your own: they already have several ways of doing everything.
4. `mill check` until nothing is wrong; then look at it, from where somebody would stand, in the dark.
5. Where it is to stand and who goes there: [the scrap works](scrap-works.md), *A station*; or [machines with heads](machines-with-heads.md), *Another machine*.

## Do not

* Do not keep anything between two moments. A habit is a function of clocks, a score of its seed: whoever comes round the corner in
  the middle of it must see what somebody sees who has stood there from the start.
* Do not throw `k.dice` for paint, or paint dice for parts: the simulation asks for a machine without its skin (`Make::bones`), and it has
  to have the same joints.
* Do not write a second score for the case that nobody is looking. There is only one.

## Tests

`cargo test --profile quick -p bloom_mill`, half a minute once it is built: nothing is wrong with any station, a machine has the same bones with and without its skin,
nothing goes through the walls of a press; everything gets everywhere in either plan, a day in one piece is a day in steps, nobody is lost and nothing is gained, and nothing lies before a machine for ever.
`rust/crates/bloom_mill/tests/twin.rs` holds the shader that bends somebody between two walls to the function that does the same (`godot/shaders/pressed.gdshaderinc`).
