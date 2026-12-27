# What people remember of one another, and how it gets about

**Code:** `Memory`, `Tie`, `Note` and `Deed` in `life/person.rs`; gossip and news in `life/society.rs` (`gossip`,
`hear`, `deed`, `tell`); what a model writes down, `llm/brain.rs` and `llm/prompt.rs` (`recall`).
**Seen in the game:** F2, pages *Memory*, *Ties*, *Journal*; K for what they say of you.

## Four kinds

| | Holds | Fades |
|---|---|---|
| `Tie` | how they stand toward one person: like, trust, love, fear, known | slowly |
| `Memory` | a `Deed`: who did it to whom, when, how it felt, how sure they are, who told them | by `vivid`; 48 at most, the palest goes first |
| `Note` | a line in their journal, in words, with a weight | by `keep`; 420 at most |
| `Said` | what has passed between them and the player | the last 240 lines: [talking](talking.md) |

Where things and people are is a fifth: [memory of places](memory-of-places.md).

## How a story travels

`deed(act, by, to, ..)` puts it in the heads of those it happened to and those who were there. When two people talk,
`gossip` passes on the most vivid thing the other has not heard, a little less sure each time; `hear` makes them think
better or worse of whoever is in it, by how much they trust the teller. What weighs enough becomes the town's news, goes
in a book, and in time is lore. A murder nobody saw is known to one person. The player hears the news of the town they are
standing in, one thing at a time: [tidings](tidings.md).

`tell` puts a memory into a sentence. `tell_as` puts it into the mouth of one of them: who was there says *me*, and
what it was done with (the `note` of a deed with a weapon is the kind of weapon) is what *they* would call it, *one of those
cattle prods* if they never saw a baton. The watch is told in the same words (`report_line`).

## What it changes

Everything that asks how somebody feels about somebody: prices, who sits with whom, who is let in, whether they
help, testify, follow, fall in love; and through `mood`, what they do next.

## Adding to it

* **A deed:** a variant of `Deed` (it is saved by name), its `weigh` and `verb`. Use the `note` field for
  anything particular ("a knife").
* **Something a tie should hold:** a field of `Tie` with a default. Let `Society::meet` move it, and say it in
  `llm/prompt.rs` (`feeling`).
* **Something only a model would know what to do with:** `person.note(now, "in words", weight, vec![who])`.

## Do not

* add to somebody's memory what they did not see or hear. Give `deed` or `wrong` the people who were there.
* keep an `Id` anywhere new without passing it through `re` in `life/estate.rs`.

## Tests

`cargo test -p bloom_core -- life::society life::talk`.
