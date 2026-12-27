# Money, work and property

**Code:** `life/market.rs` (goods, prices, what a day's work makes), `life/trade.rs` (carters, wages, fees),
`life/estate.rs` (what can be owned), `life/rooms.rs` (a player's own business), `life/board.rs` (work wanted).
**Seen in the game:** the purse on the left console; N for prices and shares; the notice board; the talk window's TRADE; a
bench of your own.

## The idea

Nothing is conjured. A baker at a bench turns flour from the town's `Market` into bread for the shop's shelf (`labour`);
what is left over goes to market, and carters fill other shelves from it (`life/trade.rs`). Prices follow what was
wanted and what was left (`settle`, overnight). Wages come out of tills, tills out of purses. A `Firm` that cannot pay
closes; an empty bench is a job for somebody.

A `Notice` puts its reward by when it is pinned up. Anybody may take it, player or not, and `hand_in` pays out when the
thing is done.

## Adding to it

* **Goods:** an item, a recipe, a trade that makes it in `labour`, a shelf that holds it in `life/folk.rs` (what each shop
  begins with), and a use for it: something nobody consumes piles up and is worth nothing.
* **Work that can be asked for:** a `Task`, its `terms`, when it is `done`, when a town pins it up (`pin_up`), and how a
  person goes about it (`toward`).
* **Something to own:** a table in `Society`, a price, what it pays; `holdings` lists it.

## Do not

* give anybody coins from nowhere, or take them to nowhere. The sum should only change at the mint (`civic` wages) and
  the grave.

## Tests

`cargo test -p bloom_core -- life::market life::trade life::board life::estate life::rooms`, and `--example years` with a
purse near 130 and food near a half after a year or two.
