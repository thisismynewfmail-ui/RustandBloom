# Screens, keys, sounds, and the bridge to the engine

## The bridge

**Code:** `rust/crates/bloom_godot/src/`:

| File | Does |
|---|---|
| `bloom_godot/src/lib.rs`, `world.rs` | `BloomWorld`: making, opening and running a world; the frame |
| `sim.rs` | the simulation's thread, and the snapshot it leaves (`Out`) |
| `play.rs` | the player: feet, eyes, hands, arms, conversation |
| `powers.rs` | creative mode, capsules, the collar, the switches, hugs and thoughts |
| `plenty.rs` | everything there is, on the page the bag has in creative mode: [what lies there, and having it](creative-and-switches.md) |
| `dash.rs` | what the instruments at the edges go by: where one is and what one is there, the weather's picture, whose faces can be seen, the small map; the bag put in order; travelling |
| `gard.rs`, `lid.rs` | F6 and F7; and the roofs, taken off for F6 |
| `ask.rs`, `mind.rs` | everything screens ask; the board, the handset, the language model's page |
| `agents.rs` | True LLM Mode, and looking out of somebody's eyes: the switch, where those eyes are in this picture, and what stands on the glass before them: [whose mind is a model's](true-minds.md) |
| `cast.rs`, `rig.rs` | people on screen |
| `strewn.rs` | what has come off one of them, as it falls and where it lies: [health and fighting](health-and-fighting.md) |
| `parts.rs`, `palms.rs` | pieces of androids, wherever they lie, hang or are carried; and whoever is between the player's own hands: [androids on the screen](androids-on-screen.md) |
| `iron.rs`, `herd.rs`, `marks.rs` | chains; animals and machines; smoke and signs |
| `blaze.rs` | what weapons throw about: every spark, spent case, puff of smoke and bolt of current, and the marks on walls, in pools of a fixed size. `godot/scripts/blaze_mixes.gd` says what each shot and blow is mixed from, `godot/scripts/blaze.gd` which of them and where |
| `terrain.rs`, `sky.rs` | the land and what is over it |
| `racks.rs` | the weapons that stand in racks, lie under glass, or in the black glass of a crater: those that are really there |
| `art.rs`, `conv.rs`, `kept.rs` | pictures and sounds for scripts; conversions; shared materials |
| `trigger.rs`, `arms.rs` | the player's finger on a weapon; a weapon in the scene, in anybody's hands |
| `cards.rs` | weapons on the page: what a card says of one, its picture, what the screen shows of the one in the hand, the weapons of F6 |
| `droids.rs`, `another.rs` | androids on the page: one from head to foot, parts and their pictures, what a factory and a showroom have to say, the androids of F6; somebody made a second time: [the windows about androids](androids-windows.md) |
| `works.rs`, `works_ways.rs`, `works_goods.rs`, `works_many.rs`, `works_hand.rs`, `works_cage.rs` | the scrap works one stands in or before: every machine and whoever it has hold of, everything under way, what lies about, many of a kind as one, one's own hands and feet there, the cage: [the scrap works](scrap-works.md) |
| `works_pages.rs` | what the pages about a scrap works ask |
| `mill.rs`, `milled.rs`, `pressed.rs` | machines, all from one sheet of numbers; whomever one has hold of; and whoever is between its walls: [machines that move](machines-that-move.md) |
| `mill_air.rs`, `mill_lamps.rs`, `mill_growth.rs`, `mill_ear.rs` | fire, sparks and smoke of the works; its lamps; what has grown in it; what is heard of it |
| `heads.rs` | whatever runs on somebody's head, in the street and in the houses: [machines with heads](machines-with-heads.md) |
| `great.rs`, `great_stroke.rs`, `great_shade.rs` | the great houses of the two capitals: what is known of one, how its walls move, and its great lamp: [the great works](great-works.md) |
| `mill_show.rs`, `mill_hall.rs`, `works_trial.rs` | for looking at them: a machine by itself, a great hall with everything in it, a whole works in a meadow |

A frame: `BloomWorld::frame` streams terrain, drives the sky, takes the newest `Out`, moves the cast between the last two
snapshots, and hands `Event`s to `happenings()`. `godot/scripts/fx.gd` and `godot/scripts/sounds.gd` turn those into what
is seen and heard; what is written comes from [tidings](tidings.md). Only the newest few hundred events are kept. Changed blocks are not
among them, since nothing else would ever have them drawn: `Out::ground` has every column that is to be lit again, and has it once.

To add something for scripts to call: a `#[func]` in the file it belongs to (a new `impl` block in a new file needs
`#[godot_api(secondary)]`). For something asked once, `self.stage(|st| ..)`. For something asked every frame,
`sim.stage.try_lock()`, and do without if it is busy. For something that takes longer than a moment, a thread from
`crew::run` and a second function to fetch it with, as `mini_draw` and `mini_drawn` are. Arguments cannot be tuples. Only
the main thread may touch the engine.

## Screens

**Code:** `godot/scripts/ui/screen.gd` (the kit), `godot/scripts/ui/ui.gd` (what it is painted with),
`godot/scripts/game.gd` (which screen is open). How it looks, and everything the kit has to offer:
[the interface](interface.md).

A screen paints itself every frame and says, while painting, what can be pressed:

```gdscript
extends Screen

func begin(o: Dictionary) -> void:
	keeps = "desk"          # the consoles and the belt stay; leave it out and they go

func paint() -> void:
	var glass := sheet(middle(800, 500), "Letters", "letter")
	button("send", Rect2(glass.position, Vector2(140, 36)), "Send", _send, {"icon": "pen", "tone": "amber"})
```

`begin(o)` gets whatever opened it; `finish()` is called once at the end; `key(e)` returns true to swallow a key. Anything
can be made pressable with `hot`, and `warm` says (0 to 1) how long the mouse has been on it. What a screen may say about
itself, in `begin`:

| | |
|---|---|
| `stops` | the world stands still while it is open. The player does too; `Player.nudge` moves them anyway (the talk window takes half a step back with it when somebody is nose to nose with one) |
| `keeps` | what stays of the page beside it, and can be pressed: [the interface](interface.md) |
| `frees` | does it want the pointer? Yes, if it says nothing |
| `moves` | does it move things about? Then the belt is a rack like any other |

To have it opened: its name and file in `SCREENS` in `godot/scripts/game.gd`, and then `game.open("name", {...})` from
wherever it belongs. If a key opens it, the key in `COMMANDS` in `godot/scripts/prefs.gd` and a line in `KEYS` in
`godot/scripts/game.gd`; the same key shuts it again. Escape shuts whatever is on top, and what lay under it comes back. A
screen opened by another one waits for it (`under`); `game.shut_all()` clears the lot.

Last, put it in the lists that `godot/scripts/drill.gd` and `godot/scripts/soak.gd` go through, so that it is opened,
turned over and shut by both players of the [tests](../TESTING.md).

## Keys and the pointer

A key is a line in `COMMANDS`: its name, what the settings call it, and the two keys it starts with. Scripts ask for it by
name (`e.is_action("map")`, `Input.is_action_pressed("jump")`), and show it with `Prefs.hint("map")`. The handbook (F1,
`godot/scripts/ui/help.gd`) lists every line there is by itself, and its texts take keys in braces: `{map}`.

In play the mouse belongs to the eyes. `pointer` (Alt) lends it for as long as it is held, and then the page can be
pressed: `press` and `under` in `godot/scripts/ui/hud.gd`, explained in [the interface](interface.md).

## Sounds

**Code:** `sound.rs` makes them from noise, springs and air; `crew.rs` is the threads. In the simulation push
`Event::Sound { name, at, loud }`; in a script `game.sound("tick", 0.4)` or `game.ears.at("chain", where, 0.6)`. What the air
itself sounds like (wind, rain, sand, crickets, and what calls in each country by day and by night) is `air` in
`bloom_godot/src/ask.rs`, and `_air` in `godot/scripts/sounds.gd` plays it.

**Whoever plays is told how loud to be only while nobody mixes.** The engine keeps that word on a slip of its own, and throws an old one away two pictures after
a new one has been written, whether whoever mixes has finished copying it or not; on a processor that has too much to do that ends the game without a word. So every
`volume_db` of an `AudioStreamPlayer` that may be playing goes through `_so_loud` (or stands between `AudioServer.lock()` and `AudioServer.unlock()`), and every
`AudioStreamPlayer3D` gets `process_physics_priority = Sounds.TURN`: the engine writes the slips of those by itself, in every step of the world, and `Door`, in the
same file, sees to it that they do so one right after the other, behind a shut door.

What machines say, those of the scrap works and those with a head in them, is made in `sound/arms/mill.rs` and played by `godot/scripts/mill_noise.gd`: names begin with
`arm.mill.` (once) or `arm.on.mill.` (until it is told to stop), and it is the machine itself that says what is to be heard of it.

What weapons say, and people they are used on, is made in `sound/arms.rs` and played by `godot/scripts/arms_noise.gd`. Names begin with
`arm.` or `cry.` and go on with small numbers: `arm.shot.1.7.1` is a heavy bullet (1) out of the Cinderlock works (7) through a long
barrel (1); the head of the file lists them all. Every maker has a metal and a manner of its own (`hand`, `manner`), and a test holds
that any two of them are further apart than two shots out of the same barrel. Scripts do not deal in names; they say what happens:

| `game.ears.arms.` | When |
|---|---|
| `shot(weapon, at, own)` | one goes off: `weapon` is what `brief` says of it. Beyond some 30 m one hears less and less of the edge of it and more of what the houses make of it, and later than one sees it |
| `burst(how, at, size)` | something goes off where it has landed |
| `hit(how, block, at, force)`, `flesh(how, at, force)` | it meets a wall, or somebody. A load of shot is one blow, and the plain sound the simulation sends for the same blow is left out |
| `cry(who, how, force, at)` | it hurts. In the pitch of whoever it is (`throat`); children are startled, shortly, and that is all |
| `works(name, weapon, at)` | hands at work: the name of a `Cue` |
| `hum(id, kind, at, level)` | goes on for as long as this is called every frame: `HUMS` has the kinds, `charge` for a shock stick held down. What is in one's own hands, what crackles in somebody else's, and whoever is alight are looked after without it |
| `whizz(from, to)`, `fall(kind, at)` | one goes past one's head; a case comes down |

Nothing of this is made while somebody waits for it. While a world is being made a thread makes what every fight is made of and what every
weapon says when it goes off (`commotion`), a second or two of work and some 25 MB; the rest of a weapon is ordered when one like it is first seen (`kit`).
Until it is there the nearest thing to it is played. A gun has two or three players and no more, however fast it goes.

## What weapons do, made visible

**Code:** `blaze.rs` (what moves and is drawn), `godot/scripts/blaze.gd` (what happens when), `godot/scripts/blaze_mixes.gd` (what it is mixed from),
`godot/scripts/blaze_harm.gd` with `godot/shaders/harm.gdshader` (what the struck player sees).

The simulation says `fired`, `loosed`, `landed`, `arced`, `burst`, `scar`, `strike`, `worked`; the script makes one or two **mixtures** of each. A mixture is
a list of ingredients: so many sparks, chips, cases, puffs, flames or lights, how large, how fast, how wide, how long, in the weapon's colour, in
one of their own or in that of the block. To add one, write it down in `ALL`, and throw it with `_toss(name, where, which way, hue, how hard)`; `_keep`
goes on throwing it, from a point or from a part of somebody. Whatever is thrown bounces, drifts with the wind, is lit by the lamps where it is and goes
back to its pool. The pools do not grow: in a crowd the oldest makes room, and however many shoot, it is a dozen draws and a millisecond or two.

* A colour above one shines. Nothing here is soft or round: cubes, and flat plates with a picture on them of squares.
* What hangs on somebody (flames, frost, arrows, current) follows their limbs: `Cast::limbs` and `Cast::bone`.
* Bodies are tinted by `blaze::wash`, through `NpcRig::wash`: a flash for current, soot, frost, sour patches.
* `Prefs.v["flicker"]` below one half stops everything that goes on and off quickly, on the screen and on bodies. Mind it when you add some.

Look at each of them by itself, and at several moments of it; the same events are made up by hand in `godot/scripts/studio_blaze.gd`:

```bash
tools/shot.sh out.png 1000x600 -- mode=blaze what=shock t=0.02,0.1,0.4,1.2 cols=2 night=1   # prongs stick chain rain woe struck hits scars
tools/shot.sh out.png 1000x600 -- mode=blaze what=own class=rifle maker=union t=0.01,0.05    # flashes powder cases fly beam rail blast fight screen
```

## Do not

* keep game state in a script. If it matters tomorrow, it lives in the core and is saved.
* call `Input` for something in Settings by its key. Use the action's name; people rebind.
* write a key into a text. `Prefs.hint` knows what it is now.
