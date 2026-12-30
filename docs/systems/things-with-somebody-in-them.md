# Things with somebody in them, and things that were a part of somebody

**Code:** `life/wrought/mod.rs` (the page about each of them, and how one comes to be), `life/wrought/wares.rs` (the twenty-two rows: what is made, for what, how well), `life/wrought/good.rs` (what
somebody is good for), `life/wrought/whereis.rs` (where they are), `life/wrought/helps.rs` (the one door at which the world asks for them), `life/wrought/acts.rs` (what they need, what wears them, what only one of
them does), `life/wrought/uses.rs` (the button, and what they do unasked), `life/wrought/words.rs` (what they say), `life/wrought/tune.rs` (their eight notes); `droid/wrought.rs` (what they look like, and in `husk` what is left of a shell when everything loose has been had off it), `droid/of.rs` with `rust/crates/bloom_arms/src/of.rs` (out of whom
a weapon is), `rust/crates/bloom_arms/src/parts/great.rs` and `rust/crates/bloom_arms/src/coats/works.rs` (the seventeenth maker); on the screen `rust/crates/bloom_godot/src/goods.rs` and `godot/scripts/ui/good_card.gd`. The tests are in
`life/wrought/tests.rs` (that nobody is ever lost) and `life/wrought/tried.rs` (what each of them does).
**Seen in the game:** what the great works of Meridian and Kurogane give back to whoever has ordered something there; and in creative mode, in the bag, on the page *Great works*.

## The idea

Whoever is brought to one of the great works can be made into something: a lantern that is two hands round two eyes, a walking stick that is an arm, a weapon that has to agree. Two sentences carry all of it:

* **The thing is a thing.** It is a stack in a bag, a coat, a weapon, a piece of furniture, something on wheels, and it is bought, stolen, lent, lost and saved wherever things are. All that is different about it is a
  number (`Stack::no`). Whoever only wants to put it into a box need not know that there is anything else to it.
* **Whoever is in it is somebody.** They are a person under the same number as ever, alive, with a memory and with people of their own; and they are **where the thing is**. That is never written down as if it were so
  by itself. It is read off the thing, by looking for it.

So there is one page to each (`Wrought`, in `Society::wrought`), and the number is on both. Whose limbs those are, who is awake in it, who gave them up, what it was made for and how good it is by now stand on the page; the
thing carries only the number, and a print of the limb it was made of (`print_of`), so that somebody who has not got the page can still tell a labourer's arm from a nandroid's.

## How somebody can be in a thing

| `Way` | what that is | where they are |
|---|---|---|
| `Body` | on another body: the hound, the burden, the scout, the orderly, a post | `Berth::Free`: they go about |
| `Fixture` | in a piece of furniture | `Berth::Set`, as long as it stands |
| `Wheels` | a pair of wheels | `Berth::Rig` |
| `Awake` | awake in something that is carried or worn | `Berth::Wrought`, the number |
| `Nobody` | it is a limb, or a plate | nowhere: there is nobody in it |

In all but the last `Droid::into` is the number as well. A fixture that is being carried has `Berth::Wrought` until it stands again (`goes_with_it`, `stands_there_now`).

## What they need

A cell in twenty-one days, for whoever is awake in one; a drop of oil in ten, or it squeaks whenever it moves, and that is heard eight metres off; and a word. One takes the cell or the oil into one's hand and uses it: it goes to whichever of one's things wants it most (`looks_after_ones_things`). Townspeople see to theirs by themselves, most of them (`is_looked_after`). Wire and oil at any bench make it a grade better.

## Where they are

Things change hands through so many doors that no list of those doors would ever be whole. So there is none. `Stage::look_about_for_them` looks at what people near by have about them, and at what lies on the ground, twice
a second and a tenth of it at a time; `Stage::look_everywhere_for_them` goes once a night over everything there is: every bag, hand, back, closet and trunk, the goods of every house, the carters' books, everything on wheels and what
is in it, what lies in a scrap works, the ground, the boxes. What is found is written into `Wrought::last`, and whoever is in it goes with it.

A door that does what no door ought to do does no harm either:

* **There are two of it.** The one nearer to where it was last is still what it was. The other gets a page and a number of its own, with nobody in it.
* **There is none of it,** two nights running. Then nothing holds whoever was in it any more: she is a head on the counter of the works that made it, or of the nearest there is, and the page is closed. What has been in a grave for
  two days is nowhere.
* **Somebody under eighteen has it.** Then whoever they live with has it in the morning.

## The one door

Nobody who wants to know whether somebody has something for that asks for a thing. They ask `helped`, and say what it is for (`Does`): at a lock, at a rock, at a wound, on a stair, in the rain, in the dark. `Person::helped` needs nothing
but the person, so that it holds for somebody three countries off; `Society::helped` adds what whoever is in it makes of whoever has it; `Stage::helped` asks whoever goes along and what stands within reach as well. What comes back is how much
(in whatever that is measured in), which number, how good, and how willing.

## How good, and how willing

Quality goes from 1 to 5 (`good::grade`): what the limbs were like, how well the thing goes with the model and with the life it had (`Society::suits`), a little for having been afraid, less for a clamp and for having been
through it before. One function turns it into the three scales there are (`wares::scales`): how worn a stack is, how good a limb, how good a weapon. It wears by a grade in three hundred uses (`is_used`), and with every grade one of the eleven beads
goes dark, which is a day that she has forgotten; any bench puts the grade right, with wire and oil, and the day is gone.

How willing she is goes from 0 to 1 (`Society::will`): what she feels about whoever has it, whether she was asked, and how long it is since anybody had a word for her. Under .2 she does what the iron does, and no more.

## What they say

Whoever is in a thing says what stands in its row (`Ware::says`) and what `words.rs` has besides (`besides`), and of their own accord only what is so just then: every line has with it when it is said (`words::When`: at night, in the rain, in a crowd, with a low cell), and `how_it_is_there` says how it is. The rest is what anybody says on the thirteen occasions that only they have: the last thirteen of `plaint::Cue`, four lines to each of the five classes, in `words.rs`. In a bag it is said by
a voice with nobody to be seen (`Event::Call`). One talks to whoever is in the thing in one's hand with the key with which one talks to anybody, in the same window; and a word, or a hand that lies on it for two seconds, is what `Society::will` counts the days from.
Townspeople have a word for theirs in the course of a day, most of them.

She says something when she is handed over, lent, put on, put away or used, and when somebody comes by with whom she had lived (`Stage::notices`). Whoever takes her without having been given her hears it for eight seconds, and so does the street; and whenever she sees whose she is she calls them by
their name, unless she would rather stay where she is (`calls_for_whose_she_is`). What the owner makes of it stands in `whose.rs`, as with anybody who is carried off. A language model is told what she is by `told_what_it_is_in`, in the place of her body and of the day's work.

They are known. Whoever knew her, and sees in whose hand she is now, stops and says so, and whoever signed for it says something about the weather (`they_are_known`); whoever never knew her has a word for it now and then as well, and `words::about` has two lines to each of the twenty-two for whoever sells it, for whoever has bought it, and for whoever meets it in the street. And everybody who has been given up has eight notes of their own (`sound::great::tunes::eight`), which go on being theirs: the next of them is heard
whenever the thing moves, a lid, a hinge, a reel, the foot of a stick on the pavement (`one_of_her_notes`), and whoever is awake in one, and has a full cell and nothing to do, hums all eight (`hums_them`), so that whoever knew her knows in the next room.

## What they do

There is one button for whatever is in the hand, and for all of these one door behind it, `Stage::uses_a_ware`. What is not in the table is used as any such thing is: a helve digs, a weapon shoots, a coat is put on.

| | with the button | by itself | the number it is sold for, in the third of five grades |
|---|---|---|---|
| **lantern** | opens, half shuts, shuts | says who hides within 12 m, who comes up behind, and what lies there that one might be looking for; shuts for whom she likes when somebody draws, and opens for whom she cannot bear; burns low while one sleeps; knocks when she is shut in a chest | 9 m |
| **lodestar** | turns to the next person she knows; or to whoever one is looking at | trembles when they come nearer; lies for those she is fond of (`Society::points`), and then her pupil is as small as a pin | 6 degrees off |
| **hindsight** | (it is worn) | says who has followed for six seconds, who creeps up, who draws, and marks them on the compass; whom she is fond of she does not give away | 40 m |
| **valuer** | says what something is worth, how worn it is, and whose it was | one bargains better with her on one's wrist; on the first of the month she says what she would fetch herself, and it has never been more | 20 in 100 out |
| **latchkey** | opens the doors that hand had a key to, and picks the others with its thumb | whoever is at home thinks that they know who it is; whoever sees it has the lock changed in three days | .45, and as much again for a deft hand |
| **stitch** | mends what one has on, and closes a wound | left lying indoors, it mends something of that house by night | as a skill of .8 does |
| **stick** | | whoever leans on it goes no slower than that | .62 of a sound pace |
| **helve** | digs, cuts, fells | every fourth stroke counts for two | 6.4 times bare hands |
| **brolly** | goes up, folds | opens when one falls faster than 6 m/s, and ten minutes before it rains | 4.5 m/s |
| **shellback** | (three pieces, worn) | of china it stops one blow, and is gone | .70, .60, .50 |
| **backbone** | (a whip) | has what the other held, one time in three (`it_has_what_they_held`); the crack sends off every beast within 15 m, and whoever stands by takes a step back (`it_cracks`) | 16 a stroke |
| **sidearm, longeye** | (weapons that have to agree) | | |

Those who go about by themselves have a page of their own: [made to go about](made-to-go-about.md).

Townspeople have them by the same rows. Whoever has a lantern takes it out in the dark, whoever has a brolly puts it up in the rain, and whoever walks badly leans on a stick (`takes_out_what_it_is_for`); a pair of eyes behind them
counts in `Stage::notice`, a hand with bits in its fingers in the hands of whoever has one, a needle among those who nurse.

Twice a second whoever is in the player's hand or on their head looks about (`they_see_to_it`), and whoever has something to say says it, one at a time (`they_go_on`). Out of sight none of it goes on.

Two that came up the road under one lot, and are in one room again, know one another (`they_know_one_another`; `Wrought::sees` is where the other one is). A key opens its hand, a lantern goes up, a needle looks there and nowhere else; and not one of them says a word about it.

## What they look like

`droid/wrought.rs` is one engine for all of them. A thing is a few real limbs of that very model, with their casting, their paint, their dirt and their holes (`bit`), in the bend they were given, cut off clean where the thing begins; and iron, brass,
leather and glass off the bench on which weapons are made (`Work::iron`). All of it is packed into one mesh with one painting (`shaped`). It is built *round* the limb: how long a hand is says how large the glass between two of them is, so that a hundred
models go through one recipe. The metals of the house
are as its machines are, dark, dull and heavy: black iron, steel pins, zinc, one leather, and brass where a limb ends (`coats/works.rs`; steel for brass in the black house). So whatever has a colour is hers: the shell, the cord, which is wound in the
colour of the hair, and the eye that looks at one, which is the one that she had.

Whoever comes to the great works has had everything loose off her by then, so no board, crate, cone or lamp that a model goes about with is on a thing that was made of it. `husk::of_a_limb` and `husk::bare` look which pieces of a mesh go round the bone and are the shell, and take away whatever only stands off it; where that sat there is a hole
with a ring of zinc (`Gone`). Then `husk::marked` puts on it what those have left who had it in their hands since: strokes of a rasp, the number in chalk, and a seam where it was closed again. A plate has an edge of black iron, with rivets, and where it was cut through one sees the ends of the ribs. Whoever never had a shell, but was a frame
with things on it, has one beaten for the purpose, out of staves of her own sheet (`staves`).

What there is to know for that is a `Drawn`, off the page (`Wrought::drawn`), or off the print on a thing that has no page (`wrought::drawn`). `step` is how far whoever makes it has got: the table in the works shows the same picture before it is finished. `Drawn::key` changes when it is
to be seen; that is what the screen keeps it by.

`Hold` says where a fist closes on it, whether it hangs straight down from the hand, and where the light comes from. Plates and the helm are hung on whoever wears them, each by its joint (`worn_at`), over the leather that is all that the wardrobe draws. Nobody's body is
changed for it.

A weapon is drawn by whoever draws weapons. They are told out of whom it is (`Wrought::tells_the_gunsmith`, seven colours under the number), and lay that over its finish. The great works are a maker of their own, and stand outside of `Maker::ALL`, so that no die falls on them.

On the screen (`goods.rs`) every one of them is asked for by a number that has been written down a moment before (`note`), and drawn on the thread that draws pieces of people. Until it is there, the plain shape of such a thing is in its place. The lanterns nearest by are
real lights, four at the most.

A slot in a bag knows what to say of it (`goods::tell`), and `ui/good_card.gd` is the card with the very one on it, large. To see them without going to the works: `tools/shot.sh out.png 1600x900 -- mode=goods kind=lantern,stick`, side by side out of all
five classes; and in the game itself `good=lantern:nandroid:0:4` in one's own hand, `given=` in somebody else's, `laid=` on the ground (the head of `godot/scripts/studio_parts.gd`).

## Adding one more thing

1. **A row** in `WARES`: a word for its `id` that will never change, what is taken for it, what it does, the number it is bought for, what whoever is in it is told, and five lines. If there is somebody in it, write all four of `is`, `feels`, `can` and
   `cannot`; `words.rs` puts them together.
2. **What it is in the world** (`Goes`): a thing at the end of `things!`, a garment at the end of the wardrobe with the tag `wrought`, a class of weapon, a piece of furniture, a vehicle. Then `cargo run -p bloom_core --example ledger`.
3. **What it is asked for:** if there is a `Does` for that, nothing more is to be done, for `helped` finds it. If not, one more `Does`, how it is measured (`helps::measure`), and one question at the place where the world would need it.
4. **Only if it does what none before it has done,** an arm in `uses_a_ware`, or a line in `they_see_to_it`.
5. **How the hands are shut** in it, in `pose_of`.
6. **What it looks like:** a function in `droid/wrought.rs` and its name in the list in `shaped`. Lay the limbs with `laid` and `so_that`, make the rest with `Work::iron`, and say at the end where one takes hold of it (`w.grip`), or that it hangs. Look at it out of every class:
   a hand may be a claw, a shovel or a pair of shears.
7. A line in the table above, a sentence as a test in `tried.rs` for the number it is bought for, and its word in `HELD` in the tests of `droid/wrought.rs`.

## Do not

* Do not put anybody into a thing by hand. `is_made_into` writes the page, and gives the number; the look round does the rest.
* Do not ask a stack whether it is locked to find out whether somebody is in it. That is for heads and collars (`Stack::locked`); this is to be sold, lent and put away. `Society::soul_in` is the question.
* Do not count such a thing as one of its kind. `Bag::count`, `take`, `pull` and `spend` pass over whatever has a number, so that no recipe eats somebody and nobody pays with them by accident.
* Nobody under eighteen has the use of one, is given, sold or lent one, is made into one, or is told anything about it but "That's not for you". `may_have` says so for every one of them, and the look round takes care of the rest.
* Nobody who was born is ever made into anything.
* Nothing of hers goes under a saddle, into a lap or to a face; a hand of hers meets whoever has the thing palm to palm, or under their palm. Nothing shuts round whoever wears it.
* Do not make a die depend on whether there are any of these in the world: whoever has none has the same world as before.

## Tests

`cargo test -p bloom_core -- life::wrought droid::wrought`: wherever the thing is, there she is, after a thousand sales, thefts, gifts and falls, a save, and a life taken up by somebody else; nobody is in two things or in none, whatever a door does to them; nothing with
a number is joined, faded, melted or eaten by a recipe; nobody under eighteen has one, or is told of one, or was made into one; a world from before there were any opens and is the same, and grows by nothing; each of them does what it is sold for; and every sort can be made of every model, and has nothing on it that was only fastened to her.
