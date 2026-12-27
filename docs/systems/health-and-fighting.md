# Wounds, sickness, dying and fighting

**Code:** `life/med.rs`, `life/fight.rs`; what it is done with, [weapons](weapons.md). **Seen in the game:** the dial at the bottom right; F2, page *Body*.

## The idea

There is no hit-point bar. A `Wound` sits in one of nineteen `Part`s, bleeds, hurts and may fester. Blood carries
oxygen; when there is too little of either the mind goes, and then the rest. Cold, heat, drink, poison, pain and shock
all act on the same few numbers. `Body::health` adds it up as one number for those who want one.

`Body::live(dt, effort, ambient, ..)` is time passing for a body; `strike` a blow; `treat` something from a medicine
bag; `knit` the slow healing. The same code runs for people in sight (`Stage::bodies`), out of sight
(`Society::finish_after`) and for the player.

`Stage::wound_at` is where every blow, shot and shock arrives, whoever it is for: what it was, how high up, how far round.
The wound sits there and nowhere else, and so does the mark it leaves. `shaken` is what they do about it: first the body by
itself (`Reel`, `daze`, a knee that gives, a hand that lets go), then whoever is in it. Some things go on for a while and pass off
by themselves: `limp` limbs, being `alight`, `acid`, `chill`, `ring`ing ears (`Body::fade`).

`fight` is one step of a fight. It goes by the weapon in the hand: from how near and from how far it is any use (`comfort`), how many at
a time (`burst`), whether there is anything left in it, whether whoever holds it has any idea how it works (`fumble`). Most people do not
fight; `respond` in `life/sense.rs` decides who flees, freezes, yields, helps or fetches somebody.

`Body::endure` is for those who are not allowed to die: [the switches](creative-and-switches.md).

## Adding to it

* **A weapon, or a new way of being hurt by one:** [weapons](weapons.md).
* **A medicine:** a `Med` in `life/item.rs` and its arm in `treat`.
* **An illness:** `Body::ill` and `illness` (its name), where it is caught, and what it does in `live`.
* **A kind of wound:** a `Hurt`, how it comes about and bleeds (`way`, `Body::take`), how it heals in `knit`, how it looks
  (`MarkKind` in `body/build.rs`).

## Tests

`cargo test -p bloom_core life::med life::fight`.
