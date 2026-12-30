# house: state at the pause, 30 December 00:58 UTC

The brief is not finished. The clockwork, the table of places and the hull of both great houses are in the shared tree. Neither real house, nor anything below, has been seen in the running game yet: my build for looking waited from 00:08 until the pause and never came.

**In the shared tree** (my last piece: cf6431f, taken 00:07)
- Steps 1 to 3 of the brief: the plan with nobody in it, the table of places, the hull with its outside.
- From step 4: the two kinds of building, ground for one in new worlds, and ground for one in a capital that stands already. Capitals get one only with BLOOM_GREAT=1 in the environment.
- From step 5: the picture is told about the two real houses (bloom_godot/src/great_house.rs), and there are lamps in the edges where people fall.
- Step 6: the page docs/systems/great-works.md with all tables.

**Not in the tree: /tmp/claude-0/s/988394540130/scratchpad/copy/house, two commits**
1. cf5f081 and 1798bfb, ready. New: four large numbers over every box; smoke of a great works seen from 900 m; a capital says itself whether it was laid out with room for a great works, so old worlds are laid out as they were. The gate refused it at 00:52 only because godot/shaders/* belongs to light. It needs one line in owners.txt: "godot/shaders/great_boards.gdshader* house light".
2. 26b50c0, does not compile yet. When an old world is opened its capitals get their great works and everybody goes along (life/mill/capitals.rs, save.rs). It needs order's life/mill/great_house.rs, which was not in the tree at 00:57.

**What was checked**
- Hull, places, ways and boards: 10 of 10 tests in my workshop at 00:53, with the machines of 107734f.
- The game's own tidying of drawings (civ/ways.rs) on both houses at 00:06: no hole dug, nothing out of reach. Two posts in Kurogane fell; I moved them and did not run this one again.
- The clockwork: 11 of 11 at 23:39, but not since cobbler, harp, saddler, fitting, proving and staff came in.
- The pages: nothing wrong on great-works.md.

**What was never run**
- Any of my tests in the real core, and any in the bridge; the gate only compiles them.
- capitals.rs has never been compiled. The hundred days in an old world have not been tried.

**Next**
1. The line in owners.txt; when order is in, `takein house` and hand in both commits together.
2. `S/bin/tb civ::moves civ::own::great civ::own::machina capitals ledger docs`, once without and once with BLOOM_GREAT=1.
3. Look: mode=hall house=great2 and great3, then a world with BLOOM_GREAT=1.
4. Open a copy of S/worlds/works5 with BLOOM_GREAT=1.
5. When a great house has been seen to run with people in it, take the switch away (`stand()`).

The whole of it, with what I learnt, stands at the end of /tmp/claude-0/s/988394540130/scratchpad/notes/diary_house.md under "PAUSE 30 December". My tools are in /tmp/claude-0/s/988394540130/scratchpad/notes/house_workshop.tar.gz. The long runs are in /tmp/claude-0/s/988394540130/scratchpad/tb/after.txt. The beam, the dial, the Step and the ways in belong to street and loose, which have not begun. This report is also at /tmp/claude-0/s/988394540130/scratchpad/notes/reports/house_great.md. Nothing of mine is still running.

**New files**
- civ/moves.rs: ground for a capital that stands.
- civ/own/great/: the hull; afar.rs is what is seen from far, boards.rs where the numbers hang.
- bloom_godot/src/great_house.rs: tells the picture about a real house.
- bloom_godot/src/great_boards.rs with its shader: the numbers over the boxes.
- life/mill/capitals.rs: who moves when a capital gets its great works.

**Pictures**, all from my own viewer and not from the game
- /tmp/claude-0/s/988394540130/scratchpad/house/pic/outside_all.png
- /tmp/claude-0/s/988394540130/scratchpad/house/pic/inside_now.png
- /tmp/claude-0/s/988394540130/scratchpad/house/pic/boards.png (only a reckoned preview)