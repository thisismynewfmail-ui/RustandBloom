# Adding things without breaking things

## Seven rules

1. **The simulation decides; the screen shows.** Anything that is *so* lives in `rust/crates/bloom_core` and
   has a test. `bloom_godot` translates. `godot/` draws and listens. If a rule matters (who may be hugged,
   who may be collared), the core refuses; the button merely is not there.
2. **What is saved by number grows at the end.** After adding to such a table, run
   `cargo run -p bloom_core --example ledger`. New saved fields have a default. See [saves](SAVES.md).
3. **Nobody is told what they could not know.** People act on what they have seen, been told or remember.
   Do not reach past them into `Society` for the truth.
4. **On the stage and off it are the same life.** Near the player somebody walks their errand; out of sight
   the diary does it by arithmetic. Whatever you give one, give the other: `Stage` and `Society` each have
   their half of every system. Test the seam: `dismiss` somebody in the middle of it, `advance`, look.
5. **No scripts.** Do not make a thing happen because another thing happened. Change what somebody senses,
   feels, wants or knows, and give them one more thing they could do about it, with a weight.
6. **Under-18s** take no part in romance, clothing toggles, imported skins, restraint or harvest horror.
   `Person::adult` is asked in the core, at the place where it would happen. A new system that touches any of
   that asks too, and has a test that says so.
7. **The main thread never waits.** Calls made every frame use `sim.stage.try_lock()` and make do without.
   Work of more than a millisecond goes on a thread from `crew::run`.

## Which files does a new system touch?

Say, letters that people write to one another ([this is how it was done](systems/written-things.md)):

| | |
|---|---|
| `life/post.rs` | the system: its structs, `impl Society` for out of sight, `impl Stage` for in sight, its tests |
| `life/mod.rs` | `pub mod post;` |
| `life/person.rs` | what each person carries of it, `#[serde(default)]`; and in `folk::newborn` |
| `life/mind.rs` | if they may *want* to: a `Goal`, and its weight in `weigh` (letters need none: people write in passing) |
| `life/society.rs` | where it happens for people out of sight: `finish_after`, the nightly round |
| `life/stage.rs`, `life/live.rs` | a `Step`, scripted in `script`, played each tick |
| `life/talk.rs` | a `Topic`, and lines |
| `llm/prompt.rs`, `llm/tools.rs` | what a model is told of it, and a tool to do it with |
| `save.rs` | its books, with a default, and a line in the save test |
| `life/estate.rs` | `re` for every person's number it keeps |
| `life/tidings.rs` | if somebody can be seen doing it, a word for it in `doing`; what the player is told goes through `toast` |
| `bloom_godot/src/` | a `#[func]` to ask, in a file of its own |
| `godot/scripts/` | something to look at |
| `docs/systems/written-things.md` | a page |

Small additions touch one table. Those are below.

## Recipes

### Things in the world

Whatever is added here is to be had in creative mode at once, on the page of the bag that has everything, next to what is like it. Somewhere else, or behind the same
corner as something: a name in `SORTED` in `life/plenty.rs`: [creative mode](systems/creative-and-switches.md).

**A block.** A line at the end of `blocks!` in `world/block.rs`: name, kind, textures (top, side, bottom),
light it gives, seconds to break by hand, flags (`ROCK`, `WOOD`, `SOIL`... decide which tools work on it and
how it sounds), beauty, cost. A new texture is a painter in `textures!` in `world/tex.rs`. Then the ledger.

**Furniture or goods.** A line at the end of `props!` in `world/props.rs`: name, what it is *for* (`Use`),
whether it can be carried, whether it is solid, size in texels, value, beauty, tags, which peoples and
classes have it (`{ALL 0 4}`), and the function in `world/goods/` that builds it out of boxes. The tags are
what rooms ask for (`w:=bed` in `ROOMS`): give it the right one and it turns up wherever it fits, and what it
is for makes the player and everybody else use it. It is an item too, by itself. Look at it on a sheet
(`cargo run -p bloom_core --example goods`), then the ledger. All of it: [props](systems/props.md).

**A thing for the pocket.** A line at the end of `things!` in `life/item.rs`: name, kind, stack, value, weight,
two colours. Its shape is an arm in `thing()` in `world/things.rs` (texels, handle at the origin, working end
up), or, for what goes into weapons, a few solids on the gunsmith's bench and a line in `how` in `world/rounds.rs`; the picture
in the bag is taken from the shape. If it is a tool that does something new, a `Tool` and
an arm in `place` or `attack` in `bloom_godot/src/play.rs`.

**A weapon: a part, a finish, a maker, a kind, a kind of harm.** [Weapons](systems/weapons.md) has a recipe for each.

**A recipe.** A line in `recipes!` in `life/item.rs`: bench (0 for by hand), what it takes, what it makes,
seconds, skill.

**A garment.** A line at the end of `defs!` in `body/wardrobe.rs`: slot, form, cut, cloth, colours, patterns,
who wears it, tags, formality, warmth, protection, price. The cut fits every body; people reach for it by its
tags. A length for `skirt` in its cut is all it takes to make it hang: [cloth](systems/cloth.md). Never remove or
loosen the inner slots.

**A creature.** A line at the end of `kinds!` in `life/beast.rs`, what it is like in `life/beast/nature.rs`, its body in
`world/fauna/book.rs`, where it lives in `life/beast/web.rs`, and its voice in `sound/voices.rs`; a machine needs a model instead:
see [beasts](systems/beasts.md).

### Places

**A kind of building.** A line in `arch!` in `civ/arch.rs` (anywhere: towns are saved by name): size, storeys,
wealth, massing, plan of rooms, staff, features, yard, which peoples build it. Say how many a town wants in
`NEEDS` in `civ/town.rs`, and what it is good for in `serves` in `life/society.rs`. A test builds every
building for every people and walks into every room.

**A room.** A line in `ROOMS` in `civ/arch.rs`: what goes along the walls, in the corners, in the middle, by
purpose; the notation is on the page about [props](systems/props.md). Name it in a plan. If it has a bench nobody works at yet, see *a trade*.

**A way to dress a wall, or the sign a trade hangs out:** [facades](systems/facades.md).

**A structure only one people builds:** [own structures](systems/own-structures.md).

**Something in the scrap works: a station, something else a station can do, a way, a lamp, a page:** [the scrap works](systems/scrap-works.md).
**Another machine with somebody's head in it, or something else that one can do:** [machines with heads](systems/machines-with-heads.md).

**A people.** The largest job there is: palette and habits in `civ/style.rs`, outsides in `civ/face/mod.rs`, names in
`civ/names.rs`, where they settle in `civ/history.rs`, looks and genes in `life/folk.rs`, a voice in `VOICE` in `llm/prompt.rs`, greetings
and folkways in `life/talk.rs` and `life/patter.rs`, manners in `life/passion.rs`, wardrobe tags, music in
`sound.rs`. Search for `KURO` to find every place one is mentioned.

### People

**A trade.** `Role` in `life/person.rs` (by name, so anywhere), its `title`, `shift` and `skill`; `role_at` in
`life/folk.rs` ties it to a bench; `labour` in `life/market.rs` says what a day of it makes; `labour_act` in
`life/sense.rs` what the hands do; `trade` in `life/patter.rs` what they grumble about; `style_tags` what they
wear.

**Something to want.** A line at the end of `goals!` in `life/mind.rs` (words, hours, what an hour gives), its
weight in `weigh`, where it is done in `arrange` in `life/society.rs`, and what it looks like in `script` in
`life/stage.rs`. If a building serves it, `serves`. Then the ledger: minds are saved by position.

**A sense for the nervous system.** A word at the end of `SENSES` and its value at the end of `senses`, in
`life/mind.rs`; `NI` goes up by one. Then the ledger. The networks learn what to make of it.

**A persona word.** `folk::persona`; what it does in company is a line in `WORDS` in `life/presence.rs`; how
it talks, `has("word")` in `life/talk.rs`; how it dresses, `style_tags`.

**Something to remember of an event.** A `Deed`, with `weigh` (how it makes people feel about whoever did it,
and how much it is worth telling) and `verb`. Record it with `soc.deed(..)`, or `soc.wrong(..)` if somebody
ought to be told. Gossip, journals, news and the language model take it from there.

**A gesture, a feeling, a way of showing one:** [emotion](systems/emotion.md).
**Something new to say, ask or do with the hands:** [talking](systems/talking.md).
**Something new to notice about being held:** [awareness](systems/awareness.md).
**A crime:** [law](systems/law.md). **A kind of place to remember:** [memory](systems/memory-of-places.md).
**A small job that somebody who was made does all day:** a row in `ROWS`, [androids at work](systems/androids-at-work.md).

### The player

**A key.** A line in `COMMANDS` in `godot/scripts/prefs.gd`: it then appears in Settings and in the handbook, and can be
rebound. If it opens a screen, a line in `KEYS` in `godot/scripts/game.gd` does the rest, and the same key shuts it again.
Otherwise `e.is_action("yours")` in `_input` there, or `Input.is_action_just_pressed` in `godot/scripts/player.gd`.

**A screen.** A script that `extends Screen`, with `begin`, `paint` and perhaps `finish` and `key`; its name in
`SCREENS` in `godot/scripts/game.gd`; `game.open("name", {...})`. [Screens](systems/screens-and-bridge.md)
has the recipe, and [the interface](systems/interface.md) the kit and what the colours mean.

**Something handed to every player at the start.** A pair in `WELCOME` in `life/hands.rs`, at the end. Players who
began earlier get it when they come back.

**A switch in F6:** [switches](systems/creative-and-switches.md).

**A sound.** An arm in `make` in `sound.rs`, and its name in `Event::Sound { name: "yours", .. }`. A test fails if the
simulation asks for one nobody has made. What belongs to weapons is an arm of `recipe` in `sound/arms.rs` instead, and
stands in `common` if it has to be ready before a fight; how the work of a new maker sounds is in `hand` and `manner` there.
`cargo run --profile quick -p bloom_core --example hear` writes any of them to a file.

**A line at the upper left, or a new sort of line.** `toast` with a `Tone`: [tidings](systems/tidings.md).

**An icon.** Painted, a line in `EMBLEMS` in `world/emblem.rs`; flat, a line in `SHAPES` in `world/glyph.rs`. **A key, a
frame, any piece of metal.** An arm in `sheets` in `world/plate.rs`, and its name in `KINDS`. **A card for something the
body wants, a small plate for a state one is in, a key on a console, a mark on the maps.** All under
[the interface](systems/interface.md).

**Something in the handbook.** `PAGES` in `godot/scripts/ui/help.gd`. It is the one place where the game explains itself:
whoever changes what a key does, what stops bleeding or how money is earned changes the line about it as well.

### The language model

**A tool.** A line in `tools!` in `llm/tools.rs`, its arm in `act_on`, and when it is offered in `kit`.
**Something it should know.** A sentence in `card` (who they are), `scene` (what is round them) or `straits`
(the spot they are in) in `llm/prompt.rs`. Tell it only what the person knows.
**Something for whoever has a model for a mind** (something that reaches them, that they can do, are told or are asked): the recipes in [whose mind is a model's](systems/true-minds.md).

## Before you commit

```bash
cd rust
cargo test -p bloom_core
cargo run --release -p bloom_core --example hearts -- 5 0 town 3 11
```

Then the exact player for every people, the clumsy one for three, and a look at it with your own eyes:
[testing](TESTING.md).
