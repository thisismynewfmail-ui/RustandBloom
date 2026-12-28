# Talking, touching, and the page it is all written on

**Code:** what is said, `life/talk.rs` and `life/patter.rs`; about weapons, `life/say.rs` and `life/lines.rs`; what is left
of what was done with them, `life/after.rs`; what the hands do and what is going through their head, `life/face.rs`; with a
model, [the language model](language-model.md); the window, `godot/scripts/ui/meet.gd`, built from
[the same parts](interface.md) as every other; a word in passing, `godot/scripts/ui/say.gd`.
**Seen in the game:** E on somebody; Y.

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

## Weapons

`Topic::Arms(Say, name)` is anything said about a weapon or to one. The words are the tables in `life/lines.rs`, one arm of
`lines` for each `Say`: what anybody would say, what each people would, and then, more readily, what somebody of this
temper or trade would, or about a thing of this kind. `Matter` (`life/say.rs`) knows who is speaking, about which weapon,
how well they know it (`Person::know`) and what was once done to them with one (`Lore::dread`); it fills in `{thing}`,
`{a}`, `{part}`, `{who}`, `{ago}` and the like. `Person::calls` is what somebody would call a weapon they see: a revolver,
a gun of some sort, some sort of red lamp. `bloom_arms::name::called` puts a weapon's own name into a sentence.

`on_mind` is what about weapons comes up between two people, `answer` what is said back, and `take_in` what is different
afterwards: whoever is told what a thing is knows a little more, whoever is sat with is a little less afraid, and what is
sold has changed hands. Somebody under eighteen only ever asks what it is, calls for help, or runs (`small`).

`life/after.rs` is the long part of it: nights (`bad_night`, and `tosses` in a bed one can see), keeping away from whoever
did it (`shuns`, `shies`), company that helps (`solace`), and what they answer when they are asked about the mark on their
arm (`about_the_mark`).

## Those who were made

`Topic::Droid(Cog, seat)` is anything said by an android, to one, or of them; and most of what an android says about anything else goes the same way. They have [a page of their own](androids-talking.md).

## Asking

An `Ask` is something the player can say. `Parley::choices` lists those that make sense, with the odds;
`Parley::say` rolls, answers and changes how they feel. What must then happen in the world comes out as
an `Upshot`.

## Hands

`Stage::may(id, Move)` and `reach_out(id, Move)`: a hug or a touch on the arm, only between grown people
and only with somebody who is awake, unbound and not afraid. Whether they are glad of it is worked out
from who they are and how things stand; if not, they step back and think less of you, and more so the
second time.

## In passing

Y opens a line to write on, under what the others say, and the world goes on meanwhile. Whoever is under the crosshair
hears it; or whoever one is speaking with already; or else the nearest in front of one who is awake. The end of the line
says who that is.

It is the same conversation as in the window, only without one: a `Parley`, opened, put and closed by the same functions
of `BloomWorld` (`talk_open`, `talk_type`, `talk_close`). So it is on their page afterwards, a language model answers if
there is one, and whatever comes of it comes of it. They stand still for it (`hold`), say their answer like anything else
that is said, over their heads and at the left, and go about their business when nothing more comes. What cannot be done
in passing, trading or taking a room, opens the window for it.

## Adding to it

* **Something new to say:** a `Topic` variant, its lines in `pool`. A test looks for `{slots}` left
  unfilled.
* **Something new to say about weapons:** a `Say` at the end of the list, its arm in `lines`, and where it comes up:
  `on_mind`, `answer`, or whatever happens on the stage. Nothing that is not so: a line about a hand belongs behind
  `m.hand()`. The tests in `life/say.rs` read every line of it in a few hundred mouths.
* **Something new to ask:** an `Ask` at the end of the list, a line in `choices` (when, how likely), its
  answer in `say`, words that mean it in `meant`, and a chip or a button in the window (`ASK` or `DO`).
* **Something new to do with the hands:** a `Move`, its deed and threshold in `reach_out`, a button in
  `DO`, and its rule in `_state`. If it is a kind of closeness, keep it behind `may`.
* **Something new in their thoughts:** an `add(weight, "...")` in `on_their_mind`.
* **How the window looks:** [the interface](interface.md). `NEAR` in `godot/scripts/ui/meet.gd` is how close one stands; their face is
  kept in the middle of what the window leaves free.

## Tests

`cargo test -p bloom_core -- life::talk life::face life::say life::after`.
