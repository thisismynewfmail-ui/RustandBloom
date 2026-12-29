# Carts, coaches, bicycles and boats

**Code:** what there is, `life/drive/makes.rs`; how it moves, `life/drive/motion.rs`; one of them and all of them,
`life/drive/fleet.rs`; streets as a driver sees them, `life/drive/road.rs`; journeys nobody is watching,
`life/drive/trip.rs`; standing, rolling and running into things, `life/drive/roll.rs`; people on the box and in the saddle,
`life/drive/driver.rs`; the player's hands, `life/drive/ride.rs`; tied together in `life/drive/mod.rs`. Bodies,
`world/carts.rs`. On screen, `bloom_godot/src/carts.rs` and `godot/shaders/carts.gdshader`; for the scripts,
`bloom_godot/src/drive.rs`. The eye and the keys, `godot/scripts/player.gd`; what one hears of them, `godot/scripts/sounds.gd`.
**Seen in the game:** by the kerb, at the market, down at the water. E gets on. F7 says who has the nearest one, where they are
going with it, and what is stopping them.

## The idea

**Nothing in the world has an engine and carries people about.** There are bicycles, handcarts, carts behind an ox or a horse,
coaches behind two, and rowing boats, and that is all the list there is (`makes!`).
(One of the bicycles has somebody in it, who has a say in where it goes: [made to go about](made-to-go-about.md).)

None of them is a picture. Each is a `Vehicle`: one can get onto it, drive it, put things in the back, break it, mend it, lend it
and steal it, and so can the people of the world, who own most of them.

The builders still put down `BICYCLE`, `CART` and `BOAT` as furniture, because saved worlds and house plans are full of them.
`Store::insert` takes them out of the furniture as the ground arrives and lays them aside (`Column::wheels`); `Fleet::wake` makes
one vehicle of each, once, under the number the prop had. `Fleet::stock` gives those of the street plans to whoever lives
nearest and could have one, on the first day.

`Spec` is the one place that says how big a thing is, in texels from the ground under its middle: `world/carts.rs` builds
the body to those numbers and `life/drive/motion.rs` moves and bumps it by them. What is seen and what is run into cannot come
apart. The beasts in front count (`Spec::beasts`, `Spec::fore`): a cart needs room for its horse.

## How it moves

`Motion::step`, twenty times a second, whatever the kind:

1. `Lie::look` sorts the ground round it into tops to roll over and walls. A wheel is let down on the tops along its own
   line (`Lie::feel`), so it feels a step before it reaches it. Half a block is a kerb; more is a wall.
2. The bed rides over its wheels. Weight goes to the front when it is held back and to the outside in a bend.
3. Each wheel holds on with no more than its load times its grip. `skin` says what grip a block gives; rain and frost take
   away from it (`Sky`), sand and mud hold it back.
4. The hull is moved in small steps and pushed out of every wall and every other vehicle it touches (`shove`), and turned
   by it. Each knock is a `Bang`: `Stage::crunch` makes a dent, a broken lantern, a cracked axle of it.

A wagon's front axle swivels under the box, so at a walk a team is led round tightly (`Motion::reach`). Even so nobody turns round in a
street with a beast in front (`WITH_A_TEAM`): they go round the block, or on foot if there is no such way, to the next town as to the next
corner (`Society::way`). Everybody else begins to turn well before the end of the street (`Net::lanes`).

A boat is rowed: a stroke is a pull and a rest, and one oar alone turns it (`Motion::row`).

What stands still sleeps: it is part of the ground (`Column::guests`), costs nothing, and everybody walks round it. `stir`
wakes it.

`Stage::crowd` is what happens to whoever is in the way of the wheels, or of the hooves in front of them. The harm is done by
`wound`, like any other; it is remembered, told and answered for like any other (`Deed::Hit`, `Deed::Killed`, `Deed::Wrecked`
in [the law](law.md)). Those who see it coming in time jump aside (`Stage::scatter`), and some only stand there.

## Who drives, and where to

`Society::journey` is asked by every errand how long it takes. If somebody owns something, may use it (`may_drive`,
`fit_to_drive`), and it is quicker than walking, that is a `Trip`: to where it stands, along the streets to a free kerb near the
door, and the rest on foot. Out of sight that is all there is to it, and the thing stands somewhere else afterwards.

In sight the same person walks up to it, gets on and drives (`Step::Board`, `Step::Drive`, `Auto`). They keep to their side,
slow for corners, stop for whatever is ahead (`look_out`), ring if they have a bell, back out of a dead end, and after enough of
that get down and walk. Whoever drives out of sight becomes a sum again, and the other way about (`drive_out`, `drive_in`).
Never more than `ABOUT` of them move near the player, and nobody appears or arrives in front of anybody's eyes. Whoever is there
by the books, and one stands just where they are to draw up, goes round the block (`roll_on`) and comes up the last of the road
from where one does not see them begin. While hours go by at once (`let_pass`) nobody is looking, and they are simply there.

`road::Net` is made of the streets of the town plan and the tiles under them: nodes, links, and slots along the kerbs. Streets
may run at any angle, and a bend may be laid in as many short pieces as it takes: pieces that go on from one another are one
street (`Net::street`), two that cross share a node there (`meet`), one that stops short of another opens into it (`dead_ends`),
and what is left apart is joined over the grass (`tie`). A link is only there where the tiles really are road and no two of them
differ by more than half a block. The plan is read in one place only (`Cell`), and read again when the town has got more streets. If a new sort of town gives drivers trouble, draw it first:

```bash
OUT=/tmp/nets cargo test -p bloom_core drive::tests::draw_the_nets -- --ignored --nocapture
```

writes a map of every town, with its nodes red, its links yellow and its kerbs blue, and prints how much of each hangs together.

Couriers, porters and traders with a bicycle go on rounds (`round`). Carts go to work and to market behind a real horse or ox
(`harness`; see [beasts](beasts.md)). Once a night what was left about is fetched home and mended, for money (`carts_home`).

## The player

`Aim::Wheels` in `life/hands.rs` says which one and which side; `wheel_verbs` what can be done there. Whether one may is the same
question everywhere: `leave_to`. Anything else is theft, and it is `caught` that finds out who saw it. Somebody who likes the
player enough lends them theirs for a day (`Ask::Borrow` in `life/talk.rs`).

The hands on the keys become `You::drive`. The scripts move an eye, not a cart: `player_move` asks `Yard::perch` where the seat is
on screen just now, and the body, the hands on the reins and the camera all hang on that. Passengers, riders and rowers are
posed by the same `Perch`.

## What is kept

`Books::fleet`, a `Ledger`: all of them, those that are `gone`, and the trips under way. Whoever is driving in sight when the
world is put away has arrived when it is opened. A vehicle is saved by the name of its `Make`: rename none of them.

## Adding to it

**A kind.** Not one with an engine.

1. A line in `makes!`. Seats need somewhere for the feet; `everybody_fits` looks.
2. Its body, an arm in `build` in `world/carts.rs`. Every wheel, door and tailboard is a `Joint`; a face with the mark `LANTERN` is
   lit when the lantern is. `Yard::perch` says where the hands go.
3. Who has one: `make_of` for what stands about.
4. `tools/shot.sh out.png 1600x900 res://scenes/view.tscn -- exhibit=0 only=stable wheels=1 make=your_kind turn=0.6` and look at it:
   from both ends, poor (`tier=0`) and rich, wrecked (`harm=1`), at night (`night=1`), and from its seat (`play ride=your_kind`).

**A surface.** An arm in `skin`.

**Something people use one for.** A weight on a goal; `journey` does the rest. Whatever they do in sight has its half out of
sight.

## Do not

* move a vehicle by its position. `stir` it and give it a speed, or `stand` it where nobody is looking.
* put one down in front of the player. `Fleet::watched` says what can be seen.
* add a field to `Prop` for any of this: props are saved by position. A vehicle has room for it.

## Tests

`cargo test -p bloom_core -- drive:: world::carts`.

On a flat field (`life/drive/tests.rs`): it settles, steers, stops, climbs a kerb and no wall, goes through nothing at top
speed, slides on ice, floods; a bend is one street however it is laid; a day of journeys. In a town (`life/drive/street.rs`): a
picture of a cart becomes one cart, somebody drives to a door and gets off, whoever is run over is hurt and was seen to be, and
a hundred at rest cost nothing. A cart that stands facing the end of a street is asked the way to the next town, and has none (`life/drive/trip.rs`).

`cargo run --example roads -- 5 1 capital 4 9` watches four minutes of a town's streets and says what held everybody up;
`TRACE=<number>` follows one of them. The drill (`godot/scripts/drill.gd`) puts one down beside the player and does with it
everything there is a key for.

Pictures: `play ride=coach` sits down in one (`lantern`, `go=2` seconds onward, `chase=1`, `side=60`), `play street=6 carts=2`
stands on a pavement until so many are to be seen. Both are in `godot/scripts/game.gd`.
