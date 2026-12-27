# Checking that it still works

Everything here runs without a graphics card.

## Tests

```bash
cd rust && cargo test -p bloom_core
```

About 190 tests; three or four minutes. They need no engine. Name a part to run only that:
`cargo test -p bloom_core life::law`. A change to anything people do should also survive
`life::society life::board life::trade`, which live through days at a time.

The rule for a new system: a test for the plain case, one for the case where it must *not* happen, and one
that would have caught the bug you just fixed.

## Watching the numbers

`cargo run --release -p bloom_core --example <name> -- <args>`

| Example | Arguments | Look for |
|---|---|---|
| `hearts` | seed, culture, kind, minutes, hour | nearest neighbour about 6 m or more; nobody in a press except in church, at an inn, at play; *think they may be shut in* near nought |
| `street` | seed, culture, kind, minutes, hour | journeys found against lost; milliseconds a step |
| `years` | seed, days, culture | purses and stomachs steady; births about match deaths; crimes reported |
| `floors` | seed, culture, kind | every bed and bench can be reached |
| `lost` | seed, days, culture | none lost, or a handful in thousands; nobody who thinks they are held and is not; see [walking](systems/walking.md) |
| `wild` | seed, country, minutes, hour, season; or `years` seed, country, years, share shot | who is about and what they do all day, milliseconds a step; numbers that settle |
| `winds` | seed | how often it blows hard enough for sand to fly, country by country: a few hours in a hundred over a desert, never over a wood |
| `ledger` | | see [saves](SAVES.md) |

Four more make a picture and stop, for looking at without starting the game: `looks -- out.ppm` (every key, frame and dial of
the interface), `glyphs -- out.ppm` (every pictogram), `tiles -- out.ppm 0 200` (block textures, as they lie on a wall),
`map 42 out.ppm` (the chart of a world).

### Looking at buildings

`look` traces rays through the real blocks, textures and furniture. It takes seconds, so it is the way to draw a facade:

```bash
cargo run --profile quick -p bloom_core --example look -- out.ppm arch=bakery,tavern,watch_house culture=1 tier=3 row=1
```

`arch`, `culture`, `tier` and `seed` take lists, and every combination stands in the row; `row=1` builds them wall to wall as a street.
`yaw pitch zoom hour size=1280x720` as one would expect. `cut=y4` lifts everything above four metres off, to see the rooms;
`cut=z6` slices the front away; `at=x,y,z` stands inside. Only the last look belongs in the engine itself
(`tools/shot.sh out.png 1280x720 res://scenes/view.tscn -- exhibit=1 only=bakery`).

### Looking at animals

`cargo run --profile quick -p bloom_core --example beasts -- out.png names=moose,wolf` draws them without the engine: `doing=graze`,
`speed=run strip=6` for the phases of a gait, `age`, `male`, `winter`, `eaten`, `air`, `yaw`, `zoom`. In the engine,
`parade=1` stands them in rows and `beasts=60` lets a country live for a minute first, with nobody else in the world
(see the head of `godot/scripts/view.gd`): `biome=savanna beasts=60 beast=lion off=3`, or `herd=zebra` for all of them.
`--example voices -- folder howl,bugle` writes voices as files, to listen to.

### Looking at places

`tools/shot.sh out.png 1280x720 res://scenes/view.tscn -- biome=redwood_forest up=3` shows a country, `sight=natural_arch dx=-40 dz=40` a
landmark, `place=capital culture=4` a town; `shots=name:dx,up,dz,yaw,pitch,hour,cloud,rain,temp,snow,wet,fog;...` takes several pictures
of one place. The head of `godot/scripts/view.gd` has the rest.

Many pictures out of one world, wherever they are, take one minute and not ten: `tour=<file>`, a line to a picture, its name and
then the same words. A time-lapse is a tour in which only the weather moves:

```
clear    biome=meadow up=3 hour=11 cloud=0.1
first    stay slow cloud=1 rain=0.6 go=8
wet      stay slow cloud=1 rain=0.6 wet=1 go=25
drying   stay slow cloud=0.2 wet=0.3 go=30
```

`stay` keeps the camera and the people, `slow` lets the weather become what the line says instead of being it, `go` is how many
seconds pass before the picture. `folk=10 near=0` puts somebody in front of the camera, `bolt=80,-200` a stroke of lightning.

Cultures are numbered 0 hearth, 1 crown, 2 metro, 3 kuro, 4 grau, 5 yuki, 6 deep, 7 salt, 8 ossu.

A part of the drill at a time: `drill=map`, or several with commas (`iron`, `jar`, `words`, `things`, `gardener`, `glass`, `wheels`, `map`, `keep`, `air`, `papers`, `town`, `lost`).
Everything that asks a language model can be tried without one: `tools/stand_in.py`, see [the language model](systems/language-model.md).

## Budgets

| | Average | Worst, now and then |
|---|---|---|
| A step of the simulation (there are 20 a second, on its own thread) | under 1 ms | 30 ms |
| Everything the main thread does for the simulation in a frame | under 2 ms | 6 ms |

F7 shows both, chore by chore. The main thread never waits: calls made every frame use `try_lock` and do
without if the simulation is busy.

## Pictures

```bash
tools/shot.sh out.png 1600x900 -- mode=strip set=despair      # a gesture, nine moments of it
tools/shot.sh out.png 1600x900 -- mode=moods                  # faces
tools/shot.sh out.png 1600x900 -- mode=dresses how=run        # skirts, or walk, sit, low, lively, stand
tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 near=1 screen=meet
```

The last one starts a world, walks up to somebody and opens a screen. Other things it knows: `hour=22`,
`lot=tavern back=9`, `collar=1`, `capsules=4`, `creative=1`, `cell=stone`, `crouch=1`, `bare=1` (no dials), `view=2` (see
less, and be ready sooner). `tour=bag,map:zoom~22,meet:press~do_trade,person:tab~2,admin:tool~house` photographs many
windows in one go, and presses things in them. Do it at 1280x720 as well as 1600x900. They are all in `_photograph` in
`godot/scripts/game.gd`: add your own beside them. It takes some 25 seconds without a graphics card and says
where they went. Wait with `_linger(seconds)`, not by counting frames, and leave the engine's frames running:
one that draws none never gets back the memory it uploads with, and then everything takes ten times as long.

## An exact player

```bash
godot --headless --path godot -- play drill seed=5 culture=0
```

presses the real keys in order and looks at what came of each: collar on, away down the street, hauled, let go,
picked up, off; into the jar and out; the talk window and its memory; the switches in F6; the face in the dial, which must
not move when one ducks; every window and every page of it. A minute; it ends with `drilled: 0 failed`. Run it for all nine peoples (`culture=0` to `8`): their streets differ, and that is
where things break. **When you add something the player does, add a line for it in `godot/scripts/drill.gd`.**

## A clumsy player

```bash
godot --headless --path godot -- play soak=200 seed=5
```

presses everything at random for 200 seconds, and saves, leaves and comes back once a minute. It puts people
on chains and in capsules, walls them in, and throws the gardener's switches. It should end without an error
in the output, and every line after *going back in* should say `same` (now and then the bag holds one thing more: it lay
at the player's feet, and the world goes on while it is written down). Run it for three peoples after changing
anything the player can touch, and teach it (`godot/scripts/soak.gd`) to use what you have added.

## The library in the repository

`godot/bin/` holds release builds for Linux and Windows. Build with `tools/build.sh`, which puts them there.
Do not commit a debug build; it is ten times the size.
