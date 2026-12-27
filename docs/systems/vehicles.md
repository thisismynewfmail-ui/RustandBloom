# Cars, carts, bicycles and boats

**Code:** what there is, `life/drive/makes.rs`; how it moves, `life/drive/motion.rs`; one of them and all of them,
`life/drive/fleet.rs`; streets as a driver sees them, `life/drive/road.rs`; journeys nobody is watching,
`life/drive/trip.rs`; standing, rolling and running into things, `life/drive/roll.rs`; people at the wheel,
`life/drive/chauffeur.rs`; ambulances sent for, `life/drive/calls.rs`; the player's hands, `life/drive/ride.rs`; tied
together in `life/drive/mod.rs`. Bodies, `world/wheels.rs` and `world/carts.rs`. On screen, `bloom_godot/src/wheels.rs` and
`bloom_godot/src/fumes.rs`; for the scripts, `bloom_godot/src/drive.rs`. The dashboard, `godot/scripts/ui/dash.gd`; the eye and
the keys, `godot/scripts/player.gd`; engines and tyres one hears, `godot/scripts/sounds.gd`.
**Seen in the game:** anything with wheels, anywhere. E gets in. F7 says who drives the nearest one, where to, and what
is stopping them.

## The idea

There are no pictures of cars. Whatever has wheels, and the rowing boats, is a `Vehicle`: one can get into it, drive it, put
things in the back, fill it up, break it, mend it, lock it and steal it, and so can the people of the world, who own most
of them.

The builders still put down `CAR`, `BICYCLE`, `CART` and `BOAT` as furniture, because saved worlds and house plans are full of
them. `Store::insert` takes them out of the furniture as the ground arrives and lays them aside (`Column::wheels`);
`Fleet::wake` makes one vehicle of each, once, under the number the prop had. `Fleet::stock` adds what people of the motor
peoples keep by the kerb and what the watch, the hospital, the fire house and the post office have.

`Spec` is the one place that says how big a thing is, in texels from the ground under its middle: `world/wheels.rs` builds
the body to those numbers and `life/drive/motion.rs` moves and bumps it by them. What is seen and what is run into cannot come apart.

## How it moves

`Motion::step`, twenty times a second, whatever the kind:

1. `Lie::look` sorts the ground round it into tops to roll over and walls. A wheel is let down on the tops along its own
   line (`Lie::feel`), so it feels a step before it reaches it. Half a block is a kerb; more is a wall.
2. Springs hold the body over its wheels. Weight goes to the front when it brakes and to the outside in a corner.
3. Each tyre pushes with no more than its load times its grip. `skin` says what grip a block gives; rain and frost take
   away from it (`Sky`), sand and mud hold it back.
4. The hull is moved in small steps and pushed out of every wall and every other vehicle it touches (`shove`), and turned
   by it. Each knock is a `Bang`: `Stage::crunch` makes a dent, a broken lamp, a sick engine of it.

What stands still sleeps: it is part of the ground (`Column::guests`), costs nothing, and everybody walks round it. `stir`
wakes it.

`Stage::crowd` is what happens to whoever is in the way. The harm is done by `wound`, like any other; it is remembered,
told and answered for like any other (`Deed::Hit`, `Deed::Killed`, `Deed::Wrecked` in [the law](law.md)). Those who see it coming
in time jump aside (`Stage::scatter`), and some only stand there.

## Who drives, and where to

`Society::journey` is asked by every errand how long it takes. If somebody owns something, may use it (`may_drive`, `fit_to_drive`:
nobody under eighteen is let near an engine), and it is quicker than walking, that is a `Trip`: to the car, along the streets to
a free kerb near the door, and the rest on foot. Out of sight that is all there is to it: the fuel is burnt and the thing
stands somewhere else.

In sight the same person walks up to it, gets in and drives (`Step::Board`, `Step::Drive`, `Auto`). The driver keeps to their
side, slows for corners, stops for whatever is ahead (`look_out`), leans on the horn, backs out of a dead end, and after enough
of that gets out and walks. Whoever drives out of sight becomes a sum again, and the other way about (`drive_out`, `drive_in`).
Never more than `TRAFFIC` of them move near the player, and nobody appears or arrives in front of anybody's eyes.

`road::Net` is made of the streets of the town plan and the tiles under them: nodes, links, and slots along the kerbs. Streets
may run at any angle, and a bend may be laid in as many short pieces as it takes: pieces that go on from one another are one
street (`Net::street`), two that cross share a node there (`meet`), one that stops short of another opens into it (`dead_ends`),
and what is left apart is joined over the grass (`tie`). A link is only there where the tiles really are road and no two of them
differ by more than half a block. If the traffic of a new sort of town misbehaves, draw it first:

```bash
OUT=/tmp/nets cargo test -p bloom_core drive::tests::draw_the_nets -- --ignored --nocapture
```

writes a map of every town, with its nodes red, its links yellow and its kerbs blue, and prints how much of each hangs together.

Taxis and couriers go on rounds (`round`). Carts go to work and to market behind a real horse or ox (`harness`; see
[beasts](beasts.md)). The watch takes its cruisers when it is called out. Somebody bleeding in the street and somebody else with a
handset is an ambulance (`ring_medic`).

## The player

`Aim::Wheels` in `life/hands.rs` says which one and which side; `wheel_verbs` what can be done there. Keys and leave are the same
question everywhere: `leave_to`. Anything else is theft, and it is `caught` that finds out who saw it.

The hands on the keys become `You::drive`. The scripts move an eye, not a car: `player_move` asks `Yard::perch` where the seat is on
screen just now, and the body, the arms on the wheel and the camera all hang on that. Passengers, riders and rowers are
posed by the same `Perch`.

## What is kept

`Books::fleet`, a `Ledger`: every vehicle that is not exactly as the world made it can be told from one that is, those that
are `gone`, and the trips under way. Whoever is driving in sight when the world is put away has arrived when it is opened.
A vehicle is saved by the name of its `Make`: rename none of them.

## Adding to it

**A kind.**

1. A line in `makes!`. Seats need somewhere for the feet; `everybody_fits` looks.
2. Its body, an arm in `build` in `world/wheels.rs`, or in `world/carts.rs` if nothing explodes in it. Every wheel, door, lamp and lid is a
   `Joint`; faces are lit by what `Lamp` they are. `helm_at`, `grips` or `stem_of` say where the hands go.
3. Who has one: `make_of` for what stands about, `stock` for a trade.
4. `tools/shot.sh out.png 1600x900 res://scenes/view.tscn -- exhibit=2 only=motor_garage wheels=1 make=your_kind turn=0.6` and look at it: from
   both ends, poor (`tier=0`) and rich, wrecked (`harm=1`), at night (`night=1`), and from its seat (`play drive=your_kind`).

**A surface.** An arm in `skin`.

**Something people use one for.** A weight on a goal; `journey` does the rest. Whatever they do in sight has its half out of
sight.

## Do not

* move a vehicle by its position. `stir` it and give it a speed, or `stand` it where nobody is looking.
* put one down in front of the player. `Fleet::watched` says what can be seen.
* add a field to `Prop` for any of this: props are saved by position. A vehicle has room for it.
* call the hulls boxes and be done: a cart is moved by its horse, and the horse has to fit round the corner too
  (`Spec::beasts`).

## Tests

`cargo test -p bloom_core -- drive:: world::wheels world::carts`.

On a flat field (`life/drive/tests.rs`): it settles, steers, stops, climbs a kerb and no wall, goes through nothing at top
speed, slides on ice, floods; a bend is one street however it is laid. In a town (`life/drive/street.rs`): a picture of a car
becomes one car, somebody drives to a door and gets out, whoever is run over is hurt and was seen to be, an ambulance comes,
no child drives, and a hundred parked cost nothing.

`cargo run --example traffic -- 5 3 capital 4 9` watches four minutes of a town's traffic and says what held everybody up;
`TRACE=<number>` follows one of them. The drill (`godot/scripts/drill.gd`) puts one down beside the player and does with it
everything there is a key for.

Pictures: `play drive=city_car` sits down in one (`lamps`, `go=2` seconds of the pedal, `chase=1`, `side=60`), `play street=6
traffic=3` stands on a pavement until so many are to be seen. Both are in `godot/scripts/game.gd`.
