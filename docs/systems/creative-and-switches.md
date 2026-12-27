# Creative mode, capsules, and the switches

**Code:** `life/capsule.rs`, `life/garden.rs` (`SWITCHES`, `ordain`), `life/person.rs` (`Fate`),
`bloom_godot/src/powers.rs`, `godot/scripts/ui/canister.gd`, `godot/scripts/ui/hud.gd` (`_flowered`).

## Creative mode (F4)

`Stage::creative`. The player's needs, blood, breath and wits are full and stay full, and nothing
wounds them. Nothing else changes: people still see you, remember you, and send for the watch.

## Capsules (J, in creative mode)

`draw_in(id)` takes somebody off the stage; `let_out(k, at, yaw)` puts the `k`th back where the player
is looking. While they are inside, `Society::live` holds their id, so the diary leaves them alone: they
do nothing, need nothing and grow no older (`born` moves with the time lost). Whoever saw it happen
remembers it. When they come out they may not know where they are: how giddy they are depends on how far
they were moved, how long they were in, whether they know the place, and their nerves; badly enough, and
they take themselves to have been abducted.

Where they are set down is `room_for`: floor of any height at or beside the point one looks at, with room for a body
over it, and on this side of the wall.

The figures in the jar are the real bodies, floating on a shelf 600 m under the ground, on a layer that
only the jar's small camera can see (`bloom_godot/src/cast.rs`, `SHELF`).

## The switches (F6)

`Fate` holds what may and may not happen to one person. They are never told, and nothing they feel gives
it away.

| Switch | Name in code | What it does |
|---|---|---|
| God Mode | `deathless` | They can be hurt and act it, but mend one point a second, never drop below one, never faint |
| Meters paused | `paused` | Needs, crowding and pining stand still. Feelings do not |
| No hunger or thirst | `sated` | Food and water stay full |

`Stage::ordain(id, name, on)` throws one for a person, or with id 0 for everybody alive and everybody
still to be born (`Society::decree`).

## The gunsmith's bench (F6, *Weapons*)

A weapon by its sort, its maker, how good it is and what it is loaded with, any of them left to chance: `arm_roll` in
`bloom_godot/src/cards.rs`. Beside it stands a rack: with no maker chosen, one from everybody who makes such a thing; with a maker,
one of everything they make; with both, one of every grade. It goes into the bag, onto the ground, or into the hands of whoever
is chosen: `Stage::press_on` gives it to them as it would to anybody (grown, with a hand and a pocket free), and what they make
of it is up to them. What they would say to that stands on the card before one does it.

## Adding to it

**A new switch**
1. A `bool` in `Fate` with `#[serde(default)]`.
2. Its name in `SWITCHES`, and in `Fate::get` and `Fate::set`.
3. Read it where the thing it stops happens. For meters that is `mind::held`.
4. A line in `SWITCHES` in `godot/scripts/ui/admin.gd`: it then has a button per person and one for
   everybody.

**A bigger jar:** `ROOM` in `life/capsule.rs`. The jar draws itself as long as it needs to be.

## Do not

* let a switch change how anybody feels or what they know. Somebody in God Mode who behaves as if nothing could hurt them
  has been told.
* put a person down by writing to `pos`. Ask `room_for`, and take no for an answer.
* forget `kept` where people are listed: somebody in the jar is alive, has a home, and is not there.

## Tests

`cargo test -p bloom_core life::garden life::capsule life::med life::mind`.
