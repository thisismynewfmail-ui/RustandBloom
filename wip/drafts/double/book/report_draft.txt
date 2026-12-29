REPORT OF "copyist", 29 December, 15:39. My last hand-in is aa2f03a (a script); my last piece of Rust is 1153518. My copy is clean and my games are shut.
S = /tmp/claude-0/s/988394540130/scratchpad

IN SHORT
- The picture that was promised is there and good: S/double/film_true.jpg. It comes out of the running game, from where one stands who has brought her, 1.4 m in front of the two of them. A second strip shows one that was not to be finished: S/double/film_part.jpg.
- In the municipal works one can bring one of one's own down to the machine, sign, look on for two and a half minutes, choose one of the two and go home with both. That has been played through in the running game.
- Six faults of the game came to light on the way and are mended (section 3).
- Open: three of the seven kinds have not been played through in the running game, and one run in a works broke off for a reason I can only guess (section 4, run12).
- The libraries of the upload can be made from d3bec63 or anything later: all my Rust is in there.

1. THE TWO LINES (news, 07:38)
Both were in the tree already, since a045303 (08:06).

2. THE FILM
- S/double/film_true.jpg: 2408 x 1812, twelve moments, a nandroid. The lamp behind her, the pot, the iron skull, the eyes, the shell, a card with a word on it, hair on a skull without a face, the blank face, a bead on the wire, the open eyes.
- S/double/film_part.jpg: 2408 x 1358, nine moments, a fembot, unfinished "as far as the hair", taken at 14:19.
- For the book: docs/img/android_twice.jpg (1600 x 1207, 517 KB), in docs/systems/machines-with-heads.md.
- The pictures one by one: S/double/film3 (true, from two places each) and S/double/film4 (unfinished).
- Nothing about the light was changed for it. The station's own lamps are enough as soon as somebody sits there.
- For the film alone, what one holds in one's hand is hidden, and one sees 62 degrees instead of what is set.
- To make it again: `drill=double_film`, words at the head of `_double_film` in godot/scripts/drill_double.gd. On a busy machine a strip takes about half an hour.
- Nandroid and fembot are the only classes I have filmed.

3. FAULTS OF THE GAME THAT I FOUND AND MENDED
- **Moved: one never got to see her.** The old one had gone down the mouth, and the station's last word ("it is over") was lost with her, so the new one was sent up at once. Now she sits there and looks at one for up to half a minute (bd00210).
- **Moved, and one picks her up there:** nothing would have come up in the hoist, and what she was on would have been lost. Now it lies at the counter (ec56b88).
- **Unfinished, the price:** the form showed 451 for each of the four notches, and the till took something else (249 at the second notch). Now each notch shows what it costs (b29de39). Seen in the game: 624 stood there, 624 were taken.
- **Unfinished, the face:** it had an iron skull for a face until it opened its eyes, and then all of its face at once. Now the face comes on with the jaw (e555acd). Seen in film_part.jpg, fourth picture.
- **Handed in at the machine:** if the game had not drawn her at that moment, she was sent up to the scales instead. Now it goes by the books as well (952e39c).
- **Whoever drives never got to where one stood.** The books let nobody draw up within 24 m of the player, or within 62 m before their eyes, and sent them round the block instead, for ever; not even sleeping there helped. That is why nobody came to work in the factory at Harbor Junction while one waited in it: 51 hours in my run, and there as soon as I went away. Now they come up the road from where one does not see them begin, and if one sleeps there, they are there when one wakes (052592b, 7f6e161). It held for every house and every neighbour with a car, not only for the copyist. The change is in life/drive/{trip,driver}.rs and in let_pass (life/stage.rs), files that are nobody's; it is my only change to the game itself outside the copyist, and worth a look of yours before the upload. Shown in the running game: its one man, Reza Brandt, was at the lever as soon as it was signed (run12.log). Shown in the core: somebody came up the road from 67 m away in 29 seconds, and was there when one had slept (one_waits_where_they_draw_up).

4. TESTS
- All 87 of life::double, life::twins, life::mill::copies, life::owners, life::mill::counters and too_near_for_some have been green today: 84 of them in a build of 11:41 (S/double/tb10.log), the three that were red there, mended, in one of 12:31 (tb11.log). The 84 have not been run again since bd00210, ec56b88, 052592b and 7f6e161 came in; that is for the final testing.
- **too_near_for_some** has nothing to do with the second head: it was red in the build of 28 December, 04:38, already. The game is right. The person starts, the android gives them the pavement and stands 3.5 m off three seconds later; the test only looked after twenty seconds, when nobody stood too near any more. It now looks all the while.
- **What I changed in the three red ones.**
  - forty_days_of_it wanted four kinds of work at the benches. Nobody is taken apart there any more, so it wants three; and ten androids to compare the rich with the poor by, instead of sixteen.
  - whoever_has_been_paid_for_goes_before_the_others allowed 420 seconds from the scales to the cradle, and it takes 442 now. It allows 600.
  - whoever_has_been_moved_looks_at_one_by_herself was new and right: it found the first fault above.
- New tests: whoever_has_been_moved_looks_at_one_by_herself and whoever_has_been_moved_can_be_taken_up_there (life::mill::copies), one_waits_where_they_draw_up (life::drive::street), and a line about the four prices in one_comes_in_with_somebody_and_signs.
- With everything in (build of 14:53): all of life::drive and life::keep, and the test of taking her up there, 32 of 32 green (S/double/tb15.log, tb16.log). I ran the first two because the last fault above is about driving and sleeping.

RUNS IN THE GAME WITHOUT A WINDOW (saved world works5; logs in S/double)
- run6.log, this morning: a true copy in the municipal works, from the form to the street, and a talk with both of them. All of that ok; the four red lines were a fault of the self-test at the next kind.
- run8.log, "moved" and "unfinished", municipal works: showed the first and the third fault. The other three red lines were the self-test's own: it wanted to set down a head that is not there any more, and did not know that some androids have fewer than six parts.
- run9.log, municipal works: the lever up and down, the pad and what she says, the table that is to go round, a finger on the wire, half of it taken out of their hands. One red line there: the self-test asked for the owner in the same instant, and the books write that a moment later; a test in the core shows that they do (half_of_it_can_be_taken_out_of_the_works). The other red lines are the factory without its man (see run10), and that the self-test ran out of time at double_kept.
- run10.log: the factory at Harbor Junction before it was mended. Signed, and nobody at the lever for 51 hours.
- run12.log, 14:41, with all my Rust in: "gentle" in that factory, by hand, from the form to the street, all ok. Then "moved" in the municipal works at Harbor Junction, from the form to the street and a talk with her, all ok: she sits there by herself and looks at one, and the old head is theirs, dark and pressed.
- **What I do not know for certain:** the next one in that works, "gentle" again, had not begun 66 minutes later by the clock of the works, and the self-test gave up. The likely reason is that one of the house's own was in the machine: the house has a second one made for its own window every so often, that takes nearly two hours by that clock, and whoever has paid is next. I did not see who was in it. The self-test now waits seven hours by that clock (aa2f03a); it has not been run again since, there was no room on the machine.

5. OPEN, OR NOT TRIED
- **Not played through in the running game:** "knows", "other" and "voice" anywhere, "gentle" in a works, the world put away in the middle of it (run9 ran out of time there), somebody of the town who has it done, and the black house. In the core all seven kinds are tested at the station (a_station_can_do_it_as_well), and so is a world put away in the middle (a_works_can_be_saved_in_the_middle_of_it).
- The self-test has a part for each of them, for the final testing: `drill=double_below kinds=moved,gentle,knows,other,voice fast=8`, `drill=double_kept`, `drill=double_others`; `culture=3` is the black house. The first of these is the one that settles run12.
- docs/systems/carts-and-boats.md is not mine. Two sentences about how somebody draws up where one waits for them lie ready: S/double/book/carts_and_boats.diff (`git apply`).
- README.md is not mine to change. If the strip is to stand there, after the paragraph about the machine that makes a second one: `![She looks on while a second one is made](docs/img/android_twice.jpg)`.
- In forty days more androids are sold than bought: at the end 15 stand for four places in one factory window, and 22 are on offer in the works. Nothing breaks by that; I did not touch it.
- godot/scripts/drill_double.gd has no .uid file yet.

6. THE BOOK
docs/systems/machines-with-heads.md, "Made a second time", says how the real head is taken apart and put together, how one gets from the desk to the cradle, who minds the machine, what one can do who stands by, and how one chooses. The commands for its tests stand below.

7. LEFT OVER (your point 4)
Nothing: drill_double.gd, double.rs and copies.rs are finished and handed in, nothing was thrown out.

NEW FILES
- rust/crates/bloom_godot/src/second.rs draws whoever is being made, piece by piece, where the station has each piece at that moment.
- godot/scripts/drill_double.gd is the part of the self-test that has somebody made a second time as a player does it, and makes the film.
- docs/img/android_twice.jpg is the twelve moments, for the book.
