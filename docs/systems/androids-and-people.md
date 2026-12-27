# What people make of androids, and androids of people

**Code:** the one door to it, `clockwork::regard` in `life/clockwork.rs`; how far one of them is somebody to a person, and how an opinion goes round, `life/regard.rs`; how far it makes the hair stand up on
their neck, what the years do, and who misses one, `life/outlook.rs`.
**Seen in the game:** whoever says good night to the one at the desk, and whoever hangs their coat on it. A street that has gone quiet about them since one of them struck a man outside the bakery. A child who asks
where she is.

## The idea

Nobody is given an opinion about androids. They begin with what they have brought along, a temper and the people they grew up among, and then they live. One of these sat up with them when they had the fever. One
of them has the apron that used to be theirs. Their sister will not hear a word against hers. Each of those moves two figures a little, and everything that anybody does about an android asks for the two figures.

## How it works

### Two figures

`clockwork::regard(society, who, it)` answers with *warm* (-1 a thing .. 1 somebody) and *uneasy* (0 .. 1: the hair on one's neck), for one of them in particular or, with `None`, for them all. They do not go
together. One can think the world of one's own, and lie awake when it stands in the passage with its eyes on.

| | warm | uneasy |
|---|---|---|
| brought along | heart, manners, an open mind, a loose hand | where they grew up: nought in Kurohama's streets, a good half in Grauholt; nerves, superstition |
| this one | what it is (a nandroid sooner than a crane), whether they like it, how well they know it | how well they know it, whether they are afraid of it |
| what has happened since | `Person::stand` | `Outlook::uneasy`, and a little of `stand` |

`stand` and `outlook` are saved, and are not there at all for whoever has never had to do with one.

### What moves them

* **What they live through, see or are told** (`Society::thinks_of_them`, which `hear` and `deed` ask): what one of them does is put down to all of them, and the bad of it sooner than the good (`regard::moved_by`,
  `outlook::startled_by`). What is done to one moves whoever has it in them. It counts double if it was done to themselves, and less at second hand (`sure`).
* **What they have done to one with their own hands** (`has_done_that`). There are those who are sorry, and it is somebody to them from then on; and there are those who would sooner not have hit anybody, and so it was nobody.
* **Work that has gone to one** (`loses_a_post_to`).
* **Talk.** Two who meet come some way towards one another (`of_one_mind`), as far as they listen to one another.
* **The company they keep** (`sleeps_on_it`, `gets_used_to_it`, every night). Whoever knows some of them comes to think of them all as they do of those, in a month or two; children sooner. What nothing touches wears off, in a year or so.
* **Their mother and father**, as long as they are not grown (`at_table`).

### Told of it

`Society::hear` takes what was done to an android as something that was done to somebody, or as hardly a quarter of that: `minds_for` says how much, out of `regard`. Whoever struck it is thought the worse of by
as much, and the story is as much worth telling again. What one of them did is told like anything else that is told. So one bad night goes through a town in a week by the doors that all news goes through,
and a rescue goes after it; and nobody has decided that the town is to be afraid.

### The years

Every midnight `among_them` goes through whoever has one of them behind the same door, or at the same work: the wife, the children, the clerk at the next desk, and not only the one who has the papers (`lives_with`,
[at work](androids-at-work.md)). Each day of it they know it a little better, and it them; what they come to think of one another goes by `Manner`, which asks `regard` as well. Whoever is small when it is there has
grown up with it (`Outlook::reared`), and is that much the less uneasy of any of them for good.

What it feels gets through to them as far as its make lets it (`Class::shows`, the same figure that its body is animated by), as far as they know it well enough to see, and as far as they take it for anybody
(`gets_through`). A nandroid's grief fills the kitchen. What a loader is afraid of is known to the man who has worked beside it for nine years. In sight the same figure says whether anybody goes over to one of
them that sits on the kerb with its face in its hands.

`Outlook::with` is those they had about them yesterday. If one of those is not there today, nobody has to say why: `misses` looks how fond of it they were. Then there is grief, as there is for anybody, a line in the diary,
something that is told, and, if somebody under that roof has sold it, a grudge.

A new world begins with all that behind it (`years_of_it`): the children of whoever has had one for twelve years know it, wherever they live now.

### Who asks

| | |
|---|---|
| how one treats what is one's own | `Manner::of` |
| whether one laughs, shouts or looks away when it is beaten in the street | `looks_on` in `life/spark.rs` |
| whether one stops for a head that lies in the gutter, and for what | `designs_on` in `life/finders.rs` |
| whether one runs a lead to one that has stopped; whether one says good night | `mind_the_dark`, `goes_home_from` in `life/duty.rs` |
| whether one would have one in the house at all, sees to it, or is rid of it | `life/owners.rs` |

## Adding to it

1. **Something that people do about androids:** ask `regard`. If it is about whether something was done *to somebody*, ask `minds_for`. No sum of your own.
2. **Something that ought to change what they think:** if it leaves a memory, write it through `deed` or `hear` and it does. If it leaves none, it hardly happened; `loses_a_post_to` shows how to do it by hand.
3. **A kind of deed:** its weight is in `Deed::weigh`. Whether it frightens as well is the list of raw deeds in `startled_by`.

## Do not

* change anything about somebody who has nothing to do with any of them. `stand` is nought and `outlook` is not there until one of them has come into it, and then they count for nothing but them. In a world without androids nobody
  has either.
* throw anybody's dice for it. Nothing here throws any.
* set the figures because something has happened that the person does not know of.

## Tests

`cargo test -p bloom_core -- life::outlook life::regard`.
