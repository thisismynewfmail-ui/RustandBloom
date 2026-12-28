# The collar, the chain, and ropes

**Code:** who is on it and how far they can get, `life/leash.rs`; the links, `anim/links.rs`; drawing
them, `bloom_godot/src/iron.rs`; the player's half, `bloom_godot/src/powers.rs` (`Grip`) and
`godot/scripts/player.gd` (`_hands`); its shape, `world/things.rs` (`collar`). Ropes and gallows are
a separate, simpler thing: `life/ropes.rs`.

## Two simulations, on purpose

| | Decides | Runs |
|---|---|---|
| `life/leash.rs` | how long the chain is, who pulls whom, what they feel | 20 times a second, with the simulation; saved |
| `anim/links.rs` | where each of some seventy links is | every frame, on the screen's side; never saved, never decides anything |

**The leash** has one rule: it is as long as it is. `hold` is how many newtons somebody can resist
with: their weight, what is underfoot, how strong they are and whether they mean to
(`Bearing`). If the pull is stronger they come, a step at a time if they can keep up; if it is not,
the *player* cannot go any further (`BloomWorld::lean`). A sudden jerk takes them off their feet;
hours of it bruise. The collar ties neither hands nor feet: whoever is willing walks, jumps and climbs after you with the
chain slack; whoever is not is dragged, up a step too (`ledge`). It drags the player by the rules of walking (`nudge`), so
that nobody is ever pulled into a wall.

**The links** are solved in twelve small steps a frame. Every joint falls, swings, is pushed out of
blocks, furniture and limbs, drags on what it lies on, and passes the pull along. How much they
knock together is counted, and that is the rattle you hear.

**What they lie on.** `Cast::limbs` gives the captive's body as `Round`s, as thick as that body and its
clothes really are, and a skirt as cloth. **The slack** is gathered in: `Iron::show` lets no more hang
between the two than the distance asks for (`shown`), hand over hand, and hangs the rest in loops from
the fist (`coil`). That is only how it looks. How far they can get is `Leash::out`, and nothing else.

## How it is taken

`take_it` picks a `Bearing` every few seconds out of temper, courage, fear, what they think of you, how
roughly they have been handled, how long it has been, and whether you are looking: stunned, meek,
stiff, digging in, hauling back, pleading, bolting, sitting down in the road, or (from a good friend
with a sense of humour) laughing about it. `uncollar` puts back the errand it interrupted; what they
do next (run, go for you, shout, walk off, let it go, sink down) is theirs too. Everybody who saw it
closed may go for the watch: see [law](law.md).

Round the neck of an android it is another matter (`Society::made_fast` in `life/whose.rs`). One's own is nobody's
business, whatever people make of it (`sees_the_chain`). Somebody else's is being taken away, and that is theft from
whoever has the papers. If it is nobody's there is no price, and those who think that it was somebody do not forget it.

**Grown people only.** `Stage::collar` refuses anybody under eighteen, whatever the interface asks.

## Adding to it

* **Another way of taking it:** a `Bearing` variant (at the end: it is saved), its weight in `take_it`,
  what the body does in `on_the_chain`, how firmly it holds in `pull_chains`, and its lines in
  `Topic::Collared`.
* **A chain between two other things** (a dog and a post): `Links::new(a, b, length)`, then `step` every
  frame with the ends, nearby boxes and `Round`s. It knows nothing about people.
* **Heavier or lighter chain:** `PITCH` and `WIRE`. `ring()` makes the mesh to match.

## Do not

* let the links decide anything. They run at the speed of somebody's screen; the leash runs the same everywhere.
* take the player's hand on trust. `You` comes over from the screen's side when it can, and right after somebody has been
  set down elsewhere it may say little more than where they are. `pull_chains` puts a hand that is out of arm's reach
  back on the end of the arm; before it did, the chain now and then fell out of it.
* put a collar on by setting `bound` or pushing a `Leash`. `collar`, `uncollar` and `unleash` also see to the errand,
  the memories, the bystanders and the thing in the bag.
* move the rule about grown people into the interface. It is in `Stage::collar`, and tested there.

## Tests

`cargo test -p bloom_core -- life::leash anim::links`: never on a child; never further off than the chain is
long, whoever they are; up a step with the chain slack if they are willing; the errand comes back; it hangs in the curve a real chain hangs in and does not
stretch; it stays out of walls; it is quiet when it is still.
