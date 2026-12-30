# Diary of `table` (the table for two, clasp, usher, crossing, fitting, round)

**15:40** Copy: `copy/table`, made from 6727638. Read: common, table, 70, decisions, 72, 73 whole, 45, 40, 41, 42, 44, r_kit, machines-that-move, the kit (score, rig, body, kit, shapes, arm, phrases, check, dock, idle, throat, doll, examples/mill.rs), undoer, parts of copyist, porter_hands, rattle_plate; in the core anim/held.rs (`Shed`), gait.rs, mod.rs (`upright`, `advance_phase`), in the bridge milled.rs.
**16:50** The kit has grown (body.rs, score.rs, doll.rs, check.rs, examples/mill.rs, station/mod.rs `Job.temper`, `Job.asked`): what exactly stands in `metro/table_for_the_bridge.md`. One `Held` for both halves, not two people: that is what `Parted` in milled.rs does already. A hand: four angles a side (`Held.bent`), which stay when the arm is off (`Score::bent(limb_of(n))`, `pose_left`). Numbers of the gait: from `advance_phase`, `step_feet`, `trot`.
`station/cradle.rs`: 6,400 triangles, 54 parts, one lamp. Decided against 73: two ribs before the table and four behind it instead of three and three, and all of them bend lower than the cloth (so nothing stands before whoever sits there); open, they cross like the legs of a trestle; the ring they meet in is the lamp over the table, and goes up out of the way in a machine. The nine leads are three strands of three (parts). `mill check cradle`: nothing wrong.
The table comes in 8 beats and goes in 4, both inside the 24 beats of riding (72, the stroke): the way from `out.0` to `in` then has 12. Beat 0 of a job is when the table stands (`cradle::COMES` after the score begins).
Pictures: mill/table/e_works.png (over the shoulder), c2.png, c3.png (rides), d3.png (Kurogane).
Tools: mill/table/b.sh (builds my copy), t.sh (tests), pic.sh; mill/table/try = a small crate with my machines alone (tool.sh, then cargo build), trial.rs in it is not for the tree.
**18:05** Builds have crawled since 16:45 (the upload has the machine); one of mine ran 37 minutes and was ended by its time limit. Written meanwhile, compiled but for the last few errors: `station/clasp.rs` (build, habit, ~150 lines of words), `station/clasp_score.rs` (all eight options, what it practises, and option >= 8 = the table only stands there and is looked at), `station/usher.rs` (six options). NOT YET SEEN in a picture, not one of them.
Decided: a rule for every machine of the right wall: `Job.option` past the last = the table stands here for the stroke (73, 3.4, the `-`), `Job.much` beats long. `Job.many` has bits (`cradle::with`): HEAD_OFF, REST_OFF, HEAD_ON, BLANK_OFF, BOTH (two hands to a table), LEFT. `Voice::Owner` is new (whoever has signed and stands there). At the ushers the table is out.0 (`Pass(0)`), the empty frame out.1 (`Frame(1)`), whoever is had back leaves by out.1 (`Pass(1)`), the empty table then `Frame(0)`.
What has not been made here before and may go wrong: a hand of the machine's holds a part by `held(..)` and `carries` (phrases.rs: `tool_for`, `carries`, `fetches`, `puts_back`, `holds`): the part is always where the hand is.
17:51 the lead: no builds for half an hour. My last build is stopped (18:02).

## 18:40
Written since 18:05: `fitting` (habit, score of all four, 90 lines), `round` (all of it, 130 lines), nine sounds that are heard once and two that go on (mill/once.rs, mill/going.rs, `pinned` in HEAVY), the page docs/systems/table-for-two.md (linked in README and named from machines-that-move), `check::everybody(make, runs)` with `mill check <id> who=6`, `mill deeds <id> [said=1]`, five tests in cradle.rs (deeds once and in order, words for everything said, no two alike, beat 27, everybody at every moment), the picture tool draws what is being made (limbs, no iron). The asks are in asks.txt (18:36). Lines of clasp, usher, crossing, fitting, round read against the two rules, some 25 mended.
First build of everything since the closing of the tree runs (small crate, bll5nbiy4); builders of the great works go last until the upload is out (tb/upload_first), so a build takes ten times as long as usual.
Next: mend errors, look at every option, `mill check`, hand in kit + cradle first.

## 19:28
KIT AND TABLE FOR TWO ARE IN THE SHARED TREE (8da3e21, 19:24). Everything else is back in my copy on top of it (sync.sh). All five machines compile (type check through; no picture of them yet, the machine is full: 15.6 GB promised). Small crate that builds only the kit and my machines: S/mill/table/lite (gen.py, b.sh; SRC in S/mill/table/src_of), binary S/copy/table/target/lite/quick/ttry. In every hand-in `Voice::Owner` must stay in bloom_core/src/life/double.rs.

## 20:46
All five are written and pass `mill check` (ttry_f: clasp 30/30, usher 52/52, crossing 12/12, fitting 18/18, round 19/19 on the beat, "nothing wrong"; 255/225/192/174/95 parts, 27.4/24.6/19.5/20.4/15.8k triangles).
Looked at, every option: S/mill/table/look/<machine>_<option>_w.png (fitting: _l.png shows the rollers), house 1: h1.png, h2.png, by themselves: idle2_*, idle3_*.
New since 20:15: `lies` has the seven rows proving measured, `below_the_shoulder` for the drawn wares (their origin is the shoulder); a head on another body turns and nods like one on a neck (body.rs, goes);
the ushers turn the frame with her (wrists stay in the cuffs); fitting's flap has legs; tests of the table find by themselves whoever has a table in it (at_it()).
Words of all five read once more against the two rules, some twenty changed.
Under way: the tests of the table (lite/t.sh, log litetest.log), waiting for memory since 20:36; then the picture tool again (b.sh).
Hand-ins one after the other: S/mill/table/stage.py <full commit> <machines to leave out..> makes the commit without them.
Still to do: pictures 2 and 3 to the lead; four seeds beside each other; `check who=6`; core: sounds, talk.rs, taste have never been compiled (the gate does it).

## 21:24
Tests of the table ran for the first time at 21:01: `fold` fell for somebody with one arm (mended), and four seeds of the same person were 97 % alike. So: `cradle_asks::goes_wrong` (light gutters, a hand feels for the head, holds on to the other arm, the cup nods, heels drum, a lead arcs, it goes over forwards: `Table::gutters/feels/holds_on/nods/drums/arcs/lolls`), times for it in every option (`Gap`), other rhythms by the dice (clicks, strokes, stitches, holes, bolts, saw), and a slip of its own for each machine (the nail bounces, a bolt sticks, the chair sticks, the hand is laid again, a bead stops on the wire, the door brushes, the key slips off, she stumbles). `bides_between` = `bides` without what goes wrong.
The slides of the crossing are new (days.png): whoever is seen is grown up, coat and hat. Scale and slate and dial can be read now (`fine`, `face`).
The sounds have a small crate of their own: S/mill/table/hear/t.sh (all tests green, nearest 0.24 against 0.17; the sum of all sounds raised to 100,000 KB in the test).
I WORK IN S/mill/table/next now (src_of points there). The copy was merged with 283017e at 21:13; `next` = that + mends since. For the hand-in: copy next over the copy, takein, commit, row/full, row.sh.
Pictures 2 and 3 are with the lead: e_hands.png, e_light.png (asks 21:15). The lead's words of 20:40: THIS IS IT.

## 22:19
* Tests of all five green (22:03: reaches the cloth, once and in order, something to say, no two alike, moment on beat 27), `check` nothing wrong with any, triangles 27.5/24.6/19.5/20.4/15.9 thousand. That was with one person per option.
* With everybody there might be (`check <id> who=6`) five true faults came out, all mended in `next`, not built yet: the spring of clasp open went off in the hand and jumped back (it sits now from the moment it is set in, and the hand only turns its key); two loose arms off the belt cost so much time that the candle jumped (both come in one grip now, and its fingers push them apart); the thread of pinch was drawn three times even where there was no time left (now 3, 2, 1 or none); the hand of the wheel hung right under its own foot and its elbow whipped round (HOME moved half a metre); the lower end of the wire of crossing stayed on the table (hidden with the wire).
* `check` looked at the end against the middle of an act: it now takes the machine as it is right after a job (clocks.empty 0), and looks besides at the first second of a job after 7 to 38 s of practising (a third of a metre in a thirtieth of a second is a blow).
* Neck of the clasp: every pose with dice (place, time, head on one side by 9 to 23 degrees in nearly half); a nod stays a nod.
* Picture tool: `who=17` (one of the hundred), `deeds .. heard=1`. My own small tool `tthru` (after giants' great.rs): what goes through whom, for every option.
* The limit of the sum of all sounds belongs to giants (96,000 KB): my change of that line is taken back.
* Next: build, check who=, tthru, four seeds of each, near looks at each accident; then up.sh and row.sh.

## 23:28
* Everything built and checked at 22:57 and 23:12: `check` nothing wrong with any of the five, all heavy sounds on the beat (64 of 64 at the usher), five tests of the table green. MY FIVE MACHINES ARE AT THE GATE since 23:15 (row_now.sh, log mill/table/row/log; c1 clasp with kit, docs, sounds; then usher, crossing, fitting, round, each a piece of its own).
* What goes through whom (tthru, 8 people, every option; thru_<machine>.txt, read with thru.py): from pages of it down to a few fingertips. New for that: `Score::elbows`/`Held::elbows` (elbows up when somebody leans over the table), `cradle::round_an_arm` + `GRIP` (a hand comes round an arm and not through it), two arms gathered in one grip, heads had from behind like a bust (fitting), the palm that has somebody by the back (round, fitting), the ushers set somebody down first on her feet and then back onto the chair, and the frame draws back along its rail before it rises.
* Four seeds beside each other were still too alike from afar, since the machine itself did nothing between the words: now the neck of the clasp is about (`watches`), the torch of the usher wanders and the glove taps, the lamp of the crossing stoops, the arm of the wheel beats time, goes along, drums on a sack (`attends`). In `next` only, not built yet.
* `check who=` found in what is at the gate: the forearm in round whips at 10.8 s and in fitting back at 26.5 s (the wrist goes by right under the foot of the arm). Mended in `next` (comes from the side of the hall; the carrier stands elsewhere).

## 30 December, 00:14
* The kit with `clasp` is in (976d316), `usher` is in (003352b), `crossing` stands at the gate; `fitting` and `round` go in after it in the newer form (row/c3..c5 were made anew from `next` at 00:08 with `newfull.sh`).
* `next` has more life in it: she with the wooden head watches (`watches`), the torch wanders (`wanders`), the arm of the wheel goes along, beats time and drums on a sack (`attends`), the shopwalker has an eye on everything (`judges`). Built and tested at 00:05 (ttry_n): five tests green, `check` without a fault but for the arm of the wheel (whips round under its own foot at beat 13, mended since; the last build runs).
* Open: who=4 with the last build, what goes through whom, four seeds with a last look, then one more piece for the gate with everything that is in `next`.
