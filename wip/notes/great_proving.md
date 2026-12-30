# proving · where it is tried, signed and handed over, and the four that go home with people (paused 30 December, 01:05)

**Everything in the brief is built and in the shared tree (107734f): Pickup, the proof, the hand that signs, the show house, the four at home, and the Customer.** One mending at Pickup was under way when the pause came. It is saved, but it has never been compiled.

- **In the tree there is still a visible fault at Pickup, in the option `back`.** Whoever is brought back on their own feet walks through the corner of the counter and through the wall. By its measures the door also swings through the tray; that I have not looked at. The mending is `S/notes/diary_proving_not_in_the_tree.patch`.
- **Nobody has seen any of my machines in the running game.** I have seen them only in the workshop, with the game's own dolls.
- **Three machines are over the limits of 73** (30,000 triangles, 260 parts). The show house has 44,100 and 349, the proof 31,200 and 267 (the long one 33,500 and 277), the hand that signs 22,300 and 346. I found nothing in the bridge that forbids so many parts. Whether the show house may stay like that is for you to say.

S = /tmp/claude-0/s/988394540130/scratchpad. Files without a path are in `S/proving/`.

## What is there

| | options | lines to say |
|---|---|---|
| `pickup` | over show wrong late lost back | 195 |
| `proof`, long and short | picture far plate strike stair locks dark names | 192 |
| `graver` | ask once name number blank | 124 |
| `parlour`, the show house | step garden bench shelf burglar | 336 |
| `doorward` `nightwatch` `journeyman` `wireless` | the seven every head has, and 9, 4, 4 and 5 of their own | 173 together |

What she does in the show house is thrown when the job begins, by her temper and what she is afraid of. The arm of the four at home is a real limb of hers.

## How that was seen

All of this is from my last build (00:29). The tree has a few later changes in it, listed in the next section.

- **`mill check`, both houses, the proof in both its lengths:** nothing wrong with any of them but the show house. There the Customer's right arm was 7 cm short for a moment at the bench (`check.log`, `check2.log`).
- **My tests (`station/proof_tests.rs`):** six of seven green. `no_two_are_treated_alike` was red for three options: `dawn`, `hums` and `shelf`.
- **Pickup:** every option at all 24 doors, with something small, both houses: every arm gets there (`reach.log`). With something large, on the three stands, that has not been asked.
- **What goes through whom:** asked of all of mine. The fault in `back` came out of that (`through.log`, `pg_back.png`).
- **Pictures:** every option of Pickup, the proof and the show house, and four of the five of the hand that signs (not `blank`), looked at one by one. Of the four at home I have looked at one or two options each, not at all of them. In the black house: Pickup, the hand that signs, `stair`, `step`, `burglar`, and the four at home.

## What is not done or not tried

- **In the tree, but not checked since:** the mending of that arm, of those three options, and of a stroke that ran off the paper under a long name.
- **The new door at Pickup:** compile it, look at it, hand it in. Then ask whether her arm gets there with whatever is large.
- **The sounds:** `sound::arms::mill` has not been run since I changed the turning stage. By my own measure it is 0.035 from the nearest other sound (0.022 is asked for). Whether it has a seam has not been measured.
- **The table's own tests** have not been run over my three machines at the table.

## What the next one must know

- **`S/notes/diary_proving.md`, "PAUSE 30 December":** the next steps with their commands, and what cannot be seen in the code.
- **`S/notes/metro/proving_for_the_house.md`:** for the house, the bridge and whoever orders: beats, deeds, places, fields. The four at home are larger than 73 says. What it says about `back` holds only with the patch.
- **`docs/systems/tried-and-handed-over.md`:** for whoever builds on it.

## New files (`rust/crates/bloom_mill/src/station/`)

- `pickup.rs`: the wall of little doors, she who leans over it, and everything that happens there.
- `proof.rs`: the throat of iron in which things are tried, long and short.
- `proof_score.rs`: how a table comes there and goes, and `picture`, `far`, `plate`, `strike`.
- `proof_tries.rs`: `stair`, `locks`, `dark`, `names`.
- `proof_says.rs`: what is said there.
- `graver.rs`: the two needles, the lever, the plate, and the window above them.
- `graver_score.rs`: how a name is written before one's eyes, and how she is asked what she is.
- `graver_letters.rs`: handwriting, one line for each letter.
- `graver_says.rs`: what is said there.
- `parlour.rs`: the stage that turns, its four rooms, the wheel of hats, the Housekeeper.
- `parlour_score.rs`: what is tried in each room, and what she does.
- `parlour_says.rs`: what is said there.
- `fixture.rs`: the four at home, as machines of their own and as parts of the show house.
- `fixture_says.rs`: what the four say.
- `customer.rs`: the Customer, its walk, its hat, its card.
- `customer_hands.rs`: arms with gloves, and how a glove has hold of each of the things.
- `proof_tests.rs`: the seven tests asked of all of these.

**The pictures that show it best:** `pf_bench.png` (she is handed things, and makes a box), `pa_step.png` (nine hats out of a wheel, at a door with no house), `gr_black.png` (a name in red, as it is written).