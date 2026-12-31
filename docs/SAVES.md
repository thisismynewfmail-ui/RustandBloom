# Saved worlds, and changing the game without losing them

**Code:** `save.rs`, `civ/atlas.rs`, `ledger.rs`; and `llm/agent/keep.rs`, for the folders of whoever has a model for a mind.

A world is a folder. Everything a person might want to read is plain text.

| File | Holds | Read by |
|---|---|---|
| `world.json` | the title page's card, the seed, `version` | name |
| `history.json` | six centuries | name |
| `society.json` | the `Books`: clock, towns, minds, errands, ropes, leashes, capsules, switches, the places one has been to; every letter there is (`desk`), and whatever has been read (`library`); every [scrap works](systems/scrap-works.md) as it stands, with everybody in it and its ledger... | name |
| `economy.json` | every business and home | name |
| `npcs/<town>/<id> <name>.json` | one person each; the dead lie in `graves` | name |
| `towns.lz4` | streets, plots and benches as they were first laid out | name |
| `land.bin` | ground somebody has changed, and its furniture | **position** |
| `weather.lz4` | the air over the whole continent, and the snow lying on it | name |

A second save writes only what has changed. Each file is written beside the old one and moved over it.

## The four rules

**1. A new field has a default.** In `Person`, `Books`, `TownState` and everything inside them, write

```rust
#[serde(default)]
pub crowded: f32,
```

and an old world opens with nobody crowded. Without it, no old world opens at all. If nought is not the
right start, name a function: `#[serde(default = "one")]`.

**2. What is saved by number is added to at the end.** Blocks, furniture, things, garments, beasts,
skills, goals and senses are written as numbers, and so are the kinds of buildings (a firm knows its house by one), the parts, finishes, quirks and stories a weapon
is put together from (`bloom_arms`), and an android's model, paint and boards (`droid/book.rs`, `droid/code.rs`). Put a new line in the middle of one of those tables and
every wall, pocket and wardrobe in every saved world turns into its neighbour. `ledger/` holds the lists
as they were promised, and `ledger::tests::nothing_has_been_renumbered` fails the moment one is broken.
After adding something:

```bash
cargo run -p bloom_core --example ledger
```

Never rename or remove an entry. If nothing should make it any more, stop making it, and leave the line.

**3. Enums that are saved by name keep their names.** `Deed`, `Role`, `Bearing`, `Voice`, `Goal` in an
errand. Add wherever you like; do not rename without `#[serde(alias = "OldName")]`.

**4. A person's number is not for ever.** When the player dies and takes up another life, two people change
places (`Society::inhabit` in `life/estate.rs`). Every saved field that holds an `Id` must be passed
through `re` there. Forget one, and somebody's sworn enemy becomes the player. An android and every part of one have such numbers
in them: `Droid::rename`, `Lump::rename`, and `Stage::inhabit` for whatever is lying about.

**5. What a world was never given, it is given once.** An old one is opened with everything in it that it had, and `Books` in `save.rs` says
what that was: `armed` for weapons that are one in particular, `droids` for androids, `heads` for whoever is in a lamp, `mills` for the scrap works under what used to be a yard (`life/mill/once.rs`). Where that is not set, they are made on opening, with dice that go by the
seed, so that it is the same ones every time until the world has been put away with them in it.

## Whoever has a model for a mind

Everybody for whom [True LLM Mode](systems/true-minds.md) has ever been switched on has a folder of their own, not in the world's but beside all the worlds: `agent_npcs/<world> - <id> <name>`.

| File | Holds |
|---|---|
| `config.json` | how it is switched for them, of which world they are, and what somebody may set by hand |
| `mind.json` | who they say they are, what they want, owe and have set going, what they think of whom, what is before them now |
| `memories.json` | everything they remember |
| `dialogue.jsonl`, `thoughts.jsonl` | every word and every thought there has been, a line for each. These two only grow |

They are written with the world, before `world.json` says that it is saved, and once more when somebody is switched on or off. If the lights go out in between, they know of a day the world has never had. So whatever is
later than the world's clock is put aside when it is opened (`rewind`), and nobody remembers what has not happened. A file that cannot be read is renamed, not thrown away. The folder is found by what stands in its
`config.json` (world, seed, number), whatever it is called. Throwing a world away in the game throws these away with it (`forget_world`). A new field in any of them has a default, like everywhere else, and one that holds an `Id` goes
through `minds_change_places`.

## Minds

A people's network is saved as rows of weights. `Net::fit` gives a net from an older game room for senses
and goals added since: what it had learned it keeps, and of whatever is new it has no opinion. This holds
only while both lists grow at the end (rule 2).

## Towns

Towns follow from the seed, the history and the town planner, and the planner is code. So that a new kind
of shop does not move every street in worlds already begun, `civ/atlas.rs` writes the towns down once,
with buildings, benches and street furniture **by name**. A world saved before that was so is laid out by
the planner as before, and written down at its next save. If you take a building out that a world still uses, it says
which, and does not open. New ones go to the end all the same: what a firm trades in is a number (`ledger/buildings.txt`).
That is why what has come to a people since stands in a second table (`since`, for example in `civ/own/hearth.rs`), behind everybody's first.

The inside of a building nobody has touched is drawn afresh each time from its plan, and a piece of furniture in it is
known by **where it comes in the list**: whoever sits in a lamp there is in "number seventeen". So

* what is new in an old recipe is set down **last** (`lately::arrive`, `Canvas::since`, the board by the door in `plan::build`);
* where something in the middle has to change, only the houses that need it are drawn anew. A home that came out without a bed is
  furnished again with one (`rooms::furnish_home`); any other comes out as it always did;
* `cargo run --profile quick -p bloom_core --example fingerprint` says which drawings have changed, and
  `civ::lately::tests::an_old_house_is_the_house_it_was` holds a few of them to it.

**One house is drawn anew in every world.** The scrap works is the same in every town, and full of machines and ways that have to fit it, so a world does not keep an old drawing of it. `DRAWN` in `civ/own/mill/numbers.rs` says which drawing this
is; a world that was saved with another number has the newest one put in its place when it is opened, once, and everybody and everything that was there is somewhere afterwards (`the_works_are_drawn_anew` in `life/mill/once.rs`). Whoever moves a wall, a stair,
a machine or a piece of furniture in it adds one. What goes on in it is saved by the **names** of stations, ways and options, never by their numbers (`Mill::names`): those names are for ever. A way that is shorter than it was when somebody
was put away on it has them at its end.

Where a number does move on, it is put right when the world is opened, or when somebody comes near: people's beds and benches are kept
by their number in the building, and `Society::mend_places` gives anybody whose bed has become a chair the nearest bed in the same house;
and for a head in a piece of furniture the place goes before the number (`Stage::what_holds`).

## The ground itself

Ground nobody has touched is not saved: it follows from the seed. `version` on the card says by which recipe. A world keeps
the one it was begun with for ever (`Map::of`, `world/old.rs`), so an old world that is saved by a new game still says 1.
Raise `VERSION` only together with a new recipe for the ground, and keep the old one.

## `land.bin`

The one file read by position (it is big, and mostly blocks). Do not add a field to `Prop`, `Patch` or
`Slab`. If a piece of furniture needs to remember something, keep it in a table of its own in `Books`,
under the prop's `id`, as `chests` and `beds` do.

## When you have changed something

1. `cargo test -p bloom_core -- save ledger civ::atlas life::estate`. The first puts a world away and opens it again, and
   looks at everything in turn. **Add your new field to what it checks.**
2. Keep a world saved before your change (they are in the worlds folder of Godot's user directory), and look at it:
   `cargo run --release -p bloom_core --example reopen -- "<folder>"` says whether towns, beds and benches are where they
   were; `godot --headless --path godot -- play open="<its name>" drill` plays in it.
