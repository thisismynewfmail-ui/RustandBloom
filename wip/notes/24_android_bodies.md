# 24 · Android bodies, heads and loose parts: made, posed, drawn, held, crushed

Paths: `C/` = rust/crates/bloom_core/src/, `G/` = rust/crates/bloom_godot/src/, `M/` = rust/crates/bloom_mill/src/. C and G read at 9b61704. M is uncommitted and being written by somebody else right now: what is said of it was so on 28 Dec 05:01 UTC. Look again.
"measured" = I ran the already built `target/quick/examples/droids` (opt-level 1) into /dev/null. "tried" = arithmetic in memory with the outline of `DOLL`, not with real meshes. PROPOSAL = mine, not compiled.
Engine: the binary here is Godot 4.8-stable; the project says `4.6, Forward Plus` and the bridge is built against `api-4-6` (bloom_godot/Cargo.toml:13), so from Rust only what 4.6 has can be called.

## 0. The ten things to know
1. One android = ONE skinned mesh (skin, hair, clothes, glasses, shoes all in `PersonMesh.body`) plus a second surface, the living face. Nothing is a node of its own except what is in the hands.
2. Any change of parts, grade or clothes = the whole mesh is built again on a "tailor" thread (37..200 ms) and hung up one per frame. Nothing comes off "now" by itself.
3. The skeleton runs in the BRIDGE only (`Animator` on the main thread). The simulation knows `pos, yaw, stance, tall` and, for heads, `lie`. No joint position exists in the core.
4. A body can be nailed to a moving hook exactly, by one bone: choose the NODE so that the bone lands there (`laid::node` does it for hips and heads). Everything else goes on moving round it.
5. Hands and feet can be put anywhere after `update` (`Animator::present`, `tread`): carts do that to riders (`G/carts.rs:154`). Any IK done earlier is blurred by the motors of androids (`geared`).
6. A head is a full person with `Go::Not`; a cube is best made "a head shaped like a cube": then holding, lying, rolling, talking, looking, blinking, saving all exist.
7. A loose part is a STATIC mesh in a fixed slack pose (`form::loose`, `hung`). Bodies without a head that a machine still bends need a posable rig (`NpcRig` with `anim: None` can do it).
8. Crushing: vertex shader on the normal skinned mesh while it moves, the same function in Rust once at the end to bake a cheap mesh. Real clothes, hair, missing limbs come along for nothing.
9. The clothes belong to the PERSON, so to the head. When the neck is cut the trunk is bare at once. Belongings must come off first.
10. Rule of the house: clothes come off, shells never; there is no underneath (§4).

## 1. From a person to mesh, texture, skeleton
```
Person::look(&mut self, c: &Clock) -> PersonLook            C/life/person.rs:681   (droid: Some(Arc<Figure>), outfit, pheno, seed, marks)
Person::look_key(&self) -> u64                              :722   changes = build again (droid.key(), every garment, wear.off.len())
body::build::build(p: &PersonLook) -> PersonMesh            C/body/build.rs:194    (androids go on to droid::form::build(p, f), C/droid/form.rs:228)
struct PersonMesh { body: Surf, face: Surf, atlas: Canvas, look: FaceLook, rest: Rest, shape: Shape }            build.rs:65
struct Surf { pos: Vec<[f32;3]> /*metres, rest pose, feet at 0, looks to -z*/, nrm, uv: Vec<[f32;2]> /*0..1*/, col: Vec<[u8;4]>, bone: Vec<[u8;4]>, wgt: Vec<[f32;4]>, idx: Vec<u32> /*clockwise front*/ }   body/mesh.rs:41
struct Figure { head: Option<Limb>, torso: Option<Limb>, limbs: [Option<Limb>;4], cast: Cast, on: bool, charge: f32, dread: f32 }   droid/form.rs:27
Figure::of(d: &Droid, cast: Cast, charge: f32); Figure::lump(l: &Lump); Figure::shape(&self) -> Shape; Cast::of(&person.genome)
Rest::new(&Shape); Rest::at(B) -> Vec3 texels; Frames::solve(&Rest, &Pose); Frames::skin(&Rest, i) -> Affine3A; Frames::pos(B), rot(B)   body/skeleton.rs
face::paint(look: &FaceLook, st: &FaceState) -> Canvas 52x52      C/body/face.rs:223
```
* Atlas: 512x512 RGBA (`shell::SHEET` = 256 x `FINE` 2), so 64 px per metre on shells, 32 on cloth (cloth is laid over in 2x2 blocks, `shell::lay`). About 1.4 MB with mips. `world::parts::cropped(&Canvas, &mut Surf)` cuts it to what is used (8 px tiles, never narrower than 128): a head alone keeps about a quarter; for whole bodies it gives up (over 70 % used).
* Alpha in a picture: < 0.5 is a hole (discard), 245 (`paint::GLOW`) shines by itself, 215 (`GLIMMER`) is lit from behind. `COLOR.rgb` multiplies; `COLOR.a` is written 255 and read by nobody: free for a number per vertex. UV2 and CUSTOM are not sent (`conv::arrays`, G/conv.rs:71).
* `FACET = 2.0` degrees (form.rs:123): every quad has corners of its own, vertices are close to 2 x triangles.
* Triangles of the body surface, and time to build (measured, 20 models each):

| class | new (5) | least..most | grade 3 | bare (1) | broken (0) | ms new / bare |
|---|---|---|---|---|---|---|
| basic | 9,400 | 7,100..11,300 | 9,300 | 15,700 | 15,500 | 71 / 163 |
| fembot | 10,900 | 9,900..12,200 | 10,900 | 18,300 (most 21,500) | 17,700 | 56 / 130 |
| nandroid | 10,600 | 9,600..13,700 | 10,600 | 18,100 (19,700) | 17,400 | 58 / 152 |
| labour | 8,600 | 6,100..10,700 | 8,600 | 9,900 (12,100) | 9,500 | 64 / 147 |
| service | 7,400 | 4,500..10,400 | 7,400 | 7,900 (12,000) | 7,800 | 37 / 80 |

  Clothes add 1,000 to 4,000. Loose parts: arm, leg, head 7..19 ms new, 16..26 bare; a trunk with its limbs 45 / 110 ms.
* Who draws it: `Cast::order(id, key, look)` -> two "tailor" threads (G/cast.rs:218) -> `Cast.ready` -> ONE per frame, nearest first (:562) -> `NpcRig::wear(PersonMesh, PersonLook)` (G/rig.rs:123): ArrayMesh of 2 surfaces, one RenderingServer skeleton of `NB` = 99 bones, two materials copied from `rig::skins()` with their `atlas`. An answer whose key is not the latest one is thrown away (:553).

## 2. Skeleton and measures
`B` (body/skeleton.rs:21): Root, Pelvis, Spine, Chest, Neck, Head; Clav UArm FArm Hand Fing Thumb (L then R); Thigh Shin Foot Toe (L, R); Tail1-4, LockL1-2, LockR1-2, Ahoge (hair); K001..K115 (skirt net 12 x 5); Sash1-2, FlapF, FlapB. Rest pose has no rotations. `Pose { rot: [Quat; NB], shift /*of the pelvis, texels*/ }`. `NB <= 128` is tested, a bone is a u8.
Joint names: shoulder = `UArm`, elbow = `FArm`, wrist = `Hand`, hip = `Thigh`, knee = `Shin`, ankle = `Foot`. `Seat::bone()` gives the first bone of a part; `build::descends(x, of)`.
World position in this very frame (bridge): `Cast::bone(id, B) -> Option<Affine3A>` (G/cast.rs:257), the translation is the joint; it is `node * scale(1/32) * animator.frames.0[b.i()]` (`bone_at`, :1035). Also `Cast::head`, `face`, `limbs` (capsules `Round {a, b, r}` for chains and hoses), `extent`, `top`. In the core only guesses by `tall`, or `Frames::solve(&Rest::new(&Figure::of(..).shape()), &pose)` for a known pose.
A 1.65 m body cut to `DOLL` (droid/book.rs), metres: shoulder y 1.153 x 0.206, elbow 0.903, wrist 0.694, finger ends 0.56, hip 0.735 x 0.106, knee 0.355, ankle 0.081, pelvis 0.772, spine 0.866, chest 1.034, neck 1.208. Upper arm 0.251, forearm 0.209, hand 0.134, thigh 0.380, shin 0.274. Head 0.34 wide, 0.37 high, 0.35 deep. So a wrist gets 0.46 m from its shoulder and an ankle 0.65 m from its hip: frames for four limbs have to be small, and each side has its own lengths (`Shape::arm_at(side)`, `leg_at(side)`).
SIZES: nandroids 1.56..1.65 m, 41 kg; fembots 1.66..1.84 m, 49..88 kg; basic 1.60..1.92 m, 34..82 kg; labour 1.62..3.06 m, 190..980 kg; service 0.27..1.72 m, 5.5..118 kg, many without legs or arms (`gear().legs()`, `model().arms`). Shares of the weight: head 0.10, trunk 0.48, arm 0.075, leg 0.135 (`Limb::mass`).

## 3. Grades, holes, what is missing
* `shell::age(l)` = 5 - grade + wear/100, grade 0 is 5.0. From 2.55 on whole patches of shell are alpha 0 (limit rises to 0.68..0.83 at grade 1, shell.rs:283-297); from 3.3 the lids of the castings are gone. `shell::open(l)` (age >= 2.6 or `holes > 0`): the shell gets a dark inside and the frame is drawn (`Kit::arm_frame`, `leg_frame`, `torso_frame`: discs, bars, cables). `holes` up to 9 are punched as 4 px holes.
* Grade 1 = nearly only the frame. Grade 0 has no geometry of its own: it looks like a slightly worse grade 1, without hair (`keep` 0.0 / 0.34 / 0.80 / 1.0 for 0 / 1 / 2 / 3+, form.rs:177); a broken ARM hangs limp (servo.rs `made`).
* So damage done by a machine can be shown with what is there: `Limb.holes` opens one part, grade opens it for good, `get_on(Soil::Oil | Soot, ..)` dirties it, `NpcRig::wash(Vector4)` lays soot, frost, or light (colour above 1) over all of it.
* A missing limb is simply not drawn; the trunk draws a socket with contacts there (`k.bare[..]` -> `Kit::socket`, e.g. nan.rs:725). `Drive.make.parts[i] = None` keeps the animator from using it (`has_arm(i)`, `has_leg(i)`).
* `Droid::take(seat) -> Option<Lump>` (droid/mod.rs:670) refuses the head; a trunk takes its limbs along. Everybody goes through `Society::comes_off(id, by, how: Leave, at: Seat) -> Option<Lump>` (life/works.rs:596), which also makes it felt and remembered, then `Stage::refit(id)`.

## 4. Hair, glasses, hats, clothes, and the rule
* All of it is quads in the same `Surf`, tied by weights: wig to Head, Tail*, Lock* (`wig::build`), spectacles and hats to Head (`nan::spectacles`, `build::face_wear`, `hat_mesh`), clothes as shells `thickness()` off the body with the limb's weights (`build::wear`), skirts to the net of knots. Shoes of a nandroid are part of the leg ("fired on with the rest", nan.rs:872). Nothing goes on labour robots and service machines (`Class::wears`, `form::goes_on`).
* Taking a garment off = `outfit.take(Slot) -> Option<Garment>` and a new mesh. A garment travels as `Stack::garment(g)`. There is NO mesh of a garment by itself, only `things::wear_icon`. PROPOSAL, small: in `form::make` (form.rs:191-210) note `b.v.len()` before and after each `wear`/`extra`/`hat_mesh`/`face_wear` and offer `form::garment(p: &PersonLook, f: &Figure, s: Slot) -> Option<PersonMesh>`: the same rest, bones and atlas, only those quads. Then a gripper pulls a second `NpcRig` that starts in the wearer's pose.
* Today's yard throws the clothes away (`q.wear = Default::default()`, scrap.rs:242).
* THE RULE, quoted. README.md:270 "No sexual content or nudity. Everybody has an under-layer that does not come off, and there are no scenes built on sexual touching or humiliation"; :277 "Androids are nobody's lovers. Their shells do not come off, nobody courts them, and none of them is or looks like a child. What is done to them is shown for what it is." docs/EXTENDING.md:74 "Never remove or loosen the inner slots." garden.rs:246 "Only grown people, and never the layer beneath." For androids there is no under-layer at all: made.rs:504 "What goes underneath. There is no underneath." (InnerTop, InnerBottom, FeetInner are never dealt to one, a test holds it, made.rs:1927); what one sees is moulded: shell.rs:450 "a moulded bodice, cut like a bathing suit from the thirties, and it does not come off"; nan.rs:913 "the linen that is modelled and glazed with the rest of her: there is nothing under it".
* So the belongings station takes OuterTop, OuterBottom, Jacket, Hat, Face, Waist, Neck, Back, Hands, FeetOuter, the bag and papers, briskly, by grippers and shears. No station peels shells. A born person caught in there keeps the inner slots whatever happens.

## 5. How a body is posed, and how to hold it
`Animator::update(dt, &Drive)` (C/anim/mod.rs:485): made() (dark, slow, which hands) -> reeling (blows) -> upright or `special_pose` -> `reel_arms` :580 -> `geared` :585 (motors) -> `Frames::solve` -> wheels -> `secondary` :591 (hair, cloth) -> `express` :592 (face, talk, blinks). Results are public: `frames`, `pose`, `rest`, `shape`, `face`. Measured 40..47 microseconds an update (opt-level 1), standing or hanging, a head alone about the same. `Drive.gaze`, `tgt`, `pos` are world metres.

WHAT EXISTS FOR HOLDING
| | |
|---|---|
| `Stance::Hang` (:1620) | hung by both wrists at `WRISTS_UP` = [0.25, 0.93, -0.03] x standing height out from the feet. `Act::Struggle` makes it fight (one switch, no measure), otherwise it sways. Looks about (`look`), talks. Used by ropes (life/ropes.rs) and by a harvest machine |
| `laid::node(a, lie, yaw)` (anim/laid.rs:36) | the node that puts a HEAD (by the end of its neck) or the hips of a head on a trunk exactly at `lie`; for a trunk it is `*lie * metres(hips).inverse()`: the same line with any bone is "clamped by that bone" |
| `laid::askew(node, pos, yaw, gaze, wind)` | somebody who lies askew looks at the right place, hair falls to the world's down (sent as wind) |
| `present(right, p, w, grip)` :1376, `tread(right, p, w)` :1391, `stoop(deg)` | after `update`: palm to p, sole to p, bow. Texels of the body's own space. The WRIST ends at `p - dir * 0.42 * hand_len`: to put the wrist at W call with `W + (W - shoulder).normalize() * 0.42 * hand_len` |
| `ik::limb(a, target, bend, rest_u, rest_l, knee) -> Limb`, `ik::folds`, `clamp_rot` | two bones; a target too far away leaves the hand short of it, silently |
| `carts::Perch` + `Perch::hold(&mut Animator)` (G/carts.rs:138) | the whole pattern for a person on something that moves: node, stance, hands, feet, applied in cast.rs:686-692 and :807 |
| `Make.held`, `Make.turn` | "somebody has hold of it"; `Make` is copied and changed per frame by the bridge (`laid::told`) |
| `Berth::Set(prop, 0)` for a WHOLE android | benches do it already (life/bay.rs `at_the_works`): any berth but `Free` makes `Person::put()` true, so it goes nowhere, thinks, talks, sees, and is not counted among the androids on their feet |

WHAT IS MISSING (PROPOSAL, one new file `C/anim/held.rs`, `impl Animator`; it may touch private fields, being under `anim`)
```rust
pub struct Pin { pub at: Vec3, pub turn: Option<Quat>, pub w: f32 }          // the joint itself, texels of the body's space
pub struct Hold { pub by: B, pub pins: [Option<Pin>; 4] /*Seat::LIMBS*/, pub down: Vec3 /*world's down, here*/, pub fight: f32, pub fold: f32 }
pub fn node(a: &Animator, by: B, clamp: &Affine3A) -> Affine3A { *clamp * metres(a.frames.0[by.i()]).inverse() }
```
 * Carry it as `Make.hold: Option<Hold>` (one literal, servo.rs:83, all others use `..m`), not as a field of `Drive` (written out in full in 17 places).
 * `Stance::Held` at the end of the enum -> arm in `special_pose`: trunk writhes about the clamped bone by `fight` (mood fear + anger, less with `charge`, 0 when dark), free limbs hang along `down` or kick, `look()` as in Hang, `fold` 0..1 blends to the ball of §9.
 * PINS GO LAST: one line after `geared` (mod.rs:585). Inside `special_pose` they would be undone: `driven` (servo.rs:1075) passes every arm joint through its motor (`MOTORS`, :157): 0..3 degrees of slack new, up to 6 more worn, 13 more in the one bad joint, and no faster than 190..950 degrees a second. At the wrist that is 2 cm new, 7 worn, up to 17. If a pin must be set earlier, set `w.gait.held[i] = 1.0` (the switch by which hands on the ground stay put). `present` also lets go when the arm is struck (`spared`, reel.rs): a clamp must not.
 * Ankles need their own few lines (`tread` keeps the sole level in the body's space).
 * Compute the node twice, before `update` (for gaze and ground) and after it (the clamped bone has moved): cast.rs does just that for heads (`hang(&rig)`).
A NEW STANCE touches: `Stance`, `is_special` (mod.rs:258), `special_pose`, `secondary` (`Under { floor: -999.0 }`, :1683), gait.rs `bears` :68 and `stance_of` :88, reel.rs :1388 and `jarred` :1717, servo.rs `passes` (the list with Hang near :1221), `Live::eye` (life/live.rs:523), `Live::neck` (life/leash.rs:91), bulk (life/stage.rs:3058), the words in G/rig.rs `puppet` and examples/droids.rs, the stance lists of the tests in anim/mod.rs and anim/gait.rs.

THE CIRCLE: the clamp moves the body, the body says where its shoulder is, the arm that cuts goes to the shoulder. The mill has the pieces to break it: `Score::pose(&mut Pose, t)`, `Rig::solve(&Pose, who: &[Body]) -> Frame`, `Score::held(&Rig, &Pose, &Frame, who, t) -> Vec<Held>` (M/score.rs:521, :578; M/rig.rs:279). One picture is then: (1) pose, solve with the bodies of the LAST picture, `held`; (2) `Cast::show`: node, update, pins; (3) solve again with the bodies of NOW and draw that. A joint that a tool has seized (`Score::seize`) is one picture behind: 5 mm at 0.3 m/s and 60 pictures a second.
`M/body.rs`: `Body { at: [Affine3A; 19], has: u8, tall: f32 }`, `Held { seat: Affine3A, pins: Vec<(J, Vec3, f32)>, fight: f32, sees: Option<Vec3>, fold: f32 }`: the `Hold` above seen from the machine. L is at -x and `Part` is numbered as `Seat`, as in the game (the comment at M/rig.rs:21 still says that x goes to their left hand: to their right); `Build::of` has the measures of §2; `M/doll.rs` reads real androids that bloom_core/examples/doll.rs writes to files. To join the two:
* `J` to `B`: Seat = Pelvis, Chest, Neck, Shoulder = UArm, Elbow = FArm, Wrist = Hand, Hip = Thigh, Knee = Shin, Ankle = Foot. `J::Head` is the MIDDLE of the head, `B::Head` is at the chin: up by half of `shape.head_h`, and Face from there `head_d / 2` forward. `J::Hand` = wrist + 0.42 `hand_len` on.
* `bone_at` has the scale 1/32 in it. Take it out, or every `Spot::Limb(j, offset in metres)` is 32 times too near.
* The seat is given AND the wrists are given: for one of 1.56 m and one of 1.92 m both cannot be true, and the IK falls short silently. PROPOSAL: after the pins move the node by the mean of what the firm ones (over 0.9) lack, two or three times; then every size hangs in the same clamps. Or `Held.by: Option<J>`, and the node from that joint alone.
* `Score::held` does not fill `fold` yet, and nothing says how far the walls have come. §9 wants `Held.room: Option<(Affine3A, Vec3)>` (middle and half sizes, read off the bones of the rams): `Deed::Crush(share)` is one number for three rams. The box of station/cuber.rs is made for the 0.5 m cube only.

## 6. A head in a berth
* Truth: `Droid.berth`. `Stage::lies` (life/berth.rs:389) writes `Live.lie` 20 times a second: `berths::placed(&prop, place)` (`seat_at(kind, place)`: end of the neck at nought, metres, looks to -z). The bridge interpolates (`laid::between`) and draws with `laid::node`. On something that moves smoothly give the place of this frame instead: next to `cradle` in cast.rs:653 (`let lie = cradle.or(mill.place(id)).or_else(..)`), as is done for heads in hands.
* Way `Head` whatever the stance: `gait::only_head` (gait.rs:1162). It leans to what it looks at (13 degrees, 9 when `held`), rocks when beside itself, the eyes do the rest: `FaceState.gaze` from `Drive.gaze` (`Animator::eyes`), a jump in 28 ms. Mouth: `Drive.talk` 0..1 (from `Live.say`) opens it in syllables; lids, blinks by class; `Signs` (dread, current, dazed, ruined eyes) drag the face; `power` dims whatever is lit, above 1 it burns white.
* The face is a 52x52 picture painted by the CPU when `FaceState::key()` changes, no oftener than every 0.05 s (nearer than 5 m), 0.14, 0.4; at most 6 android faces a frame beyond 4 m (cast.rs:619, :869); none beyond 26 m. There are no bones in a face.
* Light: eyes shine through alpha 245 / 215 in `person.gdshader`. The light of a lamp is the PROP's (`Stage::lamp(&prop, fill)`, `sees_to` in life/attended.rs:709), a block light.

## 7. Loose parts
* `parts::look(&Lump) -> Option<Look { mesh, lo, hi }>` (G/parts.rs:278) asks a "fitter" thread the first time, keeps 240 shapes, hangs up one a frame. `parts::Bit::show(&mut self, on: &mut Gd<Node3D>, l: Option<&Lump>, at: &dyn Fn(lo, hi) -> Affine3A, inset, layer) -> bool` every frame with any transform, `.lit(&Lit)`: that is all it takes to draw an arm in a gripper, on a hook, on a belt. Racks: `Pegs`; on the ground: `Stage::things` -> `loose_things` -> `_things` in godot/scripts/fx.gd; both ends of a carrying hand: `world::parts::in_fist`, `in_both`.
* Space: metres, hanging as on a body, the MIDDLE of its box at nought. Joints: `rest.at(b)/32 - Loose.mid`, for the first joint (shoulder, hip, neck) that is exact, for the others apply the slack pose `hung` (form.rs:251, private, seeded by `limb.seed`). `Look` drops `mid`: add it to `Cut`, `Look` and `Bit`, or no gripper can take hold of a wrist.
* Falling and rolling: `life/tumble.rs`: `Stone::part(&Lump)`, `Stone::head`, `Stone::of(d, &shape)`, `Fall { at, turn, vel, spin, still }`, `tumble(&Stone, &mut Fall, &mut Round { boxes, posts, wet }, dt, &mut knocks) -> bool`. It takes any boxes: chutes and hoppers are only more `[f32; 6]`. `Stage::strewn`, `hard` (life/berth.rs) feed it.
* An arm that does not know it yet opens and shuts its hand: `Stage::quick(thing)`, `form::clenched`, G/restless.rs (a blend shape).
* A LIMB COMES OFF ON THE CUE: (a) three seconds before, `parts::look(&lump)` with the grade it will have (one less) so that the mesh is there; (b) on the cue hide the limb on the doll at once: bones below `seat.bone()` to `Affine3A::from_scale(Vec3::splat(1e-4))`, as arms.rs does with a magazine; PROPOSAL `NpcRig::without(&mut self, gone: [bool; 6])` used in `apply` and `mimic`, cleared by `wear`; (c) show the `Bit` in the gripper; (d) the core does `comes_off`, `refit`, the tailor's new body arrives 0.1 to 0.4 s later and nobody sees it. `Stage::shed` drops limbs at `tall * 0.70 / 0.34`, 0.3 m out: near enough for a street, not for a clamp.
* The pose jumps from the struggling one to the slack one. Offer `form::loose_as(l: &Lump, pose: &Pose) -> Loose` (the body of `loose` with the pose handed in) or draw it posable for as long as the machine has it.
* POSABLE CARCASS: `form::build` works for a `Figure` with `head: None` (no face surface). `NpcRig` with `anim: None` draws `Frames::solve(&p.rest, &self.pose)` (rig.rs:265): a headless body on a hook, an arm that swings, a leg pulled straight. PROPOSAL `NpcRig::carcass(PersonMesh)`; the pose comes from the mill's score. As soon as it lies on a belt or in a rack: the `Loose` mesh.

## 8. How many, and what they cost
* On the stage at once: 120 born, and of androids on their feet 120/4 = 30 (stage.rs:507, :905, :990); whoever is `put` (berth, off, no legs, ticket) is always there and not counted, within 92 m, gone at 112. So thirty staff and customers, and any number of victims.
* Each body: 2 draw calls, one skeleton (only bones that move something are written, `moved`), 1.4 MB of picture, no level of detail: 4,500 to 21,500 triangles as far as one sees them. The whole street picture is 1.0 million (docs/systems/speed.md). Twenty bare bodies on a rail are 360,000.
* Joints: every frame to 15 m, every 2nd to 34, 3rd to 60, then 5th; behind the back every 5th; heads that lie still every 1st to 24th. Hidden behind blocks for two looks = not drawn (`space::shows`, machines do not count as walls).
* Wanted for a hall with sixty hanging bodies: (1) walls and floors of blocks between the levels, they are what hides; (2) from 12 m on a second mesh: PROPOSAL `Surf::plain()`, the same without frames, bolts, cables (count quads of `shell_of` lofts and lids only), built with the first one; (3) heads and trunks in the dark at the back are still real `Lump`s, but one `MultiMesh` per sheet.

## 9. The cube, the plate, the strips, the melt
TRIED in numbers with the `DOLL` outline (68,000 points of a naked outline, no hair, no clothes), not with real meshes.
FOLD, degrees, in the words of anim/mod.rs (`euler([forward, turn, over])`): Pelvis euler(-6), Spine euler(60), Chest euler(60), Neck euler(-59), Head euler(-56), Thigh rz(side 4) rx(135), Shin rx(-155), Foot rx(26), UArm rz(side 28) rx(97), FArm ry(side 60) rx(150). Box 0.52 x 0.66 x 0.66 m out of 1.65 m, the face is the foremost plane, looks straight ahead and nothing stands before it (y 0.29..0.66 of the box). Slerp the live pose to it while the platens close (`Hold.fold`): the press folds her, she does not fold herself.
PRESS, for a point p in the chamber's space, c and e the middle and half size of the folded body, h(t) the half size between the platens (one axis after the other: sides, front, top):
```
a = |p - c| ; b = max(e - (e - h) * 6/5, 0)                      // 6: how much what is near the wall is packed; b: how far in it is still untouched
q = sign * (h >= e ? a : a <= b ? a : b + (a - b) * (h - b) / (e - b))            // per axis; keeps the order, so nothing goes through anything
q *= mix(1, wall(dir) / far(dir), w)        // the last third of the stroke. far = how far out the outermost of it is in that direction,
                                            // measured along the face it looks to: a table 6 x 16 x 16, holes filled from beside them, blurred once
q += n * crease * s * sum(3 triangle waves of 5..9 per metre, 0.6..1.2 cm)        // s = how far it was packed. Flat facets and sharp folds
```
At 0.50 m the platens alone leave something within 3 cm of the wall on 32 % of the cube (worst side 13 %); with the third line 88 % (worst 78 %), but at w = 0.5 still 36 %: it has to reach 1. Without it there are no corners, it is a squashed doll. A black core box 3.5 cm inside closes the rest. The face stays in one piece and in front of everything, 0.34 x 0.29 m of 0.34 x 0.37, a millimetre deep.
SIZE: 0.5 m for up to 110 kg (that is also `Droid::portable`), 0.75 m for the ordinary labour robot, 1.0 m for the giants: 0.75 of the folded box, rounded to those.
WHILE IT CLOSES (GPU): `godot/shaders/pressed.gdshader`, the text of `person.gdshader` moved to an include with one function on `VERTEX` in `vertex()` (after skinning, model space). Uniforms of the material (everybody has their own copy): `mat4 room` (model to chamber), half sizes before and now, `w`, `crease`, `sampler2D far` (96 x 16), and for the other machines `nip`, `slope`, `heat`. Normals: `normalize(cross(dFdx(v), dFdy(v)))`, which is the look of the house anyway. Swap the shader on both materials of the doll (`body` and `face`), so the face is pressed with the rest and goes on being painted: eyes and mouth move all the while. Nobody else pays for it. Shadows go through the same `vertex()`.
 Plates of a face are ONE quad (nan.rs `k.screen(e, ..)`), and a head has strips 6 cm high: before it goes into the press let the tailor cut every edge longer than 4 cm (`finer(&Surf, 0.04)`), or the head stays a box with moved corners.
WHEN IT IS SHUT (CPU, tailor thread, same function in Rust): skin with the ball pose as `clenched` does (form.rs:280), press, look at it from six sides with a small rasteriser (three exist: `Easel::tri` in world/parts.rs:28, `drawn` in G/droids.rs:277, examples/droids.rs) at 128 px a metre: colour and depth. Result: a grid of 12 x 12 per side lifted by the depth (1,730 triangles), a sheet of 3 x 2 pictures of 64 (192 x 128 px, 0.1 MB), and `face` = her own face quads where they have got to, bound to `B::Head`. 5 to 15 ms on top of the build (estimate). Beyond 8 m twelve triangles with the same sheet. It is a function of (Figure, outfit, seed, side): nothing of the mesh is saved, and the swap at the end of the stroke cannot be seen if the fold is complete by then.
IN THE DATA (PROPOSAL): `Droid.pressed: Option<Box<Pressed>>`, `Pressed { how: Cube | Plate | Slag, side: f32, torso: Option<Limb>, limbs: [Option<Limb>; 4], seed: u32, when: f64, by: Id }`, and the real `torso` = None, `limbs` = [None; 4]. The parts have moved INTO the block. Then `go()` is `Not`, `prone()`, `Lay`, `Stone`, all berths, both hands, thrown, kicked, looked at, `only_head` and the whole of life/attended.rs work unchanged. Places to touch:
 droid/mod.rs `Droid` (`#[serde(default, skip_serializing_if = "Option::is_none")]`), the one literal in `Droid::new` :575, `key`, `mass`, `worth`, `describe`, `would` (a new `Wont::Pressed` and its sentence: no body goes on it) · life/made.rs:93 `Droid::rename` (`by` and the limbs, or the player's number gets lost) · droid/form.rs `Figure` (two literals :39, :44), `key`, `shape` (:53: head_w = head_h = head_d = side, chin 0, h = side), `build` · life/tumble.rs `Stone::of`: one `Block`, half = side/2, round 0.02, spring 0.05, float under 1 · anim/gait.rs `only_head`: no leaning, no rocking, a shiver of half a degree (a flag in `Make`) · life/berth.rs `put_in`: it goes into no collar · `laid::size` adds a neck of 4 %.
PLATE: the same with one axis: front to back, e 0.20 -> h 0.025 m, body spread as a frame holds it, 1 + 0.18 (1 - h/e) wider and longer. Baked as two pictures (front, back) at 128 px a metre, 128 x 224 px each, grid 12 x 22. The face stays in the front one and stays alive.
JAWS, SHREDDER (going in): `h.z` is a function of height: `h(y) = gap + slope * max(y - nip, 0)`; below the nip `discard`. The body is lowered by its node; what is above goes on struggling.
STRIPS (coming out): not cut from the mesh. 24 to 40 ribbons 4 cm wide, 20 pieces long, front and back textured from the two pictures of the PLATE, column by column; ribbon and piece number in `COLOR.a`/UV2; the vertex shader hangs, curls and drops them by how many metres have gone through. Under 4,000 triangles, no state. Loose ribbons on the pile: 8 shapes in a `MultiMesh` with that sheet.
MELT: `heat` 0..1 and a line that climbs: under it `VERTEX.y` sags to the floor of the ladle by a noise in x, z, spreads by the root of what is lost, the colour runs shell -> brown -> 1.6, 0.6, 0.2 above one (EMISSION as `wash` does). Drops are `blaze` pools. What is poured is no longer anybody: the head must have been shut down, or it is a death (`Society::unmade_by`, `under_the_press` in life/scrap.rs).
A cube of parts that are NOBODY'S: `Lump.pressed: u8` (0 whole) through `Lump::key`, `bulk`, `form::loose`; or several `Loose` meshes in one chamber with their cropped sheets packed side by side.

## 10. Judgement of the planned backbone
1. A crate `bloom_mill` that knows nothing of the core: yes, and what is there is sound; `bloom_arms` is the proof (own `paint`, `dice`, `kit` with bones, `mech` with `Moment`, `Cue`, `cues(from, to)`, evaluated by time alone; "gunsmith" thread in G/arms.rs). Put `press`, `far` table, creases, rasteriser and ribbons there as functions on slices (`&mut [[f32; 3]]`): the core calls them with a `Surf`, the shader copies them. The FOLD stays in the core (skeleton).
2. Stateless by (job, t): yes for machines. Not for bodies: the animator has springs, hair and cloth. That is no harm, nothing of it is saved. But split carriers and tools (§5).
3. "One data texture or skeletons": take skeletons. Persons (rig.rs:101) and weapons (arms.rs `bend`) already write a RenderingServer skeleton from Rust, one mesh and one skeleton a machine; `Vert.bone` is u16 and the arrays take i32 (G/arms.rs:76; only the core's `Surf.bone` is u8). A data texture is a second way of doing the same, worth it only for many copies of one machine.
4. Crushed bodies out of the real mesh: yes, as above; no swapping of props is needed anywhere.

## 11. Reuse, replace
REUSE: `Kit` (droid/kit.rs: ball, dome, cone, hub, collar, hose, cable, coil, piston, cog, bolt, grille, lathe, bellows, socket) as the pattern for ribbed Giger tubes in the mill; `anim::links::Links` + G/iron.rs (chains that lie on `Round`s of a body); `carts::Perch`; `Palms` and `NpcRig::twin` / `mimic` (one mind seen in two places: the clone and the original); `Cast::shelve` (bodies kept far below the world for a small camera); `examples/droids.rs` as a picture tool (`stance=hang`, `frames=`, `mix=`, `loose=`). Dolls out of a file (`M/doll.rs`) cannot show the `Animator` with pins, nor hair and skirts in the press: for that an `examples/mill.rs` in bloom_core.
REPLACE: every prop that is a painted body: `world/goods/limbs.rs` (arm, leg, trunk, head out of boxes) as PART_HEAP, HEAD_HEAP, PART_BIN, PART_BLANKET, HUNG_TRUNK, HUNG_LIMBS, SCRAP_BALE, and the ones in `fitter.rs:241, 368, 552`. The kinds stay in the table (saved by number), nothing in the new yard uses them. The press that turns people into `SCRAP` (`pressed`, `under_the_press`, `into_the_jaws` in life/scrap.rs).

## 12. Traps
* Do not call `Droid::take` alone, nor write `berth` (use `Stage::put_android(id, berth, at)`); call `refit(id)` after any change of parts.
* A limb off, then another within 0.2 s: the first answer of the tailor is thrown away (stale key), the doll shows both limbs until the second is done. Hide by bones.
* At the head cut `Person.wear` goes with the head. If anything is still worn, the trunk stands there bare in the next picture.
* Upside down: `pos`, `yaw`, `floor_at`, `hang_arms`, cloth and hair all think that the feet are down. `askew` mends eyes, hair and cloth, then a skirt falls over the head. Hang people upright; whatever turns them over comes after the clothes are gone.
* `Animator::passes` blends over 0.34 s whenever hips, chest or head jump more than 14 cm in a frame: a slam is softened. Move the node, not the pose.
* `person.gdshader`: `upstairs` is decided at the node's origin + 0.3 m. In the roofless view (F6) a body whose feet are above the cut is gone, so is one hung with its node above it. A picture narrower than 100 px is taken for a face by `wash`: no sheet under 128.
* The kind of body: test with a 3.06 m crane of 980 kg, a 0.27 m sweeper of 5.5 kg, one on tracks, one with a left arm in the right shoulder, a head on a trunk.
* Tests that will speak up: `droid::form::everybody_goes_together` (200..26,000 triangles, all within 5.5 m, not 12 cm under the ground), fembots 5..13,000, labour 3..13,000; `anim::gait::nobody_comes_to_pieces`, `from_anything_to_anything`, `anim::every_action_solves_in_every_stance`; `servo::nobody_born_is_any_different`; `body::shape::grown_women_have_the_bodies_they_were_given`; `tests/docs.rs` (every new .rs of core and bridge must be named on a page; bloom_mill is not looked at); `tests/bridge.rs` `they_belong_together` (a new `#[func]` changes `EDITION` in G/lib.rs and godot/scripts/game.gd).
* `Lump`, `Limb` are `Copy + Hash + Eq` and hashed for the interface (`parts::note`): no floats, no Vec in them.
* Main thread: no building there. `form::loose` is 7..110 ms.

## 13. Questions the design must decide
1. Where does a pressed body live? -> In `Droid.pressed`, its parts moved inside, `torso` None. Least code, everything about heads works.
2. GPU or CPU for the pressing? -> Vertex shader while it moves, the same function once on the tailor for the baked cube.
3. How is a body clamped? -> One bone by the node (exact, every frame), limbs by pins after `geared`, node worked out again after `update`.
4. Who comes first in a frame? -> Carriers, `Cast::show`, tools; what a tool has hold of is one picture behind.
5. A new berth or `Berth::Set`? -> A variant of its own, `Plant(u32, u16)` (house, token). `Set` means a prop within 4.5 m that is looked up by number (`the_thing`), and a station is not furniture. `Berth::Rig` is named in 25 places in 11 files and each wants a line, `whereabouts` (society.rs:815) first of all.
6. Bodies without a head: static or posable? -> Posable (`NpcRig` without an animator) while a machine has them, `Loose` from the belt on.
7. Garments as things of their own? -> Yes, `form::garment`, or the belongings station has nothing to pull. If time is short: they go through a curtain of rubber strips and come out without.
8. May a machine open shells? -> No peeling, by README.md:277. The mill's list has `Deed::Peel(Part)`, "the shell comes off a part: it is bare from now on" (M/score.rs:159): take it out, or make it plain damage (a hole, a grade lost). Parts come off whole; `holes` and grade show what is inside; wire is drawn from the neck and the sockets, by a hose of the mill's that begins at the bone, while the grade goes down.
9. How does the big one go through? -> Two lines: up to 2.0 m and 110 kg on the rail; the rest by crane and floor chain to a heavy bay. A rail for both makes every station three metres wide.
10. How awake is a cube? -> As a head on a shelf: ears, eyes, voice (a low `loud` in `Event::Say`, stage.rs:84), no rocking. It can be picked up by two hands up to 110 kg, sold, stacked, cut open again at a works for the price of a new body.
11. How many bodies in sight? -> Aim at 24 whole ones within 15 m; more only with the plain mesh. Decks of blocks and few lamps do the rest.
