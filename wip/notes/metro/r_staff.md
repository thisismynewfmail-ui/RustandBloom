# r_staff · Staff, victims, crowd: what there is, what holds it back, who should work in the great works

Read between 84d6f0e and c186a15, 29 December, 10:30 to 11:00 UTC. `C/` = rust/crates/bloom_core/src, `M/` = C/life/mill, `B/` = rust/crates/bloom_mill/src, `G/` = rust/crates/bloom_godot/src. "Measured" = run with finished tools (`mill time`, `doll`; half optimised, machine under a load of 12) or counted in the source.
(One slip: `doll` took `--help` for a folder and wrote ten files under rust/target/quick/examples; removed at once, the tree is as it was.)

**In one breath.** Cruelty is already real here: it sits in the choice of the option and in the hands of the score, not only in the words. What is missing is appetite, memory, a hunt, and bodies one remembers: all of today's staff are man-shaped and stand beside a lever. Make the stars *riders*: stations with a real head in them that travel on rails of their own (the moon does it today). Make four walkers, let the picture alone move the simple ones, and add no new class and no new temper.

## 1. How it works today

* **Walkers.** Twelve rows say who works in a house: post, second post, make, name, temper (`Bent`), how much they like it (`OPENINGS` M/crew.rs:102-115); a house fills the first 8 + tier (:122). Each is a whole person put together on the spot (`puts_one_together` :207): trunk and head of one of three makes nobody can buy (knacker C/droid/labor.rs:432, remnant and gleaner C/droid/basic.rs:381, :386, drawn in C/droid/knackers.rs), limbs out of the Store, never two arms alike (M/crew.rs:238-271). None of the three is over 2.32 m.
* **Heads.** 19 stations are run by a head built into them (`RUNS` M/fitted.rs:31, `Mill.built` M/mod.rs:358): the station is their body. How cruel such a head is, is thrown: read off whatever mind it was made with (`takes_to_it` M/crew.rs:135, used at :336-341). A great name can turn out gentle.
* **Moved by the picture alone:** the hand over the pegs (B/station/picker.rs; `Picker` and `hand_goes` G/works_ways.rs:386, :973). It has no mind, changes nothing, follows whoever is under it at 0.7 m/s just out of reach (:1015), and is remembered.
* **How they choose.** The clockwork says what could be done; whoever has the lever weighs each option by four numbers (cruel, slow, show, care: `TASTES` M/taste.rs:46-82) against temper, liking, haste, boredom and what they think of that one (`leans` :112-122, `picks_among` M/crew.rs:349). The same humour gives `Job.cruel` 0..1 (M/taste.rs:124, M/run.rs:456), and by it the scores get nastier: longer waits, false starts, the part held up to be seen (B/station/undoer.rs:1013, :1102, :1392, :1508). This is the best thing there is. Everything new should feed it.
* **Between jobs** each has a turn every 55 s (M/crew.rs:632) and one of ten things to say (:674-686). In sight they walk up to 15 m to somebody and look up into the face (:868-911). Only "tells" does anything to anybody: fear +.05, hope -.03 (:690-699).
* **Words.** 141 lines in 27 moments for all of the staff together (counted, M/words.rs:427-622), by temper, none by person. One voice at a time on each floor (M/talk.rs:136, :519-528), heard to 26 m (:515).
* **The player** is looked at within 4.6 m (M/crew.rs:916), counted by days, by whom they have freed and what they took (`Guest` :70-88), refused a lever by whoever is sore or exact (M/own_hands.rs:551-560), pointed at with a stolen part within 7 m (M/crew.rs:947-954). That is all. Being *shown out* is read (M/own_hands.rs:552) and has a field (M/crew.rs:79), but nothing in the game ever sets it: only two tests do (M/counters.rs:257, :344).
* **Whoever is loose** is run after by whoever likes the work (.25 and more) within 16 m and 5 m of height, held by the wrists, and hung into the next empty frame that comes past within 3.4 m (M/loose.rs:206-236, :167-176, :189). Nobody calls anybody, nobody searches, there is no punishment afterwards but a shut cuff and less hope (M/victims.rs:643). Out of sight it is one throw of dice (:609).
* **Those who hang** do one of eleven things every 70 s (M/victims.rs:26-47, :299), know what comes next, make friends, learn names (`Inside` :52-85), and remember who relished it (:575-583). They beg the FIRST of the staff found on that floor, not the nearest (:314).
* **The crowd** is whoever hangs there. People of the town come to the counters: they give up one of theirs two nights out of three at most (M/crew.rs:476, M/desk.rs:518), more by day (M/routes.rs:466), and buy in the Store (M/shop.rs:277). All others come on the cart, six people a day in a great house (M/routes.rs:209), and as many as it eats while somebody stands there. The new house eats three times as many, and all of them need a name and a past.
* **What is cruel today, and how it is done:** the hurting option is picked because it is liked; the hands wait to be looked at; they tell people what comes next; whoever begs well is kept back (M/crew.rs:409), whoever begs too often gets the worst (:410, :343); bets; manners; stolen faces, arms and coats; the offer of a post; the list they are on themselves (:499).
* **What is missing for wholly sadistic ones:** (a) nothing they cause feeds them: liking grows by .0004 a job (:376); (b) no favourite who is followed from floor to floor; (c) between jobs they talk and change nothing, though every handle is there (`halt`, `not_before`, `rush`, `still` B/flow.rs:253-319); (d) no words, voice or sound of one's own: a walker is heard by its footfall (G/cast.rs:985-991), a rig has a whole voice (G/works.rs:560); (e) no hunt; (f) nothing is ever done to the player; (g) one outline for all.

## 2. Hard limits, and where they come from

1. **30 made persons on foot on the whole stage** (`most / 4`, C/life/stage.rs:914, :999; 17 and then 8 when "keep it smooth" takes people away, godot/scripts/smooth.gd:9), over 92 m measured FLAT (:32, :945): the street overhead and all floors count together and the nearest *on the map* win. Staff count; whoever is `put`, raiders and drivers do not (:991).
2. **Everybody is 0.44 m wide to whoever finds the way** (`GIRTH` C/life/space.rs:37), at most 0.36 m in radius on the stage (C/life/made.rs:1517); only height is asked for. A broad walker goes through machines and door posts. Ways go from landing to landing (M/house.rs:55), 4,500 to 20,000 cells a search (C/life/stage.rs:2748), 5 searches a step (:628).
3. **A person has 99 bones, one head, two arms, two legs** (C/body/skeleton.rs:18-44). Free to choose: the outline by hand (`Mould` C/droid/book.rs:42), length of arms, neck, hands, head (:95-105), and legs, paws, tracks, wheels, skirt or hover (:14-27). Wheels, skirts and hover take no stairs (C/droid/mod.rs:802); paws trot only with all four limbs (:737) and have only the mouth to take hold with. There is no third arm and no rail. Within 5.5 m, not over 26,000 triangles (C/droid/form.rs:445, :448); measured: 8,500 (new labour) to 22,200 (worn, dressed).
4. **No sixth class, no sixth temper.** Class is an index in 44 places in the core, `Class::Misc` is named in 20 files outside droid/; `Bent` is an index into `[f32; 5]` (M/taste.rs:115, M/crew.rs:672).
5. **A rig** may have any number of arms, bones, cords and rails, but 6 real heads (B/station/throat.rs:66, B/station/mod.rs:223, G/works.rs:434), 60,000 triangles and a painting of 2048 x 2048 (B/check.rs:153), jobs of 0.5 to 600 s (:161) with 250 deeds (M/run.rs:87).
6. **A station stands still for whoever draws it:** its distance is measured from its middle (G/works.rs:342), who is near by its room (:378); beyond 62 m it is not worked out at all (:74, :402), and its head speaks from where the neck rests (M/run.rs:538).
7. **What it costs** (measured, one moment, half optimised): picker 6 µs (25 parts, 4,007 triangles), bell 16, Auntie 73, interview 80, undoer 272 (306 parts), the moon 299 (cords are dear). A walker 40 to 47 µs an update (notes/24_android_bodies.md:69), a new body 37 to 163 ms on two tailor threads, 1.4 MB of picture, one dressed in each picture (G/cast.rs:685), 24 new looks at a time (G/sim.rs:164).
8. **Inside a works nobody `put` is left out:** `is_down_there` leaves them out only for a player on another lot (M/look.rs:245). So all who hang and all built-in heads of all floors within 92 m are on the stage; beyond 17 m they are drawn by the dozen: they travel and sway, but do not stir (G/works_many.rs:42).
9. **Guests exist only below the street:** M/talk.rs:484, :487 and M/crew.rs:941 ask for a floor under 0. In a hall above the street nobody greets, counts or catches the player.
10. **Numbers that end:** 254 stations, a station in 8 bits (B/flow.rs:20, M/mod.rs:483); 16 floors on a guest's map (M/crew.rs:82); 64 clips on a docket, 39 taken once the new row is in (B/works.rs:98, :129; `seen` M/victims.rs:60, :236); 60 lines waiting to be said (M/talk.rs:192).
11. **Two houses are written in:** `min(1)` M/run.rs:45, :56; `house == 1 && post == "book"` M/crew.rs:119, :202, :279; `BESIDE` by house (:165); the number comes from the roof alone (M/house.rs:28).
12. **A lever without a hand takes 1.6 times as long** (M/run.rs:34, :422). Forty posts for staff and twelve hands would be a slow house: let heads and riders run most of it.

**How many can live in one house:** in the books, any number. On the stage 24 walkers if they get a number of their own (3.4), 8 riders, as many simple ones as one likes, 40 to 50 built-in heads, 120 to 150 who hang. Without a wall of heads that is about 200 bodies; a full town works has some 130 today (46 on the Line, up to 60 of 72 on the wall, 20 built in, 12 staff) and forty cubes.

## 3. What has to be generalised or added

### 3.1 Five ways of making one

| way | who has done it before | what it can be | what it cannot | what one costs |
|---|---|---|---|---|
| **P** picture only | the hand over the pegs | any rig; knows where you are | think, speak, change anything | 136 lines of rig, some 160 of bridge |
| **S** station with a head | 19 of them | the whole thing is its body; options, desk, words, temper are there | leave its place; refuse you | one file (990 to 2,266 lines: moon, Auntie, undoer), rows in `plan`, `RUNS`, `TASTES` |
| **R** rider: S on rails of its own | the moon: bridge and crab run over 9 m of hall, and 2.6 s after you come near it hangs over your head, head and all (B/station/magnet.rs:334-353); the cage: place by the clock (C/civ/own/mill/numbers.rs:158) | crane, spine, any arms, any size; no way-finding, no stairs, no bumping into anything | change halls, unless a shaft is left open for it | S, and once for all 3.3 |
| **M** model in the catalogue | the three makes | walks, climbs, hunts, is talked to, hit, dressed | 3rd arm, rail, more than 0.44 m of width to the way-finder | 180 to 340 lines of drawing (knackers.rs 544 for three, paws.rs 1,028 for three) and 3.2 |
| **W** a walker drawn as a rig | nobody | legs like a crane's | fit doors, stairs, blows, clothes | do not; or one, at the very end |

**Greatest effect for least risk: R for the stars, M for those who walk, S where it stands anyway, P for the simple ones.**

### 3.2 A new walker, every place it touches
* Row at the END of `MODELS` (C/droid/labor.rs:331 [21], basic.rs:299 [22], misc.rs:54), length + 1; `homes: [NOBODYS]` (labor.rs:329) and `common` 1e-9 keep it out of streets, shops and dealers (`book::sold` book.rs:340). In the row: tall, kilos, paint, `Can`, `Mind` (knacker: aggro .80, empathy .14; for these empathy .05, self_control .9: calm people who enjoy it), jobs, price, voice. Genes: nothing, they go by class. Paws and wheels only in the service class: its macro alone takes a gear (misc.rs:63; `SECOND` in trade.rs:530, :536).
* Outline (`Mould`) if it is no man; three functions: body, painting, face; a new file has to be named on a page of docs/ (test: bloom_core/tests/docs.rs:49).
* `TINTS` C/life/makes.rs:55 [103]: how it speaks, what it keeps, three sayings or more (test :381-409). ledger/droid_*.txt by the `ledger` example.
* `OPENINGS` M/crew.rs:102; three make names spelt out at :259 and M/lives.rs:97, :98: ask for `NOBODYS` instead. "Put together out of what came in" (M/talk.rs:411) would be untrue of these: a text for each.
* Words: a table for each name; `pick` takes a list of tables (M/talk.rs:272). Voice: class x he/she/it x size (G/play.rs:374).
* **Lists that do NOT ask `sold`, and would offer them:** creative parts C/life/plenty.rs:476; the overseer's bench G/droids.rs:949, :961; nobody's heads on heaps in any street G/heads.rs:461 (the works' own three lie there today); an order by number C/life/bay.rs:1367; "the tallest there is" M/own_hands.rs:914. One filter in each.
* What comes off a worn-out one goes to pegs and Store like anybody's: for these, to the fire.

### 3.3 Riders, once for all
1. *Where it is* the core says: by the house's clock, like the cage, or out of four saved numbers (from, to, since, whom) in `Mill`, `#[serde(default)]`, the Id in `rename` (M/mod.rs:528).
2. *Its voice and ears go along:* the branch `BUILT` of `where_on_the_line` (M/run.rs:538-543) places every built-in head at every step (`hangs` M/look.rs:272). One change there, and speech and hearing follow; pointing at it goes by the doll and follows by itself (G/works_hand.rs:91).
3. *To the picture:* `Now.state` is one number 0..1 that every station gets already (`how_full` M/look.rs:210, B/station/mod.rs:226): enough for the first one. Right: `rides` (where, how fast) and `whom` (the eyes of whoever it is about) in `look::Station` and `Now`; neither is saved.
4. *Distance, nearness, eyes* from the seat of its head (`seated` G/works.rs:506) and not from the middle (:342, :378, :430); `room` as long as the rail, or it is cut off at the edge of the picture (G/mill.rs:147).
5. *Character fixed:* `RUNS` gets temper and liking as columns. *It may refuse:* a built-in head is no `Hand`, and today lets everybody (M/own_hands.rs:549).

### 3.4 File by file

| file | smallest way | right way |
|---|---|---|
| M/crew.rs | a second `OPENINGS`, chosen by the house | openings, count and standing places come from the plan of the house; no `8 + tier`, no "book" |
| M/taste.rs | a row for each new option (test :136) | `fed` in `Humour` (idea 2), weighed in `leans` and `cruel` |
| M/victims.rs | :314 nearest instead of first | `alone` (:315) by distance: with somebody on each floor nobody is ever alone, and nobody gets away (:601, :609) |
| M/talk.rs, words.rs | table by name; depth and floors out of the plan (:333, :459) | one voice for each hall of a floor, two in the nave; guests by "behind the public doors" (`only_looks_in` M/house.rs:36), not by height |
| M/loose.rs | 40 m, and two may go after one | the hunt (idea 3); `Loose` saved in `Mill` instead of only in the ear (M/talk.rs:145) |
| C/life/stage.rs | :991 staff of the watched house come first, uncounted, at most 24 | and inside a works a metre of height counts as three on the map (:945) |
| M/run.rs, house.rs | a third and fourth number where `min(1)` stands | houses in a list; whoever adds one adds a row |
| old worlds (M/run.rs:150-180) | let the old twelve and the old heads go first, by hand | when a plan changes, heads of stations that are gone are dropped from the books (:160) and stay behind with a berth that leads nowhere, and staff whose post is gone have no lever: send both to the nearest town works, or up the Line |
| tests | M/lives.rs:85 (8 to 12, one soft, one sour), :329 every lever, :361 every stair, by house | nobody who was born may change by a hair: dice of their own (`by_other_dice` M/crew.rs:185) |

## 4. Who works there, and what would make it unforgettable

Rules for all of them: grown faces only. They touch wrist, hand, collar, hair, shoe and frame, nothing else. A face comes no nearer than an arm's length. Straps over shins, forearms and shoulders, knees together. Nothing under a floor has eyes. No line that can be taken in two ways.

**1. The Tappers** (P, 16; simple; on the Line's own rails, on every level). A trolley as large as a cat between two frames: brass ear, hooded lamp, a hammer as long as a finger. Nobody in it.
It rolls from frame to frame, taps the iron beside each ear twice, and listens. Who answers is passed. Who keeps silent gets a third, harder, and the lamp. When somebody is loose all of them start at the far end of the hall. *It wants an answer.*
Hurts: two clicks are what survivors freeze at for weeks (`Marks.chain` M/victims.rs:239); here one hears where they learnt it. Takes: `Track::frame` (B/track.rs:55) by the clock, nothing saved, and a little fear for whoever hangs at that metre.

**2. The Barrows** (M, service, wheels, 8, one to a floor; simple, but alive). A board that stands up, straps, two arms down to the floor, a lamp on a mast, a lift-boy's cap on a grille.
Fetches whoever cannot hang any more. Takes every joint in the floor on purpose, and stops where they can see their own arms go by. "Second floor: hands, gloves, and whatever was in them." *Wants to be asked how far it is.* The answer is always "Nearly."
Hurts: shows them round the house as if it were a department store, and they the goods. Takes: `Gear::Wheels`; carrying works for whoever cannot walk and weighs under 110 kg (`portable` C/droid/mod.rs:746, `Berth::Held`); no stairs, so one to a floor, or the lift.

**3. The Glassmen** (M, labour, 10 to 12; they have the levers). Two metres sixty, so thin that one sees the wall past them; arms down to the ankles, for a lever at either end of the station; an apron of number plates; and for a face a round looking-glass in a brass ring.
They bend down and hold it before whoever is in it, who sees themselves as they look at that very moment. The last face stays in the glass until the next one. One word: "Look." *They want the eyes open;* whoever shuts them is waited for.
Hurts: one has to watch. Takes one hook, and it is the cheapest great effect in this report: a living face is painted in one place (`face::paint` G/rig.rs:335; the first coat :154), any other's mien is to be had (G/cast.rs:464), so `wears: Id` in `Puppet` (C/life/stage.rs:141).

**4. Fetch** (M, service, paws, two: head of the west stairs, the gate). A hound of plate as high as a table; its muzzle is a padded clamp made to measure for one wrist; a bell at the collar without a clapper.
Lies across the top step. If nobody has run for a day it goes along the Line at night and opens one cuff itself (`Inside.cuff`). Then it lets them get as far as the last door; they are to have seen daylight. Says nothing but metres: "Forty." "Twelve." "Two." *Wants them to run again.*
Hurts: walks them back by the wrist, past everybody. Takes: paws trot, climb, and run 1.45 times as fast as an ordinary one (C/droid/misc.rs:99); one clip for the muzzle; idea 3.

**5. The Matron** (R, one for each of the two uppermost floors in the west; a star). A spine of four metres out of a rail in the ceiling, a hood as wide as an umbrella with a lamp in it, a real head under that, six thin arms: comb, cloth, lamp, pen, two hands.
Goes backwards before the queue, face level with whoever is next; combs, straightens collars, wipes off the oil. "There. Now you look like somebody." "Whom would you like to go before you? Take your time. They can hear you." When you come in the hood turns. *Wants to be thanked;* and whoever thanks her is kept, to do it again.
Hurts: everybody has to give her a name, and she tells the one named who said it. Takes: a station with five options of its own (tidy, whose name, who first, hold the lamp, thank you).

**6. The Pointsman** (R, one, under the roof, in the marshalling yard). No legs: he hangs by a wheel; eight arms out of open ribs, each with the lever of a point grown into it; a railway clerk's head with an eyeshade.
Throws all points at once, on the beat. Now and then he stops a track and asks two who hang side by side: "You, or the other one?" Takes the one named, or the one who spoke, or both: nobody finds the rule, for there is none. *Wants the night on which nobody answers.*
Hurts: friends (`Inside.friend`) are made to choose; and he rings the bell for the ransomed when nobody has paid (`the_bell_rings` M/talk.rs:491): a hundred hopes, and then the next name. Takes: the order at the gate, `to` of a token, one flag for the bell.

**7. The Tuner** (R, one, high in the nave). A ring of ribs that opens and shuts like a bellows, four batons of bone, eight ear trumpets, no eyes.
Beats time for the house. Holds a press with a raised baton for as long as those below hold their breath, and lets it fall. Turns a trumpet to whoever is loudest: "A little higher. You had it a moment ago." *Wants one night without a wrong note.*
Hurts: whoever cries off the beat is done again. Takes: `not_before` on the beat (B/flow.rs:259, :574); a score knows its hurts seconds ahead (`Going.hurts`, read in M/deeds.rs:113), so the music can wait for them.

**8. The Tailor** (R, one, along the fronts of the east, and at the counter of Pickup). Five tapes on drums run out of her sleeves by themselves; shoulders of needles; a book of samples as long as a man.
Measures whoever has been ordered: height, shoulders, arm, head, and never anything else. Hangs the drawing of what they are going to be before them, life-size; asks which colour they would like, and notes the other. "A little long in the arm. We'll see to that." At Pickup she hands it over, says who it was, and measures the customer with a look. *Wants compliments, from the thing.*
Hurts: she shows them. Takes: the drawings of the goods, chosen by `Job.kind`; the orders of whoever builds those.

**9. Underfoot** (P, then R; four, under the solid plates of the galleries). Flat as a tray, on a rail below the floor; twelve long fingers that come up through slits; ear trumpets, no eyes, ever.
Goes a step behind whoever walks and taps their own steps back at them. Who stands still too long feels a finger at the sole of the shoe. Whoever is loose is held by the heel until Fetch is there. *Wants somebody who stays.*
Hurts: nobody is ever alone up there, and whoever stops is counted. Takes: the picker's rule upside down (G/works_ways.rs:1015); to hold somebody, one line in M/loose.rs.

**10. The Notary** (M, basic, two: by the last door in the west, and beside the Intake for whoever comes to ask). An old man with a writing desk for a chest, flap, drawers and all, and on his back a rack with six faces.
Takes down last words in triplicate, reads them back for corrections, promises to send them, files them. When somebody asks after one who is gone he takes that face off the rack, puts it on, says the words in their voice, and holds out the receipt. *Wants a sentence he has not had yet.*
Hurts: they compose it for him. Takes: `wears` again, with the head on the ticket (`Ticket.head` M/mod.rs:242); `dear` and `word` (M/victims.rs:77).

**11. The Two** (S, one, the last bay before the fires). One trunk grown out of the wall, two heads, three arms. The left head cannot bear it, the right one cannot get enough, and the arms are the right one's.
The left one talks to them, softly, and means every word: "Don't look at the hands. Look at me." It asks to be forgiven, beforehand. *The left wants forgiveness, the right wants the left to look.*
Hurts: one is comforted by the body that does it. It is the only mercy in the house, and it has no hands; a player who takes the right head out of its collar has done something. Takes: two heads as the Twins have (B/plan.rs, "shredder"), fixed tempers, a line for each head and not for the first awake (M/talk.rs:275).

**12. The Foreman** (S, later R; one; he is the cabin on stilts). Legs like a beast's forelegs on two rails, six lit windows with iron lids, speaking tubes for a mouth, two crane arms. His head is in the ceiling over the master desk: you stand inside him.
Shuts five windows to see better with one. Holds a frame over the ladle while he thinks about it aloud. Tells you quietly which lever he would take, and writes down which you took. *Wants the books to balance; since you came, to be told that he was right.*
Hurts: nobody is told what he has decided. Takes: first a cabin of the house's own blocks with a rig round it. Walking comes later: the cage already carries the player and puts aside whoever is in its way (G/works_cage.rs:66, :73).

### Eight ideas, and what each would take
1. **One to one, all the way down.** At the scales one of them takes a fancy to somebody and is there on every floor until the end. `Ways.keeps` (M/crew.rs:47) is dropped today when the job is done (:378): let it stay, follow the token's floor, and weigh in `a_moment_of`. One saved Id. For riders a rail through the storeys.
2. **Fear is what they live on.** `fed` rises by the fright they cause (M/victims.rs:479, :558) and falls by the hour. The hungry take the slow option, haunt gates, open cuffs; the full are bored, and invent. After a quiet day it is worse for the next one. One saved number, one term in `leans` and `cruel`, one test.
3. **The hunt is a feast for the whole house.** The Line stands, lamps go down floor by floor, Tappers begin at the far end, Underfoot taps where they are, Fetch counts metres. Whoever hangs is asked where they went, and tells, lies or is silent, as they are. Everybody sees them come back. A saved `Loose` with the last floor, a role for each make, an end. Needs stairs and landings in the plan of the house.
4. **Looking makes it worse.** `watched` already tips the choice to show and cruelty (M/taste.rs:119, :125), and the picture already knows whether you stare (G/works.rs:380-385). Carry that to the core: watch, and they perform, turn them to you, ask "This one, or that one?"; turn away, and they lose interest and are quick. The only mercy a visitor has is not to look. One more thing the bridge tells the core, one weight, one question in the talk (M/ask.rs).
5. **Whoever is put into the body becomes like the body.** The Matron was somebody. Take her head out and the hood hangs dead; put a kind one in: the first day it weeps, the second it combs, the third it asks for a name. Liking creeps toward the column in `RUNS` every night (`the_crew_by_night` M/crew.rs:439). It is the one thing about the staff that a player will tell others.
6. **Out by your own arm.** Something that lifts the player exists (`Event::Carried` C/life/stage.rs:123, used by a beast C/life/beast.rs:733, done by G/play.rs:2220). A sore one takes you by the collar, carries you along the whole Line past everybody, sets you down in the street, and sets `Guest.out`. No harm, a day's ban.
7. **Names go round.** Those who hang warn each other: "If it is the one with the glass, keep your eyes shut." The staff remember what worked on whom. Months later a survivor hears that voice at the back of a shop (`Marks`, M/victims.rs:231, keeps today who signed, not who did it).
8. **The list is yours.** From the master desk the player can write one of them on it (`is_on_the_list` M/crew.rs:487). They have three days, know it, and are very polite. Then the Matron combs them.

**In what order:** `wears` and the Glassmen; riders (3.3) with the Matron; the Tappers; the stage's number for staff; Fetch with the hunt; then the rest, the Foreman's legs last.

## 5. Open questions, with a recommendation

1. *Do the town's three makes work here too?* No. They stay in the towns; here nobody but these twelve and heads that run stations.
2. *The same twelve in both capitals?* The same posts and rigs, drawn twice by `house` as every station is; other names, tempers and manners (Meridian talks, Kurogane is silent). Twelve more would be twelve half ones.
3. *May they lay hands on the player?* Yes: lift, carry, put out, bar for a day. Never hurt; never in creative.
4. *Do they wear out and go up the Line themselves?* Yes, that is half of what they are. But nothing of theirs on a peg, in the Store or in an order: straight to the fire.
5. *Is one of them kind?* Only the left head of the Two. Mercy comes from the player, from those who hang, or not at all.
6. *Are those who hang still offered a post?* Not here, or the staff would no longer be found nowhere else. Letter S means idea 5: a body wants a new head.
7. *Who sets the beat?* The Tuner; the master desk overrules him, and he lets one hear it.
8. *Is the master control room inside the Foreman?* Yes, but the room comes first: blocks, desk and screen by whoever builds that; windows, voice, arms and later legs belong to the staff.
9. *May they be seen in the creative menu and on the overseer's bench?* On the bench, yes, to look at them; not in shops, streets, heaps or orders.
10. *How many on foot?* 24, outside the thirty, and 12 when it has to be kept smooth: the levers then run as they do where nobody is looking.
