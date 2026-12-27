# Animals, and the machines that farm people

**Code:** what there is and what people do with it, `life/beast.rs`; what each kind is like, `life/beast/nature.rs`; who
lives where, `life/beast/web.rs`; the land as an animal sees it, `life/beast/lay.rs`; what it notices and wants,
`life/beast/wits.rs`; how it gets about, `life/beast/ways.rs`; what people make of it, `life/beast/folk.rs`.
**Bodies:** `world/fauna.rs`, and under it `world/fauna/book.rs` (a page for every kind), `world/fauna/four.rs` (four
legs), `world/fauna/horn.rs`, `world/fauna/wing.rs`, `world/fauna/odd.rs` (fish, snakes, insects, swarms),
`world/fauna/pelt.rs` (hides), `world/fauna/shop.rs` (the tools they are cut with). How they move: `anim/beast.rs`.
**On screen:** `bloom_godot/src/flock.rs`, `bloom_godot/src/herd.rs` (machines), `godot/shaders/beasts.gdshader`.
**Heard:** `sound/voices.rs`; who sings where and when, `choir` in `life/beast/web.rs`.
**Machines:** `tools/blender/machines.py` and `tools/blender/kit.py`; their works, `civ/husk.rs`.

## The idea

An animal is a few numbers and a few needs. The numbers (how high the belly hangs, how long the neck is, what horn it
has) make a body; the genes make the coat; the needs (hunger, thirst, sleep, company, not being eaten) make a day.
Nobody writes down what a herd does. Each of them keeps its distance from its neighbours, goes the way they go and does
not let itself be left behind, and that is a herd.

Creatures share numbers with people from `BEAST0` up, so anything that takes an `Id` can take either; `is_beast` tells
them apart.

## How it works

**Who is there.** `life/beast/web.rs` keeps a table for every kind of country: which animals, how many to the square kilometre, and
for its waters another. `stock` looks at the squares of country near the player that have had no company yet and calls it
up by chance from that table: so many herds, with their young if it is the season for young, asleep if it is not their
hour, and never before somebody's eyes. There are at most `MOST` wild ones about.

**How many there are.** For each range (`RANGE`, a valley) where somebody has interfered, `Wild` keeps a number for each
kind and `live_a_day` moves it: grazers grow towards what the grass will bear, hunters towards what the grazers will
feed, slowly. Shoot all the wolves of a valley and there are no wolves there next month, more deer next year, and wolves
again after that, because they come over the hill. A range nobody has touched is not kept at all.

**What it wants.** `look_about_beast` (every few steps) finds what is worth running from or worth eating: by sight, before
it and not behind; by scent, down the wind; by ear. Fear goes from one to the next, a little weaker each time, so it
crosses a herd like a wave. `choose` (now and then, when nothing presses) weighs needs against the hour and the season
and picks a place out of `Lay`, a coarse map of where grass, cover, water and crops are.

**How it goes.** `animal` in `life/beast/ways.rs` turns the wish into a direction, bends it by the company it keeps, feels ahead for
walls, water and drops, and moves the body by the same rules as anybody else. Whoever is far off lives in longer steps.

**How it looks doing it.** `shapes` says what is to be seen of each. The bridge gives every kind one draw: all its bodies
in one buffer, bones in a texture, a hide each. `Walker::step` plants feet on the ground there is, picks the gait
from speed and leg length (a mouse gallops at a pace an elephant strolls), bends legs to steps and slopes, beats and folds
wings, turns necks and ears. Hides are painted on a thread of their own.

**The frightening ones** live by the same tables. What the Blight, the bone waste, the rust and the burning
mountains have in them eats something and is eaten by something; most of them want nothing of people but their blood,
or their boots. None of them is a machine.

**Machines** come at night to towns whose `culled` number is due. They take grown people from the edges, never anybody
under eighteen, and carry them to the works, where a person's `Role` becomes `Stock` until somebody lets them out.

## Adding to it

**An animal:**

1. a line at the **end** of `kinds!` in `life/beast.rs`: size in metres, strength, speeds, courage, herd, food, what it
   gives, its voice; then `cargo run -p bloom_core --example ledger`;
2. what it is like, at the end of the table in `life/beast/nature.rs`;
3. its body in `world/fauna/book.rs`: `Four` for legs, `Bird` for wings. Look at it with
   `cargo run -p bloom_core --example beasts -- out.png names=moose doing=graze strip=6`;
4. where it lives, in `dwellers` or `swimmers` in `life/beast/web.rs`. A test says if it would starve there;
5. its voice in `voice` in `sound/voices.rs`, and how far that carries. A test says if it has none.

**A machine:** a line with `machine` true, a `.glb` of the same name in `godot/assets/machines/` made with
`tools/blender/machines.py` (joints are found by name and moved by `pose_machine`), and what it does in `engine`.

## Do not

* put a kind anywhere but at the end of `kinds!`: saves count by it;
* give an animal a mind of its own in `life/beast/ways.rs`. If it should behave differently, it has a different nature;
* let a hunter take a child. `look_about_beast` and `bite` see to it, and so must whatever is added.

## Tests

`cargo test -p bloom_core --lib life::beast world::fauna anim::beast`. `cargo run -p bloom_core --example wild` watches
a piece of country without drawing it, or lets years go by over a valley.
