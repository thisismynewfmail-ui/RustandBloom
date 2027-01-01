# Walking, and finding the way

**Code:** `life/space.rs` (what can be stood on, walked, seen through), `Stage::go` and `Stage::streets` in
`life/stage.rs` (making a journey of it), `civ/ways.rs` (the same rules, held against a drawing).
**Seen in the game:** F7 for journeys found and lost; F7 twice for somebody's plan.

## The idea

A body is a box that falls, slides along walls and steps up half a block (`shift` in `life/space.rs`). A *way* is a list of
squares worked out beforehand by the same rules. Everything goes well as long as **the two agree about every shape
there is**. Nearly every "they just stand there" there has ever been was a disagreement: a railing the search did not
know of, a floor it took for the sky.

## How it works

| | |
|---|---|
| `Spans` | every surface of a column one could stand on: height, headroom, `flags`; made again when somebody digs |
| `flags` | wet, deep, door (and which way it faces), locked, furniture, hot, cover, stair, and a bit for each side something thin closes (`BAR`: a table's edge, a railing, a shutter) |
| `step` | from one surface to the next: what it costs and how it is done (`Gait`), or that it cannot be. **All the rules are here.** |
| `path` | the search. Says whether it arrives, and otherwise how to get as near as possible; `spent` if it gave up |
| `Legs` | who is walking: how tall, how far they would drop or haul themselves up, which doors they have keys to |
| `Way` | one step of the result: where, how, whether there is a door in it, and whether a leg goes `over` something |
| `streets` | long journeys follow the streets, a bend at a time, so that no search is long |
| `indoors` | the same inside a house that is as large as a street: out of the one by the stairs, and up in the other |
| `go` | one step of a journey: ask for a way (a few searches a tick for everybody together), follow it, open doors, step round people, wait one's turn, and when stuck try something else, more boldly each time |

A journey that fails is counted (`lost`) and the place remembered as a dead end for a few hours.
Getting up from a chair or a bed is `step_off`: the nearest free floor that nothing parts from it (`parted`).
A window lets eyes through and nobody else.
`roam` is the same search with no destination: [is there a way out of here?](awareness.md)

Fences, garden walls and tables are gone round. Only when there is no other way does the search run again with `squeeze`,
which lets a leg go over them: so nobody is ever shut in by a garden wall, nor thinks they are.

Climbing lasts as long as `go` says so, tick by tick (`clung`). Whoever stops to wave hangs there, and after two seconds
lets go. (One used to go on rising until she was out of sight.)

**Low places.** Where there is less room than somebody is tall they go bent double (`Gait::Crouch`, down to `stoop`), and where there is less than that on hands and knees (`Gait::Crawl`, down to 0.86 m: a hole one
block high). A hole that is a block off the ground is a way too, for whoever has arms: hands on the sill, over it and in on their belly, and down on the other side; dearer than a good many steps round. Nobody gets up in
there, whatever comes into their head (`keeps_down`), and [the body](animation.md#what-a-body-knows-by-itself) keeps its crown under what the way has reckoned with.

**Large houses.** A search tries every square there is, and somebody with a desk on the twentieth floor would try nineteen floors first and give up in the street. So whoever goes there knows the house: when the plan of
a building is drawn that is large enough for it (`Lot::vast`), it is walked through once from the street, by the same rules, and each square remembers the one before it (`Guide` in `civ/ways.rs`). From that comes a
handful of places to go by, one to every bend and every landing (`Land::indoors`), and between two of those the search is short again. On hands and knees only where there is no other way. A [scrap works](scrap-works.md) and
a [nest](nests.md) have landings of their own (`by_the_stairs`).

Whatever one walks towards, the feet go to the floor below it (`foot`): a jar is on a shelf, a voice comes from head
height, a face is remembered at the height of a face.

## Adding to it

* **A new block shape** (`world/block.rs`, `shape`): its boxes in `boxes`, then here: may one stand in its cell (`passable`),
  on it (`stand_height`, `foothold`), does it lower the ceiling (`overhead`), does it close a side (`leaves`)? Then a test
  like `nobody_walks_through_a_railing`.
* **A new rule for bodies** (ice, mud, a current): in `slide`, which people, animals, thrown things and the player all go
  through; and its price in `step`.
* **A new way of getting about** (a rope, a lift): a `Gait` at the end, where `step` or `path` offers it and at what cost, the
  stance and the push it takes in `go`.
* **Somebody who moves differently:** their own `Legs`, in `Stage::legs`. (`jump` is for sound legs, `arms` for those who
  get up a step on hands and knees; a bound person has neither, one on a chain has both.)

## Do not

* move a body by writing its `pos`, except where `room_for` or `step_off` says there is room.
* send somebody to a point picked at random without asking `handy` first. Two metres off is often the other side of a
  wall, or the roof outside the window; they will try, fail, and give up what they came for.
* look somebody up on the map of the town they are *from*. Half the people in a market are visitors: `Land::map_at` is
  the map of where they are standing. (`embody` once put visitors on the roof for that reason.)
* make up a height. `Land::level` is how high one stands at a spot, `Land::street_by` the nearest dry street, and
  `open_country` a place in the fields that is neither water nor somebody's plot. (Traders once came home into the ground.)
* make a search longer to find a way in a large building. Draw the stairs so that `one_finds_the_way_about_a_large_house` finds them.
* make a search longer to find a way that is not there. Ask `lost` (below) why it is not.
* give `step` a rule the body does not obey, or the body one that `step` does not know.

## When somebody is stuck

```bash
cargo run --release -p bloom_core --example lost -- 5 16 0          # seed, days, people
cargo run --release -p bloom_core --example lost -- 5 1 0  10661 82 10090  10656 77 10087
```

The first lists every journey that failed in so many days: what somebody like that can find from there, whether a bolder
or better-equipped person would have made it, and their last few seconds. At the end it names anybody who came into view
somewhere without a way out, who moved without going there, or who thinks they are held. The second draws the ground round a spot, floor by floor, with the places to be there and the way to the other.
Towns lose no journeys at all, or a handful in thousands (a crowd round the bar at supper); if one loses more, something
above has stopped being true. Three questions find most of it: does the search say there is a way (then why does the body
not follow it)? Did they ever have a way out (then who put them there)? Is it one person over and over (then what is wrong
with *them*)?
F7 shows the same count in the game.

## Tests

`cargo test -p bloom_core -- life::space life::stage civ::ways`. The last walks into every room of every building of every
people; the second gets people out of canals, off shelving shores, and up a step with a broken leg.
