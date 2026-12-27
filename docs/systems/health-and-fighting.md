# Wounds, sickness, dying and fighting

**Code:** `life/med.rs`, `life/fight.rs`; blows in words, `life/tidings.rs`.
**Seen in the game:** health, blood and breath on the left console, and small plates over it for whatever else is the
matter; the bag, page *Body*; F2, page *Body*.

## The idea

There is no hit-point bar. A `Wound` sits in one of nineteen `Part`s, bleeds, hurts and may fester. Blood carries
oxygen; when there is too little of either the mind goes, and then the rest. Cold, heat, drink, poison, pain and shock
all act on the same few numbers. `Body::health` adds it up as one number for those who want one.

`Body::live(dt, effort, ambient, ..)` is time passing for a body; `strike` a blow; `treat` something from a medicine
bag; `knit` the slow healing. The same code runs for people in sight (`Stage::bodies`), out of sight
(`Society::finish_after`) and for the player, whose warmth, sleep and fevers are on
[a page of their own](keeping-yourself.md).

`Stage::wound` is where every blow, shot and shock arrives, whoever it is for. What the player deals or takes is put into
words on the way ([tidings](tidings.md)). `fight` is one step of a fight: circling, closing, aiming, taking cover, giving
up. Most people do not fight; `respond` in `life/sense.rs` decides who flees, freezes, yields, helps or fetches somebody.

`Body::endure` is for those who are not allowed to die: [the switches](creative-and-switches.md).

## Adding to it

* **A weapon:** a line in `things!` with `Weapon(arm(..))` or `Weapon(gun(..))`; a `How` only if it hurts in a new way.
* **A medicine:** a `Med` in `life/item.rs` and its arm in `treat`.
* **An illness:** `Body::ill` and `illness` (its name), where it is caught, and what it does in `live`.
* **A kind of wound:** a `Hurt`, how it bleeds in `strike`, how it heals in `knit`, how it looks (`MarkKind` in
  `body/build.rs`).
* **Something the player should notice in themselves:** a small plate, in `_state` in `godot/scripts/ui/hud.gd`
  ([the interface](interface.md)).

## Tests

`cargo test -p bloom_core -- life::med life::garden`: a scratch heals and an artery kills; help arrives in time; whoever
may not die is hurt all the same. `life/fight.rs` has no tests of its own yet: whoever changes how a fight goes writes the
first.
