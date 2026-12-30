# The five that work on what she was

**Code:** `rust/crates/bloom_mill/src/station/husk.rs`, `rust/crates/bloom_mill/src/station/last.rs`,
`rust/crates/bloom_mill/src/station/rasp.rs`, `rust/crates/bloom_mill/src/station/harp.rs`,
`rust/crates/bloom_mill/src/station/saddler.rs`: what each of them is made of, and what it does by itself. What it does with somebody
stands beside it (`rust/crates/bloom_mill/src/station/husk_score.rs` and its fellows), and what is said there
(`rust/crates/bloom_mill/src/station/husk_lines.rs`).
**Seen without the game:** `mill one husk out.png option=all`, `mill one last out.png option=flank`; see [machines that move](machines-that-move.md#looking-at-them).

## The idea

At [the table for two](table-for-two.md) she sits in a cup and looks at what she was. The machines round that table teach it things. These five do
not teach it anything: they take it for material. One draws the plates off it, one beats them into another shape, one files, one strings, one
sews; and since she is awake, and can move what sits there, each of them asks her something meanwhile, politely, about herself. Where has it been
mended? Which door was that? Say when. Is that high enough for you?

What makes them horrible is that all of it is good work.

## Who they are

| | who it is | what it does | what it asks |
|---|---|---|---|
| `husk` | a heron: one leg in a tray of oil, and one drawn up; two blades as long as an arm for a bill, two black umbrellas for wings | draws whatever is plate off somebody, whole: a back, shins, forearms, shoulders, a spine; holds it against a lamp, and shows it to her | nothing. It puts its head on one side |
| `last` | a cobbler with a broad back, bent over a potter's wheel with six lasts on it; under his breast two rows of eleven hammers. One hammer is a soup spoon | makes a back, a flank, a roof or a helm out of a back, blow by blow | where it has been mended |
| `rasp` | a cricket on a bench. Its hind legs are files, its wing cases two boards with three hundred and twenty locks | files keys, triggers, edges, points; what is being filed stands on a lit pane as a shadow, tooth by tooth | which door that was |
| `harp` | a harp: a post of vertebrae, a neck with a hundred pegs, a small head with a ring in its bill, and in the crook of its arm a drum with a lamp in it | draws a wire out of her and strings wheels with it, thirty-six spokes to a wheel, each at a pitch of its own; and bones on a cord | when it is in tune |
| `saddler` | a mantis over a wooden horse. The horse has one real shoe | sews saddles, straps, nets, bags; and out of the coat that somebody had on an hour ago the roof of an umbrella | whether that is high enough |

## How it works

### A plate that comes off whole

`rust/crates/bloom_mill/src/peel.rs`. A `Plate` is a piece of somebody's shell: which part of them it is on, from how high to how high it goes and which half of
that (`band`, `half`), and how it stands on them (`stands`). It is said there once for every model there is, so whoever has a body made of corners can cut it out of that body by the
same numbers: the piece keeps its paint, its dents and its holes, and what is left has a place where one sees ribs of iron (`under`).

A score says `Score::plate`: from then on that plate is a thing like any other, only that it is still on them. `Score::peels` takes it off
(`Deed::Peel`), and it can be carried, laid down and held against a lamp. Whoever has something on keeps it on: nobody is undressed for it, and what is
taken comes up out of the collar behind, as a letter comes out of an envelope. It is only ever done to a trunk that has no head on, from behind.

### Colours that are somebody's

A machine is painted once for everybody who comes through it. So that what lies on it is *hers*, a part of a machine can say which of her colours it has
(`Bench::hers`, `kit::Hers`: her shell, its second colour, its edges, her hair, the two colours of her coat, what looks out of her eyes). It is painted pale, and whoever draws it lays the
colour over that; its corners are marked with `rig::HERS`, and `Rig::hers` says which part has which. The reel of cord behind the saddler's head has the colour of the hair of whoever is there.

### Eight notes that are hers

Everybody has eight notes of their own (`eight` in `rust/crates/bloom_core/src/sound/great/tunes.rs`, out of their number), and whatever is made of them goes on having them. The game says them with the job (`Job::tune`): the
cricket's file climbs to one of them, and when both wheels are spun for the first time one hears them, all but the last. That one is given out with the thing. Where nobody has said them the dice take others.

### In step

A great house strikes every 1.165 seconds, and a score is written in beats (see [the table](table-for-two.md#in-time)). Whatever strikes hard here strikes on a beat or half of one; whatever is done again and
again by hand (a stitch, a stroke, a small hammer) keeps a time of its own, thrown once for every job (`rhythm` in `rust/crates/bloom_mill/src/phrases.rs`), so that no two jobs sound alike. The harp is left the beats 9 to 27 and 31 to 49, and is
the only thing one hears in them. The second for which one stands there is the twenty-seventh beat: the plate gives, the edge cuts, the wheel stands true.

### What goes wrong

Each has a slip of its own, thrown for every job, besides what may go wrong at any table: one of four catches wants to be asked twice; a hammer stays on the hot plate; a file bites; a string gives way
and is strung again; a thread breaks. Sometimes a plate splits (`Deed::Wrong` 1), and the rest is done with a plain one off the shelf. She is told so.

## Another plate, or another thing that is made of somebody

1. A new plate: a line in each `match` of `Plate`, with numbers measured on somebody of 1.65 m. `ALL` grows at its end.
2. Let the machine carry it with the phrases (`takes_as_it_is`, `carries`, `lays`): then hand and plate cannot come apart. What becomes of it is what the thing on the cloth looks like at its next stop (`Deed::Serve`), so the machine's own parts vanish as that is said.
3. A part of the machine that is to have her colour: paint it pale, and `Bench::hers`. What is not to have it goes on a part of its own.
4. `mill check husk`, `mill check husk who=6`, and then look at it: somebody large, somebody with one arm, the black house.

## Do not

* Do not take a plate off whoever has their head on, or from in front; and leave whatever they are wearing as it was.
* Do not let anything be worked at her face, or in her lap. All of it is done to what sits opposite, or on a bench.
* Do not bend a plate into a new shape between two pictures. Every field of it has a hinge, and goes at its own blow (`last::field`); that one can follow it is the point.

## Tests

`cargo test --profile quick -p bloom_mill -- husk table`: a plate comes off once, and only where there is one; whatever is served has been finished before that; none of the five is heavier than a great house can carry; people of every temper have
something of their own to say; and all that is asked of any machine that has the table in it.
`cargo test --profile quick -p bloom_mill -- --ignored nothing_is_wrong_at_any_of_the_five` looks at everybody there might be at every moment, and takes some minutes.
