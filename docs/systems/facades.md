# How each people dresses a wall

**Code:** `civ/face/mod.rs` (the tools, and who uses them), `civ/face/letters.rs` (writing in blocks), and a file for
each people: `civ/face/hearth.rs`, `civ/face/crown.rs`, `civ/face/metro.rs`, `civ/face/kuro.rs`, `civ/face/grau.rs`,
`civ/face/yuki.rs`, `civ/face/deep.rs`, `civ/face/salt.rs`, `civ/face/ossu.rs`. What a style is: `civ/style.rs`.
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
ridges, lanterns, signs.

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

## Tests

`cargo test -p bloom_core civ::` builds every kind of building for every people and walks to every bed, bench and chair.
