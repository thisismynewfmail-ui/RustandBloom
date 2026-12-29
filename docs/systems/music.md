# The music of the great works

**Code:** `sound/great.rs` and the files in `sound/great/`; the clock, `rust/crates/bloom_mill/src/pulse.rs`; as pictures, numbers and files,
`rust/crates/bloom_core/examples/band/main.rs`.
**Seen in the game:** it is heard, wherever a great works is near.

## The idea

A great works is one machine with one clock, and the people in it hang in time. So the music is not laid over the house: it is what the house plays. It has no files. A band of ten voices plays
while one listens, a quarter of a bar at a time, out of a score that is written a phrase at a time, and it is told what is going on: which hall one is in, what comes down when, who hangs near, who is
after one. A press falls, and the drum falls with it. Somebody is hurt, and one voice of the choir is missing.

All of it is made of one tune. It hangs down from its fifth like the left pan of the scales, climbs up again to the seventh, and stays there: the seventh is what the iron of every works rings in, half
a note under what the current hums in, and nobody leads it home. That is the house. Turned over, it climbs like the right pan and does come home: that is whatever is made there. In three to the beat instead
of two its first notes are what those sing who hang there, and everybody in town knows it, for everybody has been sung to sleep with it. Whoever gets out hears the last note.

## The clock

One beat is 1.165 seconds as long as nobody has been at the wheel (`Pulse`). Everything larger is so many beats:

| | beats | what goes by it | what one hears |
|---|---:|---|---|
| a bar | 2 | one swing of whoever hangs there | four quarters |
| a phrase | 16 | points change, the beam nods | a page of the score, 18.6 s |
| a stroke | 128 | both walls move | eight phrases: the walls, settling, two of work, the blow, the verse, one of work, gathering |
| a tap | 512 | the furnace is tapped | hooters, and steam |

With the first phrase of a stroke the walls move: eight beats out to the edge, four in which they hang there and nothing is done, two in which they fall, a knock, and a beat of nothing. In the middle of
it, on beat 64, the heads come off; there is one blow, the choir breaks off, and the whole house sinks by a semitone, from what hums to what rings. It climbs back with the next stroke. That happens wherever
one stands: whoever is not in the hall hears it through the wall.

## The files

| File | What is in it |
|---|---|
| `sound/great.rs` | `Band`, who plays; `Mood`, what it is told; `Levels`, how loud each of its ten voices is; `Has`, what is heard once |
| `sound/great/tunes.rs` | the tunes, the chords, the short way in which they are written, and the eight notes that everybody has of their own (`eight`) |
| `sound/great/page.rs` | the words in which a phrase is written: `sings`, `spun`, `lays`, `rolls`, `beats`, `walks`, `one` |
| `sound/great/halls.rs` | how a stroke goes (`plays`), what every hall may play (`SHARED`), what is heard everywhere, being looked for, being hunted, and how loud things are (`mix`) |
| `sound/great/left.rs` | the great hall, the wheels, the left wall storey by storey, the floor, the fires, the middle |
| `sound/great/shops.rs` | the right wall: the seven workshops, the Proving Floor, Pickup |
| `sound/great/street.rs` | the street, the page before the game, the counter, the row behind it, the ring under the square, the control room, the lift, what lies below and behind |
| `sound/great/hands.rs` | the instruments: fifty of them, built out of what there is in such a house |
| `sound/great/strands.rs` | what they are made of: things struck, held, plucked, beaten, rubbed, and air |
| `sound/great/choir.rs` | whoever hangs there and sings. There is no other choir |
| `sound/great/place.rs` | which hall one is in |
| `sound/great/keeps.rs` | how what is made ahead comes on the beat, though house and sound card have clocks of their own |
| `sound/great/tests.rs` | what has to hold, whoever writes for it next |
| `rust/crates/bloom_core/examples/band/ear.rs` | an ear for whoever cannot listen: how loud, how rough, how full, what is on the beat, and all of it as a picture |

## What each hall is to do to whoever hears it

It stands over every one of them in the score. In short:

| Hall | Who plays in Meridian; in Kurogane | What is done to the music there |
|---|---|---|
| the street | hooters of steam; a shell of iron | the tune so slow that nobody knows it for one; first through the ground, then the chimneys, then voices |
| the counter | a comb that lacks a tooth, a harmonium; one wire, a clapper | a waltz that sinks by a step every four bars, and never has its leading note |
| the row | plucked strings, small change | quick fingers; one takes it, the other has it already |
| under the square | soft pipes; glass | the verse, from everybody; the waltz through a grating |
| the great hall | brass and pipes; shells and flutes | pieces of the tune from different ends of it |
| the wheels | chimes and forks; rims and glass | four against three |
| coat and shoes | harmonium, a machine for writing | what a nurse used to hum, and at the end of each line a stamp |
| limbs | bones | a figure of four notes loses one after the other |
| necks | one bow; a flute | a verse whose last word is not said |
| veins | glass | drops that come more and more slowly |
| lights | tuning forks | a chord goes out, note by note |
| wires | a hurdy-gurdy that rattles | it winds, and runs out |
| the floor | boilers and brass; iron skins and shells | the tune is pressed until it is one note |
| the fires | the same, in bare fifths | a chant; and when the ladle goes over, the sun |
| the Knife Edge | two that play the same, one of them turned over | they change places |
| the copyist | two musical boxes | a hair apart, then together |
| the Kennels | tongues of brass and four feet | the fourth foot learns to walk |
| the Plate Room | small hammers, rain on iron | two players at one piano |
| the Parlour | a piano nobody has tuned | with a great deal of feeling |
| the Mews | a harp of spokes, a freewheel | it canters |
| the Proof House | next to nothing | ten clicks, and one waits for the eleventh |
| the Lamp Room | glass that is stroked | eleven steps down, and at the sixth the key changes |
| the Glovers | two hands | what the one plays the other plays turned over |
| the Proving Floor | a barrel organ | a polka that stops, to hear whether somebody has fallen |
| Pickup | a comb, and voices behind little doors | the last note is not there |
| the control room | the tune as large as a watch | in canon with itself, and very pleased |
| the lift | out of a loudspeaker | the tune as one has it played to one when one buys gloves |
| below, behind | bows, water, a belt | whole tones that never arrive; one is to walk faster |

## Nothing is heard twice

A phrase is worked out from four numbers (which house, which day, which phrase it is, which hall), so it is the same whenever somebody asks for it, and nothing about it has to be saved. No two are alike,
for three reasons. The scenes of a hall, and those that every hall has, go by turns, each once until all have been there, and then in another order. In between somebody makes something up: `spun` makes a
tune out of one small idea on the bones of one of the great ones. And whatever is written is played a little differently each time (`varied`): a note is left out, another is said twice, somebody goes along.
Where a scene lives by being exact (`exactly`) it throws its own dice instead.

## Adding to it

**A scene for a hall.** A function in the hall's file that is given a `Page` and the hall's `Own`; its name goes into `scenes`. Begin with `stands_on` and eight bars of chords. Say above it what it is
to do to whoever hears it, and look afterwards whether it does.

**A hall.** A name in `Hall`, an `Own` with its hands, its figure, its rhythms and its scenes, a line in `write`, one in `mix`, one in `choir`, and where it is in `sound/great/place.rs`.

**An instrument.** A name in `Hand`, an arm in `strands`, how loud it is in `LEVELS` (`band hands <folder>` makes one file for each, to measure), and in `home` whose voice it belongs to.

**Something that is heard once.** A name in `Has`, an arm in `happens`.

**To look at what one has written:**

```
cd rust
cargo run --profile quick -p bloom_core --example band -- sheet out.png hall=fires phrases=8
cargo run --profile quick -p bloom_core --example band -- all <folder> house=1 halls=limbs,necks
cargo run --profile quick -p bloom_core --example band -- play out.wav hall=nave hangs=6
```

The picture shows how high and how loud everything is over time, each of the ten voices by itself, what stands on the page, how rough it is, whether what is struck falls on the beat, and which bars are like which.
The numbers beside it say how loud it is as one hears it (it is meant to be about -20 where it is quiet), and whether anything is over the edge.

## Do not

* **Do not write for the choir.** Whoever sings there hangs there. If nobody hangs near, nobody sings.
* **Do not play louder than the machines.** The band is heard round them. `mix` lets it step back beside anything that works.
* **Do not lead the seventh home**, except for whoever gets out.
* **Do not remember anything in a page.** It has to be the same when it is asked for again: throw the dice of the page (`p.r`), and no others.
* **Do not fill it.** Every hall has phrases with hardly anything in them, and they are the loudest.

## Tests

`cargo test -p bloom_core -- sound::great`

They say that every phrase of twenty minutes in every hall can be played; that within an hour nothing is played twice; that every note ends; that there is no seam where one half of a beat is joined to the next;
that it is never too loud and never dead; that nobody sings who does not hang there; that a hunt is heard with the next beat, a new hall with the next bar, and a blow when it falls; and that all of it goes by
the clock of the house, whatever somebody does at the wheel.
