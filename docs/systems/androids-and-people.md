# What people make of androids, and androids of people

**Code:** the one door to it, `clockwork::regard` in `life/clockwork.rs`; how far one of them is somebody to a person, and how an opinion goes round, `life/regard.rs`; how far it makes the hair stand up on
their neck, what the years do, and who misses one, `life/outlook.rs`; what the sight of one does, and whether it is company, `life/beheld.rs`; what one hears of them, `life/tread.rs`; what one of them notices of
people, `life/mindful.rs`; what somebody has been through with them, for whoever has to put it into words, `life/dealings.rs`; whose it is, and who says so, `life/whose.rs`; one that is with the watch, `life/custody.rs` (both under [the law](law.md)); a head or an arm that is held out to them, `life/shown.rs`; on whose say-so it does what,
and what they tell it, `life/sayso.rs`; what becomes of it at their hands, `life/theirs.rs`, and the same for a mind with a language model behind it, `llm/theirs.rs`; the board, the paper, the walls and the
council, `life/petition.rs`.
**Seen in the game:** whoever says good night to the one at the desk, and whoever hangs their coat on it. A street that has gone quiet about them since one of them struck a man outside the bakery. A child who asks
where she is. F2 has it in words, on the page of whoever has had to do with one (`makes_of_them`): what they make of them, whom they have about them every day, and who was about the house when they were small.

## The idea

Nobody is given an opinion about androids. They begin with what they have brought along, a temper and the people they grew up among, and then they live. One of these sat up with them when they had the fever. One
of them has the apron that used to be theirs. Their sister will not hear a word against hers. Each of those moves two figures a little, and everything that anybody does about an android asks for the two figures.

## How it works

### Two figures

`clockwork::regard(society, who, it)` answers with *warm* (-1 a thing .. 1 somebody) and *uneasy* (0 .. 1: the hair on one's neck), for one of them in particular or, with `None`, for them all. They do not go
together. One can think the world of one's own, and lie awake when it stands in the passage with its eyes on.

| | warm | uneasy |
|---|---|---|
| brought along | heart, manners, an open mind, a loose hand | where they grew up: next to nought where they are built, a good half up in the hills; nerves, superstition |
| this one | what it is (a nandroid sooner than a crane), whether they like it, how well they know it | how well they know it, whether they are afraid of it |
| what has happened since | `Person::stand` | `Outlook::uneasy`, and a little of `stand` |

`stand` and `outlook` are saved, and are not there at all for whoever has never had to do with one.

### What moves them

* **What they live through, see or are told** (`Society::thinks_of_them`, which `hear` and `deed` ask): what one of them does is put down to all of them, and the bad of it sooner than the good (`regard::moved_by`,
  `outlook::startled_by`). What is done to one moves whoever has it in them. It counts double if it was done to themselves, less at second hand (`sure`), and less every time that the same one does the same again (`news_in`): the first
  plate that it brings of its own accord is a thing to tell people, and the tenth is a Tuesday.
* **What they have done to one with their own hands** (`has_done_that`). There are those who are sorry, and it is somebody to them from then on; and there are those who would sooner not have hit anybody, and so it was nobody.
* **Work that has gone to one** (`loses_a_post_to`), and one that has come round a corner at the wrong moment (`has_had_a_start`).
* **Talk.** Two who meet come some way towards one another, as far as they listen to one another, in what they think of them (`of_one_mind`) and in what they are afraid of (`fear_is_catching`).
* **The company they keep** (`sleeps_on_it`, `gets_used_to_it`, every night). Whoever knows some of them comes to think of them all as they do of those, in a month or two; children sooner. What nothing touches wears off, in a year or so.
* **Their mother and father**, as long as they are not grown (`at_table`).
* **What is in the air** (the end of `among_them`): nobody has said anything in particular, but the neighbours do not turn round for one any more, or they have begun to again. Whoever has had to do with them comes
  slowly after. So somebody out of the hills who lives where they are built is not of the same mind for long as a brother who has gone home.

### Told of it

`Society::hear` takes what was done to an android as something that was done to somebody, or as hardly a quarter of that: `minds_for` says how much, out of `regard`. Whoever struck it is thought the worse of by
as much, and the story is as much worth telling again. What one of them did is told like anything else that is told. So one bad night goes through a town in a week by the doors that all news goes through,
and a rescue goes after it; and nobody has decided that the town is to be afraid.

### The years

Every midnight `among_them` goes through whoever has one of them behind the same door, or at the same work: the wife, the children, the clerk at the next desk, and not only the one who has the papers (`lives_with`,
[at work](androids-at-work.md)). Each day of it they know it a little better, and it them; what they come to think of one another goes by `Manner`, which asks `regard` as well. Whoever is small when it is there has
grown up with it (`Outlook::reared`), and is that much the less uneasy of any of them for good.

And what an hour with one comes to goes by what they make of it (`takes_kindly`, asked by `Society::meet`). Everybody comes to think of one what they can think of any such, being who they are, and stays there or thereabouts: the nearer
they are to that, the less another good morning does; whoever has the hair standing up on their neck is glad when it has gone. So people who live with them do not all come to love them, however many years it is, and nobody comes to hate one
for only standing there. What it does for somebody, or to them, is a deed, and counts in full.

What it feels gets through to them as far as its make lets it (`Class::shows`, the same figure that its body is animated by), as far as they know it well enough to see, and as far as they take it for anybody
(`gets_through`). A nandroid's grief fills the kitchen. What a loader is afraid of is known to the man who has worked beside it for nine years. In sight the same figure says whether anybody goes over to one of
them that sits on the kerb with its face in its hands.

`Outlook::with` is those they had about them yesterday. If one of those is not there today, nobody has to say why: `misses` looks how fond of it they were. Then there is grief, as there is for anybody, a line in the diary,
something that they say and think and that a language model is told of them (`What::Missed` in `life/dealings.rs`), and, if somebody under that roof has sold it, a grudge.

A new world begins with all that behind it (`years_of_it`): the children of whoever has had one for twelve years know it, wherever they live now.

### Who asks

| | |
|---|---|
| how one treats what is one's own | `Manner::of` |
| whether one laughs, shouts or looks away when it is beaten in the street | `looks_on` in `life/spark.rs` |
| whether one stops for a head that lies in the gutter, and for what | `designs_on` in `life/finders.rs` |
| whether one runs a lead to one that has stopped; whether one says good night | `mind_the_dark`, `goes_home_from` in `life/duty.rs` |
| whether one would have one in the house at all, sees to it, or is rid of it: whoever has begun to put a chair against the door at night sells it | `life/owners.rs` |
| whether one goes over to one that sits there with its face in its hands | `moved_by` in `life/passion.rs` |
| what one says of a head that somebody holds out | `life/shown.rs` |
| what whoever has the say does about a letter; what twenty people answer in the street | `life/petition.rs` |

### What the sight of one does

`life/beheld.rs`. It is there before anybody has thought anything. Every android in sight has an `Aspect` in its `Shade`: its sort, whether what it has on belongs together, what is not there, how much of its face has come off. When
somebody who was born makes one out (`appraise` in `life/sense.rs`), `beholds` asks `Society::stirred_by` what there is in that for them, and that is a `Stir`:

| | comes of |
|---|---|
| `eerie` | how uneasy any of them makes them, more at night, more by themselves, more under three metres of it; less for every bit that they know this one |
| `wonder` | that there is such a thing: where one sees none, in an open mind, in anybody small |
| `pity`, `disgust` | a missing leg, half a face, somebody else's arm; the one or the other, by `warm` |
| `pull` | all of it: how far one cannot help looking |

Under a pull of 0.12 there is a coat stand, and nothing comes of it; that is most people in Metro, by day, with a whole one. Over it the heart goes first (`feel`), then the eyes (`Focus`), and then whatever is free to: a start, a step back,
standing there and staring. The eye goes back to it for a quarter of a minute (`draws`, asked by `attend`): one has been taught to look away, and then one looks again. Whoever has a small child with them takes it by the hand, and whoever is
small goes to whoever they came with (`keeps_close`). Whoever it makes uneasy walks round it and not past it (`gives_a_berth`, asked by `go`).

It is once in a quarter of an hour for each of them, unless something has happened to it since. Every good look makes it a little better known (`knows_by_sight`; out of sight `has_seen_them_there` does the same for whoever has been where one of them
was), so that after a week it is only the one from the corner. A child wants to see it from near by.

What they say about it they say themselves, a breath later or not at all (`has_a_word_about_it`): of whatever there is about it that one cannot help seeing, to whoever is beside them; and if that is somebody grown they have an opinion,
and so it goes round. Otherwise it is `remark_on`, as it was ([talking](androids-talking.md)), only that it is thought of by whoever says it and not by the android.

All of the dice are `dice_over`: nobody throws any who has not got one of them before their eyes.

### Somebody, somebody too near, or a coat stand

`Society::counts_as` says what one of them is to somebody simply by being there: how far it is company, and how much it weighs on them. `Stage::mix` ([company](company.md)) asks `beside`, and so an evening with one's own is not an evening
alone and nobody calls out of the window; whoever cannot stand them has had enough of the room an hour sooner, and moves a step off; and for whoever takes them for furniture nothing is different. Out of sight `tin_weighs` and
`alone_among` say the same.

### What one hears of them

`life/tread.rs`. Whatever weighs four times what people do puts its feet down accordingly (`tread_of`), and at night what they do with a hammer is heard next door (`works_by_night`). Both are a `Noise` like any other, only with a
`Plea::Weight`, so that `hears_it_about` can do what ears do with such a thing: turn the head once, before it has come round the corner, and then take no notice; and wake up.

Whoever has been woken has it written down (`Person::woken`: by which, and how many nights). When it has been as many as somebody like them will put up with (`has_had_enough_of_it`: temper, and how fond they are of it), they go over to
whoever it belongs to and say so (`has_it_out`), and what comes of it goes by the two of them. Some tell it to put its feet down slowly after dark (`Gist::soft`), and it does, for a month; some say that one can always shut the window. The player is
only told. Somebody hot-tempered shouts out of the window there and then, and it has ears. Out of sight it is `through_the_wall` and `about_the_noise`, at midnight, and those who would sooner not say it to anybody's face put it under the door.

### What comes for people, and has no use for them

A Shepherd takes whoever is grown. One of those who were made it weighs on the way, and opens its hand (`let_fall`), from however high up that is, wherever it has got to by then. It is a fall, and whoever has a leg left walks home. Whoever saw it
has something to tell, whose it is hears of it, and if it lies out in the fields somebody goes and looks (`looked_for`).

### Put into words

The two figures say how somebody feels, and not why. Why is `dealings::with(society, who, it)`: everything that stands between the two, or between somebody and all of them, read together out of what is written down already (what they
remember, whom they know, the diary, who has whose papers, where they live and work), and what weighs most first. *She was nursed by one. There is one where he used to stand. He struck his, when nobody was looking.* It is not saved, for
it is nothing new; and because everybody asks the same function it is the same story wherever it comes out:

| | |
|---|---|
| said, to its face and behind its back | `View::recalls` in `life/clockwork.rs`, in the words of `cogs::to_it` and `cogs::because`; before what anybody might say, and as often as it weighs |
| thank you, and sorry | `has_to_say`: once for each time, by whoever has the heart for it (`Cog::Owing`, `Cog::Amends`). It remembers that (`has_been_said`) |
| to the player, who has struck one where they could see it, or has stopped for one | `of_your_doing`, in the words of `cogs::of_you`: that is how they begin, for a day or two |
| what goes through a head | `Stage::thinks_of_them` |
| what a language model is told | `between` and `household` in `llm/clockwork.rs`: the one before them, those at home, and what they cannot get out of their head. A line or two each, and not a word for whoever has nothing to do with any |
| what they put on paper | `petition::reason` |

`sore` is how far it galls somebody that one of them has work: altogether, if it has theirs; somewhat, if they have none and it does what they used to do; and nobody else. So nobody says that one took their job who never had it.
What is only handed down about them, where one comes from, is `People::built` ([what is remembered](lore.md)).

### On whose say-so

How far somebody's word goes with one of them is one question, asked in one place (`Society::rank_with`):

| `Rank::` | who | what they may say |
|---|---|---|
| `Papers` | whoever has the papers; whoever keeps the shop that has them | anything, its papers included |
| `House` | whom they are married to, whoever of the family lives there; whoever works for the place that has it | where it goes, and whether it is on |
| `Work` | whoever stands at the same counter with it; a child of the house | what there is to do there |

`has_the_say` is anybody at all of those; `Stage::heeds` weighs the governor by it, and what the android makes of them on top (`minds`). What there is to tell one, besides a job about the house, is an `Order`: come along, wait there, go home, off, on,
fill up, there is nothing in the larder, take a word to somebody, go and see where somebody has got to. There is one door for it (`Stage::gives_word`), and everybody goes through that one: whoever has a language model for a mind and whoever has not. So what the
street sees of it, what the two of them remember and what it does to them is never written twice.

**Nobody is made to give an order.** `would_have` weighs, for somebody who has one before them, what there is about it at this moment: the lamps at its neck are yellow; it is midnight and here it stands in the road; the larder is bare; they
have not seen their brother for a week; the child is afraid of it; they cannot sleep with that looking at the wall. How much any of that is goes by `regard`, by `Manner` and by the hour. Then they go up to it and say so, or put a hand to the back of its
neck (`Step::Tells`). When they go to bed they may put it out (`puts_it_out`), and when they come down they put it on (`puts_it_on`), or leave it for another day; when they go out it may go along (`takes_it_along`), three steps behind, and wait
outside where it is not wanted (`keeps_it_out`). Out of sight `sees_to_theirs` comes to the same: it puts the same questions, once for every page of somebody's diary, and it is told no there as often.

**What it has been told it goes by** (`Person::told`, saved; nobody else has one) until it is done or can no longer be meant. One that has been told to wait stands there for as long as its governor has it do so (`waits_for`): with a loose one that is an hour,
and with a tight one it is standing there in the morning. Whether anybody comes back for it is a matter of who they are (`thinks_of_it`).

**It may say no.** Some things are harder to say yes to than others (`goes_against`): the switch most of all, for one that is afraid of the dark, and more so if somebody once left it like that for a month. When it says no it steps back out of reach,
and that is a `Deed::Balked`: whoever was told no remembers it, trusts it a little less and is a little afraid of it, or is not; and tells somebody. The cruel ones do not leave it at that.

There is a plate at the back of its neck, and somebody at the works who has a key to it. Whoever has been told no once too often may think of that (`thinks_of_the_key`): it is a want on the books of the works like any other (`Aim::Curb`), they go there with it, and
when it comes back it does as it is told, and trusts them a good deal less, and is afraid of more. Somebody who is fond of theirs may have the same thing turned the other way (`Aim::Ease`), because it does everything they say, and they have begun to wonder what it would
say otherwise (`would_let_it_out`). After that it can say no to them.

**What it asks of them.** `would_ask` (`life/theirs.rs`) weighs what it would like, if it dared: not to be put out at night, to have that arm seen to, an hour of its own with somebody, its papers. How far it dares goes by how far it trusts them, by how much it is
afraid of them, and by the governor: with that as tight as it goes one does not ask, one waits to be told. They say yes or no (`is_asked_for`), by what they make of it and what they are like, and a yes is so: the switch is left alone, there is a
want on the books of the works and a promise that can be broken, there is an evening. Both of them remember that it has asked.

**What it does for them unasked.** It is the middle of the night, it stands in the hall, and the bed upstairs has not been slept in (`wonders_where_they_are`). There are those that go on standing there. One that is fond of them gets its coat and
goes from one place to the next until it has found them, and says what the time is; and they come home with it, or they say in front of everybody that nobody has to fetch them (`asks_them_home`; out of sight `finds_them_out_there`). A wife can send it on the
same way (`Order::Fetch`).

**And its papers.** Somebody to whom it has been somebody for years may lie awake some night, and get up, and tear them across (`would_set_it_free`): it is a great deal likelier if it has asked, or if it has once pulled them out of something. And
there are those in whose drawer there is an envelope with its name on it when they are dead (`left_it_its_papers`).

With a model behind them people have four tools for it (`llm::theirs::kit`), and have them only while one of those is before them or they have the papers for one: `tell_android`, `switch_android`, `take_up_head`, `settle_android`. With none about
the list and the prompt are to the letter what they were.

### A head held out, or an arm

Whoever is spoken to while the player has somebody's head in both hands sees that first (`Parley::at_the_sight` in `life/shown.rs`). How they come to know it (`Ken`) decides what they say: it is theirs, it is about the same house, they
know it from the counter; and if they have never seen it, what `regard` makes of such a sight. One can ask them who that is, or whose arm that was (`Ask::Face`, `Ask::WhoseWas`), and then the player knows it as well. To
whoever it belongs to it can be given back (`Ask::GiveBack`, `Stage::gives_back`): a head goes home with them, an arm goes on again if whoever it was made for is standing there without it, and what stood on the board for it is paid.

The bill for one that is gone from home is `Task::Return` in `life/board.rs`. It has been done when it is where it belongs, whoever has seen to that; whoever led it away in the first place is not paid for bringing it back.

### What a place has to say

A place has no opinion. The people in it have, and some of them take up a pen: somebody who was let go for one writes to the mayor, somebody who saw what was done to one, somebody who was good to by one that belongs to the people
opposite and thinks that they ought to be told. It hangs on the board, or comes under the door, like anything that is [written](written-things.md), and `Leaf::sum` says which of the three things it is about (`PLACES`, `CRUELTY`,
`SAFETY`; none of them is anything that a place can be short of). Where it has happened to more than one, the one asks the other to a table at the inn, with an invitation like any other (`Why::Invite`); they are there at eight, and what they write to
the mayor after that is from all of them.

`Society::stands_with_them` counts: how many there are, who has been let go, who has been hurt by whom, and what twenty people answer who are stopped in the street. Out of that come

* what the paper prints (`column`) and what is chalked on a wall (`chalked`): the names are those to whom it has happened, and the figures have been counted;
* what is said in the council before it decides anything (`what_is_said_of_them`), and how it leans when somebody would like a works for them (`leans_to_the_works`);
* whether whoever has a business does the sum at all (`would_let_go`): not so soon, while everybody can read what came of the last time;
* and, when there is enough of it, a `Ruling` (`hears_them_out`, every night). Whoever has the say reads what hangs there and weighs it with what they make of them and what they are like. It is nailed up, it holds for forty days, and
  it is kept: nobody is let go for one, and whoever was has the place back; or those that are coming to pieces are seen to; or one that has raised its hand has its governor tightened. In most places nothing is ever done about it.

`TownState::ruling` is saved, and is not there until there has been one. Who writes about them is asked by itself (`puts_it_on_paper`, for whoever it has just happened to; `write_about_them`, once an hour), with the dice of those who
were made, and the letters have numbers of their own (`leave_aside`): so nobody's letter about anything else is left unwritten for it, or says anything different.

### And the other way: what it notices of people

`life/mindful.rs`. Every few seconds one that is awake looks at the face of somebody it knows, or lives with. `reads` says what it can tell by that: that they are cross, or low, or have had too much, or have not eaten, or that somebody
small does not want to be found. How sure it is goes by how well it knows them, by what its eyes are still good for and by its heart, and by how much gets out of them. Then `moved_to` weighs what it would do, by its own lights: find something to
see to at the other end of the house, go and stand beside them, bring them something out of the cupboard, say something, or leave it. Out of sight one evening of that is `minds_its_people`; and `keeps_clear` is why one that can
read a cruel master is not standing there when it comes.

A hand that goes up a yard and a half away is another matter (`minds_the_hand`). `has_learnt` is what it has had from that hand. Whoever has had nothing sees somebody waving. The others have stepped back; and whoever it was has
seen that, and is ashamed, or is not.

And it knows when somebody has jumped at the sight of it (`has_frightened_somebody`). It did not do anything; it never has to. Whoever has it in them says that they are only passing, and gives the other one the pavement, and it is
a little less of a fright with a voice to it.

## Adding to it

1. **Something that people do about androids:** ask `regard`. If it is about whether something was done *to somebody*, ask `minds_for`. No sum of your own.
2. **Something that ought to change what they think:** if it leaves a memory, write it through `deed`, `hear` or `lives_through`, and it does; through `Person::remember` alone it does not. If it leaves none, it hardly happened;
   `loses_a_post_to` shows how to do it by hand.
3. **A kind of deed:** its weight is in `Deed::weigh`. Whether it frightens as well is the list of raw deeds in `startled_by`.
4. **Something that can stand between the two:** a `What` in `life/dealings.rs`, an arm of `with` that finds it in what is written down already, one of `Dealing::put` (for a model), and its lines in `cogs::because` and `cogs::to_it`. If it
   goes through people's heads, one in `thinks_of_them`; if they would write about it, one in `petition::reason`.
5. **Something that a place can decide about them:** a `Rule`, with what it says and what it does (`rules_on_them`), and the letters that lead to it.

## Do not

* change anything about somebody who has nothing to do with any of them. `stand` is nought and `outlook` is not there until one of them has come into it, and then they count for nothing but them. In a world without androids nobody
  has either.
* throw anybody's dice for it. Nothing here throws any.
* set the figures because something has happened that the person does not know of.
* push a `Noise` for whatever only androids do without `Plea::Weight`: every foot of a loader would have the whole street look round.
* have one of them say what somebody else thinks of it, or throw its dice for that. It is their remark, and they make it when they look up.

## Tests

`cargo test -p bloom_core -- life::outlook life::regard life::beheld life::tread life::mindful life::sayso life::theirs llm::theirs`.

To read what three towns come to make of them, week by week, when nothing in particular happens: `cargo test -p bloom_core -- --ignored --nocapture what_becomes_of_an_opinion`, with `DAYS=112` for longer.
