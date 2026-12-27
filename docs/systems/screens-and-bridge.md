# Screens, keys, sounds, and the bridge to the engine

## The bridge

**Code:** `rust/crates/bloom_godot/src/`:

| File | Does |
|---|---|
| `bloom_godot/src/lib.rs`, `world.rs` | `BloomWorld`: making, opening and running a world; the frame |
| `sim.rs` | the simulation's thread, and the snapshot it leaves (`Out`) |
| `play.rs` | the player: feet, eyes, hands, arms, conversation |
| `powers.rs` | creative mode, capsules, the collar, the switches, hugs and thoughts |
| `dash.rs` | what the instruments at the edges go by: where one is and what one is there, the weather's picture, whose faces can be seen, the small map; the bag put in order; travelling |
| `gard.rs`, `lid.rs` | F6 and F7; and the roofs, taken off for F6 |
| `ask.rs`, `mind.rs` | everything screens ask; the board, the handset, the language model's page |
| `cast.rs`, `rig.rs` | people on screen |
| `iron.rs`, `herd.rs`, `marks.rs` | chains; animals and machines; smoke and signs |
| `terrain.rs`, `sky.rs` | the land and what is over it |
| `art.rs`, `conv.rs`, `kept.rs` | pictures and sounds for scripts; conversions; shared materials |

A frame: `BloomWorld::frame` streams terrain, drives the sky, takes the newest `Out`, moves the cast between the last two
snapshots, and hands `Event`s to `happenings()`. `godot/scripts/fx.gd` and `godot/scripts/sounds.gd` turn those into what
is seen and heard; what is written comes from [tidings](tidings.md).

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
`Event::Sound { name, at, loud }`; in a script `game.sound("tick", 0.4)` or `game.ears.at("chain", where, 0.6)`.

## Do not

* keep game state in a script. If it matters tomorrow, it lives in the core and is saved.
* call `Input` for something in Settings by its key. Use the action's name; people rebind.
* write a key into a text. `Prefs.hint` knows what it is now.
