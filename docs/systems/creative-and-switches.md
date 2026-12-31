# Creative mode, capsules, the switches, and the overseer's view

**Code:** `life/plenty.rs` (everything there is, sorted), `life/capsule.rs`, `life/garden.rs` (`SWITCHES`, `ordain`), `life/person.rs` (`Fate`),
`bloom_godot/src/plenty.rs`, `bloom_godot/src/powers.rs`, `bloom_godot/src/gard.rs`, `bloom_godot/src/lid.rs`; on the screen,
`godot/scripts/ui/plenty.gd` (the page in the bag), `godot/scripts/ui/canister.gd` (the capsules) and `godot/scripts/ui/admin.gd` (the overseer's view).

## Creative mode (F4)

`Stage::creative`. The player's needs, blood, breath and wits are full and stay full, and nothing wounds them. Nothing
else changes: people still see you, remember you, and send for the watch. On the page the gauges go dark behind the word
CREATIVE, the window over them shuts, and the capsules slide in at the right.

**Benches.** Nobody asks for a trade. Whatever is made or put right turns out as it would for a master (`Stage::deft`), the tailor's table has what androids wear
as well, and a bench at which nothing is made otherwise (a counter, a till, an altar) offers whatever is made at any of them (`Stage::recipes`). What goes into a thing is
still needed: the bag has all of it.

**Flying.** The jump key twice within a third of a second takes the player off the ground, and back to it (`aloft` in
`godot/scripts/player.gd`); jump and crouch are up and down, and whoever comes down to the ground stands on it. In
`player_move` (`bloom_godot/src/play.rs`) these are the modes 4 and 5: no weight, but walls are walls. Mode 3 is the
overseer's FLY, through everything. However it ends, by a key, with creative mode or by taking hold of a chain, the fall
after it hurts nobody (`Play::soft`); the next one does.

## Everything there is (the bag, in creative mode)

In creative mode the bag opens on a page that is there at no other time: CREATIVE. Somewhere to write what one is looking for; a key for
every sort of thing (Ground, Masonry, Timber ... Clothing, Weapons, Androids, Husbandry, Scrap works, Strange); and a rack with what there is of
it. The other pages are behind the three signs at the right.

| | |
|---|---|
| a press | a whole stack, onto a pile of its like that is not full yet, or into the first empty place |
| the other button | one |
| dragged | into a certain place, on the belt under the window as well; what is there already moves over. A garment can be dragged onto the figure |
| 1 to 9, with the pointer on it | to that place on the belt |
| something out of the bag, dragged there | it is gone |

**A folded corner.** Whatever comes in many ways has one place, or a page would be a mile long: a rifle, somebody's left arm, a hat, a chair, a
plank. A press opens its drawer; the other button gives one as it comes. In the drawer one says what it is to be, the way the
[gardener's bench](#the-gunsmiths-bench-f6-weapons) has always done it for weapons, and leaves open what one does not care about:

| | One says | Laid out, while nothing is said |
|---|---|---|
| a weapon | maker, grade, load | one from every maker; then one of every grade; then one with every load |
| part of an android | class, model, grade, paint | one or two of every class; then every model; then every paint |
| something to wear | which, how worn | one of each; then that one in every colour and pattern it is cut from |
| furniture and goods | which, whose make, how fine | one of each as they make it at home; then as each people makes it; then for a poor house and for a rich one |
| flowers, and their seed | colour, shape, petals | one of every colour that breeds true, and whatever has been raised in this world already |
| a sapling | the tree, whose leaves | every tree; then that one crossed with every other |
| a block | | all of them |

*Others* lays out others that are alike in all that has been said. What is taken is the very one that lay there, down to its paint: whose make it is, for
which house and which copy goes into the bag with it (`Stack::make`), and out again when it is set down, and the bag shows it like that.
A weapon comes with something to feed it with. A flower is laid out by its genes (`plant::ordered`), and is entered in the register of the world the moment
somebody has it (`Society::raised`): from then on it is a strain like any other, and can be crossed.

**Words.** Every word has to say something: what a thing is called, what stands on its place or its page, or what one could ask of it. "cinderlock rifle",
"yukimori chair", "porcelain nandroid arm", "ragged kimono" and "rifle ammo" all find something. `ALSO` has what else people call things.

**What goes where** is the table `SORTED` in `life/plenty.rs`: a page, its icon, and its places in order, by the names of things. A new thing needs no line in it.
What nobody has named goes by its tags (`@seat` stands on the line of the chairs), and what has no tag that is known there by its flags and what it is
for (`stray`); several that are called the same as far as the first comma share a place. Write it down if it ought to be somewhere else, or behind
the same corner as something. A page should have no more than 42 places: that is what one sees at once.

`Stage::help_yourself` and `Stage::be_rid_of` do nothing out of creative mode, and nobody has there what they are too young for.

## Capsules (J, in creative mode)

`draw_in(id)` takes somebody grown off the stage; `let_out(k, at, yaw)` puts the `k`th back where the player
is looking. While they are inside, `Society::live` holds their id, so the diary leaves them alone: they
do nothing, need nothing and grow no older (`born` moves with the time lost). Whoever saw it happen
remembers it. When they come out they may not know where they are: how giddy they are depends on how far
they were moved, how long they were in, whether they know the place, and their nerves; badly enough, and
they take themselves to have been abducted.

Where they are set down is `room_for`: floor of any height at or beside the point one looks at, with room for a body
over it, and on this side of the wall.

The capsules are on the page in creative mode and at no other time. Whoever is still in one when it is switched off stays
there, and is there again when it comes back.

The faces in the capsules are the real bodies, floating on a shelf 600 m under the ground, on a layer that only one small
camera can see (`bloom_godot/src/cast.rs`, `SHELF`).

## The switches (F6)

`Fate` holds what may and may not happen to one person. They are never told, and nothing they feel gives
it away.

| Switch | Name in code | What it does |
|---|---|---|
| God Mode | `deathless` | They can be hurt and act it, but mend one point a second, never drop below one, never faint |
| Paused | `paused` | Needs, crowding and pining stand still. Feelings do not |
| No hunger | `sated` | Food and water stay full |

`Stage::ordain(id, name, on)` throws one for a person, or with id 0 for everybody alive and everybody
still to be born (`Society::decree`).

## The overseer's view (F6)

The eye leaves the player's head (`hovering` in `godot/scripts/player.gd`) and looks down at a point it can be moved away
from. Their body stays where it was. Along the top is what can be done to the world at once, down the left the tools for
doing it by hand, at the right whoever has been chosen, and at the foot what the tool in the hand is for. The left console
stays; the belt and the right one make room. How to turn, pan and get closer is said in a line when it opens (`begin` in
that file).

* **Time** is the simulation's own: `BloomWorld::live` sets its speed, `BloomWorld::garden` stops it (`Stage::frozen`:
  nothing moves but what the hand moves, and nothing falls). The five keys are held still, life, and three, ten and thirty
  times life (`SPEEDS`), as far as the machine keeps up.
* **The season** has two lists: which it is, and how they go by (`TURNS`): with the calendar, held where they are, one a
  day, one an hour ([the hour and the season](world.md)). **The weather** can be chosen, or set by hand: the last entry
  opens a page with a slider for each thing in it.
* **HEAL and the coins** are for whoever is chosen, and with nobody chosen for oneself. **TELEPORT HERE** sets one's own
  body down in the middle of the view, goes back into it, and saves the world.
* **Whoever is chosen** has a page on how they are, one on what they wear, with the shelf of skins, and one on what goes on in there; and an android one on its parts. Children have no
  page for clothes. Above them stand two keys: *True LLM Mode* makes a language model this one's whole mind, and *Background / idle* puts one behind their eyes: [whose mind is a model's](true-minds.md).
* **Everything done from there goes through the core**, by the functions in `gard.rs` and `powers.rs`, and the core
  refuses what may not be: the view has no rules of its own. No rope goes round anybody under eighteen (`Stage::tie`), and somebody
  who is made a child is out of every rope, collar, grip and pen at once (`Stage::set_age`).
* **The roofs** are not taken off, only not drawn. The shaders leave out whatever is more than so far above the ground it
  stands on (`godot/shaders/lid.gdshaderinc`), and how high the ground is they read from a small picture `BloomWorld::lid`
  keeps for the country round the middle of the view. Solid blocks have a second shader for it, which draws the inside of
  a cut wall black, because the first is a good deal cheaper. People above the cut are left out whole
  (`godot/shaders/person.gdshader`). To the world the roofs are still there: `lid_to` says how far along a line of sight
  one gets below the cut, so that the pointer does not press what cannot be seen.

## The gunsmith's bench (F6, *Weapons*)

`godot/scripts/ui/arms_bench.gd`. A weapon by its sort, its maker, how good it is and what it is loaded with, any of them left
to chance: `arm_roll` in `bloom_godot/src/cards.rs`. Beside it stands a rack: with no maker chosen, one from everybody who makes
such a thing; with a maker, one of everything they make; with both, one of every grade. It goes into the bag, onto the ground, or
into the hands of whoever is chosen: `Stage::press_on` gives it to them as it would to anybody (grown, with a hand and a pocket
free), and what they make of it is up to them. What they would say to that stands on the card before one does it. The *Number*
is which of those that are alike in all that: the same number is the same weapon, and a word will do for one. *Give* finds
one by its words, too: "cinderlock rifle".

## The bench for androids (F6, *Androids*)

`godot/scripts/ui/droid_bench.gd`. One is set down where one presses: of any class and model, in any colour, as it left the works or as so many years with
somebody would have left it (`droid_make` in `bloom_godot/src/droids.rs`), without whatever limbs one has struck out, dark or awake, and nobody's
or one's own. Whoever is chosen has a page *Parts* beside *How it is*: a grade more or less for each, a limb off and into the bag, the cell, the governor and the
dread that are otherwise years in the making, the switch, the papers, a coat of paint. What it makes of that is up to it.

## Adding to it

**A new switch**
1. A `bool` in `Fate` with `#[serde(default)]`.
2. Its name in `SWITCHES`, and in `Fate::get` and `Fate::set`.
3. Read it where the thing it stops happens. For meters that is `mind::held`.
4. A line in `SWITCHES` in `godot/scripts/ui/admin.gd`: it then has a button per person and one for
   everybody.

**A tool for the hand:** a line in `TOOLS` in `godot/scripts/ui/admin.gd` (its name, painted icon, what it is for, the
name of its page if it has one, what one does with it), an arm in `_press` for what it does to the point it is pressed on,
and in `_panel` if it has a page. **Something that happens to a whole town:** a line in `EVENTS` and an arm in `_happen`.
What it does belongs in the core.

**A new shader for something out in the world:** include `lid.gdshaderinc` and leave out what is `cut_off`, or it will
hang in the air where a house used to be.

**A sort of thing on the page in the bag:** a line in `SORTED` in `life/plenty.rs`, with a painted icon of its own (`EMBLEMS` in `world/emblem.rs`). **Something
else one could ask of a thing:** a list in `Row::choices`, and what it does in `Row::one`; the drawer shows whatever lists there are.

**More capsules:** `ROOM` in `life/capsule.rs`, and `SIZE` in `godot/scripts/ui/canister.gd`: 33 units for each.

## Do not

* let a switch change how anybody feels or what they know. Somebody in God Mode who behaves as if nothing could hurt them
  has been told.
* put a person down by writing to `pos`. Ask `room_for`, and take no for an answer.
* forget `kept` where people are listed: somebody in a capsule is alive, has a home, and is not there.

## Tests

`cargo test -p bloom_core -- life::plenty life::garden life::capsule life::med life::mind`: everything has its place and no two; whatever can be asked for
can be had, and is what was asked for; everything is found by its name. In the game, `drill=plenty,jar,wings,switches`.
