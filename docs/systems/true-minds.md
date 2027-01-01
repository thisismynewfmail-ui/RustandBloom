# Whose mind is a model's

**Code:** `llm/agent/mod.rs` (who has one, and what it holds), `llm/agent/heed.rs` (what reaches them), `llm/agent/past.rs` (what they remember),
`llm/agent/aims.rs` (what they want and owe), `llm/agent/ground.rs` (plain words tied to the world), `llm/agent/sheet.rs` (what is laid before the model),
`llm/agent/cycle.rs` (what they are asked, when, and what is done with the answer), `llm/agent/errands.rs` (plans carried out),
`llm/agent/deeds.rs` (what they can do), `llm/agent/speech.rs` (talk in turns), `llm/agent/keep.rs` (their folders), `llm/calls.rs` (calls that came written out),
`life/host.rs` (whose eyes the world is seen with), `life/adverts.rs` (what people put up for sale). At the screen: `godot/scripts/ui/eyes.gd`, `godot/scripts/ui/mind_card.gd`, `godot/scripts/ui/admin.gd`.
**Seen in the game:** F6, choose somebody: *True LLM Mode* and *Background / idle*; behind their eyes, L. The handbook has a page on it (*Minds*).

## The idea

Everybody has wits of their own: needs, a temperament, a network, habits, ties ([minds](minds.md)). *True LLM Mode* gives **one person at a time** a second half that has words for things. It is
off for everybody to begin with, and is switched for each of them by themselves (`Stage::awaken`).

| Instinct | Mind |
|---|---|
| what there was before: `weigh`, `arrange`, `Errand`, `Step`, reactions | what the model says, through `llm/agent/cycle.rs` |
| twenty times a second, and never waits | when there is cause, and as fast as the server answers |
| eats, sleeps, ducks, goes to work | wants, plans, promises, hires, sells, doubts, remembers, regrets |

The second leans on the first and does not replace it. What they resolve bends the scale their goals are weighed on (`Ear::bent`); what they plan stands among what they mean to do
(`Person::plan`); what they learn, feel and think of people goes into their journal, habits, moods and ties. So it is *theirs*: taken away again, it has left somebody behind who is as it made them,
and when it comes back it is told what has happened meanwhile (`come_back_to`). If nobody answers, they have gone on living all the while.

The server is whichever stands in Settings, wherever that is. Nothing here runs a model.

## From something that happens to something that is done

```
 a word, a blow, a letter, a birthday, a need      heed: how much does it weigh?   -> the stream (Beat), and `stir`
        |                                                                                 |
        v                                          cycle: is there cause to think?  next_ask
 past: what comes back to them because of it  ->   sheet: who, what, whom, where, what for  ->  the model
                                                                                          |
        what came of it  <-  errands / deeds  <-  ground: whom, where, when is meant?  <- a call, or words
```

**What reaches them** (`take_note`, `strokes`). Their journal, what they have come to know of others, who has come in, what is said to them or near them, letters, needs that have got low, a loss, a new
owner, the hour. Only what *they* could see or hear. Each has a weight; a day's small change gathers until it is worth a thought.

**What they are asked** (`Ask`). One thing at a time, each with what bears on it and the tools for it:

| | When | What it is for |
|---|---|---|
| `Wake` | it is switched on | who they are, in their own words, and what they want |
| `Decide` | enough has gathered | go on, do one thing, or lay a plan: knowing that a thing *wants* a plan is part of the answer |
| `Plan` | they want something and have no way to it | two to six steps, each tied to people, places and hours |
| `Step` | a plan has brought them somewhere | *first go there, then think* |
| `Answer`, `Voice` | somebody has spoken | what they say; and what somebody says who has no such mind, asked as *that* person and told nothing of the first one's thoughts |
| `Reply` | a letter of theirs has come to somebody who has no such mind | whether that one writes back, as themselves, and what they agree to |
| `Judge` | before what cannot be taken back | would they really? With what speaks against it (`weighty`) |
| `Lesson`, `Review` | something is over; the day is | what it has taught them; what it has come to, and tomorrow |
| `Muse`, `Dream` | nothing presses; they sleep | a doubt, a whim, sometimes something new to want |
| `Fold` | the stream is longer than it may be | what is about to be forgotten, in a few sentences |

So they judge themselves three times: before a deed (`second_thoughts`), while it is under way, by what comes of every step, and afterwards.

**What they remember.** Three depths. The *stream* (`Mind::lately`) is what is before them now. When it is longer than `STREAM` the older half is gathered into the *gist* and only then let go. And there is *the past*
(`Past`): everything that weighed anything, as sentences with a time, people, a place and a weight. `recall` brings back what fits: rare words in common, the same people, the same place, how much it mattered, how
lately; then not the same thing twice, and what hangs together with what has come. What is never needed fades (`forget`), and a day of small things becomes one (`gather`).

**What they are told** (`Stage::sheet`). Who they are as they would tell it, temperament, body and how clear their head is, home and money, people, what they want and owe, what pulls at them, what is round them, what comes back to
them, what has just happened. In that order of importance: with little room the last of it goes first, and the rules never. How much room there is comes from *context* in Settings, so a large model is told a great
deal more. A head full of fever, drink or fear is told less, and answers more wildly (`clarity`).

**What they can do.** Everything anybody with a model can ([the language model](language-model.md)) and `OWN` in `llm/agent/deeds.rs`: plans, promises, resolutions, second thoughts, buying over a counter, putting things up for sale, the net, clothes, eating, gestures. At most a dozen are handed to them at a time, those
that fit (`hand_them`), and one with which to ask for others. A call that is nearly right is set right (`mend`): another name for the tool, *12 coins* for 12, a first name for a person.

**Hiring, selling.** Somebody who cannot do a thing can have it done. `hire` puts it on the board, asks one person, or goes on the *net*, if they carry a handset, and `put_up_for_sale` sells a thing, a weapon, or an
android with its papers. Others read it (`readers`), think of what it is worth to them (`answers_to`), come, and pay; a real owner changes (`hands_it_over`), and both remember it. Whoever put it up hears of it by itself (`Thread`).

**What they want** has room for a handful of things at once (`OPEN`). Whatever is wanted least waits, and what has been put off comes to mind again after a few days, when there is room (`comes_to_mind`). Something to which no way
has been found after three questions waits as well, and what has been gone about in six ways for nothing is let rest (`has_turned_it_over`, `ANEW`).

**Letters** take as long as the post does. Whoever has a model for a mind reads all of what has come for them (`the_post_has_come`); somebody who has none may sit down and answer one of theirs (`writes_back`), and does what they have
promised in it.

**Talk** goes in turns (`Exchange`) and has an end. What somebody agrees to is not only said: *I will come tomorrow at nine* is read for what it is and stands among what they mean to do (`agrees_to`), and it is a promise both of them know of.

## A small model will do

Every question is about one thing, and shows the form of its answer. Whatever is certain is worked out here and only told. And an answer that is half an answer is worth something:

* calls are read in whatever way they were written out (`written` in `llm/calls.rs`): JSON, tags, a line of Python, `Action:`; a server that refuses tools has them described in words, and is not asked again with them (`in_words`);
* *I will go and ask Toma* with no call is taken at its word (`resolved_in`), and steps that stand in the text as a list are a plan (`lines`);
* the same deed twice in a row is not done twice (`AGAIN`), whoever says the same thing again has said goodbye (`alike`), and three questions about one step are enough (`ASKED`).

## Behind their eyes

`Stage::look_out_of` leaves the player's body where it stands: nobody sees it, nothing befalls it, it neither tires nor starves. From then on `ride_along` puts `You::pos` where *they* are, first thing in every step, and
everything that is only there for whoever looks at it goes by that: the ground that is loaded, whoever is on the stage, animals, lamps. If they are out of anybody's sight, on the road, in a cart, in the works, it is where the
diary has them, and they get a body as soon as there is ground under it. `Sight` says what those eyes are doing: open, shut, dark (switched off), in a bag, away, dead.

The picture is taken from the head that is drawn (`Cast::eyes`), in the very pose it has in that picture; their own head is not drawn, and their shadow has one. A world that is saved meanwhile has the player standing where they
stood. If they die one is told of what, and stays until one goes. `back_to_oneself` undoes all of it.

L (`mind` in `godot/scripts/prefs.gd`) opens the glass. What stands on it comes from `host_now`, `host_sheet`, `host_lines` and `host_thoughts` in the bridge, a few times a second and only if the simulation is not busy. Somebody who has
no model for a mind can be looked out of as well: what is said round them is written down for as long as that lasts, and kept only if they are switched on.

## Their folders

`agent_npcs`, beside the worlds, has a folder for everybody who has ever had it on. `config.json` may be changed by hand while the game is not running (how readily they think, whether their thoughts wander, something more about
themselves, another model). What else is in there, and how it keeps step with the world: [saves](../SAVES.md).

## Adding to it

1. **Something that reaches them:** if it is in their journal or memory already, nothing. Otherwise a `Stroke` in `strokes`, or `words_pass` for whatever is said, with how much it weighs.
2. **Something they can do:** a `Tool` in `OWN`, its arm in `own_deed` that says in a sentence what came of it, when it is worth handing to them in `toolbox`; and in `weighty`, if there is no taking it back.
3. **Something they are told:** a piece in `sheet`, with how soon it can be done without.
4. **Something they are asked:** an `Ask`, when in `next_ask`, how it is put in `question`, what is done with the answer in `answered`, what happens if there is none in `no_answer`. Show the form of the answer in the question.
5. **Something on the glass:** a line in `host_now` or `host_sheet` in `rust/crates/bloom_godot/src/agents.rs`, and where it is painted in `godot/scripts/ui/eyes.gd`.

## Do not

* ask because so much time has gone by. Ask because there is something to think about; `Muse` is for the rest.
* tell them what they could not know, or let a tool do what a person could not. *The world has the last word.*
* wait for an answer, anywhere. Whatever hangs on one has a line in `no_answer`.
* change how long an errand goes on without `Society::expect`: nobody would ask them what they do next.
* put anything but `You` in the place of the player's body while somebody is looked out of: use `looked_at` for "is anybody watching", and `You::here` for "is the player there".

## Tests

```bash
cd rust && cargo test -p bloom_core -- llm:: life::host life::adverts
python3 ../tools/stand_in.py --port 5080 --mode weak &
godot --headless --path ../godot -- play drill=minds,eyes seed=5 mind=http://127.0.0.1:5080/v1
```

The first run against something that answers, in the test itself (`llm/agent/tests.rs`: from a wish to a promise, twice looked at, a letter and an answer, a folder that is read again); the drill presses the keys. `--mode weak` answers as badly as a small model does, `--mode toolless` refuses tools, and without `mind=` nobody answers at all: it has
to come out the same every time. `drill=minds_album`, in a window, takes pictures of it. No real model has been tried by any of this.
