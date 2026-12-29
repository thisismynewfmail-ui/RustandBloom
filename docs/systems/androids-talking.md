# What androids say, and what is said to them

**Code:** whose words they are and whether they are true, `life/clockwork.rs`; the words, `life/cogs.rs`; what is peculiar to each model, `life/makes.rs`; what one can ask of one, and what comes
of it, `life/coax.rs`; what people come to think of them, and they of people, `life/regard.rs`; what they put on paper, `life/scrawl.rs`; with a model behind them, `llm/clockwork.rs`.
**Seen in the game:** E on one of them, and the keys in the talk window; a head on a shelf that says good evening; an arm in one's hand, and somebody who knows whose it is; the notice board, when one has walked off.

## The idea

Somebody who was made is not told what to say about being made. It is asked what is so: which arm is missing and whose this one was, how much there is in the cell, what it has been set into,
by whom, how long ago, and how many people have gone by since. A line is only ever chosen out of those that are true of it at that moment, and its gaps are filled in with what has happened to it.
So nothing here has to be told when somebody takes an arm off, puts a head in a lamp or tears up its papers. They notice.

The same holds with a language model. It is told the same facts, in the second person, and that it is wide awake; it may decide what it likes; and where its duty has hold of it, its feet do not do it.

Nobody who was born says or hears anything here unless one of those who were made is there, or is being talked of.

## How it works

### Lines

`Topic::Droid(Cog, Option<Seat>)` is anything said by one of them, to one, or of them all. A `Cog` is what is meant; the seat is the part that is meant, and the one that is most the matter if nobody
says (`notable`). `clockwork::line` stands at the top of `talk::line`: it takes every `Topic::Droid`, and for an android nearly every ordinary topic as well (`own_way`), for nobody without a mouth has
washing out or a knee that knew yesterday. What it has no words for goes on to the common ones.

`Case` holds one of them, about to say something, and everything that bears on it: whom it is with (`Talk`), where it is (`Perch`), the part, and what was done to that part. `cogs::lines(cog, &case)` gives a
`Pool` of lines with weights: some for each class (`v.class`), and more readily what is so just now (`v.when`). `apt` changes a cog that is not so into the next best that is: whoever has both its arms
does not say how it is to have none, and there is no weather in a bag. What stands in braces is found by `Case::word`; the list is at the top of `life/cogs.rs`.

| a line that begins with | is for |
|---|---|
| `^` | somebody with a hand |
| `~` | somebody who gets about |
| `#` | somebody who has a body |
| `%` | a service machine that lives by picking things up (`makes::gathers`): an urn on wheels does not talk about kerbs |

Where one has been put, since when and by whom is written down by whoever does it (`berth::Perch`); `set_in` and `put_there` read that, and fall back on what it has noticed itself.

In one conversation it does not say the same thing twice, as long as there is anything else (`said_but`, `Coax::heard`).

What was done to itself it does not tell as news that it happened to hear: `tells_of_itself` has words of each class for that (`cogs::done_to_it`), and whoever put it into the lamp that it is in is told of as just that.

### The throat

`voice` is what it comes out of, whoever wrote the words: `talk::tone` sends everything there that an android says. A model may be drawn to speak in capitals, or from a long way down (`makes::Manner`). The rest is
damage, and there are two sorts. What age and an empty cell have done is there for good (`failing`, `crackle`): a syllable sticks, a word comes twice or not at all, the end goes round again. What current or a blow on the head has
just done comes last, and passes off (`spark::voice`, `Person::broken_up`: [hurt](androids-hurt.md)). A labour robot says one whole sentence in an hour (`Gist::spoke`), and after that a word, which is mostly the right one (`cogs::grunts`); asked something, it goes to the trouble of a whole one half of the time.

### What it has in mind about itself

`Person::gist` (saved; nobody else has one) is where it was when it last looked, how many have gone by and how many of those said something, and what it has been
promised. `Stage::notions`, called from `tick`, gives each of them one look at itself a second, a twentieth of them in each tick. What is not as it was is put into `Gist::queue` and said as soon as there is
somebody to say it to, or forgotten after three quarters of an hour. Whoever has gone by while nobody was there to see it is reckoned (`passers`).

Whoever is in the player's bag has no body on the stage and is heard all the same (`from_the_bag`, `speak_from`).

Two others make them speak of their own accord, and the three keep out of one another's way:

* whoever is lifted, dropped, put into something or left alone for too long has a cue for it at once ([carried](androids-carried.md), `life/plaint.rs`); half of the time the words come from here (`clockwork::cue`), because this is where it is known whose
  hands those are. What has been said by cue is not said again by the queue.
* whoever ought to be somewhere else, or is running low, says so at its own pace ([at work](androids-at-work.md)).

### What people make of them

`clockwork::regard` is what somebody makes of one: how far it is somebody to them, and how far it makes the hair stand up on their neck. It decides whether they talk to it or give it an order, what they say about all of them, whether theirs is for sale, and
what a language model that speaks for them is told. It is the sum of

* their temper, and where they grew up (nobody in Grauholt has one about the house);
* whether they know this one, and like it;
* and `Person::stand` (saved; nought for whoever has never had to do with one): what has happened since. `regard::moved_by` weighs everything that they see or are told of (`Society::hear`) in which one of them did something, or had it done to them:
  what one does is put down to all; what is done to one moves whoever has it in them. At night whoever has one about gets used to it, children first (`sleeps_on_it`). And an opinion goes from one to the other when they talk, as far as they listen to
  one another (`of_one_mind`). The player can say what they think as well (`Ask::Defend`, `Ask::Decry`), once they have asked.

What somebody has been through with them themselves comes before any of that (`View::recalls`, out of `dealings::with`: [put into words](androids-and-people.md)): it is what they say when they are asked about them, and what they say to its
face, thank you and sorry with it.

How uneasy they make somebody is learnt apart from that, and so is what comes of living with one for years, or of having had one when one was small: [what people make of them](androids-and-people.md).

So a village that has never seen one makes up its mind about all of them by what the first one does there. `regard::because` finds the thing that did it, and they say so.

People who catch sight of one say something to it, or about it (`remark_on`, in their own time: [what the sight of one does](androids-and-people.md)), each people in its own way (`cogs::among`); what they say to a head depends on whether it is in a lamp, in somebody's hands or in the wet.

The other way about: `of_people` is what one of them expects of people, going by all of those that it knows. It counts when a stranger asks it to come along.

### What it sees

* **Its own arm on somebody else** (`Cog::Mine`): `works` knows it, `sees_its_own` says it, and whoever has it on answers.
* **A part in the player's hand**: its own, or one that it is short of (`Cog::Spies`). Once for each part.
* **Where it is being taken**: past the last lamp for the first time (`Cog::Abroad`), or down the street with the yard at the end of it (`Cog::Yard`). What is said in there is another matter: [the scrap works](scrap-works.md) has words of its own (`life/mill/words.rs`).
* **That it would not take much** (`Cog::Door`): whoever would say yes says something about the road, or about one's shoes. That is how the player can tell.

### Promises

`Society::vow(id, by, Vowed)`: that it will be mended, have the part it lacks, be woken, brought back, taken down, or got to a socket. Nobody has to report that it has been done. `settle_vows` looks whether it is so;
and if the day has gone by and it is not, it is broken. Both are remembered, and move trust further than any kind word.

### Asking

`Parley::of_it` is the list of what can be said to one, `it_answers` what comes of it, `of_theirs` and `they_answer` the same for people who have one. What is typed is understood by `Parley::plainly`: `coax::meant` for what is only ever said to one of them, and
`talk::meant` for what is said to anybody. Whether it comes along is `lean`: the sum of what speaks for it and against, with the name of the heaviest on each side, which is also what it gives as its reason.

| for | against |
|---|---|
| you have its papers; it trusts you; promises kept; you gave it that arm, or woke it | what it is for (`pull`), as tightly as the governor has it, and tighter for every hour it has been away |
| the shelf, the heap, lying where somebody dropped it, and its dread | somebody else's papers |
| it is bold | it is cautious |
| it is nobody's | it does not know you, does not trust you, or was promised something and got nothing |
| it is afraid of you, and governed; or people have been good to it | whoever it would be leaving, and their children |
| you have given your word that it will be brought back, or mended | one leg; an empty cell; the bracket under its jaw |

When it says no there are reasons to give (`Vouch`, `Danger`, `NoOrder`, `Return`, `Mend`), and then one may ask again. Each counts for as much as it touches this one. `Upshot::Droid(Come)` is what must then be
done, by `Stage::come_of`, with the functions that anybody's hands use.

Somebody else's, seen to walk off behind the player by whoever would know (`who_would_know`), has been stolen; and two streets on, or a week later, whoever it belongs to still knows it when they see it, and says so ([the law](law.md), `knows_it_for_theirs`). Not seen, it is missed at midnight (`Society::missed`), as is a head that has gone off in the
player's bag, and written up on the board (`Task::Return`: it is paid for when it is back); and if it was fond
of them there is a note on their door.

### On paper

`scrawl::reason` is what one of them would sooner write than say: that it has been promised something, who has its arm, thanks, what went over the roofs. `Desk::letter` hands anything written by one to
`scrawl::letter`. Where one of them has to put up the card that says a shop is shut, it gives the reason as it was told it, in quotation marks: the mother who is ill is not its own.

### With a model

`prompt::who`, `rules`, `here` and `called` hand over to `llm/clockwork.rs` for one of them. Never left out (`Brief`, 0): that it was built and is awake, its body in one line, what it is for, and what it has been put into. Then
its parts one by one, how its duty feels, whose it is, what it has been promised; then what it does not tell people. `asked_along` puts `lean` into words, so that a model knows how far it is from the door.

`kit` gives it what a body in that state can do. `act` is asked before `Stage::act_on` does anything: `follow` fails when the pull is strong and nothing speaks for going; without a hand it cannot give, write or
find its switch; nobody courts or marries. `ask_for_mending` puts a question to the player that is a promise if they say yes. `give_part` is what it says, and between two who have one hand each it takes both.

With only words to choose, the world has decided already and the model finds the words; but when it is spoken to freely it may still say yes to coming along.

## Adding to it

1. **A line:** put it under its cog and class in `life/cogs.rs`. If it is only true sometimes, `v.when(m.something(), &[..])`. If it speaks of a hand, begin it with `^`.
2. **A model:** a line in `TINTS` (`life/makes.rs`), by the `id` in the book.
3. **Something new to be meant:** a `Cog` (they are not saved by number), an arm of `cogs::lines`, and if it can be untrue an arm of `apt`. To have it come up by itself, a weight in `of_itself`.
4. **Something that is done to it:** if it is in `Droid::past` or `Droid::berth` it is noticed already; give it a cog in `take_stock_of_itself`.
5. **Something to ask:** an `Ask` at the end of the list, in `of_it` and `it_answers`; words for it in `coax::meant`; a label in `ASK` in `godot/scripts/ui/meet.gd`, or nobody will see it; and if the
   world decides and not the model, a word in `fixed` in `rust/crates/bloom_godot/src/mind.rs`.

Then read it. `life::coax::tests::read_aloud --ignored --nocapture` prints a conversation with one of every sort, from the first word to the last (`SORT="nandroid, in a"` for some of them, `EACH=3`, `SKIP=1`), and
`how_far_they_are_from_the_door` how many of each would come along at once, and how many after they had been given every reason there is.

## Do not

* Write a line that states something it has not looked up. If it says "eleven days", that is `{long}`; if it says "is that a shop", there is a shop.
* Call them machines. That is the word for what comes at night.
* Laugh at them. They may; and they do.
* Look for androids by going through all people. `Case` and `regard` ask only after whoever is there.
* Change anything about anybody who was born because there are androids in the world. `stand` is nought until one of them has come into it, and then it counts for nothing but them.
* Put a word that is said to them among those that are said to anybody (`talk::meant`).

## Tests

`cargo test -p bloom_core -- life::clockwork life::cogs life::makes life::coax life::regard life::scrawl llm::clockwork`: every line can be said by every class at every grade in every berth, with no gap in it and nothing in it that only somebody
with a pulse could say; a cautious one needs reasons and a bold one is half way out of the door; one who has said no is talked round, and walks along (`talked_round`); promises; what is agreed is done; what they see changes what they think, and an opinion goes round; a prompt that fits the smallest model and still says what it is.
