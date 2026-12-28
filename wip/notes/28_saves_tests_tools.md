# 28 · Saves, ledgers, tests, docs rules, tools for looking

Read 28 Dec 04:26-05:08 UTC at HEAD 9b61704, while the lead was writing `bloom_mill` (what is said of `M/` is its state at 05:05). `R/` = rust/crates, `C/` = R/bloom_core/src, `G/` = R/bloom_godot/src, `M/` = R/bloom_mill/src, `S/` = godot/scripts, `$S` = /tmp/claude-0/s/988394540130/scratchpad.
Nothing compiled, no game started. **(m)** = measured by me with binaries that were already built from HEAD (`quick` profile, 4 cores, machine nearly free). **(log)** = from logs and file times of the last days (machine loaded). "(unverified)" = not checked. `09_save_test_tools.md` is still right on inhabit, F6 and house style; its line numbers are old.

## 0. What matters most

1. **Nothing about the new works needs `VERSION`** (C/save.rs:47): that number is the recipe for the GROUND. A new system is one field in `Books` with `#[serde(default)]`, a flag "has been fitted out", and one function called at two places (section 3).
2. **Number tables grow at the end, and the ledger does not police all of them** (section 2). New buildings go behind `ossu::since`, never into `machina.rs`.
3. **Old worlds keep the lot, the benches and the furniture numbers of the old yard.** A drawing of another size or order under the old names "recycling centre" / "reclamation yard" breaks every saved world. New names, new lines; the old two stay in the table and are not built any more.
4. **A column in which somebody has thrown one switch is saved whole** (`Column.edited`: blocks AND furniture). Machine state must live in `Books`, never in `Prop.fill`, or that corner of the mill keeps today's drawing for ever.
5. The ten tests in `civ/own/machina.rs` have limits a mill will hit: 64 x 64 m for the light test, 7 to 18 benches, rooms called `partsyard` and `crusher`, heads' furniture first. Section 4.
6. Three tests on the population of towns (`comedown.rs:332`, `made.rs:1823`, `:1883`) go red as soon as a mill brings staff or a hundred heads.
7. In the engine's exhibition (`view.tscn exhibit=`) **moving parts are not drawn at all**: `moving` (G/movers.rs:181) needs `self.land`, and that stays empty there (G/world.rs:201). The rigs must be fed from the exhibit too, or no building picture shows a machine.
8. **All pictures of the engine on this machine are drawn by OpenGL "Compatibility", not Forward+**: there is no Vulkan driver (/etc/vulkan/icd.d is empty; every log says "switching to OpenGL 3"). `apt-get install mesa-vulkan-drivers` (candidate 25.2.8) should give the real renderer (unverified). Until then glow, fog, light counts and depth effects seen here are not what a player sees.
9. Three tests are red before anybody begins: `life::bay::tests::the_smith_does_it_for_one_as_well`, `life::owners::tests::it_is_seen_to_or_it_is_put_off`, `life::owners::tests::forty_days_of_it` (run of 04:41, 84 of 87 passed).
10. There is no GitHub workflow in the repository (no `.github`). The only gatekeepers are the tests and the start scripts, which look for the bridge mark in the library.

## 1. Where the new crate has to be entered

| place | what | state / trap |
|---|---|---|
| rust/Cargo.toml `members` | `"crates/bloom_mill"` | done by the lead |
| rust/Cargo.lock | entry `bloom_mill`, and a line under `bloom_core` and `bloom_godot` once they use it | cargo writes it without network (glam, serde, rustc-hash are locked already). Commit it |
| R/bloom_core/Cargo.toml:8, R/bloom_godot/Cargo.toml:11 | `bloom_mill = { path = "../bloom_mill" }` | when first used |
| C/ledger.rs:20 `tables()` | a line for each of its tables that is saved by number | if stations, options, tools are saved by NAME: none |
| C/sound.rs:543 `every_sound_asked_for_exists` | walks only `src` and `../bloom_godot/src` for `Sound { name: ..`. Names in cues of M/ are never checked | add `("../bloom_mill/src/score.rs", ..)` like the pair for `bloom_arms/src/mech.rs` at :562, or better a test in the core that calls every station's score and asks `sound::make` for each cue. `known` (:546) looks only into sound.rs and sound/voices.rs: a new `sound/mill.rs` has to be added there |
| R/bloom_core/tests/docs.rs:52 | folders whose files must be named on a page: core and bridge only | bloom_arms is not in it. Words and paths of M/ are found (`rust/crates` is searched), so pages may name `bloom_mill/src/rig.rs` |
| R/bloom_core/tests/bridge.rs:27 `offered` | reads only `bloom_godot/src` | the mark changes with every new `#[func]`, not with M/ |
| tools/build.sh, build.bat | nothing: `-p bloom_godot` takes path crates along | |
| `$S/bin/tb:26` `newest()` | watches bloom_core/src, tests, bloom_arms/src. **Without `bloom_mill/src` it hands out a stale build** | one word to add. `lb` copies the whole of rust/, fine |
| docs | row *Layers* and a row in the table of ARCHITECTURE.md; its page; link in docs/README.md; picture command in TESTING.md; rule 2 of SAVES.md; a recipe in EXTENDING.md; README.md (yard text :185, *Building it yourself* :259) | section 10 |

A page names nothing that is only planned: `docs_name_only_what_there_is` wants every backticked word longer than two letters to exist somewhere in rust/crates, godot/scripts, godot/shaders, tools.

## 2. What is saved by number

**In the ledger** (C/ledger.rs:20-49; lists in R/bloom_core/ledger/*.txt, entries now): blocks 531, furniture 642, buildings 323, things 171, garments 153, beasts 99, skills 16, goals 36, senses 42, gun_parts 1719, gun_finishes 423, gun_quirks 30, gun_stories 160, droid_basic/fem/labor/misc/nan 20 each, droid_sprays 24, droid_genes 32.
Adding: a line at the END of the table, then `cd rust && cargo run --profile quick -p bloom_core --example ledger`, commit the .txt. A new list: a tuple in `tables()`, the example makes the file. No file = red test.

**By number, and policed by nobody** (each checked): `PART_LIST` (C/body/build.rs:75: scars, `Mark.part`); loci of HUMAN, FLOWER, BEAST (`Genome.mat/pat`; `express` C/genome.rs:190 indexes by the table's length: one gene more and every old person panics); cultures 0..9; `Seat` and `Soil` as positions in `Droid.limbs`, `own`, `Limb.cast`, `soil`; `WELCOME` bits (C/life/hands.rs:204); `Map::wonders` (`Bearings.sights`); secrets in `Satchel`; `ROWS` of chores (C/life/chores.rs:261, `Tally.n`, one day's worth); numbers in `recall::Row` (C/life/recall.rs:59).

**Fixed arrays never change length** (another length does not read, and the world does not open): `Person.skills [f32; 16]`, `Droid.limbs [_; 4]`, `own [f32; 5]`, `Limb.cast/soil [u8; 4]`, `Wires.plugs/holes [u8; 6]`, `Gist.ring [Id; 6]`, `Yard.have/want [f32; STUFFS]` (C/life/yard.rs: **no new kind of building stuff**, so molten metal or cubes cannot be a `Stuff`), `Vehicle.crew [Id; 6]`. `Needs` has no serde default: no eleventh need.

**By name**: enums (`Role`, `Deed`, `Goal` in an errand, `Berth`, `Change`, `Held`, `Ask`, `Load`), towns.lz4 (buildings, props, blocks, benches: C/civ/atlas.rs). Add anywhere, rename only with `#[serde(alias = "Old")]`. One unknown name in society.json and the whole world does not open.
**By position**: land.bin (`Prop`, `Patch`, `Slab`): never a new field.

Hard limits: block ids 0..1023 (10 of 16 bits; 492 free, 6 bits of form); furniture items are `PROP0 1000 .. THING0 2000`: 358 free; `Berth::Set(u32, u8)`: 256 places in one piece of furniture; lots and towns u16; spots u16.

## 3. Saving the plant

**Flow** (C/save.rs): `copy(&Stage, ..)` :299 clones under the stage lock, 0.25 s (m); `Keeper::write` :480 writes beside and renames: 16,711 people in 2.8 s (m); `Keeper::open` :605 in 1.5 s (m), plus 2 s for the towns. Every five minutes, and on leaving. society.json (8.5-10 MB) and economy.json (6 MB) are written whole each time, people only if changed. A world: 16,561 person files, 154 MB on disk.

**Recipe** (the pattern of `works::Works`, C/life/works.rs:102):
```rust
// C/life/mill.rs  (NOT plant.rs: life/plant.rs is flowers; works.rs, yard.rs, droid/yard.rs, `Lump`, `Load`, `Works`, `belt` are taken too)
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mills { pub stocked: bool, pub all: Vec<(Place, Mill)>, pub next: u32, #[serde(skip)] pub touched: Vec<Id> }
impl Mills { pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) { .. } }   // every Id, exactly once
```
1. `Society`: field beside `works` (C/life/society.rs:287) and in `bare` (:518).
2. save.rs: field in `Books` after `custody` (:241) with `#[serde(default)]`; `mills: s.mills.clone()` in `copy` (:431); in `open` put `b.mills` into `soc` BEFORE :677 and set `stocked` there, not at :758 where `works` is put back: that would overwrite what the move below has just entered.
3. Once in the life of a world: `mill::fit_out(land, &mut people, &mut lots, clock, seed)` as the LAST call in `folk::populate` (C/life/folk.rs:1319). In `open` the three older ones stand at :636-645, before `Society::restore`; this one comes later, because an old yard has to be moved first (below). New people go to the end of the books with dice of their own (`Rng::new(hash(seed, &[ti, TAG]))`), no walking through a hash map unsorted: `the_same_people_and_then_the_others` (made.rs:1781) compares everybody born byte for byte.
4. C/life/estate.rs:288, beside `self.works.rename(re)`; numbers on `Stage` go into `Stage::inhabit` (made.rs:1674).
5. The long save test: put something in it at save.rs:866-877 and compare at :926. **A field that is not compared there is lost without a word.** A rename test like works.rs:1404.

What the compiler does not say: a map with a tuple key cannot be JSON (keep `Vec<(K, V)>`; integer keys are fine); NaN or infinity becomes `null` and the world never opens again; `restore` gives an errand to everybody alive who has none (society.rs:541), so whoever hangs in a frame must be left alone by `next`, or be taken out again after `Stage::new` as the capsules are (save.rs:748: `drop_errand`, `live.insert`); `copy` writes `Live.pos` into `Person.at` (:316), so whoever is on a rail but NOT on stage must have `at` kept by the plant itself.

**What to save of a job.** A score is `(m.score)(&rig, &Job)` (M/station/mod.rs), and `Job` is `{ option: u8, seed: u64, has: u8, tall: f32, grade: u8, awake: bool, cruel: f32 }`. **Save all of it as it was when the job began, and never work it out again from the person**: `has`, `tall`, `grade` and `awake` change while parts come off, `cruel` with the mood of whoever works it, and each gives another score. With it: the station by `Make.id`, the option by its WORD in `Make.options` (its index moves), `t: f32` in real seconds (the pace of the clock is a setting), and **`done: u8`**, how many of its deeds have been carried out. The rig itself is built from a number too (`Bench::new(made)`): take it from `Order.seed` and the place in the plan, both are in towns.lz4.
On opening, write the score; if a newer game has other times, put `t` between deed `done - 1` and deed `done`. Fire cues only for `(t_before, t_now]` (`Score::between`), never from nought, or everybody loses an arm again after loading. Deeds must do nothing the second time.
A cube, a plate, a melted lump that is still somebody: a field in `Droid` (`#[serde(default, skip_serializing_if = "Option::is_none")]`), and `Figure::key`/`Droid::key` must change with it or the old body stays on the screen.

**Old yards in old worlds.** Kept in the save: lot size (33 x 37, 27 x 33), its `spots`, the numbers of its furniture (`hash(stand.x, stand.z, index)`, C/civ/place.rs:88), heads in it (`Berth::Set(prop, place)`, `Perch.kind`), its jobs, its firm. Leave the two old lines and their drawings as they are, build them no more, and move each old yard once. All the tools exist, but they are methods of `Society`, so it is done in `open` right after `soc.mend_places()` (save.rs:677) and gives back a list of (old, new) for what is read later: the patches (:701), chests and things (:716), `works` and `custody` (they come into `soc` only at :758-759).
1. `let now = soc.now(ti)` (council.rs:190); `growth::drafts(&map, &now, &t, MILL, &Hint { pull, barred, road, tier, most }, seed)` (C/civ/growth.rs:612; closures as in council.rs:160-162); empty -> `land.enlarge(&now)` (land.rs:798) and once more; `land.take_up(&now, &draft, seed) -> Option<u16>` (land.rs:750). `Land::redesign(old, &order)` (:776) is for a drawing that fits the old stand.
2. `land.gone`: out with the new lot, in with the old. `move_back(old, new)` (council.rs:592) then takes over firm, till, posts by kind of bench, haunts, and through `moves_house` (made.rs:1204) `Droid.firm` and homes.
3. **Nobody moves these, do it by hand**: heads and bodies in furniture (`Berth::Set`, `Person.at`; the new places: `berths::in_house(&land.raise(t, l), l)`, C/world/berths.rs:218), `Job.lot/stand`, the places in `Works.belt`, `Custody.lot`, errands with that lot.
4. New people only now: `fit_out(&land, &mut soc.people, &mut soc.lots, ..)`, then `soc.grow()` (society.rs:550), `soc.index()` once more (:557: folk, uses, here, queue, taken afresh), `soc.next(id)` (:877) for whoever has no errand.
5. Skip patches whose column touches either stand, or half of the old yard stays; chests and things lying there go to the new lot.
If no ground is found the old yard stays, and the old rules must go on working for it.
A finished test world from before: `$S/play_screens/data/godot/app_userdata/Rust & Bloom/worlds/bench` (saved 27 Dec 22:22, seed 5, 539 towns). `target/quick/examples/reopen "<it>"` says today: 0 of 539 towns differ, beds and benches all right, 48 s (m). **Copy it somewhere safe now**; every migration is tried on it.

## 4. Tests that the redo touches

*Fate*: K keep and must stay green, A adapt, N write anew.

| test | asserts | fate |
|---|---|---|
| **civ/own/machina.rs** `they_stand_at_the_end_of_the_table` :1794 | `ANDROID_FACTORY == 298`; METRO and KURO each build exactly 2 of the 4; `both`, `makes`, `unmakes`, `kin` | A (with `who = 0` for the old yards) |
| `both_stand_in_every_town_and_capital..` :1809 | seeds 3, 5, 21: each has `machina::both(culture)`, street within 5 tiles of the door. 20 s, the longest here | K: a large footprint must find ground everywhere |
| `it_is_not_done_in_the_dark` :1883 | light >= 9 at every bench, >= 5 at every place for a head that has no sky. Helper `lit` :1849 holds **64 x 64 blocks**; larger = index panic | A: light in pools is fine, black is not |
| `every_bench_in_them_is_somebodys` :1913 | 7 to 18 benches, each with a role; 2 keepers, 2 mechanics, clerk, engineer, guard | A |
| `every_room_can_be_walked_to` :1938 | >= 5 rooms; of each >= 7 free squares, 86% reached on foot | A for pits and shafts |
| `the_large_ones_fit_in` :1967 | somebody 3 m tall gets to 16 squares of rooms NAMED `partsyard`, `crusher`, on the ground floor | A names |
| `whoever_is_in_a_rack_was_set_down_first` :1998 | furniture with sockets comes first in the list; >= 40 sockets; >= 4 pegs, >= 4 heaps | A |
| `nothing_floats_and_nothing_is_walled_in` :2016 | solid furniture stands on something and in nothing | A: stations are not furniture, give them their own check |
| `no_two_towns_have_the_same_one` :2061, `the_back_of_the_paper_has_a_back` :2077 | variety; `turn_over` twice is nothing (calls `town_yard`, `head_wall` by name) | A. `turn_over` :87 mirrors blocks, furniture, movers (:114) and treats belts apart (:100): rigs need a mirrored build, or such houses are not turned |
| **life/scrap.rs** `they_are_taken_to_pieces..` :1025, `buying_a_head..` :1073, `somebody_is_sold..` :1106, `what_those_on_the_shelves_see` :1129, `what_goes_out_at_the_gate` :1328, `those_who_live_off_the_heap` :1378 | money is only moved, never made; parts come off one by one and are kept; heads priced, on shelves, awake; those who see it take it harder if they knew them; lamps get heads; gleaners | K the rules, A the way there. They are the contract of the trade |
| `the_belt_runs_to_the_press` :1165, `whoever_it_is_it_goes_up` :1196, `whatever_lies_on_it_goes_in` :1251 | `CLIMBING_BELT` beside `CRUSHER` in the houses of world 5; every model, head or arm, goes up and is pressed in < 22 / 30 s; switch off = stands still | N: same sentences for the new tracks, one of every model |
| **life/comedown.rs** `there_is_somebody_in_every_other_lamp` :332 | heads in furniture: capital 20-74, town 10-31, village <= 7, fewer than 1200 in all; 9 of 10 yards have a `HEAD_SHELF` with 4 or more; they come after everybody else | A: count the vault apart |
| **life/made.rs** `whoever_builds_them_has_them` :1823 | those on foot per 100 people within 2.5 of `book::seen_among` (METRO 17, KURO 26). **Staff of the mill counts** | A: take the mill's own out |
| `a_town_of_people_with_androids_in_it` :1883 | not more than 64 androids per 100 people, METRO 0.42, KURO 0.52; only `HEAD_SHELF` is left out | A: every new place for heads |
| `the_same_people_and_then_the_others` :1781, `sixty_days_without_a_heartbeat` :1960 | people unchanged; made and broken up balance within 25% | K |
| **life/bay.rs** all 9 (:1721-2038) | go through `both()` = one works and one yard of world 5; `no_fitter_no_repair`: a yard mends nothing; `prices_leave_no_way_round`: no price at intake or store may make a coin; unsold ones end at the yard as `Ask::Undo` | K; `house_in(town, false)` must return the mill |
| **life/owners.rs** `what_one_has_less..` :1029, `one_who_is_her_own..` :1104, `forty_days_of_it` :1298 | every coin has two purses; 40 days of three towns; > 2 parts in every house | K (one is red now) |
| **life/bidding.rs** `sold_to_the_house` :857, `what_opens_what` :966 | `CRUSHER` opens yard page 2, `HEAD_SHELF` page 1, only in such a house | A for Intake and Store |
| **life/custody.rs** :797, **life/finders.rs** :856, :939, :988 | the watch and finders bring them to `RECYCLER` | K if the new kind is `like: RECYCLER` |
| **life/fitter.rs** :140, :160, :182 | the board reads whole sentences; an old town wants `both`; heaps are `Use::Dread` and say something; each switched thing has a sound or a gesture | K, A for new kinds |
| **life/works.rs** :1404 | every number in the order book is renamed; `{}` reads | K, copy it for `Mills` |
| **world/berths.rs** 6 (:274-415) | each place for a head: in its thing, looks to -z, an average head (0.36 x 0.38 x 0.37 m) goes in at 24 moments without anything through it, can be seen from 2 m in front, has a `Trade` | K. For heads grafted into rigs write the same three in `bloom_mill` |
| **world/props.rs** 10, **world/parts.rs** 5, **handle.rs** :1660 | size in the table true within 2 texels + 6%; **no corner further than 200 texels (6.25 m)**; no two faces in one plane; nothing in the air; every thing can be used for something, on and off | K: so a large machine cannot be a line of `props!` |
| **civ/** `everything_can_be_built`, ways.rs `what_moves_bars_nobodys_way` :512, `every_room_has_a_way_in` :567, plan.rs `a_board_beside_every_door` :1221, `what_was_left_behind..` :1253, rooms.rs `recipes_name_real_things` :1993, lately.rs `everything_in_the_tables_turns_up` :652, arch.rs `every_house_has_its_sign` :607, town.rs :1601, ward.rs :567, atlas.rs 2 | all drawings of all peoples, so the new one too. ways.rs: at most 1 place in 5000 out of reach; what is in the way more than half the time counts as wall, **but only `Canvas.movers`**: rigs and rails must be handed to it | K |
| **save.rs** 2, **ledger.rs** 2, **estate.rs** `beds_and_benches..` :477 | section 3; a new world needs 0 mending: every staff post is a real bench | K, extend |
| **sound.rs** :543, **tests/docs.rs** 3, **tests/bridge.rs** 2 | sections 1, 10 | K |
| **S/drill_droids.gd** `_yard` :412, S/drill_palms.gd:173, S/soak.gd:14 and :186, S/studio_windows.gd:12 | find the house **by its English name** and open the window `yard` | A: four lists of names, and new windows into S/drill.gd `_glass` :626 and S/soak.gd `PAGES` |

Uses of the drawn number instead of `kin`: `machina::unmakes` in comedown.rs:156, clockwork.rs:686, :696, :760, :1039, lately.rs:411, berths.rs:244. Put the new ids into `unmakes` and `both` (machina.rs:52, :56) and all of them follow.

## 5. Whole worlds in tests

987 tests: 963 in the core (11 `#[ignore]`), 21 bloom_arms, 3 bridge. Some 580 of them (est.) stand on `society::tests::world(5)` (society.rs:3130): made once per process and kept (three seeds at most), 27 s (m), 2 GB; any other seed costs as much again. So: many tests in ONE process, always seed 5. Smaller stages: `made::tests::corner()` :1726 (three towns, for weeks of time), `bay::tests::both()`/`visit()` :1679/:1702 (those with works and yard, player with a bag), `handle::tests::room()` :1626 (an empty floor and world 5), `made::tests::in_order(&s)` :1745: **call it after every step of the plant**, it checks that each android is in one place, one town, one staff list.

| (m) 4 threads | s | | s |
|---|---|---|---|
| ledger 0.01, sound names 0.2, bridge 0.05, docs | 0.8 | `life::scrap` | 53 |
| `civ::own::machina` | 20 | `save::` | 88 |
| `civ::ways` (3,318 drawings) | 21 | `civ::tests::everything_can_be_built` (1,122; slowest 1.15 s) | 11 |
| `civ::lately` 12, `world::berths` | 27 | custody owners scrap bay works comedown bidding made theirs (87) | 385 |

All of it: TESTING.md says 340 tests in 10-15 minutes; that is out of date. By the numbers above 45 to 60 minutes on a free machine (est.).
Tests in tests/ read files at run time: the built programs `rust/target/quick/build/bloom_core/*/out/{docs,bridge}-*` can be run again and again without a compiler after a change to a page, a script or a `#[func]` (m).

## 6. Pictures

**Without the engine** (programs in `rust/target/quick/examples/`, built by `cargo build --profile quick -p bloom_core --example <name>`; they write PPM, `$S/bin/topng` converts):

| what | command | s (m) |
|---|---|---|
| building outside | `look out.ppm arch=recycling_centre culture=2 tier=2 seed=1 size=960x600 yaw=24 pitch=-14 zoom=1 hour=17` (`arch culture tier seed` take lists; `row=1` as a street; `aim gap look wear ground=paved`) | 3-4 |
| inside | the same with `at=16,2.6,8 yaw=0 pitch=-6` (metres from the front left corner), or `cut=y5 pitch=-50` (roof off), `cut=z6` (front off); `heads=0.8 bodies=0.7 parts=0.6` fills the furniture; `t=7` moment for movers | 6-8 |
| in its town | `town=5,2 wide=44` | 24 |
| furniture | `look out.ppm furniture=conveyor,crusher across=12`; `goods out.ppm 2 2 list:conveyor,crusher 200 3` (people, class, names, cell, columns, fill, turn; also writes out.ppm.txt) | 3; 0.2 |
| android, pose, strip | `droids out.ppm class=nandroid model=0 grade=5 view=front,three,side,back act=Curtsy mood=fear:0.8`; strip `frames=8 span=1.6 warm=2 speed=1.2` or `when=0.7,3,6`; `loose=arm_l`, `mix=torso:none`, `at=head` | 0.1-0.3 |
| plan with ways | `houses recycling_centre 2 1`: every storey as letters, what can be reached | 0.3 |

`look` knows no lamps, only sun, sky and what glows itself (that brightens what is within 9 m a little, look.rs:593): a closed hall is dark in it; the light of `Column` is not shown. It takes real androids as triangles with a picture (`World::body(&Painted, Affine3A)`, examples/look.rs): **a rig can be put into the same picture in some twenty lines**, which gives a whole hall with machines in seconds.

**With the engine.** `lb <name>` builds the library into a copy of the project, then `$S/play_<name>/tools/shot.sh /abs/out.png 1600x900 [scene] -- words`. Env: `SHOT_TIMEOUT` (150), `SHOT_FPS` (fixed step), `LP_NUM_THREADS`. Times are (log): quick library, llvmpipe, two threads.

| what | words | s |
|---|---|---|
| one building | `res://scenes/view.tscn -- exhibit=2 only=recycling_centre tier=2 yaw=28 up=0.42 back=0.95 hour=17 cloud=0.2` (exhibit = people; `vary` = seed) | 73-130 |
| a room of it | `.. room=rackhall corner=1 nth=0 up=1.95 low=0.6 in=0.35`; `room=list` prints the names; `inside off=0,1.6,0` | |
| many | `tour=/abs/list.txt`: a line to a picture, name and words | 32-50 each |
| person, android | studio (default scene): `mode=droids class=nandroid model=0 view=round do=Curtsy t=1.2 speed= mood= night=1`; `mode=strip set=despair droid=basic`; `mode=parts\|lying\|held\|shelf` | 47 for one |
| the game, place and hour | `res://scenes/main.tscn -- shot=/abs/out.png play seed=5 culture=2 hour=3 lot=recycling_centre back=9 side=0 up=0.6 live bare=1 view=2 after=2`; or `spot=x,y,z look=x,y,z`; `near=1 screen=meet` | the world after 64 at best, minutes under load (24 at the worst); then 35-55 each |
| somebody at work, over time | `.. work=wiping_a_table within=30 off=2.6 frames=4 every=0.8` (S/studio_work.gd): writes out_0.png .. | |
| windows | `screen=yard` or `tour=droid:class~nandroid:lose~right_arm:mine~1,works,showroom:tab~3,yard blind=1` (S/studio_windows.gd) | |
| androids and things set down | `album=/abs/list.txt` (`droids= heads= pieces= bear= goods= shelve= look= talk=`; S/studio_parts.gd) | 35-55 each |

Keep frames running while waiting (`_linger`), never count them; frames that draw nothing never give memory back. `$S/shots/studio_seen.gd` shows how a scene is staged by script (somebody on the bench, a head on the belt, four sides, five moments).
**To be made, first of all in the engine**: a studio mode `mode=mill station= option= seed= t=0,2,4 cols=` with a node that owns one rig and no world. Everything about light, sparks and hoses can then be seen in under a minute.

## 7. Software renderers there are

* **`bloom_mill` has its own**: `draw::picture(w: i32, h: i32, eye: &Eye, room: &Room, s: &Scene) -> Picture`, `Eye::round(to, yaw, pitch, far)`, `Picture::{stamp, note, half, png}` (M/draw.rs:101, :27, :274-308). With it the lead's tool (examples/mill.rs; built into `rust/target/mill`):
  `mill one cuber out.png [option=0 seed=1] [t=0.5,2,4 | n=6] [size=620x520 cols=3] [yaw=30 pitch=10 far=8 high=2 fov=45] [doll=nan|labor|boxes|none has=63] [light=mill] [cruel=0.5]`: **one moment 0.37 s, 1200x900 0.8 s, six moments with a real android 1.9 s (m)**; `mill list`; `mill check [station]` 0.3 s (m).
* Real androids for it: `cargo run --profile quick -p bloom_core --example doll -- <folder>` writes ten of them once (there now: `$S/mill/dolls/*.doll`, looked for in `$DOLLS`), `bloom_mill::doll::Doll::load(file)`, `.rig(&Body, press)`. So the core is not needed for a station's picture. Write them again when `droid/form.rs` changes.
* `bloom_arms::draw`: `Model::picture(&self, w: i32, h: i32, v: &View, pose: impl Fn(Bone) -> Affine3A) -> Picture`, `held(..)`, `Picture::{new, get, stamp, larger, png}` (R/bloom_arms/src/draw.rs:48, :81, :150-223). z-buffer, perspective, one light by the normal.
* `world::things::portrait(quads: &[Quad], size: i32, yaw: f32, pitch: f32) -> Canvas` (C/world/things.rs:752) for furniture; `world::parts::drawn(q: &Loose, w: i32, h: i32) -> Canvas` (C/world/parts.rs:63) for parts: what the bag shows.
* examples/droids.rs `fn draw(p: &mut Pic, at, box_, s: &Surf, tex: &Canvas, m: Option<&[Affine3A]>, view: Quat, mid: Vec3, scale: f32)`: skinned bodies.
* examples/look.rs `trace(..)`: rays through blocks, furniture quads and triangles, with sun, sky and shade.

What is missing: **a whole hall**, blocks and rigs and people in one picture. That is `look` with the rigs handed to `World` (section 6), in an example of bloom_core.

## 8. The libraries

`tools/build.sh` and `tools/build.sh windows` (mingw-w64, target x86_64-pc-windows-gnu; both installed here) put release builds into godot/bin. `$S/bin/final <commit>` does both from a worktree that stands still and leaves them in `$S/final_bin`: 7 m 47 s and 8 m 38 s (log). Release = opt 3, thin LTO, 4 units.
Now: .so 60.3 MB (8 MB of it symbol names, it is not stripped), .dll 65.3 MB. Of 44 MB of code bloom_core has 29.3, bloom_arms 6.4 (52,800 lines), the bridge 3.5; `civ::own` alone 6.8 MB for 36,000 lines. A mill of 15-25,000 lines adds 3-6 MB (est.). The limit that matters is GitHub's 100 MB a file (from memory); `strip = "symbols"` in `[profile.release]` should save 8 MB (unverified). **Each commit of the pair adds 44 MB for ever** (21.5 + 22.5 packed; .git is 777 MB): commit them once, at the end.
Order at the end: `cargo test .. --test bridge` says the mark -> write it into G/lib.rs:43 and S/game.gd:6 -> commit -> `final` -> copy both, check `grep -aoE "bloom-bridge-[0-9a-f]{8}"` in each -> commit. run_linux.sh and run_windows.bat refuse a library with another mark.

## 9. A day's loop for eight builders, one tree, one compiler

Compile times (log): `cargo check` of the core 44 s to 2 min; test program of the core (`--lib` only) 44-100 s after a small change on a free machine, 160-290 s after many, up to 650 s under load; library + bridge 180-370 s; from nothing 5-16 minutes by load; `cargo test --no-run` without `--lib` also links 40 examples: 8 m 54 s. One rustc of the core takes up to 5 GB of 15. `CARGO_PROFILE_QUICK_LTO=off` saves a third. bloom_arms from nothing 34-47 s (23), so a mill of 15,000 lines 10-15 s.

1. **Four or five on bloom_mill never wait.** Each has a copy of the crate, `$S/mill/<name>/` (its Cargo.toml with literal version and edition and an empty `[workspace]`), and its own `CARGO_TARGET_DIR`: cargo locks a target folder, two builds in one queue up. No `heavy` lock, but a semaphore of two. One station = one file `station/<name>.rs`; the kit has one owner.
2. **Handing in**: refresh the kit from the tree, build, run the crate's tests, write the sheet, and only then copy the one file over and add its line to the table. Never edit half-finished stations in the shared tree: every change of M/ makes cargo compile bloom_core and bloom_godot again.
3. **Three or four on core, bridge, scripts** use the tools of last week: `tb --check`, `tb life::mill`, `lb <name>`, `res` (one build for everybody who asks, each test once for each build; `pool` runs them, `ask` waits, `errs` shortens errors, `fair` shares the processor). `keep` does `git add -A` and a commit every eight minutes: it takes half-written files along, so nothing half-written may lie in the tree. First add bloom_mill to `newest()`, and clear the NEWS at the head of `tb` and `lb`. Let the core take M/ from a snapshot that is refreshed on the hour, not from the live folder.
4. Put into bloom_mill whatever needs no `Person`: also the graph of rails and lifts, queues and arrival times, generic over `u32` tokens. It is then tested in seconds; the core only says who token 17 is.
5. The building is drawn in bloom_core (`Work`, blocks) and looked at with `look`: one builder for it, and one build of the example for each round (45-100 s, then 3-8 s a picture). A little crate of civ and world by `#[path]`, as `$S/atelier/build.rs` does for bodies, would need stand-ins for `life::{space, item, society, person, folk, beast, drive, bearings}` (16 files use them): only if the queue hurts.
6. Two pictures of the engine at a time on the whole machine. Before a big run: who has red tests from before (section 0.9).
7. Compare drawings before and after: `fingerprint out.txt 2`, then `diff`: only the new building may differ. Compare people: `$S/bin/same folk looks faces moves`.

## 10. Pages, and what they owe

docs test (0.8 s): every .rs of core and bridge named in single backticks on a page that can be reached from docs/README.md; every named file, function and link exists. Form of a page: docs/WRITING_DOCS.md (Code / Seen in the game / The idea / How it works / Adding to it / Do not / Tests). New: `docs/systems/mill.md` (the crate: kit, rig, score, how to add a station) and one for the works itself.
To be changed because they describe the old yard: androids-places.md (*The two houses*, *Do not*), androids-parts.md :101-116 (*The yard*, *Money*), androids-windows.md :83-92, androids-carried.md :7, :114, androids-talking.md :88, law.md :59, own-structures.md (the tenth table), TESTING.md :151 and the list of drill parts, README.md :185, S/ui/help.gd:73 (the handbook), ARCHITECTURE.md, SAVES.md, EXTENDING.md.
A new .gd or .gdshader wants its `.uid` (made by `--headless --import`). Fourteen scripts of last week have none committed (bench, drill_droids, drill_palms, smooth, studio_windows, studio_work, ui/droid*, showroom, works, yard).

## 11. More traps

* `Part` (M/body.rs:32) has the order of `droid::Seat` (droid/mod.rs:118; the comment calls it `Slot`), and `Job.has` is saved as its bits: a test in the core should hold the two together.
* `Stage` holds what is lost on saving: `Live`, plans, events, bolts. Whatever a station has done to somebody has to be in `Person`/`Mills` in the same step.
* An `Id` in a job outlives the person. After every `die` go through the plant as `nothing_more_for(id)` does for benches.
* A test that is killed leaves `/tmp/bloom-save-<pid>` behind, 150 MB each; four lie there.
* `goods` writes a second file beside the first; `hear` makes a folder. `Cargo.lock` is dirty until committed.
* `the_same_people..` and `same` prove that nobody who was born has changed (13_the_user_says.md quotes the user on it). Customers who bring their old ones use new code paths only when an android is involved.

## 12. Questions the design must decide

1. *Redraw the old two buildings or add new ones?* Add: `civ/own/mill.rs` with `own! { super::ossu::since::END, METRO; .. }`, `TABLES` 17 -> 18 and `COUNT` in civ/own/mod.rs, `like: RECYCLER`, `machina::{both, unmakes}`, and `who = 0` for the two old rows in `machina::LINES` (:35; in the game only `arch::builds` :371 reads it, and the helper of the tests at machina.rs:1774). Every rule that asks for `RECYCLER` goes on working (`Society::arch` answers with `kin`), and no saved world is hurt.
2. *How large?* The largest there are: the Bowl 87 x 91, the Walker 77 x 92, all `Mega`, `Crown`, one to a great town. What ordinary towns get today: 61 x 51 on a `Height` (Crown Palace), **49 x 42 `Outer` along a street** (Roundhouse). Over that the ground decides: `apart_somehow` (C/civ/site.rs:179) wants a rectangle without other lots with 5 m round it, no more than 24 m between its lowest and highest point, its middle inside 1.02 of the town's radius (it may cut streets). So about 48 x 60 for every town, going up and down (`sheet(high, deep)`), and wings for capitals by tier. Decide after running `both_stand_in_every_town..` with an empty box of that size: twenty seconds after the build.
3. *Old worlds?* Move each yard once (section 3); keep the old drawing for towns without room.
4. *Stations as furniture, blocks, or something new?* Something new in `Plan`: a list beside `movers` (`Rigged { station, at, yaw, option, seed }`), in the order it is drawn, saved by `(lot, index)` plus its place, as `what_holds` does for heads: place before number. Furniture is limited to 6.25 m and tested as something one can carry off.
5. *By name or by number in the save?* By name. It costs nothing in society.json, and stations can be sorted as one likes. Then no ledger list is needed.
6. *Who counts as staff in the statistics?* Give them `firm: Some(mill)` and leave out of the three population tests whoever belongs to one. Do not raise `seen_among`: it changes how many everybody has.
7. *Does a machine wait for the player to look?* No ("do any of the work in `Stage`" is on the list of don'ts, androids-parts.md): the books own job and `t`, the stage only shows. Test the seam: `dismiss` in the middle of a score, `advance`, come back: same parts off, same place in the score.
8. *What proves a station?* `check::station` (M/check.rs:50) looks at every option with four seeds and bodies: nothing floats, at most 60,000 triangles and 2048 of painting, 0.5-600 s, cues in order, nothing nowhere, no arm > 6 cm short, no jump > 0.75 m in 1/30 s. To add: only a head (`has=1`); it ends where it began; each deed once and none for a part that is not on; each sound known; nothing below 2.1 m over a walkway; the same answer twice and backwards; and a `#[test]` that asks it of `station::ALL` (28 stations about 10 s, est.).
9. *When are libraries built?* Once at the end, and once in the middle for the lead's own look; commit only the last.

## 13. Does the planned backbone fit?

Yes. (1) A crate of its own is what bloom_arms has proven; but whoever changes it makes bloom_core compile again, hence copies and snapshots. (2) One texture of bone matrices a frame is in use for animals already (G/flock.rs, `beasts.gdshader`), works in Compatibility too, and needs no nodes. (3) Stateless scores are the same idea as `Mover::pose` (C/civ/mover.rs) and `mech.rs`; saving needs four small things beside `t` (section 3). (4) Deformed bodies: everything that draws somebody goes through `Figure`/`PersonLook`, so one saved field reaches street, bag, studio and window at once.
What I would add: the engine studio mode before the third station; the software Vulkan driver today; the plant's logistics in bloom_mill; and the plain rule that a station is not finished until its row in the big test is green and its strip has been looked at.
