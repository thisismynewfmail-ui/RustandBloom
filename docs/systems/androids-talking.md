# What androids say, and what is said to them

**Code:** whose words they are and whether they are true, `life/clockwork.rs`; the words, `life/cogs.rs`; what is peculiar to each model, `life/makes.rs`; what one can ask of one, and what comes
of it, `life/coax.rs`; what they put on paper, `life/scrawl.rs`; with a model behind them, `llm/clockwork.rs`.
**Seen in the game:** E on one of them, and the keys in the talk window; a head on a shelf that says good evening; the notice board, when one has walked off.

## The idea

Somebody who was made is not told what to say about being made. It is asked what is so: which arm is missing and whose this one was, how much there is in the cell, what it has been set into,
by whom, how long ago, and how many people have gone by since. A line is only ever chosen out of those that are true of it at that moment, and its gaps are filled in with what has happened to it.
So nothing here has to be told when somebody takes an arm off, puts a head in a lamp or tears up its papers. They notice.

The same holds with a language model. It is told the same facts, in the second person, and that it is wide awake; it may decide what it likes; and where its duty has hold of it, its feet do not do it.

## How it works

### Lines

`Topic::Droid(Cog, Option<Seat>)` is anything said by one of them, to one, or of them all. A `Cog` is what is meant; the seat is the part that is meant, and the one that is most the matter if nobody
says (`notable`). `clockwork::line` stands at the top of `talk::line`: it takes every `Topic::Droid`, and for an android nearly every ordinary topic as well (`own_way`), for nobody without a mouth has
washing out or a knee that knew yesterday. What it has no words for goes on to the common ones.

`Case` holds one of them, about to say something, and everything that bears on it: whom it is with (`Talk`), where it is (`Perch`), the part, and what was done to that part. `cogs::lines(cog, &case)` gives a
`Pool` of lines with weights: five for each class (`v.class`), and more readily what is so just now (`v.when`). `apt` changes a cog that is not so into the next best that is: whoever has both its arms
does not say how it is to have none. What stands in braces is found by `Case::word`; the list is at the top of `life/cogs.rs`.

A line that begins with `^` is for somebody with a hand, `~` for somebody who gets about, `#` for somebody who has a body.

`voice` is the throat it comes out of. A model may be drawn to speak in capitals, or from a long way down (`makes::Manner`). The rest is damage (`failing`: the grade of the head, what current has just
been through it, an empty cell): syllables stick, words come twice, a word is lost, the end goes round again. A labour robot says one whole sentence in an hour, and grunts (`Gist::spoke`);
asked something, it answers.

### What it has in mind about itself

`Person::gist` (saved; nobody else has one) is where it was when it last looked, since when, and who put it there; how many have gone by and how many of those said something; and what it has been
promised. `Stage::notions`, called from `tick`, gives each of them one look at itself a second, a twentieth of them in each tick. What is not as it was is put into `Gist::queue` and said as soon as there is
somebody to say it to, or forgotten after three quarters of an hour. In between, whoever is put somewhere, or stands at its work, says something now and then; forty of them on a shelf do not
all talk at once. Whoever is in the player's bag has no body on the stage and is heard all the same (`from_the_bag`, `speak_from`).

People who catch sight of one say something to it, or about it (`remark_on`). `regard` is what somebody makes of one: how far it is somebody to them, and how far it makes the hair stand up on their neck. It comes
of their temper, where they grew up, and whether they know this one.

### Promises

`Society::vow(id, by, Vowed)`: that it will be mended, have the part it lacks, be woken, brought back, taken down, or got to a socket. Nobody has to report that it has been done. `settle_vows` looks whether it is so;
and if the day has gone by and it is not, it is broken. Both are remembered, and move trust further than any kind word.

### Asking

`Parley::of_it` is the list of what can be said to one, `it_answers` what comes of it, `of_theirs` and `they_answer` the same for people who have one. Whether it comes along is `lean`: the sum of what
speaks for it and against, with the name of the heaviest on each side, which is also what it gives as its reason.

| for | against |
|---|---|
| you have its papers; it trusts you; promises kept; you gave it that arm, or woke it | what it is for (`pull`), as tightly as the governor has it, and tighter for every hour it has been away |
| the shelf, the heap, lying where somebody dropped it, and its dread | somebody else's papers |
| it is bold | it is cautious |
| it is nobody's | it does not know you, does not trust you, or was promised something and got nothing |
| it is afraid of you, and governed | whoever it would be leaving, and their children |
| you have given your word that it will be brought back, or mended | one leg; an empty cell; the bracket under its jaw |

When it says no there are reasons to give (`Vouch`, `Danger`, `NoOrder`, `Return`, `Mend`), and then one may ask again. Each counts for as much as it touches this one. `Upshot::Droid(Come)` is what must then be
done, by `Stage::come_of`, with the functions that anybody's hands use.

Somebody else's, seen to walk off behind the player by whoever would know (`who_would_know`), has been stolen. Not seen, it is missed at midnight (`Society::missed`), and written up on the board; and if it was fond
of them there is a note on their door.

### On paper

`scrawl::reason` is what one of them would sooner write than say: that it has been promised something, who has its arm, thanks, what went over the roofs. `Desk::letter` hands anything written by one to
`scrawl::letter`.

### With a model

`prompt::who`, `rules`, `here` and `called` hand over to `llm/clockwork.rs` for one of them. Never left out (`Brief`, 0): that it was built and is awake, its body in one line, what it is for, and what it has been put into. Then
its parts one by one, how its duty feels, whose it is, what it has been promised; then what it does not tell people. `asked_along` puts `lean` into words, so that a model knows how far it is from the door.

`kit` gives it what a body in that state can do. `act` is asked before `Stage::act_on` does anything: `follow` fails when the pull is strong and nothing speaks for going; without a hand it cannot give, write or
find its switch; nobody courts or marries. `ask_for_mending` puts a question to the player that is a promise if they say yes. `give_part` is what it says.

With only words to choose, the world has decided already and the model finds the words; but when it is spoken to freely it may still say yes to coming along.

## Adding to it

1. **A line:** put it under its cog and class in `life/cogs.rs`. If it is only true sometimes, `v.when(m.something(), &[..])`. If it speaks of a hand, begin it with `^`.
2. **A model:** a line in `TINTS` (`life/makes.rs`), by the `id` in the book.
3. **Something new to be meant:** a `Cog` (they are not saved by number), an arm of `cogs::lines`, and if it can be untrue an arm of `apt`. To have it come up by itself, a weight in `of_itself`.
4. **Something that is done to it:** if it is in `Droid::past` or `Droid::berth` it is noticed already; give it a cog in `take_stock_of_itself`.
5. **Something to ask:** an `Ask` at the end of the list, in `of_it` and `it_answers`; words for it in `talk::meant`; a label in `ASK` in `godot/scripts/ui/meet.gd`, or nobody will see it; and if the
   world decides and not the model, a word in `fixed` in `rust/crates/bloom_godot/src/mind.rs`.

## Do not

* Write a line that states something it has not looked up. If it says "eleven days", that is `{long}`.
* Call them machines. That is the word for what comes at night.
* Laugh at them. They may; and they do.
* Look for androids by going through all people. `Case` and `regard` ask only after whoever is there.

## Tests

`cargo test -p bloom_core -- life::clockwork life::cogs life::makes life::coax life::scrawl llm::clockwork`: every line can be said by every class at every grade in every berth, with no gap in it and nothing in it that only somebody
with a pulse could say; a cautious one needs reasons and a bold one is half way out of the door; promises; what is agreed is done; a prompt that fits the smallest model and still says what it is.
