# The music of the great works

**Code:** `sound/great.rs` and the files in `sound/great/`; the clock, `rust/crates/bloom_mill/src/pulse.rs`; in the game, `bloom_godot/src/mill_band.rs` and `godot/scripts/works_band.gd`; as pictures,
numbers and files, `rust/crates/bloom_core/examples/band/main.rs`.
**Seen in the game:** it is heard, wherever a great works is near; with `band=1` on the command line in the works of any town, and before the game.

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
| `sound/great/tunes.rs` | the tunes, the chords, the short way in which they are written, the verses that are said there with what a mouth does on every note of them (`VERSES`), and the eight notes that everybody has of their own (`eight`) |
| `sound/great/page.rs` | the words in which a phrase is written: `sings`, `spun`, `lays`, `rolls`, `beats`, `walks`, `one` |
| `sound/great/halls.rs` | how a stroke goes (`plays`), what every hall may play (`SHARED`), what is heard everywhere, being looked for, being hunted, and how loud things are (`mix`) |
| `sound/great/left.rs` | the great hall, the wheels, the left wall storey by storey, the floor, the fires, the middle |
| `sound/great/shops.rs` | the right wall: the seven workshops, the Proving Floor, Pickup |
| `sound/great/street.rs` | the street, the page before the game, the counter, the row behind it, the ring under the square, the control room, the lift, what lies below and behind |
| `sound/great/hands.rs` | the instruments: fifty of them, built out of what there is in such a house |
| `sound/great/strands.rs` | what they are made of: things struck, held, plucked, beaten, rubbed, and air |
| `sound/great/choir.rs` | whoever hangs there and sings. There is no other choir |
| `sound/great/tuned.rs` | what the band does not play and what goes with it: whatever is struck is brought into its chord (`rings`, `into`), and whatever is made out of somebody has their eight notes (`carried`) |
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

## In the game

`MillBand` in `bloom_godot/src/mill_band.rs` tells the band twice in every beat how things stand (`band_stands`): where one is, how much of the house runs, what is at work beside one and what comes down there within three
seconds, who hangs within thirty-four metres and how each of them speaks, whether anybody looks for one or is after one, whether somebody one has brought there oneself is on the Line. The band plays on a thread of its own,
three quarters of a second ahead. What it has played goes on to fourteen tapes, ten for its voices and four for those who sing nearest, and `godot/scripts/works_band.gd` has a player for each. All of them begin at the same moment and
are filled at the same moment; how loud each is is said anew in every picture, so one hears a change of mind at once, though the notes were made a moment ago.

The sound card and the house have clocks that do not agree. `sound/great/keeps.rs` makes every half beat a hair longer or shorter, so that the drum falls with the press; if the two have come apart (somebody has slept) it breaks off and
comes in with the next bar. When the world stands still because a window is open, the music stands still with it, in the middle of a note.

Whoever knows of something that has to be heard once says so: `mill_band::says(Has::Bought)` in Rust, `ears.band.hears("fetched", who)` in a script. Everything belongs to the slider for music. Where the band
plays nobody else does: not the people's tunes (`godot/scripts/sounds.gd`), and not the great heart, the hum and the choir that the works of a town have as noises (`godot/scripts/mill_noise.gd`).

Which clock a house goes by is asked in one place (`clock_of` in `mill_band.rs`). If somebody has seen to it that the walls of a great one do not go (`Mood::walls`), there is a hole in the piece where they would be heard.

In the works of a town no walls move. There the band plays the same halls by the machine one stands beside (`beside` in `sound/great/place.rs`), without the stroke, and the house stays in its key (`Band::of_a_town`).

`band=drill` walks through a works by itself (through a great one, where there is one) and says in every place which voices sound there, how loud, and how far beside the beat (`godot/scripts/drill_band.gd`):

```
godot --headless --path godot -- play band=drill seed=5 culture=2 hour=14
godot --headless --path godot -- title band=drill tape=/tmp/out.wav
```

The second is the page before the game: for that nobody has to open a world. What is on the tape can be looked at as everything else can: `band hear /tmp/out.wav out.png`.

## Who sings, and what

Nobody sings but those who hang there. Each of them holds a note of the chord that stands, as high as they speak, for as long as their breath lasts; whoever goes past nearest has the tune. Whoever is hurt stops in the middle of it, and the
note of somebody who has ended is not taken by anybody for eight bars.

There are verses that are said there (`"sing"` in `life/mill/words.rs`). While the band plays they are not said but sung: `mill_band::sings` knows the words, and the choir begins with the next bar, with a mouth that does what every syllable
wants (`Verse::mouth`: what it begins with, and what it opens to). With the second line the next one along the rail comes in, a third below, or an octave away if their voice lies there. One of them is not from there: *Oh, the big wheel turns*
is the house's own tune, sung by somebody who has not given up, and it is the only place in the score where somebody leads it home without getting out.

To add a verse: its words in `life/mill/words.rs`, a tune with a note for every syllable, and a line in `VERSES`. The test counts them.

## What goes with it

**One's own heart.** Whoever is looked for hears a second heart beside the great one, quicker, as much as they are afraid. When nobody looks any more the two of them come together within a minute, until there is only one (`Own` in `sound/great.rs`).

**Whatever is struck.** A hook that falls into its eye, a bell, a plate: while the band plays, whatever rings is played a little faster or slower, by a semitone at the most, so that it lies in the chord that stands (`MillBand::tuned`; the players are in
`godot/scripts/mill_noise.gd`). What only knocks stays as it is. So whatever happens happens in the piece.

**What is made of somebody.** Everybody has eight notes of their own (`tunes::eight`), and the first seven ask for the eighth. `MillBand.carried(who, how, class, black, whole)` gives them to whatever somebody has been made into: `"ticks"` for something that
turns (it goes round, and as long as the last is missing it limps), `"hums"`, `"box"`. Until it has been fetched, `whole` is false.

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
that it is never too loud and never dead; that nobody sings who does not hang there, and that whoever says a verse sings it, on its own notes, with the bar; that one's own heart comes to rest in the great one; that what is struck comes into the chord, and never by more than a semitone; that a hunt is heard with the next beat, a new hall with the next bar, and a blow when it falls; and that all of it goes by
the clock of the house, whatever somebody does at the wheel, with a sound card that runs a thousandth too fast.
