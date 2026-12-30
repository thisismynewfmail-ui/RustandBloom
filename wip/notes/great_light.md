REPORT OF "light", great works (30 Dec, 01:12, at the pause). NOT FINISHED. S = /tmp/claude-0/s/988394540130/scratchpad.
Everything the next one needs is in S/notes/diary_light.md, under "PAUSE 30 December". This report is also at the top of S/notes/reports/light.md; the older report of that name is kept below it and in S/notes/reports/light_29_december.md.

IN SHORT
- Five packages are in the tree (1ef4c99, d5d5a8b, 6cb9e83, e1253ff; the second and third went in together). A sixth lies in my copy, S/copy/light, as commit e98b7c2. It was still waiting at the gate when the pause came and has never been compiled.
- Seen in the game so far: only Meridian, only in the trial hall, and only with the library of the first three packages. There is no picture yet of Kurogane or of either real house.
- One of my tests is red in the tree, and I have run none of the bridge tests.
- I have not checked that today's works look as before: not one before/after pair was made.

HOW FAR THE BRIEF IS
1. **Trial hall:** it stands and prints laps and triangles. Views 3 to 7 and four of the six moments of the fall are shown for Meridian. View 13, the last two moments and all of Kurogane are missing.
   - Does the shadow on the wall come from somebody: yes, seen in the game.
   - Does one feel seven metres: yes in my previewer, not judged in the game.
   - Does one hold one's breath: not judged.
   - Lead at 00:55: "Now one sees who falls. Go on with the real houses."
2. **What makes it affordable:** built and in the tree: coarse forms, one light to a hall, three millwrights, turns, no doll for whoever is far off. I left out the coarse figure for the first seconds, because it would take as long to make as the real people.
3. **Air:** in the tree. Black distance and beams are seen; I could not make out the bank of smoke in the pictures.
4. **New things:** all in the tree. Wet floor, slanting light, the great shadow and embers are seen; the windows over the town are not.
5. **Ideas:** all but one are in the tree. Breath, blow, blackout, glass cases and the fire over the ladle have not been looked at. Still open: the flame in the stack that rises while a furnace is tapped.
6. **Today's works:** only the script for the comparison exists (S/light/cmp.sh).

The tables for two are on their rails and in the tree, but not yet seen. The pages great-works.md, speed.md and scrap-works.md were brought along; the measured numbers are not in speed.md yet.

MEASURED
Trial hall, from the bridge on -28, finery 2, 960x540, 146 pictures, the thread's own time, machine shared with others.

| | measured | budget |
|---|---|---|
| works | 4.8 ms | 5 |
| people | 3.8 ms | 4.5 |
| draw calls | 403 | - |
| triangles | 1517 thousand | 2.2 million |

Not measured: anything on a graphics card, the same view without the coarse forms, or today's works.

TESTS
- **Crate of the machines** (fall, hall, coarse, ways, ride; 00:19): 24 of 25 green. Red since 23:05 is coarse::a_machine_is_a_fraction_of_itself_from_afar: the hanger keeps 0.04 of its sides at 13 cm and the test wants more than 0.05. I changed that number without running it. Whether the form or the number is wrong is not known, so do not simply lower it.
- **Bridge:** fourteen tests stand in the files I work in, and I have run none of them. The gate has compiled all but the one in mill_air.rs. S/bin/tg can run them now.

WRONG IN THE TREE UNTIL THE SIXTH PACKAGE IS IN
- In s2 to s4 a bell over the bridge loses the beam it had in s1. The likely cause, reasoned from the code and not proved, is that the lamps at the hooks use up the 256 cards. At 00:59 I told the lead this was mended at the gate; that was too early, and I have corrected it in asks.txt.
- From the code, not seen: down a pier of the real houses people hang with their backs to the gallery, the second ladle carries no fire, and Kurogane's slit has panes it should not have.

NEXT
1. Take in, then hand in e98b7c2.
2. Copy S/light/p7/*.gd into godot/scripts (the studio then stops waiting for people who are never dressed; not run yet).
3. Settle the red test with S/light/see/forms.sh.
4. Build the library and run the bridge tests.
5. Look at both real houses with S/light/session.sh and S/light/cmdR.
6. Compare today's works before and after.

LEFT AS IT IS
Nothing of mine runs or waits any more. S/copy/light/target (1.2 GB, my build of the crate) is still there because the copy was to stay as it is; it can be removed at any moment.

NEW FILES (bloom_godot unless said otherwise)
- bloom_mill/src/coarse.rs: every model without what is finer than a grain.
- bloom_mill/src/fall.rs: the stroke of a wall as a law, and which wall moves when.
- great.rs: what the picture has to know of a great house, and how far one sees in it.
- great_far.rs: whoever is far off is made up without a doll.
- great_shade.rs: the one great lamp with a shadow.
- great_stroke.rs: what one hears and sees when a wall moves, with breath and blackout.
- great_window.rs and great_window.gdshader: what the street sees of whoever goes by.
- mill_embers.gdshader: embers through the whole hall.
- mill_shaft.gdshader: light that comes in slanting.
- studio_hall.gd: the hall and its great views in the studio.

PICTURES THAT SHOW IT BEST
- /tmp/claude-0/s/988394540130/scratchpad/light/pics/meridian_0052/a1.png, below right: between the wheels, everybody under a lamp of their own.
- /tmp/claude-0/s/988394540130/scratchpad/light/pics/meridian_0052/s1.png: from the bridge and from the gallery, four beats before the fall.
- /tmp/claude-0/s/988394540130/scratchpad/light/pics/meridian_2320/m_b.png: the round window with the shadows of whoever hangs there.