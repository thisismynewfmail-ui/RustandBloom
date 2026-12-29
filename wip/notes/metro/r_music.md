# Sound and music, for the great works of Meridian and Kurogane

State: commit c49eeec. **C** = rust/crates/bloom_core/src, **M** = rust/crates/bloom_mill/src, **L** = C/life/mill, **B** = rust/crates/bloom_godot/src, **U** = godot/scripts, **MS** = C/sound/arms/mill, **S** = the folder two above this file.
**(m)** = measured today: the finished library of 10:25 and the engine alone (4.6.2, 4.7.1, 4.8, one after another) on a busy machine of four cores. All that was used lies in `S/r_music` (3.7). Everything else is read in the code, or reckoned, and says so. Nothing was changed.
The beat of 1.165 s, its wheel, houses 2 and 3 and the names of the staff are those of `decisions.md` (13, 5, 24).

**In short.** (1) The works has one piece of music, 35 seconds long, always the same. It follows nothing, and nobody hears it: it lies 27 dB under one single machine at work.
(2) The house has a beat in name only. Its *length* is shared, never its *moment*: every job begins where it happens to begin and is drawn out by any factor from .66 up; by their own scores three machines of 35 strike in time. One clock comes first. Without it any music over the machines is two pulses beside each other; with it nearly everything there is falls into place, and no score has to be rewritten.
(3) The future is known: a score is written when a job begins and can be read ahead. So music can be written *round* the blows instead of over them.
(4) Recommended: the music is not stored. It is made while it plays, a bar at a time, in Rust, on a thread of its own: ten layers in step, handed to the engine as they come. Some 5 % of one core and 25 MB (reckoned from 2.7), nothing at start-up, endless; that way of playing runs on 4.6, 4.7 and 4.8 (m). Stored loops can neither meet the blows nor follow the wheel without going up and down in pitch.
(5) A gift: everything that was made for 1.1 s and is played for 1.165 s lies one semitone lower, to half a hundredth of one (-99.4 cents). What the current hums (100 Hz) then lies on 94.4 Hz, the note on which all iron of the town works lies (C/sound/arms/mill.rs:11, `BONES` MS/bench.rs:34), and the iron half a note under that, on 89.1. That is the key of the great works.

## 1. How it works today

**How a sound is made.** On a strip of numbers (`Tape`, C/sound.rs:13): one channel, 32,000 a second, laid on by instruments (`struck`, `creak`, `air`, `jet`, `tone`, `turns` .. MS/bench.rs:97-505), levelled by ear (`heard` :449), turned into 16-bit samples. Never on the drawing thread: one thread works off a queue (`prepare` B/art.rs:130, `tinker` :249), one more is started for each `noise` and each `compose` (:110, :180, :365).
335 sounds belong to the works, 87 of them go on (m); one take of each is 648 s of sound and takes 2.9 s of one core (m). Forty megabytes of them are kept (U/mill_noise.gd:26).
**A loop without a seam** is made in one of two ways: the end is faded into the beginning (`looped` C/sound.rs:137); or what rings past the end comes in again at the front (`folded` MS/bench.rs:440) and tones make whole turns (`turns` :349). The engine reads one value too many before it goes back, so the first sixteen are laid behind the end (B/art.rs:217-233).

| music today | what | when | as made (m) |
|---|---|---|---|
| title | `tune(9)` | no world is open | 35.0 s, -23.1 LUFS; played at -7 dB |
| towns | `tune(0..8)`: scale, tempo, lead and drum of each people (`style` C/sound.rs:398; Meridian :403, Kurogane :404) | `score` B/ask.rs:345: where people gather, 7 to 8.30, 17 to 19.30, all night in the night quarter | 18 to 31 s, -22.5 to -25.3; at -16 dB |
| inside any works | `tune(10)` MS/air.rs:11: a pulse of three, three and two; what the current hums; twice a note that is nearly a voice | B/ask.rs:347 | 35.2 s, -30.4; at -16 dB |
| instruments, radios | the same `tune` in fifteen kinds, from one placed player, 28 s (U/sounds.gd:142-155) | only when the player uses one (U/game.gd:686) | |
| musicians | phrases of 3.2 s in any key (C/sound.rs:268; C/life/nights.rs:515, clockwork.rs:2411) | no two of them together | |
| in the works itself | the Laundress hums two notes, a minor third (MS/going.rs:550); three saved pipes (:558); six voices of air in the shaft (:567); the Nurse's lullaby 7 4 5 2 4 0 2 (MS/once.rs:1351); and what is left of the tune in a nandroid's musical box, 0 4 7 12 11 7 9 4, heard when it hurts her (C/sound/arms/iron.rs:149) | with their machines | |

There is one player for the first three: the old piece sinks, then the next is composed (that of the works in .44 s, .85 at worst (m)), begins at its beginning and rises (U/sounds.gd:344-373). Nothing in it answers to floor, danger, company or machines.
**How loud.** As made -30.4, -16 for being played in a world, -6 for the slider (.5), -2 for *Everything* (.8): -54 LUFS at the ear. One station five metres off, recorded through the real player, is -27 there (m), the heart of the house at the bottom of the shaft about -31. As it is the music stands clear of one machine 5 % of the time (m); 12 dB under the machine it would be half of the time, 6 dB under it 85 %.
**Buses.** Master (limiter at -.4 dB, U/arms_noise.gd:108) < Voices, World, *Music* (U/prefs.gd:165); Walls, Rooms, Hall, Deep < World. When somebody speaks, Hall and Deep step back (U/mill_noise.gd:157-163); Music has no effect on it at all. **The settings have a slider for music**, with *Everything*, *Voices* and *The world* (U/ui/settings.gd:203; .5, .8, .8, .9 to begin with, U/prefs.gd:36).
**What scripts are told of a works in every picture:** `air()["mill"]` (B/ask.rs:339): inside or not, metres under the street, how much of it runs, a clock, the hour, the hooter; and `mill_heard` (:68): what is struck, what goes on, and what is coming within nine seconds, by name and without a time (`AHEAD` M/heard.rs:52).

**The beat, in name only.** `BEAT` = 1.1 s stands in M/score.rs:19 and MS/going.rs:13, and a test keeps the two equal (C/sound/arms/mill.rs:286). But:
* a job begins at whatever millisecond a station happens to be free (L/run.rs:370-443, M/flow.rs:464), and is drawn out: 1.6 times with nobody at the lever (L/run.rs:422), times .66 to 1.8 (`quicker` M/works.rs:629-651);
* what the heart goes by is the running time of the drain's own machine (B/works.rs:951-953), which slows down with each slow job in it (:368-372). The bed of the heart is let in by that once (U/mill_noise.gd:483, 585) and goes by the sound card from then on; the music begins anywhere (U/sounds.gd:373);
* of 2,618 heavy sounds in up to nine runs of each of the 35 machines (m) 25 % fall within 60 ms of the beat *of their own score*; by chance it would be 11 %. Drain 84, forge 57, jaws 54, all the others 0 to 25.

**What is known beforehand.** `Score::between(a, b)` (M/score.rs:920) gives every blow, pain, dread and jolt of a job, to its end, from its first moment. In sixteen heavy machines the first heavy blow comes after 11 s or more in half of the jobs, within 5 s in one of ten (m): whoever writes three seconds ahead knows of nearly all of them.
**Voices.** `throat` (C/sound/arms.rs:806) holds a note and glides between mouths: it can sing. Each class has a box of its own (iron.rs:60): basic 124 Hz, fembot 208, nandroid 248, labour 60, service 172: a bass, a baritone, a tenor, an alto and a soprano. Speech is one syllable to a vowel, .17 s each (C/sound.rs:360, U/sounds.gd:182). Whoever *sings* on the Line only says a line (L/victims.rs:428, L/words.rs:117: three verses, in triple time).

## 2. Hard limits

1. **No Rust in the engine's sound thread.** The binding is built for one thread (B's Cargo.toml: `api-4-6` and no more) and stops with an error when it is called from another (godot-ffi 0.5.6, binding/single_threaded.rs:128-146). A stream of our own that mixes itself is out: what is made while it plays is handed over by the drawing thread.
2. **A picture may take as long as the music has been fed ahead** (m, the same on three engines). Fed .7 s ahead: a picture of .3 or .6 s is not heard; one of 1.0 s leaves a hole of .23 s, one of 2.0 s of 1.3 s; then it goes on where it was.
3. **Layers that run in step** (m, 24 starts each, eight layers): in one `AudioStreamSynchronized` never off; eight players started one after another, a third of a millisecond apart, off once in 24 (4.6.2, 4.8), by one block of the engine's, 11.6 ms; eight started between `AudioServer.lock()` and `unlock()` never. The same for a change of speed: one after another they come apart (2 of 6 times on 4.6.2 and 4.7.1), under the lock never. 32 layers at most in one synchronized stream.
4. **Loudness**: the engine draws the change of a *player* out over 512 values; a layer *inside* a synchronized stream (every 128) and a *bus* (every 512) jump in steps, and a quick fade of those is heard as a rasp.
5. **Generated samples have no tempo** (m: `AudioStreamWAV` cannot be told one). `AudioStreamInteractive` then changes clips at once and not at the bar: of no use here.
6. **Room.** One layer for one minute: 3.66 MB plain, .74 MB packed (`FORMAT_QOA`: 4.9 times smaller, what is lost lies 36 to 47 dB under it, no seam on any of the three engines (m)). The engine packs it 47 to 170 times as fast as it plays, on whichever thread calls it (`load_from_buffer`).
7. **Speed.** 2.3 to 6.8 ms of one core for each second of one layer, 4 on the average (m, 15 loops); the present piece with its two halls and its throat 12.6. Mixing eight layers .5 % of a core, packed .65; sixteen packed ones in stereo 2; eight that are fed while they play .7, the feeding included (m).
8. **The beat is a constant**, used 176 times in 17 of the station files. What can be turned is `Task.slow`, a saved number for each job, .2 to 5 (L/mod.rs:182, L/run.rs:73).
9. **Sixteen things at once, fourteen that go on, three of a sort** (U/mill_noise.gd:19, 20, 50). Machines are not heard beyond 34 m (B/works.rs:562), and beyond 62 m nobody writes their score (:74, :355). In a nave of ninety metres most blows would be silent.
10. **Nothing in the hall is in tune**: whatever is struck is played up to 1.5 % too high or too low by chance (U/mill_noise.gd:436), and what goes on sinks with its speed (.3 + .7 x speed, M/heard.rs:70): five semitones at 1.6 times as slow.
11. Nothing over 16 kHz, and no left and right, in anything that is made. A test holds sounds under 14 s, tunes to 14 to 40 s, and the piece of the works to 32 beats of 1.1 s (C/sound.rs:592, 621; C/sound/arms/mill.rs:292).
12. On the way out all threads must be home within three seconds (B/lib.rs:81). Without a window there are no buses but Master (U/prefs.gd:159): a trial has to make them (U/studio_noise.gd:11).

**What the engine offers for music** (m: all of it is there on 4.6.2, 4.7.1 and 4.8, and open to our Rust; what we need behaves the same on all three)

| | good for | not good for |
|---|---|---|
| `AudioStreamGenerator` | whatever is made while it plays; its player's loudness and speed can be turned like any other's | it lives on being fed by the drawing thread (2) |
| `AudioStreamSynchronized` | stored layers: one start, one speed, never apart | a layer cannot have a bus, a place or a speed of its own; quick fades (4) |
| one `AudioStreamPlayer` for each layer | stored layers with places, buses and speeds of their own | only under the lock (3) |
| `AudioStreamPolyphonic` | strokes thrown in from a script | they begin with the engine's next block, up to 11.6 ms late |
| `AudioStreamInteractive`, `AudioStreamPlaylist` | files that know their tempo | what we make (5) |

## 3. What has to be added or made general

### 3.1 One clock for the whole house (first of all; also for points, lamps, the Tuner and the picture)
* **M/pulse.rs**, new: `Pulse { zero: Ms, count: f64, beat: f32 }` with `at(now)`, beats since the house stands, and `next(now)`. When the wheel is turned, `zero` and `count` are set anew; whoever reckons `now % beat` has a beat too many or too few at every turn. Saved in `Mill` with a default (L/mod.rs:329), told in `Look` (L/look.rs:136).
* **No score is touched.** `Task.slow` = beat / 1.1 x the nearest of 2/3, 3/4, 1, 4/3, 3/2, 2 to what `quicker` would like (L/run.rs:422-424). Whatever is written to `BEAT` then strikes on the beat, or goes three against two, which is what a hall full of machines should sound like.
* **Jobs begin on the beat.** In `takes_in_hand` (L/run.rs:370), in great houses: not on the beat, then `not_before` (M/flow.rs:259) = the next one, `nudge` (:494), and back. `soonest` (:500) has to look at `not_before` too: today it does not, and the station wakes with whatever happens next. It costs .58 s a job (reckoned): 1 to 2 % of most jobs, 8 % where a job takes seven seconds (roundabout, crop).
* The wheel turned in the middle of a job: `t`, `long` and `due` times new over old, as `wakes_up` does already for scores that have changed (L/run.rs:184-191).
* **New machines** write their blows with one `on_beat(t)` in M/phrases.rs (today five stations have one of their own: forge :649, cast :696, quiet :598, book :1281, copyist_score :331), and `mill check` counts: fewer than eight heavy sounds in ten on the beat or the half is a fault.
* **What was made for 1.1 s** (heart, rail, jaws, bridge, flywheel .. U/mill_noise.gd:62) is played at 1.1 / beat = .944, let in by `Pulse`, and every half minute put right by a hair of speed. New loops are made for 1.1 as well: one rule for all.

### 3.2 The band: C/sound/great/, new (`mod.rs` the piece, `hands.rs` the instruments, `tunes.rs` themes and chords, `choir.rs` who sings)
* A bar is two beats, four quarters, 2.33 s, one swing of whoever hangs there. Eight bars a phrase (18.6 s), four phrases a part (74.6 s). Which chords, which tune in whose hands, is thrown anew for each part, out of house, day and number of the part: endless, and the same again for a test.
* `Band::bar(n, &Mood) -> [strip; 10]`: each layer is a `Tape` of one bar and three seconds (six where bells ring); every instrument of the bench works on it as it is; what rings over the end is added to the next bar. New is only a tone whose turn runs on from bar to bar. Whatever needs the whole piece (`room`, `dull`, `level`) stays out: the hall is a reverb of the engine, loudness is a number for each instrument, and a test holds it. To be opened inside `sound`: `throat`, `Gasp`, the mouths (C/sound/arms.rs:791-806), `BOX` (iron.rs:60), the castings (MS/bench.rs:15-31).

| layer | made of | where it is at home |
|---|---|---|
| ground | current 94.4, iron 89.1, air in the shaft | everywhere; further down more iron |
| heart | the great heart, on every beat | everywhere; whoever is alone has only this and the ground |
| iron | castings, plates, rings: written on the blows that are foreseen | beside machines |
| points | tics, links, switches: quarters and eighths | on the Lines, along the river of heads |
| pipes | steam in pipes: chords | nave, fire |
| choir | those who hang near (idea 2) | where they hang |
| bow | a rail, a plate, a wire that is bowed: one long note that rises | watched; before a great blow |
| box | comb and pins: the tune | Intake, Pickup; whoever is yours |
| horn | the hooter and its fifths | hunted; the change of shift |
| drums | drums and boilers, three, three and two | fire; hunted |

### 3.3 The bridge
* **B/mill_band.rs**, new: `MillBand` with a thread "band" (`crew::run`, `humble`; it ends when its channel is shut, like the scorer, B/works.rs:227). `tells(mood)` in every picture; `feeds(players)` pushes what is due into ten `AudioStreamGenerator`s of 2 s, .7 s ahead, brim-full before anything that is known to take long. Two more bars lie ready behind that. New functions for scripts change `EDITION`.
* **When a beat is heard**: frame now = pushed - (size - `get_frames_available()`), and beside it the clock as it is shown (`Clock.shown` M/shown.rs:26). From these pairs the band knows on which frame the next beat falls. It takes up what is off by at most a hundredth of a bar at a time; after a jump (a night slept, a page that stops the world) it holds its chord until the next bar. Good to 11.6 ms.
* **What is coming**: beside `ear.listen` (B/works.rs:562-566) `score.between(r.t, r.t + 9)`, for each blow, `Jolt`, `Hurt`, `Dread` and part that comes off: when by the clock of the house (now + (t - r.t) / rate), where, how heavy.
* **B/ask.rs**: into `mill` (:339) the house, the pulse, the hall, `lift`, `hangs`, `control`; `score` (:345) answers `great` in houses 2 and 3.

### 3.4 The scripts
* **U/works_band.gd**, new: ten `AudioStreamPlayer`s, started under the lock, on two new buses *Band* and *Band hall* that send to **Music** (then the slider holds for all of it): a compressor that listens to Voices, as in U/mill_noise.gd:157, and a reverb. A layer goes up in .3 s and down in 4 to 12; after a shot it is dulled like everything else (`dulls` U/arms_noise.gd:917), which music is not today. **U/sounds.gd:344**: `great` hands over to it; leaving hands back. No new setting.
* **U/mill_noise.gd** in great houses: heart, choir and hum of `BEDS` (:57) belong to the band (or there are two hearts); 24 things at once and 22 that go on (each voice more costs .8 ms a second: 30 placed ones through two halls take 5.5 % of a core, 60 of them 8.1 (m)); four of a sort for rows; 90 m instead of 34 for whatever weighs more than a hand; what has a note keeps it (:436). The knock in the street (:599-603) goes by a timer of its own today, and is to go by `Pulse`.

### 3.5 The smallest way, and what it costs

| | in memory | to be made | follows |
|---|---|---|---|
| **loops, one piece**: 8 layers x 74.6 s, `compose` with the layer's name as its *kind* (no new function: B/art.rs:180), eight players, volumes by floor and danger | 36 MB, packed 7 | 1.5 to 4 s of a thread at the first door | loudness only. The wheel changes its pitch (at 1.4 s 3.2 semitones down, at .9 s 4.5 up); the same again 48 times an hour |
| loops for five places | 182 MB, packed 37 | 7 to 20 s | the same, five times over |
| **made while it plays**: 10 layers | about 25 MB | nothing; some 5 % of a core as long as one is there | everything in 3.6, blow by blow |

The first is little work and a sound fall-back: the same names, the same layers, the same script. When the last row comes, only the Rust side of the first is thrown away.

### 3.6 What it follows, and how

| | known today | what is missing | what the band makes of it |
|---|---|---|---|
| floor and hall | metres under the street (B/ask.rs:339) | the number of the hall, from the house's drawing | which layers play and who has the tune; further down fewer chords and more iron |
| machines near by | their scores, up to 62 m | the list in 3.3 | iron and drums on their blows; the more run, the fuller; a beat of silence before the greatest |
| watched | `me()["seen"]`, 0 to 1 (B/play.rs:2136): everybody with eyes, and whoever hangs there awake has them too (C/life/stage.rs:644-649), so on the Line it is nearly always 1 | the same for the staff alone (`works_there` L/crew.rs:177) | the bow, rising with how sure they are; the tune breaks off |
| hunted | `me()["foes"]` (:2135: fights, arrests) | whoever is after one only to carry one out | horn, drums, eighths, from the next beat on; it ebbs eight bars after the last of them has lost sight of one |
| alone | who is within 11 m (B/ask.rs:305), less two | the number itself, only those awake | ground and heart; after a while the box, once, far off |
| lift, on a hook | `Works::rides` (B/works_cage.rs:66); `Hooked` (B/works_hand.rs:48) | a word to the scripts | in the lift all of it out of one loudspeaker; on a hook it is full, and hall after hall goes by |
| control room | - | its place in the drawing | idea 4 |
| one of theirs on the Line | `Ticket.by` (L/mod.rs:237), `page` (L/ledger.rs:47), `token_of` (L/victims.rs:277) | who, how far off, next deed in how many seconds: a field in `Look` | idea 5 |
| dinner, shift, a floor stopped | `Mill.dinner`, `Look.hooter`, `Look.still` | the first of them in `Look` | at dinner nobody plays; the horn begins the shift; what stands runs down |

Loudness answers at once, notes with the next bar, blows to the hundredth of a second. What makes it louder may come in half a second, what makes it fainter takes ten: `seen` flickers.

### 3.7 Listening without ears
* `S/r_music/music_ear.py` (new, tried on all eleven pieces): `table` (loudness and range, room for a voice, how much of what begins begins on the beat, which notes over 94.4 Hz, how much of it has been heard before), `sheet` (a picture of that, every bar against every other), `under music.wav hall.wav music=-6` (how much is left of it). `S/mill/sound/tools`: `ear.py` (single sounds), `clear.py` (is a voice understood over it), `clicks.py` (joints). `S/r_music/run.sh <4.6.2|4.7.1|4.8> x.gd`: the engine alone with the finished library, 115 MB, no game; `cost.py`: what it takes.
* To be written: an example `band` beside `hear` (folder, house, seconds, a file of moods with times) that writes every layer and the sum without any engine: ten minutes in half a minute (reckoned). U/studio_noise.gd puts what the real player plays on tape; it needs `music=1`. In the running game `AudioEffectRecord` on *Band* during `tour descent`, beside it the list of moods: does it follow?
* Tests: every bar begins on the beat, whatever the wheel does; what is made bar by bar is, to the last value, what is made in one piece; in twenty minutes no phrase comes twice; a syllable at arm's length stands clear of all layers together; the sum never reaches the limiter; nobody sings who does not hang there; a hung thread ends within a second.

### 3.8 In which order, and who is touched
1. `Pulse`, `slow` and the beginning on the beat: with the plan of the great works, before any score or any music. Whoever builds points, rows, lamps, the wheel and the Tuner goes by it too, and the toy (M/toy.rs) shows what it costs in kilos.
2. U/works_band.gd, the two buses, the levels, with the loops of 3.5: from then on there is music in every trial, and what is loud and what is not can be heard and measured in the halls themselves.
3. C/sound/great with its example and tests: needs neither game nor engine, and nobody else's files but three words `pub(in crate::sound)`.
4. B/mill_band.rs and the list of what is coming; then the choir and the singing, last what belongs to one person (idea 5), for it needs the products.

## 4. What this makes possible

1. **The hall plays it.** The band knows each blow before it falls: chord and bass change exactly under the plate as it comes home, and one beat before a great blow everything stops. The music has written the machine in, and one learns, without knowing it, to be afraid of the pause. *Takes:* 3.1, the list in 3.3, `Dread` and `Jolt` as marks for the silence.
2. **The Line is the choir.** Every awake one who hangs near sings one note of the chord, in the voice of their class, at the height at which that one speaks, from where they hang; at most eight, 27 ms of a core for each second (from the hummed loop (m)). When one of them goes through the hooks their note stops in the middle, and for eight bars nobody takes it. *Takes:* who, class, height, awake and where, from `Look.ways`; `throat` and `BOX` opened.
3. **They really sing.** The verses that are only spoken today ("Put out the lamp, love, the morning will keep") get their tune, in the key and on the beat; the next one joins in with the second line, and the Tuner turns a trumpet to whoever is flat. *Takes:* a mark on `Event::Say` (C/life/stage.rs:84), a syllable that can be held (today's are .17 s and bend by up to two semitones, C/sound.rs:367), thirty lines in U/sounds.gd.
4. **Whoever stops a floor stops its voice.** Iron, points and drums of the hall one stands in run down like a record in a second and a half (`pitch_scale` of their players) and leave a hole; let go, they come in at the bar. In the control room every hall comes small out of a loudspeaker of its own: the levers are a mixing desk, the wheel is the tempo, and whichever hall one looks at comes forward. *Takes:* `Look.still`; for that room one more thin layer for each hall, a narrow filter on their bus.
5. **Yours.** Whoever is given up has eight notes out of their own seed. They sound once at the scales; again whenever their frame passes a switch, slower and lower the nearer the next deed; at the end to the last note but one. Made into a bicycle, its freewheel ticks them; into a weapon, it hums them when it is drawn; the last note is heard when it is fetched at Pickup. *Takes:* `motif(seed)`, `yours` in `Look`, the seed on the product.
6. **In tune with the hall.** Bells, hooks, plates and the hooter are struck at the nearest note of the chord that stands just then (at most a semitone off): whatever happens, happens in the piece. *Takes:* a table of the lowest note of whatever rings (they stand as numbers in MS/once.rs), and the chord from the band, at U/mill_noise.gd:436.
7. **The hunt runs in double time.** The house goes at 103 a minute, the hunt at 206, on the feet of whoever is after one, who are heard before they are seen. Hidden, one has only one's own heart (`heart` U/sounds.gd:282) against the great one, two pulses that come together as one grows calm. *Takes:* who hunts and how far off; the steps on the pulse.

## 5. To be decided

1. *Stored, or made while it plays?* Made while it plays. If time is short, first the loops of 3.5 with the same names; but not without 3.1.
2. *Does the wheel move the pitch too?* Of everything that turns or beats, yes; of pipes, voices and box, no. Then one hears at once that somebody has been at the wheel. From .9 to 1.4 s.
3. *How loud?* At the ear, with the sliders as they are: -33 LUFS beside a machine (6 under it), -28 where it is quiet, -23 when hunted; a voice pushes it down by 6 dB. *Music* at .5 and *Everything* at .8 take 8 dB, so the band itself plays at -25, -20 and -15.
4. *A slider of its own?* No. *Music* holds for it, and the machines are *The world*.
5. *Has it a place?* The layers are nowhere; choir, box and horn have places when they belong to somebody or something. No drum may come from a place where nothing strikes.
6. *A tune one can hum?* Yes, one of eight bars for each house, in the first minute and then only in pieces. Meridian: an anthem for pipes on its own scale, 0 2 4 7 9 11 14; Kurogane: low voices and drums on 0 3 5 7 10 12 15. The two are one tune, once in major, once in minor, for it is the same trade.
7. *Who sings when nobody hangs near?* Nobody; the pipes take it over. Never a choir without people: it is the one thing that must not be a lie.
8. *The town works?* They stay as they are (decision 27). It should be known that their piece can hardly be heard and that their heart and their presses go past each other; both would be small things to mend, if anybody wants that.
