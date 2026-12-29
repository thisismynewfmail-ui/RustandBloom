# Wrongdoing and the watch

**Code:** `life/law.rs`; what is seen on the stage, `life/sense.rs`; walking up and saying it, `Step::Tell`, `Step::Call`,
`Step::Toll` in `life/stage.rs`; bells, `with_prop` in `life/hands.rs` and `hear_bells` in `life/stage.rs`; being taken by
the arm, `take_in` in `life/fight.rs`; whose an android is and what that makes of a deed, `life/whose.rs`; one that is with the watch, `life/custody.rs`.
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

## When one of them is an android

A person is a person before the law. An android is what its papers say (`Society::whose`): somebody's, its own, or nobody's. `Society::costs(eyes, memory)` is `price` with that taken into account, and it is what `duty`, `take_up`,
`enter`, `brief` and `holds_against` ask. For whoever was born it is `price`, to the last digit.

| | what is done to its body (`Hit`, `Shot`, `Seized`, `Killed` ..) | what is broken, or taken |
|---|---|---|
| somebody's | nothing | owed to whoever has the papers (`to_be_paid_for`, `theft_of`) |
| its own (its papers were torn up) | as much as whoever is asked thinks that there is anybody there (`regard`); all of it, in its own eyes | the same |
| nobody's | nothing, though there are those who do not forget it | nothing |

**One law for the same cruelty.** A fist (`wound_other`), a boot (`punt`) and a throw (`hurl`) all end in `wrong_iron(act, by, who, worse, at, seen)`, which gives everybody who was looking the memory, and asks for money only if there is something to
show for it (`worse`) and it was not theirs who did it. Putting one out against its will is `Deed::Stilled` (`put_out_by`): it is seen, it costs nothing, and somebody who is fond of it may put it on again (`on_again`).

**Theft.** Whoever goes off with one, leads it away on a chain, or has an arm of it, has taken that from whoever has the papers: `theft_of(by, it, part, at, seen)`. The note of such a memory says what is gone, and `gone_off` makes a sentence of it. Whoever has
the papers knows who it was if they were standing there. Otherwise they find a place where it was (`finds_it_gone`, `part_missed`).

**That is mine.** Somebody who makes out one of theirs behind a stranger, in a stranger's hands, or an arm of it on another one, says so, and the street hears it (`knows_it_for_theirs`, asked by `appraise`). What comes of that is what they are like: they go up
to them (`Step::Claim`, `claims`), or to the watch. One on its own feet is called, and whether it comes is what always decides that (`minds`, against `Tug::hold`); a head is handed over, or pulled at, or it is not. If there is a sheet on the board that asks for it (`Task::Return`), whoever comes along with it has found it, and is thanked
(`glad_of_it`); and whoever has said that they would look for it is no thief (`has_it_fetched`). Once one of the watch has the thief by the arm, and knows of it, it goes home without them (`given_back`).

**What one of them does** it has done itself, but it has no purse. `take_in` asks `takes_one_in` first. One that belongs to somebody goes into the cell as a `Custody`, and stays there however much there is to do at home (`behind_bars`, asked by `stays_put`). Whoever has the
papers is sent word, over a handset, by a letter that it writes in there, or at midnight; and pays, or comes for it, or thinks of what another would cost (`wants_it_back`, `comes_for_it`). If nobody comes the bill goes after them and it is let out. For the worst of it (`GRAVE`, twenty
coins and more) somebody puts a hand to the back of its neck, and in three days it goes to the yard, as they call the [scrap works](scrap-works.md), unless whoever speaks for it is believed (`believed`); then it comes home, with its governor screwed down. The player does the same over the desk: `Ask::Bail`,
`Ask::Plead`. One that is its own answers for itself, like anybody.

**One face to a model.** Whoever has never had to do with it cannot tell it from the others in that town that were made to the same drawing and have the same thing on (`alike`). They name the one that they have seen about, and are surer of it than they have any right to be (`as_seen_by`).
A missing arm, or somebody else's leg, makes it certain. Whoever was with the wrong one at the time has that in their head (`was_elsewhere`), and says so to the watch if they like it well enough (`stood_up_for`).

**Its word.** What one of them has seen counts as far as whoever is at the desk takes it for a witness (`word_of`: `regard`, and that it does as it was made to); under a third it is not even written down. And about whoever has its papers it hardly says
anything at all (`holds_its_tongue`: the governor).

## Adding to it

* **A new crime:** add the `Deed` at the end of the enum in `life/person.rs` with its words and
  weight, give it a `price` here, and call `soc.wrong(..)` where it happens, with everybody who
  saw it (`Stage::onlookers`).
* **Another way to raise the alarm** (a horn, a flare): a `Step` in `life/live.rs`, played in
  `life/stage.rs`, offered by `find_help`. It must end in `tell_watch` or `toll`; never call a
  guard out from anywhere else.
* **A building with a bell:** give its line in `civ/arch.rs` the feature `bell`.

## Do not

* ask `price` what somebody has done if one of those who were made may be in it. Ask `costs`: it wants to know who is asking.
* tell whoever has the papers who it was, because it was theirs. They were there, or somebody tells them, or they do not know.
* call `call_out` because something happened. Only somebody who has *told* a guard may.
* raise `towns[..].alarm` yourself. `toll` does, when a person has rung a bell.

## Tests

`cargo test -p bloom_core life::law`: nobody comes who was not told; somebody goes for the watch;
a book must be read; bells are rung by people. `life::whose`: one law for a fist and a boot; a collar on one's own; that is mine, in all its forms; one face
to a model; whose word counts. `life::custody`: whoever has the papers answers for it; the worst of it; over the desk.
