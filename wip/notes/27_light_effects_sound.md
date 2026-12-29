# 27 Light, effects, sound, speed: for the builders of the mill

Read at HEAD 9b61704; nothing was compiled or started except the ready-made `hear` example (sound costs). `rust/crates/bloom_mill` was being written, uncommitted, while I read (kit, shapes, arm, rig, body, score, paint, stuff, draw, station/cuber as of 05:00): what I say of it may have moved on. "(unverified)" = engine knowledge or reasoning, not seen in this code. "(design)" = my proposal, not tried.
Paths: `core/` = rust/crates/bloom_core/src/, `bridge/` = rust/crates/bloom_godot/src/, `mill/` = rust/crates/bloom_mill/src/, `gd/` = godot/scripts/, `sh/` = godot/shaders/.

## 0. In ten lines
1. World light is a flood fill in 15 steps of a metre, baked into the corners of blocks. It has no direction and cannot flicker. Real lights exist only as a pool of 8 omnis for flashes plus a few spots.
2. `mill/draw.rs` flatters: it lights a machine with three point lights, N.L and highlights per pixel, and haze. The game has none of that. Unless the rig shader gets a direction to its fires (1.6), machines will look flat in the game.
3. Firelight that wavers: multiply the flooded light by a gain near up to four "hearths", per corner (1.6). Never by flashing blocks, never by a crowd of OmniLights.
4. `BloomBlaze` (sparks, smoke, marks) is good and tested but uploads its whole pools every frame, and three ladle showers (400 sparks a second, 1.2 s each) fill its 1400 grains and push out what a fight throws. Things that go on for minutes need a new pool whose flight happens in the vertex shader (3.3).
5. No fog volume, no volumetric fog, no shimmer, no GPU particles, no decals, no rumble exist. Haze: raise the one global fog while the eye is in the hall.
6. Main thread: under 2 ms average, 6 ms worst for everything about the simulation (docs/TESTING.md:92). The mill may take 1.5 to 2 ms of a frame inside the hall, 0 outside.
7. Sound is made from names by code, off the main thread, three takes each. 60 new one-shots plus 20 loops cost about 1 s of one worker and 15 MB.
8. Only names beginning `arm.`/`cry.` get walls, rooms, reach and stealing of players. So call them `arm.mill.*` and `arm.on.mill.*`.
9. A voice needs a doll in the cast: whoever is drawn by a rig (a cube, a head in a socket of a machine) is mute until `head_of` and `happenings` ask the mill where they are.
10. New `#[func]` = new EDITION mark in two files; new `.rs` in core/bridge = its name on a docs page; both are tests.

## 1. Light

### 1.1 The way it goes
`core/world/light.rs:27 pub fn solve(near: &[ColRef; 9], sc: &mut Scratch) -> [Sec; SECTIONS]`: u16 a cell = sky<<12 | r<<8 | g<<4 | b, each 0..15, minus 1 a step (Manhattan), minus 15 through opaque, 1 more through leaves and liquid; stopped by boards, stairs, slabs that shut a side (`closes`, block.rs:785); grates and glass let it through. -> `core/world/mesh.rs`: per corner `light:[u8;4]` (level*17), occlusion .42 .62 .81 1; faces merge only where picture and light are equal at all four corners, so corners are a metre apart wherever lamplight changes. -> `bridge/terrain.rs` COLOR / CUSTOM0 (layer lo, hi, flags, occlusion) / CUSTOM1 (dye, marks). -> `sh/voxel.gdshaderinc` vertex(): `cell = COLOR` (66), `lit = light_on(cell, wnrm, CUSTOM0.w)` (103). -> `sh/voxel_solid.gdshaderinc:24` `EMISSION += c * (lit + shine * 2.0)`. Only the sun and real lights go through `light()` (34).

### 1.2 The curve (`sh/light.gdshaderinc:35`)
`lamp_light(l) = l / (3.4 - 2.4 * l)`; pole at l = 1.4167. Relative to level 15:

|15|14|13|12|11|10|9|8|7|6|5|4|3|2|1|
|-|-|-|-|-|-|-|-|-|-|-|-|-|-|-|
|1.00|.80|.66|.54|.45|.37|.31|.25|.20|.16|.13|.10|.07|.04|.02|

Then `light_on` (57): times (.74 + .26 face) with face = up 1, z .87, x .74, down .52; times 1.05; divided by (1 + 1.9 * sky); plus a floor of darkness (.0095,.0098,.0115); times occlusion. So:
* nothing lights farther than 14 m; a lamp 6 m above a deck gives level 9 (.31) under it, 10 m above it level 5 (.13). Between lamps more than 28 steps apart it is black.
* every channel loses one a metre: EMBER (14,7,2) is (7,0,0) at 7 m. Fire turns red with distance by itself. That is the look wanted: use EMBER/FIRE/MAGMA, not white lamps.
* the eye opens in the dark: exposure .92..1.45, opening with a time constant of 1.8 s, closing in .7 (`bridge/sky.rs:602`). Judge pictures after 5 s in the hall.

### 1.3 What shines (block.rs line: r g b)
LAVA 156 (15,7,2), LAMP 304 (15,14,12), LAMP_WARM 305 (15,11,6), LAMP_TUBE 306 (13,14,15), EMBER 308 (14,7,2), FIRE 309 (15,9,3), SCREEN 310 (2,8,7), NEON_RED 314 (15,3,2), POLICE_LAMP 319 (3,7,15), TORCH 320 (14,10,5), CANDLE 323 (10,7,3), BIO_EYE 387 (9,5,1), BIO_SAC 388 (13,7,2), NEON_BAR_AMBER 581 (13,8,2), MAGMA 629 (11,5,1). Furniture: `Use::Light` (14,11,6), or (14,14,13) for modern peoples; `Use::Warm(_)` (14,9,4) if `fill > 0.5`, at .86 of its height (light.rs:87).
**Lamps go out.** `block::lamp(i)` (739: LAMP*, TORCH, LANTERN, CANDLE, NEON*, GLYPH*, NEON_BAR*) are switched house by house by `Society::burns` (`core/life/lamps.rs:82`): a workplace is dark unless attended, open or `hours::sleepless(a)` (`core/life/hours.rs:66`; RECYCLER is not in that list). EMBER, FIRE, LAVA, MAGMA, SCREEN never go out.

### 1.4 Changing it while the game runs
`Event::Block` -> up to 4 columns marked (`terrain.rs:884 touched`, `895 again`) -> `Job::Light` about 2 ms a column, then all sections of those columns are meshed again, about 7 ms a busy one (docs/systems/world.md:124), on cores-2 (1..10) worker threads. Good for a breaker, a hatch, a blackout; impossible for flicker or for a furnace door every few seconds.

### 1.5 Bodies and loose things
`core/world/lit.rs:39 pub struct Lit { cell:[f32;4], from: Vec3, sun, wet, snow, dust, .. }`; `:58 pub fn light(r, p) -> [f32;4]`; `:141 pub fn feel(&mut self, r, p, dt, air)`; `bridge/conv.rs:23 pub fn lit(m, &Lit)` writes the instance uniforms `cell_light, lamp_from, weathered`. **One value for a whole node.** Shaders use `light_round(cell, n, from)` (light.gdshaderinc:71): +.50 on the side of the lamps, -.40 on the other; `from.y` is clamped to at least -.05 (lit.rs:158), so light from a pit below never comes from below. How often: people every 2nd frame within 12 m, else 6th (`cast.rs:852`); movers every 12th (`movers.rs:125`); engines every .25 s (`herd.rs:555`); animals every 8th (`flock.rs:357`); loose things now and then (`gd/fx.gd:340 _glint`); racks and pegs every .45 s.
A 10 m machine lit by one value looks pasted in: give each BONE its own.

### 1.6 Firelight that lives (design)
Flood the hall once as if every furnace stood open, and say with four global uniforms how much of it there is just now. In `sh/light.gdshaderinc`:
```glsl
global uniform vec4 hearth_a; // where, and how much of its light there is now (1 as flooded)
global uniform vec4 hearth_b; global uniform vec4 hearth_c; global uniform vec4 hearth_d;
global uniform vec4 hearth_far; // how far each reaches; all nought: there are none
vec3 kindle(vec3 l, vec3 w) {
	if (hearth_far.x <= 0.0) return l;
	vec4 d = vec4(distance(w, hearth_a.xyz), distance(w, hearth_b.xyz), distance(w, hearth_c.xyz), distance(w, hearth_d.xyz));
	vec4 k = 1.0 - smoothstep(hearth_far * 0.4, max(hearth_far, vec4(0.01)), d);
	float g = mix(1.0, hearth_a.w, k.x) * mix(1.0, hearth_b.w, k.y) * mix(1.0, hearth_c.w, k.z) * mix(1.0, hearth_d.w, k.w);
	// (only what is warm wavers; a strip light beside it does not)
	return min(l * mix(1.0, g, clamp((l.r - l.b) * 3.0, 0.0, 1.0)), vec3(1.2));
}
```
Gain on level 15 / 9: .25 -> .09 / .05; .8 -> .54 / .21; 1.1 -> 1.45 / .36; 1.2 -> 2.3 / .43 (this is why the cap is 1.2). Door shut .25, burning .85..1.08 with `soft_noise` at 2 to 5 Hz, a pour 1.2. Call it where the world has its corner: voxel.gdshaderinc after `wpos = w`, before 98/103; and in person, arms, machine, beasts, carts(.gdshaderinc:55), grit, scar, stain, iron, cord, with MODEL_MATRIX[3].xyz. Each new global must stand in `godot/project.godot [shader_globals]` and in the reset list of `BloomSky::exit_tree` (sky.rs:309). Set them only while a mill is near (`Told`, sky.rs:168: do not resend what has not changed). With `flicker` < .5 keep the gain steady.
For rigs (and for whoever hangs in them) add form: the same four points as point lights, per corner, by the formula of `mill/draw.rs` (`fall = (1-far/reach)^2/(1+.1 far)`, `much = fall*(max(side,0)*.86+.14)*1.9`, colour (1,.5,.17)), times `smoothstep(0,.15, max lamp level of that bone)`: where the flood says it is dark, a fire on the other side of the wall does nothing. Then pictures from `draw.rs` and the game come close.

## 2. Real lights that exist
| Where | What | Limits |
|-|-|-|
| `bridge/blaze.rs:51,718,1870` | `LAMPS = 8` OmniLight3D, no shadow, specular .2, attenuation 1.4 | each frame the 8 best `Glim { at, hue, power, range }` (253) by `power*range/(1+dist*.25)`, power > .03; the rest are dropped; plates and puffs get the same 8 mixed in on the CPU (1787) |
| `gd/fx.gd:13` | 1 omni `_light` | |
| `bridge/herd.rs:188-203` | a spot for COUNTER (20 m, shadows) and SHEPHERD; an omni 4.5 m a machine beast | |
| `bridge/carts.rs:497` | a spot a lit vehicle < 70 m, shadows < 18 m | |

No cap for all together in the project; the engine clusters them (default 512 clustered elements, unverified). Every shader with a `light()` takes them (voxel solid/cut/loose/blend, person, arms, machine, beasts, carts, grit, stain, scar); the unshaded ones (plate, puff, smoke, current, fall) do not.
Omnis without shadow shine through floors and walls. The shadow hull (`terrain.rs:872`, SHADOWS_ONLY) has no faces that look down (`mesh.rs:155 can_be_lit`: n.y > -.7), so a shadowed light under a deck leaks up through it (reasoned, not tried). `SPECULAR_AMOUNT` exists in this engine build: a light with specular 0 can be masked in `light()` by the flooded level of the place, a muzzle flash (specular .2) stays unmasked (design).
**Proposal:** flashes (arc, bite, pour, lamp of a machine) go into the existing 8 through one new function on `BloomBlaze`, called before its `_process`:
```rust
#[func] fn glow(&mut self, at: Vector3, hue: Color, power: f32, range: f32) { if self.glims.len() < 64 { self.glims.push(Glim { at: conv::g3(at), hue: lin(hue), power, range }) } }
```
(glims are cleared at the end of `draw`, 1883.) Plus ONE shadow-casting SpotLight3D at the mouth of the main furnace, only with the eye in the hall and finery >= 2: huge moving shadows of hooks and bodies on the wall for the price of one shadow map. Not more.

## 3. Effects

### 3.1 What there is
* `BloomBlaze` (`bridge/blaze.rs`, 2420 lines), a node made and stepped by `gd/blaze.gd` (`fx.blaze.air`; Rust has no handle on it). Pools: GRAINS 1400, CASES 300, PLATES 420, PUFFS 800, LINKS 1800, SCARS 700, SHAFTS 120 (44-51); full pools overwrite. Grains collide with blocks and bounce. Whole buffers go up each frame while anything lives (20 floats an instance).
* `gd/blaze_mixes.gd ALL`: mixtures as lists of ingredients. Keys: `of` (stuff spark ember chip case hull shard drop flake; pictures star tongue ring petal sun cross glyph bow crystal flame splat wave slab slash smoke dark; puff; lamp), `n size shape grow speed lean even off wide life late hue pale shade glow heat thick fall drag sail rise face spin tied range more`. Ready for us: `vent` (steam), `do_fire`, `do_beam` (cutter on metal), `blast`, `wall_fire`, `wall_light`, `burning`, `iron_*`, `iron_short`, `limb_off`, `lamp_goes`, `leak`, `drip`, `cable`, `smoulder`.
* Thrown by `fx.blaze._toss(mix, at, way, hue := WHITE, k := 1.0, who := 0, on := 0)` (blaze.gd:66) and kept up by `_keep(mix, rate, secs, at, way, hue, k, who, part, late, on)` (71), which follows a part of somebody. `air.leap(path, by, hue, k, secs)` = lightning; `air.line(kind, a, b, hue, wide, bright, run, dash, secs, by)` = beams.
* Marks on blocks: `air.mark(world, kind, at, normal, on, size, hue, secs)`, kinds hole pit dent star crater scorch frost acid cut burns seared crack lash rings stain soak. Puddles: `Event::Leak` -> `fx._pool` (one colour runs together; 160 stains at most).
* Whoever has a `Woe` (`core/anim/reel.rs:53`: alight, fit, torn[6], smoke, chill, acid) burns, smokes and spits at the torn sockets by itself within 60 m (`blaze.rs:1221 suffer`, `1283 shorts`). Set the state of the real android and draw nothing by hand. Red-hot bodies: `NpcRig::wash(Vector4)` (colour above 1 is light).
* Moved only by the shader: chimney smoke (`bridge/marks.rs:23` PUFFS 11 x STACKS 56, `stack()` 299, `sh/smoke.gdshader`: phase, seed, strength, soot in INSTANCE_CUSTOM), soot .8 for RECYCLER (140). `fx.burst()` (CPUParticles, StandardMaterial): lit by the sun only, so black indoors (reasoned); do not use.
* Moving pictures on blocks, free of charge: FIRE (tongues 12 a second, FLAME), LAVA/MAGMA/EMBER (creep and pulse, MOLTEN), `voxel.gdshaderinc` look() 143-157, by TIME.

### 3.2 `Fx` of `mill/score.rs` -> cheapest way to show it
| Fx | Draw it with | Numbers to start from | Light, loop |
|-|-|-|-|
| Sparks | new pool, grains | 80-140 a second, life .25-.8, 5-12 m/s in a cone of 12 deg, size .005-.012, glow 5, streak along the flight, one bounce | glow ffa050 p1.4 r5, `arm.on.mill.grind` |
| Arc | new pool 30/s blue-white + `_toss("cable")` 6/s | glow 6 | 8fd0ff p2.5 r7, random; steady if CALM; `arm.on.arc` |
| Slag | new pool, grains | 40/s, .012-.03, life 1-3, bounce .3, colour by age | ff7a28 p1 r4 |
| Pour | a bone of molten quads stretched from lip to bath; Slag + a few puffs at its foot | never particles for the stream | ff8a30 p3 r9 and hearth 1.2; `arm.on.mill.pour` |
| Steam | new pool, puffs | leak 8/s, burst 40 at once, 3-6 m/s, drag 5, life .5-1.6, grow 5 | `arm.on.steam` or one-shot `arm.mill.vent` |
| Smoke | new pool, puffs | 2-4/s, large (.4-1.2 m), life 4-8, rise .7, soot | |
| Fire | block FIRE, or `wall_fire`/`wall_light` with `_keep(.., 12, secs, ..)` near the player | | feed the hearth; `arm.on.burn`/`jet` |
| Embers | new pool, grains with rise | 10/s, life 2-4, wander | |
| Oil Gush Coolant Water | new pool, grains lit by their cell; ONE `Event::Leak` a job for the puddle | Oil 6/s, Gush 80 in .5 s | `arm.iron.drip` |
| Shards Dust | `iron_*_gives` once when it hits a body, else the pool | | |
| Crackle | `air.leap` | 8-15 a second | 8fd0ff p.6 r3, `arm.on.crackle` |

Rule: what must hit blocks, leave a mark or cling to a body goes to BloomBlaze; what only goes on goes to the new pool.

### 3.3 The new pool: born by the CPU, flown by the card (design)
`bridge/mill_air.rs`: two MultiMeshes, 4096 cubes (opaque, fragment like `grit.gdshader`) and 1024 cubes (like `puff.gdshader`), used as rings. An instance is written once, at birth: transform = raw numbers (column 0 velocity; 1 life, size, drag; 2 fall, floor height, grow; origin = birthplace), COLOR = hue and glow, CUSTOM = (birth time, light of its cell packed as in blaze: sky<<12|r<<8|g<<4|b, kind, seed). vertex(): `t = clock - born`; outside 0..life `POSITION = vec4(2,2,2,1)`; else `p0 + v0*(1-exp(-k*t))/k - .5*g*t*t`, one bounce off the floor height, streak along the velocity. `clock` is a uniform (as in smoke.gdshader) so that a paused world stands still.
* Births of a frame = for every `Emit` in `score.flying(t)`: `floor(rate*t) - floor(rate*t_prev)`, seed = that number: no counters to keep, the same at every look.
* Cost: only births, about 60 emitters x 2. The engine should send only the touched parts of the buffer (unverified); if it sends all of it, that is 4096*80 B = 330 KB a frame: then use 2048.
* Rate falls with distance (nothing beyond 45 m) and with finery [.35,.6,1,1]; at most 160 grains and 24 puffs born a frame.
* Must have: `set_custom_aabb` (or it is culled, blaze.rs:581), cast shadow OFF, `lid.gdshaderinc cut_off`, no `discard` in the grains.
* Floor height: ask once per emitter (`Reader`), not per grain. Under a grate use the deck below.

### 3.4 Heat, molten metal, shimmer
* `Pose.heat[bone]` 0..1 and `mill/draw.rs hot(h) = [h*h*2.6, max(h-.25,0)^2*2.6, max(h-.6,0)^2*3.6]`: write exactly this into the rig shader, or tool and game differ. Puffs step their colours at .86 .64 .42 .24 (puff.gdshader).
* A rig has a painting of its own (`Rig.px`, alpha 254..128 shines, `paint.rs shine/shines`), not the block pictures, so MOLTEN does not come with it. Copy `look()` 150-157 into the rig shader and mark the molten faces per corner (a `mark: u8` in `rig::Vert`; from `Weave::Molten`), because LAMP_*, SCREEN, ARC shine too and must not creep. Shine there is `2.3 * glow` in draw.rs, `2.0` for blocks.
* Baths and channels in the building: MAGMA/EMBER blocks (solid) or LAVA (liquid, blend material; whoever is in it is `touch.hot`, `core/life/space.rs`).
* Shimmer: one quad with `hint_screen_texture` over a bath, at most 3, within 12 m, finery >= 2. The copy of the screen is made anyway when glass or water is in view (`voxel_blend`), else it costs one full copy.
* Glow (halo) is on from finery 1: anything above 1.15 after exposure (sky.rs:334-341); it makes hot metal look hot for nothing.

## 4. Fog, post-processing, shake
* One Environment. Fog EXPONENTIAL with height; every frame `sky.rs:579-611` sets density `.00062 + ...`, colour of the horizon, `fog_light_energy = .12 + .88*smooth(0,.55, sky light at the eye)`, height SEA+9, height density. Indoors the fog is dark, not coloured. The last session took haze out on purpose (docs/systems/world.md, Light: "the air is clear until there is fog in it"): haze only inside, slight.
* Hook: `pub struct Place { inside, biome, blight, glare }` (sky.rs:116), filled in `world.rs:829`. Add `fume: f32` and `fume_hue: [f32;3]`; in `drive`: ease with 1.5 s; density += .014*fume; colour and energy toward hue at .25..0.40 times the gain of the hearth (so the haze breathes with the fire); put the same numbers into `self.air.mist` (580) or the pupil opens too far. .014 = 25 % at 20 m, 50 % at 50 m.
* `fume` = 1 with the eye inside the box of the hall, .4 in side rooms, 0 outside; from the building's data, not from light.
* Smoke under the roof: 20 large slow puffs (3-6 m, thickness .15) from the pool at roof height; height fog cannot do it (one height, falls off downward; what a negative density does is unverified). No volumetric fog: it costs a second pass over the whole view and nothing in the world was painted for it.
* Post: only `sh/senses.gdshader` (troubles of the body) and `sh/harm.gdshader` (`gd/blaze_harm.gd shake(k)`: ring and blur of a blast). Finery: 0 no MSAA, no glow, shadows 1024; 1 2048 + glow; 2 MSAA 2x; 3 MSAA 4x, 4096, soft, 4 splits (sky.rs:911).
* Shake: `Event::Jolt { force }` -> `player.gd:352 jolt` = `_land`, a dip of the head (<= .2 m) that is gone in .3 s; random shake only from shock and chains (`_place_camera` 424-429). For `What::Jolt`: use `jolt(k / (1 + d*d*.02))` under 25 m. For the long rumble of the mill add `_rumble` (eased) to `shake` there, <= .0015 rad, times `Prefs.v["bob"]`, 0 when a window is open.

## 5. Speed
* **Budgets** (docs/TESTING.md:92): a step of the simulation < 1 ms average, 30 worst; main thread for the simulation < 2 ms, 6 worst. `drill_arms.gd:296`: effects < 4.0 ms a frame after every mixture was thrown. Village standing: drawing thread 1.5 ms (before the last session 2.9), about 1 M triangles.
* **Measure:** `godot --headless --path godot -- play bench=8 seed=5 culture=0` (`only= hitch= split hour= view=`), F7, `laps::lap("name", || ..)` (`bridge/laps.rs:46`), scripts `BloomWorld.took(name, ms)`. Before and after. Give the mill names of its own: "mill: poses", "mill: air", "mill: bodies".
* **What made it fast (b6155dd):** sections drawn only if the eye can reach them through air; shadows only from a hull; light per corner; no node per piece of ground; small furniture to 42 m (`terrain.rs:84`), grass 104; people peeked at 10x a second; faces painted 6 a frame; plans, sounds, light on workers (`crew::run`), `try_lock`/`glance` instead of waiting.
* **Do not** (docs/systems/speed.md, end): a node per piece; `discard` or moved corners without need; resend unchanged parameters; `stage.lock()` or `self.stage(..)` in anything per frame (30 ms when a town wakes).
* The depth prepass is off (project.godot:32): a hall full of machines overdraws. So split a rig in two surfaces: solid (cull_back, no discard) and pierced (GRATE, NETTING, GRILLE, SLATS). `Rig::of` already doubles the thin faces, so `cull_disabled` is not needed.
* **Rigs:** one draw per rig, bones on ONE sheet for all: the pattern is `bridge/flock.rs` 380-391 (RGBAF 256 wide, `ImageTexture.update` once a frame) and `sh/beasts.gdshader` (`texelFetch(poses, ..)`, start in INSTANCE_CUSTOM.x). 4 texels a bone: 3 rows, then (packed cell light, heat, lamp, soil). 28 rigs x 120 bones = 215 KB a frame. Light per bone: an eighth of the bones a frame.
* `Rig::solve` allocates three vectors and searches all arms for every bone; a hose lays its curve ten times (`rig.rs string`). Nobody has timed it. Expect hoses to be the cost. Scores are pure, so: in view and < 40 m every frame; < 40 m behind the back every 6th; beyond that not at all; if it still takes > 1 ms compute on a worker one frame ahead and only upload on the main thread.
* **Shadows:** cast shadow OFF for everything under a roof except rigs in the beam of the furnace spot. `shadow_caster_mask` exists in this engine: keep the mill's layer out of the sun's map.
* **People:** `Stage::muster` (`core/life/stage.rs:890-1010`): people drawn = setting folk (120), androids a quarter of it (30), but whoever is `put()` (`core/life/made.rs:183`: cannot move by itself, or has a price) comes on stage WHATEVER the number within REACH 92 m (`stage.rs:32`). Sixty captives in hooks and racks = sixty more dolls. Decide how many bodies are real dolls (Q6).
* First use of a shader hitches (pipelines). Keep materials in `bridge/kept.rs:13 materials(name, make)` and show each new one once while the world is being made. Paint rigs' pictures on a worker.
* `gd/smooth.gd` turns down finery, shadows, view, scale, folk when frames are late; it knows nothing of a mill: tie amounts to finery.

## 6. Sound

### 6.1 How it works
* `core/sound.rs:162 pub fn make(name: &str, take: u32) -> Vec<i16>`: 32 kHz mono; asks `arms::make` (`sound/arms.rs:970`) first, then its own match, then `voices`. `round(name)` (157) = goes on for ever: `LOOPS` (155) and everything beginning `arm.on.`.
* `struct Tape` (sound.rs:13): `hiss ring slide pluck pad dull room looped done`; `sound/arms.rs` 252-550 adds `clap(at,long,gain) tear(at,f0,f1,q,att,fall,gain) chime(at,f,long,BAR|PLANK,gain) snap(at,gain) sparks patter(at,secs,n,lo,hi,fall,gain) hold(at,secs,f0,f1,edge,att,rel,(hz,deep),gain) thump(at,f0,f1,drop,fall,gain) blob chop(at,secs,hz,deep) press(k) out(secs) tick clunk(at,&hand,size,gain) rub spring` and `fn drone(a,f,edge,gain,slow)`. These are private to `sound::arms` and its children: a mill file must be `sound/arms/mill.rs` (as `iron.rs` is).
* `bridge/art.rs`: `noise(name, take)` (110) nil until a thread has made it, and hands each over exactly ONCE: whoever asks must keep it. `prepare(names)` / `prepared(most)` (130, 140): one worker, 3 takes, 1 of a loop.
* `gd/sounds.gd`: 28 players in the round (34), reach 70 m, shared with speech; 8 flat; beds; `at(n, p, loud, pitch)` (78). Plain names go to bus World: no wall, no room. `_rolling` (290): asks `world.rolling(ear)` 20 times a second, up to 20 loop players: the pattern for loops that follow something.
* `gd/arms_noise.gd` (names `arm.`, `cry.`): `_wide` 14 (420 m), `_near` 20 (75 m), `_own` 8; loops `_on` at most 26. `at(n, p, loud, pitch)` (351): at most 5 of one sort at once; reach by `REACH` (18; else 3.5 m), sort = second word of the name (`_what`, 328). `_bus_for` (380): "Walls" (low-pass 640 Hz) if a ray is stopped (one ray a sound), "Rooms" (reverb .42, wet .30) if sky light at the ear < .3, else World. Loops (`_keep`, 753) always play on World: never muffled. Missing sounds are ordered and something of the same family stands in (`_like`, 198). Limiter on Master (107).
* Measured with `hear` (quick build, this machine): one-shots .4-1.7 s cost .4-4 ms a take; loops 2-7 s cost 7-25 ms. 60 x 3 + 20 loops: about .8 s on the worker, 11.5 + 3.8 MB (64 KB a second and take). Listen: `cargo run --profile quick -p bloom_core --example hear -- <folder> [takes] names..`.

### 6.2 Recipe: 60 machine sounds
1. `core/sound/arms/mill.rs` (not compiled):
```rust
use super::super::Tape;
use super::{drone, hand, BAR};
use crate::rng::Rng;
/// Heard once (`arm.mill.<what>`), and what goes on (`arm.on.mill.<what>`).
pub const ONCE: [&str; 3] = ["press", "bite", "vent"];
pub const ON: [&str; 2] = ["grind", "rail"];
pub fn make(name: &str, seed: u64) -> Option<Vec<i16>> {
    let what = name.split('.').nth(2)?;
    let (mut g, h) = (Rng::new(seed ^ 0x3111), hand(None));
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    let t = |s: f32| Tape::new(s, seed);
    Some(match what {
        "press" => { let mut a = t(1.7); a.thump(0.0, 96.0, 34.0, 0.03, 0.22, 1.6); a.clunk(0.0, &h, 2.4, 1.0); a.tear(0.05, 900.0, 240.0, 0.6, 0.01, 0.30, 0.6); for _ in 0..9 { a.chime(v(0.05, 0.7), v(180.0, 900.0), 0.05, BAR, v(0.05, 0.3)); } a.press(1.8); a.out(0.08).done(0.9) }
        _ => return None,
    })
}
pub fn going(what: &str, seed: u64) -> Option<Vec<i16>> {
    let mut g = Rng::new(seed ^ 0x3112);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    Some(match what {
        "grind" => { let mut a = Tape::new(2.8, seed); a.tear(0.0, 3100.0, 3100.0, 0.7, 0.2, 60.0, 0.5); for _ in 0..160 { a.snap(v(0.0, 2.7), v(0.1, 0.5)); } let mut a = a.looped(0.4); for (f, e, w) in [(118.0, 0.7, 0.3), (1420.0, 0.3, 0.1)] { drone(&mut a, f, e, w, 4.0); } a.done(0.6) }
        _ => return None,
    })
}
```
   (`looped` first, `drone` after it: it lays whole turns, so the seam is clean.)
2. `sound/arms.rs`: `pub mod mill;` beside `iron` (28); in `recipe` (982) `if name.starts_with("arm.mill.") { return mill::make(name, seed); }`; before the arm `"on"` (1313) `"on" if stuff == "mill" => mill::going(rest.get(1)?, seed)?,`.
3. Do not put them into `common()` (150): that list is made ready in every world and held against stricter tests. Order them (`arms._order(names)`) when a mill is within 120 m; a function `BloomArt.mill_noises() -> PackedStringArray` gives the list.
4. `arms_noise.gd:329 _what`: treat `arm.mill.` like `arm.iron.` (third word), or all 60 count as ONE sort and only 5 sound at once; lines in `REACH` (press 12, bite 7, vent 6, hook 5 ..).
5. A test in the file: `fit(name, 1)` for all (rms > 60, no click, ends quiet, loop seam), one-shots < 3.2 s; `arms.rs:1395` ff shows how.
6. `core/sound.rs:543 every_sound_asked_for_exists` looks only into `bloom_core/src`, `bloom_godot/src` and the scripts. The scores of `bloom_mill` name their sounds in `s.sound(t, "arm.mill.press", ..)`: add `"../bloom_mill/src"` to the folders and `.sound(` to the patterns, or a slip in a name is silence.
7. Name `sound/arms/mill.rs` on a docs page.

### 6.3 Playing them (design)
* `What::Sound(name, Spot, loud, pitch)` becomes a place in the bridge. Do not send it through `Event::Sound` (no pitch; the last 600 events only) nor through `happenings()` (`bridge/play.rs:1960`: all events wait up to 6 frames when somebody speaks and the stage is busy; engines are cut to 6 a call). Own drained list: `#[func] fn mill_cues(&mut self) -> VarArray` with `[name, at, loud, pitch]` for `score.between(t_prev, t_now)`; if t_now - t_prev > .4 s drop all but the last.
* Loops: a station is `build(k)`, `score(rig, seed)`, `habit(rig, pose, now)` (`mill/station/cuber.rs`: steam, oil, a jolt, no sound yet). There is no way yet to say that something goes on: add `hum(t, long, name, Spot, loud, pitch)` to the score and the same beside `habit`, or derive loops from `Emit` and spinning blades (pitch = speed). `#[func] fn mill_hums(ear) -> VarArray`, 10x a second, loudest 14.
* `gd/mill_noise.gd`: 16 one-shot players, 14 loops, its own order of who gives way (nearest and loudest stay). A wall check of its own for loops, 4x a second in turn. New bus "Hall" (AudioEffectReverb room .85, damping .4, wet .35, predelay 40 ms -> World) when the eye is in the hall; "Walls" beyond a wall. `arms.at` uses the near players (75 m): a press heard across the town needs `_give(_wide, n, p, loud, 14.0, pitch, "mill", 2, _bus_for(p, d))`. Everything else is the bed "machine", which exists: `air()["machine"]`.
* What people hear is something else: `Stage.noises.push(Noise { at, loud, by, dire, plea })` (`life/stage.rs:257`). For machines `dire: false, plea: Plea::Weight` and once a job at most, or the whole street turns its head (`sense.rs:91-112`).

## 7. Voices
* Say something: `Stage::speak(&mut self, a: &mut Live, to: Id, text: String, loud: f32)` (`life/sense.rs:758`), `utter(a, to, &Topic)` (750), for whoever has no body `speak_from(who, to, at, text, loud)` (`life/clockwork.rs:2340`). Event `Say { who, to, text, secs, loud }` has NO place. `happenings()` adds the pitch (`play.rs:351 voice_of`: model, class, boards, size of the head, wear, charge), `broken`, and `at` from the cast; `gd/sounds.gd:132 speak` babbles letter by letter at `world.head_of(who)` (`play.rs:2075` -> `cast.crown`), at most 8 speakers.
* So it works for any head that is a doll in the cast, wherever `Puppet.lie`/`cradle` puts it. For whoever is drawn by a rig, `head_of`, `face_of` and `place` in `happenings` must first ask the mill (`mill.head(id) -> Option<Vec3>`), or the voice is at (0,0,0): unheard, no bubble.
* Cries: `Event::Strike` (and `Event::Rent` before it) -> `blaze._struck` -> `arms.cry` (809) -> `_grille` (861) -> `cry.iron.<class 0-4>.<shock burn hit cut cold last start>`. `What::Hurt` should become a real `Strike`/`Rent` from the simulation: then sparks, casing, cry, memory and witnesses come by themselves. A child never cries out for long (`arms.rs:1507`): keep it.
* A voice in a machine: a bus "Tin" (band-pass 400-2600 Hz, distortion .15) chosen when `mill.head(id)` answers and the head is behind a grille (design).

## 8. Music, ambience, settings
* `bridge/ask.rs:311 score()`: "8" in a place of kind Works, else the number of the people near inns or at certain hours, else nothing. `sound::tune(culture, seed, kind)` (418), styles 0-8, 9 = title. Give the mill a style of its own (an arm 10 in `style`, 398, or it gets the house theme: no tune, a slow low pulse at 50-60 a minute) and return it when the eye is in the hall; it is composed on a thread under "tune10".
* `ask.rs:271 air()`: `open wind rain dust crickets crowd machine call choir`; `machine` .7 in a Works; `call = "groan"` there every 3-11 s. For a mill: machine by distance to the hall and by how much is running, call one of `arm.mill.far.*`, crickets off.
* Settings to obey (`gd/prefs.gd` 29-37): finery 0-3, shadows, view, scale, folk, bob (shake), blood (red blood only; oil always stays), flicker (< .5 = `CALM`, `blaze.rs:790`, `reel.rs:32`), master/voices/world/music, subtitles, bubbles. Add no new sliders except one: "what is done to them" (gore of the mill) if the panel wants it.

## 9. Screens
* `gd/ui/screen.gd class_name Screen extends Control`, painted anew every frame: override `begin(o)`, `paint()`, `finish()`, `key(e)`; fields `stops` (world stands still), `keeps` ("", "desk", "left", "all"), `frees`, `moves`. Kit: `sheet(middle(w,h), title, icon, lamp) -> Rect2`, `button(id, r, label, fn, {on,off,icon,emblem,left,tip,alt,tone})`, `knob tabs slider toggle field rows pager drop grid pane choice meters para nothing`. A dark key says why in its tip. Colours: green = how things are, amber = money and the one main key, red = trouble. No picture files.
* Live 3D: `gd/ui/droid_page.gd class_name DroidPage`: `_glass_for(px)` in `begin`, `_sit(id, tall)`, `_behind_glass(rect, why)` in `paint`, `_twice_over(id, r, label, sure, fn)` for what cannot be undone; `finish()` must be called or the sitter stays lit in the world (cast layer 8). `Mirror` = SubViewport of the same world, every frame, sees only the sitter.
* A camera on a station: SubViewport with `world_3d` of the main view as in `game.gd:179 view_of`, UPDATE_ONCE 5-8 times a second, 480x300, no MSAA, `far` 18, one at a time (design).
* Register: `SCREENS` (`game.gd:7`), a branch in `outcome(d)` (622; the yard is 658 `d.has("yard_of")`), the lists in `gd/soak.gd:14,185`, `gd/studio_windows.gd:12`, `gd/drill_droids.gd:_yard`. Ask the library every .4-.7 s, not every frame; the library decides everything and says why not in a sentence.

## 10. Traps
1. `tests/bridge.rs:99`: any new, gone or changed `#[func]` (name, number of arguments) changes the mark: write it to `bridge/lib.rs:43` and `gd/game.gd:6`, rebuild both libraries. `:66` checks calls on `world.`, `BloomArt.`, `BloomTerrain.` only: calls on a new class are not checked.
2. `tests/docs.rs:49`: every `.rs` under bloom_core/src and bloom_godot/src must be named on a page; :60 every name in backticks must exist.
3. `arms.rs:1475`: names in `HUMS` (`arms_noise.gd:23`) must be in `ONGOING`. Keep the mill's loops in a table of their own.
4. Sounds named soil stone wood metal glass leaves flesh throw 14 cubes where they are heard (`fx.gd:155`). Never use them for machines.
5. `Event::Sound.name`, `noise` queues: `&'static str`.
6. Instance uniforms count by order: the first four of every shader used with `conv::lit` must be cell_light, lamp_from, weathered, inset (`arms.gdshader:12`).
7. Whoever sits behind a glass is lit to at least (.80,.78,.76) in the world too (`cast.rs:858`): visible in a dark hall.
8. Lamplight above 1.2 before the curve runs into the pole.
9. Every world shader needs `lid.gdshaderinc` `cut_off`, or machines hang over the cut in the overseer's view (F6).
10. Transparent cubes of one MultiMesh are not sorted among themselves; priorities now: scars -8, puffs 4, current 8.
11. `drill=blaze` throws every mixture of `Mixes.ALL` at once and must stay < 4.0 ms: heavy ones belong in the new pool.
12. Lamps over benches: `machina.rs:138 over_the_benches` exists because roof lamps do not reach the floor. The same in a hall of 20 m: a light every 6-8 m of height.
13. Oil and fire at 60 m are nothing: cull before asking where they are.
14. No glow on more than a few large faces at once: finery 0 has no halo and the hall must still read.

## 11. Reuse and replace
Reuse: flood light and its blocks, BloomBlaze and its mixtures, `Woe`, `kept`, `laps`, `flock.rs` sheet, `marks.rs` smoke, `arms_noise.gd` plumbing, `DroidPage`, `Lit`. Replace: `gd/ui/yard.gd` (334 lines, three tabs, 2D jaws), the light of `civ/own/machina.rs` for RECYCLER (31) and RECLAIM_YARD (33) (even tubes, `lights()` 188), `Motion::Flicker` lamps (11 Hz, deaf to the flicker setting, `quick.rs`), sounds "crunch" and "machine" as the voice of a press.

## 12. Questions the design must decide
| | Question | I would |
|-|-|-|
|1|What lights the hall?|EMBER/FIRE/MAGMA low and at the mouths, cage lamps every 7 m along the decks, black between; it is the look and never goes out|
|2|Do lamps follow opening hours?|make the new kinds `sleepless`; a mill that sleeps is no mill, and a breaker for the player can darken it by `Event::Block`|
|3|Flicker: lights or gain?|the gain (1.6): no leaks, no cost per dot, the whole hall answers the furnace door|
|4|Emitters: BloomBlaze or new pool?|new pool for all 15 `Fx`; BloomBlaze when a body or a block is hit|
|5|Haze?|yes, inside only, density +.014, breathing with the fire; no volumetrics|
|6|How many captives are real dolls?|within 20 m and in view all, at most 40; else the same body as a still mesh of its own pose (layer of the rig), light every second|
|7|Skeleton nodes or a sheet?|the sheet: light, heat and blood per bone ride along, one upload, no nodes|
|8|Who triggers sound and sparks?|the score, in the bridge, for the ears; harm, cries, loss, memory only the simulation, by `Deed`/`Hurt`|
|9|Reverb?|a bus "Hall", loops included, walls checked 4x a second|
|10|Rumble?|yes, tiny, scaled by bob, off at 0|
|11|A heartbeat for the place?|one beat for all (hall clock mod 1.1 s) that the press, the hearth and the music share|
|12|Amounts on slow machines?|tie births, puffs, spot and shimmer to finery; `smooth.gd` then does the rest|

## 13. The planned backbone, judged
* Own crate with stateless scores: right. It is how weapons are made (`bloom_arms`), it can be pictured without the engine, and only (job, t) is saved. Missing for my part: loops in the score; a mark for molten faces; a mark or second surface for pierced ones; `draw.rs` should get a mode "as in the game" (flood level by distance, face weights, no highlights) so that nobody tunes to light that will not be there.
* Rigid skinning by matrices from Rust once a frame: right, with the sheet of `flock.rs`, light per bone, distance classes; time `solve` before drawing 28 stations.
* Crushed bodies from the android's own mesh and picture: they belong in the rig's sheet as one more "thing"; their glow (eyes) and voice need `mill.head(id)`.
* Risk to the picture: too much at once. Cap: 8 flashes, 160 grains and 24 puffs born a frame, 14 loops, 16 one-shots, 1 shadow light, 4 hearths, 3 shimmers. Horror is one lamp, one hook and something moving behind the steam.
