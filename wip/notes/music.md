# Report: the music (builder "music", 29 December 15:24 to 30 December 01:00, ended by the pause)

## 1. What is there now

**In the shared tree** (all through the gate): `ba3541b` the clock · `a8dc9d9` the core: band, score, tool, tests, page of the book · `103ada3` the band in the game · `85731a2` the alley; the engine is only told what has changed · `283017e` nobody reckons where there is no band · `217db36` verses are sung, one's own heart, struck things in the chord, the eight notes as sounds · `1486d89` below and under the square in more than one way, a thread that is in time, a short way to try it · `b53065c` the hole where walls have not set out · `2e801f2` the walk goes through a great house too.

**Whole, but NOT in the tree** (the pause came while it stood at the gate; not compiled): commit `81fb13d` in `copy/music`: the harp's own beats and key, and halls for the ushers and the fitting room. **Without it `every_station_belongs_somewhere` is red in the tree**, by my reckoning: two words in `place.rs`, `beside`.

**The house has one beat** (`bloom_mill/src/pulse.rs`): 1.165 s, moved by whoever is at the wheel (.9 to 1.4), with the gears of 72 (bar 2, cup 4, storey 8, phrase 16, stroke 128, hurried 96, hinge 64, tap 512). The house's clockwork goes by it (`flow.pulse`), and `check::station` finds heavy blows that do not fall on it. The band does **not** read the real `flow.pulse` yet: `Look` has to carry it (one field and one word, written out for order and house in asks.txt, 23:5x); until then it goes by 1.165 s from nought, which is right until somebody touches the wheel.

**The music is made while it plays** (`sound/great*` in the core). Ten voices (ground, heart, iron, points, pipes, choir, bow, box, horn, drums), fifty instruments built out of what there is in such a house (struck iron, bowed plate, bellows, pipes, tuning forks, a comb that lacks a tooth, a barrel organ, a hurdy-gurdy that rattles; for the black house glass, shells, wire, iron skins), half a beat at a time, no files, nothing saved. Cost: 28 to 35 thousandths of one core, measured on a quiet machine with everything optimised.

**The score**: thirty halls in two houses, made of one tune. HOUSE hangs down from its fifth and climbs to the seventh, the iron, and nobody leads it home; turned over it is MADE and comes home; in three its first notes are HUNG, what those sing who hang there; OUT is its last bar with one note more. Besides: STAFF, FIRE, WAIT and TRIO (the waltz at the counter), ROW, TEETH, DESK, LAMP, NURSE, WHEEL. Every hall has its own hands, its own figure, its own rhythms, four to eight phrases that nobody else has, and over each of them stands what it is meant to do to whoever hears it. A stroke has a form: the walls (six ways of walking them out, four beats in which they hang there, the fall, one knock, a beat of nothing), settling, two phrases of work, the blow on beat 64 after which the choir is broken off and the whole house stands a semitone lower, the verse, one more of work, gathering, a bell on beat -4. In between somebody makes up tunes on the bones of the great ones, and nobody plays anything twice alike.

**It follows**: which hall (by the letters and measures of 72; in a town by the machine one stands beside), how deep, what is at work beside one (it steps back behind that), what comes down within three seconds (the press is its drum, and before the greatest blow everybody holds their breath for a beat), who hangs within 34 metres, alone, looked for, hunted (four ways of it, twice as fast), in the lift, somebody one has brought there oneself (seven of their eight notes, nearer and slower), somebody's end, somebody's getting out, the hooter, a stop, walls that have not set out (a hole where they would be heard), something bought, fetched (the eighth note), four o'clock, day and night. New halls come with the next bar, a hunt with the next beat.

**Those who hang there are the choir**, and there is no other: each in the voice of their class and as high as they speak; whoever rides past nearest hums the tune; whoever is hurt stops in the middle; the note of whoever has ended nobody takes for eight bars. **Whoever says one of the verses in `words.rs` sings it now**, from the next bar on, with a mouth that does what every syllable wants, and with the second line the next one along the rail comes in. The one of the big wheel is the house's own tune, and whoever sings it leads it home.

**What goes with the band:** one's own heart, quicker the more one is afraid, that comes to rest in the great one within a minute; whatever is struck near one (hooks, bells, plates) is played by at most a semitone higher or lower so that it lies in the chord; and `MillBand.carried(who, "ticks" | "hums" | "box", class, black, whole)` gives somebody's eight notes as a sound, for whatever they have been made into.

**Outside** first the beat through the ground, then the chimneys with the tune so slow that nobody knows it for one, then voices; the town's own music goes on until one is within fifty metres.

**In the towns** the band plays the same halls without the stroke, and **before the game** an overture of eight phrases, two ways of it, for either house. Both only with `band=1` on the command line. *To decide:* whether you want either for everybody; it is one line in `works_band.gd` (`_band.towns`).

**The ear** (`examples/band`): `play` a file, `sheet` a picture with numbers, `hear` a tape out of the game, `all` halls, `notes`, `hands`, `time`, `walk` through a great house by its real places; `only=mouths` lets one voice be heard alone.

**To listen to**, in `music/`: `1_from_the_street_to_the_fires.ogg`, `2_the_black_house_hunted_and_out.ogg`, `3_the_small_rooms_and_pickup.ogg` (2:10 each) and, new, `4_those_who_hang_there_sing_the_words.ogg` (1:33: three verses with their words, somebody looks for one and one hears one's own heart, the blow in the middle, and somebody who has not given up sings into the silence after it).

**The page of the book:** `docs/systems/music.md`.

## 2. How that was seen, and how far

Nobody has *heard* any of it: all judgement is by the ear (loudness, spectrum, roughness, beat, repetition), by the pictures, and by the page.

* **Tests.** All 28 of my small crate (the core's `sound/great*` and nothing else) were green in one run at 23:14 (`music/out/all.log`): every_page_can_be_played, nothing_is_played_twice_within_an_hour, every_note_ends, there_is_no_seam, a_page_is_the_same_again, it_is_never_too_loud, it_follows_what_happens, it_goes_by_the_clock_of_the_house, only_those_who_hang_there_sing, whoever_says_a_verse_sings_it, ones_own_heart_comes_to_rest, it_breaks_off_and_goes_on, in_a_town_no_walls_move, hands_are_level; keeps 3, place 2, tuned 3, tunes 4, rng 2. After the last change to the score (below, under the square) I have run only the six that hold the pages (`music/out/pages.log`, green). In the *real* core the twenty there were at 20:56 were green (`music/out/core_tests.log`); the eight that are new have only been compiled there, by the gate. `docs` (tests/docs.rs) I have not run; a small check of my own finds every new file named and nothing named that is not there. All of it stands in `tb/after.txt`.
* **In the running game** (town works in Meridian, `band=drill`, without a window, load 35, one to two pictures a second): street 110, 45 and 6 m, the door, and before eight machines (strip, interview, tally, undoer, header, drain, lamps, unwind). The hall was right everywhere (Letters, Letters, Intake, Limbs, Necks, Veins, Lights, Wires), twelve who hang near, up to ten blows known ahead, never more than 0.075 s beside the beat (`music/game/walk_town.txt`). It was ended there, as you asked.
* **The page before the game**, played by the engine onto a tape (`title band=drill`, load 30 and more): the overture is what is written, in form and loudness (-19.6; the tool says -20.1; `music/out/v/title3.png`). It found a fault that no test had: the band's thread stood behind everybody else's (`humble`, nice 6), and on a full machine the tapes ran empty in 211 pictures with the quick library, and in 39 with the one for handing out; with its thread at nice 0, set by hand on that same library, in one. From `1486d89` on it stands there by itself, and lays up to 1.2 s ahead where a tape has run empty. (The first eleven seconds of those tapes are silent: that is the game starting on this machine.)
* **Where one is, in the real house:** I have held `place.rs` against `civ/own/great/numbers.rs`: the same axes, the same insets, and all 33 stations on the seven roads, in both houses, get the hall of their road; none is wrong. (A check by hand, not a test: the small crate has no `civ`.)
* **NOT seen in the game:** THE BAND IN A GREAT HOUSE (before order's piece is in, a great house has no `Look`, and the band would take all of it for the street); being looked for, hunted, left alone, somebody's end; the black house; and nothing of the sung verses, one's own heart, struck things in the chord, walls that have not set out: of those the core is tested, and the bridge has only been compiled. One line in `tb/after.txt` does all of it (BLOOM_GREAT=1 .. band=drill); it is the first thing I would do.
* **Pictures:** all thirty halls in Meridian and eleven in Kurogane, in `music/out/s0`, `s1`, `s2`. I have looked at twenty of them closely (two places were too much the same all the time, below and under the square; mended, `s2`); the others, and nineteen halls of Kurogane, I know by their numbers or not at all. Also the four mixes in `music/mixes/*.png`, three verses by themselves `music/out/v/solo.png` (the line, the vowels, the lips and the second voice can be read in it). Loudness as one hears it -29 to -21 in the halls, -18.5 at the black fires, -27 behind the boxes.

## 3. The engine's hole

My first run in the game fell after eight minutes: signal 11 in the thread that mixes. I first told everybody the cause as if it were known; it was a reading of the engine's source, two tries to bring it about by chance failed, and I took it back. With a debugger it is shown now (`music/crash`, the engine alone): if whoever mixes is held up at the copying of a slip for one or two pictures, the engine falls at the same address and through the same functions as my run; with your doors, and with the lock by hand, the main thread waits instead. That my own fall was this one is as good as certain (same six addresses); whether any fall of the *user's* was, nobody can say without the lines of it. No doors on a Mac: you have done that already (`de44c0d`).

## 4. What is not there

* The Tuner turning a trumpet to whoever sings flat (idea 3): that is a machine's arm, and nobody sings flat yet.
* Whoever is after one does not run on the beat (idea 7): the hunt goes twice as fast, their feet go as they went.
* The things do not use the eight notes yet: `carried` is offered to those who build them. Nobody calls `Bought`, `Four`, `Fetched` yet: whoever builds Pickup does (`mill_band::says(..)`, or `ears.band.hears("fetched", who)`).
* Verses for those who work there, and the names over the wireless at five past nine.
* `Mood::hook` (one hangs there oneself), `Mood::dinner` and `Mood::lame` (the Tongue is off its screw) are heard, but nobody tells the band yet.

## 5. What the next one must know

* **To see at once whether it plays:** `title band=drill tape=/abs/out.wav` needs no world; then `band hear out.wav out.png`.
* **The library for trying things ("quick") is too slow for the band on a full machine**: the core is hardly optimised in it, and the tapes may run empty. Measure with the one that is handed out.
* A phrase is worked out of four numbers and is the same whenever it is asked for: throw the dice of the page (`p.r`) and no others, or `a_page_is_the_same_again` and `nothing_is_played_twice` go red.
* Where one is, is one function (`place::in_a_great_house`) out of the letters and measures of 72: whoever moves a wall in the drawing moves it there. Which clock a house goes by is one function (`clock_of` in mill_band.rs).
* Whoever adds a station gives it a hall in `place::beside`, or `every_station_belongs_somewhere` goes red. (The ushers and the fitting room came in without one tonight; mended in `81fb13d`.)
* No breath in the score: panting and whispering were taken out again, because they could be taken for something else.
* `music/lab` is a small crate of the band alone, with a still copy of bloom_mill beside it (`music/mill`): three minutes the first time (I have thrown its target away, 1.5 GB), then half a minute, 700 MB. The tool as it is now: `music/out/band6`. `music/into.sh` lays it into a copy; look first whether somebody has changed one of the files in the tree (giants have added three lines to place.rs).

## 6. New files, one sentence each

* `bloom_mill/src/pulse.rs`: the beat of the house, moved by whoever is at the wheel, and what is heavy enough to have to fall on it.
* `bloom_core/src/sound/great.rs`: the band, what it is told, how loud each of its voices is, and one's own heart.
* `sound/great/tunes.rs`: the tunes, chords and verses, and everybody's eight notes.
* `sound/great/page.rs`: the words in which a phrase is written.
* `sound/great/halls.rs`: how a stroke goes, what every hall may play, being looked for, being hunted.
* `sound/great/left.rs`, `shops.rs`, `street.rs`: the halls themselves, on the left wall, on the right wall, and everything outside of the great hall.
* `sound/great/hands.rs`, `strands.rs`: the fifty instruments, and what they are made of.
* `sound/great/choir.rs`: whoever hangs there and sings.
* `sound/great/tuned.rs`: struck things brought into the chord, and the eight notes as sounds.
* `sound/great/place.rs`: which hall one is in.
* `sound/great/keeps.rs`: how it keeps step with a house and a sound card that do not agree.
* `sound/great/tests.rs`: what has to hold.
* `bloom_core/examples/band/main.rs`, `ear.rs`: the tool, and the ear for whoever cannot listen.
* `bloom_godot/src/mill_band.rs`: what the band is told, its thread, and how its tapes get to the players.
* `godot/scripts/works_band.gd`: its fourteen players and the halls they are heard in.
* `godot/scripts/drill_band.gd`: the walk through a works that says which voices sound where, and the page before the game on a tape.
* `docs/systems/music.md`: the page of the book.
