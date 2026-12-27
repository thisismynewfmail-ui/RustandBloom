# Explorers

**Code:** `life/trek.rs` (all of it, in sight and out), `civ/growth.rs` (`plan_camp`), `life/settle.rs` (what a good spot may lead to),
`bloom_godot/src/plans.rs` (`treks`, for the map and F7). What anybody notices on a walk: `life/findings.rs`.
**Seen in the game:** on the map, by name, with their company; on any road with a pack; round a fire at night; in the notes they
keep; and in *What have you seen, out there?*

## The idea

Some people cannot leave a hill alone. Two or three in a village and ten or so in a city have that trade, because of who they
are (`novelty`, a steady hand, no small children), and the rest is up to them. Nothing they report is made up: they stand on the ground, it
is made as it is made for a player, and `spy` looks at it.

## How it works

**Before.** `itchy_feet` works on them until they set out (`set_out`). They put by food and torches for as long as they mean to be
gone, out of the shops of the place, and ask friends (`Trek::who`): those who like them, who are bored, who are not needed at a bench.

**The way.** They go a cell of the map at a time. From each they weigh every way on with a network of `NOSE` inputs: whether anybody has been
there, what can be seen from here, how steep, how wet, how far from home, how much bread is left, and the scent others have left (`whispers`: fades by
the day, and is stronger where something was found). `good_day` teaches the network whether that was worth it.

**On the way** (`Leg`). They walk, stop and look, rest their feet, and before dark find somewhere dry, make a fire and sleep in turns
(`make_camp` where one can see it, with a tent for each of them; a mark on the map where nobody does). They meet others and
compare notes. Some do not come back, and somebody goes looking.

**The news.** Where a people has telephones they ring up (`Society::reported`); elsewhere it waits until they are home. A `Find` belongs to the town:
where, what, how good, how much is left. It is also in the finder's memory, and they will tell anybody who asks.

**Anybody's eyes.** One does not have to be an explorer to walk past something. In sight, everybody whose hands are free lets their eyes go
along a few lines every few seconds (`gaze_over`), and a line may end on ore, at the edge of a hole with more dark behind
it (`mouth`), or on a roof or a wonder against the sky (`landmarks`). What they make of it depends on who they are: a miner stops for coal and a baker
for gold. Whoever is struck by something points, says so (`Topic::Sight`), has the others look, goes up to it if nobody is waiting for them,
and remembers it (`About::Sight`). It is `unsaid` until it is told: by those who go out for a living, at home, or into a handset
(`tell_town`); by everybody else to whomever they talk to (`pass_on`), until it gets to somebody who minds. A party that stops to look goes up to
the very thing (`before_them`). F7 says what somebody's eyes are on.

**What comes of it** (`Aim`). In the evening each place looks at what it has been told (`ventures`) and may send somebody else: `Fetch`, for
as many trips as there is something left; `Call`, on a people nobody here had met ([nor anybody else](lost-cities.md), if they are lucky), which ends in a pact, a trade or a
cold look; `Under`, with torches and a rope, into a cave somebody found, a little further each time (`go_under`: what they bring up is in the
walls down there); `Raid`, if the place is hard, hungry or angry enough; or a founding party. The council would sooner build a mine if there is iron to mine,
on the side of town where it is.

**An agreement holds.** What two places think of one another is kept in `pacts` (`between` falls back on what their peoples think).
Above `AGREED` carts go between them however far it is (`neighbours`), and if no road joins them one is dug (`think_of_a_road`); below
`FOES` nobody drives to the other's gate. `settled_between` is the only way to change it, for it also makes the carters think again.

**A raid** is reckoned where nobody looks on (`fall_upon`). Where the player is there to see it, it happens (`storm`): the party goes
from door to door with `Leg::Fall`, breaks in, takes what is in the till and on the shelf and runs; the bell is rung, the watch turns out,
people stand up to them or run (`meet_raider`), and nobody lifts a hand against a child. When the hour is over `aftermath` counts who is left and
what they have on them, and both places remember it.

**The notebook** goes home with whoever wrote it, is copied and sold, and can be read; if they do not come home it lies where they lie
([whatever is written](written-things.md)).

**Paths.** Every party wears the ground a little (`wear_path`). Where enough have gone, the next road is dug.

**Seen and unseen.** Out of sight a party is one line in `Society::treks`, moved by the hour. Come near it and they are people on a road
with an errand like any other (`Stage`), and when one leaves them they go on from where they were.

## Adding to it

* **Something to find:** a line in `vein` for what is in the ground (treks, caves and passers-by all go by that), an arm in `spy` for what grows, or in
  `landmarks` for what stands on it, with a `Sort` at the end of the list if none fits, and what `ventures` should do about it.
* **Something to weigh:** a number at the end of what `onward` collects, and its weight in `wise`.
* **A line for the notebook:** in `life/inkwell.rs` (`NIGHT`, `MET`, `SEEN`), or in `note`'s callers. It is their voice: short, dry, and true.

## Do not

* tell a town about something that has not been looked at. The test goes back to check.
* let anybody see through the ground. Whatever is looked at more closely has to be in plain view first; a test hides gold behind one block of stone.
* make the ground of the whole way. One column at each stop is what they can afford.

## Tests

`cargo test -p bloom_core life::trek` sends a world's explorers out for six days and then goes to see whether what they said is there;
lets two places agree and fall out; and has a town robbed twice, once far away and once around the player.
`life::findings` walks somebody past a bank of stone with gold in it, with gold behind one block of it, with a cave in it, and with a nook.
