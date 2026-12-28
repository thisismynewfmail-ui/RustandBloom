# The plant under the yard

**Code:** `life/mill.rs` (what there is in it, and what a load is), `life/mill/run.rs` (it goes, by the second), `life/mill/flow.rs` (what each machine
does to whoever is in it, and what comes of that), `life/mill/stores.rs` (what is put away, and fetched again), `life/mill/floor.rs` (who hands
to whom), `life/mill/view.rs` (where everybody is, and how they are held), `life/mill/seen.rs` (with somebody looking on), `life/mill/desk.rs` (over the
counter, the button, and who takes whom down), `life/mill/verbs.rs` (what one can do standing before it), `life/mill/hands.rs` and `life/gloat.rs` (those
who work there, and what they have to say), `life/mill/tests.rs`. The building: `civ/own/well.rs`, and the rails, belts and chutes in it `civ/track.rs`. Who
the crew are: `droid/crew.rs`, and one drawing each, `droid/crew/hob.rs` (the fire), `droid/crew/clinker.rs`, `droid/crew/pestle.rs` (the hammer), `droid/crew/snips.rs`,
`droid/crew/bodkin.rs` (the needle), `droid/crew/rake.rs`, `droid/crew/deacon.rs` (the desk), `droid/crew/ditto.rs`, `droid/crew/forty.rs`, `droid/crew/lamprey.rs`. What a press makes of
somebody: `droid/press.rs`. How somebody hangs who is held by the wrists: `anim/gripped.rs`. How it sounds: `sound/foundry.rs`. On the
screen: `rust/crates/bloom_godot/src/mills.rs`, `rust/crates/bloom_godot/src/plant.rs`, `godot/scripts/ui/plant.gd`, `godot/scripts/ui/yard.gd`.
**Seen in the game:** at the recycling centre of every town and capital of Meridian, and the reclamation yard of every one of Kurogane. The hall and the shop
are open to anybody. The stairs go down four floors, and nobody has ever locked them.

## The idea

Somebody hands an old one over a counter and is paid for it. This is what is behind the counter, and all of it is really there. Whoever goes in is
somebody until there is nobody left, and is at one place at every moment of it: on the mark, on the rail, in the arms of a machine, on a shelf in
the dark. Nothing is a picture of anything. An arm that comes off somebody goes along a belt, and is looked at, and hangs on a hook, and is sold
upstairs to somebody who needs one, and it was theirs. So whoever gave away the wrong one can go down and look for them. They may still be
there. They may be in a block, and still be there.

There is one plant to a yard, and one function that makes it go (`Mill::tick`). It goes twenty times a second while somebody is near and once a second while nobody
is, and comes to the same. What it looks like is worked out from how far it has got, and from nothing else (`Mill::grip`): the books, the stage and the
screen all ask that, so a wrist is where the clamp is.

## How it works

### What goes through it

Everything on its way is a `Load`: somebody (`What::Who`), a body with nobody in it (`What::Husk`), a part, a yoke that waits for whoever was in it,
gravel, metal. A load is in one `Spot`: on a line, so many metres along it; in one of the hands of a machine; or kept somewhere. Whoever is on it has the `Berth::Line` that says which
load they are. Where they are going is their `Fate`, which is what was ticked on the form (`wish`), or what the lamp has made of
them (`judges`): to be sold as they are, to pieces, to be made into another, or down.

### From machine to machine

Nobody has written down who comes after whom. A machine has ports and a building has tracks, and where the end of a track is at a port, or a track goes past
one, there is a way (`Floor::with`). Whoever comes by is taken by the first machine that wants them (`wanted`): it wants everybody it has not
seen yet, or those who are meant for it. When it is through it gives them back by one of its ports (`Does::Gives`), and if there is no room there it stands
there with them, and everything behind it waits.

| floor | | |
| --- | --- | --- |
| the hall, and the shop | the scales, the hatch, the marks to wait on; a rail with whoever is for sale as they are, racks, the till | anybody may be here |
| receiving | frame loader, stripping station, washing cage, assaying carousel, picking belt | first of all whatever is in their pockets |
| the stores, and to pieces | two disassembly frames, head lifter, winding engine, limb stacker, stitching bench; and the silo, forty places | |
| breaking | jaw, shredder, separating drum, claw; compactor, drop forge, and the stack | |
| the fire | crucible, ladle, casting wheel, quenching tank; and what was there before the building | |

A chain goes through all of it, and brings up what somebody upstairs has a use for.

**What a machine does is said by its beats** (`Beat::does`; [machines with joints](machines-with-joints.md)), and done in one place (`Mill::does`): the
arm comes off the person at the moment at which it comes off on the screen. What is good is worth a hook to them (`keeps`), what is not goes on
down; heads go to the others in the silo, and there they are awake.

**It empties by itself.** What has hung there longest has to make room, heads that nobody buys are taken for lamps and tills, some of what
is kept is sent up when there is a gap on the shelves (`wanted_upstairs`), and what comes in at night when nobody has brought anything is what lies
in the streets of the town, and what falls down the shaft. A yard that nobody has been to has been going all the time (`first_morning`).

### Down there

Whoever is on it is as awake as they were. They see whoever is before them, and say something to what is done to them, to that and to nothing else (`Touch`,
`what_is_heard`, `what_is_said`). The crew are ten androids of models that nobody can buy, and they like it there: each minds the machines they
are fond of (`dear_to`), stops one now and then with somebody in it for as long as it takes to begin to hope (`is_teased`), and has things to say
that belong to them alone. What frightens every other android gives them pleasure (`cruel`).

One can do something about it. Every machine can be stopped where it stands, or all of it by the red knobs and at the desk (`stops_it`); what has got
into one can be pulled out with one's own hands; and as long as a thing stands still whoever is in it can be let down (`takes_them_down`), and will remember who that was. The other way
about as well: whoever one has with one can be given to a machine (`puts_them_in`), and what is laid on a belt goes where that goes, whoever put it there. The belts carry whoever
stands on them, and the mouths at the end of them do not ask who it is (`has_a_foot_in_it`). Whoever is in a block can be taken to a works and cut out of
it (`have_them_cut_out`).

## Adding to it

* **A machine.** Build it ([machines with joints](machines-with-joints.md)), with ports, and the tag `mill` on its line of the furniture. Set it down in `machines` in
  `civ/own/well.rs`, after all the others, lay a track to it in `tracks`, and say whom it wants in `wanted` and where it puts them in `where_to`. The test
  `everything_hangs_together` says which of its ports nobody has found a way for.
* **Something that can be done to somebody.** A line in `Does`, and what it means in `Mill::does`. If it hurts, a `Touch` for it, and what they say.
* **One more of the crew.** At the end of the list in `droid/crew.rs`, with a drawing; what they are fond of in `dear_to`; what they say in
  `life/gloat.rs` and in `life/makes.rs`.
* **A people's own yard.** The plan in `civ/own/well.rs` is a table of measures (`Plan`): another one, with the same names in it.

## Do not

* Ask the society for its plant from inside the plant (`mill_at`): while it goes it has been taken out of the books. What is to go into it meanwhile is
  put into `works.belt`.
* Let two things be in one place, or anybody be on a line that does not know them. `is_whole` in the tests looks for both.
* Make somebody out of nothing for the look of it. A lit eye is somebody, with a name and a past; whoever is only there to fill the rail is dark.
* Take the clothes off anybody for anything but the pockets in them. What is under them is a moulded shell, and that stays on.

## Tests

`cargo test -p bloom_core -- life::mill civ::own::well civ::track droid::press`. `somebody_goes_all_the_way_through` follows one of them over the counter and through all of it,
`seen_or_unseen_it_is_the_same` lets two plants go at two speeds, `it_goes_all_night` looks whether anything is ever heaped up or has nothing to do.
