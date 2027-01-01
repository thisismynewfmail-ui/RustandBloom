# How a town is laid out

**Code:** `civ/scheme/mod.rs` (the order of work); `civ/scheme/pen.rs` (the tools); a file to each people: `civ/scheme/hearth.rs`, `civ/scheme/crown.rs`,
`civ/scheme/metro.rs`, `civ/scheme/kuro.rs`, `civ/scheme/grau.rs`, `civ/scheme/yuki.rs`, `civ/scheme/deep.rs`, `civ/scheme/salt.rs`, `civ/scheme/ossu.rs`; `civ/scheme/camp.rs` (forts and camps);
`civ/scheme/estate.rs` (ground for what is large, squares, parks), `civ/scheme/block.rs`, `civ/scheme/deal.rs`, `civ/scheme/green.rs`, `civ/scheme/dress.rs`. What becomes of it in the world: `civ/ground.rs` and `civ/over.rs`; what runs on
the lines, `civ/trains.rs`.
**Seen in the game:** every town of a world that was made since there is a [table to make it on](new-worlds.md); the map, close up.

## The idea

A town is not a number of houses beside a road. Somebody stood there first and knew what a town is. Each people has its own idea of that, for a city, a town and a
village, and a file to say so. What is drawn there are the bones (`Scheme::bones`): squares, the ways in, rings, canals, walls, parks. The rest follows in the same
way for everybody.

## The order of work

`scheme::lay` does one thing after the other, on a map with a cell to a metre:

| Step | What it does |
|---|---|
| `wards` | quarters, by the lie of the land and by what the place lives by |
| `bones` | the plan of that people; or `camp::fort`, `camp::camp` |
| `great_yard` | the two great reclamation works of a modern capital choose their ground, as they always have |
| `lines` | what runs over the streets on legs: the elevated railway, the loop, an aqueduct |
| `belt`, `hearts`, `estates`, `parks` | a ring road, a square for each neighbourhood, ground for the [great buildings](designs-of-houses.md), gardens |
| `reach_out` | a bridge to whatever is cut off |
| `divide` | lesser streets, until a block is as large as such people in such a quarter make them |
| `bridges` | the way over water rises to the middle |
| `deal` | every side of every block is a front, and is dealt out without a gap |
| `green` | what is left inside the blocks; and fields, along the roads that leave |
| `draw`, `dress` | all houses at once, on all threads; then trees, lamps and benches, in rows |

Where roads come to the edge of a town (`Roads::gates`), a street begins and goes on along the same line; inside that edge no country road is drawn.

## Ground, and what goes over it

Besides streets, squares and lots there are gardens, beds, beans, yards, graves, rails, ponds and canals (`town::LAWN` and what follows it). `ground::lay` says what
each looks like for each people, `ground::surface` what a street is paved with. Lines are kept as `Town::runs`: an iron railway, a beam, arches, a bridge, a
tower in the wall, a portal, a fountain, each so wide and so high (`town::run`), and `over::stamp` builds whatever part of them is in a column. Canals and ponds are
water like any other afterwards: `Town::wet` says so, and nobody walks there. People prefer streets and garden paths and go over bridges (`Stage::streets`).

### Trains

Three peoples have something that runs over their streets: Meridian an iron railway round the middle of town, and a branch to the edge of it; Kurogane a beam, and on both sides of it a
white train that makes no sound; the Deepworks tubs, from the pit to where it is melted. `trains::of` makes a timetable of every line (`Course`): round and round if it comes back to where
it began, otherwise there and back, with a halt at each platform (`run::STOP`) as long as it takes to get in. A car is a part that moves like any other
([machines that move](own-structures.md)), by `Motion::Track`; one gets in, sits down on a bench, and is taken along. Nothing of it is saved. Corners are laid as curves (`pen::curved`), whatever grows into
the line is cut back (`Patch::cleared`), and `nothing_stands_on_the_line` goes along every line of a world and looks.

## Adding to it

**A plan for a people or a size:** draw it in its file with what `pen.rs` has (`square`, `lay`, `across`, `ring`, `bend`, `canal`, `wall`, `garden`, `seat`), and look at it:

```bash
cargo run --profile quick -p bloom_core --example town -- 5 /tmp/t.ppm capital
```

draws the plans of nine peoples side by side, and

```bash
cargo run --profile quick -p bloom_core --example look -- /tmp/l.ppm place=5,2,capital wide=100 far=110 pitch=-24
```

shows the middle of one of them as it stands.

**A sort of ground:** a number at the end of the list in `civ/town.rs`, what it looks like in `ground::lay`, what it is from far off in `ground::from_afar`, on the map in `ground::chart`, and
what it costs to walk over in `Stage::streets`.

**Something that goes over the streets:** a number in `town::run`, and a function in `civ/over.rs`.

## Do not

* Do not renumber the sorts of ground, streets or runs: they are saved with a town.
* Do not put anything on the ground after `deal` that is larger than a bench: a house may be there.
* Do not let a street run on past the edge (`Draft::across` stops there).

## Tests

`cargo test --profile quick -p bloom_core -- civ::scheme civ::town civ::land`
