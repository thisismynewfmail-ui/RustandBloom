# 22. Furniture and machines as objects, and how whatever moves is drawn

Read at HEAD 9b61704. `C/` = rust/crates/bloom_core/src, `G/` = rust/crates/bloom_godot/src, `M/` = rust/crates/bloom_mill/src (the lead's, uncommitted, in the making: as of 28 Dec 04:57; names there may still change), `gd/` = godot/scripts, `sh/` = godot/shaders. 32 texels = 1 m. Run: only the prebuilt examples `goods sizes` and `tiles`. (unverified) = engine knowledge or estimate, not read in this repo.

## 0. Short answers
1. **Size of a prop:** test limit 200 texels = 6.25 m from its foot; walking breaks beyond 3 m half extent; sensible 4.5 x 4 x 3 m. Largest today: gantry 4.61 x 3.80 x 1.05 m, flag 4.81 m high.
2. **Collision:** one axis-aligned box of `Def.size`, or none. No holes, no steps, no several boxes. The multi-box way that exists is `Column.guests` (parked carts).
3. **Bigger than a cell, taller than 4 m, hanging:** yes, yes (to 6.25), yes (`pos.y = ceiling - height`, not solid). Nothing holds it up physically.
4. **Texture:** 587 tiles 32x32 in one array, 32 texels/m, dyed per face; light baked into corners.
5. **Moving things light themselves** with `world/lit.rs` (`light`, `Lit::feel`), one value per object.
6. **Skinned bodies:** one RenderingServer skeleton each, one engine call per bone and update. **Animals:** all bones of all animals on ONE float texture, one upload per frame. The second is the model for the mill (section 9).
7. **Never** show a machine's state through `Prop.fill`: it rebuilds the ground (section 3).
8. Heads: 11 pieces of furniture have places for one, 20 places if one counts one of each (section 5).

## 1. What a prop is
* `Prop` C/world/props.rs:218 `{id:u32, kind:u16, pos:[f32;3] middle of the foot, yaw, culture:u8, tier:u8, seed:u32, fill:f32, owner:u32}`: saved by position (bincode): no field may be added, removed or moved. `kind` = number of the line in `props! {}` (macro :623, 642 lines): saved by number; new lines only at the end. Table: ledger/furniture.txt, test `nothing_has_been_renumbered` C/ledger.rs:74, renewed with `cargo run -p bloom_core --example ledger`.
* A line: `MELTER "melting furnace" Warm(1.2), false true [46.0 111.0 56.0] 600.0 -0.2 ["melter"] {MODERN 0 4} goods::fitter::melter;` = name, `Use`, carry, solid, size in texels, value, beauty, tags, {peoples, from class, to class}, builder `fn(&mut M, &Look, f32)`. `Def` :559.
* A model is boxes at any angle (`M`: `b t r k glow screen drum bar tube links swag coil wheel ..`, all `pub(crate)`: no other crate can use them). `finish` :451 is O(n²) (hides covered faces, `settle` :385 parts coplanar ones). `still` :1402 = what stands still, `quick` :1411 = moving parts, `model` :1398 / `posed` :1417 = all.
* `Motion` :112: 16 endless motions (Swing Spin Hour Minute Breathe Beat Bob Run Flicker Rise Fall Hop Roam Swim Wind Watch), parts on parts (`Part.on`), on or off by `fill` (`GOING` 0.3125 :236). No joints that aim, no beginning or end, no events: good for a fan, useless for a machine that does something to somebody.
* Quads today: heap of arms and legs 2214, heap of heads 1056, head rack 863, waking frame 683, showpiece 647, rack of arms 601, paint booth 576, crusher 571, conveyor 416, gantry 411, climbing belt 390, melting furnace 233.

## 2. Walking, aiming, seeing
* `space::prop_box(q)` C/life/space.rs:73: box round the turned rectangle, so it grows at odd angles.
* **Pathfinding:** `Spans::build` :83 marks cells `FURN`/`POST` where a box has `b[1] < top+1.3 && b[4] > top+0.3` (:193): a box whose underside is 1.3 m or more above a floor bars no path and takes no headroom, however tall whoever walks there is. But the body is stopped by it (`overlap` :904): people get stuck under anything solid between 1.3 m and their own height. So solid boxes either come down below 1.3 m or begin above the tallest android. Boxes next door count only if the prop's CENTRE is within 3 m of this 32 m column (:492): a solid prop with half extent > 3 m is walked into from the next column.
* **Bodies** (player G/play.rs:883-886, everybody C/life/stage.rs:3073-3077) collide with `Spans.furn`: only the props and guests of the ONE column they stand in (`truncate(mine)` :118). From the next column one walks into whatever overhangs. Whoever is inside a box already is not held by it (`slide` :941).
* **`Column.guests: Vec<(u32,[f32;6])>`** C/world/chunk.rs:66, not saved: temporary boxes, solid for paths and bodies. `fn guest(store,id,old,new)` C/life/drive/roll.rs:45 (private) puts every box into every column it comes within 1.3 m of and bumps `c.ground`; `yard()` puts them back when a column was loaded anew (:121-128). This is the ready way to give a machine several boxes, right across columns. `Spans.furn` gives guests id 0.
* Props do not stop sight (`space::line` :1123), nor shots (life/bolts.rs knows none), nor thrown things (life/hands.rs:811 passes `None`). Rolling heads know them (`hard` life/berth.rs:498) and belts (`scrap::bed_of` :616).
* **Aiming** hands.rs:286-299: tests every prop, solid or not, in columns within reach + 2 m; `ray_box` space.rs:1101 answers 0 when the eye is inside the box: whoever stands under a walk-through prop (gantry) can point at nothing else.
* `uses()` handle.rs:438 offers Take (:515) for any furniture nobody owns, and everything can be broken (wreck.rs:191, at most 14 s).
* Movers (lifts, trains) push and carry only the PLAYER (G/movers.rs:139 `solids`, play.rs:908 ff). Nobody else knows them; test civ/ways.rs:512 `what_moves_bars_nobodys_way`.

## 3. A prop in the mesh of the ground (C/world/mesh.rs)
* Loop :970-997 (`build_for` :619): a prop belongs to the 32x32x32 section its FOOT is in: it is drawn and culled with that section. Rebuilt from its builder every time the section is meshed, on a worker (no cache). A busy section takes ~7 ms, a column's light 2 (docs/systems/world.md:124).
* `put_model` :575: per corner the light of the nearest cell at `v + n*0.06`; the cell is clamped to -1..32: what reaches more than 1 m out of its section gets the light of the border.
* Corner: place, normal, COLOR = lamp rgb + sky, UV = texels/32, CUSTOM0 = tile number and flags, CUSTOM1 = dye and marks. Filter nearest with mipmaps.
* `small` (:991) = under a roof (sky at its foot < 14.5), or `carry`, or all sides < 27 texels: drawn with the `cut` material (`discard`), **no shadow, gone beyond 42 m + half its section** (G/terrain.rs:84,88), left out of far columns (`Look::Bare`). So EVERYTHING indoors that is a prop disappears somewhat beyond 42 m: at the far end of a long hall the shelves are empty air. Outdoors props are in `solid` and in the shadow hull.
* Light from props: only `Use::Light` (14,11,6), or (14,14,13) for peoples 2|3, and `Use::Warm` (14,9,4) with fill > 0.5: one cell at 86 % of its height (C/world/light.rs:81-101); falls 1 a metre, 15 m.
* **Cost of touching one:** changing `fill` = `Event::Door` = the section is meshed again; with `Use::Light|Warm` = `Event::Block` = light of up to 4 columns and all their sections again (`touched` terrain.rs:884).

## 4. Adding a piece of furniture
1. Builder in C/world/goods/*.rs. 2. Line at the END of `props!`. 3. Ledger renewed. 4. New `Use` or new gesture: life/fitter.rs:17-46 (gesture, sound, switched). 5. Every tile it uses known to `wreck::stuff`. 6. Placed: civ/own/machina.rs, civ/lately.rs (its tables are read in order with dice: append only), civ/rooms.rs. 7. Bidding verbs bidding.rs:529. 8. A docs page names every new .rs of core and bridge (tests/docs.rs `docs_name_every_file_there_is`; it does not look into bloom_mill).

Tests that run over every prop x people x class, and what trips them: `nothing_hangs_in_the_air` :1697 (every box touches one that stands; tags hang/fan/firepit/larder = held from above; taller than 40 texels = may touch the back wall), `no_two_faces_fight_for_one_place` :1800 (O(quads²): a 3000-quad prop makes it slow), `pieces_fill_the_room_they_say_they_do` :1836 (size within 2 texels + 6 %), `every_culture_and_class_has_its_own_hundred` :1857 (`length() < 200.0`), `what_moves_keeps_to_its_place` :1878 (moves < 80 texels = 2.5 m, scale < 2), life/handle.rs:1660 `every_thing_does_something_for_whoever_has_it`, life/pastime.rs `every_thing_is_of_use_to_people`, life/wreck.rs `everything_comes_apart`.

## 5. Furniture with a place for a head
World/berths.rs says what, goods/heads.rs:28-41 says where (`Seat{at,turn}` in texels). Head box 0.36 x 0.38 x 0.37 m (`HEAD` :27); 18 x 20 texels of free room round each collar. Who is in one is written with the PERSON (`Berth::Set(prop id, place)` droid/mod.rs:415), never with the prop. `MODERN` = METRO and KURO (Meridian, Kurogane); the bell is for all peoples, the fortune box for five; but heads are put only into houses of METRO and KURO (`of_town` berths.rs:241).

| # | Kind, name, places (height of neck) | What the head does there | Who uses it, where it stands |
|---|---|---|---|
| 1 | HEAD_SHELF "head rack", 6 (0.79, 1.52 m) | `Trade::Wait`: looks, talks, is sold | buyers: `Sift` opens the yard's page 1 (bidding.rs:529); staff put heads there (scrap.rs:239, bay.rs:596). Yards, works; police 20-34 %, pawn 10-45 %, lab/library 10-40 % (lately.rs:70-73) |
| 2 | WAKING_FRAME "waking frame", 3 (1.06) | Wait; new heads are switched on for the first time (comedown.rs:78) | fitters (Operate 14 s). Factories, labs (lately.rs:74) |
| 3 | HEAD_CRADLE "attended terminal", 1 (1.09) | `Reckon`: counts, files; a day's work there makes a place up to 13 % better (`reckoned` attended.rs:130) | player Study (porter.rs:146), staff. Libraries 55-90 %, offices 40-62 %, reception/lab 20-56 %, studies (lately.rs:59-62) |
| 4 | HEAD_LAMP "attended light", 1 (2.81), not solid | `Light`: decides itself when it is dark (`sees_to` attended.rs:709, through `fill`) | the street; some 15-24 % of the street lamps (lately.rs:505) |
| 5 | HEAD_KIOSK "question post", 1 (1.33) | `Answer`: the way, the hour; a map | anybody who is lost; player Read (pen.rs:67,1241). Up to 5 a town; halls of the factories |
| 6 | HEAD_SIGNAL "attended signal", 1 (2.5), not solid | `Signal`: lets people across, holds carts (`sees_across` :742, `held_up` :765) | walkers and drivers; crossings (lately.rs:566), one in each yard |
| 7 | HEAD_BELL "glass bell on a stand", 1 (1.04) | `Show`: is looked at; is a witness | owners, guests, museums 40-60 %, rich rooms 8-20 % (lately.rs:67,108); all peoples, class 3-4 |
| 8 | HEAD_TILL "attended till", 1 (1.02, x -0.17) | `Till`: prices, remembers; keeps a shop open alone (`minds_the_till` :63) | customers: Weigh = price. Shops 70 % (poor) to 24 %, cafes 48-14 % (lately.rs:64); every yard and factory |
| 9 | DOOR_NICHE "answering box", 1, on the wall, not solid | `Door`: says who is in | whoever knocks (porter.rs:194); beside front doors 2-42 % |
| 10 | FORTUNE_BOX "fortune box", 1 (1.03) | `Fortune` for 1 coin (`tells_fortune` :780) | guests. Arcades 40-60 %, taverns 8-14 %, night streets |
| 11 | HEAD_HEAP "heap of heads", 3 (thrown) | Wait; 35 % switched off (comedown.rs:100) | finders throw heads there (finders.rs:264); yards, waste ground, behind pawn shops |

Whole bodies: PLINTH, CHARGING_POST, DIAGNOSTIC_FRAME, PACKING_CASE (standing), STRAPPED_RIG (strapped): `how_held` berths.rs:146. Loose parts: ARM_RACK 4, LEG_RACK 3, TRUNK_RAIL 2 pegs (`hangs` :166).

**A new kind of head machine** needs: shape + seat table in goods/heads.rs; line in `props!`; `spots` berths.rs:78; `trade_of` :110; for a new `Trade`: `ALL`, `says`, `work`, `spoken_to`, plaint.rs:169-177, cogs.rs:168-175 and 1450-1490, comedown.rs:53-66 and 176-182, `sees_to` attended.rs:709; clockwork.rs:345 (word for it), 447 (`Perch`), 2403 (test list); fitter.rs:17-46; porter.rs:146 (what the player gets); places in lately.rs/machina.rs. Tests: `a_head_fits` :298 (nothing of it, still or moving, inside the head box), `one_can_see_who_it_is` :337 (no opaque face between 2 m in front and the face), `every_place_is_on_the_thing_it_belongs_to` :274.
**Ids:** house prop = `hash(0x9A0B,&[stand.x,stand.z,i]) & 0x7FFF_FFFF | 1`, i = its place in the plan's list: insert one before it and everybody behind it has another number (`what_holds` attended.rs:695 repairs it within 0.3 m of where they were); so furniture with places comes FIRST in a plan (test machina.rs `whoever_is_in_a_rack_was_set_down_first`).

## 6. What moves today
| Drawer | What | How | Good for the mill? |
|---|---|---|---|
| G/quick.rs | moving parts of props | a node per part; at most 110 pieces, 3 new a frame, survey every 0.35 s, no shadow, one light for all | no |
| G/movers.rs + C/civ/mover.rs | blocks and props of a house on 7 endless `Motion`s: lifts, clocks, trains, cranes | one node each, 3 made per call; seen to `(90+16*reach).min(420)` m; player can ride | lifts, carriages, gates. Phase only by clock: no start, stop, call |
| G/herd.rs:391 `Engines` | `MarkKind::Machine(0..10)`: sails wheel winder arm gantry maw heart crane lens engine drill | 15 GLB files (Blender), a node per joint, sums of sines; ONE made per 0.4 s; within 150 m | no: they touch nobody. The list-of-marks way is right |
| G/carts.rs | carts, boats | core sends shapes at 20 Hz, bridge smooths (`due/gap`), a node per joint near, one mesh far | the smoothing, `perch` |
| G/iron.rs, G/blaze.rs | chains, sparks, steam, arcs | MultiMesh pools filled by `set_buffer`, 20 floats each | yes, as they are: 1400 grains, 800 puffs, 1800 links, 8 lamps (blaze.rs:44-51) |
| G/rig.rs + cast.rs | people | skeleton per body | they are the victims |
| G/flock.rs + sh/beasts.gdshader | animals | one sheet of numbers for all bones | **yes** |
| G/parts.rs | loose android parts | thread "fitter"; `Bit` = a node per part; 240 shapes kept, at most 2 new ones a frame, pegs seen to 26 m | parts in clamps and on belts: `Bit::show(on, lump, at, ..)` with the machine's `Frame.things` |
| gd/fx.gd:259 | things lying about | asked 20 times a second, 40 m, at most 400 things in the world | not for hundreds of parts |

Fake bodies of today: `procession` (civ/own/machina.rs:174; in the three factories :547, 812, 1374) hangs HUNG_TRUNK/HUNG_LIMBS props on `Belt` movers; the crane of each yard (:1040 `Swing`, :1646 `Slide`) carries HUNG_LIMBS. Neither yards nor factories have a `Machine` mark.

## 7. Light for what is not in the ground
* C/world/lit.rs:58 `light(&mut Reader, p) -> [f32;4]` (lamps rgb, sky; 0..1; between the 8 cells round it, walls left out; the own cell if all are walls: a joint inside a wall is BLACK). `Lit::feel` :141 adds direction of the lamps, sun (a 40 m ray), wet, snow, dust, and eases.
* A column that is not loaded reads as full sky (0xF000): ask `store.loaded(x,z)` (chunk.rs:190) first.
* Shader: `#include "res://shaders/light.gdshaderinc"`: `light_on(cell,n,ao)` (ambient, goes into EMISSION = colour x light), `light_round(cell,n,from)`, `under_clouds(w)`, `beyond(sky,far)`, `lie_on(..)`. Sun and real lamps come in `light()`. `lid.gdshaderinc`: `cut_off(p, thing)` hides what is above the cut when the roofs are off (F6). All their numbers are global uniforms: no `listen()` needed.
* **A housing 8 m wide with one light value stands out of a hall whose walls have a gradient** (1 level a metre). Either blocks, or a lattice of light per machine (section 9).

## 8. Renderer
* godot/project.godot:31-37: forward_plus, depth prepass OFF, MSAA 2x (sky.rs:920: off/off/2x/4x by finery; portraits 4x), no occlusion culling. Godot 4.8-stable, godot-rust 0.5.6 `api-4-6`.
* Sun shadow map 1024/2048/2048/4096, hard; 2 splits (4 at the finest), 80 m as set. Only the hull of the ground casts (`SHADOWS_ONLY` terrain.rs:872), people within 32 m, lying ones within 12 m. A casting machine is drawn 1 + 2 times.
* Real lamps are rare: 8 `OmniLight3D` without shadow in blaze.rs, a spot on some carts and on the Counter (herd.rs:189). A lamp without shadow shines through floors: bad in a mill of several storeys. `Light3D::set_shadow_caster_mask(u32)` exists in this API and nobody uses it. Layers in use: 1 world, 2 own body, 4 (in the player's camera masks), 8 portrait, 16 canister (masks: player.gd:76,367,442, admin.gd:214).
* Glow: emission above 1.15 blooms (indoors molten metal at 2-3 is right).
* docs/systems/speed.md: village 750 things drawn (320 of them interface), 1.0 M triangles, drawing thread 1.5 ms; budget for all the main thread does for the simulation 2 ms, never above 6 (docs/TESTING.md:95). City numbers unknown (unverified). Rules there: no node per piece of ground, no `discard` and no moved corners without need, send nothing that has not changed, never wait for the stage in what runs by itself.

## 9. Bones: how it is done, and how forty machines should be
**People** (G/rig.rs): `rs.skeleton_create(); rs.skeleton_allocate_data(s, NB as i32)` :104 (NB = 99), `instance_attach_skeleton(inst.get_instance(), skel)` :132, and every update
```rust
for i in self.bones.iter().map(|b| *b as usize) {                     // apply(), rig.rs:269
    rs.skeleton_bone_set_transform(skel, i as i32, conv::xf(&fr.skin(&p.rest, i), 1.0 / 32.0));
}
```
One engine call per bone; the API has no call that sets all bones at once. Posed every frame to 15 m, every 2nd to 34, every 3rd to 60, else every 5th (cast.rs:~718). Each person has an own mesh and two own materials. 40 machines x 70-120 bones = 2,800-4,800 such calls a frame, and the engine keeps an own set of skinned corners per instance (unverified). A node per bone would also be thousands of nodes with instance uniforms; the engine has room for ~4,096 such instances by default (unverified).

**Recommended:** the way of flock.rs, with one node per machine instead of a MultiMesh per kind: the models are nearly all different, and a node each brings culling, shadow setting and box per machine for nothing. One shader; one material per model (own painting, shared sheet). Every machine owns a fixed stretch of the sheet, so nothing but the sheet is sent per frame: **2 engine calls for all of them.** Sheet: 4 texels head + lattice of light (every 2 m; 10 x 8 x 10 m = 180 nodes, usual 60-100) + 4 per bone. 40 machines x (4 + 100 + 280) = 15,360 texels = 60 rows = 240 KB a frame; with 120 bones each 23,360 = 92 rows = 368 KB. Draws: 40 (80 with a second surface for what has holes), times 1 + 2 splits for those that cast.

Rust (G/mill.rs; written after `M/rig.rs`: `Rig{bones,verts:Vec<Vert{p,n,uv,bone:u16,polish}>,idx,w,h,px,..}`, `solve(&Pose,&[Body])->Frame{bones:Vec<Affine3A>,things,..}`, metres, corners in the space of their own bone. Not compiled; every engine call stands in flock.rs, arms.rs or quick.rs today):
```rust
const WIDE: usize = 256;                       // the shader has the same
const STEP: f32 = 2.0;
struct Cooked { pos: Vec<Vector3>, nrm: Vec<Vector3>, uv: Vec<Vector2>, on: Vec<u8>, idx: Vec<i32>, paint: Canvas }

fn cook(r: &Rig) -> Cooked {                   // thread "millwright": plain numbers, nothing of the engine's
    Cooked {
        pos: r.verts.iter().map(|v| conv::v3(v.p)).collect(),
        nrm: r.verts.iter().map(|v| conv::v3(v.n)).collect(),
        uv: r.verts.iter().map(|v| Vector2::new(v.uv.x, v.uv.y)).collect(),
        on: r.verts.iter().flat_map(|v| [v.bone as u8, (v.bone >> 8) as u8, (v.polish * 255.0) as u8, 0]).collect(),
        // (Rig::of winds the other way; the engine takes clockwise for the front, as in arms.rs)
        idx: r.idx.chunks_exact(3).flat_map(|t| [t[0] as i32, t[2] as i32, t[1] as i32]).collect(),
        paint: Canvas { w: r.w, h: r.h, px: r.px.clone() },
    }
}
fn serve(c: Cooked, sheet: &Option<Gd<ImageTexture>>) -> (Gd<ArrayMesh>, Gd<ShaderMaterial>) {   // main thread, one a frame
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(c.pos).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(c.nrm).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(c.uv).to_variant());
    a.set(ArrayType::CUSTOM0.ord() as usize, &PackedByteArray::from(c.on).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(c.idx).to_variant());
    let flags = (ArrayCustomFormat::RGBA8_UNORM.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT.ord();
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a.upcast_any_array()).flags(ArrayFormat::from_ord(flags)).done();
    let mut mat = crate::kept::materials("mill", || vec![crate::world::shader("res://shaders/mill.gdshader")])[0].duplicate_resource();
    mat.set_shader_parameter("atlas", &conv::texture(&c.paint, true).to_variant());
    if let Some(t) = sheet { mat.set_shader_parameter("poses", &t.to_variant()); }
    m.surface_set_material(0, &mat);
    (m, mat)
}
// one that stands somewhere: `first` = texel where its stretch begins; lo..hi = the box of all it can reach, in its own space
let mut node = MeshInstance3D::new_alloc();
node.set_mesh(&mesh);
node.set_instance_shader_parameter("first", &(first as f32).to_variant());
node.set_custom_aabb(Aabb::new(conv::v3(lo), conv::v3(hi - lo)));   // a must: the corners all lie about nought
node.set_transform(conv::xf(&at, 1.0));
parent.add_child(&node);

/// The light round it: when it is made, and afterwards one machine a frame in turn.
fn lattice(r: &mut Reader, at: &Affine3A, lo: Vec3, n: IVec3, out: &mut [f32]) {
    out[4..12].copy_from_slice(&[lo.x, lo.y, lo.z, 1.0 / STEP, n.x as f32, n.y as f32, n.z as f32, 0.0]);
    for i in 0..n.x * n.y * n.z {
        let q = lo + ivec3(i % n.x, i / n.x % n.y, i / (n.x * n.y)).as_vec3() * STEP;
        let p = Vec3::from(at.transform_point3(q));
        let c = p.floor().as_ivec3();
        let l = if full_opaque(r.get(c.x, c.y, c.z)) { [0.0, 0.0, 0.0, -1.0] } else { lit::light(r, p) };   // -1: does not count
        out[16 + i as usize * 4..][..4].copy_from_slice(&l);
    }
}
// every frame, after cast.show
for m in seen {
    let mut p = m.rig.still();
    m.score.pose(&mut p, m.t);
    let f = m.rig.solve(&p, &m.bodies);
    let mut i = (m.first + 4 + m.nodes) * 4;
    for (k, b) in f.bones.iter().enumerate() {
        let (x, y, z, t) = (b.matrix3.x_axis, b.matrix3.y_axis, b.matrix3.z_axis, b.translation);
        self.numbers[i..i + 16].copy_from_slice(&[x.x, y.x, z.x, t.x, x.y, y.y, z.y, t.y, x.z, y.z, z.z, t.z, p.heat[k], m.glow[k], m.soil[k], 0.0]);
        i += 16;
    }
}
let bytes: &[u8] = unsafe { std::slice::from_raw_parts(self.numbers.as_ptr() as *const u8, self.numbers.len() * 4) };
let Some(pic) = Image::create_from_data(WIDE as i32, self.rows as i32, false, Format::RGBAF, &PackedByteArray::from(bytes)) else { return };
if let Some(t) = &mut self.sheet { t.update(&pic) }   // (grown: ImageTexture::create_from_image, and tell every material)
```
```glsl
// sh/mill.gdshader
shader_type spatial;
render_mode cull_back, ambient_light_disabled, specular_disabled;
#include "res://shaders/light.gdshaderinc"
#include "res://shaders/lid.gdshaderinc"
uniform sampler2D atlas : source_color, filter_nearest_mipmap, repeat_disable; // alpha: 255 matter, 254..128 shines, 0 a hole
uniform sampler2D poses : filter_nearest, repeat_disable;
instance uniform float first;
const int WIDE = 256;
varying flat vec4 own; // heat, glow, soil, polish
varying vec3 shade;
varying float sunny;
vec4 number(int i) { return texelFetch(poses, ivec2(i % WIDE, i / WIDE), 0); }
vec4 cell_at(int g, vec3 p) {
	vec4 lo = number(g), n = number(g + 1), sum = vec4(0.0);
	vec3 q = clamp((p - lo.xyz) * lo.w, vec3(0.0), max(n.xyz - 1.001, vec3(0.0))), f = fract(q);
	float w = 1e-4;
	for (int i = 0; i < 8; i++) {
		ivec3 d = ivec3(i & 1, i >> 1 & 1, i >> 2 & 1), c = min(ivec3(q) + d, ivec3(n.xyz) - 1);
		vec4 l = number(g + 3 + (c.z * int(n.y) + c.y) * int(n.x) + c.x);
		vec3 k = mix(1.0 - f, f, vec3(d));
		float s = k.x * k.y * k.z * step(0.0, l.a);
		sum += l * s; w += s;
	}
	return sum / w;
}
void vertex() {
	int at = int(first + 0.5);
	vec4 n = number(at + 2);
	int b = at + 4 + int(n.x * n.y * n.z + 0.5) + 4 * (int(CUSTOM0.x * 255.0 + 0.5) + 256 * int(CUSTOM0.y * 255.0 + 0.5));
	vec4 x = number(b), y = number(b + 1), z = number(b + 2), p = vec4(VERTEX, 1.0);
	own = vec4(number(b + 3).xyz, CUSTOM0.z);
	VERTEX = vec3(dot(x, p), dot(y, p), dot(z, p));
	NORMAL = normalize(vec3(dot(x.xyz, NORMAL), dot(y.xyz, NORMAL), dot(z.xyz, NORMAL)) + 1e-6);
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec4 cell = cell_at(at + 1, VERTEX + NORMAL * 0.15);
	shade = light_on(cell, normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz), 1.0);
	sunny = under_clouds(w) * beyond(cell.a, distance(w, CAMERA_POSITION_WORLD));
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	if (cut_off((MODEL_MATRIX * vec4(x.w, y.w, z.w, 1.0)).xyz, true)) POSITION = vec4(2.0, 2.0, 2.0, 1.0); // a part goes as a whole
}
void fragment() {
	vec3 c = texture(atlas, UV).rgb * (1.0 - 0.5 * own.z);
	float on = clamp((0.99608 - textureLod(atlas, UV, 0.0).a) / 0.49412, 0.0, 1.0);
	ALBEDO = c * (1.0 - on);
	ROUGHNESS = 1.0;
	EMISSION = c * shade * (1.0 - on) + c * on * (0.3 + 2.2 * own.y) + vec3(1.0, 0.24, 0.05) * own.x * own.x * 2.4;
}
void light() {
	DIFFUSE_LIGHT += LIGHT_COLOR / PI * clamp((dot(NORMAL, LIGHT) + 0.1) / 1.1, 0.0, 1.0) * ATTENUATION * (LIGHT_IS_DIRECTIONAL ? sunny : 1.0);
}
```
Texels of a stretch: 0 free; 1 = corner of the lattice, 1/step; 2 = nodes each way; 3 free; 4.. = nodes; then the bones. `glow[k]` = the brightest `Pose.lamp` whose `Lamp.bone` is k.
* **Holes** (GRATE, GRILLE, NETTING, SLATS have alpha 0): `cook` finds the quads whose rectangle of the painting holds a 0 and puts them into a second surface with a second shader (`discard`, `cull_disabled`). Not `discard` for all.
* `Rig::of` leaves one texel of margin round each painting: clean down to half size (~45 m at 900 lines); farther off neighbours bleed (computed). Do not draw beyond ~110 m, or paint a wider margin.
* **Rates:** every frame to 45 m; every third to 110 m; not at all when the section is not drawn or `space::shows` says no (as Cast and Flocks do, ten times a second). Each machine is solved twice a frame (section 10); `still()` makes seven Vecs, `solve` three, and it asks for each bone through all arms: measure it in an example of the mill crate. 12 µs a solve would be 1 ms for forty.
* **What M/ still has to give the bridge:** the box of all it can reach (`bounds()` is the pose at rest; take it over the moments of a score), boxes for walking, which lamp is on which bone as a brightness per bone, and the smaller copies of its painting made on the thread (as `smaller` flock.rs:148 does): `conv::texture(.., true)` in the example calls `generate_mipmaps` on the main thread, some ms for a large sheet (unverified).
* **Shadow:** OFF under a roof unless a lamp with a shadow is within ~12 m; ON outdoors within 60 m.
* Hoses and chains are rows of rigid links in `M/rig.rs` (`Cord.links`): no second bone per corner needed.
* **Adding a machine, once this stands:** M/station/x.rs with `build(&mut Bench)`, `score(&Rig, seed) -> Score`, `habit(&Rig, &mut Pose, now)` (as cuber.rs) and a line in the table of stations; its boxes; its mark in the building; its job in the plant; new sounds and mixes of sparks (gd/blaze_mixes.gd `ALL`). Nothing in the bridge. Looked at with `draw::picture`, without the game.

## 10. Order in a frame: who needs whom (G/world.rs `show_life` :311)
`terrain.stream` .. quick, racks, pegs .. take `sim.out` .. `yard.show` :399 (BEFORE people: whoever sits in something) .. `cast.show` :400 .. iron :402 .. herd .. marks .. every 0.4 s `engines.stock(machinery(c))`, `movers.stock(moving(c))` :416 .. movers :422, engines :424.
The animator of a body lives in the bridge; its joints are known only after `cast.show` (`Cast::bone(id,B) -> Option<Affine3A>` cast.rs:257, `limbs` :247, `head` :304). A machine holds somebody (they need its parts) and reaches for their joints (it needs theirs). So twice a frame:
1. BEFORE `cast.show`: `score.pose(&mut p, t)`, `rig.solve(&p, last bodies)`, `score.held(&rig,&p,&f,&bodies,t) -> Vec<Held{seat,pins,fight,sees}>` (M/score.rs): seat = the body's node, like `Yard::perch(vid,seat) -> Perch{node,pos,yaw,turn,stance,..}` carts.rs:138,520, which cast.rs takes at :686.
2. AFTER: bodies from `Cast::bone`, `solve` again, bones on the sheet, `Frame.things` for loose parts (`parts::Bit`), sparks from `score.flying(t)` into blaze.
Cues ("the arm is off now") may depend on t only, never on what was drawn; the core runs them, the bridge draws the same t (smoothed like carts.rs `due/gap`, words come at 20 Hz but not to the beat).
**A body changes late:** ≤ 24 looks a step (sim.rs:151), two tailor threads, ONE body put on a frame (cast.rs:562), and a finished one whose key is stale is thrown away (:553). A limb coming off must be asked for ahead, and hidden for some tenths of a second by clamp, sparks or smoke.

## 11. Made, freed, threads, EDITION
* Machines come from the plan, not from chunks: `machinery()` G/world.rs:250: towns within radius + 170 m, lots < 130 m from their middle, `l.geared && land.stands((town,lot))`, `land.at_hand` (never waits; None the first time), key (town, lot, number of the mark), place = `stand.point(x+0.5, z+0.5)`, height `stand.y + at.y` **+ 0.5**, yaw = -(stand.dir(dir)) x 90 deg. `stock` keeps what is in the list, `queue_free`s the rest (herd.rs:401).
* `geared` is worked out in civ/town.rs:1558 (`movers` or `MarkKind::Machine(_)`) and saved in the atlas (civ/atlas.rs:83): a new kind of mark has to be named there. `MarkKind` itself (civ/canvas.rs:14) is written nowhere: plans are drawn anew.
* The ground may not be there when the plan is: draw only where `BloomTerrain::shows(section)` (terrain.rs, make it `pub`).
* RIDs made by hand are freed by hand (`exit_tree`, `Drop`); nodes with `queue_free`; what is kept in a `thread_local` goes back in `kept::give_back()` (G/kept.rs), or the engine complains at the end.
* **Only the main thread** touches `Gd`, `Rid`, RenderingServer. Meshes and paintings on `crew::run("millwright", ..)` (C/crew.rs:25, 2 MB stack: no deep recursion, no large arrays on the stack), plain Vecs through a crossbeam channel, one upload a frame (arms.rs `Rack`, `frame()`). Per frame only `sim.stage.try_lock()`, and do without; `sim.out.lock()` briefly.
* **EDITION:** `"bloom-bridge-440eb80f"` in G/lib.rs:43 and gd/game.gd:6. It is a hash over `Type.func/number of arguments` of every `#[func]` in G/ (core tests/bridge.rs:99 `they_belong_together` prints the new one). Any new, renamed or removed `#[func]`, or another number of arguments: write the new mark into both files and build BOTH libraries in godot/bin (.so and .dll, tools/build.sh); game.gd:43 and the two run scripts refuse a library with another mark. Plain Rust functions and shaders do not change it. One person does this once, at the end. New files of the bridge: `#[godot_api(secondary)] impl BloomWorld`; every `world.x(` in a script is checked by `whatever_the_scripts_ask_for_is_there`.

## 12. The picture of an item
`BloomWorld::icon(id,look)` G/play.rs:1882 (48-96 px, by the height of the window) -> `things::icon` C/world/things.rs:891 -> `model` :573 -> `props::posed(kind,c,t,3,1.0)` -> `portrait(&quads,size,yaw,pitch)` :752 (a rasteriser of its own, on the MAIN thread, then kept) -> `outline` :804. In the hand, on the ground and in the shop window: `item_mesh` play.rs:1876 -> `BloomTerrain::item`. Weapons and android parts have pictures from their own models, on threads (cards.rs, parts.rs `picture`). An android in the shop is a person, not an item. So: a tool or a cube that is an ITEM needs a prop line (then all is there), or a page of its own like parts.rs.

## 13. Reuse, replace
**Reuse:** `lit.rs`; `Column.guests` + `guest()` (made general); the marks and `at_hand`; `Engines::stock`'s retain; block movers for lifts, gates, carriages; blaze pools, `marks.rs` smoke, `iron.rs` chains; `parts.rs`; `berths.rs` with its tests; droid/form.rs:300 `loose()` (bakes a posed body into a mesh on a thread: the way to cubes, plates and strips made of the real body); `PersonMesh{body:Surf,atlas:Canvas,..}` body/build.rs:65; `portrait`.
**Replace:** CONVEYOR, CLIMBING_BELT, CRUSHER, GANTRY, MELTER, PAINT_BOOTH as machines; `procession`; the two cranes; PART_HEAP and HEAD_HEAP as painted heaps. Their lines in `props!` stay (saved by number), they are only not placed any more; but scrap.rs lives by them: `bed_of` :616, belts and press :786-904, stories :1172-1257, tests; bidding.rs:530; bay.rs:319; machina.rs tests.

## 14. Traps
1. `Use::Warm` on MELTER lights itself through `fill`: relighting 4 columns each time a furnace flickers. Fire flickers in the shader and in a real lamp only.
2. Head machines switch their lamps through `fill` too (`sees_to`): fine twice a day, not for "every use is animated".
3. `prop_box` of a prop turned by 45 degrees is 1.4 times as wide.
4. A rig's box must be `custom_aabb` of everything it can reach; or it vanishes at the edge of the picture.
5. Sampling light at a joint inside a floor gives black (`lit::light`): lattice nodes in walls must not count (above: -1).
6. `POSITION` once written in a shader must be written on every path.
7. The mark's +0.5 m: a machine standing on y = 0 floats half a metre with the code of today.
8. `Engines` makes one machine per 0.4 s: forty take 16 s. Make several a frame, nearest first.
9. Only the player feels a mover, and nobody feels a rig: paths, bodies, thrown heads and shots go through unless there are guests (paths, bodies) or blocks (everything).
10. Loose parts in `Stage.things` run into its 400 (hands.rs:774): whatever is not a part goes first, and then nothing goes any more.
11. 240 shapes of parts are kept (parts.rs:154), at most 2 new ones a frame, each with a painting of its own: a hall with 300 different limbs in sight never finishes drawing them.
12. A new .rs file in core or bridge without a line in docs/ fails a test; a backticked name in docs/ that is gone fails another.

## 15. Questions the design must decide (with my answer)
1. **What is a block, a mover, a prop, a rig?** Floors, walls, tanks, catwalks: BLOCKS. A housing thicker than 1 m: a core of blocks (walking, sight, shots, shadow, light come free and right) with the rig's skin 3-6 cm outside it; thinner things are solid through `guests`. Lifts, gates and the carriage one rides: block movers, but with a phase the core sets. Whatever moves or touches somebody: a RIG. Buttons, screens, sockets for heads, shelves one uses: small props (≤ 2 m) with fixed ids, because aiming, verbs, owners and breaking all go by props. Never one large prop.
2. **Skeletons, nodes or a sheet?** The sheet of section 9: 2 calls a frame instead of thousands, and heat, glow and soil per part for nothing.
3. **One light per machine, per bone or a lattice?** Lattice: the same gradient as the wall behind it, right for parts that travel, no popping. Per bone is cheaper to write but shows steps at every joint, and a wrong housing.
4. **Where is a machine placed?** New `MarkKind::Rig(u8)` at the end of the enum, at = cell, dir = quarter turn, without the +0.5; counted in `geared`; the number of the kind from a table in bloom_mill with a ledger of its own if it is ever saved.
5. **What is solid?** Two to six hand-written boxes per kind, put into `guests` when the lot comes near and again when a column is loaded; a test holds them against `Rig.lumps` of the housing up to 2 m. Ids: a range that `Vid`s never reach. Moving parts are not solid; they hurt through cues.
6. **Who keeps time?** The core: job {kind, option, seed, t, who[]} in `sim::Out`; the bridge only draws t. Both build the same `Score` from the same numbers.
7. **How many different models?** Cache by (kind, option, one of 3 variants), not by seed: each is a mesh, a painting of 0.5-2 MB and a job for the millwright; individual dirt comes per part from the sheet.
8. **Head machines (section 5):** keep the 11 kinds, their seats, order and trades (people sit there in saved worlds); let the prop keep only its still foot and draw a rig on it, found by prop id like Quick, with its own idle and one short score per use (sold, asked, crossed, lit, knocked, counted, told). If the machine lifts or turns the head, only the picture moves: an override in cast like `cradle` cast.rs:939, the berth stays.
9. **Real lamps?** At most 3-4 with shadows near the viewer (furnace mouth, swinging lamp, saw), from a pool like blaze's, plus voxel light for the rest. Rigs under a roof cast only into those.
10. **Loose parts in bulk** (piles, hoppers)? Only the 60-100 nearest are `Bit`s; the rest is one baked mesh per pile made of the real lumps in it on the fitter's thread. Every one of them is still somebody's.
11. **Roofs off (F6):** parts vanish as a whole by the height of their joint: make a tall skin in storeys, a part each (which also keeps each part's box small).
12. **Pictures of machines** (menus, Store)? `bloom_mill::draw::picture(w,h,&Eye,&Room,&Scene)` needs no engine and takes about a second: on a thread, kept.
13. **The old kinds?** Lines stay, placements go, scrap.rs is rewritten in the same step, or its tests fail.
