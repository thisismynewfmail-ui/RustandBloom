# What is remembered

**Code:** `civ/annals.rs` (`reckon`, `Lore`), `civ/telling.rs` (the words for it), `civ/creed.rs` (what each people holds), `civ/phrase.rs` (one line
told many ways), `llm/lore.rs` (the same, told by a language model).
**Seen in the game:** the map, on the right of a place that has been pointed at; *Is there a story to it?* and *How do you get on with the places round
about?*; books, gravestones, inscriptions, statues, tapestries; what explorers write down in a ruin.

## The idea

First the six centuries are reckoned (`civ/history.rs`): who settled where, who fell out with whom, which towns fell silent. That is
a list of events, and nobody lives in a list. So the annals go over it once more and ask what is left of all that: the first house and
what is still wrong with it, the bell that was lent and not given back, whom they would hang again. A famine leaves a debt, a wedding
leaves a cup. Everything is tied to a place by name, and most of it to two.

## What there is

| | What | How many |
|---|---|---|
| `People` | how a people says it came here, what it holds, what one does not do, sayings, what is done on certain days, and what is handed down about [those who were made](androids-and-people.md) (`built`) | one to a people |
| founding | how a place began, and what can still be seen of it | every place |
| `Bond` | kinship, grudge, treaty, trade or debt between two places, since when, and how much it moves them (`lean`) | one to four to a place |
| `Soul` | somebody a place still speaks of: a hero, a maker, a saint, a fool, or somebody it hanged | by size |
| legend | what is only said after supper | most places |
| `Secret` | what became of a town that fell silent, where something of it still lies, **and the clue in another town that gives it away** | most ruins |
| tales, and why a quarter is called that | for books and for walls | |

`reckon` only fills in what is missing. It can be run again on an old world (`save.rs` does, on opening one) and on one that a
storyteller has been over, and it changes nothing that is there already.

## What it is used for

* `Society::between`, how two places stand with one another, has `lean` in it: old debts decide who is called upon.
* `life/talk.rs` (`Ask::Past`, `Ask::Neighbours`, `Ask::Rumour`), and what people say over a fence (`past` in `life/patter.rs`).
* `life/pen.rs`: books, stones, inscriptions; clues lie where they are said to lie, on what they are said to be on.
* `life/papers.rs`: in a ruin, somebody's last word on a wall, and a box that nobody came back for.
* `llm/prompt.rs` (`known`): each person knows a few of the things that are told of their place, and not the same ones as their neighbour.

## With a language model

*Language model writes the lore* in the New World panel. `weave` gives each people its own record and asks it to go on from there, by calling
tools: `tell_founding`, `add_bond`, `add_person`, `add_secret` and the rest. Every call is held against the reckoning (`Ground`): the place
has to exist, the year has to come after its founding, a bond has to name both ends, a clue has to name its ruin. What does not fit is sent back with
the reason. What fits takes the place of what the grammar had said. A model that cannot call tools may answer with one object (`PLAIN`).

Nothing waits for ever. There is a most for the whole of it (`Errand`), and three ways out: *Go on without the model* keeps what has been told by then,
*Leave off* goes back to the menu, and a server that is slow, refuses, breaks off or talks nonsense costs one line of explanation
(`Woven::slip`). The world is made whatever comes of it.

## Adding to it

* **A line:** to a list in `civ/telling.rs`. `[a|b]` is a choice, `{here}` a name; the test says which names there are by failing.
* **Another people:** a `Creed` in `civ/creed.rs`.
* **Another kind of thing to be told:** a field of `Lore` with `#[serde(default)]`, a part of `reckon` that fills it if it is missing, a tool in `llm/lore.rs`
  with its check, and somewhere it is used. Without the last nobody will ever see it.

## Do not

* tell of something the reckoning does not have. If a war is to be remembered, there has to have been one.
* let `reckon` draw from the stream the chronicle draws from, or every world changes.

## Tests

`cargo test -p bloom_core civ::annals civ::phrase llm::lore`: every line is whole, every place has a beginning and neighbours, no two are told in the same
words, a clue names what it is a clue to; and a world is made whether the server is good, slow, silent, cut off or mad.
In the game: `drill` from the front door, see [the language model](language-model.md).
