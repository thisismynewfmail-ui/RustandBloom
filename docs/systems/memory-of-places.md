# What people know about where things are

**Code:** `life/recall.rs` (all of it), used by `life/society.rs`, `life/stage.rs`, `life/sense.rs`, `life/law.rs`.
**Seen in the game:** F2, page *Places*.

## The idea

Nobody looks anything up. A shop nobody has shown somebody does not exist for them. Each
`Person` carries `haunts: Vec<Haunt>`, and every choice of *where* goes through it:

| `About` | A memory of | Kept, at most |
|---|---|---|
| `Place` | a building, and with it everything it is good for | 24 |
| `Thing(item)` | something lying about that could be picked up | 5 |
| `Soul(id)` | where somebody was last seen | 9 |
| `Ground` | country that paid for the walk (foraging) | 3 |
| `Dread` | somewhere to keep away from | 5 |
| `Sight(code)` | something in the ground, or against the sky, worth stopping for | 6 |

A `Haunt` knows how firm it was when last gone over (`sure`), how it has been there (`worth`,
-1 to 1), on how many occasions (`times`), at which hours it was found open or shut (a bit per
hour), how many people are usually there, and who said so if it is hearsay (`from`).

## How it changes

* **Forgetting.** `Haunt::firm(now)` is `sure * exp(-days / lasts)`, and `lasts` grows with
  `times`. One look is gone in a week or two; a weekly habit lasts for years; a fright lasts
  longest.
* **Going there.** `Society::been` runs when an errand ends: firmer, better or worse liked, and
  the hour is noted as open or shut. A wasted walk teaches the opening hours.
* **On the way.** `glimpse` and `pass_by` leave a faint trace of doors that were passed.
* **Being told.** `share(a, b)`: what `b` is short of, or a warning, or something `a` has seen that is news to
  `b` and to the whole town (`pass_on` in `life/findings.rs`), or a favourite. Trust decides
  how much of it sticks. In sight it is said aloud in the middle of a talk (`Stage::converse`), in
  the words `put` finds for it (`Topic::Where`, `Topic::Avoid`; `good_for` names what a place is
  good for); out of sight it is part of `meet`.
* **Coming for nothing.** They do not know a shop is shut until they are there. `in_vain` says how it
  is; `script` has them walk up, try the door, say something and go (`Step::Vain`), and `been`
  makes sure they will know better.
* **Not knowing.** `look_for(id, goal)` asks whoever is about, rings a friend, and failing that
  goes out to read the signs within about 70 to 110 m.

`Society::knows_for(id, goal)` is the question everything else asks: *the best place this
person knows of for that*.

## Adding to it

**A new kind of memory**
1. Add a variant **at the end** of `About`.
2. Give it a number in both `From` conversions (`Row`), again the next free one. Old saves keep
   working because the row is only ever extended.
3. Answer for it in `is`, `most`, `kind` and `firm`: when are two the same, how many fit in one
   head, how fast does it fade.
4. Call `person.impress(haunt, by)` where it is learned, and read it where it matters.
5. If it holds a person's id, pass that id through `re` in `life/estate.rs` (see
   [saves](../SAVES.md)), or it will point at the wrong person after the player takes over
   somebody's life.

**A new use for a building** needs nothing here: add it to `serves` in `life/society.rs` and
people begin to find it, recommend it and grow fond of it. If whoever has lived there all their life
should know it from the start: `settle_in` gives them the two nearest of each kind, and there is
room for 24. One kind more in its lists, and some of them no longer know where the watch is. Do it
as `know_the_armourer` in `life/armoury.rs` does, after everything else, and in the place of
somewhere they can do without.

## Do not

* read `towns[..].uses` to decide where somebody goes. That is what is *so*, not what they know.
* set `sure` yourself. `impress` merges with what is there and keeps `times` honest.

## Tests

`cargo test -p bloom_core life::recall`: once is forgotten and often is not; a stranger learns a
town; the row on disk comes back the same. `cargo run --release --example years` shows whether
a change has left people unable to find their dinner.
