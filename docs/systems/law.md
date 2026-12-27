# Wrongdoing and the watch

**Code:** `life/law.rs`; what is seen on the stage, `life/sense.rs`; walking up and saying it, `Step::Tell`, `Step::Call`,
`Step::Toll` in `life/stage.rs`; bells, `with_prop` in `life/hands.rs` and `hear_bells` in `life/stage.rs`; being taken by
the arm, `take_in` in `life/fight.rs`.
**Seen in the game:** a plate under the small map while there is a bounty; K; F2 on somebody, page *Life*.

## The idea

**No guard is ever spawned, teleported or told by the game.** A deed is known to whoever did it,
whoever it was done to and whoever saw. Everything after that is somebody's decision:

1. `Society::wrong(act, by, to, feel, at, seen)` puts it in the heads of those who know.
2. `take_up` asks each of them `duty(..)`: how bad was it, whose side are they on, how frightened
   are they, has somebody else surely gone already, do their own affairs bear looking into? Above
   nought they carry a `Word` until it is delivered or has stopped mattering (two days).
3. `find_help` says where they would go with it: to a guard they saw a moment ago, a friend in
   the watch, the watch house if they know where it is, a parent if they are small, a bell if
   everybody ought to know. It uses *their* memory of places, and can be wrong.
4. `tell_watch` is a conversation, face to face or over a handset. The guard remembers it as
   hearsay (`from`), and enters it in the town's book when back at a desk, or at once if they
   carry a handset.
5. `answer_call` sends that guard, and whoever can be reached by voice or handset, from where
   they stand, on foot. How many depends on `price`.

`holds_against(guard, who)` is what *that* guard has seen, been told or read. A guard who knows
nothing does nothing. `wanted` is only the sum of the books; `settle_up` closes them.

**How it ends.** Whoever has put their hands up, or lies on the ground, is walked up to and not shot at. One of the watch
who has somebody by the arm takes a fine, half as much again as the books say
(`Stage::bounty` is what it would cost the player now), and the books are closed. Whoever has too little owes the rest in
hours: a neighbour walks to the cell, and for the player `serve` in `life/keep.rs` lets them go by. The player can also talk down whoever is
after them, or pay them to forget it (`Upshot::StandDown`). Left alone, every line in a book loses a little each night
(`overnight_law`), and small matters are forgotten first.

## Adding to it

* **A new crime:** add the `Deed` at the end of the enum in `life/person.rs` with its words and
  weight, give it a `price` here, and call `soc.wrong(..)` where it happens, with everybody who
  saw it (`Stage::onlookers`).
* **Another way to raise the alarm** (a horn, a flare): a `Step` in `life/live.rs`, played in
  `life/stage.rs`, offered by `find_help`. It must end in `tell_watch` or `toll`; never call a
  guard out from anywhere else.
* **A building with a bell:** give its line in `civ/arch.rs` the feature `bell`.

## Do not

* call `call_out` because something happened. Only somebody who has *told* a guard may.
* raise `towns[..].alarm` yourself. `toll` does, when a person has rung a bell.

## Tests

`cargo test -p bloom_core life::law`: nobody comes who was not told; somebody goes for the watch;
a book must be read; bells are rung by people.
