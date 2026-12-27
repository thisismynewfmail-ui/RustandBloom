# How the interface looks

**Code:** metal, `world/plate.rs`; pictograms, `world/glyph.rs`; the map's glass, `world/chart.rs`; their way to
Godot, `bloom_godot/src/art.rs`. Colours, letters and brushes, `godot/scripts/ui/ui.gd`; the kit every window is built from,
`godot/scripts/ui/screen.gd`; what is always there, `godot/scripts/ui/hud.gd` and `godot/scripts/ui/canister.gd`.
**Seen in the game:** everywhere. What a window *does*, and how one is opened, is on
[screens and the bridge](screens-and-bridge.md).

## The idea

It is the front of a machine. **Metal** is what one presses, and what holds the rest together. **Black glass** is what
one reads. Light on the glass means something:

| | |
|---|---|
| green (`GLOW`, `TEXT`, `DIM`, `FAINT`) | how things are; the brighter, the more it matters |
| amber (`AMBER`) | money, and the one key that does what the window is for |
| red (`RED`, `WINE`) | trouble, and anything hostile |
| pale blue (`ICE`) | what is under the pointer; slow facts, such as how well something is known |
| rose (`ROSE`) | fondness, and spring |
| grey, white, green, blue, violet, orange | how good a weapon is, from makeshift to storied, and nothing else: `GRADE_HUE` in `bloom_arms/src/piece.rs`, sent along as `tone` |

Nothing is a picture that has been drawn once and is stretched to fit. `UI.tune` finds out how many pixels of the
screen go to one unit of the page (`UI.k`), and every plate, frame and pictogram is worked out in Rust for exactly the
size it will be seen at, once, and kept. That is why edges are as sharp at 1280 by 720 as they are at 4K.

## The page

A page is **at least** 1600 by 900 units, whatever the screen: wider on a wide one, taller on a square one. Place things
from `size`, not from those numbers. The dial, the body, the belt and the compass hold on to their own corners and edges.

A line one unit wide may fall between two pixels and vanish. `UI.hair`, `UI.frame`, `UI.card` and `UI.brackets` see to
that; `draw_rect` does not.

## Letters

`UI.text(self, at, "words", 16, UI.TEXT, "text", align, wide)`. The kind of letter says what sort of thing it is:

| | |
|---|---|
| `text`, `bold` | anything to be read |
| `label` | names of things, keys, numbers |
| `head` | titles, on metal |
| `mono` | what a machine says, and what one types into it |

With `wide`, what does not fit ends in dots. `lit` shines a little; `over` is for words laid on the world itself, where
anything may be behind them; `emboss` is for letters on metal; `flow` cuts a text into lines.

## Metal

`UI.plate(self, "gkey", rect)` lays one down. The families (`KINDS`):

| | |
|---|---|
| `gkey`, `akey`, `rkey` | keys that shine: green, amber, red |
| `mkey`, `lkey` | a dark metal key; a light one, for knobs and for shutting a window |
| `tab` | the pages of a window |
| `window`, `help`, `slab`, `tube` | frames; `UI.window` and `UI.popup` put them together |
| `dial`, `scope`, `tray`, `strip`, `belt` | the parts of what is always there |
| `bar`, `bar_green`..., `lamp`... | a gauge and what fills it; the light in the side of a window |
| `stud`, `well`, `inset`, `cap` | a slot that is not to be had; hollows; the grip of a scroll bar |

`gkey_hot` is the same thing under the pointer, `gkey_on` when it is chosen, `gkey_off` when it is dead.

## Pictograms

`UI.icon(self, middle, "coin", 24)` shows one flat, `UI.beacon` shining, `UI.stamp` milled out of metal. They are lines
of text in `SHAPES`: outlines, strokes, boxes and rings on a field of 100 by 100, each laid on or cut out (`-`). However it
was drawn, each is measured (`lies`), moved to the middle and brought to one size, so that all of them look equally large.
A name nobody has drawn shows as a crossed box, and the engine's log says which.

Pictures of *things* are not pictograms. They are taken of the thing's own shape, by `icon` in `world/things.rs`, and lie
in a slot on a faint light (`UI.stack`).

## Weapons

Whatever a screen shows comes to it as a dictionary from `stack_dict` in `bloom_godot/src/play.rs`. A weapon's has a `tone`
and a `look`: the number by which its card and its pictures are asked for. So a weapon is shown the same way wherever it
turns up, and a new screen has to do nothing for it but draw slots with `UI.stack` and set `_card` for whatever is under the
pointer.

* `UI.arm_card` draws the card and says how tall it is; `UI.arm_tip` puts it beside the pointer. Given another weapon it
  holds the one against the other: a mark on every bar, green where this one is better and red where it is worse.
* `UI.arm_picture`, and `UI.stack` for small ones. Pictures are drawn on a thread (`cards.rs`) and take a moment. Until one is
  there `BloomWorld::arm_picture` has nothing to give, and the pictogram for that sort of weapon stands in its place.
* What one makes of a weapon (`mind` on the card) is worked out by `Person::know`: it changes while one learns.

## Windows

`sheet(rect, "Title", "icon")` draws one, with its title reading up the right side, a key above it that shuts it and a lamp
below, and returns the glass one may draw on. `pane` is the same for one of several on a page. The kit on that glass:

`button` (`tone` green, amber, red or metal; `on`, `off`, `icon`, `left`, `tip`), `knob`, `tabs`, `slider`, `toggle`,
`field`, `rows` (a list that scrolls), `pager` (keys in the window's side that turn it), `choice` (a line of a list to choose
from), `grid` (a bag), `meters`, `para`, `nothing` (what an empty list shows). From the brushes: `UI.card`, `UI.row`,
`UI.heading`, `UI.bar`, `UI.slot`, `UI.prompt`.

`slant(transform)` tilts whatever is drawn after it, and what can be pressed in it: the title page is one window, slanted.

## Always there

The layout is a decision of the game's owner. Needs round the dial on the left, the time beside it, the belt in the middle,
the body on the right, compass above, messages at the upper right: change how they look and not where they are.

* **The portrait** is not a camera on the player. A double of them stands in a world of its own (`studio` in
  `godot/scripts/player.gd`), always upright, with the same face, clothes, wounds and feelings, and turns its eyes when the
  player turns. Crouching, crawling or lying down does not move it.
* **What is looked at** gets corners round it. `Stage::extent` in `life/hands.rs` says how large it is, and `corners` where
  the ends of something long are that lies askew. Names, corners and keys are out of the way while a weapon is raised.
* **The weapon in the hand** stands beside the belt, with what is in it and what there is to put in it (`_gun`). The crosshair
  goes by its kind (`_reticle`) and is as wide as its shots may stray; heat climbs on the left of it, a charge on the right.
* **Speech bubbles** can be turned off: Settings, *Play* (`bubbles` in `godot/scripts/prefs.gd`).

## The map

`chart::draw` works the chart out afresh for whatever is looked at, for every pixel of the glass, and is as fine over one
street as over the continent. `BloomWorld::map_chart` calls it on a thread; `town_plan` gives the houses. The names, plates
and legend are laid over it by `godot/scripts/ui/map.gd`, which keeps them from covering one another.

## Adding to it

**A pictogram.**

1. A line at the right place in `SHAPES` in `world/glyph.rs`. The language is explained at the top of that file.
2. `cargo test -p bloom_core glyph`: it has to be its own, neither faint nor a blot.
3. `cargo run --release --example glyphs -- out.ppm` shows all of them, flat and milled. It should read at 16 pixels.

**A plate.**

1. An arm in `sheets` in `world/plate.rs`: a stack of outlines, each with its two tones and how it is bevelled. Light comes
   from the upper left; nothing needs to say so.
2. Its name in `KINDS`; if it can be pressed, how it looks under the pointer as well: the same name with `hot` after it.
3. `cargo run --release --example looks -- out.ppm`.

**A window.** The recipe on [screens](screens-and-bridge.md). Give it one amber key at most, the one it is there for.
Look at it at 1280 by 720 and on a wide screen, empty and full.

**Another people.** A crest: `crest` and its number, in `SHAPES`.

## Do not

* bring in a picture file for the interface. It would have one size, one light and one colour.
* invent a colour for one window. If it means something new, it is a line in `godot/scripts/ui/ui.gd`, with a word on what.
* write on metal in green or on glass in silver.
* ask `BloomArt` for a plate whose size changes every frame: each size is made and kept. Give `UI.plate` a `cast`, the size
  it is made at, and let the change stretch it for a moment.

## Tests

`cargo test -p bloom_core plate glyph chart`. Then look:

```bash
tools/shot.sh out.png 1280x720 res://scenes/main.tscn -- shot=out.png play seed=5 near=0 tour=bag,meet,map,settings,market
```

saves a picture of each window beside `out.png`.
