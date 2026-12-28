# Money, work and property

**Code:** `life/market.rs` (goods, prices, what a day's work makes), `life/trade.rs` (carters, wages, fees),
`life/estate.rs` (what can be owned), `life/rooms.rs` (a player's own business), `life/board.rs` (work wanted),
`life/armoury.rs` (weapons: who deals in them, buys them, is lent or left one), `life/counter.rs` (the same in sight).
**Seen in the game:** the purse on the left console; N for prices and shares; the notice board; the talk window's TRADE; a
bench of your own.

## The idea

Nothing is conjured. A baker at a bench turns flour from the town's `Market` into bread for the shop's shelf (`labour`);
what is left over goes to market, and carters fill other shelves from it (`life/trade.rs`). On a tailor's rail they hang
what is worn in that town (`rail`), and in a city that was never empty what has always been worn there (`elder_rail`).
Prices follow what was wanted and what was left (`settle`, overnight). Wages come out of tills, tills out of purses. A
`Firm` that cannot pay closes; an empty bench is a job for somebody.

A `Notice` puts its reward by when it is pinned up. Anybody may take it, player or not, and `hand_in` pays out when the
thing is done.

**Weapons are not goods.** Goods are poured into a `Market` and taken out again by the measure; a weapon is one in
particular (`Stack::piece`) from the day it is made, and only ever moves. `Firm::had` counts how many a place has ever
had in, and the next one follows from that number (`armoury::next_in`), so no two are the same one and a world gives the
same ones every time. What comes off an anvil is signed (`sign`); `cart` takes what a smith can spare to the dealer in the
same town, or to one in another, by and by (`to_spare`, `restock`, `Society::pack`). A town keeps its own in the watch house and the barracks, lends them to whoever stands guard
(`see_to_arms`, `Lore::lent`) and has them back. Everybody else finds out overnight whether they lack one (`Lore::lack`:
fright, work, nothing to put in it, one too many) or cannot forget one they have seen (`Lore::wish`), goes to see about it
(`Goal::Arm`) and strikes the bargain in `deal_in_arms`: by use, by taste, by what they can work, by purse. What the dead
had on them goes to whoever killed them, to whoever is left and would have it, or into the pawnbroker's window
(`settle_estates`). Whoever is watched does the very same, a step at a time (`Stage::haggle`).

**Where nobody lives** there is something in what can be opened: `left_behind` says what, purely from the seed, and
`lift_the_lid` makes it so. The famous ones (`STORIES`) are each somewhere, once, or not in this world: `Society::tales`.
`cargo run -p bloom_core --example finds -- 5` lists all of it, and where.

## Adding to it

* **A trade that deals in weapons:** a line in `rack` in `life/armoury.rs`; and somewhere for them to be seen, a
  `weapon rack` or a `display case` in its room (`ROOMS`). Which place holds how many, and how they lie: `life/counter.rs`.
* **A house of one people's own with a rack in it** (`civ/own`): there hangs in it what hangs in whatever it passes for
  (`like`). If that is nothing (a minster passes for a cathedral), a line in `besides` says what; the test `no_rack_is_bare`
  finds whichever has been forgotten.
* **Goods:** an item, a recipe, a trade that makes it in `labour`, a shelf that holds it in `life/folk.rs` (what each shop
  begins with), and a use for it: something nobody consumes piles up and is worth nothing.
* **Work that can be asked for:** a `Task`, its `terms`, when it is `done`, when a town pins it up (`pin_up`), and how a
  person goes about it (`toward`).
* **Something to own:** a table in `Society`, a price, what it pays; `holdings` lists it.

## Do not

* move a weapon by its number (`Bag::take` and `Bag::give`). That loses the one and conjures up another: `Bag::pull`
  gives the things themselves.
* give anybody coins from nowhere, or take them to nowhere. The sum should only change at the mint (`civic` wages) and
  the grave.

## Tests

`cargo test -p bloom_core -- life::market life::trade life::board life::estate life::rooms life::armoury life::counter`, and
`--example years` with a purse near 130 and food near a half after a year or two.
