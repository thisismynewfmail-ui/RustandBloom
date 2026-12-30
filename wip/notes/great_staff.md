STAFF: stopped by the pause (news 00:57), NOT finished. The bodies are in the tree. The core and the picture of the twelve are only written: they have never been before a compiler, and no unit test of mine has run, not even those of the rigs. Everything stands in the diary: S/notes/diary_staff.md, at the end, "PAUSE 30 December" (S = /tmp/claude-0/s/988394540130/scratchpad). I wrote no S/notes/reports/staff.md; this and the diary are the report. Nothing of mine is running, and nothing stands at the gate.

**TWO THINGS THAT CANNOT WAIT**
1. **Great houses in the shared tree show four of them in the wrong place** (read from the numbers, not seen in a picture). Both Matrons, the Tailor and the Tuner stand where their plinths stood, and take that floor for their rail. So the Matrons and the Tailor hang through the floor, and the Tuner hangs 1.5 m too low over the walk to the mast.
   - It concerns only BLOOM_GREAT=1 and the trial with house=great2|great3; towns are not touched.
   - My second piece puts them on their rails. If great houses are to be shown before that, take matron::MAKE, tailor::MAKE and tuner::MAKE out of station::ALL, and the plinths are back.
2. **underfoot.rs breaks the lead's rule of 00:55.** A finger can come up between the feet, and the heel hold goes up to about 26 cm, which is above the ankle. It is in the tree, but nothing in the game uses it yet. The mending and its test are step 1 in the diary.

**IN THE TREE (2cdcc9f, 00:42; the gate's check passed)**
- **Rigs**, bloom_mill/src/station:
  - tapper.rs: goes along the Line and taps beside somebody's ear.
  - underfoot.rs: what is under the plates.
  - matron_kit.rs: what those who ride have in common.
  - matron.rs, tailor.rs, tuner.rs: these three.
  - tailor_sheet.rs: her 23 drawings.
  - foreman.rs: the cabin from outside.
- **Walkers**, bloom_core/src/droid:
  - staff.rs: Glassman, Barrow, Fetch and Notary, and somebody's living face in the glass.
  - staff_habits.rs: what two of them do of their own accord.
- **Besides:** their rows in the book, the ledger, sayings, sounds, halls and tastes, and docs/systems/who-works-there.md (short version). They are for sale nowhere, lie on no heap, and move nobody's dice.
- **Seen:** the lead has taken all twelve sheets. `mill check` finds nothing wrong with five rigs. The Matron's comb stays 6 to 7 cm short in `tidy`; that is mended in my copy, not built since.

**IN MY COPY ONLY** (S/copy/staff, HEAD d2ec401, and three uncommitted lines in matron.rs)
- **New in bloom_core/src/life/mill:**
  - staff.rs: who works where, hunger, favourites.
  - riders.rs: those who ride, whom they go to, "this one, or that one?", the Pointsman's question.
  - staff_seen.rs: what they do by the books and before one's eyes, and their own number on the stage.
  - hunt.rs: somebody is loose; out by the collar.
  - staff_words.rs: 1,078 lines for both peoples.
  - staff_self.rs: what each knows of itself, and how it answers.
- **New in bloom_godot/src:** works_staff.rs, which draws those who ride, the Tappers, Underfoot, the Foreman and the glass.
- **Hooks** in 12 files of the core and 6 of the bridge.
- **Checked so far** only by my own scripts for calls, visibility and fields.
- **At the gate** it stood in line from 00:49 and was never taken along, most likely because it has the same lines as order's piece.
- **Built but not photographed:** the older, greasier Barrow the lead asked for.
- **Tests for after order's core:** S/mill/staff/later/staff_tried.rs.

**NOT TRIED**
- Any look at them in the game or in the trial hall.
- What they cost in a step.
- The core's tests that go through every model (forms, pressing, gaits, holding), with the four new ones in.

**NOT WRITTEN**
- Lamps going down in the hunt.
- The player putting one of them on the list from the master desk (the function is there, nobody calls it).
- A survivor stopping at a voice in a shop (only the text is there).

**NEXT**
1. Mend Underfoot, with its test.
2. When order is in: `takein staff`, settle, hand in, mend what the compiler says.
3. Run the tests named in the diary.
4. Look at them with WITH=staff in the trial hall and in a town, then with BLOOM_GREAT=1.

**BEST PICTURES** (S/mill/staff/pics)
- strip_matron_tidy.png: the Matron combs somebody.
- sheet_glassman.png: a frightened face in the glass, on the right.
- sheet_foreman.png: his windows by night.