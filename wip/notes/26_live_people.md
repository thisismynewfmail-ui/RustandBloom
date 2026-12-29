# 26 Live people at work, in sight and out of sight, and what they are aware of

Read at commit 9b61704, nothing compiled or run; every file:line was checked against the code. Proposals (nothing of it exists yet) stand in sections 4, 8, 9, 16, 17.
Paths: `L/` = rust/crates/bloom_core/src/life/, `M/` = .../src/llm/, `C/` = rust/crates/bloom_core/src/, `G/` = rust/crates/bloom_godot/src/, `S/` = godot/scripts/.
"made" = android (`Person.droid` is some), "born" = human. `Place` = (town, lot). "Books" = `Society` (arithmetic), "stage" = `Stage` (steps, in sight).

## 0. The findings that shape the design

1. There is ONE clock, in game minutes. In sight a step moves it by `dt * pace`; out of sight, asleep or after loading the same `Society::advance` moves it by hours. A plant that lives in `Society` and turns minutes back into real seconds (minutes / pace) runs exactly in real time in sight and by arithmetic elsewhere, with one code path. The works do it already (`the_two_houses`, L/bay.rs:380), only far too coarsely (a quarter of a game hour = 25 real s).
2. The precedent to copy is the works ticket `Job` (L/bay.rs:76): state in the books, `Stage::at_the_works` (L/bay.rs:1416) holds the patient, `Stage::fitting` (L/bay.rs:1514) lets the worker derive what to do from the books each step. That survives talk, fright, dismissal, sleep and saving without extra code.
3. Whoever is not on their own feet is `put` (L/made.rs:183) and gets little mind: `stays_there` (L/made.rs:1543) wipes act and reactions every step, `take_stock` skips `look_round/judge/wariness`, so `Plight` (knowing that one is held, hoping, trying) NEVER runs for them. Knowing what is coming has to be built; feeling, remembering and speaking exist.
4. No berth can move with a machine. `Berth::Set` is bound to a prop that stands still; `mind_attended` drops the person when the prop is not at its place. A new `Berth` variant is needed.
5. Nobody made can be cruel or give orders today. Four places exclude it (section 9). The word "cruel" is read in one formula and given to nobody.
6. `put` people have no upper number on the stage: every android hanging within 92 m (measured flat, floors do not count) is embodied at once.
7. An all-android staff does not last: some night `vacancies` hires a born person into it (L/society.rs:2849).

## 1. Game time against real time

- `Clock.t` (C/time.rs) is f64 game MINUTES; HOUR=60, DAY=1440, month 4 days, year 48 days. `Society.pace` (L/society.rs:147) = game minutes per real SECOND; the bridge sets `1440/(day_minutes*60)` (G/ask.rs:87) from the setting "day" (S/prefs.gd:33, 40; slider 8..240).
- Default: pace 0.6 = 36 game seconds per real second. One step (0.05 s) = 0.03 game minutes. 1 game hour = 100 real s, an 8 h shift = 13 min 20 s, a day = 40 min. Slider ends: pace 3.0 (day of 8 min) and 0.1 (day of 240 min).
- So real seconds passed = game minutes / pace. `pace` can change between two sessions: save job time in real SECONDS, never in game hours.
- G/sim.rs: `STEP=0.05` (:25), own thread "life"; each step locks the stage, `st.tick(0.05)`, `publish`. More than 400 ms behind: the backlog is dropped. Admin speeds 1/3/10/30 (`set_speed`, clamp 0..40) = more steps per second with the same dt; everything is really played.
- Sleep: `Stage::sleep(hours)` (L/keep.rs:248) -> `let_pass(to)` (L/stage.rs:1055): retires everybody, `soc.advance(to)`, `look_again`, then people are mustered again. Same for serving time (keep.rs:335) and setting the clock (G/world.rs:728). Journeys: `travel_on` in place of the step (stage.rs:606).
- `advance` calls `Society::pass(t)` (society.rs:753) once per due appointment, thousands of times a night: anything added there must return at once when little time has passed. `the_two_houses()` is the last call in it; the plant goes after it.

By these numbers a station with a 40 s score does 2.5 jobs per game hour, 60 per day. A victim passing 12 stations with 25 s of rail between them needs 13 real minutes = 8 game hours. Supply is the limit, not capacity (section 13).

## 2. Order of one step, and the seam

`Stage::tick` (stage.rs:599): frozen/trip -> `soc.advance` -> `stirred()` (L/works.rs:936: what the books did to people in sight) -> muster (0.5 s) -> `glance` (shades+grid) -> budgets `paths=5, surveys=2, looks=4, tasks=2` for ALL people together -> mail -> each live: `notice`, `live_one`, `but_for_the_flesh` -> beasts -> wheels -> water, ropes, bells, `notions` (1 s) -> `bodies, loose, strewn, mind_heads, at_the_works, wind_down, keep_you` -> doors, lamps -> `stir_witnesses, ponder`.
`at_the_works` runs AFTER the live loop; that is why it can set pos/yaw/stance/act of a patient whose act `stays_there` has just wiped. The mill's stage half belongs right behind it (its cost shows in the overlay lap "bodies").

`live_one` (stage.rs:1870), first that applies: dead; posed; `stays_there`; arms; ride; Hung+Hang (kicks only, returns); leap; reeling; chain; react -> `respond`; chat -> `converse`; `fret` (Plight); else `follow_plan`.

Handing over: `muster` (:890) -> `embody` (:1072); `dismiss` (:1009) -> `retire` (:1017): pos, `perch.turn`, 0.3 of the heat goes into mood, bound people into `bonds`, `Live.chore` into `Stage.threads`, `Society::resume`. Books -> stage for people in sight: `Works.touched: Vec<Id>`, `stirred: Vec<(Id, Mood)>`, `word: Vec<(Tone, String)>` (works.rs:117-122, `#[serde(skip)]`), eaten by `stirred()`: feelings into `heat`, body refitted at `Person.at`, sounds servo+metal and a Spark if the look changed. Keep `p.at` current every step (bay.rs:1426), or they are thrown back to where the books think they are.

## 3. How work is scripted

Errand (books, L/mind.rs:79) -> `Stage::script/plot(a, there)` (stage.rs:1307/1314) -> `Live.plan: VecDeque<Step>` -> `follow_plan` (:2056) -> `Step::Stay(Stay)` -> `Stage::stay` (L/sense.rs:1045) until `Errand.until`.
Work in `plot` (:1403-1455): made, at their own post, role in `by_the_table` (L/duty.rs:96) -> `Stay::Tend`; with a bench or counter -> Go, Face, `Stay::Bench|Serve|Teach`; else Patrol, Field, Mill... `fitting` is only asked in the `Stay::Bench` arm (sense.rs:1065): AN ANDROID MECHANIC GETS `Stay::Tend` AND NEVER REACHES IT.
TRAP: with `there == true` (embodied in the middle of an errand) `plot` applies only Go/Sit/Lie/Hold/Grab/Face at once and keeps only `Stay(_)`/`Talk`. A multi-step plan is lost whenever the player comes round the corner: derive it from the books.

Kinds of scripted work:
(a) `Step` (live.rs:21, 50 variants). New one = variant; list in `Step::firm()` (:122) if nobody leaves it halfway; arm in `follow_plan` calling a fn that returns `bool` or `(Vec3 wanted_velocity, bool done)` and uses `a.t` (time in step) and `a.sub`; push it in `plot` or from a reaction. Shapes: `cuffs(&mut self, a: &mut Live, who: Id, dt: f32) -> bool` (duty.rs:1507: wind-up, blow at 0.34 s, over at 0.95 s), `bears(&mut self, a, who, what: Bear, dt) -> (Vec3, bool)` (L/finders.rs:621: walk there, `TakeUp`, real lift at 1.05 s, carry, deliver; put down if there is no way).
(b) Small jobs, one table: `pub static ROWS: &[Row]` (L/chores.rs:261). One line serves both halves (out of sight: `Society::shift`, duty.rs:315). Verbatim:
```rust
Row { name: "wiping somebody's face", of: &[(Nurse, 1.4), (Servant, 1.0), (Caretaker, 1.0), (Mechanic, 0.9), ..], at: At::One(Who::Still), hold: Hold::A(CLOTH), act: Act::Dust, secs: (5.0, 9.0), bare: true, out: Out::Both, end: End::Wiped, good: &[("company", 0.030)], sound: "cloth", ..ROW },
```
("shifting crates" has a second place: `to: Some(At::Thing(crate_)), hold: Hold::It, then: Act::Place`.)
A new row: before "standing there" (IDLE must be last), unique name, a sound that exists; new target or result = `At`/`Who`/`End` variant + `find`/`somebody` + `done_with`; words for the evening tally in `tale` (duty.rs:1684). `Tally.n` is saved by row number, today only, not in the ledger: harmless. Use rows for what staff do BETWEEN jobs (hosing the grate, coiling chain, looking at who hangs there), not for the stations.
(c) Books-driven station work, the model for the mill (bay.rs:1514, shortened, real lines):
```rust
let job = self.soc.works.jobs.iter().find(|j| j.hands == a.id && !j.ready() && j.stand != 0 && j.lot == l)...;
if (Vec3::new(a.pos.x, stand.y, a.pos.z) - stand).length() > 0.7 { a.act = Act::None; if let Reach::Going(v) = self.go(a, stand, 0.4, Pace::Walk, dt) { return Some(v); } }
a.halt(); self.turn(a, yaw_of(aim - a.pos), dt);
let there = whom.is_some_and(|i| ...berth == Berth::Set(q.id, 0));
if !there { /* HandsOnHips, LookAround: they wait */ return Some(Vec3::ZERO); }
self.bends_over(a, aim, 0, dt);  // act + a.tgt + Event::Spark + Event::Sound
self.mail.push((id, Msg::Look { at: aim_or_my_eye, who: a.id, pull: 0.9 }));  // the patient looks at the hand and at the face
```
Hands on a point: `a.tgt = Some(world point)` with an act whose clip has `Tgt` hands. In the hands: `a.hold = [left, right]` item ids; if that is a part, the bridge draws the FIRST `Lump` of that kind in the holder's bag (G/sim.rs `bears`): a real arm in an NPC's hand must be a real `Stack::part(x)` in their bag.
146 `Act` clips exist (C/anim/clip.rs:120, `clips!`): Operate, Hammer, Push, Sew, Carry, TakeUp, Place, Scan, Laugh, Point, HandsOnHips, CrossArms, Clap, Serviced... New one = one line there.

## 4. Recipe: a station that handles a real person or part

BOOKS (new file L/mill.rs; register in L/mod.rs):
1. State inside `Works` as `#[serde(default)] pub mill: Mill` (works.rs:102). Then save.rs (:238, :430, :758), the `Default`s and `estate.rs:288` need no new field; add `mill.rename(re)` to `Works::rename` (:126; every Id and every `Lump` inside must pass) and `a.mill == b.mill` to the save test (save.rs:925). Beside it `#[serde(skip)] watched: Option<Place>` (set by the stage: player within REACH) and a `#[serde(skip)]` queue of cues that were crossed.
2. A job = `{station: u8, kind, option: u8, seed: u32, t: f32 real seconds, whom: Id or Lump, hands: Id, halted: bool}`. `Society::mill(now)` from `pass`: `secs = (now - seen) / pace`; watched: every step; unwatched: only when more than about 2 game minutes have gathered; catch up at most 2 days as `the_two_houses` does. One function `run(job, secs)` for both; coarse steps still execute the EFFECT cues ("arm off now") in order and skip sparks and sound.
3. Effects through the existing doors, seen or not: `comes_off(id, by, how: Leave, at: Seat) -> Option<Lump>` (works.rs:596; takes a grade off, `felt()`, `touched`), `goes_on` (:605), `switch_android`, `d.remember(Past{..})`, `kept_or_not(l, lump)` (L/scrap.rs:221), `under_the_press` (:314). Never edit `Droid` limbs by hand.
4. Against loss, as in `at_the_benches` (bay.rs:406): every round drop jobs whose person is dead, gone or not in the berth any more; free a station whose worker has gone.

STAGE: `Stage::mill(dt)` behind `self.at_the_works(dt)` (stage.rs:665):
5. For every victim in sight set `(a.pos, a.yaw, a.bearing)`, `a.stance` (Lie, Hang exist), `a.seat`, `a.act` (Serviced), `p.at`; for only a head or head+trunk `a.laid_down(to: Vec3, turn: Quat)` (bay.rs:1470-1488 shows both). Whole bodies need one new optional field on `Live` and `Puppet` (stage.rs:139): the held pose, i.e. what bloom_mill calls `Held { seat, pins: Vec<(J, Vec3, f32)>, fight, sees }`. The simulation supplies `fight` and `sees` (section 8).
6. Crossed cues -> `self.events` (Sound, Spark, Leak, Rent...), `self.noises` (so that ears hear it), `self.bystanders(victim, worker, at)`.

THE WORKER:
7. Top of `Stage::stay` (sense.rs:1045), before `match k`: `if let Some(v) = self.at_the_station(a, dt) { return v }`, same shape as `fitting`: find my job by `hands == a.id`; go to the station's stand point; wait if the victim is not in; else act from `score.worker(kind, option, seed, t)`: act, target, gaze, line. The books must not advance phases that need hands while the worker is not there: compare `on_it` (bay.rs:307).
8. Fetching: on their own feet `over_to(id, foot, lot)` (bay.rs:1496) sets the victim's errand and plan; by force `takes_one_in` (L/custody.rs:500: clears react/chat/plan, gives Go+Still, new errand) or `Bound::Led`; whoever cannot walk is lifted as in `bears`. Then `put_android(id, berth, at)` (made.rs:1626 on the stage, :1430 in the books). `at_the_works` gives them 50 s to walk (`j.way`) and then lifts them across: keep such a limit.
9. Holding down, strapping, pushing in are SEGMENTS of the score (worker and victim posed from the same t), not Steps.
10. Without a worker it is the same job with `hands: 0`.

TESTS to write: dismiss victim and worker at every phase, `advance`, look; save and load in every phase; one seed played in 0.05 s steps and in one lump ends with the same limbs in the same places; two days unwatched; the victim taken out in every phase; no `Id` and no `Lump` counted twice (precedent: `nobody_is_lost`, L/berth.rs:1278). Helpers: `society::tests::world(5)`, `made::tests::one(&mut soc, Class)`, `handle::tests::{room, stand}`, `duty::tests::{at_work, go_on, until}`, `berth::tests::{head, somebody}`.

Moving berth = new variant, say `Berth::Line(u32 track, u16 place)`. To touch: `enum Berth` + `fixed()` (C/droid/mod.rs:415-435; saved by name, append); `Roll::strike/enter` (berth.rs:109/117); `lies` (:389, a branch like `Rig`); `whereabouts` (society.rs:815); `how_it_is_with` (L/attended.rs:103) and the match at :176; `stays_put` why (made.rs:933); `Perch` enum + `perch()` (L/clockwork.rs:152/440) -> compiler leads to `apt`, `state_of` (:1964), M/clockwork.rs `spot` (:234) and `seen` (:290); `take_stock_of_itself` (:2014); L/whose.rs:506; L/bidding.rs:462; L/porter.rs:51 (verbs); G/droids.rs:504. Read first: `Berth::Rig` in L/aboard.rs (`carries_heads` :156: heads go along with a vehicle each step).

## 5. What survives an interruption

- `Step::firm()`: neither chat nor the end of the errand takes them off it.
- Reactions, chats, blows come BEFORE the plan in `live_one` and do not clear it; afterwards the front step goes on with its old `a.t`.
- Small jobs: `Live.chore` stays; after a gap >1.5 s `where_was_i` (chores.rs:1025) rolls by self-control, conscience, governor, dread and length: go on / begin again / forgotten, with a line (`Says::Thread`). On retire `threads` keeps it (leg back to 0). `threads` is not saved.
- Books jobs: `hands == a.id` finds it again.
- `bonds` (cuffs, Hung) and `ropes` are saved, `Live` is not.
For the mill the job stops when the worker is drawn away only in phases marked "needs hands"; a running machine goes on without them (a chance for the player).

## 6. Capacity and time

- `Stage.most` 120 born (setting "folk", S/prefs.gd:30, lowered to 70/35 by smooth.gd), androids `most/4` = 30 of their own; `REACH` 92, `LEAVE` 112 m. `put` people, raiders and drivers come first and are not counted (stage.rs muster, `let first = ...put()`). Newcomers per muster 12 per group; `put`: all at once.
- Distance is flat (x,z): a player on the roof embodies the whole cellar.
- Budget (docs/TESTING.md): step <1 ms average, 30 ms worst now and then; main thread <2 ms, 6 ms worst. Bridge: at most 24 new looks per publish (G/sim.rs:151).
- Cost: only a head (`a.lay` is some) takes the cheap way in `notice` (sense.rs:76 -> `hearkens`: peers = nearest nine once a second). A whole body that is `put` goes the FULL way: eyes every 5 steps over 34 m with sight rays. Give the new berth the cheap way (`hearkens/peers` need an eye from somewhere else than `a.lay`).
- `Stage::shade(id)` is a linear search over all shades: not per victim per station per step.

## 7. Events to the screen

`pub enum Event` (stage.rs:83), all variants: Say{who,to,text,secs,loud} Sound{name:&'static str,at,loud} Block{x,y,z} Door{x,y,z} Blood{at,dir,amount} Leak{at,dir,amount,hue:u32} Rent{who,part,at,dir,force,how,skin,hue,gives,off} Shot{from,to,by} Spark{at} Toast(Tone,String) Hurt{part,force,how} Strike{who,part,dir,force,how,at} Fired{by,piece,from,ends,charge} Loosed{id,by,piece,from,vel,fall} Bounced{id,at,vel} Landed{id,at,normal,on,who} Arced{by,piece,path,force} Burst{at,how,size} Scar{at,normal,on,how,size} Worked{by,cue:bloom_arms::mech::Cue,at} Died{who} Carried{at} Taken{works} Jailed{hours} Sucked{who,at} Popped{who,at} Tugged{dir,force} Thrown{at,vel} Jolt{force}.
No event exists for light, steam, smoke, glow or a machine's state. `Leak` makes pools in the colour of the oil, `Rent{off:true}` is a piece coming away, `Burst` is an explosion that leaves fire on the walls, `Carried` holds the player in the air, `Tugged/Thrown/Jolt` move them.
Way: `st.events.push` -> G/sim.rs publish (Block/Door become dirty columns; list capped at 600, the OLDEST are dropped) -> G/play.rs `happenings()` (:1960-2045) makes a dictionary `"kind" => "spark"` -> S/game.gd:355 -> S/fx.gd `take` -> first S/blaze.gd `take` (:134; mixtures in blaze_mixes.gd), then fx.gd.
New event: (1) variant on ONE line in the enum (the test reads each line's first word as a name); (2) arm in play.rs, kind = lower-case name; (3) arm `"kind":` in blaze.gd or fx.gd; (4) any `_toss("x")` needs `"x":` in blaze_mixes.gd. Test: `nothing_is_lost_on_the_way_to_the_screen` (L/spark.rs:2693).
New sound: arm in `C/sound.rs make` (:162; loops: `LOOPS`), test `every_sound_asked_for_exists` (:543) scans source text for `Sound { name: "..."`: names that come out of a score are NOT seen by it, so write a test that runs every cue name of bloom_mill through `sound::make`. There already: metal hammer saw thud chain chain_taut servo steam crackle rumble rattle groan scream gasp sob bubbles click bell, loops fire and machine; arm.iron.limb/off/relay/servo/drip/lamp; cry.<class>.<what>.
No poses as events: publish a snapshot in `Out` (G/sim.rs:28): per watched job `{station, kind, option, seed, t, rate, whom}`; the bridge evaluates `pose(..)` per frame and interpolates t. Enough new events: Steam, Glow (a light for so long), Gush (coloured jet), Slag, Alarm, Clang (sound + shake by distance).
Toasts: `self.toast(Tone::X, text)`; from the books `works.word.push((Tone, String))`.

## 8. Being held: what they perceive, feel, say

Works today, seen or not:
- `felt(id, by, how, what: Change, at: Seat, &Limb, own, empty)` (works.rs:393) from `comes_off/goes_on`: fear, surprise, sadness, grief (its own part), anger if `Leave::Force`; needs; `dread`; tie to `by`; memory `Deed::Unlimbed` with feel -(0.12+0.42*k*bond*size); a journal sentence (`what_it_writes` :495). `Leave::sting` 0.20 Own .. 1.0 Dark, 1.6 Force. Switched off: goes to `unfelt`, found out on waking (`finds_out` :517).
- `sees_it_coming(k)` (bay.rs:507): fear by the kind of job, nerves, the worst `Unlimbed` it remembers, trust in the hand.
- On the stage: `notions()` once a second (clockwork.rs:1991): `take_stock_of_itself` compares berth and `Droid.past` with what it last knew and queues at most 3 `Cog`s (fresh for 45 game min): Lifted, Dropped, PutIn, Shed, Fitted, Mended, Sold... and says them when somebody is near. Direct doors: `has_its_say(id, to, Cog, Option<Seat>)` (L/coax.rs:840), `cues(id, Cue, to)` (attended.rs:247), `speak(a, to, text, loud)` (sense.rs:758, 0.9 s + 0.052 s a letter, a Noise above loud 0.8).
- `a.feel("fear", x)` = heat now (fades e^-0.22t), `q.mood` = hours. Face and body follow from mood (anim); a large feeling breaks out through `SHOWS` (L/passion.rs:41), but not in `put` people, whose act is wiped.
- Off the stage `sits_there` (attended.rs:155) reckons hours, only for prone ones; `quiet`/`mute` (berth.rs:50) let somebody fall silent after days.
Missing: (a) awareness of the place and of what comes next, (b) struggling, (c) words for it, (d) anything for WHOLE bodies out of sight.
Build it like this:
- `Gist` (clockwork.rs:229, serde default) gets `ahead: Option<Foresight{ station, sure, hope, told_by, seen: Vec<u8> }>`. Only from the senses (rule 3): it sees another one at a station (line of sight; same hall in the books), hears it, is told by a neighbour or by staff who enjoy telling. Update in `notion()` in sight and in the plant's hall step in the books; hope falls with every station passed, rises when somebody is freed.
- `fight = on * clamp(0.35*fear_now + 0.3*aggro + 0.4*hope - 0.4*mute - weakness(charge), 0, 1)` goes to the score as a VALUE; besides it a weighted choice: struggle, plead, bargain, sing, go limp, warn the next one. No line hangs on a cue: the cue changes what they sense, the weights choose.
- Words: new `Cog`s (macro `cogs!` :54): variant, lines in `L/cogs.rs lines()` (:125) for five classes, entry in `apt` (:1217: what is not so is replaced) and `of_itself` (:1500, weights), trigger in `take_stock_of_itself`. New `Cue`s (L/plaint.rs:20): also raise `ALL: [Cue; 29]`. Rules held by tests: ends with . ! ?, no open slot, plaint <130 and duty <190 letters, never the word "machine" (it belongs to the Husbandry): say press, belt, line, hook.
- One voice at a time per hall: a throttle like `heads.hush` (attended.rs:465), else forty speak at once.
- Texts others see: `state_of` (:1964), `how_it_is_with` (attended.rs:103), `Society::status` (society.rs:3048); thoughts: `on_its_mind` (clockwork.rs:1896).

## 9. Witnesses, memory, gossip, cruelty

Witness in sight: `bystanders(who, by, at)` (spark.rs:1540): within 18 m, sees one of the two (heads on a shelf: 12 m and facing), once in 28 s per victim -> `looks_on` (:1581): MADE: fear, sadness, line SEEN in 45 %, may run to help, stands and stares 7-13 s, never looks away; not grown: fear, runs; law: "whose is it?"; owner: may fight; others weighted help/laugh/avert/stare by `regard`. Called by blows, kicks, the switch; NOT by `comes_off`: call it from the mill at every effect cue. Out of sight: `seen_from_the_shelves(l, who, by)` (scrap.rs:335) over `present(l)`.
Deeds: `enum Deed` (L/person.rs:85, saved by name). Add: variant, `weigh() -> (feel, tell)` (:121), `verb()` (:161), a sentence in `Society::told` (society.rs:2278) if it needs one, lists in L/dealings.rs:140/221 and outlook.rs:393 if it means death. Present: Unlimbed (-0.45, 0.6), Unmade (-0.65, 0.85), Stilled (-0.30, 0.4), Seized (-0.9, 0.95), Saved (0.8, 0.9), Escaped (0.0, 0.8), Broke (-0.4, 0.5), Nightmare (0, 0.5). Doors: `deed(act, by, to, town, at: Option<Place>, note)` (:2224; those present hear it, tell >= 0.45 becomes town news), `wrong(act, by, to, feel, at, seen) -> usize` (L/law.rs:115: with police), `lives_through(who, Memory)` (outlook.rs:198). `gossip` (:2162) passes on what has tell >= 0.2, sure x0.84 each time. 48 memories a person; same act/by/to within 90 game min is merged. Opinions of androids move through `regard::moved_by` and `outlook::startled_by`; both go by `weigh`.
I would add three: `Pressed` (-0.8, 0.95), `Copied` (-0.2, 0.7) for the clone, `Relished` (-0.5, 0.6: "took their time over it").

Persona: words on the person (`tags`). Born: `folk::persona(&Temper, r)` (L/folk.rs:119). Made: `Model.tags` and `Model.mind: Mind` (temper numbers + `stray`; C/droid/book.rs:258/287). Words are read by `has_tag` all over (regard, presence `WORDS` :42, folk::traits, prompt). `Manner::of(s, who, it) -> Kind|Fair|Careless|Cruel` (duty.rs:173): hand = 0.9 aggro + 0.2 (hot-tempered + cruel) + 0.12 greedy; Cruel if hand - 0.8 warm > 0.72.
WHERE MADE PEOPLE ARE KEPT FROM IT: `rank_with` returns `Rank::None` for them (L/sayso.rs:140), `has_it_about` returns early (duty.rs:1325), `looks_on` has one gentle branch for all made, `fellow_feeling` (finders.rs:188) never does the worst; besides `may_strike` (spark.rs:620; own kind allowed) and `goes_against`.
Staff who enjoy it, without breaking rule 5 ("No scripts. Change what somebody senses, feels, wants or knows, and give them one more thing they could do about it, with a weight"):
1. New models for this work (append to C/droid/labor.rs or basic.rs, then the ledger, `droid_*.txt`) with a mind of low empathy and agree, high aggro, novelty, self_control, and tags "cruel", "patient", "vain"... `stray` 0.4-0.6 so that they differ.
2. `pub(super) fn relishes(&self, id: Id) -> f32` in ONE place: tag cruel, empathy, aggro, how the last ones reacted. Ask it at the four gates above so that everybody else stays as they are.
3. The want: a need fed by the victim's visible fear within view (`need.fun`, `mood.joy` up, bored without it). So they come to choose what frightens, take their time, and grow bored of somebody who has gone limp; then they wake them, or take the next.
4. The choice: `fn would_do_to(&self, who, victim, station) -> Vec<(u8, f32)>` on the model of `would_have` (sayso.rs:590) and `designs_on` (finders.rs:130): options of the station (quick, slow, hands first, let the next one watch, explain first, make it count, switch it off first out of haste or pity, send it round again) weighed by relish, haste (queue length), mood, tie, what works on this one, orders. The drawn option goes into `job.option`; the score plays it.
5. Lines: `Says` (duty.rs:1719, `ALL` + six ways each) or a new table by option and manner; gestures are existing Acts.
Give the one among them who is not like that a weight too (`Leave::Trust`, a whispered word, a hook left open).

## 10. Language model (M/)

- A made person is told: `clockwork::who` (:103, what it is, parts, papers, dread, promises), `spot` (:234, where it has been put: exhaustive `match perch(q)`), then `here`, `known`, `recall`, `rules`. `Brief.say(k, text)`: 0 is never cut .. 6 goes first. For the mill: priority 0 in `spot` (which hook and hall, what is ahead and how sure, who is at the lever); others see it through `seen` (:290) and `state` (:317). `straits` (M/prompt.rs:396) covers only born `Plight`.
- Tools for made (`kit`, :486; `act`, :535), by what their body can do: remember recall feel regard end_talk ask_to_be_put be_carried stay_behind follow self_check hum look about say plead ask_for_mending tell_whose go flee call_watch go_back_to_work give write switch_off give_part attack weapon make treat... Born with an android before them: tell_android switch_android take_up_head settle_android (M/theirs.rs:60).
- New tool: `pub static X: Tool{name, about, args}`; push in `kit` when it makes sense; arm in `act` returning the sentence of what came of it; name in `SPARE_MADE` (M/tools.rs:118) at its rank; the test `a_head_in_a_lamp_has_a_mind_of_its_own` wants >= 8 tools within a context of 2048. Worth having: victims `struggle`, `warn_the_next`; staff `go_about_it` (args: one of the current options) which only adds weight, the scale decides (pattern L/advice.rs: clamped by `MOST`).
- `brain.stir(id)` (M/brain.rs:236) after every effect cue for victim, worker and nearest witness: they think next, in "whole" mode only. One question per 0.25 s, 2 abreast: never wait for an answer, always have the plain line.

## 11. The player: hands, words, orders

- `Aim` (L/hands.rs:25) None/Block/Prop/Person/Thing/Beast/Wheels; `verbs` (:439) -> `enact` (:1235) -> `Then` (:197, opens pages). Best way to operate a machine: control desks, levers, valves, emergency stops as ordinary PROPS near the rig (then label, verbs, NPC hands via `Step::Handle`, theft and blows via `knock` (handle.rs:1323) all work); `uses(q)` (handle.rs:438) gives verbs, `handle(v, q)` (:553) does it, `bidding::opens(q)` (bidding.rs:517) opens pages. Verbs Pull, Turn, SwitchOn/Off, Push, Use exist.
- Somebody hanging there whole is an `Aim::Person`: verbs today Talk, Patch, Comfort, Shove, Send. Add `Free`/`Out` for the new berth (`with_a_head`, porter.rs:31, is only for prone ones). `Verb::Free` calls `Society::free`, which works for `Role::Stock` only.
- NPC rescue: `heed_help` and `rescue` (L/aware.rs:919/957) need a `Plight` or `Bound`; `Noise{plea: Plea::Help}` calls people. For hooks give `a.spark.help` (set by `looks_on`) a way to do it.
- Talk: `Parley::choices` (L/talk.rs:953) -> made: `of_it` (coax.rs:235); new question = `Ask` variant (talk.rs:748), an `add(..)`, an arm in `say`/coax, words in `meant` (coax.rs:178); effects as `Upshot::Droid(Come::..)` carried out by `come_of` (:869).
- Orders: the one door is `gives_word(by, id, Order, words) -> Result<(), String>` (sayso.rs:823), refused if `would_do_it` says so. The player's say: `rank_with`: owner or owner of the firm = Papers, colleague = House, else None. So whoever takes a post at the mill, or buys it, commands the staff without new code. "See to that": `Verb::Send` -> `Msg::Bid{row}`.
- Taking one off the line is theft from the firm: `theft_of(by, it, part, at, seen)` (whose.rs:258); smashing: `wrong_iron` (spark.rs:634), `Deed::Wrecked`.

## 12. Staff

- Table: `own!` in C/civ/own/machina.rs:30-35: RECYCLER and RECLAIM_YARD, 33x33 and 27x27 lots, words "labourer*2,foreman,guard" -> `staff_of` (folk.rs:329) -> roles; benches -> `role_at(bench, arch)` (:275; workbench at a RECYCLER = Mechanic). `kin(RECLAIM_YARD) == RECYCLER`.
- Androids of a place: line in `calls_for(a)` (made.rs:512: `RECYCLER => &[(Labourer, 6, 2.4), ...]`; today nothing) weighed with `suits(class, role)` (:562); at the beginning of a world `populate`; later `a_place_would_like_one` buys them out of the factory window (L/owners.rs:798). Direct: `assign_android(id, l, role)` (made.rs:1341): owner 0, `firm = Some(l)`, home and post there, their coins go to the town. No wage.
- OLD WORLDS do not run `populate`: staff them at loading, with a flag like `works.stocked` -> `open_houses` (save.rs:642, bay.rs:1012).
- Hours: `keep_hours` (L/hours.rs:289): owned androids get rota 0-24, and one of them behind a counter keeps the house open day and night. Born: guards three watches 6-14.5, 14-22.5, 22-30.5. Androids leave to charge (`Goal::Charge`) and may be `sent_out`: the plant must cope with a missing hand.
- `vacancies`: a place without any BORN member of staff gets a born one, who becomes its owner if it has none. Use it: one born person signs for the mill (law and complaints go to `holder`).
- A role is `by_the_table` -> `Stay::Tend`, needs >= 3 suitable ROWS (test `a_day_of_it_for_everybody`, chores.rs:1615). Reuse Labourer/Mechanic/Engineer/Clerk/Guard; a new `Role` means about 15 tables (person, folk, labour_act, patter, cogs, clockwork :851, made :230/:243/:502/:566, attire, hours, nights, chores).

## 13. Customers

- Wish at night: `thinks_of` (owners.rs:477) and `would_like_one` (:768) put a `Want{aim: Mend|Fill|Swap|Sell|Buy|Hawk|Lift|Curb|Ease, whom, much, coins..}` in `works.wants`. Buy, per night: 0.022 (well off, has none), 0.008 (rich, second one), 0.010 (alone), x(1.15 - 1.2 uneasy). Sell: a few in a hundred at worst (health < 0.42, dislike, poverty, fear).
- Then the mind chooses `Goal::Refit` by `part_pull` (:190), `where_about_parts` (:163) names place and whom to bring; `plot` (stage.rs:1663): the android is told to come, past the shelves, to `counter(l)` (:1810), `Step::Haggle` -> `over_a_part(a, l, dt)` (owners.rs:892). THE PATTERN FOR TRADE IN SIGHT: the bargain is struck at once by the same function as out of sight (`about_a_part(id, lot) -> Option<Dealt>` :210), then acted: `utter(a, keeper, Topic::Order(what))`, 2.4 s later by mail `Topic::Price`, a coin, Act::Point.
- `is_rid_of_them` (:378) -> `sent_to_the_yard(id, by, l) -> f32` (scrap.rs:108): money, `Parted` memory, fear, dread, tie; whoever has `compelled < 0.24` runs. The door for the Intake: keep it, replace what it books.
- Trade-in ("buy a new one, leave the old one") does not exist: `Aim` + one branch in `about_a_part` doing both halves, books first, scene after. Selling to an NPC at the Store: `has_one_of_them` (:411), `sell_android` (made.rs:1377).
- People also come for `Goal::Shop`: `serves(RECYCLER) = [Shop, Charge]` (society.rs:328) and `pick_place` has NO AGE GATE: children shop at the yard today. Also `Goal::Forage` -> `gleaned` (scavengers in the heap, stage.rs:1652), adults only.
- Supply: with the odds above a town sends few a week. For a line that never looks empty: 24-40 inmates already there on the first morning, slow travel, and people sent round again; every new android is a new `Person` for ever (`people` only grows, one file each).

## 14. Reuse, replace

Reuse unchanged: comes_off/goes_on/felt, Leave, sees_it_coming, stirred seam, seen_from_the_shelves, unmade_by, sent_to_the_yard's money and ties, head prices, over_a_part, bystanders, has_its_say, notions queue, gives_word, would_have pattern, `belts` for loose things (scrap.rs:782), take_hold/wrest (L/beast.rs:886/1095: how something large lifts a living person: Hung + Hang, plan cleared, fear 1.0, scream, dire noise; freed: flees 14 s).
Replace: `Ask::Undo` jobs, `comes_apart`, `in_the_yard`, `yard_at_night`, `works.belt`/`Load`, `under_the_press` as the only end, `Step`-less patients of `at_the_works` at RECYCLER, `free_stand`'s CONVEYOR branch (bay.rs:317). Old saves hold such jobs and belt loads: finish them when loading; keep the types readable.

## 15. Traps

1. Dice: androids and their business throw their own (`other_dice(id)`, `Rng::new(hash(self.seed, &[id, step, TAG]))`, `rng.fork("tag")`). One extra roll of `soc.rng` changes every born person's day; test `the_same_people_and_then_the_others` (made.rs:1781). Nothing may change among people where no android is concerned.
2. `Noise{dire: true}` makes everybody in earshot startle or flee (`alarmed`, sense.rs:652), staff included. Ordinary operation: `plea: Plea::Weight` or no noise; dire only for screams, and staff who relish it must be excused.
3. Staff are made: `looks_on` would make the butcher sad and run to help. Excuse whoever works there (relishes, or `post == lot`) before anything else.
4. `stays_there` keeps only `Stay::Still` in the plan and drops every reaction but Held/Startle/Gawk, and sets `Act::None`. Do not fight it; write after it.
5. `take(limb)` directly = no feeling, no memory, no look. `refit(id)` after every change of parts.
6. Saves: append enum variants, `#[serde(default)]`; ledger for models, props, goals, buildings; `Works::rename` for every Id.
7. No one under 18: asked in the core (`Person::adult(&clock)`) and tested (rule 6). `tie()` returns 0 for them (ropes.rs:62), `Bind` refuses. For androids `adult` is always true (`age` = GROWN, person.rs:539).
8. `gives_it_up`, `noted`, `keep_hours`, `leave_post` keep lists in step: always go through `put_android/assign_android/post_android`.
9. The main thread never waits for the stage lock (`try_lock`).

## 16. Judgement of the planned backbone

1. bloom_mill, stateless `pose(kind, option, seed, t, body)`, only (job, t) saved: FITS, it is the natural shape for this code (books + derive). Conditions: t in real seconds; two kinds of cue, effects (executed by the books, always, in order) and shows (only when watched); names `&'static str`; a function `cues(kind, option, seed, t0, t1)`; phases marked "needs hands"; a halted job keeps t. The body the machine sees comes from the animator on the main thread; the life thread must not need it: there an estimate from the height will do (`Build::of(tall)` in the crate).
2. Rigs drawn by the bridge from a snapshot: right; nothing of it in Events.
3. A plant module in core: right; put it in `Works`, one truth per person = `Droid.berth`, queues derived from it as `Roll` does; `watched` decides fine or coarse steps.
4. Crushed bodies from the real mesh: needs a saved state on `Droid` that enters `key()` (droid/mod.rs:817), or the bridge never rebuilds the body.

## 17. Questions the design must decide (with my recommendation)

1. Is somebody pressed into a cube still alive and awake? Yes: alive, on, `go() == Not`, new `#[serde(default)] pressed: Option<..>` on `Droid`; a muffled voice, hears, does not see; death (`die_before`) only in furnace or shredder of the head, never for `fate.deathless`. So the cube keeps name, memory, owner, and can be bought back.
2. Fine steps when? When the player is within REACH of the lot (`watched`), else every 2 game minutes; same function.
3. How many whole bodies at once? At most 40 on the lines within reach, the rest heads (cheap) or cubes (objects with a voice). A hard number in the plant, not in muster.
4. Who works there? 8-12 androids of two or three new models as Labourer/Mechanic/Guard through `assign_android`, plus one born person who signs. No new Role at first.
5. Are all of them cruel? No: relish as a value 0..1 from mind and tags; about two thirds high, one indifferent, one who suffers. Otherwise there is nobody to talk round or bribe.
6. Who decides the option of a job? The worker's weighted list at the moment of taking the job, once more at marked points; the language model only adds weight.
7. Does a station wait for its worker? Strapping, starting, cutting by hand: yes. Belts, rails, crusher: no.
8. What does the victim know? Only what it saw, heard or was told; stored, saved, spoken, given to the model. At first most have only been told "it is your turn".
9. Can the player be hung up? Not in the first version; near misses through Tugged/Jolt/Hurt. `Carried` + `struggle` (beast.rs:1112) exist for later.
10. Children: take `Shop` from `serves(RECYCLER)` for whoever is not grown (gate in `pick_place`), no minor beyond the Intake door, none as witness of a cut; a test for a month of days.
11. Is rescue a crime? Yes (theft from the firm), and at the same time `Deed::Saved` for the one rescued and all who saw it: both weigh.
12. What does the town think? Let the deeds run through news and gossip; no "reputation" number.
13. What feeds the line? First-morning inmates + trade-ins + strays brought by finders (`Bear::Sell`) + places getting rid of theirs (`thinks_of`, 0.03 a night below health 0.30); if that is too little raise `Aim::Sell` odds only where a mill stands.
14. Clone: a new `Person` through `make_android` (made.rs:1243) with genome, gist, memories and ties copied, `Past` entries for both, `Copied` deed; the original stays a different Id. Both remember up to the copy.
