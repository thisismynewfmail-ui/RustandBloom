# The language model

**Code:** `llm/wire.rs` (talking to the server), `llm/brain.rs` (what is asked, and what is done with it),
`llm/calls.rs` (what a model has written out instead of calling for it), `llm/prompt.rs` (what somebody is told), `llm/tools.rs` (what they can do), `llm/iron.rs` (both of these, where weapons
are concerned), `llm/clockwork.rs` (both, for [those who were made](androids-talking.md)), `llm/theirs.rs` (what one that was born can do about one of those: [on whose say-so](androids-and-people.md)), `llm/counsel.rs` with `life/advice.rs` (asked before something is decided), `llm/quill.rs` (what is written),
`llm/signs.rs` (what stands over a door), `llm/lore.rs` (the past), `llm/mod.rs`.
**Seen in the game:** Settings, *Language model*; F7 shows what was asked and answered, and how far it moved anybody.

## The idea

Everything works without one. With one:

* **It speaks for people** (`on`): conversations, chatter in earshot, thoughts that are read. The game
  has already decided; the model finds the words.
* **It writes for them**: letters, books, bills, notebooks, from a draft that is already right ([whatever is written](written-things.md)).
* **It is asked before things are decided** (`counsel`): before a council builds, a place sends people out, an explorer goes on, a village is named.
* **It is somebody's whole mind** (*True LLM Mode*, F6): for one person at a time, whoever that is, and whether or not it speaks for everybody else. That has [a page of its own](true-minds.md).
* **It writes the lore** while the world is made ([what is remembered](lore.md)).

Nobody waits. A question goes out on a thread, life goes on, and the answer is used when it comes (`digest`, `hear_mind`);
if it does not come, they say what they would have said, and do what they would have done. What still waits its turn when the
model is switched off has not been asked, and can be another time (`Brain::set`).

## What they are told

`prompt::who` (who they are) + `here` (what is round them, which street it is, and `straits`: whether they think they are held, a collar, too many
people, something they must report, places they know) + `known` (what anybody knows who lives there: what they have on, their family and where it is, what is going up and why, who is
away and what has been brought home, which feast is coming, prices, news, a letter in their pocket, a few of the things that are told of the place) + `recall` (the memories that bear on this) + `rules`. For a
conversation, also how they feel about the player, what the player looks like, and the end of the page kept with them. Whoever has one of [those who were made](androids-and-people.md) before them, at home or on their mind is told that as well, and nobody else is (`between`,
`household` and `in_hand` in `llm/clockwork.rs`). All of it is what *that person*
could know. The same signs that drive them without a model are in it, in the same words.

It comes in pieces (`Brief`), each with how soon it can be done without: 0 never, 6 first. `fit` leaves out whole pieces until the rest has room, so that somebody with a small
head forgets what bread costs before they forget who they are, and never the rules. How much room there is, is counted (`room`): the setting *context*, less the answer, less the
tools (`Tool::size`), which are cut down as well when there is little (`handy`).

Weapons are told only while they matter: who has what in their hand and whether it is pointed at them, as *they* would
call it; a dead arm, ringing ears; what they have not got over, with what, where and by whom (`beset`); and for those who
carry one, what they can do with it (`schooled`). The tool `weapon` draws, puts away, drops, points, hands over or gives
back, for grown people with a hand that will close.

## Being asked first

`Society::advised` puts a `Question` (`Matter`): everything that speaks for each way there is out of something, and how each stands on the scale without advice. The first time it says *wait*;
the council goes home and sleeps on it. `counsel` sends it; the answer is one lean for each way (`weigh`), read in whatever shape it comes (`leanings`). It is laid on the scale with the rest, never
more than `MOST`, and the scale decides. After an hour at the latest (an explorer has the night) it is decided without. F7 lists what was asked, what was said, how far each way was moved, and what was done
(`Verdict`).

| Asked | When | Where |
|---|---|---|
| what to build | when a council wants something | `deliberate` in `life/council.rs` |
| whom to call on, trade with or fall upon; what to fetch; or nothing | when something has been found | `ventures` in `life/trek.rs` |
| on, or home | by the fire | `sleep_on_it`, heard in `onward` |
| what the new village is called | on the way there | `think_of_a_name` in `life/settle.rs` |
| what to do about it | when somebody has been insulted or caught | `slighted`; for the rest of the day `bend` leans on their goals |

Only places near the player are asked, a few at a time, and never while hours are being skipped.

## Adding to it

* **A tool:** a line in `tools!` (name, what it is for, arguments), an arm in `act_on` that does it through the same functions
  everybody else uses and says in a sentence what came of it, when it is offered in `kit`, and its place in `SPARE` if it is one of those one keeps longest.
* **Something to know:** `Brief::say` in `who`, `here` or `known`, with how soon it can be done without.
* **Something to be asked first:** a `Matter`, a `Question` where it is decided, and what is done with the leanings. Give `advised` how many hours it can wait, and go on as before if it says `None`.
* **Something to be asked otherwise:** an `Aim`, who asks it, and an arm in `digest`. The player's own questions go to the front of the
  queue; everything else waits its turn.
* **Another server's way of describing itself:** `inspect` in `llm/wire.rs`.

## Do not

* let a tool do what a person could not. *The world has the last word.*
* let an answer decide anything by itself. It leans.
* send anything about the real player: what goes to the server is the character and the world.
* ask in the middle of a step. `ponder` sends; nothing else does.

## Without a model to hand

`tools/stand_in.py` answers in the right form and says nothing clever: `good`, or in one of its moods (`weak`, `toolless`, `malformed`, `wrong`, `refuse`, `slow`, `mute`, `cut`, `long`).

```bash
python3 tools/stand_in.py --port 5080 --mode good &
godot --headless --path godot -- play drill=papers mind=http://127.0.0.1:5080/v1 seed=5
godot --headless --path godot -- title drill mind=http://127.0.0.1:5080/v1 mood=good
```

The second goes in at the front door, presses *Language model writes the lore* and sees what comes of it; `mood=` says which mood to expect.

## Tests

`cargo test -p bloom_core llm:: life::advice` runs against a stand-in server in the test. No real model is needed, and none has been
tried by the tests.
