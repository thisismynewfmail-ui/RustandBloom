# Places that grow: councils, building sites and new villages

**Code:** `life/council.rs` (what a place wants and decides), `life/yard.rs` (what there is to build with),
`life/build.rs` (the crew), `life/groundwork.rs` (breaking ground where somebody can see it), `life/takeover.rs` (a trade moves into
a house that stood empty), `life/settle.rs` (moving house, founding, roads), `civ/growth.rs` (where a building could go), `civ/grow.rs` and `civ::land::Towns` (land that changes while it
is being read); `bloom_godot/src/plans.rs` and the third page of F7 (looking into it).
**Seen in the game:** every scaffold; the notice board; *I've brought something for the yard* and *What's going up over
there?* in a conversation; F7 three times; new names on the map.

## The idea

Nobody hands out a programme, and there are no ages to pass through. People go looking for a baker and come home hungry, sleep
three to a bed, pay twice what bread is worth. That is felt, somebody weighs it up, and somebody whose trade it is builds
something. What a place can build is what its people know how to draw and what it has in its yard.

## How it works

**The council** (`Society::deliberate`). A few places an evening put their heads together, never all at once. `wants` lists
everything this people builds and weighs `MINDS` things about each: whether a place this size ought to have one, beds,
what people went looking for and did not find (`lack`), prices, idle hands, fear, what the explorers found. The first network
(`council`) turns that into how much it is wanted; `reason` says why in words, and the words stay with the building for good. With a [language
model](language-model.md) in charge the place is asked first, sleeps on it for an hour, and what is said leans on the scale.

**The ground.** A plot that was set aside for such a thing is used first. Otherwise `growth::drafts` looks for a handful of
places, along the streets there are or along a lane that nobody has worn yet, which feels its way round the hills
(`Planner::feel`). The second network (`surveyor`) weighs `PLACES` things about each: how central, how level, who is near, whether
it suits the quarter. The best three are drawn in full, and the third network, the people's eye for a building
(`build::regard`), has the last word. The drawing itself is always `plan::build`, from the same parts as every other building
of that people, that quarter and that purse, so a new street belongs to the town it is in.

**The yard** (`Yard`). Every block is made of one of `STUFFS` kinds of stuff (`stuff`, `measure`). Workshops make some, the land round about
gives some to whoever goes out for it (`gives`, `haul`), carts bring some from a neighbour who has plenty (`carts`), and
the player may bring any of it (`donate`), which goes three times as far and puts heart into everybody (`zeal`).

**The crew.** Only people whose trade it is, or who lean that way and are asked (`call`, `handy`), pick up a hammer. Each looks at the
blocks that could go in next and picks one with a small network of their own (`WEIGHED` names what it goes by): what holds it
up, who is in the way, where the others are, and the scent of what has just been laid, as ants do. `Job` remembers what else
they were tempted by and whom they are working with.

**When something runs out** (`Lack`). They go and look for it. How long they hold out depends on whoever is in charge: the
patient and the proud wait, the practical and the frightened take what there is. Then `instead` finds the nearest thing the yard does have, first of the
same sort and then of any, and the building is finished in that. It can be seen, and the foreman will say so if asked.

**The ground is dug where one can see it.** Out of sight the land is made again as it is now to be. Where it is already lying there,
`survey_ground` draws it before and after, and the difference is the first part of the work: trees to fell, earth to move,
by the shovelful, by hand. A new road or village has no such crew; there the ground catches up by itself (`catch_up_land`): first the trees that stand
in the way, one at a time and each of them whole, however far its crown hangs over (`make_room`), and then the ground, as deep under a tree as in the
open. What parties had dug out there before is filled: a road lies on top of it, as houses do (`Land::stamp`).

**A shop is what is in it.** Four walls, a door and a trade's bench are that trade's shop, whoever put them there and
whoever lives there (`plan::trade_of`, `rooms::reckon`). What stood in a house when it was drawn is nobody's trade, a stove in a
kitchen or a workbench in a shed; what was carried in since is. A place makes do with plain benches until its tills can pay for
better (`upkeep`, `upgrade`), and better ones work faster.

**Nobody waits for the builders to have bread** (`life/takeover.rs`). When a trade is wanted badly enough (`wants`, `WANTED`), a house
stands empty or a shop has been given up (`standing_empty`), and somebody who has the skill has nothing to do (`hand_for`), they carry a
plain bench in, the next morning, through the door: a site like any other (`Work::Fit`, `carried_in`), of one block. The town's map
then has the same house again with the bench in it (`Order::fit`), so that it is drawn, saved and looked after with it, and
everything else follows: the trade (`Order::works_as`, `Society::arch`), the name over the door, the board with the hours, the
sort of customers, the light in the window. Whoever keeps it lives over it, if there are beds. When it has done well it gets a house of its own on
the same ground, as any shop does. Nobody can buy the house from under them while they are on the way there (`spoken_for`). Whose a house was, it is
still, for as long as they live in the place: whoever is found for the bench is a hand, and draws a wage (`vacancies`). And one bench in one flat makes
no shop of a house with several households in it (`too_large`).

**Moving on** (`life/settle.rs`). Somebody without a bed or a friend hears of a place that has room and goes, with whoever is theirs
(`household`). When everywhere they know of is full, a dozen or so set out for a spot an explorer liked, and camp there. `found`
gives it a name, a plan and a place on the map, and it is a village like any other from its first morning; that begins when they get
there, at whatever hour that is (`arrivals`). Roads follow, a stretch at a time, dug from the side that wants them. Nobody is taken along
who is out exploring, and nobody builds on the high road or on what is the neighbours' (`Land::high_road`, `Land::neighbour`).

## Adding to it

* **Something a place might want:** a line in `NEEDS` in `civ/town.rs`, or `want` on an own structure. If it answers a goal, `serves` must
  know which.
* **Something for the council to weigh:** a number at the end of `Want::x`, its word in `MINDFUL`, its weight in `prudent`. The nets
  are taught from `prudent` when a world is made, and learn from there. Kept nets of another shape are thrown away and taught again.
* **A trade for a front room:** its bench and its name in `takeover::BENCHES`. The bench alone has to make that trade (`trade_of`).
* **A kind of stuff:** at the end of `Stuff`, with its `text`, what it is worth, who digs it, what will do instead.
* **To watch it happen without the game:** `cargo run --profile quick -p bloom_core --example grow -- 5 20 out.ppm`, which lets a world live twenty days and
  draws what was not there before.

## Do not

* do any of this for a whole world at once. One place at a time: midnight has to be over before anybody notices it.
* put a block of a building site down by hand. It goes through `Rising`, so that it is saved, counted and can be found again.
* move or remove anything in a `Grow`. Somebody is holding a reference to it.
* go over the `folk` of a town to learn who lives or works in a house, and forget the player, who is in no such list. `free_beds`, `make_over`
  and `move_back` ask after both.
* look somebody's home up among the lots of the town they are of. It may be in another: a `Post` says which.

## Tests

`cargo test -p bloom_core -- life::council life::yard life::build life::takeover life::groundwork civ::town civ::land`. The first asks a village with an
empty yard to put up a house; `a_village_gets_a_baker` takes its bakery away and waits for bread; `a_road_through_tall_forest` lays one before somebody's
eyes where giants stand, and looks for what is left of them.
