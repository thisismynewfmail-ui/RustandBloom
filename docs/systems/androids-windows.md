# The windows about androids

**Code:** what one may tell an android and what it makes of itself, `life/bidding.rs`; everything the pages ask, `bloom_godot/src/droids.rs`.
The pages: `godot/scripts/ui/droid.gd` (one of them), `godot/scripts/ui/works.gd` (a machine at a factory), `godot/scripts/ui/showroom.gd`,
`godot/scripts/ui/another.gd` (somebody made a second time). What they have in common, `godot/scripts/ui/droid_page.gd`; a part in a slot and the card about it,
`godot/scripts/ui/droid_card.gd`; the page F2 has for them, `godot/scripts/ui/droid_leaf.gd`; the overseer's tool, `godot/scripts/ui/droid_bench.gd`.
**Seen in the game:** the right button at any android, with nothing in one's hand, or F; *Parts* in the talk window and in F2; the machines, plinths and racks of the
[two houses](androids-places.md); F6, *Androids*. The four pages of the scrap works are with [the scrap works](scrap-works.md), and stand on the same `DroidPage`.

## The idea

There is somebody on the other side of all of this. So the page about an android is not a page about a thing: it stands in the middle of it, alive, looks back,
and says what it makes of itself just now. Everything one does to it on that page is done to somebody out there in the same moment, and the world goes on
meanwhile. The windows decide nothing. Whether it lets one, what comes off worse and what anything costs is said by the library, and whatever cannot be done
says why in a whole sentence; a key that is dark has that sentence for a tip.

**A part on the cursor has not come off.** Whatever is taken off somebody loses a grade, and that must not happen because somebody shut a window or thought
better of it. So a part one has taken hold of is only *said* to be held (`_lifted`), and comes off when it is let go where it can stay: in the pack, over the spares, or
at another socket, which is one step (`Stage::shift_part`) and costs one grade.

## How it works

### One of them

`world.droid(id)` says everything there is to know, once every 0.4 s and after everything one does. What is in it that is not plain from its name:

| | |
|---|---|
| `parts` | by the name of the socket, each like a slot of a bag and with `own` (how much it has become its own), `mine` (it was made with it), `askew` (a left arm in a right shoulder) |
| `sockets`, `lacks` | where something could go; where nothing is |
| `may`, `near` | why one may not touch it, and that it is too far off; empty if neither |
| `bids` | why it would not do as it is told, for `follow`, `wait`, `home`, `work`, and why it cannot be sent out for `food` or to a socket (`fill`); empty if it would |
| `able`, `bars`, `person` | what it can do, against a person's 1; how long the bar for that is; and how long a person's would be |
| `lasts` | hours that are left in the cell |
| `say` | what it makes of itself, in its own words; nothing, if there is nobody in |
| `today` | what it has done since midnight, in a sentence (`Society::so_far_today`) |
| `house`, `offer` | the house one is standing in, if that deals in androids, and what they would give |

Everything that does something (`droid_fit`, `droid_strip`, `droid_shift`, `droid_switch`, `droid_cell`, `droid_bid`, `droid_send`, `droid_name`, `droid_free`, `droid_lift`, `droid_down`,
`droid_stow`) gives back nothing if it is done, or why not.

While the page is open, whoever it is about stands still for it (`Stage::attend_to`), unless they are running or fighting, and goes on afterwards with what they were at or with
what they have been told.

It stands behind glass, and it is not a picture of it: a second camera looks at the same somebody out there (`DroidPage._watch`), from as far off as they need (`droid_room` is how much of the world they take up as they stand, sit or lie
just now, so a crane arm fits in and a head on the ground fills the glass), with a lamp of its own for whoever is looked over in the dark, which nobody else in the world is lit by. Points on it are where its joints are (`droid_joints`). If it would
not do something, or something cannot be done, that stands across the foot of the glass, where one is looking anyway (`_heard`).

A head, or a head on a trunk, is picked up more often than anything else is done with it, so the first and largest key on its page is that one: *Pick it up*, *Take it out* if it is in a lamp or a machine, *Put it down* if one has it in one's hands.
In a bag, a press on such a head takes it on the cursor like anything there, and a second one opens its page.

### Whose word counts

`Stage::heeds` is asked before every order. Somebody else's does what is said there; one that is nobody's can only be asked. Whoever has the papers has the governor on their side
(`Droid::compelled`), and that is usually enough; those of the same house, and those who work for the place that has it, have a little less of it, and whoever stands at the same counter less again
(`rank_with`, [on whose say-so](androids-and-people.md)). Where it is worn, and where whoever is asking has given it reason, it is not: then it has heard one, and stays where it is.
`Bid::Work` looks for something to do in the house one is standing in: a bench of one's own, work about one's own house, or a bench nobody sits at.

One's own can be sent out as well, as anybody sends theirs, and through the same door (`droid_send`, `Stage::gives_word`): *Get some food* sends it to whoever has any to sell at that hour. *Send it to ...*
opens a list in the place of the keys below, with those one knows in that town (`droid_errands`, whom one knows best first). It goes to whoever is picked with what one has written there, or, if nothing is written, with whatever
it finds to say; and somebody who is still out in the middle of the night it goes to look for, and sees home. What is said to them they remember, and who sent it, and which of them it was that came.

`speaks_of_itself` finds what is foremost (an empty cell, a leg that is not there, somebody else's hand, a ticket round its neck, dark and quiet, or nothing much) and has each
class put that in its own way.

### Its pack

*Bag* on that page is what it carries, below one's own pack, so that things go from one to the other; Shift and a press sends one across. Whoever has it with them, and whoever has the
papers for it and stands beside it, has the run of its pockets, and nobody else. Under that is what it has on. A shell is not a garment and is not in that list. A part it carries itself is among *What there is to fit*
like those in one's own bag (with a small figure in its corner), and what is dropped into its pack from its own body it takes off with its own hand, if it has another one to do it with.

### Parts

A slot with a part of somebody in it has `part`, and nothing else has. `UI.stack` and `Screen` send those to `DroidCard`: the picture of that very part, the colour of how good it still is, and a
letter for it in the corner (A as it left the works, E bare, X broken). So it is shown the same way in the bag, on the belt, in a chest and in a shop, and a new screen has to do nothing for it.

`lump` is the number it is asked about by (`note`): `part_card` for what the card says, `part_picture` for its picture, `part_as` for the same part at another grade or in another colour, which
is how a works shows what one would get. Pictures are drawn from the part's own shape, with its own dirt on it, on a thread (`picture`); until one is dry there is a flat sign in its place.

### The two houses

`Stage::opens` says which piece of furniture opens which page, and with which verb: benches, frames and booths of a factory *See what can be mended*, plinths *See who is for sale*, racks and
bins *See what there is*; and in a scrap works a desk *Stand to the levers* (`counter_at`). It is always the first of the verbs there. The others (`Verb`) are still to be had with the second key.

* **A machine** finds what is in one's bag, and on whoever is with one (`Stage::bench_parts`). What each could be made here, and for how much, is `Bench::comes_to`: a house can be no better than whoever stands at its
  benches, and the page says so before one pays (`best`, `rough`, `busy`). Nothing is mended by a window. What one pays for is a ticket ([parts](androids-parts.md)), it takes the hours it takes, and whoever it is
  about lies on the bench meanwhile; as long as nothing else has been chosen, one looks on and can talk to them. What nobody has begun with can be had back (`works_back`).
  On its third page is the plate at the back of a neck: whoever has the papers for somebody can have the governor turned, tighter or looser (`Stage::have_it_turned`, done while one waits). What comes of that is with everything else that
  becomes of them at the hands of whoever has them (`Society::turns_the_governor`, [people and androids](androids-and-people.md)), and tightening it asks twice.
* **The showroom** has whoever stands there with a ticket on, seen as they are; and out of the book, whatever can be made. For those `Stand` keeps a plinth of its own, where a new one is put together and turns.
  Whoever has been ordered is begun at once and is somebody from the first hour; how far they have got stands under the glass, and a press takes one through to the bench.
* **Twice.** Where they are made another one is made of somebody as well: the last tab of a machine's page leads to a form (`godot/scripts/ui/another.gd`, `bloom_godot/src/another.rs`), on which stands whose it is, what is wanted and what
  that costs; one can ask her what she makes of it, which nobody has to; and while it is being done one looks on and sees what is on the wire. What it is, and what becomes of the two: [machines that run on somebody's head](machines-with-heads.md).
* **The racks and bins** open the Store, in the factory as over the scrap works (`godot/scripts/ui/works_store.gd`): what hangs there, whose it was, heads that look back, and what the house is short of this week (`Stage::wanted_here`, the same as on the board by the gate).

Selling one is the same everywhere: `Stage::bid_for` says what the house one is standing in would give, or why it would not, and `sell_off` hands it over (`Stage::part_with`).

### The rest

F2 has *Parts* where other people have a body, and leaves out needs an android has not got. The talk window has PARTS, PICK UP and MEND. The party shows cell, soundness and dread in place of blood, food
and sleep, and gives orders through `droid_bid`; below those who walk along are those one has the papers for who are somewhere else (`droids_mine`), the emptiest cell first. F6 has a tool of its own (`droid_make`, `droid_tweak`).

## Adding to it

* **Something else one can tell it.** A value in `Bid` with its name; when it would not (`would_bid`) and what happens (`bid`); a line in `BIDS` in `godot/scripts/ui/droid.gd`. There is room for four.
* **Something else it can say of itself.** A state in `On` in `life/bidding.rs`, where it is worked out, and five ways of saying it in `says`: one that is silent about it is a class that has not been thought of.
* **A line on the card of a part.** A `say` in `card` in `bloom_godot/src/droids.rs`: a sign, a sentence, and whether that is bad.
* **A piece of furniture that opens a page.** A line in `opens`.
* **Something else that can be done with a part at a bench.** An arm in `Ask` (`life/bay.rs`), a function beside `works_mend`, and a page in `TABS` of `godot/scripts/ui/works.gd`.
* **Something the overseer can do to one.** An arm in `droid_tweak`, and a key for it in `chosen` in `godot/scripts/ui/droid_bench.gd`.
* **A page about androids.** `extends DroidPage`: `_glass_for` in `begin`, `_sit` whenever somebody else is to be behind the glass, `_behind_glass` in `paint`. `_twice_over` is for what cannot be undone.

## Do not

* take a part off when it is taken hold of. See above.
* write "machine" for one of them anywhere on a page.
* put words into the mouth of somebody who is switched off. There is nobody in.
* give an id with a stroke in it to anything but a place for a thing: those answer when the button goes down, and can be dropped on.
* ask the stage for a picture. They are drawn without it.
* reckon a price on a page. What a grade costs, what a scrap works gives and what a house pays is asked of the library each time, so that the page and the counter cannot differ (`as_the_page_has_it`).

## Tests

`cargo test -p bloom_core -- life::bidding` (whose word counts, what a cell does, where one goes that is sent home, what a house gives and what a bench asks, what opens what). The windows themselves are gone through by `godot/scripts/drill_droids.gd`:

```bash
godot --headless --path godot -- play drill=droids,heads,works,workbench seed=5 culture=2
```

And look at them, each by itself, with somebody of any kind set down for it (`make=` takes what `droid_make` takes):

```bash
tools/shot.sh out.png 1280x720 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 screen=droid make=class:nandroid,lose:right_arm,mine:1
tools/shot.sh out.png 1280x720 res://scenes/main.tscn -- shot=out.png play seed=5 culture=2 screen=works page=1
```
