# Androids on the screen and in the hand

**Code:** how a head lies, `anim/laid.rs`; how a part lies, hangs, is held, and what its picture is, `world/parts.rs`; what the right
button would do with one, `life/carry.rs`. On the bridge: parts as meshes and pictures, on the ground and on their pegs,
`bloom_godot/src/parts.rs`; whoever is between the player's hands, `bloom_godot/src/palms.rs`; everybody else's dolls,
`bloom_godot/src/cast.rs` and `bloom_godot/src/rig.rs`. For looking at all of it: `godot/scripts/studio_parts.gd`.

**Seen without the game:** `tools/shot.sh /tmp/a.png 1600x900 -- mode=parts class=all` (and `mode=icons`, `lying`, `held`, `shelf`; the
head of that script says what they take).

## The idea

Everybody used to be drawn from the ground up: where their feet are, and the rest follows. An android may have no feet, or be
nothing but a head on a shelf, and it is somebody all the same. So of whoever has no legs under them it is not the feet the screen
is told about but **the head: where the end of its neck is, and which way that points** (`Puppet::lie`). The rest of the doll goes
wherever that puts it, and everything the head does by itself, blinking, looking, speaking, rocking, goes on as with anybody.

What has come off somebody is a thing like any other, only that no two are alike. It is drawn by the hand that draws whole
androids (`form::loose`), once for each different one, on a thread of its own.

## A head that lies

| Step | Where |
|---|---|
| how it lies between two moments of the simulation | `laid::between` |
| the animator is told how it is turned, so that its hair hangs by the world's down and it knows whether it stands on its neck | `laid::told` |
| the rest of the doll goes where that head needs it: on the end of its neck it turns about that, on its cheek it rocks on the edge that is under it | `laid::node` |
| a head on a trunk, or one in somebody's hands, stands askew as far as the world goes and does not know it: what it looks at and what pulls at its hair are turned into its own terms | `laid::askew` |

`Doll::node` in `bloom_godot/src/cast.rs` is the answer, and **whatever asks where a part of somebody is goes by that**, never by a position and
an angle: `Cast::head`, `Cast::face`, `Cast::crown` (where words over somebody go: along the neck of whoever stands, straight up
over whoever lies), `Cast::limbs`, `Cast::bone`. So bubbles, names, sparks, the talk window's camera and the crosshair find a head in the gutter.

A head on a shelf does not move about, and there may be a hundred. Its doll is posed every third, sixth, twelfth or
twenty-fourth frame by how far off it is, no face further off than an arm's length is painted when six have been painted in that
frame already, and of the picture a whole body is painted on only that corner is kept which a head uses (`parts::cropped`).

**Where a machine has them** it is the machine that says where they are. A head that sits in a lamp, in a till or on a rack is where that has it just then (`Cast::set`, told by `bloom_godot/src/heads.rs`). Whoever hangs in the
[scrap works](scrap-works.md) is held by the points by which something has them (`Cast::milled`, `bloom_godot/src/milled.rs`): it is their own body, moving as it can, and a limb that comes off is the same limb in the grip that took it. Whoever has been
pressed is the block that they are, with a face in it that looks about (`bloom_godot/src/pressed.rs`); of two who are in one block only the first is drawn (`Cast::veiled`). And where there are a hundred of them, those who are a dozen metres off are drawn a
dozen at a time (`bloom_godot/src/works_many.rs`). Their own doll is out of sight then, and still where they are (`Cast::many`), so that `Cast::head` and the like find them all the same.

## In somebody's hands

Whoever is carried has a berth of `Held`, and whoever carries them holds out both hands (`Act::Behold`). `Animator::cradle` says where
between those hands a head of such a height goes; the doll of the one is posed after the doll of the other. A part
goes in one fist or in both (`parts::both_hands`, `cast::held_so`).

**The player's own.** One sees one's own arms through a longer lens than the world, and nobody can be drawn through both at once. So
whoever is between the player's hands lives once and is seen twice: the doll does the living, out of sight, and two doubles that
look like it (`NpcRig::twin`) stand in the hands one sees and in the hands others see. `Palms::seen` tells the cast where in the world one
sees it, for bubbles and for whoever looks at it.

Which of those one carries is in the hand is the belt's business: the one whose ticket lies in the place that is chosen
(`Stage::mind_the_hand`). Choose something else, and they are in the bag, where it is dark.

## The buttons

| | |
|---|---|
| right button | with nothing in the hand, on anybody who was made: their page, with a key to pick up whoever is nothing but a head (Shift takes them straight into both hands). With a part or a head in the hand: down, into a thing with a place for it, onto a body that lacks it, or onto a body that lies there without a head (`Stage::onto` says which, and the strip shows it; `Stage::hand_on` does it). |
| left button | with no weapon in the hand, a boot for whatever lies there with nobody's legs under it (`Stage::boot`); never the fist |
| use | talk to whoever one points at, or else to whoever is in one's hands (`Stage::keys`: with somebody in one's hands, a street one looks at has nothing to say to the key, and the key is free for them) |
| the second key for a thing | their page: what they are made of |
| drop | throws. Somebody thrown flies as somebody (`Stage::hurl`), and is not a thing for a moment |

## Parts

`stack_dict` tells a part apart by `part`, and writes down which one it was (`parts::note`): the number, `look`, is what everything
is asked for by. `part_icon(look, px)` and `part_mesh(look)` answer with nothing while it is being drawn; ask again. Whatever paints a slot goes by
`UI.pic`, which does.

What hangs on whose rack is known to whoever keeps the stock (`Stage::racked`); `Pegs` hangs it there. **One points at an arm and not at
the rack it hangs on** (`Pegs::looked_at`, by `looked_at` in `life/carry.rs`): it has its own name, its own corners of light and its own
card, and it can be taken down (`Stage::off_a_peg`), into the hand if there is nothing in that. In a house of one's own, or one that is
everybody's, either key or button does it. On somebody else's rack it is called "Steal", there is a key for it, and the right button leaves it alone.

A part that one looks at, lying or hanging, has its card beside it, as a weapon has (`_lay_open` in `godot/scripts/ui/hud.gd`).

## Bodies that are not a person's

What goes by how tall, how broad or how many-legged somebody is must ask, not assume. **Whoever was born is measured as people always
were** (`Doll::made` in `bloom_godot/src/cast.rs`): everything below is about those who were put together, and nothing about anybody else has changed.

* `Cast::extent` is the room somebody takes up, arms, treads and all: the box one points at. What a blow has to miss is less.
* `Cast::in_the_way` is how near one can come: a loader is broader than a clerk, and nobody stumbles over a head.
* Footprints are as broad as the foot. Whoever does not walk leaves a rut, and whoever hovers leaves nothing.
* A collar needs shoulders. A capsule is as long as people are, and whoever is longer is made smaller in it.
* Whoever is larger is seen from further off.
* How high somebody speaks: `voice_of` in `bloom_godot/src/play.rs`, by model, class, boards, the size of the head, how sound that is, and how much
  is left in the cell.

## Do not

* Do not go by `Puppet::pos` and `Puppet::yaw` to find a hand, a mouth or a neck.
* Do not hold a doll back because somebody is in a bag, and not send for another when they come out: whoever the snapshot does not
  show has lost their doll (`publish` in `bloom_godot/src/sim.rs`), and is dressed anew.
* Do not give a part a `tone`. That word means a weapon to every script there is.

## Tests

`cargo test -p bloom_core --lib -- anim::laid world::parts life::carry`: a head is drawn where it was put, however that is, and rocks without
going anywhere; everything has a picture, and no two the same; nothing hangs on two pegs; what is let go of goes where one points, there are as
many limbs afterwards as before, and nobody is in two places. With the engine, real keys and real eyes (`godot/scripts/drill_palms.gd`):

```bash
godot --headless --path godot -- play drill=palms,limbs,pegs,heads_up seed=5 culture=2
```
