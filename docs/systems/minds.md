# Minds: needs, moods, choices, habits

**Code:** `life/person.rs` (what somebody is), `life/folk.rs` (how they came to be it), `life/mind.rs` (what
they choose), `life/society.rs` (everybody out of sight), `life/stage.rs` and `life/live.rs` (everybody in
sight), `nn.rs` and `mood.rs`.
**Seen in the game:** F2, pages *Life*, *Mind*, *Ties*, *Skills*; F7 twice for the network itself.

## The idea

Nobody is ever switched off, and nobody follows a script. At the end of each thing they do, a person weighs
everything worth an hour of a life and does the one that weighs most. Near the player they walk it; out of
sight they keep a diary of appointments (set out, arrive, finish), so eleven thousand lives cost a few
milliseconds a second.

## Weighing

`mind::weigh` gives every `Goal` a number:

* **needs**, ten of them (`needs!` in `life/person.rs`): a murmur when nearly content, a shout when desperate
  (`pang`);
* **mood** (twelve feelings), **temperament** (from their genes), **persona** (words: *stubborn*, *devout*);
* the **moment**: hour, weather, whose shift it is, an alarm, whether a friend is about;
* **the network**: 42 senses, 22 in between, one leaning for each goal. Each people shares one (`Society::nets`),
  and it learns from everybody in it: `reflect` compares how an hour went with how it was expected to go;
* **habit**: their own, from doing it again and again.

`Society::next` takes the winner and `arrange` turns it into an `Errand`: where (from
[their own memory of places](memory-of-places.md)), when, and with whom. `finish_after` takes what came of it.

## In sight

`Stage::muster` gives a body (`Live`) to everybody within `REACH` metres of the player. `script` turns the errand
into `Step`s (go, sit, order, talk, stay) and `tick` plays them twenty times a second. A `React` (flee, fight,
help, listen) overrules the plan until it is over. When they pass out of sight `retire` hands the errand back.

`Live` holds what is true only while watched; `Person` holds what lasts. If it must survive being out of sight, it
goes in `Person`.

## Adding to it

**A goal, a sense, a trade, a persona word:** the recipes in [EXTENDING](../EXTENDING.md).

**A need.** Ten is a number other things count on: `Needs::list` returns `[f32; 10]`, and the interface lists the same
ten. Prefer a meter of its own beside the needs, as `crowded` is (see [company](company.md)). If it must be one of them:
add it to `needs!` with a start and an hourly loss, change the tens in `life/person.rs`, give it a goal that fills it, a
sense, and in `godot/scripts/ui/hud.gd` a line in `NEEDS`, and in `CARDS` or `PLAINTS`.

**Something that changes how people choose:** a term in `weigh`. Keep it under about half a point unless it is a
matter of life and death; the numbers there are what keeps people eating, working and sleeping.

## Do not

* push an `Errand` onto somebody to make them do something. Raise the need, the feeling or the knowledge.
* use `Rng` outside a `fork("tag")` of the owner's stream: a world must come out the same from the same seed.

## Tests

`cargo test -p bloom_core -- life::mind life::society life::stage`, and `--example years`: after a year purses and
stomachs should be steady, and births about match deaths.
