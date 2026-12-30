# Weapons: who makes them, who holds them, what they do to people

**Code:** the gunsmith, `bloom_arms/src/piece.rs` and everything beside it; a weapon in somebody's hands, `life/wield.rs` and
`anim/wield.rs`; what comes out of it, `life/bolts.rs`; what it does to a body, `life/fight.rs`, `life/med.rs`, `anim/reel.rs`;
what it does to a mind, `life/arms.rs`, `life/awe.rs`; on the screen, `bloom_godot/src/arms.rs`, `bloom_godot/src/trigger.rs`,
`godot/scripts/blaze.gd`.
**Seen in the game:** the Shock Stick, seventh on the belt of everybody who begins; F1, page *Weapons*. F6, tool *Weapons*,
makes any other. How one is shown on the page: [the interface](interface.md).

## The idea

A weapon is a handful of numbers: a `Piece`. Whose make, which of thirty-four kinds, how good, which parts, which finish, what
it is loaded with, which quirks, a seed. Everything else follows from those, the same every time: what it is called, what it
does, what it is worth, what it looks like down to the last square of paint, where one takes hold of it, and how its works
move when it is fired and loaded. Nothing of that is saved, and nothing of that is drawn by hand. That is why there can be
billions of them (`arms count`), and why the one a guard dropped is still that one when a farmhand picks it up.

Nobody is told what a weapon is. Whoever grew up where cartridges come from knows a cartridge. The work of strangers has to be
puzzled out. What was done to somebody with one they remember by the weapon, by the harm, and by the place where it hurt.

![Sixty-four weapons of the gunsmiths](../img/weapons.jpg)

## The gunsmith

`bloom_arms` is a crate of its own, with no people in it and no engine, so that it compiles in seconds and one can look at what
one is making: `cargo run --profile quick -p bloom_arms --example arms -- look "Shock Stick" out.png` shows both flanks, the top, and what whoever
holds it sees. Two seconds after a change it is there. (`arms` by itself says what else it can do: walls of them, one weapon in every finish
of its maker, every material, every mark.)

| File | What it says |
|---|---|
| `bloom_arms/src/class.rs` | the thirty-four kinds (`Class`) with their numbers, the twenty kinds of harm (`Harm`), how each is held (`Hold`) and worked (`Action`) |
| `bloom_arms/src/maker.rs` | sixteen makers: what each makes, for which people, and what all their work does. (And a seventeenth, the great works, outside of `Maker::ALL`: they make weapons out of somebody, to order, and nobody comes by one by chance: [things with somebody in them](things-with-somebody-in-them.md). Two of those have to agree before they go off: [made to go about](made-to-go-about.md)) |
| `bloom_arms/src/parts/mod.rs` | the table of parts, nine `Slot`s; a file for each group of makers beside it |
| `bloom_arms/src/kit.rs` | the bench parts are made on: boxes, tapers, plates, joints, and the `Points` hands and eyes want to know of |
| `bloom_arms/src/paint.rs`, `bloom_arms/src/look.rs` | materials as ramps of six colours and how the light lies on them; the eight places they are used in (`Look`), and the letters drawings are made in |
| `bloom_arms/src/weave.rs` | how a material is worked: planed, chequered, quilted, etched, punched |
| `bloom_arms/src/skin.rs` | what is laid over a whole weapon: stripes, a dip in another colour, gold corners, a row of chrysanthemums |
| `bloom_arms/src/mark.rs` | what is stamped on it, and what the years take off its edges |
| `bloom_arms/src/finish.rs` | the list of finishes |
| `bloom_arms/src/coats/mod.rs`, `bloom_arms/src/coats/` | what each maker paints with, a file to each: `bloom_arms/src/coats/hob.rs`, `bloom_arms/src/coats/verrier.rs`, `bloom_arms/src/coats/union.rs`, `bloom_arms/src/coats/quietline.rs`, `bloom_arms/src/coats/raijin.rs`, `bloom_arms/src/coats/eisenbart.rs`, `bloom_arms/src/coats/shirakawa.rs`, `bloom_arms/src/coats/cinderlock.rs`, `bloom_arms/src/coats/wrackham.rs`, `bloom_arms/src/coats/sethar.rs`, `bloom_arms/src/coats/gutter.rs`, `bloom_arms/src/coats/tarnish.rs`, `bloom_arms/src/coats/visitor.rs`, `bloom_arms/src/coats/husbandry.rs`, `bloom_arms/src/coats/elder.rs`, `bloom_arms/src/coats/nobody.rs` |
| `bloom_arms/src/coats/steel.rs` | what is done to blades, whoever makes them |
| `bloom_arms/src/load.rs`, `bloom_arms/src/quirk.rs`, `bloom_arms/src/story.rs`, `bloom_arms/src/name.rs` | what it is loaded with, what else is odd about it, the ones people tell each other about, what it is called |
| `bloom_arms/src/mech.rs` | the works: what every part and each of the two hands does at any moment of a shot, of loading, of clearing a jam |
| `bloom_arms/src/frame.rs` | `Piece::facts` and `Piece::frame`: worked out once and kept |
| `bloom_arms/src/check.rs` | what may be wrong with one: a barrel in the air, a hand with nowhere to go |

The storied ones among them were measured off the pictures in `weapon_concept_images/`. Each pair here is such a picture and, beside or below it, what the
gunsmith makes of a few numbers:

![The concept pictures, and the same weapons out of the gunsmith's shop](../img/weapon_references.jpg)

### How they are painted

The pictures were measured face by face, and the paint keeps to what they do (`paint::measure` says how well):

* **A material is six flat colours**, each a small, even step from the next. Nothing lies in between, nothing is strewn.
* **The light is placed**: a little above the middle of a face, and down from there step by step to the foot and to both ends. Where one step
  ends may wander by a square, and by no more.
* **What sets one part off from the next is another material.** Metal, dark and trim have to be told apart at arm's length; a test counts how far apart
  they are (`Mat::apart`).
* **Patterns are drawn, and lie under the light.** A `Skin` is measured on the weapon and not on the part, so that a stripe goes on from the frame over the
  barrel; it is as light at the top and as dark at the foot as what it crosses.
* **A blade is one thing from the hilt to the point**, however many faces it is made of (`Spot::edge`, `back`, `far`): so a groove, or the wave that hardening
  leaves, runs all along it, and the ground edge stays bright. Blades have a pattern book of their own, `bloom_arms/src/coats/steel.rs`.
* **A mark wants a place that is all of one kind**, and gets none in the middle of a pattern or under a strap.
* **Wear is on the edges**: `Piece::worn` in four steps, bright chips where a holster rubs. The middle of a face stays clean.
* **What people tell each other about looks as they tell it**: nothing out of a book is laid over a storied one.

There are 423 finishes, two dozen or more to a maker, and none of them is only another tint: each says what all eight places are made of. Then there are
two hundred and fourteen pages of patterns, thirty for blades, and some two hundred and forty marks. The dearer a weapon, the likelier it has one of each.

`tools/beside.py "Closing Time" out.png` finds from where a reference picture was taken, lays the copy under it, and says how far the outlines and the
colours are apart.

A weapon is built with its grip at the origin, the muzzle toward -Z, 48 texels to the metre (a body has 32). What is swung stands on
its hilt: the tip toward +Y, the edge toward -Z. There are no fingers on any of them, and none are laid over them: a hand that
holds a weapon is one block, and the grip goes through the middle of it (`Animator::close_fists`).

## In the hands

`Wield` (`life/wield.rs`) is what is being done with a weapon and for how long: `Do::Draw`, `Ready`, `Aim`, `Fire`, `Load`, `Swing` and
the rest. It is the same for the player (`bloom_godot/src/trigger.rs` says what the finger does) and for everybody else
(`Stage::fight`), so nobody can do anything with a weapon that somebody else could not. A `Grasp` of it goes to the animator.

`anim/wield.rs` puts **the weapon first**: the butt in the shoulder and the bore on whoever it is meant for, the prongs at the height
of a chest, the blade over the head. The back turns to suit, and then each hand is brought to its place on the weapon. So a rifle
nobody has seen before is held as a rifle, and one with a longer stock is held further out. What the works want on top of that
(a kick, a magazine on its way to the belt) comes from `bloom_arms/src/mech.rs` as a `Moment`. In the first person the same thing happens
round an eye instead of round a chest (`View`).

**The feet** come before the hands: nobody shoots a rifle with their heels together. `footing` says how far apart they are, which of them is ahead and how
low the hips go, and for a blow which foot steps into it and how far the hips go with it. Whoever has never held one stands like somebody waiting for a coach.

Through a glass one sees with `Piece::glass`, how much nearer that makes things; the hands are out of the picture meanwhile and `godot/scripts/ui/eyeglass.gd` draws what its
maker has scratched on it. Somebody who sees themselves from behind (F5) looks out of their own eye for as long as it is at the glass. A whip is carried in a coil and unrolls when it is swung (`rolled`, `Piece::lash`); trinkets, tags and bells hang from `Bone::Charm` and are always a
little late. What is on its way from the belt to the weapon is in the hand (`Cargo`), and looks like what it is (`bloom_arms/src/ammo.rs`).

What somebody carries and does not hold hangs on them for all to see (`stage::slung`, `anim/wield.rs` `stowed`).

## What comes out of it

`Stage::discharge` (`life/bolts.rs`): lead and light are there at once; arrows, plasma, bombs and flame are `Bolt`s that take their time and
can be stepped out of the way of; current looks for whoever is nearest, and then for whoever is nearest to them. All of it ends in
`land`, which works out where on whom, and `Stage::wound_at`.

## What it does to a body

`Body::take` (`life/med.rs`) knows for each harm what armour stops, how it bleeds, whether bones go, and how dead it leaves a limb. A numbed arm drops
what is in it (`Stage::drop_arm`), a numbed leg folds up, somebody alight runs and then rolls. The `Reel` is what the body does by itself in the first
seconds; [the wounds and the healing](health-and-fighting.md) are the rest. Marks stay where they were made: two burnt dots from a prod are two
pale dots for life.

## What it does to a mind

All of it is in `Person.lore` (`life/arms.rs`):

* `know`: how well they would manage with it. Upbringing, trade, practice (`Lore::learn`), against how much it asks (`Weapon.knack`). Below a fifth they turn it over,
  pull at things, and in the end hit somebody with it (`Stage::fumble`). It may go off.
* `sees_weapon`: whether they would so much as recognise it. A farmer's daughter with a ray pistol pointed at her asks whether it is a lamp.
* `brand` and `flinches`: what was done to them. It fades slowly, is worse the second time, and comes back at the sight of the same kind, the same harm, or the same maker's work.
  It decides whether they fight, run, or beg; it is in what they say, dream, and tell the language model.
* `fancy`: how much they would like to be seen with it. Not what it does: how it looks, whether it goes with the coat (`becomes`), whose make it is, whether it
  frightens, a colour that everybody is born liking, and a whim.
* `best_slot`, `trusts`: which one they reach for in a fight, at this distance.
* `worth_taking`: whether one that is lying there is worth bending down for.

`life/awe.rs` is what they do about it: `covered` when one is pointed at them, `looks_it_over` when one is carried past, `eye_arms`, `pick_arm` and `strip` for what is lying
about, `up_again` when they are on their feet again and whoever did it is still there, `turn_over` when it is in their hands and they have to make something of it.
In the middle of a fight two of the watch, two out of one band, and whoever goes about with somebody know that it is meant for whoever stands behind them (`past_them`).

It is lowered as soon as there is no quarrel any more, and put away a few seconds later (`under_arms`, `at_ease`). `Live.calm` counts them: whatever uses a weapon
sets it back to nought at every step, and whoever is to go on holding one starts below nought.

`kit` says who has anything at all. It is worked out from the person, takes nobody's dice, and never gives anything to anybody under eighteen.

## Adding to it

* **A part:** a function in the file of its maker under `bloom_arms/src/parts/`, and a line **at the end** of `table!` (weapons are saved by the number of their parts). Then
  `cargo run -p bloom_arms --example arms -- check <maker> all 200` and look at `arms sheet`.
* **A finish:** a function in the file of its maker under `bloom_arms/src/coats/` that says what each of the eight places is made of (and, if it has one, what is laid over it), and a line at the end of `bloom_arms/src/finish.rs`.
  Its name may not be anybody else's, nor may that of a material: all of them are asked for by name.
  Look at `arms finishes <maker>`: if it could be taken for one of its neighbours it is not one yet. `arms clean <maker>` says which of its materials are too much alike.
* **A pattern:** a page in the maker's `COAT.book`, drawn in letters (`skin::motif`, `skin::frieze`, `skin::script`) or by one of the functions in `bloom_arms/src/skin.rs`; for blades it is a line in `BOOK` in `bloom_arms/src/coats/steel.rs`. `arms book <maker>` and `arms steel <maker>` show all of them.
  Most barrels are two or three squares high: what needs more room than that is seen on nobody's. **A mark:** a `Stamp` in `COAT.marks`.
* **A quirk, a story:** a line at the end of its table, for the same reason.
* **A maker or a kind:** a line in `makers!` or `classes!` (saved by name); then the compiler asks for the rest. A kind also needs an item (`things!` in `life/item.rs`), `id_of`, `feed`, and its
  ways of being swung (`Class::swings`) if it is not fired.
* **A kind of harm:** `Harm`, its row in `way` (`life/med.rs`), its reaction (`anim/reel.rs`), its sound (`thud` in `life/fight.rs`), its look (`godot/scripts/blaze.gd`),
  and the words for it, given and taken (`say_blow` in `life/tidings.rs`).
* **Something people do with a weapon:** a `Do`, its place in `Animator::spot`, and whoever begins it.
* **To have it all tried:** `godot --headless --path godot -- play drill=bench,arms,blaze` ([tests](../TESTING.md)).
* **To look at one closely:** `tools/shot.sh /abs/out.png -- mode=arms class=rifle do=carry,ready,aim,load@0.8` (`row=9` for a wall of them), one's own with `mode=own`, and
  `tools/blender/arms.py` for a Blender scene with its parts, joints, painting and movements.
* **To see what comes of it:** the range, `godot/scripts/studio_range.gd`: the game itself with somebody to try it on, step by step, however slow the machine is.
  `SHOT_FPS=20 tools/shot.sh /abs/out.png 960x540 res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=12 slot=6 range="farmer/0" close=1.35
  keys=attack:0.25-0.7 for=0.1,0.8,1.0,2.5,4 tell=1` is the Shock Stick and a farmer; `range="soldier/2/carbine/union soldier/6/shotgun/cinderlock" eye=4.6/1.7/35` are two soldiers who do not get on.

## Do not

* **Do not put a hand where a picture says it should be.** Mark the place on the weapon (`Points`) and let the arm go there; otherwise it fits one weapon and one arm.
* **Do not renumber a table.** `ledger` holds them in order.
* **Do not strew squares.** Not with dice in a part, not with noise in the shader (`godot/shaders/arms.gdshader`). Whatever is not where somebody would have put it is mud from two metres off.
* **Do not call `Piece::model` on the main thread.** It paints the whole weapon. `bloom_godot/src/arms.rs` has it done elsewhere.
* **Do not give a number to `Prop`** for a weapon that hangs on a wall: props are saved by position. Keep the piece in a table beside them.
* **Do not decide for people.** If they ought to be afraid of something, let them have seen it done.

## Tests

`cargo test -p bloom_arms` (every maker's every kind holds together, loading ends where it began; every ramp goes up in even steps, metal, dark and trim can be told
apart in every finish, all of it is as clean as the pictures, a stripe lies under the light, wear stays on the edges, nothing flickers), `cargo test -p bloom_core -- life::arms life::awe life::wield life::fight anim::`.
