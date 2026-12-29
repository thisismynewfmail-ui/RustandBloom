# Parts: what comes off, what goes on, and who has it done

**Code:** `life/works.rs` (taking off and putting on, with whose leave, what that is like, and what is asked for a part), `life/bay.rs`
(the house that makes and mends them: benches, tickets, new ones, the window), `life/scrap.rs` (the shop over the scrap works: what is given for
a part and asked for one, the pegs, the shelves; what goes on below it has [a page of its own](scrap-works.md)),
`life/owners.rs` (what everybody else has to do with it). What a part is: `droid/mod.rs`. The board by the gate:
`life/fitter.rs`.
**Seen in the game:** at the android factory and the scrap works of every town and capital of Meridian and Kurogane; in a
poor street, at whichever garage or pawnbroker has somebody with a soldering iron; and on everybody who was made. (Nobody may be at work there
yet, or any more: whoever asks for one, `house_in`, has to be able to do without.)

## The idea

Any part fits anybody, and nothing comes off without being the worse for it. That is all there is by way of rules; the rest is people.
Somebody has the papers and not much money. Somebody is saving up for a leg. Somebody has a spanner, and it is dark. What
is done to a body is never a scene: it is written into what they feel, whom they trust, what they remember and how much of
themselves they take themselves for, and whatever else in the world goes by those goes by that as well.

So nobody draws up what a town's androids look like. In a good street what is worn is mended before it shows. In a bad one it
is put off until it is an arm that is missing, and then it is whatever arm there was.

## How it works

### Off and on

`Droid::take` and `Droid::fit` hold the rule of who pays (`droid/mod.rs`). Everybody else comes through `Society::comes_off`
and `goes_on`, or, with their own hands and in sight, through `Stage::fit_part`, `strip_part`, `shift_part` and
`throw_switch`.

**With whose leave** is one question, asked in one place (`with_leave`), and it has five answers:

| `Leave::` | when |
|---|---|
| `Own` | by their own hands. One hand is enough for that, and it cannot be the one it is about |
| `Trust` | a friend; or whoever has with them just what is missing. Nobody turns down an arm who has only one |
| `Papers` | whoever has the papers, as long as there is anything in them that does as it is told |
| `Dark` | nobody was in |
| `Force` | they were tied, or on the ground, or had no hand to lift against it |

and otherwise it is no, and why. For somebody else it takes two hands. What one takes without a right to it has the owner's name on
it in the bag, and whoever saw it has seen a theft. How long it takes (`Society::takes`) goes by the hands that do it, by what has
rusted in, and by whether anybody is holding still for it: that is how long a thief has to stand there.

**Beforehand** they see it coming (`sees_it_coming`): what for, who is waiting there, and what was done to them the last time they lay
under such a lamp.

**What it is like** (`felt`) goes by that, by how much of its own the part had become (`Droid::own`), and by what it is: fear and
grief at a loss, more for one's own than for one that never was; nothing much for a wreck of an arm that one had for a week; joy
at a good one, disgust at a dirty one, and nothing like the joy at one's own. Whoever was switched off feels none of it. It is
kept for them (`Unfelt`), and when they are on again they count (`finds_out`). They know whose hand it was if it was
the one on the switch. Each limb is a memory of its own, however soon the next one came after it (`Person::remember`), and in the evening they
write it down: which part, whose it was, and whose hands those were (`what_it_writes`).

**Afterwards.** Every night a strange part is a little less strange (`settles`): half of it is theirs in a season, and nearly all in a year,
sooner if it is a good one and later for whoever is easily frightened. Until then they look at the hand, and try it (`at_its_own_hands`), and now and
then it does what it did for years on somebody else (`habit`); and it still knows how, and they learn a little of that
(`learns_from_the_hand`). A face to look at that has something missing would sooner not be looked at, and an arm that is made for carrying wants to
carry (`Bent`, added to what they would like to do next in `life/mind.rs`). When their own arm goes by on somebody else, they know
it (`own_on_another`); two who are friends give them back (`give_back`).

`Droid::about` says what there is to say of one part to whoever has it on: whose it is, how strong and clever against what they were drawn with,
whether it is on the wrong side, and the number that is stencilled on it. `clumsy` is how likely such a hand is to come down harder than it was
meant to, less so as they learn to hold back: it is what becomes of a cup (`life/chores.rs`). `handy` is what the two hands are worth between them,
and so how much of a day's fine work gets done (`Droid::gets_done`). A maid with a builder's arm is a worse maid and a better porter.

### Benches

Work is written on a ticket (`Job`): whose it is, what is to be done (`Ask`: mend, spray, fit, make, undo), and how many hours
of that are left. It is the clock that does it. Every quarter of an hour (`the_two_houses`, out of `Society::advance`) whoever
stands at a bench and knows how gets on with what they have in hand, or takes up the next: whoever has paid first, in the
order they came, and if nobody has asked for anything, the worst of what hangs on the wall. So it is the same whether
anybody is looking or not, nothing is done while the shop is empty, and all of it is kept with the world.

Whoever it is about lies on the bench for as long as it takes, or stands in a frame. In a good house they are switched off for it; in the
others somebody says that it will not be long. In sight (`at_the_works`, `fitting`) they go over when it is their turn, whomever they came with
(`called_over`), and lie down, and the fitter is bent over just that place, with an iron or a hammer, and it sparks. What nobody has on is
turned over under the lamp in the fitter's other hand (`bends_over`).

How well it is done is the house's: `bench_of` has the best grade there is to be had, by how good a house it is and who works there. Without
a fitter there is none. In a street that has no works there may be somebody who does it for six tenths of the money (`rough`): it
holds, there is solder down the side, and it is half way back again before it has left the bench. What is broken, nought, is a thing for a
works and for nobody else, for people as for the player (`Bench::takes`, `bench_to_mend`): the frame has to be pressed again. For the player that is a matter of
asking them (`mends_for_one`): whoever stands at such a bench, wherever in the world, and one has a part with one, or somebody.

**What is not there** can be made: one of its own make, from the frame up, for what it costs to have a broken one made good (`one_like_it`; the
machines at a works find the gap as well as the parts, `OnBench::there`). In a good house whatever does not go with the rest is changed for one
that does, whether she had got used to it or not; and one that is its own may go and have it done for itself.

**A new one** is somebody from the first quarter of an hour. The head is made first and woken early, for somebody has to say
whether it can feel its hands; then the body, then one limb after another. The first face it sees is the fitter's. If somebody has paid
for it, it is theirs from the beginning; if not, it gets a ticket and stands in the window.

A house that makes them has something behind it (`behind_it`), and whoever owns it leaves that in the till (`left_in_the_till`): what stands in the
window has all been bought in before anybody buys any of it.

**The window** is a row of people on round lights. They are on, they know each other, and every night the ticket is written
again and is a little lower (`window_at_night`). They can read. When a light is free whoever is next is had out of the packing case, or off the
post; when there is nobody left who could be, and money, one is made (`on_its_own_account`). At half of what they are worth they are sent to the
scrap works. Who buys them: whoever has money and has none, and whoever comes home to nobody (`would_like_one`); and any shop, school or office for
whatever it would have one for (`a_place_would_like_one`, by the same table that settled the town, `made::calls_for`).

### Where they go in the end

The scrap works gives money for anything and does not ask. What it gives for a part is always less than half of what that is worth (`gives_for`), a little more for what it
is short of this week, and that is what the board by the gate says (`short_of`). Somebody whose papers are handed over the counter (`is_scrapped` for the player, `sent_to_the_yard` for
anybody) stands in the hall until the scales are free, awake if they were awake; one in whom nothing does as it is told any more may be gone before
anybody has turned round. What becomes of them after that is not to be seen from up there: [the scrap works](scrap-works.md).

What comes up again comes up here. A part that can still be sold is hung on a peg, and the rest goes down the mouth (`kept_or_not`). A head that is worth the room is put on a shelf
with a price on it (`onto_a_shelf`), and there is somebody in it. There it waits. Somebody may buy it, and has bought somebody (`Stage::buy_droid`): it is fetched down for them and put
into their hands. When the shelves are full it goes down again.

At midnight (`yard_at_night`) whoever has lain in the street with nobody in them, and is nobody's, may be fetched in; the two best pieces go over to the factory in the
same town, that asks twice as much for them; the cart brings what else has come to an end somewhere; the town orders somebody for a lamp or a till that nobody is in
(`the_town_orders`); and every ticket on the shelves is written again and is a little lower. What is still good about anybody who was made and has died somewhere is hung up as well (`gather_the_fallen`).

A belt is what it looks like, wherever there is one (`Stage::belts`): it has a bed and two cheeks (`bed_of`), things fall on it as they fall on anything (`life/tumble.rs`), come to
lie between two of its bars, and are carried to the end of it and off, whoever put them there. The switch stops it. (The belts below the street are the works' own.)

And whoever is out of work and not too proud goes through the heap by hand (`heap_for`, `gleaned`; the player: `through_the_heap`).

### Everybody else

At midnight whoever has the papers looks at the state it is in, and whoever is their own looks at themselves (`thinks_of`). What
comes of that is a `Want`: to have something mended, to have one put on, to swap a good one for a bad one and keep the
difference, to be rid of somebody, to give an old one for a new one, to have somebody back from the scrap works, to have one made a second time,
to buy one, to sell what is in the bag, or to lift an arm off somebody at night (`Aim`). It goes by money,
by how fond they are of them, and by temper; and what is bought goes by who is buying (`best_buy`): a poor house takes what is cheap, and a good one
what is good, and what goes with the rest. Whoever has not got the money saves up, and the want is there meanwhile and says so (`much`,
under a half). Then somebody has to go: `Goal::Refit` is an errand like any other, and what is agreed on at its end is agreed on in one place,
seen or unseen (`about_a_part`; at the counter, `over_a_part`).

Some are put out in the night (`put_out`), and some are left where they stopped, until the cart comes.

### Money

Every coin goes out of one purse and into another. What the factory takes in is in its till; the scrap works belongs to the town, and the
town pays. There is no way to make any by carrying a part about:

* a house asks `ASKS` of what a part is worth, or more, by the season (`tide`: legs in winter, a builder's arms at harvest);
* a buyer goes by the grade *under* the one it has, whatever the wear (`resale`), and gives at the very most `MOST` of that;
* a grade costs more at the bench than it adds to that, at either sort of bench.

`prices_leave_no_way_round` tries all of it, in six seasons, on the cheapest and the dearest model of every class.

## Adding to it

* **Something else that can be done at a bench.** A new `Ask` at the end of the list, what it does in `finished`, what it says in
  `Job::label`, and a door to it beside `Stage::mend_part`. Take the money there, once.
* **Something else that people may want to do about it.** A new `Aim` at the end, what brings them to it in `thinks_of` or
  `parts_overnight`, where they go for it in `where_about_parts`, and what is agreed on in `about_a_part`. It is then done in both
  halves of the world.
* **A new way of losing a limb.** Call `comes_off` with the right `Leave`, and nothing else. The feelings, the memory and the arm that is
  found on somebody else next spring come by themselves.
* **Somewhere else that mends.** A line in `bench_of`, and in `benches_in`.

## Do not

* call `Droid::take` and leave it at that. Nobody will have felt it, nobody will remember it, and nobody will look for it.
* pay anybody more than `resale` times `MOST`, or let the bench be cheaper. Somebody will carry one arm from counter to counter until the
  town has no money.
* do any of the work in `Stage`. What gets on only while somebody watches is finished sooner for being watched.
* make a head a part. It has somebody in it; `Lump` with a `soul` cannot be put on anybody, sold by weight, or thrown away.

## Tests

`cargo test -p bloom_core -- life::works life::bay life::scrap life::owners`. `somebody_is_on_the_bench_and_can_be_watched` does it in a real
house with somebody standing beside it, `whatever_lies_on_a_belt_goes_along` runs a belt, `what_one_has_less_another_has_more` counts
the money, and `forty_days_of_it` leaves three towns to themselves and looks what has become of them: with `-- --nocapture` it says what was in the
tills, who stood in the window and how many hours nobody had anything to do. `what_is_not_there_is_made`, `the_smith_does_it_for_one_as_well`
and `in_a_good_house_everything_matches` are the three ways to a new arm.
