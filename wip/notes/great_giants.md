# Report: the great machines (builder `giants`), at the pause of 30 December, 00:57

All seven machines, the lantern and their five sounds are in the shared tree. They are not finished: two faults that I found in the last quarter of an hour are in the tree as well, and the pause came before I could mend them. The diary (S/notes/diary_giants.md, heading "PAUSE 30 December") has the lines, the mends and the next steps.

S = /tmp/claude-0/s/988394540130/scratchpad. The .rs files lie under /home/user/RustandBloom/rust/crates/bloom_mill/src, the example under /home/user/RustandBloom/rust/crates/bloom_mill/examples.

## Wrong, and in the tree

1. **The Tongue, option `on`, every seed, both houses:** while somebody is hung in, their head is bent forward by some ninety degrees for about two seconds (3.5 to 5.6 s), the chin inside the chest. From in front one sees a block of hair. Pictures: S/mill/giants/tn.png, tc.png. By reading, it is two lines in `station/regulator.rs` (522 and 530): she is told to look at the iron, which goes to her heels, and the looks are not written in the order of time, which `Score::done` does not put right. The mend stands in the diary; it is not written and not tried.
2. **The Pointsman, option `dial`:** the red needle goes to the left for more. Mended in my copy, never compiled.
3. **Suspected of the same as 1, not measured:** the hat (`turn` and `lid`, no face from 4 to 15 s), the Tongue at `slip`, the towers when somebody looks straight up into the jaw, the Two at `hold`.
4. **Small:** with the smallest doll (`misc`) fingers of the towers' hands go through her leg for 0.6 to 1.1 s. At 1.35 m a finger goes through the trunk for 1.2 s. At 1.95 m and more an arm grazes legs or skirt for 0.3 to 0.5 s. At 1.65 m nothing is left but what holds them.

## What is there

- `6ac8851`: all seven and the lantern, sounds, viewer, page.
- `530a439`: no two go through them alike; a plate may be rolled thinner.
- `3614f4c`: whoever goes in goes through nothing on the way.
- `2559005`: the hands under Monday touch only elbows.
- `a16f5de` (00:22): somebody of three metres fits; the keeper of the Tongue comes from in front.

| id | what it is | options (words for ever) | triangles / parts |
|---|---|---|---|
| `regulator` | the Tongue: somebody in a frame under a pivot, there and back in two beats; that is the beat of the house | beat on off slip motor | 13,273 / 92 |
| `tower` | Monday (`Spec::long` 1, strikes on 0 of 8) and Tuesday (2, on 4 of 8): a head on four legs, 13.6 x 13.8 x 19.2 m, whose lower jaw is the ram | brick bar rest lean egg | 35,152 / 227 and 37,248 / 240 |
| `two` | the Two: grown out of the pier, two heads, three arms | hold let look | 23,827 / 177 |
| `points` | the Pointsman: a cage on a mast, eight arms, eight levers, a dial, a bell | call all ask bell dial | 20,525 / 163 |
| `old` | the old lady: 28 m of masonry, four eyes of fire, a slot, a mouth, two tusks | slot tap blast | 24,436 / 216 |
| `lantern` | the lantern beside her neck; nobody in it | burn | 1,184 / 9 |
| `hat` | her hat: the one lid shuts before the other opens | lid turn | 15,066 / 78 |
| `stand` | five pairs of rolls that are one (`Spec::long` 1 to 5) | roll twice iron | 9,049 / 33 |

## How that was seen, and how far it holds

- **`mill check`**, every option, four sorts of people, both houses: nothing wrong with any of the eight on the sources of 23:10; tower, hat and stand once more at 00:06 with their last changes.
  - The Tongue was not checked again after its last change (the keeper's way at `off`), and nobody has looked at that one.
  - The check does not look at necks, nor at what goes through whom.
  - It was the check of my build copy, which is older than the one in the tree.
- **Tests of the crate:** 24 of 24 green at 23:08, among them `there_is_nothing_wrong_with_any_station`, `whoever_is_in_it_is_held_in_every_picture`, `a_machine_has_the_same_bones_with_and_without_its_skin`, `whoever_hangs_there_is_the_beat`, `the_one_strikes_and_then_the_other_whoever_lies_there`, `nobody_is_let_go_before_both_of_them_are_there`, `every_gate_has_a_lever_and_it_goes_over_on_the_beat`, `as_long_as_it_runs_everybody_has_turned_their_back`, `never_are_both_of_them_open`, `each_of_the_five_lets_them_out_flatter_and_nobody_sees_how`, `a_blow_falls_when_it_would_have_fallen_anyway`, `no_two_of_them_go_through_it_in_the_same_way`. **They have not run on the last changes in tower, hat and regulator** (`a16f5de`): that run waited for memory from 00:06 on and never began.
- **Tests of the core**, only on the build of 21:09: 20 green (`droid::pressed`, `life::mill::taste`, `sound::arms::mill`, `sound::great::place`), three red: `every_station_belongs_somewhere` and `they_are_heard_and_they_end` (mine, mended in `3614f4c`), `every_machine_asks_only_for_what_there_is` (two sounds of the Pickup). None of the three has been run again.
- **What goes through whom:** `great <id>#<option> through=1`; five heights through everything with S/mill/giants/sweep.sh (sw1.log, sw2.log).
- **Pictures:** 84 in S/mill/giants/proof, a strip of every option and one of each with somebody beside it for size, both houses. I have opened all of Meridian's and most of the black house's; I kept no list. I had the strip with the bent neck before me and let it pass. Those of the towers and the Tongue are older than `a16f5de` (for that: k9.png, tall.png). From fifty metres, against fire: far.png, each reads as itself.

## What was not tried

- I have not seen any of them in the running game. In one of the pictures light took of the trial hall (S/light/pics/meridian_2320/t3.png) two of my rolls can be made out; I found the others in none.
- The bridge says `beat: 0.0` and no job is told its beat, so each keeps its own time. Nobody calls `regulator::keeps_them` yet.
- Nobody has listened to the five sounds.

## In my copy and not in the tree

S/copy/giants, uncommitted, also as S/notes/metro/giants_not_in_the_tree.patch: `station/points.rs` (the needles) and `examples/great.rs` (`through=1` also says whose neck is bent too far). Neither has been compiled. Nothing of mine runs. My build folder S/copy/giants/target (869 MB) still lies there, because the pause says to leave the copy as it is.

## What the next one must know

- First bring the build copy S/mill/giants/work up to date; it is older than the tree in nine shared files. The command is in the diary.
- `Score::sees` is to be called in the order of time, and what somebody looks at has to be well in front of them.
- Never draw out the time of one of these scores: the blows would fall between the beats. How long a job is differs; `Score::long` is right.
- In the hat the rail climbs from 5.0 to 6.25 inside the rig: no rail of the house may run between its two sockets. The rest for `house`: S/notes/metro/giants_for_the_house.md.
- No hand goes to a face, a lap or a skirt. I had one there twice without meaning it, and saw it only from near.

## New files

- `station/regulator.rs`: the Tongue, and whoever is the beat of the house.
- `station/tower.rs`: Monday and Tuesday, how they strike, and the five things that can happen under them.
- `station/tower_kit.rs`: what the great ones have in common: the beat, the frame that comes to them, a few grown shapes.
- `station/two.rs`: the Two, who hold on to somebody until her own head is over the slot.
- `station/points.rs`: the Pointsman, his eight gates and his dial.
- `station/old.rs`: the old lady, her tapping, and the lantern beside her neck.
- `station/hat.rs`: the two lids of which never both are open.
- `station/stand.rs`: the five pairs of rolls and how thick each lets somebody out.
- `examples/great.rs`: draws them without the game, and says what is heard, who reaches how high, and what goes through whom.
- `docs/systems/great-machines.md`: the page about all of it.

## The three pictures that show it best

1. S/mill/giants/proof/size_tower1_m.png: Monday from the floor, somebody beside her shoe, somebody under her.
2. S/mill/giants/d2.png: down into the hat, before and after.
3. S/mill/giants/v1.png: the Two, who hold somebody and look another way.