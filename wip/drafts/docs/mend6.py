D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)

sub('systems/machines-that-move.md',[
("""doing things `rust/crates/bloom_mill/src/phrases.rs`. What presses make of somebody: `rust/crates/bloom_mill/src/squash.rs`. Ways
that things travel on: `rust/crates/bloom_mill/src/track.rs`, `rust/crates/bloom_mill/src/line.rs`. One file for each machine in
`rust/crates/bloom_mill/src/station`, and the table of them in `rust/crates/bloom_mill/src/station/mod.rs`.
**Drawn by:** `rust/crates/bloom_godot/src/mill.rs` (all of them, from one sheet of numbers), `rust/crates/bloom_godot/src/mill_show.rs`
(one by itself, for the studio).
**Seen without the game:** `mill one undoer out.png`, see below.""",
"""doing things `rust/crates/bloom_mill/src/phrases.rs`. What presses make of somebody: `rust/crates/bloom_mill/src/squash.rs`, and what
they are afterwards, `rust/crates/bloom_mill/src/bale.rs`. Ways that things travel on: `rust/crates/bloom_mill/src/track.rs`,
`rust/crates/bloom_mill/src/line.rs`. One file for each machine in `rust/crates/bloom_mill/src/station`, and the table of them in
`rust/crates/bloom_mill/src/station/mod.rs`.
**Drawn by:** `rust/crates/bloom_godot/src/mill.rs` (all of them, from one sheet of numbers), `rust/crates/bloom_godot/src/mill_show.rs`
(one by itself, for the studio).
**Seen in the game:** nearly all of them in the [scrap works](scrap-works.md), and those that [run on somebody's head](machines-with-heads.md) in the streets and
houses of Meridian and Kurogane.
**Seen without the game:** `mill one undoer out.png`, see below."""),
("""## Coming and going
""","""They are as good or as bad as the real one is: a grade, a class, how frightened, how awake. How a machine holds somebody becomes a pose in `anim/grasp.rs` and `anim/held.rs`
of the core ([in the hold of a machine](animation.md#in-the-hold-of-a-machine)).

## With nobody in it

Idle hands are as much to write as busy ones. What a machine does with nothing to do is a small score as well, a new one each time, one after the other for as long as there is current
(`rust/crates/bloom_mill/src/station/idle.rs`), and it goes over from there into a job and back again by itself. Whoever stands nearest is a part of the machine, called `you`, wherever they go, so that any hand can point there.

What is heard follows from the same two things: a score says what is heard at which moment, and whatever goes without saying, an arm that moves, steam that hisses, iron that runs, is found out from
how everything stands (`rust/crates/bloom_mill/src/heard.rs`).

## Coming and going
"""),
("""Heads come on a chain of cups and are taken round by the **robin**
(`rust/crates/bloom_mill/src/station/robin.rs`), a table with three places: one comes, one is worked on, one goes.""",
"""Where something stands open behind the rail, jaws or rolls, a carriage takes them on over it
(`rust/crates/bloom_mill/src/station/over.rs`). Heads come on a chain of cups and are taken round by the **robin**
(`rust/crates/bloom_mill/src/station/robin.rs`), a table with three places: one comes, one is worked on, one goes. What the great ones at the bottom have in common, metal that
runs and cranes that let down a load, is in `rust/crates/bloom_mill/src/station/foundry.rs`; and what holds a head wherever one has been built in, in `rust/crates/bloom_mill/src/station/throat.rs`."""),
("""## Looking at them

The crate compiles in seconds, and draws pictures by itself""",
"""## A whole house of them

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

The crate compiles in a minute or two, and in seconds after that, and draws pictures by itself"""),
("""$ target/quick/examples/mill film undoer out.mp4 from=0 to=20
$ target/quick/examples/mill check undoer
```
""","""$ target/quick/examples/mill film undoer out.mp4 from=0 to=20
$ target/quick/examples/mill all sheet.png
$ target/quick/examples/mill check undoer
$ target/quick/examples/works 1 0
$ target/quick/examples/lengths till sale
```

`works` runs a house for so many days with nobody in it and says what has become of everything, `busy` how much of the time each station is at work and why it is not when it is not, `lengths` how long each thing takes, `quick` what a
machine costs a picture; `air`, `lights` and `sheet` draw what flies, the lamps, and every stuff there is. Each says at its head what it can be told.
"""),
("""1. A file in `rust/crates/bloom_mill/src/station` with `pub const MAKE`, `LINES` and four functions: `build`, `habit`, `score`, and whatever
   they share.""","""1. A file in `rust/crates/bloom_mill/src/station` with `pub const MAKE`, `LINES` and three functions, `build`, `habit` and `score`, and whatever
   they share."""),
("""4. `mill check` until nothing is wrong; then look at it, from where somebody would stand, in the dark.""",
"""4. `mill check` until nothing is wrong; then look at it, from where somebody would stand, in the dark.
5. Where it is to stand and who goes there: [the scrap works](scrap-works.md), *A station*; or [machines with heads](machines-with-heads.md), *Another machine*."""),
("""`cargo test --profile quick -p bloom_mill`: nothing is wrong with any station, a machine has the same bones with and without its skin,
nothing goes through the walls of a press.""",
"""`cargo test --profile quick -p bloom_mill`, half a minute once it is built: nothing is wrong with any station, a machine has the same bones with and without its skin,
nothing goes through the walls of a press; everything gets everywhere in either plan, a day in one piece is a day in steps, nobody is lost and nothing is gained, and nothing lies before a machine for ever.
`rust/crates/bloom_mill/tests/twin.rs` holds the shader that bends somebody between two walls to the function that does the same (`godot/shaders/pressed.gdshaderinc`)."""),
])

sub('TESTING.md',[
("""About 340 tests; ten or fifteen minutes on four cores. They need no engine. Name a part to run only that:""",
"""Some twelve hundred tests; allow an hour for them on four cores, and two gigabytes for the world that most of them stand in. They need no engine. Name a part to run only that:"""),
("""at a time.

The rule for a new system:""","""at a time. What moves in a scrap works has a crate of its own with a hundred tests, and those take half a minute:
`cargo test --profile quick -p bloom_mill`.

The rule for a new system:"""),
("""### Looking at places
""","""### Looking at machines

`mill`, in the crate of the machines, draws any of them at any moment of whatever it does, with somebody in it, and says what is wrong with it: [machines that move](systems/machines-that-move.md). Nothing has to be started for that.
What is heard of them: `hear` as above, with names that begin with `arm.mill.`.

### Looking at places
"""),
("""`air`, `map`, `arrivals`, `afar`, `gun`, `bench`, `arms`, `blaze`, `droids`, `heads`, `works`, `workbench`, `palms`, `limbs`, `pegs`, `heads_up`, `cell`, `keep`).
""","""`air`, `map`, `arrivals`, `afar`, `gun`, `bench`, `arms`, `blaze`, `droids`, `heads`, `works`, `workbench`, `palms`, `limbs`, `pegs`, `heads_up`, `cell`, `keep`).
Three sets of it are only gone through if one asks for them, with `culture=2` or `3`, for each is a day out: down in a [scrap works](systems/scrap-works.md) with one's bare hands (`mill_line`, `mill_cups`, `mill_limbs`, `mill_feet`, `mill_cubes`,
`mill_sold`, `mill_seams`) and at its desks and counters (`mill_door`, `mill_map`, `mill_keeper`, `mill_scales`, `mill_levers`, `mill_shelves`, `mill_wall`, `mill_follow`, `mill_keys`, `mill_pads`, `mill_odd`), and in its cage (`house_cage`); and about the
towns, to everything that [runs on somebody's head](systems/machines-with-heads.md) (`attended`, `attended_far`, `attended_by`, `attended_day`, `attended_cost`, `attended_album`).
"""),
("""tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 hour=3 lot=library back=-5 live work=  # one of them at its work (`studio_work.gd`)
```

The last three start a world,""","""tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 hour=3 lot=library back=-5 live work=  # one of them at its work (`studio_work.gd`)
SHOT_FPS=20 tools/shot.sh out.png 960x540 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 hour=14 tour at=undoer.a t=0,5,10 cols=3  # down in a scrap works (`studio_tour.gd`)
```

The last four start a world,"""),
("""and the first of those walks up to somebody and opens a screen.""","""and the first of those walks up to somebody and opens a screen."""),
("""throw, and what that costs; an android taken to pieces and put together, a head carried about, a works, a showroom and a yard; a cell; the map and everything on""",
"""throw, and what that costs; an android taken to pieces and put together, a head carried about, a factory, a showroom and the shop over a scrap works; a cell; the map and everything on"""),
("""is in `godot/scripts/drill_arms.gd`, and about androids in `godot/scripts/drill_droids.gd`), and spoil""",
"""is in `godot/scripts/drill_arms.gd`, about androids in `godot/scripts/drill_droids.gd` and `godot/scripts/drill_palms.gd`, about scrap works in `godot/scripts/drill_mill.gd`, `godot/scripts/drill_desks.gd` and
`godot/scripts/drill_house.gd`, about machines with heads in `godot/scripts/drill_attended.gd`), and spoil"""),
])
