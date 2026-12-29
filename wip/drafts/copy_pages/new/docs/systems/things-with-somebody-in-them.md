# Things with somebody in them, and things that were a part of somebody

**Code:** `life/wrought/mod.rs` (the page about each of them, and how one comes to be), `life/wrought/wares.rs` (the twenty-two rows: what is made, for what, how well), `life/wrought/good.rs` (what
somebody is good for), `life/wrought/whereis.rs` (where they are), `life/wrought/helps.rs` (the one door at which the world asks for them), `life/wrought/acts.rs` (what they need, what wears them, what only one of
them does), `life/wrought/words.rs` (what they say), `droid/wrought.rs` (which colours of somebody go into it). The tests are in `life/wrought/tests.rs`.
**Seen in the game:** what the great works of Meridian and Kurogane give back to whoever has ordered something there.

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

In all but the last `Droid::into` is the number as well. A fixture that is being carried has `Berth::Wrought` until it stands again (`goes_along`, `stands_there_now`).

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

Whoever is in a thing says what stands in its row (`Ware::says`), and what anybody says on the thirteen occasions that only they have: the last thirteen of `plaint::Cue`, four lines to each of the five classes, in `words.rs`. In a bag it is said by
a voice with nobody to be seen (`Event::Call`). A language model is told what she is by `told_what_it_is_in`, in the place of her body and of the day's work.

## Adding one more thing

1. **A row** in `WARES`: a word for its `id` that will never change, what is taken for it, what it does, the number it is bought for, what whoever is in it is told, and five lines. If there is somebody in it, write all four of `is`, `feels`, `can` and
   `cannot`; `words.rs` puts them together.
2. **What it is in the world** (`Goes`): a thing at the end of `things!`, a garment at the end of the wardrobe with the tag `wrought`, a class of weapon, a piece of furniture, a vehicle. Then `cargo run -p bloom_core --example ledger`.
3. **What it is asked for:** if there is a `Does` for that, nothing more is to be done, for `helped` finds it. If not, one more `Does`, how it is measured (`helps::measure`), and one question at the place where the world would need it.
4. **Only if it does what none before it has done,** a function in `acts.rs`.
5. **How the hands are shut** in it, in `pose_of`.

## Do not

* Do not put anybody into a thing by hand. `is_made_into` writes the page, and gives the number; the look round does the rest.
* Do not ask a stack whether it is locked to find out whether somebody is in it. That is for heads and collars (`Stack::locked`); this is to be sold, lent and put away. `Society::soul_in` is the question.
* Do not count such a thing as one of its kind. `Bag::count`, `take`, `pull` and `spend` pass over whatever has a number, so that no recipe eats somebody and nobody pays with them by accident.
* Nobody under eighteen has the use of one, is given, sold or lent one, is made into one, or is told anything about it but "That's not for you". `may_have` says so for every one of them, and the look round takes care of the rest.
* Nobody who was born is ever made into anything.

## Tests

`cargo test -p bloom_core -- life::wrought`: wherever the thing is, there she is, after a thousand sales, thefts, gifts and falls, a save, and a life taken up by somebody else; nobody is in two things or in none, whatever a door does to them; nothing with
a number is joined, faded, melted or eaten by a recipe; nobody under eighteen has one, or is told of one, or was made into one; a world from before there were any opens and is the same, and grows by nothing.
