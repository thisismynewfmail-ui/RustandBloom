# Whoever has to be carried: heads, and what becomes of them

**Code:** `life/berth.rs` (picked up, put down, put in, dropped, thrown, kicked; how they lie there), `life/tumble.rs` (how a thing with corners falls and rolls), `life/porter.rs`
(what one's own hands can do with one), `life/attended.rs` (what they do where they have been put, and what it does to them), `life/finders.rs` (what other people do about them),
`life/comedown.rs` (who is there in the first place, and how they came to it), `life/aboard.rs` (on a cart, a bicycle or a boat), `life/plaint.rs` (what they say). What the button for the hand does with whoever is in it is decided in
`life/carry.rs` ([on the screen and in the hand](androids-on-screen.md)), and `life/porter.rs` asks it: the key and the button cannot come to differ.
**Seen in the game:** any town of Meridian or Kurogane after dark. The lamps that burn are the ones with somebody in them. In the [scrap works](scrap-works.md) there is a wall of them, three floors down. F6, *People*, from
"an android" on; take the body off one with a wrench.

## The idea

The head is the android, so a head by itself is a person with nothing to stand on (`Go::Not`), and so is a head on a trunk. It thinks, sees, hears and speaks, it knows who put it there, and it
is not going anywhere. Everything here follows from taking that at its word:

* it is **where its berth says** and nowhere else. `Droid::berth` is the one truth; the ticket in the bag, the lamp, the stage's own copy only repeat it;
* it is **never a thing**: not in a box, not in `Stage::things`, not for sale without the person. What is left when somebody has gone out for good is a thing, twelve seconds later;
* whoever kicks one **has done it to somebody**. The one who was kicked knows who it was, and so does everybody who saw;
* nobody who is **under age** does any such thing, in sight or out of it (`punt`, `designs_on`).

## How it lies

`Live::lay` (`berth::Lay`) is there for whoever has nothing to stand on: how heavy and how round (`tumble::Stone`), and where it is and where it is off to (`tumble::Fall`). `Live::lie` and
`Puppet::lie` are the same as a transform: **the space of the head, the end of the neck at nought, metres**. In the measurements of a body that point is `tumble::collar` over the ground, so a doll that
is modelled standing goes at `lie * translate(0, -collar, 0)`.

`tumble` knows nothing of anybody. A head is a box with its edges rounded off, reckoned as the balls that fill its corners; each ball that gets into something is pushed out, gives a little of the
knock back and drags. That it rolls down a hill, bounces off a kerb, takes a stair a step at a time and comes to lie on a cheek is what comes of it. It never comes to rest on an edge: whatever has hardly moved for a moment is tipped a very little this way and that (`leans`), and if there is a way that brings the
weight of it down, it goes that way. Porcelain rings
and floats; plate lies where it lands, and goes to the bottom. Loose arms, legs and trunks go the same way (`strewn`; `Thing::turn` is how they lie), and nobody has one in the bag for having walked over it.

`lies` is one tick of it: held before the chest and looking back at whoever holds it; in the collar of whatever it was put into (`berths::placed`); in the back of a cart; or on the ground, falling. Every knock
of more than a step's worth costs it something (`knocked`): `Person::hurt`, by how hard, and a word about it. A wheel does too (`run_over`). When it has come to rest that is written down (`Perch::turn`), and it lies like
that the next time anybody looks, and in the save.

It sees from where its eyes are: as far round as eyes go in a head that cannot be turned (`eyes_in_head`), badly while the world goes round, and not at all with its face in the mud (`Lay::sees`).

## In somebody's hands

| `Stage::` | |
|---|---|
| `lift(by, id)` | into both hands: off the ground, out of a lamp, out of the bag |
| `set_down(by, id, at, yaw)` | on anything flat, if there is room for it |
| `put_in(by, id, prop, place)` | into a thing with a place for a head; a head on a trunk only into straps |
| `stow(by, id)` | into the bag, where it is dark |
| `hurl(by, id, vel)`, `punt(by, id, dir)` | thrown; kicked |
| `put_aboard(by, id, cart, place)` | onto a cart, a bicycle, into a coach or a boat (`life/aboard.rs`) |
| `crown(by, id, thing)` | on top of a body that has nobody on it. Then it gets up |
| `punt_thing(by, i, dir)` | a boot to a part that is nobody |
| `in_hand(by)`, `whoever_is_in(prop)`, `room_in(prop, place)` | who, and is there a place |

`by` is anybody, and an `Err` is a whole sentence for the screen. The player has a ticket for each of them in the belt (`Stack::part` with a number on it: `Stack::locked`). **What is in the hand is what the belt says**: going on to
another slot puts it in the bag, and going back brings it out (`mind_your_hands`). Whoever is struck hard, knocked down or killed lets go (`lets_fall`, `drops`). Whoever takes one out of somebody
else's lamp has stolen it, if anybody saw.

`life/porter.rs` has the verbs. Pointing at a head: *Talk*, *Take out* or *Pick up*, *Kick it*. With one in the hand, pointing at a lamp, a table, a body, a cart: *Put in*, *Put down*, *Put it on*. Where that would be is
said once, by `Stage::onto`, and done once, by `Stage::hand_on` (`life/carry.rs`): the right mouse button does it wherever one points, and so does the key, but on a door or a loom, which are to be used. With nothing
in the hand the button opens [their page](androids-windows.md), which has a key to pick them up.

Somebody whom one has put away from a page while their place on the belt is chosen stays away (`Minding::refused`), until something else has been chosen.

Furniture that is broken, carried off or built over lets go of whoever was in it (`taken_away`, `falls_out`, and `turned_out` for a house that is pulled down); furniture that has only been moved takes them along.

## On a cart

There is a seat beside whoever drives, boards in the back, a rack behind the saddle, a thwart: `nooks` in `life/aboard.rs` says where, for each make of vehicle, and which of those is a seat for people as well. Whoever is set there has a berth of
`Rig`, and is wherever that is: `carries_heads` moves them in the same breath as the cart, `whereabouts` finds them by it out of sight. Where there is a crate in the way they stand on the crate (`carts::heaped`). They look at the road, or back along it, and have something to say about what goes by
(`Cue::Along`). When it runs into something they are off it (`jolts_heads`); when it is gone, or on its side, they lie in the road; and whoever sits down where a head is puts it in the back (`mind_riders`).

## What they do there

They have been given back the one limb that the work wants, and one sees them do it: [machines that run on somebody's head](machines-with-heads.md) says how
a use of one goes. What it comes to is here. `Society::trade_there` is what they are to a place, by the kind of thing they are in (`world/berths.rs`):

* **Light.** An attended lamp burns when somebody is in it, awake, who thinks it is dark: a frightened one lights up early. With nobody in it it is dark (`sees_to`, `seen_to`; `life/lamps.rs` leaves them alone).
* **Signal.** Says when one may cross. Carts wait for it (`held_up`), and people on foot go (`waved_across`).
* **Reckon.** Has the books of the house in its head and says what they come to (`comes_to`); a day's work goes up to an eighth further there (`reckoned`).
* **Till.** Names a price for whatever is in one's hand. The shop is open in its hours whoever has not come in (`minds_the_till`), and when those are over
  it is locked and dark like any other, with whoever is in the till (`attended`); and whoever has a hand in the drawer is seen (`always_there`).
* **Answer.** Asked the way by people who do not know it (`whom_to_ask`, in `recall::look_for`).
* **Door.** Says who is in, truthfully. **Fortune.** For a coin.
* **Wait** and **Show** are not work, and are the worst of it.

## What it does to them

In sight `hearkens` stands in for `sense::notice`: ears always, eyes once a second for the nearest nine, and `keeps_count` every other second: is there anybody? Then one of them may ask to be taken along,
speak to whoever is beside it, call out, sing, or say something to nobody. `Stage::heads.hush` keeps a shelf from all speaking at once. Forty of them cost less than four people on their feet, and none of
them counts towards the hundred and twenty (`muster`).

Out of sight `sits_there` does the same sum for the hours that have gone by: who is there, who passes, who is on the same shelf. `Perch` keeps it: `quiet`, hours since anybody had a word for it; `mute`, how
far it has given up asking (nought to one); `done`, how often it was of use; `by` and `since`. A day of silence one can bear. A week changes people.

What they say is in `life/plaint.rs`, by what has happened (`Cue`), by class, and by trade.

## Other people

Somebody who makes out that there is a head there (`meets_a_head`) mostly walks on. `designs_on` weighs what else they might do, by temper, purse, trade and whose it is: a word, home with it, into the nearest empty
lamp, to the scrap works for a few coins, back to whoever has the papers, out of the way, or a boot. It is a step in their plan like any other (`Step::Bear`, `bears`): they go there, bend down, carry it, and it is
theirs, or the works', or in the lamp, or on the heap when they get there. If somebody else was quicker they are left standing. Whoever takes one home, or back to where it belongs, has done a kindness, and is remembered and talked of for it
(`Deed::Kind`).

**Whoever was made** does not look away, and does none of the worst of that (`fellow_feeling`): they stop for a word far more often than people do, carry it home to wherever they are kept themselves, or bring it back to whoever has the papers, and the more
so the more they are held to the letter of it (`Droid::govern`). It is then with whoever has them: nobody who was made has anybody.

**In the middle of the night**, with nobody about, there are those who have a screwdriver with them (`has_a_screwdriver`): out of the lamp with it, and off to where they buy such things. It can do nothing about that but shout (`Cue::Stolen`), and the
lamp is dark.

Whoever has got to be fond of somebody in a lamp or a signal goes to see them where they are, and stands under it to talk (`Goal::Visit`, by `up_in_a_lamp`): there is no door to it, and no need to ask whether they are in.

At midnight `heads_by_night` does all of this for those nobody is looking at, with the same `designs_on`: for a head in the road by whoever comes past there, wherever it is from; for one on somebody's floor or on somebody's cart, by whose that is.

## Who is there in the first place

`people_the_places` runs after everybody else is made (`folk::populate`), and for a world saved before there were any (`heads` in `save.rs`): as many as there are
people to have used them up: some thirty in a great capital, five to a dozen and a half in a town, a few in a village, one or two abroad. Half the lamps, tills and signals have somebody in them; the others are for whoever the player finds.
After them, and after whoever stands in a window with a ticket on, come those without whom there would be nobody in two of three tills, terminals, answering boxes and posts (`and_more`, and `manned` in `save.rs`): how many, where, and
why never where somebody has been taken out, stands on [the page about those machines](machines-with-heads.md).
The scrap works of a town has its own, those on the shelves of the Store and those on the wall below (`life/mill/fitted.rs`). Each is an android like any other who has come down to a head (`come_down_to`), mostly those
who were bought for the house, with a past that says when the body went. A glass bell always has somebody under it: they are found when one first looks (`under_glass`). So has the first post,
the first till and the first box that tells fortunes that one comes to in a town of those who build them, if there is nobody in any other there.

## Going about on what there is

`Legs::stairs` and `Legs::rungs` say who gets up a stair and a ladder; wheels take a kerb and no more, a belly goes under what is ninety centimetres high and down no further than an arm. Plate does not swim unless it has
fallen in. There is no chair for whoever goes on tracks or is over two metres ten (`has_a_lap`). Out of sight a walk takes them as long as it does in sight (`walk_of`).

## Adding to it

* **A thing with a place for a head:** [machines that run on somebody's head](machines-with-heads.md) has the recipe. If it is something new they do there: a `Trade` in `world/berths.rs`, a line in `at_it` (`life/plaint.rs`), and what comes of it.
* **Something else people do with one:** a `Bear`, its weight in `designs_on`, `whither` and `delivers` in sight, `brings` out of it.
* **Something else they say:** a `Cue`, and its lines.
* **Another heavy thing that rolls:** a `Stone`, and `tumble` it.

## Do not

* write to `berth`. Call `Stage::put_android`, or one of the doors above: the ticket, the lamp and the books go by it.
* move `Live::pos` of one that is in something. It is put back on the next tick. On the ground it counts as a push, and that is how carts and feet move it along.
* take `Shade::pos` for where a head is. That is where one stands to talk to it; `eye` is where it is, and `kept` says that it is in nobody's way.
* give a head away, or lose one. There is somebody in it.

## Tests

`cargo test -p bloom_core -- life::berth life::aboard life::attended life::finders life::comedown life::tumble life::plaint`. What rolls, floats and comes to rest is in `tumble`; the long ones are a month of nights with two dozen heads in the
road, and forty-two of them on seven shelves.
