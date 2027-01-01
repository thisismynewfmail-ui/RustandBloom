# Wounds, sickness, dying and fighting

**Code:** `life/med.rs`, `life/fight.rs`; what it is done with, [weapons](weapons.md); blows in words, `life/tidings.rs`.
**Seen in the game:** health, blood and breath on the left console, and small plates over it for whatever else is the
matter; the bag, page *Body*; F2, page *Body*.

## The idea

There is no hit-point bar. A `Wound` sits in one of nineteen `Part`s, bleeds, hurts and may fester. Blood carries
oxygen; when there is too little of either the mind goes, and then the rest. Cold, heat, drink, poison, pain and shock
all act on the same few numbers. `Body::health` adds it up as one number for those who want one.

Harm comes in by one door, `Person::suffer` (or `hurt`, for whoever only knows where and how hard): people have it in the `Body`,
[androids](androids.md) in the part it lands on. Nothing outside `life/iron.rs` calls `Body::take` on somebody out of the world.

`Body::live(dt, effort, ambient, ..)` is time passing for a body; `strike` a blow; `treat` something from a medicine
bag; `knit` the slow healing. The same code runs for people in sight (`Stage::bodies`), out of sight
(`Society::finish_after`) and for the player, whose warmth, sleep and fevers are on
[a page of their own](keeping-yourself.md).

`Stage::wound_at` is where every blow, shot and shock arrives, whoever it is for: what it was, how high up, how far round. What is at that height is a matter of whose body it is (`Heights` in `life/bolts.rs`): a child's knee is
where a child has one, and an eye where that face has it.
The wound sits there and nowhere else, and so does the mark it leaves. What the player deals or takes is put into words on
the way ([tidings](tidings.md)). `shaken` is what they do about it: first the body by itself (`Reel`, `daze`, a knee that
gives, a hand that lets go), then whoever is in it. Some things go on for a while and pass off by themselves: `limp` limbs,
being `alight`, `acid`, `chill`, `ring`ing ears (`Body::fade`, which reckons fire and acid in small steps of its own, however
long the step is that it is given: `eaten`).

**What comes off somebody** who was born falls, and lies there (`life/bits.rs`): `Stage::comes_off` lays the limb out in boxes as long and as heavy as it was on them, throws it the way of the blow, and it
goes on like anything else with corners (`life/tumble.rs`): turns over, thuds, bleeds where it lands, rolls off a step, floats. Whoever saw it come off does not forget to look sick. At most twenty-four lie about at
once, for a quarter of an hour, and none is written into a save. On the screen it is `bloom_godot/src/strewn.rs`, unless blood is turned down to nothing in the settings. Nothing of a child's lies about. Whoever has lost a leg above the foot crawls to where they are going, and sits on the ground when they are there (`Body::one_legged`), until there is something in its place. (What comes off an android is a thing one can
pick up and put on again, and has always been: `life/berth.rs`.)

`fight` is one step of a fight: circling, closing, aiming, keeping out of the way while one loads, giving up. It goes by
the weapon in the hand: from how near and from how far it is any use (`comfort`), how many at a time (`burst`), whether
there is anything left in it, whether whoever holds it has any idea how it works (`fumble`). Most people do not fight;
`respond` in `life/sense.rs` decides who flees, freezes, yields, helps or fetches somebody.

`Body::endure` is for those who are not allowed to die: [the switches](creative-and-switches.md).

## Adding to it

* **A weapon, or a new way of being hurt by one:** [weapons](weapons.md).
* **A medicine:** a `Med` in `life/item.rs` and its arm in `treat`.
* **An illness:** `Body::ill` and `illness` (its name), where it is caught, and what it does in `live`.
* **A kind of wound:** a `Hurt`, how it comes about and bleeds (`way`, `Body::take`), how it heals in `knit`, how it looks
  (`MarkKind` in `body/build.rs`).
* **Something the player should notice in themselves:** a small plate, in `_state` in `godot/scripts/ui/hud.gd`
  ([the interface](interface.md)).

## Tests

`cargo test -p bloom_core -- life::med life::fight life::garden life::bits`: a scratch heals and an artery kills; help arrives in
time; whoever may not die is hurt all the same; each kind of harm does its own kind of damage wherever it lands; current
through an arm, and what is left of it; two soldiers who shoot and load; somebody with a thing in their hands that they do
not understand; an arm that has come off, and comes down on the floor. In the game itself: `drill=wounds`. How long a fight takes with each weapon, at each distance, is a table to look at:
`cargo test -p bloom_core life::fight::tests::table -- --ignored --nocapture`.
