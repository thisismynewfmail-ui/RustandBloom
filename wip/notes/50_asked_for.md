# 50 · What was asked for, line by line, and how it is to be seen that it is there

(The lead's list for the last round. Left: the user's words, shortened. Right: where it is, and what has to be looked at or run in the RUNNING GAME before it counts. "test" = a test with a sentence for a name; "seen" = a picture out of the game, not out of the studio.)

## A. The machines that run on heads
| asked | where | counts when |
|---|---|---|
| no more simple boxes, no comic machines | station/head_*.rs, throat.rs, bridge heads.rs | every kind of furniture that takes a head is seen in a town of each people that has it: till, kiosk or fortune, lamp, signal, terminal, bell, door box, rack, frame, post, niche, heap |
| ALL machines, ALL options: long, varied, reactive animation, nothing just appears | scores of head_*; doing.rs | each option of each machine is started from the menu in the game, runs in real time, no two seeds alike; what it is for happens at its second and not before |
| also when an NPC uses it | life/doing.rs, attended.rs | an NPC is seen paying at a till, talking to a lamp, being let in by a door; the same score as for the player |
| cloning: the station builds the new head piece by piece, the other one watches | copyist*.rs, double.rs, another.gd | started from the page and by an NPC; the original's eyes follow; the clone wakes, both speak; the clone is a person of its own (test) |

## B. The works
| asked | where | counts when |
|---|---|---|
| fully redone, huge, many levels, no shed with blocks | civ/own/mill.rs, both houses | seen from the street by day and night, over the rail on every floor, from the pit |
| belts with heads and parts, funnels, furnaces, crushers, shredders, molten metal | hopper jaws shredder furnace ladle cast; works_ways.rs | seen at work; a real part followed from shoulder to ingot |
| public Intake and Store, both work | desk.rs, shop.rs, ui/works_*.gd | player: gives up, sells, trades, leaves, has back; buys a part, a head, a cube, metal. NPC: the same (test and seen) |
| worker androids collect them; frames for whole ones, belts and racks for heads and parts | weigh receive hang, crew.rs | seen from the Intake to the Line without a cut |
| NPCs really buy new ones and bring the old | people | test: a real household; seen once |
| pre-populated with real androids, heads, parts | fitted.rs | a new world: so many on the Line, heads on the wall, parts, cubes, each with a name and a last owner (test) |
| shops, shopping areas and junkyards populated with real parts and heads | shop.rs, yard, stalls | seen; every one of them can be taken in the hand and asked who it was |
| belongings first | strip | real pockets are empty afterwards, the goods lie in the Store (test) |
| sorting by parts and quality, by a great machine | sorter | the letter follows the state of the body (test), seen |
| perfect bodies: taken apart by industrial arms, parts laid out, head to the heads | undoer header out-ways | seen; the limb on the table is the limb that was on them (test) |
| a favourite given away by accident can be found, maybe | ledger, tally, search page | test: found by name after hours, bought back; and after days it may be too late |
| moved, stored, sorted for real | flow.rs, run.rs | nobody in two places or none (test); saved in the middle and opened again |
| heads stored shut down, or crushed, shredded, melted; most awake | quiet vault jaws shredder furnace | counted in a works that has run for days |
| at least 20 different stations, each complete, each varied, some a whole room, some small | 32 stations | `mill check` says nothing wrong for all; every option seen; the table of what they do in the docs |
| cubed androids that ARE that android; variants: trunk only, some limbs, limbs and head | cuber squash bale pressed | in the game: pressed, still talks, carried, stacked, sold, cut open again (test and seen) |
| cubes fall on a belt, into stacks, are moved and sorted | cuber.stacker stacker store | seen |
| all machinery connected; taken apart for all to see; the player can stop it | desk of each station, hooter, breakers | stop, start, jam, rob in the middle (test and seen) |
| racks and rails overhead with hanging androids, through all levels | the Line, rings | seen from every floor |
| several molten metals, simple mechanical staff, fully alive, fully sadistic | crew.rs, ladle cast furnace | they choose, enjoy, talk, one cannot bear it (test, talk heard) |
| real time | flow | a whole way through takes so many minutes; measured and written down |
| aware, reactive, dynamic, no repetition | notices, minds, dice | every station turns to whoever stares at it; two runs differ; victims react to what they see coming |

## C. All over
18+ and dark; nothing sexual, no nudity, no child in there; the human models untouched; nobody who was born changes by a hair; old worlds open and get the new house; frame time and memory measured; libraries for Linux and Windows of the same source; docs; README line; both languages of input (keyboard, controller).

## D. Asked for later
| asked | where | counts when |
|---|---|---|
| the reclamation areas on the map as a type of place (29 December) | ui/map.gd, life/bearings.rs | handed out at 01:00 (87c07bd); in the new version: seen, chosen, gone to |
| what is finished is not rebuilt; the visuals are perfect as they are (28 December, 22:02) | tb/owners.txt | nothing that was finished then looks different now, but for faults |
| the order at the end: everything integrated, uploaded, and only then the last trials (28 December, 22:45) | bin/now, bin/publish; workflows/scrap-final.js | uploaded; {try: [all seven]}; {mend: ..}; uploaded again |
| nothing left of the older yards from other sessions, no instructions, no code | | searched for in the files we own; none |
| "The visuals pass!" (29 December, 04:2x, after the two pictures of the municipal house) | civ/own/mill/{decay,growth}.rs, world/tex/soot.rs, bloom_mill/src/growth.rs | locked as they are; the black house is still to be shown to the user out of the running game |
* For the final tests: `life::beheld::tests::too_near_for_some` is red since some time between 28 Dec 04:03 and now (crowded 0.306, elbow None).
