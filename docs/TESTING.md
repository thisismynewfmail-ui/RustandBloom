# Checking that it still works

Everything here runs without a graphics card.

## Tests

```bash
cd rust && cargo test -p bloom_core
```

Some twelve hundred tests. All of them together take more than an hour on four cores, and two gigabytes for the world that most of them stand in; so one seldom runs them all. They need no engine. Name a part to run only that:
`cargo test -p bloom_core life::law`; or several, after two dashes: `cargo test -p bloom_core -- life::law life::med`. A
change to anything people do should also survive `life::society`, `life::board` and `life::trade`, which live through days
at a time. What moves in a scrap works has a crate of its own with a hundred tests, and those take half a minute:
`cargo test --profile quick -p bloom_mill`.

The rule for a new system: a test for the plain case, one for the case where it must *not* happen, and one
that would have caught the bug you just fixed.

Most tests stand in one world that is made for all of them (`Map::to_try`): a small one, in which every people has a city, a town and a village. `BLOOM_WORLD=before cargo test …` has
them try it on a world as they were made before one could [choose](systems/new-worlds.md), and `BLOOM_WORLD="size=32000 shape=isles"` on any other.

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
| `beds` | seeds | how many plans of homes there are, and which of them have no bed: none |
| `weigh` | seed, culture, kind, radius | the faces of a town, sort by sort, over ground and under it, and of its shadows and the land far off |
| `census` | seed, words for a world | for every people and every size of place: who has work, a bed of their own, who goes exploring; empty houses; who rules |
| `great` | words for a world; with `BLOOM_GREAT=1` | whether every modern town has its factory and its works, and every capital its great works |
| `where` | seed, culture (99: all capitals) | where the cities are, what is large in them, and the platforms of their railways: for the camera |
| `hoard` | seed, words for a world | how much room it takes up while somebody goes from city to city |
| `put_away` | seed, folder, words for a world | how long it takes to save such a world and to open it, and how much there is in the folder |
| `kinds` | seed, words for a world | how many cities, towns and villages every people has in it |
| `crowd` | seed, words for a world | how long a world takes to make, how much room it takes, and a day in it |
| `hist` | seed | the whole chronicle of a world from before, in numbers: the same today as yesterday |
| `town` | seed, file, kind | the plans of nine peoples side by side, as a picture |
| `ledger` | | see [saves](SAVES.md) |

Five more make a picture and stop, for looking at without starting the game: `looks -- out.ppm` (the metal of the
interface, laid out as it is in the game), `emblems -- out.ppm` (every painted icon, in four sizes), `glyphs -- out.ppm`
(every flat one), `tiles -- out.ppm 0 200` (block textures, as they lie on a wall), `map -- 42 out.ppm` (the chart of a
world).

`hear -- folder arm.shot.1.7.1 cry.burn.1 thunder` writes sounds to files, to be played or looked at; with no names, all of what weapons say.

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

### Looking at machines

`mill`, in the crate of the machines, draws any of them at any moment of whatever it does, with somebody in it, and says what is wrong with it: [machines that move](systems/machines-that-move.md). Nothing has to be started for that.
What is heard of them: `hear` as above, with names that begin with `arm.mill.`.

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

A part of the drill at a time: `drill=map`, or several with commas (`keys`, `consoles`, `edges`, `lines`, `frames`, `pack`, `plenty`, `menu`,
`iron`, `jar`, `wings`, `words`, `aloud`, `things`, `wreck`, `rides`, `rod`, `wheels`, `switches`, `gardener`, `glass`, `papers`, `town`, `lost`,
`air`, `map`, `arrivals`, `afar`, `gun`, `bench`, `arms`, `blaze`, `droids`, `heads`, `works`, `workbench`, `palms`, `limbs`, `pegs`, `heads_up`, `cell`, `minds`, `eyes`, `glances`, `wounds`, `plate`, `nest`, `hole`, `keep`).
Three sets of it are only gone through if one asks for them, with `culture=2` or `3`, for each is a day out: down in a [scrap works](systems/scrap-works.md) with one's bare hands (`mill_line`, `mill_cups`, `mill_limbs`, `mill_feet`, `mill_cubes`,
`mill_sold`, `mill_seams`) and at its desks and counters (`mill_door`, `mill_map`, `mill_keeper`, `mill_scales`, `mill_levers`, `mill_shelves`, `mill_wall`, `mill_follow`, `mill_keys`, `mill_pads`, `mill_odd`), and in its cage (`house_cage`); and about the
towns, to everything that [runs on somebody's head](systems/machines-with-heads.md) (`attended`, `attended_far`, `attended_by`, `attended_day`, `attended_cost`, `attended_album`).
Everything that asks a language model can be tried without one: `tools/stand_in.py`, see [the language model](systems/language-model.md); and [somebody whose mind it is](systems/true-minds.md) as well (`drill=minds,eyes`, and `drill=minds_album` in a window). What becomes of somebody who is hurt can be looked at with `drill=wounds_album out=/tmp/album`, in a window as well: an eye, an arm, a leg, current, fire (`some=eye,arm` for only those).

## Budgets

| | Average | Worst, now and then |
|---|---|---|
| A step of the simulation (there are 20 a second, on its own thread) | under 1 ms | 30 ms |
| Everything the main thread does for the simulation in a frame | under 2 ms | 6 ms |

F7 shows both, chore by chore. The main thread never waits: calls made every frame use `try_lock` and do
without if the simulation is busy.

```bash
godot --headless --path godot -- play bench=8 seed=5 culture=0
```

stands in a town, looks round, walks and flies, and says how long pictures took and what the time went on. Do it before and after
anything that is drawn or that runs every frame: [what a picture costs](systems/speed.md).

## Pictures

```bash
tools/shot.sh out.png 1600x900 -- mode=strip set=despair      # a gesture, nine moments of it
tools/shot.sh out.png 1600x900 -- mode=moods                  # faces
tools/shot.sh out.png 1600x900 -- mode=dresses how=run        # skirts, or walk, sit, low, lively, stand
tools/shot.sh out.png 1000x600 -- mode=blaze what=shock t=0.02,0.1,0.4 cols=3   # what weapons do, at several moments (`studio_blaze.gd`)
tools/shot.sh out.png 1600x900 -- mode=cards class=rifle,sword  # the cards of weapons, and what they look like in a slot
tools/shot.sh out.png 1600x900 -- mode=hud class=shotgun aim charge=0.6 jam lying=pistol  # the screen of somebody armed
tools/shot.sh out.png 1600x900 -- mode=watch                  # the watch of nine peoples, and whoever puts out fires
tools/shot.sh out.png 1600x900 -- mode=parts class=all            # pieces of androids; icons, lying, held and shelf are more (`studio_parts.gd`)
tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 near=1 screen=meet
tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 bear=nandroid:0  # somebody between one's own hands
tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 hour=3 lot=library back=-5 live work=  # one of them at its work (`studio_work.gd`)
SHOT_FPS=20 tools/shot.sh out.png 960x540 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3  # down in a scrap works (`studio_tour.gd`)
```

The last four start a world, and the first of those walks up to somebody and opens a screen. Other things they know: `hour=22`,
`lot=tavern back=9`, `bench=baker's_oven back=9` (one is carried into the nearest house first), `collar=1`, `capsules=4`, `creative=1`, `cell=stone`, `crouch=1`, `give=rope:3,pistol` (into the
bag), `arm=rifle:cinderlock:3:7` (a weapon in the bag, by its sort, maker, grade and number), `lay=8` (as many of all sorts
on the ground), `slot=2` (the third on the belt: they are counted from nought), `tweak=relief:0,wanted:60,coins:120` (how one is),
`log=1` (a line of every sort at the left), `wait=4` (let it live for so many seconds), `press=alt` (hold a key down while the
picture is taken), `bare=1` (nothing of the interface), `view=2` (see less, and be ready sooner).
`views=3892,150,19330>3892,80,19154@10;…` walks round a world with the camera: from where, at what, and at what hour, as many as one likes, each saved beside `shot` with its number (`where` says what is where).
`size=14000 crowd=0.5 shape=isles with_pace=2` and the like say what sort of world it is to be, here and in the drill, and `before=1` that it is to be one from before one could [choose](systems/new-worlds.md).
`tour=bag,map:zoom~22,meet:press~do_trade,person:tab~2,admin:tool~house` photographs many windows in one go, and presses
things in them. `album=` and the name of a file does the same for androids and pieces of them, a line of it to a picture: its name, and then
`bear= heads= pieces= droids= goods= shelve= look= talk= hour=` (the head of `godot/scripts/studio_parts.gd`); each is saved beside `shot`.
Do it at 1280x720 as well as 1600x900, and once on a square page. They are all in `_photograph` in
`godot/scripts/game.gd`: add your own beside them. It takes some 25 seconds without a graphics card and says where they
went. Wait with `_linger(seconds)`, not by counting frames, and leave the engine's frames running: one that draws none
never gets back the memory it uploads with, and then everything takes ten times as long.

## An exact player

```bash
godot --headless --path godot -- play drill seed=5 culture=0
```

presses the real keys in order and looks at what came of each: every window by its key, and the keys in the consoles; the
bag put in order, and eaten from; everything there is, in creative mode, page by page, taken, dragged, put on and given back; Save game; the collar on, away down the street, hauled, let go, picked up, off; into a
capsule and out; up in the air and down; the talk window and its memory, and a line said aloud; furniture stood up, drunk
from, broken and sat in; a wardrobe beaten to pieces, a panel taken off its wall and hung up again; a cart or a bicycle ridden; the switches in F6 and in the settings; the face over the left
console, which must not move when one ducks; every window and every page of it; books, boards, letters and whatever hangs on
walls; a town by day and by night, its quarters, its shops and what one has on in it; a city that is on nobody's map; weather
coming and going; a pistol; the Shock Stick, and a rifle aimed,
fired, loaded, thrown down, looked at where it lies and fetched back; the gunsmith's bench; every spark that weapons can
throw, and what that costs; somebody shot in the eye, and an arm and a leg that come off and lie there; an android taken to pieces and put together, a head carried about, a factory, a showroom and the shop over a scrap works; a cell; the map and everything on
it, and journeys, in company; and the world put away, opened again and compared. An error in a script counts as a failure
too. It takes some minutes and ends with `drilled: 0 failed`. With `drill=map,jar` it does only those parts of it, with
`tell` it says how long each took, with `patience=900` it gives a machine that is busy with something else more time, and if
it gets stuck, it says where. Run it for all nine peoples (`culture=0` to `8`): their streets differ, and that is where
things break. **When you add something the player does, add a line for it in `godot/scripts/drill.gd`** (what there is to try
about weapons is in `godot/scripts/drill_arms.gd`, about the page with everything there is in `godot/scripts/drill_plenty.gd`, about androids in `godot/scripts/drill_droids.gd` and `godot/scripts/drill_palms.gd`, about scrap works in `godot/scripts/drill_mill.gd`, `godot/scripts/drill_desks.gd` and
`godot/scripts/drill_house.gd`, about machines with heads in `godot/scripts/drill_attended.gd`, about True LLM Mode and looking out of somebody's eyes in `godot/scripts/drill_minds.gd`, about people who are hurt in `godot/scripts/drill_wounds.gd`), and spoil what you have added once, to see that the line notices.

The pointer cannot be seen without a screen. To have that looked at as well:

```bash
xvfb-run -a godot --display-driver x11 --rendering-driver dummy --audio-driver Dummy --path godot -- play drill
```

## A clumsy player

```bash
godot --headless --path godot -- play soak=200 seed=5
```

presses everything at random for 200 seconds, and saves, leaves and comes back once a minute. It puts people
on chains and in capsules, walls them in, throws the gardener's switches, gives them a model for a mind and takes it away again, and looks out of their eyes while they are carried off or die. It should end without an error
in the output, and every line after *going back in* should say `same` (now and then the bag holds one thing more: it lay
at the player's feet, and the world goes on while it is written down). Run it for three peoples after changing
anything the player can touch, and teach it (`godot/scripts/soak.gd`) to use what you have added.

## The library in the repository

`godot/bin/` holds release builds for Linux and Windows. Build with `tools/build.sh`, which puts them there.
Do not commit a debug build; it is ten times the size.
