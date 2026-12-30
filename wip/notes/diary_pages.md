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
