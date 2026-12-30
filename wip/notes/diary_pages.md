# Diary: pages (somebody in a thing; the common ground of all that is made in the great works)

Copy: S/copy/pages, made 29 Dec 16:55 from 8876fca. Brief: notes/metro/briefs/pages.md. Contract: 73_goods.md 2.0, 5, 6.

* 16:55 Read: common, brief, 70, 71, decisions, 45, 73 whole, r_products. The tree is closed for the second upload (tb/only: porter intake locks heads); until it opens I read and write in my copy.
* 17:05 The lead has given all the files (news 16:57). Read by now: every place in the core and the bridge that has to be touched (list below). What is decided:
  * number on the carrier: `wrought: u32` in `Piece`, `Stack`, `Garment`, `Vehicle` (0 is left out of the save); furniture carries it as its `seed` / `make[2]`. `Stack::no()` answers for whichever carrier it is.
  * `Society.wrought` (pages) and `Society.next_wrought` (never given twice); both left out of the save when there are none, so that old worlds grow by nothing.
  * way E: `Berth::Wrought(no)`, `Droid.into = Some(no)`, no torso, no limbs, never a doll on the stage (like `Bagged`); where she is = whoever has it, else `page.last`.
  * look round: near by twice a second spread over the steps, everything once a night. Twice: the farther one gets a page of its own with nobody in it. Nowhere two nights running: a head on the counter, page closed.
  * order of writing: arms/piece (done) -> item, wardrobe, fleet, droid/mod -> wrought/{mod,wares,good,helps,whereis} -> the arms of Berth -> save -> tests -> first page of the book.
* 17:26 Step 1 is WRITTEN in S/copy/pages (nothing compiled yet, the tree is closed): life/wrought/{mod,wares,good,whereis,helps,acts,words,tests}.rs, droid/wrought.rs (only the two colours so far), number on Stack/Garment/Piece/Vehicle, Droid.into, Berth::Wrought (18 places), Change::Wrought, Perch::Wrought, thirteen Cues with 260 lines, eleven things and four garments at the ends, ledger, save, the door asked at lock, rock, bench, wound, stair (Person::gait), armour, rain, dark, counter; Store and broker do not melt numbers; page of the book + README.
  Next: as soon as tb/only is gone: `S/bin/handin pages "..."` until it compiles, then `S/bin/tb life::wrought docs ledger save body::wardrobe life::plaint life::item`. Meanwhile step 2 (droid/wrought.rs shape) in a lab of my own after S/motion/lab.
18:24 Step 2: droid/wrought.rs draws all thirteen that are carried or worn, out of real limbs (engine: bit, laid, iron on the bench, eye, beads, plate, islands packed into one painting); six hands and thirteen sheets of a hundred looked at (shots/pages/*.png), lead told 18:06. bloom_arms: seventeenth maker Works (outside of Maker::ALL), parts/great.rs, of.rs, coats/works.rs. Bridge: goods.rs (note/seen/icon/tell/lying/hold/lamps/Lanterns), parts.rs draws things on the fitter's thread, cast.rs, play.rs (hand, icon, ground, use, brolly, stick), sim.rs, ask.rs. Core: wrought/uses.rs (the button, what they do unasked), plenty.rs page 'Great works', wrought/tried.rs (15 tests). NOTHING of it has been compiled but bloom_arms and droid/wrought.rs (lab): tb/only is still there. Next: how plates and helm are worn (bits on bones, no change to people's bodies), then the gate.

## 18:59 (UTC)
* The lead's four mends are done in droid/wrought.rs and bloom_arms/coats/works.rs (GREAT_IRON, _BRASS, _ZINC, _PIN, _HIDE, _WIRE): black iron, brass only as a collar, canes straight with a foot (labour: forearm on a shaft), sidearm hand clear, cord in the hair's colour (`wound`, `wound_on` follows the arm). Lab target now lies in S/pages_lab/target (not in the copy any more).
* Dolls of what is made for `table`: `wares dolls <dir>` writes S/mill/wares/<kind>_<step>.doll.
* Merged 97ddf25 (hands.rs: `deft` + `lent_a_hand`). Tree open since 18:46. FIRST handin with everything runs since 18:56 (S/pages_lab/handin.log); expect many errors, nothing of core and bridge has ever been compiled.
* New since: ui/good_card.gd (card), hooks in screen/plenty/hud, `how_it_is`, `the_button`, studio mode=goods, words good= given= laid=, show_good, show_good_at, show_grown, good_roll, good_model, good_picture.

## 19:36 (UTC)
* Gate: 1st try 23 errors of the core, 2nd one, 3rd six of the bridge (core compiles whole since 19:26), 4th stands in the line behind light, giants, intake, motion since 19:27 (handin.log). Edits after 19:27 are "later" and come on top.
* New in it since: one talks to whoever is in the thing in one's hand (player.gd `use` -> meet, `within` in person() and meet.gd, `who` in the slot), `Stage::jot` counts a word, a hand on it for 2 s does; `notices` (Worn, PutAway, Used, Kin, Lent), `taken_from`/cries/`calls_for_whose_she_is`, townspeople have a word at night (whereis.rs), `last.1` of a new page is 0. Tests added: its_card_says..., townspeople_take_out..., whoever_is_stolen..., she_notices..., what_it_costs_to_look_about (ignored).
* Albums for the pictures: S/pages_lab/album1.txt (lantern by night), album2.txt (the others).

## 20:24 (UTC)
* Lab can do people now: S/pages_lab/holds.sh <name> <w> <h> kind:class/model:yaw=..,eyes=1,set=..,male=1,walk=.. (examples/holds.rs, src/anim_lab.rs made by mkanim.py out of anim/mod.rs; run mkanim.py after anim changes, goh.sh builds both examples).
* Hold has `foot` (a cane stands on the ground), `own` / `less` (before one's own eyes), `in_fist`, `in_ones_own`, `before_the_eye` live in droid/wrought.rs; Drive.hold 3 = something over one's head (anim/mod.rs `raised`).
* Gate: 5th try compiled core + bridge, slip in a test; 6th stands in the line since 20:21.

## 21:05 (UTC)
* TAKEN 20:40: d6208b1, 86 files (steps 1 to 5 with everything, 6th try). tb1.log (life::wrought, droid::wrought, ...) and the library (lb.log) stand in the line since 20:40: LOOK AT THEM FIRST.
* The lead looked at the pictures (news 20:39): "wonderful"; four things: shellback and sidearm without anything that was fastened to them (holes where it sat, number, days, edge in black iron with rivets, ends of the ribs), shells not so clean (rasp, chalk of the Assessor, a seam); then the lantern by night. In work: new droid/husk.rs (`stripped`, `of_a_limb`, `marked`, `at_a_hole`), shellback() in wrought.rs rewritten (`banded`, `staves` for whoever has no round shell).
* bag pictures (shots/pages/in_the_bag.png): `for_a_picture(kind, Loose)` turns what has to be seen from another side; both painters use it.

## 21:44 (UTC)
* 2nd package at the gate since 21:15 (shells as they come out of the Intake: droid/husk.rs; what lies in a lantern's light; two of one lot; the crack of the backbone and what the other held; the valuer on the first of the month). LATER, on top of it in the copy and not handed in yet: `they_are_known` (whoever knew her / whoever signed), life/wrought/tune.rs (eight notes: `one_of_her_notes`, `hums_them`, sounds own.0..23 in sound.rs, one line in sounds.gd), words.rs `When` / `besides` / `how_it_is_there` (own accord: only what is so), studio `light=mill`, album word `talk=1` with `good=`.
* tb1 (90 tests of d6208b1) has been running in the pool since 21:24: results one by one in S/tb/res/bin.1798577785.2055956900/. Album 1 (lantern by night) runs since 21:40 with the library of 21:08.
* S/pages_lab/st.sh <seconds> says how everything of mine stands.

## 23:28 (UTC)
* In the shared tree: 0fab31b (22:34, shells out of the Intake, eight notes, who knew her, ..), 2822c3e (23:00, the leather of the plain lantern and valuer: it was a PANIC in the first picture; goliath's things can be held; brolly), ecf4d1a (23:05, light of the lantern softer, names of the voices, plenty). At the gate since 23:16: `words::about` (138 lines: clerk, buyer, street) and `people_have_something_to_say_of_it`.
* The lead has looked: "THAT IS IT, all four points ... Taken, as they are" (22:12).
* FIRST PICTURES OUT OF THE GAME: shots/pages/game/lantern_hand_night.png, lantern_given_night.png (library of 21:08: light still too hard, one panic because of the texture).
* Tests of the build of 21:24 (without the second package): 23 ok; 2 fell, both mended (size of goliath's helve; bag not unfolded); 7 ran out of time (2400 s, the computer was three times full) and have to run again: wherever_the_thing_is_there_she_is, a_lantern_shuts.., a_lodestar_points.., a_pair_of_eyes.., a_valuer_is_out.., its_card.., plates_keep_off... The lead has asked (23:12) that nobody builds tests until the libraries are done: ask again after about 23:45 (S/bin/tb life::wrought droid::wrought everything_has_a_shape_and_a_picture).
* Waiting: lb (lb.log), then S/pages_lab/album_run.sh three.txt album2.log (three pictures, works5).
* Report is written but for the lines with ??: notes/reports/pages.md.

## PAUSE 30 December (written 01:05 UTC)

(S = /tmp/claude-0/s/988394540130/scratchpad. Notice: S/tb/PAUSE. Nothing of mine runs any more: the window run and the tests were ended by the pause while they were still waiting in the line, neither had begun.)

### 1. Whole, and in the shared tree
* d6208b1 (20:40), 0fab31b (22:34), 2822c3e (23:00), ecf4d1a (23:05), 0f2a768 (23:51, words::about), 78b6f84 (00:00, cells and oil). All six are contained in 9c9d102, which the lead says went up at 00:54.
* All of steps 1 to 5 of the brief are BUILT. They are NOT all PROVED, see 3.
* My copy S/copy/pages stands at 78b6f84 with nothing changed in it. The shared tree is further on (others'); of my files looked at one by one (droid/wrought.rs, life/wrought/*, bloom_godot/src/goods.rs, the page of the book) none differs. So: takein, and go on.

### 2. In the workshop only (nothing of it belongs in the game)
* S/pages_lab: goh.sh builds the lab; see_prev.sh, sheets_prev.sh, holds.sh draw; wares_prev (built 22:29) and holds_prev (built 00:49) are the programs as they are. album_run.sh <list> <log> takes pictures out of the game; lists three.txt, night.txt, day.txt. st.sh / w.sh say how my things stand. four.patch is old: all of it is in the tree.
* S/pages_lab/target (196 MB) and S/pages_lab/check (92 MB) are only what cargo made. Left there because of the pause; to be deleted when the lab is not wanted any more. Nobody else uses them.
* S/shots/pages: a, b, c, d, e, f, g, h, i, p, q, r, sb, sb2, sd, st, whip, z1 (.png) are scraps of mine.

### 3. Tests: 41 of mine (and one ignored); 18 have NEVER been seen green
The only build they ever ran with is that of 21:24, state d6208b1 (results: S/tb/res/bin.1798577785.2055956900). Five packages have come on top since: also what was green there has not been run with what is there now.
* 23 green on it.
* 2 fell, mended since, NOT run again: droid::wrought::tests::every_thing_can_be_made_of_every_model (size of a goliath's things) and life::wrought::tried::whoever_has_plenty_of_everything_has_these_too ("Your bag is full").
* 7 ran out of the pool's 40 minutes, which says nothing for or against them: wherever_the_thing_is_there_she_is, a_lantern_shuts_for_whoever_she_likes.., a_lodestar_points.., a_pair_of_eyes.., a_valuer_is_out.., its_card_says.., plates_keep_off..
* 9 written later, never run at all: what_one_looks_for_lies_in_her_light_first, two_of_one_lot_know_one_another, a_valuer_says_on_the_first_of_the_month.., a_backbone_cracks.., whoever_knew_her_says_so.., whoever_has_a_cell_or_oil_in_their_hand.., nobody_says_anything_of_their_own_accord_that_is_not_so, everybody_goes_on_having_their_own_eight_notes, nothing_is_on_it_that_was_only_fastened_to_her.
* Not run either: world::things::tests::everything_has_a_shape_and_a_picture, the sound tests with own.0..23 and "hinge", what_it_costs_to_look_about (ignored).
* Two neighbours are red in the same folder and are not mine: double::it_can_be_saved_in_the_middle (red at 19:56 already, before my first package; it was the test, mended by the lead in cc81ce0) and doing::some_ask_first_what_it_comes_to (mended in d571234). Both not yet seen green (after.txt, line of heads).

### 4. Whoever was born: what the comparison says, all of it
* S/tb/same_75d03fe9a1a9 (library of 23:48) against S/tb/same_40805afe966c (29 Dec 16:26, before I began at 16:55): looks 0 lines differ, faces 0, moves 0 changed and 2 new ones (`does Own`, an act that is not mine).
* BUT against S/h_old, which S/bin/same itself compares with (27 Dec, before the androids), nearly everything differs: moves 650 of 650, faces 588 of 595. That was so at 16:26 already, so it is not from my work; whether it is what is wanted (the human models were changed on purpose since) I do not know, the lead has to say. In my line of 00:43 in asks.txt I gave only the first half of this.
* Not measured for the state with my work in it: folk, days, street. 0f2a768 and 78b6f84 are later than that library; neither touches a body or a movement.

### 5. Pictures
* Taken by the lead (22:12) as they are: plates.png, limbs.png, sheet_shellback.png.
* Out of the running game there are only two, game/lantern_hand_night.png and game/lantern_given_night.png, of the library of 21:08, and they show what was WRONG then: the light too hard, white streaks on the pavement, the lantern in the townswoman's hand missing (the texture that there was not). It is mended in 2822c3e and ecf4d1a, and NOBODY HAS SEEN IT MENDED. The lead's first wish (in the hand, by night, by its own light) is therefore still open.
* sheet_backbone, sheet_lodestar, sheet_valuer are of 18:05, before the shells were stripped and marked: draw them again.

### 6. What was just being done
Waiting for the window (three.txt) and for the tests (S/pages_lab/tb2.log). Beside that I was looking at one thing: in before_ones_own_eyes.png (second row, middle) and in the bag the hand of the stick stands open, with straight fingers, while `stick` in droid/wrought.rs bends them by 70 as long as set < 2. Not cleared: either the lab does not hand `set` on, or it is a fault. Look first, the sheets that the lead took show the same hand.

### 7. What comes next, step by step
1. takein. Then S/bin/tb life::wrought droid::wrought everything_has_a_shape_and_a_picture sounds_are_heard_and_end every_sound_asked_for_exists, LIMIT=5400, when the machine is not full (each stage is made anew by nearly every test in tried.rs: 25 to 40 minutes each when it is). First of all the nine that have never run and the two that were mended.
2. The window: S/pages_lab/album_run.sh three.txt album2.log (world works5, view=2): lantern by night in the hand and in somebody else's, all places, the bag. Then day.txt, line `talk`: one talks to whoever is in what one holds; never seen.
3. S/tb/after.txt has two lines of mine (the neighbours; S/bin/same). what_it_costs_to_look_about once, with --ignored.
4. The stick's hand (6), the three old sheets (5).
5. Then the counter (order): is_made_into(Making), and row 0 of words::about, the seller's two lines (rows 1 and 2, buyer and street, are called already in acts.rs).

### 8. What cannot be seen in the code
* In the game of today these things can be had only out of creative mode's page of everything (life/plenty.rs -> is_had_for_nothing) and the studio's words; nobody in the towns is made into one until people go through the great works. So whoever plays 9c9d102 can come to all of this through creative mode, untested as it is.
* HungUp, Uncalled, Undone and Blooded have their lines and nobody calls them yet (Ridden is called by ride.rs now).
* A texture named in world/things.rs that there is not is no error at build time but a panic in the first picture.
* A file that is new in droid/ is refused at the gate (it belongs to the lead): that is why `husk` lies inside droid/wrought.rs.
* Never write over a script while it runs (album.sh, 21:40: the run was lost). Making a world takes up to 18 minutes on this machine: always open=works5.
* tb1.log holds only the second run (32 tests); the first is in the result folder.
