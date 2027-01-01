# The display stand, and whoever is held

**Code:** the plate, what it is set to and whom it has, `life/stand.rs`; what goes on in whoever was born and is held by something,
`life/fast.rs`; how such a hold is laid on a body, `anim/fasten.rs` (on top of `anim/held.rs`, which came with the machines); the
plate itself, `world/goods/nest.rs`. What one sees of the field, `rust/crates/bloom_godot/src/field.rs` and
`godot/shaders/field.gdshader`; what its page asks, `rust/crates/bloom_godot/src/stand.rs`; the page, `godot/scripts/ui/stand.gd`.
**Seen in the game:** everybody has one in their bag at the start. Set it down, look at it with somebody in a capsule and press
the key for capsules (or lead somebody up to it on a chain); the right mouse button on the plate opens its page.

## The idea

A shallow plate, and over it a field that keeps somebody in the air by the wrists and the ankles. The plate is furniture. What it is
set to and whom it has is written down under its number (`Society::stands`). What whoever is in it makes of that is theirs, and works
the same for everything that ever takes hold of somebody who was born: `By` says what has them, `Seat` says where they are, how it
holds them and how that is to bear, and the rest is a person.

## How it works

| | |
|---|---|
| `Setting`, `DIALS` | Everything there is to turn. One list for the page, for whoever sets up a gallery of them, and for the language model. `Setting::by_chance` is how somebody with taste would have it, `Setting::told` how it is to hang there, in words. |
| `Stage::standing`, `turns_the_dial`, `lets_them_down` | What the page goes by. They work on any stand there is: on one's own, and on those in the gallery of a [nest](nests.md) (`life/nest/gallery.rs`), where the nest keeps how each is set and whom it has. |
| `Setting::strain` | How hard it is to bear, 0 to 1, and what of it is the worst: arms over the head, tight cuffs, spinning, leaning, height. |
| `Stage::onto_the_stand` | Whoever stands there goes up. It is what the law calls seizing somebody, and whoever sees it may say so. |
| `Stage::out_onto_the_stand` | The same straight out of a capsule. |
| `Stage::down_from_the_stand` | The field goes off. Whoever let them out who had not put them there is thanked for it. |
| `Stage::held_fast` | One step for somebody who is held: they are where that has them, and choose what they do about it. |
| `Fastened::hold` | From five numbers and a body to the pins and pulls that `anim/held.rs` works out. Nobody is a doll: they wrench, hang, crane their neck. |

**Nothing runs down.** While `By::stills` says so the needs of whoever is in it stand still, they do not bleed and do not heal.
They notice (`Mind::stilled`). What goes on is their head: hope sinks, memory is made, they talk.

**What they do about it** is a `Way`, weighed anew every few seconds in `ways_for` out of temper, hope, pain, who is standing there and
what they are to them: they plead, reason, rage, count, pray, warn somebody they like, joke with a friend who has put them there, shut
their eyes. A dial that is turned is felt at once (`feels_the_change`), and they know whose hand that was.

**On the stage and off it.** The diary has them down as captives (`Society::stays_fast`) at the place the stand says
(`Society::held_at`), so they are up there whether anybody looks or not, and after loading as well.

**Whoever carries the plate off** lets them down: `stands_turn` looks for each of them in turn.

## Who may be held

`Society::may_be_held` is asked by everything that puts anybody anywhere: grown people, alive, born, and not held by something else
already. Somebody who is made younger than that with F6 is out of it at once. What the field does is kept as decent as the collar:
everybody keeps on what they have on, and it holds somebody **upright, with their feet no wider apart than their shoulders**
(`Fastened::sane`); there is no dial that goes further, and none is to be added.

## Adding to it

* **Another dial:** a field in `Setting` with a default, its arms in `get` and `set`, a line in `DIALS`; what it does to `strain`, if it
  does anything, and to `fastened` or `Field`. It is on the page by itself.
* **Something else that takes hold of somebody:** a variant of `By` (at the end: it is saved), its arms in `held_at`, `seat_of`, `line` and
  `straits`. Put somebody into it with `Stage::takes_hold_of`, after `may_be_held`; let go with `comes_down`. Speech, reactions, the diary and
  the picture come along.
* **Another way of taking it:** `Way`, its `manner`, its weight in `ways_for`, its lines in `line`.

## Do not

* move whoever is held by setting `a.pos` from elsewhere: `held_fast` puts them back where the thing has them in the next step;
* free somebody by setting `bound`. `comes_down` gives them back their feet, their errand and their neck.

## Tests

`cargo test --profile quick -p bloom_core -- life::stand anim::fasten`: up, round and down again; never a child, whatever the interface
asks; out of a capsule; in sight and out of it; whoever carries the plate away; every dial does something; and one is in the bag.
