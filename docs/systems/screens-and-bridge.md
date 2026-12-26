# Screens, keys, sounds, and the bridge to the engine

## The bridge

**Code:** `rust/crates/bloom_godot/src/`:

| File | Does |
|---|---|
| `bloom_godot/src/lib.rs`, `world.rs` | `BloomWorld`: making, opening and running a world; the frame |
| `sim.rs` | the simulation's thread, and the snapshot it leaves (`Out`) |
| `play.rs` | the player: feet, eyes, hands, arms, conversation |
| `powers.rs` | creative mode, capsules, the collar, the switches, hugs and thoughts |
| `gard.rs` | F6 and F7 |
| `ask.rs`, `mind.rs` | everything screens ask; the board, the handset, the language model's page |
| `cast.rs`, `rig.rs` | people on screen |
| `iron.rs`, `herd.rs`, `marks.rs` | chains; animals and machines; smoke and signs |
| `terrain.rs`, `sky.rs` | the land and what is over it |
| `art.rs`, `conv.rs`, `kept.rs` | pictures and sounds for scripts; conversions; shared materials |

A frame: `BloomWorld::frame` streams terrain, drives the sky, takes the newest `Out`, moves the cast between the last two
snapshots, and hands `Event`s to `happenings()`. `godot/scripts/fx.gd` and `godot/scripts/sounds.gd` turn those into what is
seen and heard.

To add something for scripts to call: a `#[func]` in the file it belongs to (a new `impl` block in a new file needs
`#[godot_api(secondary)]`). For something asked once, `self.stage(|st| ..)`. For something asked every frame,
`sim.stage.try_lock()`, and do without if it is busy. Arguments cannot be tuples. Only the main thread may touch the engine.

## Screens

**Code:** `godot/scripts/ui/screen.gd` (the kit), `godot/scripts/ui/ui.gd` (enamel and rust), `godot/scripts/ui/brass.gd` (the
talk window's brass), `godot/scripts/game.gd` (which screen is open).

A screen paints itself every frame and says, while painting, what can be pressed:

```gdscript
extends Screen

func begin(o: Dictionary) -> void:
	stops = true            # the world stands still

func paint() -> void:
	var r := sheet(Rect2(400, 200, 800, 500), "Letters", "letter")
	button("send", Rect2(r.position, Vector2(140, 36)), "Send", _send, {"icon": "pen"})
```

`begin(o)` gets whatever opened it; `finish()` is called once at the end; `key(e)` returns true to swallow a key. The kit has
`button`, `knob`, `slider`, `toggle`, `field`, `rows` (a scrolling list), `grid` (a bag), `para`, `meters`, `hot` (anything
pressable) and `warm` (0 to 1, for how long the mouse has been on it). Set `keeps_dials` to leave the two round dials in the
corners. Then its name in `SCREENS`, and in `KEYS` if a key opens it.

The heads-up display is `godot/scripts/ui/hud.gd`; the jar, `godot/scripts/ui/canister.gd`. Nothing is written under the crosshair for a
block; a brass ring says it can be used.

## Sounds

**Code:** `sound.rs` makes them from noise, springs and air; `crew.rs` is the threads. In the simulation push
`Event::Sound { name, at, loud }`; in a script `game.sound("tick", 0.4)` or `game.ears.at("chain", where, 0.6)`.

## Do not

* keep game state in a script. If it matters tomorrow, it lives in the core and is saved.
* call `Input` for something in Settings by its key. Use the action's name; people rebind.
