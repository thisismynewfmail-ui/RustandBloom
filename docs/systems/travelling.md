# Travelling, and who comes along

**Code:** `life/road.rs`; the hours that go by, `hours_go_by` in `life/keep.rs`; who steps onto the stage with one,
`muster` and `enter` in `life/stage.rs`; the bridge, `bloom_godot/src/dash.rs`; the map and the journey,
`godot/scripts/ui/map.gd` and `godot/scripts/ui/journey.gd`.
**Seen in the game:** M, press a town, *Travel there*; O for those who walk with you.

## The idea

The first time, one walks. A town one has set foot in can be found again, from anywhere, without walking every step of it:
the steps are left out and the hours are not. The world goes on meanwhile, whoever is beside one comes along, and one gets
there as tired and hungry as after such a day.

In creative mode, or in one's own God Mode, every town on the chart will do, and it takes no time.

## How it works

1. **`set_foot`** runs with every step of the player's own life (`keep_you`). It notices the town they are in and keeps it
   in `Society::been`, which is saved. Where they began is taken without a word; every other living town gets a line.
2. **`trip`** says what it would take (`Trip`: metres and hours) or, in words for the player, why it cannot be done: never
   been there; a ruin, or the works; somebody is after them, or has hold of them; the end of a chain is in their hand. A
   world hour is 520 m (`PACE`), never less than a quarter of an hour nor more than eighteen.
3. **`set_out_for`** goes. `hours_go_by` takes everybody off the stage and lets the diary run; the player's needs run down
   as on a stroll, but not below `LEFT`, for there are wells and orchards on the way. They arrive on the dry street
   nearest the middle of the town.
4. The screen goes dark, `BloomWorld::travel` is called, and the picture comes back when there is ground to stand on
   (`player_ready`). Then the world is saved.

**Who comes along.** `company`: everybody who `follows` the player, is alive and unbound, and stands within 48 m
(`TOGETHER`). They are set down a step behind. Whoever is further off stays behind, and is still one of the party when one
comes back.

**Afterwards.** Whoever is one of the party when one lies down to sleep is there when one wakes (`gather`, the same as at
the end of a journey). `follows` is on the person and outlasts anything that takes them off the stage: a night's sleep, a
journey, a world saved and opened again. `muster` looks for such people by who they follow and not by where they live, and
`enter` has them take it up again. Whoever was left behind goes about their own day like anybody, and is met again when one
comes near.

## Adding to it

* **Another way of getting about** (a cart, a train): its own pace in `trip`, and who has room in it in `company`. Keep
  the hours: what makes a far town far is that a day is gone when one gets there.
* **Something on the road** (a toll, a robbery): in `set_out_for`, between the hours and the arrival, as something the
  world decides. Return it with the `Trip`, so that the window can say it.
* **Another reason not to go:** an `Err` in `trip`, in words. The map asks once a second and shows it under the key.

## Do not

* move the player by writing `you.pos` alone. `Person::at` and the bridge's own idea of where they are (`player_at`) have
  to agree, and the land there has yet to be drawn.
* let anybody on a chain or in a capsule come along by themselves: they are not walking with one.
* skip the hours for convenience. `set_out_for` is also what makes everybody eat, sleep and forget meanwhile.

## Tests

`cargo test -p bloom_core life::road`: one goes back to where one has been, and it takes as long as it takes; not with
somebody after one; companions arrive with one and stay with one; in creative mode, anywhere at once.
