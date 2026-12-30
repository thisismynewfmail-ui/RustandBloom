REPORT OF "screens", 29 December 05:18. My last hand-in is 6418e5b. My copy is clean and my games are closed.

IN SHORT
Everything one can do from the screen in a scrap works has been played by script in the running game, in both houses. What failed was mended and handed in. What is still open is listed under "NOT SHOWN" and "FOR OTHERS". Nothing I know of holds up the upload from my side, except perhaps the places that are no number (nan), which you are after.

Paths are given once. M = /tmp/claude-0/s/988394540130/scratchpad/mill/screens

WHAT WORKS, AND HOW IT WAS SHOWN (running game without a window)
- **In from the street.** On foot, with the keys, to the counter in both houses. The crosshair names each desk, and each page closes with Escape and gives the mouse back. Part `mill_door`: 0 failed in both houses (M/run_x6.log).
- **The Intake.** Sell, trade, leave without a name, keep, have back over the counter, list of prices, mercy, parts and ingots. `mill_scales`: 0 failed in both.
- **The levers.** At each station: every lever, reasons for those that do not fit, the dial, hold, let go, the red one, a jam and its ways out, the slip.
  - Municipal house: every lever of all 34 stations has been down, the copyist's included (M/run_metro.log, M/run_c3.1.log, M/run_x6.log).
  - Black house: every lever of its 32 stations but five: four of the furnace and one of the bobbins (M/run_x5.log, M/run_x6.log).
- **The Store.** Every shelf that had anything on it; a part, a head, somebody whole, plate, iron and clothes were bought; asking for the last word, trying a part against somebody. `mill_shelves`: 0 failed in both.
- **The counting-house.** Found by name, number, looks and owner; what comes next and when; had back, put together again, form nine, the hooter, the books, floors and mains, the envelope. All good in both. In the black house two checks of the papers failed with the library of 03:30; the cause is mended (see below), and this part was not played again since.
- **Keys, controller, odd cases.** `mill_keys`, `mill_pads`, `mill_odd`: 0 failed in the black house. In the municipal house keys and pads 0 failed, `mill_odd` 1 failed, for a reason of my own drill that has been put right since. The odd cases are no money, a full bag, somebody dying on the form, in a machine or under the lamp, and creative mode.
- **Following somebody.** Municipal house: 433 seconds through 14 places, 0 failed (M/c32.log).
- **Map and handbook.** `mill_map`: 0 failed in both. The handbook has "The scrap works" and "Below the street".
- **Photographs.** One set, 36 pages, at 1280x720 and in small windows (M/pics/). They brought the faults listed next.

Tests that passed:
- `life::mill::counters::{whatever_cannot_be_pulled_says_why, there_is_somebody_for_every_lever, from_the_scales_on_it_is_said_where_they_go, nobody_is_told_the_same_thing_twice, what_comes_next_comes_next}` (program of 04:43, M/tb8.log)
- `a_voice_out_of_the_store_has_nine_things_to_say` (program of 04:26, M/tb7.log)
- `every_desk_is_the_desk_of_something`, `nobody_waits_in_the_door`, `one_can_go_from_the_one_house_to_the_other`, `touched::whoever_is_a_block_is_sold` (program of 02:11, M/tb5.log)

MENDED SINCE 03:30
- 742ffb5: what has been signed stays as it was signed; the last word in the Store goes when one turns to another shelf.
- 9ae3bb8:
  - A ticket, form or slip read out of the bag lies there as the sheet it is, and no longer as a page of a book with its raw marks.
  - A voice bought in the Store says nine sentences, and no longer its lot number.
  - Words that were cut short have room, or are shown in full when one points at them.
- 5d9c89d: iron, clothes and other goods had no picture at all in the Store and on the counter.
- 236b747: the glass on the pages often showed the back of a head; now it shows the face. The drill measured 29 faces, 12 to 34 degrees beside the middle.
- edcc506, 89e3fc3: "what comes next" was wrong. Whoever was being hung up was told of the crop, whoever was in the collar was told of places for bodies, and long ways were given too short.
- 0e69f97: a full furnace says that it has to be tapped first.
- 6418e5b (with your pass): the waste bin stood behind the left half of the municipal door and shut it; it stands beside the posts now, and DRAWN is 6.

The weightiest from before 03:30:
- The whole simulation died when one went from one house to the other.
- The key before a shelf in the shop opened the bulletin board and never the Store.
- "Put back" at the collar lost whoever it was done to.
- One could get rich with cubes.
- People waited in the doorway.

NOT SHOWN, OR NOT TRIED
- Black house, furnace: only "Tap" went down in the running game, because it was full. That is mended, and the test for every lever passes, but it was not pulled again there. Bobbins, "Wound back": whoever it is for goes on before one can pull; it worked in the municipal house.
- Following in the black house: only from the scales to the Line. I broke it off so that the build of the tests got its memory.
- Buying a cube, or anything from "Odds and ends": those shelves were empty in every run. For cubes and voices there are only the tests; a likeness or a reel has not been bought at all.
- The pages were not photographed again after those mends. By script there is a picture of each thing on the shelves that were filled; "By the kilo" and "Plates" were empty by then.
- Nobody has walked in by the left half of the door since the bin was moved. `mill_door` tries it first.
- No old world has been opened with DRAWN 6.
- Trading with the keeper by speaking to them (`mill_keeper`) was only played in the municipal house.

FOR OTHERS
- **lead:**
  - The mark for the edition: the bridge has two new functions, `works_try_out` and `face_way`.
  - Open an old world with DRAWN 6 (`life::mill::once::tests::a_world_out_of_a_folder`).
  - The nan: files and lines of mine are in asks.txt, 05:10.
  - With the library of 04:14 or later, `drill=` with the parts `mill_door, mill_scales, mill_shelves, mill_wall, mill_levers, mill_odd` (`culture=2` or `3`, `at=` for single stations) plays all this again.
  - My open game used 4.2 GB after about 45 minutes and several journeys between the towns.
- **clock (nicer, not wrong):** 700 kilos are due in a shift, and 4,010 to 4,266 had gone through in the runs I looked at. So the house is never behind, and "more is due" and "less is due" change next to nothing. Something nearer to what really goes through would give the two knobs a meaning.

NEW FILE
- /home/user/RustandBloom/godot/scripts/drill_desks.gd: the part of the self-test that plays every page of a scrap works, from the street to the furnace, and asks the world after each step whether it has really happened.
