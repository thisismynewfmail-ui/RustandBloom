# Explorers

**Code:** `life/trek.rs` (all of it, in sight and out), `civ/growth.rs` (`plan_camp`), `life/settle.rs` (what a good spot may lead to),
`bloom_godot/src/plans.rs` (`treks`, for the map and F7). What anybody notices on a walk: `life/findings.rs`.
What is dug and felled: `life/digging.rs`.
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
it (`mouth`), or on a roof or a wonder against the sky (`landmarks`). It reaches as far as there is light to see by, and no hill may stand in
between but the thing's own (`behind_a_hill`); and what people have built of, or have lying in the yard, is no find (`built`), nor is the
lamp by the player's own door, or a mine the player has dug (the door of it is marked as theirs, `is_yours`; how far in it goes is not). What they make of it
depends on who they are: a miner stops for coal and a baker for gold. Whoever is struck by something points, says so (`Topic::Sight`), has the others look, goes up to it if nobody is waiting for them,
and remembers it (`About::Sight`). It is `unsaid` until it is told: by those who go out for a living, at home, or into a handset
(`tell_town`); by everybody else to whomever they talk to (`pass_on`), until it gets to somebody who minds. A party that stops to look goes up to
the very thing (`before_them`), and stands on the ground by it: under what hangs in a tree, on the grass over what lies in the hill (`leg_errand`).
F7 says what somebody's eyes are on.

**What comes of it** (`Aim`). In the evening each place looks at what it has been told (`ventures`) and may send somebody else: `Fetch`, for
as many trips as there is something left; `Call`, on a people nobody here had met ([nor anybody else](lost-cities.md), if they are lucky), which ends in a pact, a trade or a
cold look; `Under`, with torches and a rope, into a cave somebody found, a little further each time (`go_under`: what they bring up is in the
walls down there); `Raid`, if the place is hard, hungry or angry enough; or a founding party. The council would sooner build a mine if there is iron to mine,
on the side of town where it is.

**The land shows it.** What a party fetches is taken out of the ground (`hew`): so many blocks of ore for so much carried home, nearest the
spot first, and trees whole, from the foot to the last leaf. What that lays bare is part of the same seam, so a find has nothing left in it
(`Find::left`) when nothing of it shows any more, and the place is a hole. Ground nobody is near does not exist, so what is missing from it is written
down, is kept with the world, and is left out whenever that ground is made: blocks by the column (`Land::worked`), trees one by one
(`Land::felled`), since the land knows every tree it ever set down (`Generator::trees_over`), and what is not in the land is not on the horizon either.
Towns are built on top of it. A wood that is left alone for a few years comes back. Whatever the player digs goes into the same book: a party that comes
for it afterwards finds that somebody has been there.

**What is left alone** (`may_take`). Nothing is dug or felled under what stands on a lot, on ground the player has made their own, or in the road, and
nobody lays an axe to one of the great trees. A tree with so much as a bough over such ground stays, all of it (`spared`): wood comes by the tree, so
whoever took that bough would have the trunk as well. Whoever looks for something goes by the same rule as whoever digs, at the find and at home (`spy`,
`showing`, `source`), or there would be finds with nothing in them.

**In sight** nobody swings at the air if there is something to swing at. A party at a find, and at home whoever mines, quarries or cuts wood, picks a
block that can be reached and that nobody else is at, walks up to it, works at it with the right thing for as long as it takes, takes it out and
carries it to the heap (`hew_on`; `Live::face`, and F7 says which). At home they go by what the town has been told of within a walk of them, and
failing that by any bare rock or tree nobody planted. A tree there gets a sapling in its place. When there is nothing for them just now they stand back;
where there is nothing at all they do as they used to. They stand where the block can be touched from and a way leads to; if there is no such place they cut
one, a block and a step at a time, and what lies under the turf has the turf taken off it first. A party carries no more from one stop than it would
unseen, and goes home as soon as it has that, or there is no more to be got at.

**An agreement holds.** What two places think of one another is kept in `pacts` (`between` falls back on what their peoples think).
Above `AGREED` carts go between them however far it is (`neighbours`), and if no road joins them one is dug (`think_of_a_road`); below
`FOES` nobody drives to the other's gate. `settled_between` is the only way to change it, for it also makes the carters think again.

**A raid** is reckoned where nobody looks on (`fall_upon`). Where the player is there to see it, it happens (`storm`): the party goes
from door to door with `Leg::Fall`, breaks in, takes what is in the till and on the shelf and runs; the bell is rung, whoever of the watch is free
to turns out, people stand up to them or run (`meet_raider`), and nobody lifts a hand against a child. Until then they were strangers like any others:
when one of them sets out for a door, everybody who has them in view looks again (`plot`). Each of them is where their own errand has them and not where
the party came in, and they come onto the stage over the number (`muster`). When the hour is over `aftermath` counts who is left and what each of
them has on them that they did not come with, and both places remember it, and whether it was by day or by night (`hour_of_it`): they come when they
get there. Then they go home, and do not camp, rest or look at anything before they are out of the place (`in_a_hurry`).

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
* take anything out of the ground without telling `Society::gone`. The next to come would find it there again.
* have a rule of your own for where somebody may dig. Ask `may_take`: what one of them offers and another refuses is a find nobody ever finishes.
* reckon with `left` and forget the ground. `hew` and `next_face` look at what is there first, and that counts.
* make the ground of the whole way. One column at each stop is what they can afford.

## Tests

`cargo test -p bloom_core life::trek` sends a world's explorers out for six days and then goes to see whether what they said is there;
has a party stop under a tree, over a vein and before a cave, and looks whether they stand on the ground; lets two places agree and fall out; and
has a town robbed three times, once far away, once by the diary alone and once around the player, and then a shop at the far end of a capital.
`life::digging` works a vein of iron until there is a hole and what was carried home comes to the same number of blocks, fells a wood and looks for leaves
that hang in the air, and gives somebody a pick; sends for the timber round a tree in the player's garden and round a great tree, and both are there
afterwards; and stands at the foot of the tallest trees there are.
`life::findings` walks somebody past a bank of stone with gold in it, with gold behind one block of it, with a cave in it, and with a nook; has
somebody stare at the gold and at the cave by day and by night, at a lamp on somebody's ground, at the player's own lamp and mine, and at a landmark over open country, behind a
ridge and behind its own near side; and has a baker tell what she has seen until it is no news to anybody.
