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
