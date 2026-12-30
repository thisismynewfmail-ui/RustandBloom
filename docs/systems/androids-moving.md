# How androids move

**Code:** `anim/servo.rs` (what one is made of, in the way it moves), `anim/habit.rs` (how each model goes about it, a row for every one), `anim/own.rs` (how something is told that they do),
`anim/common.rs` (what anybody does who is held), `anim/gait.rs` (getting about without two legs to do it on),
the rows of `IRON` in `anim/reel.rs` (current, and other blows), the last part of `clips!` in `anim/clip.rs` (what they do).
All of it runs inside `Animator::update` in `anim/mod.rs`, see [animation](animation.md).
**Seen without the game:** `cargo run --profile quick -p bloom_core --example droids -- out.ppm class=nandroid model=0 frames=10 act=Curtsy span=2.4`.

## The idea

A person is one piece and moves like it. An android is up to six pieces, and whoever made each of them had ideas about how a joint
ought to get from one place to another. So there are two things to it:

* **the head was taught** to hold a body in a certain way: square and quiet, or with a hip out, or with both hands at an apron
  (`BEARINGS`, a line for each class);
* **every part does as it is told in the manner of its own works** (`MOTORS`, by the class of the *part*). A labour robot's arm
  comes late and stops late, whoever's shoulder it hangs from. What is worn out sticks, trembles and lags, and nothing else does.

* and **the model** it was sold as has a way of its own: how fast, how large, what it looks at, how it hangs and how still, and one thing that only this one does
  ([below](#nobody-is-only-their-class)).

And when there are not two legs, there is another way of going (`gait`), which follows from what there is.

One rule holds everywhere: **what bears on the ground stays where it was put**, a hand as much as a foot, until it is taken up again.

## What the screen has to be told

`Drive::make`, a `servo::Make`. `Make::of(&droid, &cast)` makes one; it is small and takes no memory of its own, so it may be made
twenty times a second. Whoever has none was born, and not one line of this is run for them:
`servo::tests::nobody_born_is_any_different` holds that down.

| in it | what it does |
|---|---|
| `class`, `model` | how it holds itself, and whose ways it has: the class and the model of the **head** |
| `go`, `gear` | what it goes by: `Droid::go`, `Droid::gear` |
| `parts` | a `Fitted` for each seat, or nothing: whose works, what grade, how sound, how heavy |
| `servo`, `poise`, `tempo`, `ghost` | out of `code::Cast`: goes in steps; stands straighter; is quicker; does something, now and then, that nobody told it to |
| `charge` | under 0.14 it slows down and its lids sink |
| `on`, `boot` | off, it goes dark joint by joint; while `boot` runs out it comes round again |
| `left` | what is written for the right hand is done with the left (whoever has only the left does so anyway) |
| `held`, `turn` | of a head by itself: somebody has hold of it; and how it lies, if anybody knows better than what it has been seen to roll |

`Animator` works out the rest. It does not matter that the simulation says `Stance::Stand` to somebody without legs: `gait::bears` makes
of it what that body can do. Whoever only wants to know how high the eyes are asks `gait::stance_of`, which answers in the old words.

## Nobody is only their class

Five classes are five ways of moving, and the works have sold a good hundred models. So there is a row for every one of them (`Habit`), by the name that never changes
(`droid::Model::id`): `anim/habit/basic.rs`, `anim/habit/fembot.rs`, `anim/habit/nandroid.rs`, `anim/habit/labour.rs` and `anim/habit/service.rs`. What a row does not say is as the class has it, and the
first model of every class says nothing but its own gesture: by that one the class can be told. The head decides: whoever has got somebody else's body still does it as they always have.

| in the row | what it is |
|---|---|
| `pace`, `size` | how long whatever they do goes on, how long they rest from it, how fast it goes to and fro; how far they go in it, trunk and limbs. So many times what is usual in the class |
| `does` | what they would rather do about it when something has hold of them (`held::Effort`), and what they would not |
| `hangs`, `still` | how they hang there who do nothing, and how quietly |
| `eyes` | what they have eyes for, and for how many seconds at a time |
| `fear` | what fear makes of them: it freezes some, some shake, some fight, some turn to whoever is there, some do what they have always done, and some are the quieter for it |
| `walk`, `stands`, `idles`, `blink` | on their own feet: sway, bounce, stride, swing and width; how they stand; what they do with nothing to do |
| `dark` | which part of them goes later than usual when the current does, how slowly, and how they are in the end |
| `frame` | how soon a frame hangs still that they hang in, and how hard they jolt it |
| `often`, `winds`, `sees_it_coming` | how often they do what only they do; whether they run down and stop until somebody has turned the key; whether they begin with it a second and a half before something happens |
| `skirted` | the skirt they have on is a part of their body and does not give: their legs keep to it as to one of cloth |
| `own` | what only this one does |

**What only this one does** is told, in a few lines beside the row, by somebody who has a hundred words for it (`Own` in `anim/own.rs`): `nods`, `wrist`, `looks`, `lids`, `wait`. Every move begins now and takes as long as it says; `wait` lets time go by. It is
told anew every time, with dice of its own, so that it is never done twice alike; and it is carried out by the works of whoever does it: a basic humanoid goes there in a straight line and stops dead, a nandroid goes too far and comes back, a labour robot draws back first
(`GOES`). Whoever tells it asks what there is to do it with (`free`, `has`, `head()`, `stands()`), for the same thing is done on the rail with both hands in cuffs, on a shelf, on one's own feet, and by a head alone.
When a part of them is no good any more it sticks half way, goes back, and begins again there.

It is done now and then by whoever is held (a third of all that they do, and the likelier the longer it has not been done), by a head by itself every ten seconds or so, by whoever the simulation tells to (`Act::Own`: with nothing to do, between two jobs), and once in half a minute by
whoever has been standing about without anybody's having given them anything to do: behind a counter, at a kerb, in somebody's kitchen.

What goes on about them they know from `Animator::hears` (`own::About`): where whoever looks on has their eyes, who hangs before and after them, what is being done to somebody near by, where it is warm, and that something is about to happen, and when.

## Ways of going

| `Way` | who | how |
|---|---|---|
| `Legs` | two legs | as anybody walks, but each foot is put down as its own works do it (`TRAMPS`): flat, on the ball of it, like a crate |
| `Hop` | one leg | gathers itself, off, and lands; arms out; now and then nearly over, and a hop on the spot, or one that is as much a fall as a hop. A hand on whatever stands beside it at a height for a hand, and leaning over to it if it has to (`seek` feels for it with `Drive::ground`) |
| `Haul` | no legs, and under way | on its front, by its hands, one after another; with one arm, that one; a labour robot heaves with both. In jerks |
| `Stump` | no legs, and still | sits on the ends of its hips, so as to look people in the face, and props itself on whatever hands are not busy |
| `Roll` | tracks, wheels, a skirt, air | the body on top of it is left behind, leans into a turn, dips when it brakes, and comes to rest |
| `Trot` | paws | corner and corner when it hurries, one after another when it does not. Told to sit, it sits as a dog does |
| `Head` | only a head | looks about with its eyes, tips on the end of its neck, rocks when it is beside itself. Thrown, it rolls, and lies as it comes to lie |

**For whoever draws something that rolls.** A body without hips has no legs, but the bones for them are there, and turn: `ShinL`, `FootL` and
`ToeL`, and the same three on the right, each go round about their own joint, as often as the ground they have covered makes them at the
height that joint is above the ground. So a wheel belongs on whichever of them has its axle where the wheel's is. `ThighL` and `ThighR` stay
level with the ground while the body leans: that is for the frame of the tracks. Under `Gear::Skirt` the last of the three go round upright, as brushes do.
`Animator::rolled` says how far each side has run, for belts and for ruts.

## From one thing to another

Anything may be broken off at any moment for anything else: told to sit, to crawl and to stand again before it has done any of it, or with a leg
gone from one picture to the next. A pose need not care what came before it. `Animator::passes` sees that nothing is anywhere without having been in between, over the
ground and not through it; from its back onto all fours an android sits up first. A head that lies on something lies on it (`rests`).

## Going dark, and coming round

Each class loses its current in an order of its own (`GOES`): knees, waist, arms, neck, eyes. A nandroid folds up like a doll that has been
let go of; a labour robot's lamps go first and the rest of it sinks for two seconds; a basic humanoid locks its knees and its head drops.
They come round from the feet up (`COMES`), with a flicker in the eyes long before there is anybody there to see with them, and three blinks at the end.
`FaceState::power` dims whatever is lit on a face; what is only painted there stays.

That is the class. The row of the model says what goes later than usual, and how they are when it is over (`Dark`): the lamps of a lighthouse keeper are the last of him, somebody who was made to look one in the eye does it until there is nobody there, and one that goes by
clockwork stops wherever it is, and sinks only a good while after. What floats comes down with its rotors, and stands on what it has to stand on (`Hull::sunk`). Asleep, on the mains or on a chair, they nod a little of the way there, their lids come down after it, and what burns behind them goes up and down,
each at a pace of its own; whoever is spoken to is there again in a second.

## What they do

At the end of `clips!`, and anybody may do them who has the hands: `SeeHand`, `TryArm`, `MissArm`, `OffArm`, `OnArm`, `Serviced`, `PlugIn`, `Charge`,
`Behold` (a head in both hands), `TakeUp`, `Punt`, `Curtsy`, `Shelve`, `Dust`, `Wring`, `Wink`, `Scan`, `SelfTest`, `WristRound`. Where they take effect is
`Clip::beat`. The ones about an arm are written for the right hand doing it to the left arm; `Make::left` turns them round. While they
do them their eyes are on it by themselves (`watched`). `Make::idles` says what each model does with nothing to do: what its row says, and for a third of the time what only that one does (`Own`).

At work they do not go by the clock from one moment to the next (`Works::feels`): a basic unit does one thing, stops, and does the next; labour begins late and then with its whole weight; a nandroid is there at once, and waits; a
service machine goes round to the centimetre. How much of that is a matter of the row (`pace`), and no two strokes are quite the same. But where something is struck, and where it begins anew, they are all of them in time, for that is
when it is heard. Whoever does everything large also nods and bows large (`size`), unless there is something to be reached.

A head that is being held sits where `Animator::cradle` says. On a bench (`Stance::Lie`) `Serviced` is something else again: somebody pulls at
a wire, and a forearm goes up that nobody has told to (`benched`).

## What can be asked of it

| `Animator::` | |
|---|---|
| `has_arm`, `has_leg`, `has_trunk` | what there is of it; everything, of whoever was born |
| `whine` | how fast its joints are going, all told, for whoever wants to hear them |
| `stamp` | what the leg weighs that has just come down (`footfall`): over 20 kilos it is felt, and raises the dust (`godot/scripts/fx.gd`) |
| `put_down` | where that was, if it was not one of two feet |
| `power` | 1 on .. 0 dark |
| `hears` | what goes on about them (`own::About`): to be said whenever it changes |
| `telling` | are they in the middle of something that is told, and for how much longer |
| `tug` | what whoever hangs there does to whatever they hang in: how hard at each cuff, how they throw their weight, how far round they have turned (`held::Tug`). Whoever draws the frame has it give and swing by this, so that a cuff gives when they pull at it |
| `rolled` | how far either side of it has run |

## Adding to it

* **A model.** Draw it, and give it a row the same day; `habit::tests::nobody_is_forgotten_and_nobody_is_in_it_twice` is red until there is one.
  1. Who was that before it hung there? One sentence, and the row and the gesture follow from it. Not what it looks like: what it did all day.
  2. Copy a neighbour's row in the file of its class, and change what is different about this one. A number that is as usual is left out (`..AS`).
  3. Write `fn name(o: &mut Own)` beside it, two to five seconds of it. Begin with where the eyes go, for people look there first; have the head follow, then a shoulder, then a hand; let something settle at the end.
     It has to work without hands (`o.head()`), and with hands that somebody has hold of. Three metres off one should know in three seconds who that is.
  4. Look: `droids out.ppm hold=rail who=<id> tries=Own frames=10 span=4 view=three`, `hold=cup` for the head alone, `act=Own` for one on its feet, and between its neighbours: `who=<id>,<other>,<other>`.
     `told=1` says in degrees how far everything goes, and how fast.
  5. `cargo test -p bloom_core -- anim::habit anim::own`: the cuffs have the hands all the while, nothing jumps, it is over in a quarter of a minute, and it is like nobody else's in the class.
* **Something that anybody does who is held:** a function in `anim/common.rs`. If they are to do it of their own accord, an `Effort` at the end, with its weight in every row of `MANNERS`; if it is only done when it is wanted of them, a line at the end of
  `bloom_mill::body::Ask`, and one in `asked`.
* **A class, or another manner for one:** a line in `BEARINGS`, `MOTORS`, `TRAMPS`, `GOES` and `SLUMPS`, all in the order of `Class`.
* **Something for them to do:** a line at the end of `clips!`; if they ought to look at it, a line in `watched`.
* **A way of going:** a `Way`, what makes it so in `way`, what becomes of each stance in `bears`; a pose of its own goes into `goes`.
  Then `sorts` in the tests of `anim/gait.rs` needs somebody who goes like that: everything there is tried on all of them.
* **What current does to somebody:** a row in `IRON`, above those it should win over.

## Do not

* read the length of an arm, a hand or a foot off `Shape` itself. They need not be a pair: `Shape::arm_at`, `Shape::leg_at`, `Animator::arm_len`.
* use a hand or a foot without asking for it: `has_arm`, `has_leg` for whether it is there, `Make::works` for whether it is any use.
* throw dice. Whatever is odd about a joint comes out of the number on the part and the time, or it flickers.
* have two of a class do the same but for its size. A row that only turns numbers up and down is not somebody.
* have a gesture say where a hand is that something has hold of. It turns the wrist, shuts the fingers, and pulls (`wrist`, `fist`, `pulls`); the clamp has the rest.
* smooth the legs. They stand on something. How a foot is put down is in `Tramp`; what the joints of the rest do is in `geared`.

## Tests

`cargo test -p bloom_core -- anim::gait anim::servo anim::reel anim::habit anim::own`. Every sort of body there is in every stance, doing everything: nobody comes to
pieces or goes through the floor, nothing jumps, nothing that bears on the ground slides, the hop lands on the leg that is there, a bad part is bad by
itself. Every model there is does what only it does, in a frame and as a head alone. Then look, a strip at a time:

```bash
cargo run --profile quick -p bloom_core --example droids -- hop.ppm class=basic model=0 frames=10 speed=0.5 span=0.9 mix=leg_l:none view=side,three
cargo run --profile quick -p bloom_core --example droids -- off.ppm class=nandroid model=0 frames=10 dark=1 span=3.6
cargo run --profile quick -p bloom_core --example droids -- zap.ppm class=nandroid model=0 frames=12 blow=shock:chest:1 span=4.4
cargo run --profile quick -p bloom_core --example droids -- rail.ppm hold=rail who=nandroid:0-6 tries=Own frames=10 span=4.5 view=three mood=fear:0.4
cargo run --profile quick -p bloom_core --example droids -- cups.ppm hold=cup who=prompt,vesper,clementine,yellowback,gutterbrush frames=10 span=9
```

The head of `examples/droids.rs` has all it can be told. With the engine, in the studio: `tools/shot.sh out.png 1600x900 -- mode=strip set=goes
droid=basic lose=left_leg` (or `service`, `parts`, `head`, `check`; without `droid=` it is a person who does it).
