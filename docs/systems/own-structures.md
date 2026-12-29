# What only one people builds

**Code:** `civ/own/mod.rs` (the tables, and how to write a line of one), `civ/own/kit.rs` (the tools), a file for each
people: `civ/own/hearth.rs`, `civ/own/crown.rs`, `civ/own/metro.rs`, `civ/own/kuro.rs`, `civ/own/grau.rs`,
`civ/own/yuki.rs`, `civ/own/deep.rs`, `civ/own/salt.rs`, `civ/own/ossu.rs`; parts that move, `civ/mover.rs`; finding
ground for them, `civ/site.rs`; the moving parts on screen, `movers.rs`.
**Seen in the game:** every town has some; a capital has all of them. F6, *Raise a building*.

## The idea

Everybody has bakeries, and the same bakery in nine coats is still one bakery. These are the places that make a town
theirs: a lane one stove wide, a chapel roofed with ribs, a stair down to water. A structure here is a function that
draws it, and a line in a table that says what the rest of the world needs to know.

The tenth table is not one people's: `civ/own/machina.rs` has the two houses that Meridian and Kurogane both have, each in
its own manner ([where androids are made, kept and taken apart](androids-places.md)). One of the two goes down under the street as far
as others go up, is full of machines, and is drawn in files of its own, beginning with `civ/own/mill.rs`: how that is done, and how
something is changed in it, is on the page about [the scrap works](scrap-works.md). The table comes after the other nine
because the numbers of the others are in saved worlds. For the same reason what a people has been given since stands in a second
table of its own (`since`, at the top of its file), and all of these come after `machina`: seven peoples have their watch houses and their seat
of government there. **A new line goes to the end of the last table there is** (`TABLES` in `civ/own/mod.rs`; `ledger/buildings.txt` holds you to it).

## A line of the table

```
LIGHT_TOWER "tower of lights" Faith (17, 17) (18, 18) (10, 10) (1, 4) "one:crypt", "gravedigger,priest", "", GRAVEYARD (70, 400) Middle columbarium;
```

constant, name, category, width, depth, storeys, tiers; what its first room is, staff without a bench of their own, yard
features (only `bell` means anything here); then **what it counts as** when somebody asks what it is good for
(`arch::kin`: its goals, wares, hours and trades are those of that common kind); how many people a place has before it
wants one, and one more for every so many; **where it stands**; and who draws it.

Where: `Centre`, `Inner`, `Middle`, `Outer` along a street, `Land` beyond the last houses, `Shore` with the water in
sight, `Quay` with its first six rows on the bank and the rest over water, `Height` on the highest ground, `Crown` for
the great works (category `Mega`): one at the head of the square, one in a precinct of its own, one more to each of the
people's largest towns. Which is which differs from world to world (`site::great_works`).

## Drawing one

`fn alley(k: &mut Work)`. Call `k.sheet(high, deep)` first; the ground is y = 0, the front is z = 0, the street is
beyond it. What is left `KEEP` is whatever the land has there. Then, as needed:

| | |
| --- | --- |
| whole buildings | `house`, `house_with`, `block`, `family` (which way of building), `roof` on nothing |
| ground | `floor`, `walls`, `hollow`, `footing`, `pool`, `meadow`, `tree`, `native` |
| ways | `door`, `flight`, `switchback`, `winding`, `ladder`, `deck`, `rail`, `gap`, `entry` |
| round | `disc`, `ring`, `drum`, `about`, `cone`, `dome`, `turned` |
| turned | `lathe` round an axis, `vault` along one, both after a profile (`Line`); `spiral`, a stair round a middle |
| sculpture | `limb`, `limb_of`, `ball`, `curve`, `carve`: whatever is grown, cast or was once alive |
| the same, finer | `model` melts `Lump`s (limbs, eggs, worn blocks) into one body, `model_as` turns it first, `sculpt` takes any shape one can write down: all three fit half blocks and stairs to the skin |
| frames | `post`, `column`, `strut`, `lattice`, `arcade`, `garland`, `hang` |
| use | `room` furnishes a space by its name in `arch::ROOMS`; `place` only names it; `bench`, `prop`, `focus`, `smoke`, `sign`, `word` |
| motion | `mover`, `gear`, `hands`; how a thing moves is a `Motion` (`Belt` goes one way and begins again: hide both its ends); `cast` and `cast_model` make a mover of a shape or of lumps |
| from afar | `far`, or nothing, and it is guessed |
| in half steps | `drape` lays a skin over any shape, `snail` winds a stair between any two radii, `barrel_vault` spans a hall; `verge` puts a rail wherever a floor ends in the air (lay the floors first) |
| laid out | `laid`: a table with its chairs drawn up and what is on it; `dial`, with `hands`, a clock of any size |
| in one piece | `carry`: a mover with furniture on it; `arms`: sails or spokes; `paddles`: a wheel with boards |
| hollow shapes | `hull`: the skin of any shape, with air in it; `level` lays a floor in one; `soften` takes the steps out of it; `horn`, a trumpet; `outline` reads a profile off a few points, `oct` measures by eight sides |
| round and round | `helix` between two radii, half a step at a time; `round_stair` up the outside of a tower, with a landing for every door |
| edges | `brink` puts a fence wherever a floor ends over a drop, and leaves the stair open; `hem` does it thinly, where there is no room for posts (floors and stairs first) |
| rooms without doors | `room_from`: where people come in; those cells stay clear, and so does a way from them |
| indoors | `supper`, a table that has been set; `paper` on the walls, after the furniture |
| under lock | `cells`: a row of them with a door in the bars of each, a bed and a bucket |
| so that a stranger knows it | `badge` hangs the picture of the common kind it stands in for (`facades.md`); what is built inside `known` is dressed as that kind is; `shield`, a small star for a small front |
| more that moves | `bucket_wheel`, `flame`; `bell` and `birds` for something of your own that swings or turns |

## Three peoples, as they stand

The tables are the list; this is what holds each of them together.

**Grauholt** lives with its dead and is on terms with them. Fifteen: coffin row, candle house, bell foundry, gibbet
court, charnel chapel, cellar tavern, plague hospital, flying library, raven tower, clock of the ages, anatomist's
theatre, witch-finder's archive, gravekeeper's gate, alchemist's tower, organ builder. The great works are the Black
Minster, whose second tower stops in the year the masons went down to look at the foundations, and the Hanging Keep,
on a pillar of rock and eight chains; it is not agreed whether they hold it up or down.

**Yukimori** is polite to things that are not people. Fifteen: thousand gates, outdoor springs, cedar-ball brewery, drum
bridge garden, wrestlers' ring, silk house, swordsmith's hammer, moon pavilion (it is the moon on some night of the
month, a different one in every town), ice house, doll temple, pier of lanterns, house of the weaving crane, shadow
theatre, lane of long houses, fire-watch tower. The great works are White Heron Castle, whose top floor was let before
it was built, and the Seated Giant, who was there first and is warm.

**The Deepworks** dug, and something has noticed. Fifteen: pit baths, stamp mill, beam engine house, ore bridge,
mushroom cellars, lamp house of the dead, powder magazine, gasworks, skull tavern, union hall, canary house, rescue
station, drift houses, listening post, assay office. The great works are the Furnace Cathedral, whose chimneys are its
organ, and the Walker, a digging machine with a street on its back, balanced by everybody who has died on it.

A few in each are quietly wrong. What is wrong with them is said in the comment at the head of the function and shown
in the blocks, and nowhere else: nobody in the game explains it.

## What it has to be

* **Walked through.** Ceilings three clear blocks or more, doors and lanes that lead somewhere, stairs rather than
  ladders wherever there is room. Every bed, seat and bench is walked to by a test.
* **Used.** Somebody works there: benches (`ST_…`) with a trade behind them (`folk::role_at`), rooms with names, things
  to pick up. A façade with nothing behind it is not a building.
* **Theirs.** Recognisable by outline alone, from three streets away, as that people's and as that kind of place.
* **Lit** at night, and it has something that moves if there is any excuse for it. Whoever plays can push against a mover
  and ride on it (`Mover::solids`; `solids`, `foot_on` and `carried` in `bloom_godot/src/movers.rs`): a lift lifts, a roundabout takes one round,
  and a wheel pushes one out of its way. What comes right down over somebody goes through them, and if it is hollow they stand in it
  then: give every cabin a door. People know nothing of movers and would walk through them, so put them overhead, in a pit
  or behind a rail as high as a chest (`shape::FENCE` or `WALL`: a `PANE` can be jumped). None may stand in the only way to anything
  for most of the time (`civ::ways::tests::what_moves_bars_nobodys_way`).
* **Never the same twice.** Use `k.r` for sizes, colours and what is in the windows, and the tier for what it is built of.
* Built inside its own plot: x from 0 to `k.w - 1`, z from 0 to `k.d - 1`, with the way in at the front.

## Learnt the hard way

* Lay the floors first and wind the stair afterwards: `snail` cuts its own way through them, and rails only what is a
  drop when it is drawn. `switchback` fences its landings: put `AIR` in the rail where a door leads off one.
* Standing water is drawn from the side as if it were falling. A bowl is glass round air with one layer of water on top.
* One can look through `GLASS`. The coloured kinds are nearly solid, and `STAINED` is a wall.
* A lamp on a moving part shines and lights nothing. Hang a still one near it.
* `house_with` puts a second skin on the upper floors, one block out. A window cut by hand goes through both.
* Letters stand out if there is a black board behind them, and have to be written twice to be read from both sides.
* `room` sets things along all four sides of what it is given. Keep the foot and the head of every stair out of its
  rectangle, or one seed in ten stands a cupboard on it, and the walls are cut open to get round that.
* Trees before houses. A house clears its own rooms; a willow planted afterwards grows into them.
* Look at it from the road as well (`at=-1,2.7,-12`). What is a landmark from the air can be a blank wall from there.

## What there is

| | fifteen places | two great works |
| --- | --- | --- |
| Hearthvale | moot oak, oast houses, dovecote, cider tun, common ovens, hill burrows, shearing ring, maypole green, hedge maze, bell of the counted, wicker works, mill of five sails, bridge inn, house of faces, smoke loft | the Mother Oak, the Long Barrow |
| the Crownlands | glass passage, carousel, iron lift, puppet theatre, catacomb bar, house of clocks, painters hive, chapel of glass, white elephant, gaming boat, palm house, perfume works, panorama, house of the balance, talking tower | the Iron Tower, the Grand Opera |
| Meridian, where nobody drives | rail diner, velodrome, open-air cinema, food hall, laundromat, container village, cube houses, harvest wheel, television house, church of two hands, donor centre, crematorium, fish bowl, tram roundhouse, print hall | the Interchange, the Bowl |

## Who keeps the peace, and who governs

Everybody has a watch house and a town hall (`civ/arch.rs`), and in a village that is enough. Over a certain size each people
builds its own. The post is for a street and wants two dozen people; the large one wants a hundred and fifty or more, and
a place has one of it. Both are drawn by the same function, which looks at how wide it has been made (`k.w`). The seat of
government wants two hundred and fifty and is for crowds: steps or a square, a balcony to speak from (`focus`), a chamber, desks for
those who write, and somewhere to keep what they wrote. Something forty blocks wide and forty deep seldom finds room along a
street, so most of these are entered as `Height`: that ground is chosen before the streets are filled.

| | the post | the large one | the seat of government |
| --- | --- | --- | --- |
| Hearthvale | moot lock-up: a house in the shape of a padlock, in by the keyhole | great lock: cells, court and beds in one, a yard with dogs and straw men | hall of the sheaf: the council sits in a sheaf as high as a church, tied with a ribbon one can walk round |
| the Crownlands | gendarmes' post: a hat with a house under it, two boxes to stand in | gendarmes' court: the same with a gate, a balcony with drums, a court, fourteen cells | palace of the crown: six columns, a hall in rising rings, and on it the crown, as large as it ought to be |
| Meridian | beat house: a glass front, a counter, bars | precinct house: handcuffs down its face, a round window with the telephones behind it, rooms for questions, a laboratory, shelves of evidence, a cage on the roof | civic centre: two bent towers round a saucer |
| Yukimori | helmet post: a gate, a bell on legs, two cells | helmet gate: one goes in under the brim to a yard of raked sand | hall of petitions: a red hall on a step, two galleries on legs, water in front |
| the Deepworks | short arm: a fist with a lamp in it, and a lodge | long arm: the same up to the elbow, and under it two galleries of cells and a cage to let people down in | the Governor: a hall built as they build round an engine that is too good for a shed, and what governs it turning on the roof |
| the Saltmarch | beached cutter, on the shore | prison hulk, in a dock of its own; the hold is under water | hall of the conch: whoever has the shell may speak |
| Ossuun | cobra post: the snake is on the roof, the star on its chest | cobra court: rooms in the coils of it, a pit in the middle with cells round it, a stair of judgement down into the pit | house of the empty throne: a council under the seat, clerks in the lions that are its arms, and the archive in its back |

Kurogane had the eye tower and Grauholt the witch-finder's archive already; and as for governing, the Black Pyramid was
going to be a ministry and has the desks for it, and somebody has always ruled from the Hanging Keep.

## Looking at one

`cargo run --profile quick -p bloom_core --example look -- out.ppm arch=tower_of_lights culture=3 tier=2`; `cut=z9` to
look inside, `hour=21` for the lamps, `at=8,2,3 yaw=0 pitch=10` to stand in it, `t=30` for what has moved by then;
`ground=sea` puts water beyond the first six rows, for a `Quay`.

## Do not

* change the size of one that is already in the game: saved towns keep their plots. Add another.
* put `N` somewhere it means a number. In these files it is north.
* fill a room with `KEEP`. That is the hillside, not air. The same goes for the ground itself: over a pit, y = 0 has
  to be taken out (`disc(…, 0, AIR)`), or there is a lawn on it.
* call `room` before the doors, ladders and stairs of the room are there. It keeps the way to them free, if it can see
  them.
* put a motor car in one. There are none in this world: carts, rails, boats and feet.

## Tests

`cargo test -p bloom_core civ::ways` walks to every bed, bench and chair of every structure, three of each;
`civ::tests::everything_can_be_built` raises them all; `civ::mover` turns the wheels.
