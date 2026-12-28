# 23 · bloom_arms as the template for the machine crate

Read 28 Dec 04:38-05:00 UTC, HEAD 9b61704. `A/` = rust/crates/bloom_arms/src/, `C/` = rust/crates/bloom_core/src/, `G/` = rust/crates/bloom_godot/src/, `M/` = rust/crates/bloom_mill/src/.
While I read, the lead drafted most of `M/` (dice, paint, stuff, kit, shapes, rig, body, score, arm, draw, a first station; check, press, the table of machines and the bridge are missing; when I looked nothing had been compiled). So section 1 reviews that draft as of 04:56, and the API in section 10 completes it with its own names and units (metres, `Id`, `Stuff`, `Spot`, `Way`, `Pose`).
I compiled nothing. (measured) = from time stamps cargo left in rust/target, or by running the already built `target/quick/examples/icons`. (est.) = arithmetic. (unverified) = not checked.

## 0. Verdict on the planned backbone
1. Own crate, no people, no engine: right. Copy ideas, do not depend on bloom_arms (section 8). It will not stay "seconds" if it grows like bloom_arms (section 7), and each change of it rebuilds bloom_core (3-6 min): look at machines only through the crate's own example.
2. "One data texture with bone matrices": right, and the game has it already: `G/flock.rs:361-400` with `godot/shaders/beasts.gdshader:31-52`. Copy that, not the skeletons of `G/arms.rs`.
3. pose(kind, option, seed, t, body) without memory: right; it is what `A/mech.rs` does (`Reload::at(t)` :649, `cues(from, to)` :666).
4. bloom_core needs rigs without paint: give `Bench` a dry mode now. bloom_arms has none and pays (section 3, end).
5. The weak spot is cost: an arm of the draft has 53-70 bones and 2,100-2,700 quads, two thirds of them hose (section 9).

## 1. Review of the draft (worst first)
1. **Left and right are swapped** (`M/body.rs:143 let left = up.cross(back)`; also :3, `Part::side` :51, `M/rig.rs:21`). Somebody who looks along -z with y up has +x at their RIGHT (docs/ARCHITECTURE.md:30; `C/body/skeleton.rs:56`, L is at -x). up x back = +x. So the lay figure's `ShoulderL` stands where the real android's right shoulder is: every score tried on it will cross its arms on real ones, and no picture shows it, because the figure is symmetrical. Cure: say "x towards their right hand" everywhere, s = -1 for L and +1 for R in `Figure::pose`, `side()` turned round; put a red mark on the figure's left arm.
2. **An arm leaps to the machine's origin after `take`** (`M/score.rs:387`). `take` turns the arm's last goal into `Spot::Was(i)`, which `Rig::frame` (`rig.rs:327`) reads as `things[i].from`. As soon as a later key exists (every `give` makes one), `Score::pose` :571 fills `from` with the current resting place, `On(tool)`, whose bone is not solved yet: IDENTITY. Cure: as `seize` :462 does it, write the old place down when `take` is called: `let l = things[i].keys[last before the grip].v; tip.v = l.at.off(l.turn * o)`; then `Spot::Was` can go.
3. **Round things are wound the wrong way** (`M/kit.rs:409 round`, `:491 loft`, the flip in `skin` :377). `across(d)` gives (r, r x d, d) and r x (r x d) = -d, so these run clockwise about their axis while `gut` :472 (y = d x x) runs the other way. Checked with f32 in Python: (a) flat steps (flanges, brims, a `lathe` line straight out or in) have `out` across the normal, so `q.dot(out) < 0.0` is decided by rounding: 13-15 of 24 such facets looked inward with a tilted axis, all or none with an upright one; (b) letters and dials on `tube, cone, lathe, loft` come out mirrored, on `gut, pipe` they read right. Cure for both (0 wrong, letters right): `- y * a.sin()` in `round` and `loft`, and flip only when `q.dot(out) < -0.05 * q.length() * out.length()`.
4. **Bones made inside `both()` get a mirrored rest matrix** (`bone_r`: rest = xf * .., xf has scale -1). Winding turns over (culled, or lit from behind: arms.gdshader:69 flips normals by FRONT_FACING) and `to_scale_rotation_translation` in `bend`/`lies` returns nonsense. **The picture tool hides this**: `M/draw.rs` drops back faces by their normal, the engine by winding. Cure: when `xf.matrix3.determinant() < 0`, store `rest = xf * T * R * S(-1,1,1)`, start `on()` for that bone with S(-1,1,1), keep `flip` on `Bone` so that `Pose::turn` negates turns about y and z; test `det > 0` for every bone of a solved frame.
5. **Letters under `both()`** are mirrored too; bloom_arms needed a second function for it (`Cut::write`, `A/kit.rs:470`). Keep "det < 0" in `Cut` and write from the other end.
6. **What hangs on a chain link, hose end or ram rod is lost**: `solve` :277 places ordinary bones first and `joins` last, so a bone with a `free` ancestor, and `Spot::On(free bone)`, are worked out from IDENTITY. Cure: after the joins do once more every bone with a free ancestor (list made in `Rig::of`).
7. **Order matters and nobody says so**: an arm is bent when its foot's turn comes, with the bones "known by now". A goal on a bone (or a thing on a bone) with a higher number reads IDENTITY. Cure: carriers before arms, held by check no. 6, or two passes.
8. `Track::go` :86 drops every key after t0 (`retain`), so a mishap written in afterwards silently erases the rest of the job; `hand_at` :314 can push keys out of order, and `partition_point` then reads nonsense. Add `debug_assert!` on time order and an `insert` for mishaps (shift everything later).
9. Arms with only `open`, `roll` or `shake` are skipped (`pose` :544 asks for `tip` and `way` alone).
10. **The light is in the paint**: `tile()` :266 uses `Facing::of(rest normal)`; a box on something that turns carries its bright top round with it. `skin` avoids that, boxes do not. Cure: `Bone.turns`, painted as `Facing::Side` with `edge` 0.
11. `hull` :297 drops faces with `n.length_squared() < 1e-8`: copied from a kit in texels; in metres that is any face under about 7 mm square. Use 1e-12.
12. `self.dice.next()` for each face (:265): one solid more repaints everything after it, and two pictures cannot be compared. Seed by place: `mix(seed ^ hash(bone, middle in half texels))`.
13. `part_planes` (`rig.rs:485`) compares within (bone, direction): 5,000 faces to the front are 12 million pairs. Put the plane's distance into the key and look into the two neighbouring drawers.
14. Pits, rust and wire throw single squares (`at(u, v, ..)`). The house learnt the opposite ("Do not strew squares", docs/systems/weapons.md; `A/paint.rs:422 measure`, its test wants `strewn < 0.006`). Dirt is wanted here, but hold clean stuffs to 0.006 and rusted ones to about 0.03, or it is mud from ten metres.
15. `letter()` (`M/paint.rs:451`) has M, N, W three squares wide; `A/mark.rs:64 PUNCHES` has them four and five wide and readable.

## 2. The geometry kit of bloom_arms (what is proven)
* **Texels, 48 to the metre** (`TEXEL`, `A/kit.rs:15`; world, bodies and props have 32). Muzzle -z, up +y, right +x. Everything is quads: `Face { p: [Vec3;4], n, uv: [Vec2;4], tile: u32, bone, slot, two }` :51, one flat normal, corners "back above, back below, front below, front above". No smooth normals.
* `Bench` :143 holds `lumps, faces, tiles, look, at: Points, joints, dice, slot` and privately the current `bone` and matrix `xf`: `on(bone, |b| ..)` :184, `turned(about, deg, ..)` :197 (y * x * z), `moved` :201, `both` :205, `spot(p)` :210.
* Solids return `Cut<'_>`, the faces just made:

| fn (A/kit.rs) | what | quads |
|---|---|---|
| `hull(c: [P3; 8], mat)` :260 | any eight corners; faces without area left out | 6 |
| `cube(c, s, mat)` :282, `cube_r(c, s, deg, mat)` :288 | block from its middle | 6 |
| `taper(back: [z,y,w,h], front, mat)` :297 | two different ends | 6 |
| `bar(c, side, back, front, mat)` :308 | square bar on its corner: how "round" is drawn | 6 |
| `drum(ring, back, front, mat)` :329, `slab(ring, x0, x1, mat)` :335, `post(ring, y0, y1, mat)` :342 | corners drawn out along z, x, y; ends are fans from corner 0: **convex only** | n + 2*ceil((n-2)/2) |
| `oct(c, r, back, front, mat)` :394 | eight sides | 14 |
| `rod(a, b, thick, cornered, mat)` :401 | from point to point | 6 |
| `gem(x, y, z, side, out, mat)` :419 | square on its corner, both flanks | 12 |
| `plate(x, y, z, rows, mat)` :430, `plate_at(at, along, down, rows, mat)` :434 | sheet cut out by letters, seen from both sides | 1 (2 drawn) |

* **UVs**: `face()` :244 gives each face its own painting, `count(len) = (len + 0.02).round().max(1)` squares each way (:169), `uv` in squares of that tile. Squares are square to half a texel a face.
* Painting on a `Cut`: `draw(on: F, |tile, dice| ..)` :449, `print` :459, `write` :470, `bore`, `vents`, `band`, `inlay`; `F` names faces and groups.
* `lump()` :235 notes the box round each solid with its bone, for `check.rs` and `mark::hidden` only.
* Faces in one plane: `model::part_planes` `A/model.rs:142` lifts the later one by 0.035 texel. It came late; six part files had each written their own (edge.rs:28 `file`, gutter.rs:213 `hairs`, string.rs:60, tarnish.rs:190, gilt.rs:29, union.rs:21). Lesson: one cure in the kit, none in the machines.

**Pieces inside the part files worth porting by hand** (private, but looked at for months; the draft already has flange, girder, gear, saw, worm, hook, talon, spine, ribs, dial, lamp, coil, hose, chain, ram): mitred bends, every other piece a hair wider `chain(b, across, &[Stop], mat, then)` string.rs:35 · strap along points edge.rs:86 · bed spring gutter.rs:328, hose clamp :323, hand wheel :884, cinder.rs:246 · chimney with a glimmer inside cinder.rs:261 · plate cut out by letters into solid runs `forge` edge.rs:137 · tile painters `area, stripes, rivets, seam, capped, lid, screwed` gutter.rs:104-175, `engraved` cinder.rs:183, cracks with fire in them `crazed` gutter.rs:87. Grown things: tools/blender/kit.py `limb` :192, `spine` :203, `ribs` :229. A chain that swings, collides and rattles is `C/anim/links.rs`: stateful, 0.3-1.2 ms a frame for 3.4 m (logs), for one chain in a hand, not for sixty hooks.

## 3. Paint of bloom_arms
* `Mat` (`A/paint.rs:51`): `ramp: [u32; 6]` dark to light, `fall, grain, clump, edge, belly, fleck, weave, glow, sheen, role`. `tidy(ramp, sheen)` :204 forces even steps in OKLab (0.034-0.062, to 0.102 for mirrors), darkest at least 0.195.
* `Tile` :239 = `w, h, px, mat, way: Facing, step: Vec<i8>` (which step each square is on; -1 = drawn by somebody) `, by: Vec<u8>` (who). These two let patterns, marks and wear go over a painting later and spare drawings. The draft has dropped them: then rust and dirt must be painted in one go (it does so), blood and use in the shader.
* `Tile::of(mat, w, h, way, dice)` :322 = `lit()` :368 (light placed high on a face, not at its ends, by `Facing::{Top, Upper, Side, Lower, Under, End}`) then `woven` (`A/weave.rs:61`, 21 weaves).
* **Alpha**: 0 hole, 255 matter, 254 down to 128 shines by itself (`shine(glow) = 254 - glow*126` :151). Read it at mip 0 (arms.gdshader:51); averaged alpha means nothing.
* `skin.rs`: 26 patterns laid over the whole weapon *under* the light, `type Drawing = fn(&Skin, &Spot) -> Ink`; `lies()` :421 finds where each square is in space. `mark.rs`: `stamp` :130 where there is room, `chip` :173 wear on edges, **`seat` :93: dark where one block stands on another; worth copying first, it makes things stand on one another.**
* 423 finishes of 16 makers in `coats/`: machines need one list of stuffs (as drafted) and a set per maker (`Kit` in section 10).
* **Trap**: `Piece::frame()` (`A/frame.rs:66`, for hands and simulation) calls `build()`, which paints every tile, though `model::bare` :113 says "without painting anything". 24,000 are kept, so nobody noticed. A station has a hundred times the texels.

## 4. Mesh, mechanism, and how the bridge moves the parts
* `Model { w, h, px, parts: Vec<PartMesh>, joints, at }` (`A/model.rs:21`), `PartMesh { bone, pos, nrm, uv, idx }`, counter-clockwise from outside, `two` doubled. `Model::of(bench)` :31: one atlas (`pack` :168, rows, tallest first, powers of two, a rim of one square, uv drawn in by 0.02 squares).
* 23 bones for all weapons (`bones!` :30, closed `repr(u8)`). `Joint { bone, pivot, axis, turn, slide, on }` :38. `model::moved` :105 = T(pivot + slide*b) R(axis, turn*a) T(-pivot), parent first, recursive with a linear search: fine for 23, not for 200.
* `mech.rs`: a part is told shares of its way, `Shares([(turn, slide); 24])` :68. A hand is told a *place* (`Where::{Mag, Bolt, Pouch ..}`) and `Reach { from, to, k }` :88. Keep that trick: **between two dynamic goals, work out both now and mix**; no state, and a moving goal stays hit. `Gesture` :126 is static: `keys` eased, `tracks: &[Track(Bone, &[(t, turn, slide)])]`, `mag`/`cargo` intervals, `cues: &[(t, Cue)]`, `at(t)` :606. `Reload` strings open + n * each + shut: `secs()`, `at(t)`, `loaded(t)`, `cues(from, to)`.
* **Cues are half open**, `from < t <= to`. `C/life/wield.rs:143-150` keeps `heard`, which starts at -1.0 so that a cue at 0 is caught, scales time by skill, and hands them on as `Did::Heard` -> `Event::Worked { by, cue, at }` (`C/life/stage.rs:118`) -> sound (`G/play.rs:2021`).
* Chain of command: numbers (`Piece`) -> `Works::of` -> the stage steps t at 20 Hz -> the animator asks `loading(n).at(t)` every frame, places the weapon first and the hands after it (`C/anim/wield.rs:786-835`) -> `Shown { at, shares, .. }` -> `Arm::show`, `bend` in the bridge.
* `G/arms.rs`: `cook(&Model)` :50 on the thread "gunsmith" (`crew::run`), `serve` :69 uploads one finished weapon a frame (`frame()` :137), 420 kept (:23), unseen for 600 frames go first. Arrays VERTEX, NORMAL, TEX_UV, COLOR (r = distance from the fist, g = 0.42 for all: `sheen` never reaches the shader), BONES 4 x i32, WEIGHTS 4 x f32, INDEX turned over (the engine wants clockwise). `bend` :428: one RenderingServer skeleton a weapon, `skeleton_bone_set_transform` once a bone, nothing sent while still; hidden parts are scaled to 1e-4; `set_custom_aabb` with 20 texels to spare.
* Other proven ways: a node a part (`G/carts.rs`; `G/movers.rs` with `C/civ/mover.rs` `Motion::{Spin, Swing, Slide, Belt ..}` for wheels of buildings), MultiMesh with one `set_buffer` a frame (`G/blaze.rs:598`), and the **pose sheet**: one RGBAF picture 256 wide, per animal 4 texels (light, state, lamps, weather) + 3 a bone, start in INSTANCE_CUSTOM.x, bones by number in CUSTOM0 RGBA8 (`G/flock.rs:109-138`).

## 5. The offline picture
`A/draw.rs`: a software renderer. `Model::picture(w, h, &View { yaw, pitch, roll, near, fill, dim }, pose: impl Fn(Bone) -> Affine3A) -> Picture` :48, `held(..)` :81 (as whoever holds it sees it), `Picture { w, h, px }` with `stamp`, `larger(k)`, `png()` :180. Depth buffer, perspective-right nearest texel, back faces dropped, light only from the normal (`lit` :39), alpha < 64 a hole, glow lifts toward full light. One thread, no smoothing.
Call: `cargo run --profile quick -p bloom_arms --example arms -- look "Shock Stick" out.png` (also `one hand sheet mats weaves check blend`; `pose=Bolt:1,Mag:0.5` moves parts).
**Speed (measured, quick profile, one thread, 16 weapons)**: build + paint + pack about 2 ms each; with a 512x512 picture 10 ms; with 1920x1920 120 ms: some 30 million picture dots a second. A station at 1600x900: 0.1-0.3 s (est.).
It could not be used for machines: bound to `Model` and the closed `Bone`; it **fits the picture to the posed box**, so the scale jumps from moment to moment in a strip; one mesh and one paint; no near clipping; PNG stored, not packed (1740x880 = 6 MB). The draft's `M/draw.rs` cures all of that (`picture(w, h, &Eye, &Room, &Scene)`, fixed eye, several rigs, lamps, haze, heat by bone, streaks, eight threads, packed PNG); what it lacks is glass, the real android, and `Pose.lamp` (it takes the slice and does not use it). The second renderer, `rust/crates/bloom_core/examples/look.rs`, traces rays through real blocks, furniture *and* real androids (`World::body(&Painted, at)`, `Tri { p, uv, skin }`) on all threads: give it machines later, for "station in its hall with real androids".

## 6. The tests, and which a machine needs
`check.rs:9 faults(&Piece) -> Vec<String>` says in words what is wrong; one test runs all makers x kinds x 5 grades x 3 and prints each sort of fault once with its count (:160).

| held today | how | for machines |
|---|---|---|
| hands and eyes know where to go | `Points` by kind | 1. sockets a kind promises exist: in, out, stand, hand, stop, noise |
| what must move has faces and a joint | `need: &[Bone]` | 2. every bone has faces, a child or a socket; every name asked for by a score exists (`Rig::bone` panics: run every score once) |
| nothing hangs in the air | boxes of lumps grown by 0.3 texel, union-find, at rest | 3. with *turned* boxes (an axis-parallel box round an 8 m strut touches everything), at rest **and at 8 moments of each job**: a bone's solids touch its carrier's |
| no two faces in one plane | pairs, 0.03 texel, overlap 0.3 | 4. with drawers; between bones at the 8 moments |
| length, <= 2,600 triangles, painting <= 512x256, no NaN | constants | 5. budgets of section 9 by kind; the swept box stays in the station's floor plan |
| loading ends where it began, is never silent, puts in what was missing, 200 moments finite (mech.rs:748) | loops | 7. a job ends in the pose the next one begins with; every cue once whether stepped by 1/60, 1/20 or 1 s; whoever is seized is let go or passes on |
| a shot settles (mech.rs:777) | | 8. nothing jumps: no bone more than 0.35 m or 35 degrees in 1/60 s except under `Ease::Hit`, `Snap`, `Drop` (this one finds nos. 2, 6, 7 of section 1) |
| even ramps; metal, dark, trim apart (`Mat::apart` 0.035-0.10); clean paint; same twice | paint.rs:469-540 | 9. port ramps, `measure`; apart >= 0.06 between frame, skin and trim |
| skins keep the light, marks read from both sides, wear on edges | skin.rs, mark.rs | 10. one letter test: `F` on box, tube, gut, and under `both()` |

New: 6. **order**: every `Spot::On(b)` of an arm has b < its foot or b on the base; 11. **reach**: `Frame.short[k] < 0.03` at the end of every way, for bodies of 1.1, 1.7 and 2.3 m and without the limb in question; 12. **same answer**: solve(t) after solve(any other t), bit for bit; 13. **clearance**: nothing below 2.1 m over the walkways; 14. all kinds x options, dry, under 5 s.

## 7. Compile times (measured)
bloom_arms, 52,778 lines (38,092 in parts/): `quick` 34, 41, 47 s, usable by others after 14-19 s; release 35-38 s; dev 210 s beside other compilers. About **0.7-0.9 s for 1,000 lines** of builder calls. The page's "two seconds after a change" is the incremental case (unverified). bloom_core (285,668 lines): quick 179-339 s, its tests 486 s, Windows release 193 s; bloom_godot release 306 s.
* A mill of 15,000 lines: 10-14 s from nothing (est.). `quick` is opt-level 1 for workspace crates with overflow checks on; if painting is slow: `[profile.quick.package.bloom_mill] opt-level = 2`.
* `&mut dyn FnMut(&mut Bench)` rather than `impl FnOnce` in helpers with large bodies: each call site is compiled anew otherwise.

## 8. Depend, copy or write anew
| file | verdict | why |
|---|---|---|
| dice.rs (68 lines) | copied | leave `mix`, `at`, `Dice` as they are: seeds are saved |
| paint.rs + weave.rs (739) | frame copied, own weaves: right | `Weave`, `Role`, `Look` are closed enums, tests tied to makers. Still to port: `measure`, `apart`, the test for even steps |
| kit.rs, model.rs | anew: right | `Bone` 23, `Slot`; `xf, lay, face, pack` private |
| draw.rs | anew: right | section 5 |
| mech.rs | idea only | `Reach`, half-open cues |
| check.rs | shape only | thresholds in texels |
| mark.rs, skin.rs | `seat` :93, letters :64; `drips` :257, `cracks` :267 as functions of (u, v) | bound to `Slot`, `Role` |
Do not split a shared "bench" crate off bloom_arms now: 1,719 parts and 423 finishes would have to come out square for square the same.

## 9. Vertex, memory, budgets
**Vertex to send**: VERTEX, NORMAL, TEX_UV, CUSTOM0 RGBA8 = [bone low, bone high, polish, surface flags]. The engine keeps 12 + 8 (normal and an unused tangent, `C/world/mesh.rs:~100-118`) + 8 + 4 = **32 bytes a corner, 140 a quad** with 16 bit indices (to 65,536 corners = 16,000 quads a surface). Engine skeletons would make 48 and a skinned copy of 20 for each instance.
**Pose sheet**: 4 texels a machine + **4 a bone**: three rows of the matrix and [heat, blood, lamp, belt], because `Pose.heat` and lamps go by bone. 8 near machines x 200 bones = 102 KB a frame, one `update`.
**Paint**: 5.3 bytes a square with its smaller copies: 256x256 0.35 MB (64 m2 of surface), 512x512 1.4 MB, 1024x512 2.8 MB, 1024x1024 5.6 MB. `cast`/`put` share paint: use them for links, bolts, ribs, teeth, rollers.

| shape in the draft | quads | shape | quads |
|---|---|---|---|
| tube with 6 / 8 / 12 sides | 10 / 14 / 22 | flange, 6 / 10 bolts | 68 / 112 |
| **hose, one link** | **34** | **chain, one link** | **48** (60 links: 2,880) |
| vertebra; spine 3 m, 0.2 wide | 72; 1,296 | pair of ribs | 88 |
| hose_still 3 m, r 0.04 / 0.1 | 726 / 390 | gear 24 teeth / saw 40 | 302 / 374 |
| girder 8 m x 0.4 | 504 | hook / talon / cage lamp | 68 / 34 / 74 |
| **arm, reach 2.1 m** (53 bones) | **2,140**, 1,460 of it hose | arm, reach 3.3 m (70 bones) | 2,720, 2,040 of it hose |

A village at noon is 1.0 million triangles with shadows (docs/systems/speed.md); four such arms at each of 28 stations are 0.5-0.6 million alone. Cures: hose link = one ring of 6 quads, no lids (they are inside the next link), the groove painted by `Rings`; links of 9 cm instead of 4.5; chain link = two crossed `sheet`s with the hole in the paint (4 quads), real links only at hooks; `fine: f32` on `Bench` that sets sides, bolts and links, and a far mesh out of the same code. That brings an arm to about 900 quads and 30 bones (est.).
Proposed limits: small machine with a head 900 quads, 256x256, 24 bones; station 6,000 quads, 1024x512, 150 bones; furnace, crane, press 12,000, 1024x1024, 200 bones; all of one mill 130,000 quads, 60 MB of paint.
**Time** (est.): 20 ns a bone, 3-4 us a cord (9 halvings x 14 pieces, `rig.rs:420`): 28 stations with 8 cords each about 1 ms, too much beside 2 ms for all of the main thread. Use flock's rule: full rate within 42 m and in sight, every third frame farther off, every twelfth when hidden (`G/flock.rs` `NEAR`, `beat % 3`, `% 12`).
**Surfaces**: three index lists, not one: *solid* (cull back, no discard), *cut* (sheets, holes: cull off, discard), *glass* (blended; `carts_glass.gdshader` is the model; there is no glass in bloom_arms). docs/systems/speed.md: no `discard` where it is not needed; arms.gdshader discards everywhere and gets away with it because weapons are small.

## 10. The complete public API (D = in the draft, N = proposed)
```rust
// ---- kit.rs: solids
D hull cube stand cube_r taper beam skin lid tube cone lathe vessel pipe gut loft plate sheet quad; bone bone_r part part_r on within moved turned both ring row; cast put put_at; socket lamp
D Cut: draw clad band inlay panel vents stencil sign
N pub fn dry(seed: u64) -> Bench;                        // tile() pushes one 1x1 tile; for core, tests, sockets
N pub fn fine(mut self, k: f32) -> Bench;                // 1 near .. 0.4 far; round things, bolts, hoses ask it
N pub fn solid(&mut self, lo: P3, hi: P3);               // what bodies push against, on the bone being made
N pub fn seat_shade(&mut self);                          // A/mark.rs seat()
N pub fn limits(&mut self, b: Id, d: Dof, lo: f32, hi: f32);   // so that check and `mill` can go through all of a way
N pub fn glass(&mut self, f: impl FnOnce(&mut Bench));   // faces made inside go on the glass surface
// ---- shapes.rs, arm.rs
D bolt flange main_pipe ibeam girder railing ladder gear saw worm(auger) roller hook talon funnel vertebra spine ribs hose_still tendons teeth dial(gauge) rivets cage_lamp coil hose chain cable ram_between
D arm(name, at, deg, Size, Make::{Mill, Bone, Insect, Clinic, Spine}, Tool::{Claw, Tongs, Saw, Drill, Key, Torch, Rod, Needle, Stamp, Hook, Cup, Shears, Eye, Brush, Jet, Bare}) -> usize
N pub fn grate(&mut self, at: P3, along: P3, down: P3, m: Stuff);            // GRATE/NETTING sheet in a rim of beams
N pub fn toothed(&mut self, a: P3, b: P3, r: f32, rows: usize, n: usize, long: f32, m: Stuff);   // shredder shaft, jaw plate
N pub fn bellows(&mut self, name: &str, a: P3, b: P3, r: f32, folds: usize, m: Stuff) -> Id;     // moved by Dof::Size along its y
N pub fn belt(&mut self, name: &str, a: P3, b: P3, wide: f32, r: f32, m: Stuff) -> Id;           // two rollers and a band whose paint runs
N pub fn rail(&mut self, path: &[P3], m: Stuff);         N pub fn trolley(&mut self, name: &str, at: P3) -> Id;
N pub fn tray(&mut self, path: &[P3], n: usize, r: f32, m: Stuff);           // a bundle of cables, one mesh
N pub fn fluid(&mut self, name: &str, ring: &[Vec3], m: Stuff) -> Id;        // a surface that rises and falls: molten metal, oil
N pub fn screen(&mut self, name: &str, at: P3, along: P3, down: P3) -> u16;  // a face the bridge writes on
N pub fn plinth(&mut self, s: P3, kit: &Kit);            // housing with corner posts, panels, plate with a number
// surface flags: 1 belt (uv runs with the bone's 4th number), 2 molten (creeps), 4 screen, 8 lamp (brightness by bone)

// ---- paint.rs, stuff.rs
D Stuff { ramp, weave, rot, run, soot, edge, glow, polish, grain }; 20 weaves; 49 stuffs: rusted riveted plate PLATE_RUST, oily steel ROD/STEEL, ribbed rubber HOSE, bone-like iron BONE/GULLET, HAZARD, GRATE, NETTING, COPPER, SOOTED, FIREBRICK, SHELL, MOLTEN ...
N PORCELAIN (Enamel, no rot, edge 0.8, cracks), OILED (STEEL into OIL_ .25), CARDBOARD_TAG
N Tile::{seam(v), rivets(step), drips(n, c), cracks(n, hot), number_plate(u, v, s)}
N pub struct Kit { pub frame: Stuff, pub skin: Stuff, pub bone: Stuff, pub hose: Stuff, pub trim: Stuff, pub warn: Stuff, pub lamp: Stuff }   // one a maker/quarter of the works
N pub fn measure<'a>(t: impl Iterator<Item = &'a Tile>) -> Clean;      N pub fn apart(a: &Stuff, b: &Stuff) -> f32;

// ---- rig.rs, body.rs, score.rs: bones, sockets, emitters
D Bone { name, on, rest, free }; Socket { name, bone, at, way }; Lamp { bone, at, rgb, reach }; Spot, Way, Reach, Rests, Pose, Frame { bones, things, short }; Join::{Cord, Ram}; Rig::{of, bone, arm, socket, at, still, solve, frame, bounds}
D J (19 joints), Part, Body { at, has, tall }, Held { seat, pins, fight, sees }, Figure
D Score::{new, go, spin, lamp, hand, to, over, wait, point, roll, open, shake, meet, home, thing, take, give, lay, drop, seat, pin, seize, fight, sees, fx, cue, sound, deed, say, done, between, flying, pose, held}; emitters = Emit { t, long, what: Fx, at: Spot, way, much }
N Rig: pub solids: Vec<(Id, Vec3, Vec3)>, pub cut: Vec<u32>, pub glass: Vec<u32>, pub late: Vec<Id> /* with a free ancestor */, pub swept: (Vec3, Vec3)
N Score::insert(&mut self, t: f32, secs: f32) /* room for a mishap: all that is later moves on */;  N Score::carry(&self, t) -> Vec<Id> /* bones the seat hangs on */

// ---- works.rs: the table. Kinds saved by name (serde), like Maker and Class; options by number, at the end only -> C/ledger.rs
N pub struct Kind { pub id: &'static str, pub options: &'static [&'static str], pub foot: [f32; 3], pub jobs: &'static [Job], pub wants: &'static [&'static str],
      pub build: fn(&mut Bench, u8), pub score: fn(&mut Score, &Rig, &Asked), pub idle: fn(&Rig, u8, f32, &mut Pose) }
N pub struct Asked<'a> { pub job: Job, pub option: u8, pub secs: f32, pub who: &'a [Body] }
N pub fn rig(k: Works, option: u8, paint: u8) -> Arc<Rig>;    // painted: only on the bridge's worker
N pub fn bare(k: Works, option: u8) -> Arc<Rig>;              // dry, kept for ever: bloom_core, tests
N pub fn secs(k: Works, option: u8, job: Job, seed: u64) -> f32;   // without a body; the score has to keep to it

// ---- draw.rs
D Eye { at, to, fov }, Eye::round(to, yaw, pitch, far); Room::{mill, plain}; Mote; Scene { rigs, loose, motes }; picture(w, h, &Eye, &Room, &Scene) -> Picture; Picture::{stamp, note, half, png}; hot(h) (= glow_at: put it in paint.rs, the shader needs the same numbers)
N Scene: pub skins: Vec<(&'a [([Vec3; 3], [Vec2; 3])], &'a [Rgba], [i32; 2])>   // an android as bloom_core hands it over (triangles, picture): then a `mill` example in bloom_core shows the real thing

// ---- press.rs: the real android's own mesh (metres, any vertex layout)
N pub struct Dent { pub lo: Vec3, pub hi: Vec3, pub k: f32, pub seed: u64 }
N pub fn crush(p: &mut [Vec3], n: &mut [Vec3], idx: &[u32], d: &Dent);   // toward the box from all sides, in folds; box and k give the same dent every time
N pub fn flatten(p: &mut [Vec3], n: &mut [Vec3], idx: &[u32], y: f32, k: f32);   N pub fn melt(p: &mut [Vec3], n: &mut [Vec3], level: f32, k: f32);
N pub fn strips(p: &[Vec3], idx: &[u32], axis: Vec3, n: usize, seed: u64) -> Vec<Vec<u32>>;
// ---- check.rs
N pub fn faults(k: Works, option: u8) -> Vec<String>;     N pub fn cost(k: Works, option: u8) -> Cost;   // quads, bones, squares, ms
```
**Order that makes victims work** (weapon first, then hands, turned round): 1. solve the pose without anybody; 2. `held()`; 3. the core/animator bends the real android accordingly; 4. its joints become `Body`; 5. solve again, arms reach for it (`examples/first.rs` goes round three times; in the game one frame of lag does the same). The claws then hit even when it struggles. In the core, out of sight: only `between` and `secs`.
**Example** `mill`: `one <kind> out.png [option seed job t]`, `strip <kind> job out.png 16`, `sheet`, `stuffs`, `weaves`, `shapes` (each with its quads under it), `check [kind]`, `cost`.

## 11. Recipes
* **A shape**: a fn on `Bench` only out of `skin, hull, plate, sheet, cast`; its line in `mill shapes`; its quads in the table above.
* **A stuff / weave**: a line in `stuffs!`; a weave also an arm in `Tile::of`; with holes in it the face goes to *cut*.
* **A machine**: a file under M/works/, a line in the table; `mill check` until silent, `mill strip` for every job; its options in `tables()` (`C/ledger.rs:20`) + `cargo run -p bloom_core --example ledger`; a page in docs/systems (tests/docs.rs demands only files of core and bridge, but checks every name a page mentions).
* **A sound**: `every_sound_asked_for_exists` (`C/sound.rs:543`) walks src and ../bloom_godot/src for `Sound { name: ` and `self.hear("`, and three functions' text (:562). It will not see `s.sound(t, "mill.x", ..)`: add the crate to the walk and a split at `.sound(`; names not beginning with `arm.` or `cry.` must stand quoted in sound.rs or sound/voices.rs.
* **In the bridge**: G/mill.rs (`crew::run("millwright", ..)`, `kept::materials("mill", ..)`, **its `give_back` called in `G/kept.rs:22`**, or the engine dies on the way out), named on a docs page; new `#[func]`s change `EDITION` (`G/lib.rs:43` and godot/scripts/game.gd:6; tests/bridge.rs says what it must be).

## 12. Traps
* `instance uniform`s are numbered in order; the first four must stay those of voxel_loose (arms.gdshader:12). With the pose sheet a mill shader needs none.
* Light the material through `light_round` of light.gdshaderinc, or machines are brighter than the wall behind them. The paint has light in it already: no ambient occlusion on top.
* A rim of one square bleeds from about 40 m on (est.). Take two.
* Glow painted into a stuff cannot be switched off by `Pose.lamp`: the shader has to multiply by the bone's 4th number.
* Never give a machine a number in `props!` just to be seen: props are saved by position (weapons on walls keep a table beside them).
* Judge pictures by lamps, from below and behind, not by sky from the front.
* Cues at t = 0 are lost if the last t starts at 0: start at -1.0 (`C/life/wield.rs` `heard`).

## 13. Questions the design must decide
1. **Metres or texels?** Metres, as drafted; bodies (`Frames`) are texels: divide by 32 in one place, where `Body` is filled.
2. **Skeletons or pose sheet?** Pose sheet with a MultiMesh for each (kind, option, paint), as flock.rs: one call a frame, equal machines (tills, lamps) cost one draw.
3. **One bone a corner or two mixed?** One. Hoses are links; the groove hides the joint and it looks grown.
4. **How many paintings of one option?** Two or three seeds of wear by lot and place; more is memory without use.
5. **Where do blood, soot and heat of use go?** Into the bone's 4th texel and the shader, in patches of whole squares as `patches()` in arms.gdshader:31; never repaint an atlas at run time.
6. **Does the core build painted rigs?** No: `bare()` only (sockets, solids, secs, cues).
7. **Is the score written for the body at hand?** Yes for places; but `secs` fixed by kind, option, job and seed alone, so that arithmetic out of sight and the scene agree. Then only (kind, option, job, seed, t) are saved; the body is there anyway.
8. **What if the body changes in the middle** (a limb torn off by the player)? `Body.has` is read at every solve; an arm that reaches for what is gone goes to the stump, and `Deed::Off` for a missing part does nothing. Do not rewrite the score at half time: its dice would fall differently.
9. **Who fires cues?** The stage at 20 Hz `Deed, Say, Hurt, Dread, Sound`; the bridge `Emit` and `Jolt` at frame rate from its own last t. After loading or a jump: last t = t.
10. **Stopping a machine?** Save t and a rate; emergency stop brings the rate to 0 in 0.4 s; run back = t downward, and cues are not fired backward.
11. **Who guards the budget?** `cost` in a test with the limits of section 9 from the first machine on. The 2,600 triangles of `A/check.rs:139` are why weapons stayed fast.
