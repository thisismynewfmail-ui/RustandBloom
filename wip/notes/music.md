# Report: the music (builder "music", 29 December, 15:24 to the end)

## 1. What is there now

**In the shared tree** (all through the gate): `ba3541b` the clock · `a8dc9d9` the core: band, score, tool, tests, page of the book · `103ada3` the bridge: the band in the game · `85731a2` the alley, and a weakness of the engine kept out of the way · HANDIN5.

**The house has one beat** (`bloom_mill/src/pulse.rs`): 1.165 s, moved by whoever is at the wheel (.9 to 1.4), with the gears of 72 (bar 2, cup 4, storey 8, phrase 16, stroke 128, hurried 96, hinge 64, tap 512). `check::station` finds a fault in any machine of the great houses whose heavy blows do not fall on it.

**The music is made while it plays** (`sound/great*` in the core). Ten voices (ground, heart, iron, points, pipes, choir, bow, box, horn, drums), fifty instruments built out of what there is in such a house (struck iron, bowed plate, bellows, pipes, tuning forks, a comb that lacks a tooth, a barrel organ, a hurdy-gurdy that rattles; for the black house glass, shells, wire, iron skins), half a beat at a time, no files, no memory to speak of. It costs 30 to 40 thousandths of one core (measured on a quiet machine; 70 to 150 when forty programs want to run).

**The score**: thirty halls in two houses, made of one tune. HOUSE hangs down from its fifth and climbs to the seventh, the iron, and nobody leads it home; turned over it is MADE and comes home; in three its first notes are HUNG, what those sing who hang there; OUT is its last bar with one note more. Besides: STAFF, FIRE, WAIT and TRIO (the waltz at the counter), ROW, TEETH, DESK, LAMP, NURSE. Every hall has its own hands, its own figure by which one knows it with one's eyes shut, its own rhythms, four to eight phrases that nobody else has, and over each of them stands what it is meant to do to whoever hears it. A stroke has a form: the walls (six ways of walking them out, then four beats in which they hang there, the fall, one knock, a beat of nothing), settling, two phrases of work, the blow on beat 64 after which the choir is broken off and the whole house stands a semitone lower, the verse, one more of work, gathering, a bell on beat -4. In between somebody makes up tunes on the bones of the great ones (`Page::spun`), and nobody plays anything twice alike (`varied`).

**It follows**: which hall (`place.rs`, by the letters and measures of 72; in a town by the machine one stands beside), how deep, what is at work beside one (it steps back behind that), what comes down within three seconds (the band falls with it: the press is its drum, and before the greatest everybody holds their breath for a beat), who hangs within 34 metres (they are the choir; whoever rides past nearest hums the tune, each in the voice of their class and as high as they speak; whoever is hurt stops in the middle; the note of whoever has ended nobody takes for eight bars), alone, looked for, hunted (four ways of it), in the lift, somebody one has brought there oneself (seven of their eight notes, nearer and slower), somebody's end, somebody's getting out, the hooter, a stop (it runs down, then there is next to nothing), something bought, fetched (the eighth note), four o'clock, day and night. New halls come with the next bar, a hunt with the next beat.

**Outside** first the beat through the ground, then the chimneys with the house's tune so slow that nobody knows it for one, then voices; the town's own music goes on until one is within fifty metres.

**In the towns** the band plays the same halls without the stroke (`Band::of_a_town`), and **before the game** an overture of eight phrases, two ways of it, for either house. Both only with `band=1` on the command line: whether you want them for everybody is one word in `works_band.gd` (`_band.towns`).

**The ear** (`examples/band`): `play` a file, `sheet` a picture with numbers, `all` halls, `notes`, `hands`, `time`, `walk` through a great house by its real places.

**Three finished mixes** in `music/`: `1_from_the_street_to_the_fires.ogg`, `2_the_black_house_hunted_and_out.ogg`, `3_the_small_rooms_and_pickup.ogg`, 2:10 each.

**The page of the book:** `docs/systems/music.md`, linked from the README of the docs.
