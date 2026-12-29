# Whatever is written

**Code:** `life/pen.rs` (`Page`, `Desk`: who writes what), `life/inkwell.rs` (the words), `life/post.rs` (letters, and reasons for writing them), `life/papers.rs` (what
hangs on walls, and what lies in a ruin), `llm/quill.rs` (what has been read is kept; said better by a model), `world/goods/paper.rs` and `world/tex/paper.rs` (what it looks
like), `bloom_godot/src/marks.rs` (as much as can be read from the street), `godot/scripts/ui/leaf.gd` and `godot/scripts/ui/pages.gd` (on the screen).
**Seen in the game:** E on anything with writing on it; the notice board; the walls.

## The idea

Nothing that can be read is only decoration. The ledger lies in the shop whose stock is in it. The stone is over one of the dead. The drawing is by a child who lives in the
house, and the letter is from somebody, to somebody, about something they both remember. Whoever finds it out can use it.

## How it works

**What the [scrap works](scrap-works.md) prints** is written by the works and not by anybody at a desk (`life/mill/slips.rs`): the half of a ticket, a docket, form nine, the list of dues, the strip that comes out of the side of a desk. Each is about
one lot, whose number it carries with it, so that it is as good as a name to whoever finds it. How such a sheet looks is said by marks at the beginning of its lines.

**A page** (`Page`) is a title, a text, whose hand it is in, when, and three things that make it matter: `gives`, a ruin it gives away;
`finds`, what it tells the way to; and `must`, the names and numbers that have to be in it however it is said.

**Written by** `Desk`: somebody sitting down at a certain spot. `Stage::compose` looks at what kind of thing it is (`Paper::of`) and who lives, works or
is buried there. `fresh` is the same, but not in the words of anything else that is about.

**Kept** in `Library` from the first time it is read or hung up, by the number of the copy and the kind of thing, so that it says the same tomorrow. What is true only
today (prices, hours, orders) is said anew each time (`Paper::fleeting`). A thing that is picked up takes its words with it (`bind_text`), and lays them down
again with itself. If better words come before it has been read, they go onto that one in the bag as well (`put_in_words`). What has hung where one could read it is past that:
it has the words that hung there (`as_it_hangs`).

**Letters** (`Leaf`) are the ones that are from somebody in particular. Once an hour `postman` lets those to whom something has happened (`minded`), and a few others, look for a
`reason`: fondness (both grown, and free), a debt, an invitation, a warning, something on their conscience (`Guilt`: a theft nobody saw), a complaint, thanks, a death, somebody who has
not come home, a feud over a drain, something found. The letter is then somewhere (`Spot`), and when it arrives it does something: a debt is paid, two people are at the inn at
eight, the council hears about the bread. Letters to the player wait at the notice board of the town they are in.

**What is about those who were made** comes from `life/petition.rs`: a reason to write that has one of them in it (`Matter::tin`), what the paper and the walls say about them, whose wages stand in the ledger, and a child's drawing of
the one at home. It is thrown for with dice of its own (`Desk::aside`), and where there are none it is not there ([what people make of androids](androids-and-people.md)).

**Days and hours are the real ones.** The almanac, the book about the year, the newspaper and the bills take the days that are kept from `FEASTS` (`life/nights.rs`), and the
sign and the card by the door take what `life/hours.rs` has: the noon break, the day of rest, and whether it is open just now, and for what feast it is not (the watch, the
healer and the taverns do not shut for one: `serves_feasts`).

**On walls** (`put_up_papers`) hang the hours of every shop that has no board by its door, bills, scratches, letters on doors, and in the middle of a quarter why it is called that. They are there
while the player is near and are nobody's work: they are not saved with the ground, and the ground does not count as changed (`hung`). Quarters have their habits.
In a ruin there is one inscription, which says what became of it, and a box that nobody came back for (`last_word`).

**In a city that nobody has found** ([lost cities](lost-cities.md)) books, newspapers, lessons and letters are their own (`kept_words`), and so are the stones over their dead (`KEPT_STONES`): there
are no years in them, none of the nine peoples and no machines. What is about bread or debts is the same everywhere. The inscription there is nobody's last word, and the box beside it has
been put by for whoever comes in.

**Notebooks** of explorers are sold by whoever sells books (`publish`), or lie where their owner lay down (`leave_notebook`). What was found is in them, and goes on the player's map.

**With a language model** the draft goes to it with whoever is supposed to have written it, before anybody needs it: letters that are on their way to the
player, then what hangs in the street ahead, then what lies about in the room (`look_ahead`). What comes back is looked over (`judge`): every name and number still in it, a length one can read, no excuses,
and not like anything that has been read before. Otherwise the draft stands. What has been read never changes, and nothing changes on a wall that somebody is looking at: whoever
opens it there, or takes it down, reads what they saw. Whoever is to write for a city that nobody has found is told that, and not of nine peoples (`from_within`).
What is cut in stone, scratched into a wall or chalked on a blackboard has no heading and is short; the names and the years in it are in `must` (`Desk::held`).

**What stands over a door** (`llm/signs.rs`) is `Firm::name`, and everybody takes it from there: the front (`marks.rs`), the map, whoever speaks of it. The grammar gives every
business one on the first day (`life/folk.rs`). With a model, whoever keeps one near the player is asked (`unsigned`: first what has changed hands, then what is nearest, four at a time) with the
trade, the keeper, their people and the street; and nobody twice while they are still thinking (`naming`). `fits` lets nothing up that is too long for the board, that is somebody else's name already, or that could not be read out to a
child (`decent`); two tries, and then the old one stays. It goes up when nobody is looking, or at once if there is a new keeper (`hang_out`). `Firm::once` is what it was called
before, for as long as that stands anywhere in writing (a letter, a bill, a notice; with its *The* or without), and can still be read under the paint. Nobody names what is the player's.

## Adding to it

* **A line:** to a list in `life/inkwell.rs`. `{who}` and the like are filled in by whoever uses the list.
* **A new kind of written thing:** a line at the end of `props!` with `Read`, a shape in `world/goods/paper.rs`, an arm in `Paper::of` and in `Stage::compose`, what it looks like in
  `KINDS` in `godot/scripts/ui/leaf.gd`, and a tag that some room asks for (`ROOMS` in `civ/arch.rs`). The test fails for anything one can read and nobody writes.
* **A reason to write:** a `Why`, its lines in `life/inkwell.rs`, when somebody has it in `reason`, and what it does in `arrives`. If it comes of something that happens, push whoever it happened to into `minded` there.

## Do not

* write a love letter, a threat or an insult from or to anybody who is not grown. `take_up_pen` turns it into an ordinary letter, whoever asks.
* change the words of something that has been read.
* leave a name or a number that matters out of `must`: a model will.
* keep the name of a business anywhere but in `Firm::name`.
* put more on a wall than there is wall. `bare_wall` looks for it.

## Tests

`cargo test -p bloom_core life::pen life::post life::papers llm::quill llm::signs`. In the game: `drill=papers`, and with `mind=` the same with somebody to say it better.
