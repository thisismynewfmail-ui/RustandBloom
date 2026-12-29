# 33 · The flow and the simulation

Read with 30 (it wins), 40 and 41. L/ = rust/crates/bloom_core/src/life, C/ = bloom_core/src, M/ = bloom_mill/src, G/ = bloom_godot/src. Lines read at db6f7a2; nothing of the game was compiled for this page. **TRIED** = run in a toy works without people, `scratchpad/mill/flow_proto` (`rustc -O src/main.rs`; its `flow.rs` is 1.1, ready to be copied): those numbers are measured, all others are reckoned. (DECIDED) = mine.

## 0. In short
1. The works is a **plan of ways** (M, plain data) and a **flow** over it (M, whole numbers, 250 lines, knows nobody). It says what has happened; the core answers. One lump of 200 s and 4,000 steps of 0.05 s give the same state to the last bit (TRIED, ten days).
2. **The Line is a closed ring** (398 m, 20.7 real minutes a round). Whoever is not called goes round again, past everything, over the fires. It cannot block.
3. **Nothing begins that cannot end**: a job reserves room for everything that will come out of it. 960 rounds of random sabotage (stops, power cuts, a stopped rail): nobody lost, nobody doubled, every time at work again a day later (TRIED).
4. **It must not live on the living alone.** Fed only with somebody it stands idle or eats a town in a month. The cart brings what is nobody's all day (scrap; headless bodies): 6 stations at work at any moment, 24 in any quarter of an hour, and 14 people always hang there (TRIED).
5. The vault stays what it is in the books: `HEAD_SHELF` places and `Berth::Set`. Everything else that is somebody is `Berth::Line(house, token)`, and is in no town's `folk` while it is there.
6. A deed is done by the function that does it today (`comes_off`, `goes_on`, `switch_android`, ..). New doors: `is_pressed`, `strips`, `forgets`, `double`, and ONE door for death, `ends`.
7. Mercy has a price list at the Intake desk. The works is not hatred; it is a service.

## 1. The plant

### 1.1 M/flow.rs (tried; copy it, add serde)
```rust
pub type Ms = u64; pub type Um = u32; pub type Tok = u32; pub type St = u8; pub type Tr = u8;   // ms, micrometres, numbers
pub enum End { At(St), Node(u8) }                                   // a station's door, or a switch
pub struct Stretch { pub id: &'static str, pub from: End, pub to: End, pub um: Um, pub mm_s: u32, pub pitch: Um, pub cap: u8, pub rigid: bool, pub circuit: u8 }
pub struct Graph { pub posts: Vec<Stand>, pub ways: Vec<Stretch>, pub nodes: u8, /* switch x station -> next way, shortest by metres */ way: Vec<Vec<Tr>>, on: Vec<Tr> }
impl Graph { fn st(&self,&str)->St; fn tr(&self,&str)->Tr; fn into(&self,St)->impl Iterator<Item=Tr>; fn out_of(..); fn check(&self)->Vec<String>; }
pub enum Where { On(Tr), In(St), Kept(St, u16), Floor }
pub struct Token<C> { pub id: Tok, pub at: Where, pub to: Option<St>, pub by: Tr /* which door, if a station has two; 255 */, pub c: C }
pub struct Run { pub toks: Vec<Tok>, pub t: Ms, pub long: Ms, pub due: Vec<Ms>, pub done: u8, pub jam: Option<Ms>, pub over: bool }
pub struct Post { pub run: Option<Run>, pub halt: bool, pub asked: bool, pub told: bool, pub not_before: Ms }
pub struct Lane { pub q: Vec<(Tok, Um)> /* furthest first */, pub owed: u8, pub halt: bool }
pub enum Hap { Beat /* every 5 s */, Past(Tok, u8), Door(Tok, St), Idle(St), Deed(St, u8), Jammed(St), Over(St) }
pub struct Flow<C> { pub now: Ms, pub toks: Vec<Token<C>> /* by rising id */, next_id: Tok, pub posts: Vec<Post>, pub lanes: Vec<Lane>, pub power: u8 /* a bit a circuit */, out: VecDeque<Hap> }
impl<C> Flow<C> {
  pub fn next(&mut self, g: &Graph, until: Ms) -> Option<Hap>;      // the next thing before `until`; None: it is that time
  pub fn add(..)->Tok; gone(Tok)->C; put(Tok, Tr); off(Tok); keep(Tok, St, u16);
  pub fn owe(&mut self, Tr, u8); emit(Tok, Tr) /* into a place that was owed */; let_off(Tr); room(&g, Tr)->bool; clear(&g, Tr)->bool;
  pub fn begin(&mut self, St, Vec<Tok>, long: Ms, due: Vec<Ms>, jam: Option<Ms>); over(St)->Run; at_door(&g, St)->Vec<(Tr, Tok)>;
  pub fn sound(&self, &Graph) -> Result<(), String>;                // everybody in exactly one place, nobody through anybody
}
```
`next` works in this order, always by rising number, so nothing depends on the length of a step: what is waiting to be told; switches (the way with the lower number goes first where two join); stations that are over and whose ways out are clear; idle stations with their time come; then forward by the smallest time to the next event; deeds, jams, ends; the beat.
Rules that keep it from locking (each was found by a lock in the toy):
* **Reserve first.** `begin` only after `owe` for every `Out` and `Pass` of the score; `room` counts what is owed.
* **Belts have a gate, not a brake.** Things slide up to the gate and lie against each other. Only chains of cups and lifts stand as a whole (`rigid`). A station that collects several things (five arms for a cube, six loads for the furnace) never hangs on a rigid way: `check()` refuses it. With belts that stand as a whole the works died in two days (TRIED).
* **A siding is entered only if there is room**, else one goes on round. The ring has 166 places (KURO 140) for 40 frames (34).
* A place is clear when the last one has gone a pitch along. Things put down together lie in a heap at the mouth and leave one after the other.
Cost: 0.9 microseconds a step in sight; 12 to 16 ms a simulated day and works (TRIED, release).

### 1.2 M/plan.rs: the table
`pub fn plan(house: u8, long: &dyn Fn(&str) -> Option<f32>) -> Graph`: names, ends, speeds and room stand here, the architect's `Canvas.tracks` (polylines by the same names, `track::Track`) give the true metres; without them the nominal ones, KURO x 0.85. `pub struct Stand { id, name, floor: i8, circuit: u8, hands: u8, secs: [f32; 2], built: bool /* a head runs it */ }`. A station is saved by its id: the ids of the station designers win; only this table changes.

**Ring** (rail, 0.25 m/s, frames 2.4 m apart): `J7` -r1 40- `S14` -r2 10- `J14` -r3 116- `S40` -r4 10- `J40` -r5 36, round over the fires- `foot` -r6 176 up, 0.50 m/s- `S7` -r7 10- `J7`.
**Loops** (0.30 m/s, spurs 0.35, 2 places a spur): -7: `S7` 8 `H` 9 `W` 7 `J7`; H -> hang (13 m, empty frames, 6 places) and H -> hang (6 m, `7-d`, those to be taken down whole), W -> sorter 6, sorter -> J7 6. -14: `S14` 6 `B1` 8 `B2` 8 `B3` 8 `B4` 8 `J14`; B1 -> undoer.a, B2 -> undoer.b, B3 -> header, B4 -> drain, 5 each; undoer.a -> B2, undoer.b -> B3, header -> B4 (the empty frame), 6 each; drain -> J14 8; header -> drain 7 (the trunk stays on its hook), drain -> unwind 6. -40: `S40` 8 `C1` 9 `C2` 9 `C3` 8 `J40`; C1 -> cuber, C2 -> platen, C3 -> shredder 6 each; cuber -> C2, platen -> C3, shredder -> J40 6 each (empty frames).
**In**: intake -> strip lift 9 m 0.5; gate -> hopper chute 3.3 s (12 places); gate -> hang lift 12; strip -> wash -> hang rail 5+5 at 0.35; hang -> sorter 9; strip -> store lift 9 (belongings); strip -> baler chute 4.4 s (rags); strip -> reader cups 24 m 0.4 (heads that came alone); hang -> store lift 12 (whole ones).
**Heads** (cups 0.4 m/s, 0.8 apart): header -> reader 16; reader -> quiet belt 4; reader -> stacker 7; quiet -> stacker 6; stacker -> reader 6 (had out again); stacker -> graft, clone, rebuild 14; clone -> stacker 14 (two places); stacker, graft, rebuild -> store lift 26 to 34 at 0.5; stacker -> cuber chute 4.4 s.
**Parts**: undoer.a, .b -> tester belt 12, 10 at 0.3; drain -> tester 8 (good trunks); tester -> pegs cups 16; tester, unwind, pegs -> hopper chutes 2.7, 2.9, 1.6 s; pegs -> store lift 34 (10 places); pegs -> rebuild cups 6.
**Breaking**: hopper -> jaws, shredder, cuber belts 8, 9, 8; jaws, shredder -> magnet 9; magnet -> furnace drop 2 s (12); furnace -> ladle 9 at 0.4; ladle -> forge belt 8; ladle -> store hoist 52 at 0.6 (12); forge -> hang hoist 44; cuber, platen -> stacks belt 10, 11 at 0.2; stacks -> store hoist 50; stacks -> furnace 14; baler -> furnace 12.

| floor | stations (nominal seconds; h = wants a hand, b = a head runs it) |
|---|---|
| 0 | intake 16-24 h, gate (weighbridge, no job), store 9-16 h |
| -7 | strip 35-55 h, wash 18-26, hang 22-32 (nobody's 12-16, taken down 16-22) h, sorter 40-65, again 12-16 b |
| -14 | undoer.a, undoer.b 55-90 h, header 32-52 b, drain 26-38, unwind 30-46 h, tester 10-14 |
| -21 | reader 32-55, again 11-15 b, quiet 14-40 h, stacker 14-18 b |
| -28 | graft 60-100 h, clone 150-220 b, rebuild 100-150 h, pegs 8-10 |
| -47 | hopper 4-6, cuber 38-60, platen 32-44 b, jaws 22-32, shredder 26-44 b, magnet 18-26 b, stacks 14-20, furnace 70-95 b, ladle 50-66, forge 36-50 h, baler 24-30 |

31 in all. The score's own length rules in the game (today's `cuber` is 24 s, `undoer` 58 s). Circuits (bits of `power`): 0 rail, 1 belts and cups, 2 chutes (cannot be switched off), 3 lifts, 4 stations of -7 and -14, 5 foundry, 6 heads and making, 7 the current in frames, cups and racks.

### 1.3 L/mill/mod.rs: what is saved
```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Mills { pub fitted: bool, pub all: Vec<(Place, Mill)>, pub next_lot: u32,
  #[serde(skip)] pub watched: Option<Place>, #[serde(skip)] pub scores: FxHashMap<(Place, St), Arc<Score>>, #[serde(skip)] pub said: Vec<(Place, St, Voice, &'static str)> }
pub struct Mill { pub flow: Flow<Cargo>, pub names: [Vec<String>; 2] /* stations and ways as they were numbered when saved: `renumber(&Graph)` on opening */,
  pub seen: f64 /* game time it has been run to */, pub rest: f64 /* of a millisecond */, pub tasks: Vec<(St, Task)>, pub gate: Vec<Arrival>, pub lots: Vec<Ticket>, pub orders: Vec<Order>,
  pub wares: Vec<Ware>, pub tank: [f32; 8] /* kg, by Bulk */, pub off: Vec<(u32, u32)> /* seed of a limb -> lot it came off */, pub built: Vec<(St, Id)>, pub crew: Vec<Hand>, pub keep: [u8; 2], pub spent: (i64, f32), pub hush: [Ms; 7], pub look_next: Ms }
pub enum Cargo { Soul(Ride), Part(Lump) /* a limb; or a trunk with whatever is on it: nobody */, Block(Vec<Lump>), Load(Bulk, u32 /* g */), Goods(Vec<Stack>), Frame }
pub struct Ride { pub who: Id, pub lot: u32, pub fate: Option<Fate>, pub begun: bool, pub since: Ms, pub rounds: u16, pub calm: bool /* told to be off first */ }
pub struct Task { pub option: String, pub job: Job /* serde; whole, as it was when it began: 28 par. 3 */, pub hands: Id, pub slow: f32 /* 1, or 1.6 without a hand */, pub order: u32 }
pub struct Arrival { pub who: Id, pub what: Vec<Lump>, pub by: Id, pub at: f64, pub wishes: Vec<Wish> }
pub struct Ticket { pub no: u32, pub who: Id, pub name: String, pub model: (Class, u8), pub by: Id, pub when: f64, pub paid: f32, pub steps: Vec<(f64, Step)> /* at most 14: the 2nd goes */ }
pub enum Step { In, Emptied, Hung, Sorted(Fate), Lost(Seat), HeadOff, Read, Quiet(u8), Racked(u32, u8), Out(Wish), Graft(u16), Copied(Id), Pressed(How), Stacked(u16), Sold(Id, f32), Fetched(Id), Missing, Ended(u8) }
pub enum Bulk { Metal, Wire, Oil, Shell, Glass, Rubber, Cells, Rags }
pub const BUILT: u32 = 0xFFFF_FF00;   // Berth::Line(house, BUILT | st): built into that station
pub fn key(l: Place) -> u32 { (l.0 as u32) << 16 | l.1 as u32 }
impl Mills { pub(super) fn rename(&mut self, re: impl Fn(&mut Id) + Copy); }   // rides, tasks, tickets, crew, built, orders, wares, every Lump
```
Invariants (`fn sound(&self) -> Result`, asked in every test and once a night in debug): `flow.sound`; a person is `Berth::Line(k, t)` exactly if token `t` of works `k` is a Soul with that `who` (or `built` has them); nobody in two tokens; empty and full frames together are `frames`; the lot of every Soul is in the ledger. 200 tokens a works, about 0.5 MB of JSON for 18 of them.
Core gets the crate as a dependency (bloom_core/Cargo.toml). Rigs: `station::rig(id, house) -> &'static Rig`, one `OnceLock` each, all filled by a thread at the start of the game and shared with the bridge: 27 to 52 ms a rig, 0.01 to 0.02 ms a score (TRIED), parts have the same names and order whatever variant or house (TRIED on five; make it a test).

### 1.4 L/mill/run.rs: one integrator
```rust
pub(super) fn the_mills(&mut self)                     // L/society.rs:766, the last call in `pass`, after `the_two_houses`
  // each works: watched: every step; others when 2 game minutes have gathered; never more than 2 days at once (as `works.seen`)
  // ms = gone * 1000 / self.pace + rest;  while let Some(h) = mill.flow.next(&g, until) { self.it_happens(l, &g, h) }
fn it_happens(&mut self, l: Place, g: &Graph, h: Hap)  // Beat => beat; Past => sees (5.1); Door => is_next (5.1); Idle => takes_up; Deed => does; Jammed => sticks; Over => lets_go
fn beat(&mut self, l)      // 1 the gate lets one in, if `strip` has room   2 whoever is begun and has nowhere to go: the next station of their fate with fewer than 2 coming
                           // 3 if more than keep[0] wait (nobody's: keep[1]): the one there longest, of those for whom a door is free, is begun   4 crew (4.2)   5 what stands still (1.6)
                           // 6 every 90th beat: moods, voices out of sight, staff's needs   7 whoever passes `foot`: to the sorter again, if fewer than 2 are; frames to hang, at most 4
fn takes_up(&mut self, l, st) // who is at the door -> option (4.3) -> Job -> score -> reserve -> begin; the vault: put away, else an order (2.3), else the one not looked at for a day, one each 80 s
fn does(&mut self, l, st, n)  // the n-th deed of the score: table 1.5. The deed is asked of `score.deeds()`, and `done` is counted by the flow: never twice
fn lets_go(&mut self, l, st)  // over: where each one goes, and the ledger
```
`keep` = [14, 10] in a METRO capital, [10, 10] town, [12, 8] KURO capital, [9, 8] town. So the Line is never empty, throughput equals supply, and whoever has been begun is finished first. Seed of a job: `hash(seed, &[l.0, l.1, st, number of the job, 0x3111])`; of everything else here `Rng::new(hash(seed, &[l, token, moment, TAG]))`; never `self.rng`.
The mill is never taken out of `works` while it runs: `whereabouts` and `being_seen_to` ask it in the middle. Borrow it for a line at a time.
Opening a save: scores are written anew from `Task`; if the times differ, `due` is taken from the new score and `t` put between deed `done-1` and `done`.
