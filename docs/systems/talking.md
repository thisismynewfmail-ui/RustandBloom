# Talking, touching, and the page it is all written on

**Code:** what is said, `life/talk.rs` and `life/patter.rs`; what the hands do and what is going through
their head, `life/face.rs`; with a model, [the language model](language-model.md); the window,
`godot/scripts/ui/meet.gd`, built from [the same parts](interface.md) as every other.

## The page

`Person::words: Vec<Said>` is everything that has passed between the player and that person: `You`,
`Them`, `Mind` (a thought that was read) and `Deed` (something done). It is saved with them, the last
`TALK_KEPT` lines of it, and a language model is given the end of it. Three things write to it:

* `Stage::jot(&mut parley)` after every turn of a conversation;
* `Stage::speak`, when somebody says something to the player out in the world;
* `person.keep_word(now, Voice::Deed, "You push Radka.")`, for whatever else happened.

## Lines

A `Topic` is *what is meant*. `pool` holds the ways of saying it, narrowed by persona, culture, mood and
how much they like whoever it is; `line` fills in `{you}`, `{place}`, `{tale}` and so on; `tone` slurs,
stammers or shouts it. `topic` picks what two people would talk about just now; `reply` what comes back.

An `Ask` is something the player can say. `Parley::choices` lists those that make sense, with the odds;
`Parley::say` rolls, answers and changes how they feel. What must then happen in the world comes out as
an `Upshot`.

## Hands

`Stage::may(id, Move)` and `reach_out(id, Move)`: a hug or a touch on the arm, only between grown people
and only with somebody who is awake, unbound and not afraid. Whether they are glad of it is worked out
from who they are and how things stand; if not, they step back and think less of you, and more so the
second time.

## Adding to it

* **Something new to say:** a `Topic` variant, its lines in `pool`. A test looks for `{slots}` left
  unfilled.
* **Something new to ask:** an `Ask` at the end of the list, a line in `choices` (when, how likely), its
  answer in `say`, words that mean it in `meant`, and a chip or a button in the window (`ASK` or `DO`).
* **Something new to do with the hands:** a `Move`, its deed and threshold in `reach_out`, a button in
  `DO`, and its rule in `_state`. If it is a kind of closeness, keep it behind `may`.
* **Something new in their thoughts:** an `add(weight, "...")` in `on_their_mind`.
* **How the window looks:** [the interface](interface.md). `NEAR` in `godot/scripts/ui/meet.gd` is how close one stands; their face is
  kept in the middle of what the window leaves free.

## Tests

`cargo test -p bloom_core life::talk life::face`.
