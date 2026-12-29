# Furniture, goods and what they are for

**Code:** `world/props.rs` (the table, what a use is, who has what, what moves), the shapes in `world/goods/mod.rs` (legs,
doors, cushions, candles to build with), `world/goods/plain.rs`, `world/goods/works.rs`, `world/goods/gear.rs` (what everybody
has), `world/goods/purse.rs`, `world/goods/small.rs` (poor, middling and rich), `world/goods/hearth.rs`, `world/goods/crown.rs`,
`world/goods/metro.rs`, `world/goods/kuro.rs`, `world/goods/grau.rs`, `world/goods/yuki.rs`, `world/goods/deep.rs`,
`world/goods/salt.rs`, `world/goods/ossu.rs` (one people's own), `world/goods/husk.rs` (the sheds), `world/goods/odd.rs` (what
nobody remembers buying), `world/goods/found.rs` (what stands where nobody lives), `world/goods/heads.rs`,
`world/goods/fitter.rs`, `world/goods/limbs.rs` ([what came with the androids](androids-places.md)), `world/goods/mill.rs` (desks, pegs and
shelves of the [scrap works](scrap-works.md)), `world/goods/slips.rs` (what is printed there); who does what with it, `life/handle.rs` (the player), `life/closely.rs` (the words),
`life/pastime.rs` (everybody else); rooms, `civ/rooms.rs` and `ROOMS` in `civ/arch.rs`; what moves, on screen,
`rust/crates/bloom_godot/src/quick.rs`.
**To look at them:** `cargo run -p bloom_core --example goods -- sheet.ppm 5 3 fits` draws everything Yukimori's rich would
have on one sheet (`rust/crates/bloom_core/examples/goods.rs`).

## The idea

A thing is a line in `props!`: its name, what it is *for*, whether it goes in a bag, whether it is in the way, its size, value
and beauty, what a room may ask for it as, who has it, and a function that builds it out of boxes. Nothing in the world is
there only to be looked at. If it is in the table, the player can do something with it that changes something, and so
can everybody else, and does.

## How it works

**Who has it.** `who` is a bit for each people, `tier` the poorest and the richest class. `fits` asks both. The common
purposes have a *form* for each purse, not a colour: rags in a corner, a rope bed, a panelled one, a four-poster, a bed of
state. A few pieces are tagged `odd`: they look like a lamp, a clock, a chair. The Husbandry made them. `choose` puts one in a
room about once in four hundred times it is asked, and never for want of anything better.

**Rooms ask for a purpose.** A recipe in `ROOMS` says `w:=bed` rather than `w:bed`, and `choose` finds a piece that these
people have, at their class, and that this room has not got yet. So no two bakeries are alike. The notation is at `parse`:

| | |
|---|---|
| `w: k: c: f: a: h: r: b:` | along the wall, in a corner, in the middle, across the front, on the wall, overhead, in rows, in booths |
| `=purpose`, `name`, `#station`, `lamp`; `a\|b` | what; or the first of several that these people have |
| `+` `~` | chairs or cushions drawn up to it |
| `*3` `&3` | three alike, three different |
| `?6` `@2` `<3` `^m` `^o` | six times in ten; from class 2; to class 3; modern peoples; the others |
| ` S:` | laid before everybody who sits at a table, in that order |
| ` T:` | stood about on whatever has a top; a cloth (`=cloth`) goes on first |

**What `fill` says.** Of food and drink, how much is left; 0 is dregs, `CLEAN` is washed up. Of everything else, whether it
is at rest (1) or in use (under a half): a tap runs, a drawer is out, a lamp is out. `GOING` is in use for a while: it is noted
in `Stage::going` and stops by itself. `AWAY` is in somebody's hand. Neither of those is ever saved (`Prop::at_rest`).

**For the player** `uses` lists what there is to do, `handle` does it, and `serves` says which needs it answers: all of it the
first time, less the sooner one is back. `by_hand` is the other button: what is in the hand is set down on the table one looks
at, or else eaten, read, played, smoked. `knock` is a blow: cups break, cones fly, odd things bleed. A `Stack` remembers in
`make` whose work a piece is and how good, so a gilt cup is still gilt on another table; and `whose` still says whose it is.

**For everybody else** the same `serves` decides. Whoever has nothing to do looks round (`diversion`): what is free, close, to
their taste, and answers what they are short of? They go there, use it with their own hands (`handling`), and what they
picked up is put down again on the nearest table. Lamps are lit at dusk by whoever is in. Out of sight
`Society::dabble` gives the same by and large, from what people of that sort have.

**What moves** is left out of the ground's mesh (`still`) and drawn part by part near the player (`quick` in the core, and
`rust/crates/bloom_godot/src/quick.rs`), the nearest hundred or so pieces for their size. `Motion::pose` says where a part is at
any moment: no mesh is built twice for a pendulum.

**What runs on somebody's head** is only a foot here (`world/goods/heads.rs`). All of it that moves is a machine that has been grown on to it, with a
rig and a score, and is used in another way than furniture: [machines that run on somebody's head](machines-with-heads.md).

## Adding to it

1. **A piece.** A function in the file of `world/goods/` where it belongs, of a `M`, a `Look` and a fill. Texels, 32 to the
   metre; origin at the bottom in the middle; the front looks to -z, the wall is behind it at +z. Then a line at the *end* of
   `props!`, with `{WHO lo hi}` and the function. `cargo run -p bloom_core --example goods -- sizes` prints the size to write
   in it. Then the ledger: `cargo run -p bloom_core --example ledger`.
2. **Something it does while it is used.** Look at `f`: under a half it is open, or running.
3. **Something that moves.** `m.quick(Motion::…, point, |m| …)`: what is built inside is loose, and moves about the point.
   `m.moves(running, …)` only while it runs.
4. **A purpose.** A tag. Any tag can be asked for in a recipe; `top` means that small things may stand on it.
5. **A use.** A variant of `Use`; what it is worth in `serves`; what one gets better at in `teaches`; what the body does in
   `gesture`; what one hears in `sound_of`; a `Verb` at the end of that table, offered in `uses` and carried out in `handle`.

## Do not

* change the order of `props!`, or put a field in `Prop`: both are saved by position.
* let two faces lie in one plane, or a box hang in the air. The tests look.
* give anything to the young that `props::grown` says is not for them.
* make a prop do something to the player only. `every_thing_is_of_use_to_people` will ask what it is to the others.

## Tests

`cargo test -p bloom_core world::props civ::rooms life::handle life::pastime`: that every people and class has a hundred things and
forty in a form of its own, that rooms can hold as many and do, that every thing does something for the player and for people;
a coffee picked up, set down, drunk, washed and broken; bread, a book, a lamp, a chair, a pipe, a fiddle; theft; an evening at
home; and nothing for the young that is not.
