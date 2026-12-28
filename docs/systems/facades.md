# How each people dresses a wall

**Code:** `civ/face/mod.rs` (the tools, and who uses them), `civ/face/badge.rs` (what tells a baker from a bank),
`civ/face/letters.rs` (writing in blocks), and a file for each people: `civ/face/hearth.rs`, `civ/face/crown.rs`,
`civ/face/metro.rs`, `civ/face/kuro.rs`, `civ/face/grau.rs`, `civ/face/yuki.rs`, `civ/face/deep.rs`,
`civ/face/salt.rs`, `civ/face/ossu.rs`. What a style is: `civ/style.rs`.
**Seen in the game:** every street.

## The idea

A building is massed, floored and roofed by the same code for everybody (`civ/shell.rs`), and would look like it. What
makes a street belong somewhere is what is done to the outside: where the windows sit and how deep, what holds them up,
what the door makes of itself, what stands on the roof. Each people has six ways of doing that, its **families**
(`FAMILIES`), and which of them a building gets depends on what its owner can afford. So a rich street in Grauholt is
buttresses and needles, a poor one is moss and thatch, and neither could be anywhere else.

## How it works

`style_as` picks a palette, then `face::kit` picks a family (or takes the one asked for by `Order.look`: counted from
one, nought is anybody's guess) and changes the palette to suit. `shell::raise` cuts the outer wall into runs, a side
of a wing at a time, and gives each to `face::dress` as a `Wall`. The people's `wall` function draws on it; if there is
none, the plain facade in `civ/shell.rs` does. When the roofs are up `face::crown_it` calls the people's `top`: dormers,
ridges, lanterns, signs. Last comes the badge (below).

A `Wall` counts along the run (`i`), up from its floor (`k`) and out from its face (`far`, where 0 is the wall itself):

| Tool | What it does |
| --- | --- |
| `set`, `out`, `over` | the wall itself; something in front of it if there is room; the same, whatever was there |
| `bays`, `glaze`, `arch` | where the windows go, a window, an arched head for one |
| `skin`, `cornice`, `band` | a second wall in front with holes for the windows; the top of it; a course right round |
| `plate`, `panel`, `corbel`, `hood` | an eighth of a block against the wall, half a block, a bracket, a little roof |
| `awning`, `balcony`, `lamp`, `sign` | what they say |
| `doorway`, `door`, `clear` | a hole for the door, the door, and room to reach it |

`letters::write` puts a word along a roof and `letters::climb` runs one up a corner; `letters::word` says which word
belongs to which kind of building.

## Badges: what the place is

A people dresses all its walls alike, so a watch house and a library would pass for one another. `badge::wear` puts that
right, on every kind of building everybody knows (what only one people builds speaks for itself). `SHOWS` has a line for
each: a **picture**, and the **things the place would not be that place without**: iron over the windows and a cage by
the door of a watch house, a hose tower and red doors, a cross on a mast, ribs to walk in between.

The pictures are drawn once, all on one sheet (`SHEET`), a letter to a block and a colour to a letter (`INKS`). What they
are made of is the people's own affair, and so is the frame: a line of `HANDS` each.

| | | |
| --- | --- | --- |
| Hearthvale | painted boards | between two posts, under a small roof of their own |
| the Crownlands | gilt, marble and enamel | a cornice and a pediment |
| Meridian | a box with a light in it | on legs |
| Kurogane | tubes and screens | scaffolding, and a light bar |
| Grauholt | iron with the picture cut out, and a fire behind | spikes and a crest |
| Yukimori | cloth | lacquered posts and a beam that turns up at the ends |
| the Deepworks | plate and rivets | the end of a boiler, with a gauge |
| the Saltmarch | planks off a wreck | two poles, a rope and a lantern |
| Ossuun | glazed tile | rosettes, and steps down to the parapet |

`Dresser::place` finds where a sign goes: a bare wall over the door if there is one, or up against the sky, on the eaves,
in a gable, on a parapet, over the yard between two wings. If the frame does not fit it goes without. A house of five
storeys gets one twice the size. Anything on a wall or on the ground is asked for with `hang` or `may`, which refuse
whatever would stand before a door or a window, or outside the plot; things on the roof ask `perch`. The random numbers
are a copy, so that a new badge does not move the furniture of old towns.

A structure that only one people builds has none of this, unless it asks. If it stands in for a common kind
(`own-structures.md`), `Work::badge` hangs the picture of that kind on a front that was drawn by hand, in the frame of the
people or cut to its outline (`badge::hang`), and a house built inside `Work::known` is dressed as that kind is.

### Adding an emblem

1. Draw it in `SHEET`, under its name: 3 to 11 wide and 4 to 9 high, five or six for a shop, more only for a hall. Rows
   as long as each other, two blanks before the next picture. The ground is `.` (dark) or `,` (pale), never both; choose
   the one your colours stand out from, and leave a margin of it if the picture has a waist (the teapot, the anvil).
2. Give the kind its line in `SHOWS`. A picture that turns goes in `TURN` too.
3. If the place is known by something besides, write it as a function of the `Dresser` and put it in the list on that
   line. Look first whether there is one: `bars`, `lookout`, `hoses`, `great_doors`, `hoist`, `kiln`, `still`,
   `lamps`, `drapes`.
4. Look at it for three peoples at least, Grauholt among them, by day and with `hour=21`; and in a street
   (`arch=bakery,your_kind,bank row=1`). Squint. Two dark squares side by side over a line are a face, whatever you meant,
   and four bent arms that turn are something nobody wants on a mill.

## Looking at one

`cargo run --profile quick -p bloom_core --example look -- out.ppm arch=cafe,town_hall culture=5 tier=2 look=6 row=1`
traces a picture of any building, or a street of them, in about a second, without the game. `cut=y4` takes the top off
to look inside; `aim`, `yaw`, `pitch` and `zoom` move the eye.

## Adding to it

**A family.** A name in the people's `FAMILIES`, a constant for it, an arm in `kit` with its materials and roofs, an arm
in `wall`. Say in `kit` which tiers may have it. Look at it at every tier, on a corner, and next to its neighbours.

**A people.** A file with `FAMILIES`, `kit`, `wall` and `top`, and a line for it in the four matches in `civ/face/mod.rs`.

## Do not

* put a full block in front of a door or its landing. Use `clear`, or `out`, which will not build over anything.
* hang a `plate` across a doorway: a shutter is as good as a wall to somebody walking. `ways::open_up` takes down what is
  in the way, and the building loses the shutter.
* give a family stone its owner could not pay for. The tier is the point.
* paint a red cross on white. That one belongs to somebody; ours is white on green, or lit.

## Tests

`cargo test -p bloom_core civ::` builds every kind of building for every people and walks to every bed, bench and chair.
`cargo test -p bloom_core face::badge` checks the sheet against the table, builds every kind with its badge and without,
and fails if a window with a room behind it has been walled up, a door stood in front of, or too many go unmarked.
