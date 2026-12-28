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
hour, and never before somebody's eyes, nor on a roof (`in_the_open`). There are at most `MOST` wild ones about, and `OVER` more, in all, while day and night
change places (`settle_wild`): whoever is out of their hour and has a hole to go to goes there as soon as nobody is near, and whoever
slept until now comes out, except where the last lot of them is still about. A company in seven stays out, another one each day
(`lingers`), so that a fox is met with at noon as well; and so does one that limps, for somebody may be following it.

**Day and night.** At dawn and at dusk the shift changes (`Stage::shift`): whoever sleeps by day and was not there comes out, by
the same table and out of sight, and what has gone to its burrow is taken off the stage when nobody is looking. So the woods
have other animals in them at midnight than at noon.

**How many there are.** For each range (`RANGE`, a valley) where somebody has interfered, `Wild` keeps a number for each
kind and `live_a_day` moves it: grazers grow towards what the grass will bear, hunters towards what the grazers will
feed, slowly. Shoot all the wolves of a valley and there are no wolves there next month, more deer next year, and wolves
again after that, because they come over the hill. A range nobody has touched is not kept at all.

**What it wants.** `look_about_beast` (every few steps) finds what is worth running from or worth eating: by sight, before
it and not behind; by scent, down the wind; by ear. Fear goes from one to the next, a little weaker each time, so it
crosses a herd like a wave. `choose` (now and then, when nothing presses) weighs needs against the hour and the season
and picks a place out of `Lay`, a coarse map of where grass, cover, water and crops are.

**Who gets eaten.** A hunter picks from what it could manage (`fair_game`): the slow, the small and the one that strays. It goes up to it at
a crawl and stands still whenever the other looks up; a pack comes round the sides. From near enough it rushes, faster for the first few seconds
than anything that runs away, and after that it is a matter of wind. The others have eyes, ears and noses: whoever comes with the wind
is noticed. What has taken to the air is let go. Most hunts come to nothing, and a hunter that has missed rests before it tries again.

**How it goes.** `animal` in `life/beast/ways.rs` turns the wish into a direction, bends it by the company it keeps, feels ahead for
walls, water and drops, and moves the body by the same rules as anybody else. Whoever is far off lives in longer steps.

**How it looks doing it.** `shapes` says what is to be seen of each. The bridge gives every kind one draw: all its bodies
in one buffer, a hide each, and on one sheet of numbers for all of them the light they stand in, how wet or white
they are, and their bones. `Walker::step` plants feet on the ground there is, picks the gait
from speed and leg length (a mouse gallops at a pace an elephant strolls), bends legs to steps and slopes, beats and folds
wings, turns necks and ears. Feet leave prints in snow and sand like anybody's. Hides, and every voice, are made on
threads of their own: until a hide is dry the animal is not shown, and until a voice is ready it is not heard.

**What it sounds like.** `voice` in `sound/voices.rs` makes each call out of a throat (cords that beat unevenly, a pipe that
rings in two or three places); `LIKE` lends one kind's voice to another, higher or longer. `carry` is how far off it can
be heard. `talk` in `life/beast/ways.rs` says when: finches at dawn, frogs at dusk and in the rain, elk in autumn, wolves
together. `choir` is everybody else, who is not on the stage at all, and `from_afar` is somebody over the hill.

**What people do about it.** `meet_beast` in `life/beast/folk.rs`: whoever sees something dangerous runs, or stands, and says
so; it is remembered as a `Deed::Beast` and told to others like any other news, and whoever has been told is afraid sooner.
Farmers and herders shout deer out of the crops. Hunters with a bow or a gun use it. What a hunter brings home while nobody
is looking (`bagged`) is missing from the valley, and the notice board asks for what lives nearby (`nuisance`).

**What is kept** has a middle and a width to live in (`home`, `pen`). A goad with current in it sends one that has got out back there, and that is
where it lives still when it stops running; those that were at home stay out of it (`goad`). What the player drives off lives where it stops.

**The frightening ones** live by the same tables. What the Blight, the bone waste, the rust and the burning
mountains have in them eats something and is eaten by something; most of them want nothing of people but their blood,
or their boots. None of them is a machine.

**Machines** come at night to towns whose `culled` number is due. They take grown people from the edges, never anybody under
eighteen, and carry them to the works, where a person's `Role` becomes `Stock` until somebody lets them out. `raiders`
sends some for the player now and then, between nine in the evening and half past four, more often the nearer the works
lie; if any set out, there is a sign of it first for whoever stands under the open sky (`forebode`, on
[tidings](tidings.md)). A player who is held can tear free (`struggle`), or hang as still as they can: after five seconds
without turning their head it may lose count of them, set them down and have no use for them for a while (`Kept`, in
`life/keep.rs`), unless they run. One who is carried off wakes in a pen some hours later, without weapons or tools (`tagged` in `bloom_godot/src/ask.rs`).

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
* let anything bite a child. Nothing picks one, and `bite` refuses whoever sent it; a test holds it to that.

## Tests

`cargo test -p bloom_core --lib -- life::beast world::fauna sound::voices`: every kind has a body that stands, a hide, a voice,
something to eat and somewhere to live; and in no country does anybody die out or overrun the place, in twelve years, from
half, from double, or from nearly none. Nor does a place fill up with those who come out at dusk, however early somebody goes to
bed there; and nobody is set down in a tree, with snow on it or without, or on the roof of a house.

`cargo run -p bloom_core --example wild` watches a piece of country without drawing it and says who is about, what
they do and what it costs, who hunted whom and how it went (`tell=hunts`), or lets years go by over a valley.
The land it uses has one hamlet in the furthest corner (`wilderness`): a world with no people at all in it does not work. `--example voices` writes the voices out as files.
