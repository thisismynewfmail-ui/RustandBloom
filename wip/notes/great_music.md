# Report: the music (builder "music", 29 December 15:24 to 30 December 01:00, ended by the pause)

The same text is in S/notes/reports/music.md. What whoever goes on needs, step by step, is at the end of S/notes/diary_music.md ("PAUSE 30 December"). Nothing of mine is running. An old ticket of mine may still lie in S/tb/train/music.waits (its process is dead).

## 1. What is there now

**In the shared tree** (all through the gate):
- `ba3541b` the clock
- `a8dc9d9` the core: band, score, tool, tests, page of the book
- `103ada3` the band in the game
- `85731a2` the alley; the engine is only told what has changed
- `283017e` nobody reckons where there is no band
- `217db36` verses are sung, one's own heart, struck things in the chord, the eight notes as sounds
- `1486d89` below and under the square in more than one way, a band thread that is in time, a short way to try it
- `b53065c` a hole in the piece where walls have not set out
- `2e801f2` the walk goes through a great house too

**Whole, but NOT in the tree:** commit `81fb13d` in S/copy/music. The pause came while it stood at the gate, and it has not been compiled. It gives the harp its own beats and key, and gives halls to the ushers and the fitting room. **Without it `sound::great::place::tests::every_station_belongs_somewhere` is red in the tree.** I worked that out by hand and have not run it. The cure is two words in `place.rs`, `beside`: "fitting" -> Kennels, "usher" -> Knife.

**The house has one beat** (`bloom_mill/src/pulse.rs`): 1.165 s, moved by whoever is at the wheel (.9 to 1.4), with the gears of 72. The house's clockwork goes by it, and `check::station` finds heavy blows that do not fall on it. The band does **not** read the real `flow.pulse` yet, because `Look` has to carry it (one field and one word, written out for order and house in asks.txt, 23:5x). Until then it goes by 1.165 s from nought, which is right until somebody touches the wheel.

**The music is made while it plays** (`sound/great*` in the core). There are ten voices and fifty instruments built out of what there is in such a house, half a beat at a time, with no files and nothing saved. It costs 28 to 35 thousandths of one core, measured on a quiet machine with everything optimised.

**The score** is thirty halls in two houses, made of one tune.
- HOUSE climbs to the seventh, and nobody leads it home. Turned over it is MADE; in three it is HUNG, what those sing who hang there; OUT has one note more. Besides these there are STAFF, FIRE, WAIT and TRIO, ROW, TEETH, DESK, LAMP, NURSE and WHEEL.
- Every hall has its own hands, figure, rhythms and phrases, and over each phrase stands what it is meant to do to whoever hears it.
- A stroke has a form: the walls, settling, work, the blow on beat 64 after which the house stands a semitone lower, the verse, work, gathering. In between somebody makes up tunes on the bones of the great ones.

**It follows:**
- the hall, how deep one is, and what is at work beside one
- what comes down within three seconds (the press is its drum)
- who hangs near; alone, looked for, hunted; the lift
- somebody one has brought there oneself; somebody's end or getting out
- the hooter, a stop, walls that have not set out
- something bought or fetched, four o'clock, day and night

New halls come with the next bar, a hunt with the next beat.

**Those who hang there are the choir**, and there is no other: each in the voice of their class and as high as they speak. Whoever is hurt stops in the middle. The note of whoever has ended nobody takes for eight bars. Whoever says one of the verses in `words.rs` now sings it, with its words, and with the second line the next one along the rail comes in.

**What goes with the band:**
- one's own heart, which comes to rest in the great one within a minute
- whatever is struck near one, brought into the chord by a semitone at most
- `MillBand.carried(who, "ticks" | "hums" | "box", class, black, whole)`, which gives somebody's eight notes as a sound for whatever they have been made into

**Outside** one hears first the beat through the ground, then the chimneys, then voices. The town's own music goes on until one is within fifty metres.

**To decide:** in the towns, and before the game, the band plays only with `band=1` on the command line. Whether you want either for everybody is one line in `works_band.gd` (`_band.towns`).

**The tool** (`examples/band`) has `play`, `sheet`, `hear` (a tape out of the game), `all`, `notes`, `hands`, `time` and `walk`; `only=mouths` lets one voice be heard alone.

**To listen to**, in S/music:
- `1_from_the_street_to_the_fires.ogg`, `2_the_black_house_hunted_and_out.ogg`, `3_the_small_rooms_and_pickup.ogg` (2:10 each)
- new: `4_those_who_hang_there_sing_the_words.ogg` (1:33)

## 2. How that was seen, and how far

Nobody has *heard* any of it. All judgement is by the tool's ear, by the pictures and by the page.

* **Tests, small crate.** All 28 (the core's `sound/great*` and nothing else) were green in one run at 23:14 (music/out/all.log): every_page_can_be_played, nothing_is_played_twice_within_an_hour, every_note_ends, there_is_no_seam, a_page_is_the_same_again, it_is_never_too_loud, it_follows_what_happens, it_goes_by_the_clock_of_the_house, only_those_who_hang_there_sing, whoever_says_a_verse_sings_it, ones_own_heart_comes_to_rest, it_breaks_off_and_goes_on, in_a_town_no_walls_move, hands_are_level; keeps 3, place 2, tuned 3, tunes 4, rng 2. After the last change to the score I ran only the six that hold the pages (green).
* **Tests, real core.** The twenty there were at 20:56 were green. The newer ones have only been compiled there, by the gate. I have not run `docs`; a small check of my own finds every new file named and nothing named that is not there.
* **In the running game** (town works in Meridian, load 35, one to two pictures a second): the street at three distances, the door, and before eight machines. The hall was right before every machine, twelve hung near, and it was never more than 0.075 s beside the beat (music/game/walk_town.txt). It was ended there, as you asked.
* **The page before the game**, played by the engine onto a tape. The overture is what is written, in form and loudness. The run found a fault no test had:
  - The band's thread stood back behind the others (nice 6), and on a full machine the tapes ran empty: in 211 pictures with the quick library, in 39 with the one for handing out.
  - With the thread set to nice 0 by hand on that second library it was one picture.
  - `1486d89` puts it there by itself and lays more ahead. That commit itself has not been run in the game.
* **Where one is, in the real house:** held by hand against `civ/own/great/numbers.rs`. It has the same axes and the same insets, and all 33 stations on the seven roads, in both houses, get the hall of their road.
* **NOT seen in the game:**
  - THE BAND IN A GREAT HOUSE. Before order's piece is in, a great house has no `Look`, and the band would take all of it for the street.
  - Being looked for, hunted, left alone; somebody's end; the black house.
  - Sung verses, one's own heart, struck things in the chord, walls that have not set out. For these the core is tested and the bridge has only been compiled.
  - One line in tb/after.txt does nearly all of it (BLOOM_GREAT=1 .. band=drill); whether a verse is sung one has to wait for. It is the first thing I would do.
* **Pictures:** all thirty halls in Meridian and eleven in Kurogane (music/out/s0, s1, s2). I have looked at twenty of them closely. Below and under the square were too much the same all the time, and I have mended both. Nineteen halls of Kurogane have no sheet. Three verses by themselves are in music/out/v/solo.png, the four mixes in music/mixes/*.png.

## 3. The engine's hole

My first run in the game fell after eight minutes, signal 11 in the thread that mixes. I first told everybody the cause as if it were known. It was only a reading of the engine's source; two tries to bring it about by chance failed, and I took it back.

With a debugger it is shown now, with the engine alone (S/music/crash). If whoever mixes is held up at the copying of a slip for one or two pictures, the engine falls at the same six addresses as my run. With your doors, or with the lock by hand, the main thread waits instead. So my own fall was as good as certainly this one. Whether any fall of the *user's* was, nobody can say without the lines of that crash.

## 4. What is not there

* The Tuner turning a trumpet to whoever sings flat (idea 3).
* The feet of whoever is after one do not run on the beat (idea 7).
* The things do not use `carried` yet. Nobody calls `Bought`, `Four` or `Fetched` yet; whoever builds Pickup does that (`mill_band::says(..)`, or `ears.band.hears("fetched", who)`).
* Verses for the staff, and the names over the wireless at five past nine.
* `Mood::hook`, `Mood::dinner` and `Mood::lame` are heard, but nobody tells the band yet.

## 5. What the next one must know

* `title band=drill tape=/abs/out.wav` shows in a minute, without a world, whether the band plays. Then `band hear out.wav out.png` measures the tape.
* Measure with the library that is handed out. The quick one hardly optimises the core, and its tapes may run empty on a full machine.
* A phrase must be the same whenever it is asked for: throw the dice of the page (`p.r`) and no others.
* Where one is, is one function (`place::in_a_great_house`). Which clock a house goes by is one function (`clock_of` in mill_band.rs). Whoever adds a station gives it a hall in `place::beside`.
* No breath in the score: panting and whispering were taken out because they could be taken for something else.
* `music/lab` is a small crate of the band alone. Its target is thrown away, so the first build takes about three minutes. The tool as it is now is `music/out/band6`. For `place.rs` and the bridge files my copy is the true one; the workshop is behind it.

## 6. New files, one sentence each

* `bloom_mill/src/pulse.rs`: the beat of the house, moved by whoever is at the wheel, and what is heavy enough to have to fall on it.
* `bloom_core/src/sound/great.rs`: the band, what it is told, how loud each of its voices is, and one's own heart.
* `sound/great/tunes.rs`: the tunes, chords and verses, and everybody's eight notes.
* `sound/great/page.rs`: the words in which a phrase is written.
* `sound/great/halls.rs`: how a stroke goes, what every hall may play, being looked for, being hunted.
* `sound/great/left.rs`, `shops.rs`, `street.rs`: the halls on the left wall, on the right wall, and everything outside of the great hall.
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