# The language model

**Code:** `llm/wire.rs` (talking to the server), `llm/brain.rs` (what is asked, and what is done with it),
`llm/prompt.rs` (what somebody is told), `llm/tools.rs` (what they can do), `llm/iron.rs` (both of these, where weapons
are concerned), `llm/lore.rs` (the past), `llm/mod.rs`.
**Seen in the game:** Settings, *Language model*; F7 shows what was asked and answered.

## The idea

Everything works without one. With one:

* **It speaks for people** (`on`): conversations, chatter in earshot, books and letters, thoughts that are read. The game
  has already decided; the model finds the words.
* **It decides for them** (`whole`, *True LLM Mode*): they think when something happens and when they have been left alone,
  and act by calling tools.
* **It writes the lore**: what each people believes about its six centuries, checked against what happened.

Nobody waits. A question goes out on a thread, life goes on, and the answer is used when it comes (`digest`, `hear_mind`);
if it does not come, they say what they would have said.

## What they are told

`card` (who they are) + `scene` (what is round them, and `straits`: whether they think they are held, a collar, too many
people, something they must report, places they know) + `recall` (the memories that bear on this) + `rules`. For a
conversation, also how they feel about the player and the end of the page kept with them. All of it is what *that person*
could know. The same signs that drive them without a model are in it, in the same words.

Weapons are told only while they matter: who has what in their hand and whether it is pointed at them, as *they* would
call it; a dead arm, ringing ears; what they have not got over, with what, where and by whom (`beset`); and for those who
carry one, what they can do with it (`schooled`). The tool `weapon` draws, puts away, drops, points, hands over or gives
back, for grown people with a hand that will close.

## Adding to it

* **A tool:** a line in `tools!` (name, what it is for, arguments), an arm in `act_on` that does it through the same functions
  everybody else uses and says in a sentence what came of it, and when it is offered in `kit`.
* **Something to know:** a sentence in `card`, `scene` or `straits`.
* **Something to be asked:** an `Aim`, who asks it, and an arm in `digest`. The player's own questions go to the front of the
  queue; everything else waits its turn.
* **Another server's way of describing itself:** `inspect` in `llm/wire.rs`.

## Do not

* let a tool do what a person could not. *The world has the last word.*
* send anything about the real player: what goes to the server is the character and the world.
* ask in the middle of a step. `ponder` sends; nothing else does.

## Tests

`cargo test -p bloom_core llm::` runs against a stand-in server in the test. No real model is needed, and none has been
tried by the tests.
