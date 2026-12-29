# Androids: what one is, whose it is, and what a place does with it

**Code:** `droid/mod.rs` (what one is made of), `life/made.rs` (how they come to be, whose they are, what they are to a town), `life/iron.rs` (what harm does to them).
What they look like and are called: `droid/book.rs`, `droid/code.rs`, `droid/names.rs`, `droid/form.rs`, `droid/kit.rs`, `droid/shell.rs`, `droid/visage.rs`, `droid/wig.rs`, and a file
for each trade of the works: `droid/basic.rs`, `droid/fem.rs`, `droid/nan.rs`, `droid/labor.rs`, `droid/misc.rs`.
**Seen in the game:** in the streets of those who build them, seventeen to a hundred people or twenty-six; here and there in the harbours and mines that buy what those throw away; hardly
anywhere else. Behind counters, at library desks at three in the morning, in the kitchens of whoever can afford one, and under bridges.

## The idea

An android is a `Person`. It has a name, ties, memories, a mood and opinions, it is talked to and talked about like anybody, and everything that is true of people is true of it unless
somebody has said otherwise in one of the places below. What makes it an android is that `Person::droid` is there (`Person::made`).

The head is the android. A torso, two arms and two legs are things it has on, any of them fits any other, and what is taken off somebody loses a grade. So there are no hit points and no
species: there is what it is made of, how good each piece of that still is, and what it makes of it.

What it has not got is a mouth. It runs on a cell; it does not sleep, wash, drink, catch anything, grow old, marry or inherit; and it is not one of those a place counts when it counts its
people. It belongs to somebody. What it earns is theirs.

## How it works

### What it is made of

| | |
|---|---|
| `Droid.head` | who it is: `soul` is the number of the person. At grade 0 there is nobody left |
| `torso`, `limbs` | parts with a class, a model, a grade, wear, soil, holes. `first` says whose each was when it was new |
| `own` | how much each has become its own: a strange hand is got used to, in a year or so ([parts](androids-parts.md)) |
| `owner`, `firm` | who has the papers: a person, or a place; or nobody |
| `berth` | where it is, when it is not going about: in hands, in a bag, in a socket of something that stands there or drives, or in a [scrap works](scrap-works.md), under a docket (`Berth::Line`) |
| `on`, `boot`, `charge` | is anybody in; are they coming round; how long will the cell last |
| `away` | hours since it last did what it is for |
| `past` | what has been done to it: lost, fitted, mended, sold, set free |
| `pressed` | it has been between two walls: what there was of its body is a block or a plate now, and its head is in there and awake (`droid/pressed.rs`; what that is to it, `life/pressed.rs`) |
| `marks` | it has hung in the scrap works and has come out: what is left of that |
| `twin` | there is another one of it, and what it knows of that ([made a second time](machines-with-heads.md)) |

**Grades** go from 5, as it left the works, to 1, hardly more than the frame, and 0, broken, on which no socket will close. `Droid::take` and `fit` hold the rule of who pays when something comes
off. Nothing else touches `grade`: use wears it (`Limb::wear_by`, `worn`), a works mends it (`mend`). `Person::pheno` and `nature` read the boards (`code::pheno`) and not chromosomes.

### What it needs

`Person::run_on` is called wherever hours are lived through (`mind::spend`), in sight and out of it. Food, water, sleep and relief stay at 1 and washing at 0.9 (above that one counts as
standing in the rain); company, fun, comfort, safety and purpose are its own, and run down more slowly, for it has the nights to get through as well. `Droid::pass` takes the hour out of the cell: about forty hours of it, fewer for
something heavy, three weeks for a head by itself. `Goal::Charge` sends it to a socket when there is a fifth left. Whoever comes to the end of the cell stops where it is, and is dark until somebody plugs it
in: its owner, most mornings; a passer-by, some year or other.

What is on its mind besides is the work. `Droid::compelled` is how tightly the governor has it, and `mind::weigh` adds that to `Work` and `Guard`, more for every hour it has been away (`Droid::pull`; what a day of it
is made of, and what can come between, is in [androids at work](androids-at-work.md)). It has no
day off (`Person::tireless`), keeps no feast, and stands behind the counter by day and by night; so a shop or a library that has one does not shut (`keep_hours` in `life/hours.rs`), and the people who
work there go home at the hour they always did. (An inn where people live does shut, whoever pours: `last_glass`. There it has the hours of the house.) One that is its own keeps the hours that people keep.

### Whose it is

A household's works in the house. Hired out, or set behind somebody's counter, it earns what anybody would, and the wage goes to whoever has the papers (`purse_of`); nobody pays for the use of
what is theirs. It has no coins, no bed, no vote, no dole and no office: whatever asks how many people there are asks `Society::souls`, and whatever looks for somebody to house, feed,
tax or promote goes through `Society::mortals`. When an owner dies it goes to the heirs, and if there are none to the town; when they move away it goes along; when somebody has a building of theirs pulled down, it is
in the new one. Every night (`night_of`) use takes a little off it, it comes to terms with what it is made of, or does not, and whoever has the papers thinks about whether anything is to be done about it ([parts](androids-parts.md)).

| `Society::` | what it does |
|---|---|
| `make_android(&Draft, at)` | one more, standing there: whole, on, and nobody's |
| `give_android(id, to)` | the papers are theirs, and it goes to live with them |
| `post_android(id, lot, role)` | it has work there, at a bench of its own if one is to spare |
| `assign_android(id, lot, role)` | the same, and it belongs to the place |
| `sell_android(id, to, price)` | for money, to whoever had it |
| `free_android(id, by)` | its own, and half as tightly governed |
| `scrap_android(id, by)` | the end of it: the pieces |
| `switch_android(id, on, by)`, `wake(id, by)` | the switch at the back of the neck; the lead |
| `put_android(id, berth, at)` | into a socket, into hands, into a bag, onto the ground there |
| `refit(id)` | after any change of parts or papers |

In sight call `Stage::put_android` and `Stage::refit`, which do this and the rest. Whoever goes nowhere by itself (`Person::put`: off, held, in a socket, for sale, or with nothing to go on)
is exactly where it was put, seen or unseen, and its hours are spent there (`stays_put`, `stays_there`).

### Where they come from

`made::populate` puts them into a new world after everybody else, and into a world saved before there were any when that is next opened (`droids` in `save.rs`). `book::seen_among` says how many to a
hundred people, `Class::share` of which kind, `Model::jobs` which model for which work, `calls_for` and `suits` what each kind of building would have one for. Libraries come first. A few are their own, and a few are nobody's.

What one is like is a matter of who has had it. `weather` gives each part the grade that such a house keeps things in, takes off what its work wears most (`strain`: a porter's arms, the belly of whatever goes
along the gutter, the hand a librarian turns pages with), puts on what gets on it there (`grime`), and now and then somebody else's arm, or none. Whatever is not its own any more is in `past`.

What it has on is `made::clothe`: the coat of the watch or of the fire brigade, if that is its work, and it is handed in when it has other work; a maid's dress in the colours of her line; or an apron, or nothing. It has one set of
clothes and does not change them, and there is nothing underneath.

All of it is done with dice that nobody else throws, and so is whatever they decide on later (`other_dice`). People are who they were before there were any, and do what they would have done, until one of them gets in the way.

### What harm does

`Person::suffer` is the one door for harm, for those who are made and for those who were born; `Person::hurt` is the short way in. In an android it goes to `Droid::struck`: out of the part it lands on
(`found`), by what that kind of harm is worth to iron (`bites`). Current shakes it, and fine work more than plate. A knock on the head puts the light out for some seconds (`boot`), and it comes on again by
itself. Its clock is `Person::tick`. The `Body` it keeps is only a shadow (`Droid::shadow`): which limbs are gone, which hang there, whether anybody is in. There are never any wounds on it and it has all its blood.

A part that has come off is an item (`Stack::part`, `Stack::lump`): it lies where it fell and nobody sweeps it up, and no shop buys or sells it by the dozen. A head with somebody in it is never
a thing in a box: in a bag there is a token of it that cannot be moved, and who is in it is where `Droid::berth` says.

## Adding to it

* **Something that is only for people** (a bed, a meal, a tax, an office): go through `mortals`, or ask `made`.
* **A new way of being hurt:** call `suffer`. Its worth to iron goes into `bites`, and what it does besides into `struck`.
* **Work for them in a new kind of building:** a line in `calls_for`, and if the work is new one in `suits`, `strain` and `grime`.
* **A model, a coat of paint, a board:** at the end of its list; then `cargo run -p bloom_core --example ledger`.
* **A thing with a socket to charge at:** `has_socket`.

## Do not

* call `Body::take`, `strike` or `live` on somebody out of the world. Whoever forgets has an android that bleeds, and dies of it.
* write to `grade`, or to `limbs`, without `refit` after it. Nobody will see that the arm is gone, and it will go on walking on a leg that is not there.
* make one, or let one make up its mind, with anybody else's dice. The same seed is to go on giving the same people.
* give one an age. It was grown the day it was made (`GROWN`), and `born` is only when that was.
* call one a machine. That word is taken.

## Tests

`cargo test -p bloom_core -- life::made life::iron droid`. The long one is sixty days in three towns: nobody eats, sleeps, bleeds, ages or marries, and all the books agree with one another.
`the_same_people_and_then_the_others` holds every person of a seed to what they were before there were any androids.
