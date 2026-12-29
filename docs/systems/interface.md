# How the interface looks

**Code:** metal, `world/plate.rs`; painted icons, `world/emblem.rs`; flat pictograms, `world/glyph.rs`; charts and ground
plans, `world/chart.rs`; their way to Godot, `bloom_godot/src/art.rs` and `bloom_godot/src/dash.rs`. Colours, letters and
brushes, `godot/scripts/ui/ui.gd`; the kit every window is built from, `godot/scripts/ui/screen.gd`. What is always there,
`godot/scripts/ui/hud.gd`, with `godot/scripts/ui/notes.gd` (lines), `godot/scripts/ui/mini.gd` (the small map) and
`godot/scripts/ui/canister.gd` (the capsules). A finished window to learn from: `godot/scripts/ui/bag.gd`. What the desks of the [scrap works](scrap-works.md) are
made of, `godot/scripts/ui/works_iron.gd`.
**Seen in the game:** everywhere. What a window *does*, and how one is opened, is on
[screens and the bridge](screens-and-bridge.md); what the player is told, on [tidings](tidings.md).

## The idea

It is the front of a machine. **Metal** is what one presses, and what holds the rest together. **Black and green glass**
is what one reads. Light on the glass means something:

| | |
|---|---|
| green (`GLOW`, `TEXT`, `DIM`, `FAINT`) | how things are; the brighter, the more it matters |
| amber (`AMBER`) | money, what is running low, and the one key that does what the window is for |
| red (`RED`, `WINE`) | trouble, and anything hostile |
| pale blue (`ICE`) | what is under the pointer; slow facts, such as how well something is known |
| blue-green (`CYAN`) | what people say |
| rose (`ROSE`) | fondness, and whoever is being looked at |
| brick, orange, yellow, green, turquoise | how good a part of an android still is, from bare to as it left the works |
| grey, white, green, blue, violet, orange | how good a weapon is, from makeshift to storied, and nothing else: `GRADE_HUE` in `bloom_arms/src/piece.rs`, sent along as `tone` |

No picture files. Every plate, frame and icon is worked out in Rust for exactly the size it will be seen at, once, and
kept. `UI.tune` finds out how many pixels of the screen go to one unit of the page (`UI.k`) and throws the old ones away
when that changes. That is why edges are as sharp at 1280 by 720 as they are at 4K.

## The page

A page is **at least** 1600 by 900 units, whatever the screen: wider on a wide one, taller on a square one. Place things
from `size`, not from those numbers. The consoles, the belt, the compass and the small map hold on to their own corners.

A line one unit wide may fall between two pixels and vanish. `UI.hair`, `UI.frame`, `UI.card` and `UI.brackets` see to
that; `draw_rect` does not. `UI.snap` moves a rectangle so that its edges lie between two pixels.

**One place has metal of its own.** A desk in a scrap works is not one of the player's instruments, it stands there, and has been held by a great many people: enamel, brass and bone in the
municipal house, lacquer and steel in the black one. Levers in their slots, a dial, wheels with figures, the red one, plates of zinc and paper that comes out of a slot are painted in `godot/scripts/ui/works_iron.gd`, and
only the pages of the works use them. What is read there is still read on glass, in the same colours as everywhere.

## What is where

The layout is a decision of the game's owner, down to the unit. Change how a thing looks, and not where it is.

| Where | What | Drawn by |
|---|---|---|
| at the foot, left | the left console: health, blood and breath; the test tube that opens the window above; `?` and MAP; the purse; LIVE, F6 and F4 | `_paint_left`, `_purse`, `_mode` |
| over it | what the body wants: one's portrait, how one does on the whole, six cards (V puts it away) | `_paint_vitals`, `_face`, `_card` |
| over that | small plates for the state one is in, and over them what is being said | `_state`, `Notes.paint_chips`, `Notes.paint_said` |
| upper left | what has just happened, the newest above | `Notes.paint_rows` |
| at the foot, middle | the belt | `_paint_belts`, `_place` |
| at the foot, right | the right console: people, handset, bag; what is in the hand, and what is left in it | `_paint_right`, `_held`, `_reload` |
| above | the hour and the day, the way one faces, the weather | `_paint_roof`, `_dome`, `_paint_tape` |
| under that | what one is looking at, and the keys for it | `_paint_strip` |
| upper right | the small map (B puts it away), and plates under it: the place, what one is called there, what one is by law, a bounty, a tithe | `Mini.paint`, `Mini.plates` |
| right edge | in creative mode only: the capsules | `Canister.paint` |
| in the middle | the crosshair, and corners of light round what can be used | `_paint_middle` |
| out in the world | names over people's heads, and what they say | `_paint_tag`, `_paint_bubble` |

* **The portrait** is not a camera on the player. A double of them stands in a world of its own (`studio` in
  `godot/scripts/player.gd`), always upright, with the same face, clothes, wounds and feelings. Crouching, crawling or
  lying down does not move it. The bag shows the same double.
* **What gets corners** is decided in one place, `framed`: people, animals, furniture, loose things, and blocks that can
  be used. Nothing else goes round those; a plain block gets a thin black box instead (`_mark` in
  `godot/scripts/player.gd`). `Stage::extent` in `life/hands.rs` says how large a thing is, and `corners` where the ends of
  something long are that lies askew.
* **What can be switched off:** names, bubbles, what is said written out, the window over the console, the small map, the
  crosshair. Settings, *Play*; they are `names`, `bubbles`, `subtitles`, `vitals`, `minimap` and `crosshair` in
  `godot/scripts/prefs.gd`.
* A window makes the rest of the page step aside: see `keeps`, below.

## Painted once, and then only when it changes

Every piece of the page is a `Pane` (in `godot/scripts/ui/hud.gd`): a canvas of its own with the function that paints it.
Painting is what costs, so it happens only when there is something new to see. Each frame `_arrange` tells every pane
what stands on it, `keep([...])`, and only if that differs from the last time is it painted again. Moving one, `hang(at)`,
or letting it fade, `fade(a)`, costs next to nothing. All of it together takes well under a millisecond a frame; painted
afresh each time it was more than four.

So whatever a painter reads has to be in the list its pane is kept by, and rounded to what one can see: whole pixels of a
gauge, not eight places after the point. If something on the page will not budge, look there first. What moves all the
time (a shine that runs over the metal, the tape of the compass) lies on a small pane of its own, on top.

## Letters

`UI.text(self, at, "words", 16, UI.TEXT, "text", align, wide)`. The kind of letter says what sort of thing it is:

| | |
|---|---|
| `text`, `bold` | anything to be read |
| `label` | names of things, keys, small numbers |
| `head`, `wide` | large numbers and headings |
| `title` | the names of windows and panels |
| `mono` | what a machine says, what people say, and what one types |

With `wide`, what does not fit ends in dots. `lit` shines a little; `over` is for words laid on the world itself, where
anything may be behind them; `emboss` is for letters on metal; `flow` cuts a text into lines. The typefaces are in
`godot/assets/fonts/`, each with its licence in `LICENCE.txt` there.

## Metal and glass

`UI.plate(self, "gkey", rect)` lays one down. The families (`KINDS` in `world/plate.rs`):

| | |
|---|---|
| `gkey`, `akey`, `rkey` | keys of glass that shine: green, amber, red |
| `mkey`, `lkey`, `ckey` | dark metal keys; light ones, for grips and for shutting a window; the ones set deep in a console |
| `card`, `card_hot`, `card_amber`, `card_red` | a card of glass in a thin frame of light |
| `window`, `signed`, `help`, `panel`, `slab` | frames (`signed` has room for a sign above the title); a piece of metal things are let into |
| `console`, `belt`, `roof`, `lintel`, `jamb`, `bezel` | the parts of what is always there; `lintel` and `jamb` are the overseer's |
| `cell`, `well`, `inset`, `strip`, `stud` | places for things and numbers; a place that is not to be had |
| `bar`, `bar_green`... | a gauge for a window (the consoles paint their own) |
| `lamp`..., `cap` | the light in the side of a window; a key of the keyboard |

`gkey_hot` is the same thing under the pointer, `gkey_on` when it is chosen, `gkey_off` when it is dead.

The brushes in `godot/scripts/ui/ui.gd` put them together: `UI.window`, `UI.panel` (metal with a heading), `UI.bar`,
`UI.slot`, `UI.stack` (a thing in a slot), `UI.pane_key` (green glass with a painted icon), `UI.popup`, `UI.explain`
(the card about a thing), `UI.hint`, `UI.rack` (a panel with what it holds and the money in its head), `UI.thread` and
`UI.either` (gauges as thin as a thread, and one that can go below nothing), `UI.sign_at` (a painted icon, or a flat one
if there is none). For light: `UI.ramp` (from one colour to another), `UI.halo` (the light round something), `UI.aura`
(a little behind something black), `UI.flare`, `UI.scan` (the lines of a picture tube).

## Icons

Two sorts, in one language: outlines, strokes, boxes and rings, one line of text each.

* **Painted** (`EMBLEMS` in `world/emblem.rs`), in colour, with a dark line round them so that they stand out on anything:
  `UI.emblem(self, middle, "food", 24)`. They are drawn on a field of 24 by 24. Before each part stands its ink, one
  letter out of `INKS`; `x` is whatever colour the icon is asked for in, for a test tube that is green today and red
  tomorrow.
* **Flat** (`SHAPES` in `world/glyph.rs`), of one colour: `UI.icon` flat, `UI.beacon` shining, `UI.stamp` milled out of
  metal. They are drawn on a field of 100 by 100, laid on or cut out (`-`), and each is measured (`lies`) and brought to
  one size.

`UI.badge` takes the painted one by a name if there is one, and the milled one if not. A name nobody has drawn shows as a
cross, and the engine's log says which. Pictures of *things* are neither: they are taken of the thing's own shape, by
`icon` in `world/things.rs`.

## Weapons

Whatever a screen shows comes to it as a dictionary from `stack_dict` in `bloom_godot/src/play.rs`. A weapon's has a `tone`
and a `look`: the number by which its card and its pictures are asked for. So a weapon is shown the same way wherever it
turns up, and a new screen has to do nothing for it but draw slots with `UI.stack` and set `_card` for whatever is under the
pointer.

**The card** (`godot/scripts/ui/arms_card.gd`). `ArmsCard.card` draws it and says how tall it is; `ArmsCard.tip` puts it
beside the pointer. Given another weapon it holds the one against the other: a mark on every bar, green where this one is
better and red where it is worse. Pictures are drawn on a thread (`bloom_godot/src/cards.rs`) and take a moment. Until one is there
`BloomWorld::arm_picture` has nothing to give, and the flat pictogram for that sort of weapon stands in its place; whatever
is painted only when it changes has `ArmsCard.stamp` in its list, and is painted again when the picture is dry. What one makes
of a weapon (`mind` on the card) is worked out by `Person::know`: it changes while one learns.

**The one in the hand** (`godot/scripts/ui/arms_hud.gd`). The screen in the right console says what is in it, how much there is
to put in it, how hot it is and how far it is wound up. The crosshair goes by its kind (`reticle`) and is as wide as its shots may stray;
round it heat climbs on the left and a charge on the right, and a sign says when it has stuck. Taken up, it says over the belt what
it is called and whose work it is, and the first two times what the keys do with it. One that lies there shows its card beside it. Names, corners
and keys are out of the way while a weapon is raised. What one was struck with and what goes on by itself (fire, acid, frost, ringing ears)
stands among the plates over the left console (`woes`). All of it is hung among the page's own pieces by `Hud`, and asked for from there.

**The rest:** what somebody could work and what was done to them, `godot/scripts/ui/arms_page.gd`; the overseer's tool,
`godot/scripts/ui/arms_bench.gd`; what one sees through a glass, `godot/scripts/ui/eyeglass.gd`.

## Parts of androids

The same again, for whatever has `part` in its slot: `godot/scripts/ui/droid_card.gd`. The colour and the letter in the corner say how good it
still is (A to E, and X for broken); those colours are `GRADE_HUE` in `droid/mod.rs`, sent along as `hue`, and stand for nothing else. How a page about one of them is made is on
[the windows about androids](androids-windows.md).

## Windows

`sheet(middle(1180, 690), "Handbook", "doc", "lamp_green")` draws one and returns the glass one may draw on. Its title
reads up the right side with a sign over it, a key above that shuts it and a lamp below. `middle` finds the place for it:
in the middle of the page, or of what the consoles leave of it. `pane` is the same for one of several on a page.

The kit on that glass: `button` (`tone` green, amber, red or metal; `on`, `off`, `icon`, `emblem`, `left`, `size`, `tip`,
`alt`), `knob`, `tabs`, `drop` (a key that drops a list), `slider`, `toggle`, `field`, `rows` (a list that scrolls),
`pager` (keys in the window's side that turn it), `choice` (a line of a list to choose from), `grid` (a bag), `meters`,
`para`, `nothing` (what an empty list shows). From the brushes: `UI.card`, `UI.row`, `UI.heading`, `UI.prompt`.

**`keeps`** says what stays of the page beside a window. Set it in `begin`.

| `keeps` | What stays | Used by |
|---|---|---|
| `""` | nothing: the consoles slide out of the picture | talk, pause, settings, sleep |
| `"desk"` | the consoles and the belt, and they can be pressed. The window has to end above `size.y - 118`; `middle` sees to it | bag, map, prices, people, the handbook |
| `"left"` | the left console, for a view with tools of its own | the overseer's view |
| `"all"` | everything | the line one speaks on |

Lines about what has just happened stay on top whatever is open.

**A page that is somebody else's.** What is too much for one script keeps its own things and paints on the window it is given, with that window's kit: `godot/scripts/ui/plenty.gd` in the
bag, `godot/scripts/ui/arms_bench.gd` in the overseer's view. A rack with more on it than one sees has arrows and a grip at its side, and the keys in the side of the window turn it as well (`pager`).

**A bag is a rack like the belt.** With `moves = true` a press on the belt picks up or puts down, as in the window
(`belted`). Override `twice` for what a double click does, and `miss` for a click on nothing.

## The pointer

In play the mouse turns one's head and there is no pointer. It is free

* while the key for `pointer` is held (Alt): `_input` in `godot/scripts/game.gd`;
* while a window is open, unless that window says `frees = false`.

Everything on the page that can be pressed or has something to say is a *spot*: `spot(id, rect, what_then, tip)` of the
pane it stands on, said while that is painted. `press(point, down)` presses whichever a point is on, and is true if there
was one. A window that `keeps` something passes on whatever was pressed beside it, so that the consoles work while the bag
is open. The tip shows by itself while the pointer rests there. A spot without anything to do is still worth having for
its tip.

## Adding to it

**A painted icon.**

1. A line in `EMBLEMS` in `world/emblem.rs`, beside its like. The parts are explained at the top of `world/glyph.rs`.
2. `cargo test -p bloom_core emblem`: it has to be its own, fill its field and stand in the middle of it.
3. `cargo run --release -p bloom_core --example emblems -- out.ppm` shows all of them in four sizes, on glass and on sky.
   It should still read at 14 pixels.

**A flat pictogram.** The same with `SHAPES`, `cargo test -p bloom_core glyph`, and `--example glyphs`. It should read at
16 pixels.

**A plate.**

1. An arm in `sheets` in `world/plate.rs`: a stack of outlines, each with its two tones and how it is bevelled. Light comes
   from the upper left; nothing needs to say so.
2. Its name in `KINDS`; if it can be pressed, how it looks under the pointer as well: the same name with `hot` after it.
3. `cargo run --release -p bloom_core --example looks -- out.ppm` lays them out as they are in the game.

**A sort of log line:** on [tidings](tidings.md), since it begins in the core.

**A card for something the body wants.** A line in `CARDS` in `godot/scripts/ui/hud.gd`: its painted icon, its name, which
need it is, and what helps. There is room for six; for a seventh `VITALS` has to grow. Needs without a card go in
`PLAINTS`: a word that shows when they run low. All ten are listed in `NEEDS`, with the icon the overseer's view uses.

**A small plate for a state one can be in.** A line in `_state`, in the same file: `add.call("cold", "Cold", how_bad)`.
Under 0.05 it is not shown, towards 1 it goes from pale to amber to red, and over 0.6 it throbs. What it is reckoned from
has to be in what `BloomWorld::me` (`bloom_godot/src/play.rs`) says. Each needs an icon of its own: they are told apart by
it.

**A key on a console.** In the left one (`_paint_left`), `_key(c, id, rect, what_then, tip)` lays the metal and makes it a
spot; draw what is on it afterwards. In the right one, a line in the list at the top of `_paint_right`. There is no room to
spare in either: something has to give.

**A piece of the page of its own.** A function that paints it; a `_pane` with that function in `_init`, where its place among
the others says what lies over what; and in `_arrange` a `hang` and a `keep` with everything the function reads.

**A window.** The recipe on [screens](screens-and-bridge.md). Give it one amber key at most, the one it is there for.
Look at it at 1280 by 720 and on a wide screen, empty and full.

**A page in a window.** A pair in the list its `tabs` are drawn from (`PAGES` in `godot/scripts/ui/bag.gd`: what it says,
its icon), and an arm in the `match` that draws them. `tabs` works out how wide each may be.

**A mark on the compass, the small map and the large one.** An `add` in `landmarks` in `bloom_godot/src/ask.rs`, with a
flat pictogram and a colour.

**Another people.** A crest: `crest` and its number, in `SHAPES`.

## The maps

`chart::draw` works the chart out afresh for whatever is looked at, for every pixel of the glass, and is as fine over one
street as over the continent. `chart::plan` lays streets and houses on it (`House`), with their doors.

* The large map asks for a piece with `map_chart`, on a thread, and for the houses with `town_plan`. The names, plates and
  legend are laid over it by `godot/scripts/ui/map.gd`, which keeps them from covering one another. Going somewhere from
  there: [the map](map.md).
* The small one (`mini_draw`, `mini_drawn`) is a larger picture than its glass, made ahead of time on a thread and slid
  along as one walks, so that one never comes to the edge of it.
* Beside a scrap works stands a drawing of the house seen from the side (`godot/scripts/ui/works_house.gd`), with those floors on it that one has been on. It is the same drawing as on the wall down there; only that nobody
  can be seen to move on a map.

## Do not

* bring in a picture file for the interface. It would have one size, one light and one colour.
* invent a colour for one window. If it means something new, it is a line in `godot/scripts/ui/ui.gd`, with a word on what.
* write on metal in green or on glass in silver.
* ask `BloomArt` for a plate whose size changes every frame: each size is made and kept. Give `UI.plate` a `cast`, the size
  it is made at, and let the change stretch it for a moment.
* put anything new at the edges. What does not fit there is a window, or a line at the left.

## Tests

`cargo test -p bloom_core -- plate glyph emblem chart`. Then look:

```bash
tools/shot.sh out.png 1600x900 res://scenes/main.tscn -- shot=out.png play seed=5 near=0 log=1 tweak=relief:0,wanted:60
tools/shot.sh out.png 1280x720 res://scenes/main.tscn -- shot=out.png play seed=5 near=0 tour=bag,meet,map,settings,market
```

The first is the page with a line of every sort on it, the second saves a picture of each window beside `out.png`.
