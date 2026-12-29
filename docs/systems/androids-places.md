# Where androids are made, kept and taken apart

**Code:** the factory, `civ/own/machina.rs`; the works that takes them apart, `civ/own/mill.rs`, with [a page of its own](scrap-works.md);
what has come into everybody else's houses and streets since, `civ/lately.rs`; the furniture, `world/goods/heads.rs` (the foot of
whatever runs on a head), `world/goods/fitter.rs` (the factory), `world/goods/limbs.rs` (parts nobody is using); where on it somebody
goes, `world/berths.rs`; how it is handled, what it sounds like, and what is wanted this week, `life/fitter.rs`.
**Seen in the game:** every town and capital of Meridian and Kurogane; F6, *Raise a building*; F6, *Furniture*, from "head
rack" on.

## The idea

An android's head is the android: it thinks, sees and talks wherever it is. So people have put heads where they used to
put clerks, clocks and lamps, and a town that lives like that needs a place where androids come from and a place where
they go. Both are houses like any others, with a keeper, hours, wages and a till. Nothing about it
is a scene: who is in a lamp is a person with a `Berth`, and the lamp only says where the end of their neck goes, and what it
has given them to do its work with ([machines that run on somebody's head](machines-with-heads.md)).

## The two houses

| | Meridian | Kurogane |
| --- | --- | --- |
| where they are made (`ANDROID_FACTORY`) | an old mill with a glass box in the front and one of them leaning on the sign, or a glass hall with a head on a pole that goes round: two ground plans | `ANDROID_WORKS`: four floors, a shaft of light up the middle with bodies riding up in it, a face in tubes on the roof |
| where they are taken apart (`RECYCLER`) | an office with a tiled hall, a shop and a yard behind chain-link; under them a shaft forty-seven metres deep with a machine in every bay | `RECLAIM_YARD`: the same in black, on less ground, with a chest that bulges out over the street |

They are the tenth table of [what only one people builds](own-structures.md); behind it comes only what has been built since. Kurogane's two count as
Meridian's (`kin`), so whoever asks what a house is good for asks for `ANDROID_FACTORY` or `RECYCLER` and has both;
`makes` and `unmakes` say it of any number, and `both` gives a people its pair. Every other factory is built the other way
round (`turn_over`): draw it once, write on it afterwards. A works never is, and is the same in every town of a people but for its
colours, because the machines in it are: [the scrap works](scrap-works.md) says how it is put together.

Inside a factory, by the names of the rooms: `showroom`, `fitters` (the bay for repairs, open to the street), `assembly`,
`headroom`, `partstore`, `charging`; upstairs in a works, `intake`, `partshop`, `scrapyard`, `office`, `partsorting`, which only name
what stands there. Whoever comes in on foot uses the door, and whoever is three metres tall uses the way in beside it: everything on
the ground floor that matters can be reached through openings four high.

**Every town and capital has both.** Other structures of a people's own are left to chance; these are not (`due`). Once a
town has the rest of what is its own, `owed` deals them an address along a street, as any trade would get one, and if no
street has room for them they get ground of their own with a road round it, no better or worse than the town can pay for.
It throws its own dice for that, so that nobody else moves. Towns that are older than this want both of them badly: they
are at the head of the council's list (`life/council.rs`), and `reason` in `life/fitter.rs` has the words for it.

## Furniture with a place for somebody

`berths::sockets` says how many heads a kind of thing has room for, `seat_at` where the end of the neck goes and which
way they look, `trade_of` what is wanted of them there. What stands in the room is only the foot of such a thing; all that moves of it is a
machine that has been grown on to it (`make_of`), and what one can have it do is on [their page](machines-with-heads.md).

| | what they do | where |
| --- | --- | --- |
| attended light | `Light` | one street lamp in five or so; more of them where the rent is low |
| attended signal | `Signal` | where two streets cross |
| question post | `Answer` | markets, squares |
| attended terminal | `Reckon` | libraries, offices, banks, the watch, laboratories, a rich man's study |
| attended till | `Till` | shops, and the poorer the shop the likelier |
| answering box | `Door` | beside front doors |
| fortune box | `Fortune` | arcades, casinos, the pavement of the night street; one or two abroad |
| glass bell on a stand | `Show` | rich houses, museums, in every people |
| head rack, waking frame, heap of heads | `Wait` | the two houses; evidence rooms, pawnbrokers, laboratories |

`holds_body` and `stand_at` are the same for whoever still has a body: the showroom plinth, the charging post, the
diagnostic frame, the case they are sent in, and, strapped in, the sack-truck. `pegs`, `peg_at` and `hangs` are for loose
parts on the rack of arms, the rack of legs and the rail of bodies: some of what hangs there belongs to the furniture and
is always there, and the pegs between are free for what is really in stock.

`of_town` lists every place in a town with its number, streets first, then the two houses, then the rest. Houses have to
be drawn for it: ask once, and for as many as are wanted.

## Among things that were there before

A house is drawn from its order every time, and a piece of furniture is known by where it comes in the list of its
house. A new line in an old recipe would give every later chair another number, and saved worlds remember chairs. So
`arrive` runs when everything else is there, with dice of its own, and only ever adds to the end; what would shut somebody out of their bed
is taken away again. (Behind it comes only what is newer still: `Canvas::since`, and a board by a door that had none.) Should a number move on all
the same, whoever sits in the thing is found by where they are: `Stage::what_holds`. Streets are done by `streets` and `relight`, out of where a lamp stands, so that an old town is
furnished once when it is opened, and opening it again changes nothing. The scrap works alone is
drawn anew in every world when its drawing has changed ([saves](../SAVES.md)).

## Adding to it

* **A piece of furniture with a place for a head.** Its foot in `world/goods/heads.rs` with a `Seat` beside it, everywhere a finger's
  breadth inside the machine that stands on it; a line at the end of `props!`; the kind in `spots`, `trade_of` and `make_of`. The tests
  put an average head into it, whoever owns it, on, off and moving, and look whether it can be seen from the front. The machine:
  [machines that run on somebody's head](machines-with-heads.md).
* **Something for a house or a street.** A line at the end of `HERE` (or of `ELSEWHERE`, for the other seven peoples): the
  rooms, the thing, how it stands, and how likely it is from the poorest to the richest.
* **A change to a drawing.** Whatever has a place for a head is set down first, and new ones after the last of those: who is
  in one is remembered by its number. Then `cargo test -p bloom_core -- own::machina`.
* **Looking at it.** `cargo run --profile quick -p bloom_core --example look -- out.ppm arch=recycling_centre culture=2
  tier=1 heads=0.8 bodies=0.7 parts=0.6` puts somebody into so many of the places.

## Do not

* Put anything before the last line of the three tables (own structures, furniture, `HERE`): all of them are numbers in
  somebody's saved world. `examples/fingerprint.rs` writes down every drawing there is; run it before and after.
* Give a room of these houses a name another room has. Recipes and floors go by the name, and every post office has a
  `sorting`.
* Model a head with a light in its eyes on a heap. If it is awake it is a person, and it has to be one.
* Take the shells off. They are moulded, all of them.

## Tests

`own::machina`: both houses in every town and capital of three worlds, every bench somebody's, every room reached on foot
and the main ones by a labour robot, nothing in the air or inside anything else. `own::mill`: the works, walked through on foot
from the street to every station and back. `world::berths`: every seat on its
furniture, a head fits, one can see who it is, and the numbers are those of the world. `civ::lately`: old houses are block
for block what they were. `life::fitter`: what is written and what is said.
