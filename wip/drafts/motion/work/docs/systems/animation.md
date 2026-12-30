# Animation

**Code:** `anim/mod.rs` (the animator), `anim/clip.rs` (gestures), `anim/affect.rs` (posture and gait from
feeling), `anim/reel.rs` (what a blow does), `anim/ik.rs` (limbs and springs), `anim/chain.rs` (hair), `anim/cloth.rs` ([skirts](cloth.md)),
`anim/links.rs` (iron chain), `anim/expr.rs` (faces); whoever was put together and not born has [some more](androids-moving.md), and whomever a machine has hold of
[three](#in-the-hold-of-a-machine). On screen: `bloom_godot/src/rig.rs`, `bloom_godot/src/cast.rs`.

## The idea

There are no recorded animations. Each frame `Animator::update` is told what somebody is *doing* (`Drive`: where they
are, how fast, their stance, their act, what they look at and work on, how they feel, where they are hurt) and works out
a pose:

1. feet are planted on real ground and stay there until they have to step (`Ground` gives the height anywhere);
2. the pelvis rides between them; the spine balances, breathes, leans into turns and slopes;
3. the act pulls hands and spine toward its targets, weighted in and out;
4. [feeling](emotion.md) bends all of it;
5. [a blow](#being-struck) has its say before any of that and once more after it; wounded limbs are favoured;
6. eyes go first, then the head, then the shoulders;
7. hair swings after, and [skirts, robes and capes](cloth.md) last of all.

The core moves people twenty times a second; the screen interpolates and animates every frame, with fewer joints for
those far away.

## Being struck

`anim/reel.rs`. The simulation says what struck them last, where, which way it was going and how hard (`Reel`), and what is
still going on in them (`Woe`: limbs gone dead, flames, cold, acid, ringing ears, a barrel in their face). The body does the
rest by itself:

* **the push** is worked out: springs turn the back about the hips and the head about the neck, by where on the body the
  blow came in. `push` has a line for each kind of harm;
* **what they make of it** is written down in `ROWS`: for each harm, each place, from in front or behind, a list of orders to the
  trunk (`Bear`), the arm on the struck side and the other one, the legs, the eyes, each with its moment. The first row that fits is
  played. Rows are written for the right side and turned round for the left;
* **what goes on** has standing orders in `reeling`: a dead arm swings (`Flop`) and the other hand lifts it and looks after
  it, whoever is burning beats at themselves and then rolls, whoever is frozen hugs themselves;
* **the hands come last** (`reel_arms`): `touching` finds the very place on a body that has already got to where it is going, and
  the back bends as far as is missing;
* **going down** (`Fall`) is by way of the knees or through the air, on the back or on the face, and up again by way of the knees;
* **a weapon in their hands** is shoved and shaken with them (`weapon_jolt`), so that the fists stay on it;
* **the face** goes along at once (`mien`): screwed up, breathless, stunned, or with current in it.

An android goes through `IRON` first, which has rows of its own for each class, and has what is left over from `ROWS`. A limb that
is not there takes no blows, and has no orders.

One's own arms go through the same rows, without a head or a back to be seen. Look at any of it:
`tools/shot.sh out.png 1600x700 -- mode=reels how=club part=shin_r t=0.05,0.2,0.6,1.5,3`, with `holding=rifle`, `stance=sit`,
`power=60`; `how=none alight=1` for what goes on by itself.

## In the hold of a machine

Whoever hangs in the [scrap works](scrap-works.md) is moved by the same animator, only that something stronger than they are has a say in it. In every picture the machine says how it holds them: by which
point it has them for good, which joints are clamped and where, how much life is left in the rest. `anim/grasp.rs` puts that into the animator's words (`Hold`), and tells the machine afterwards where their joints have got to, for
the tool that is after a shoulder has to go where the shoulder is. `anim/held.rs` does the rest: a clamp is done last of all, for it does not ask a motor (`Pin`); a limb with nothing in it is two weights on two strings (`Swing`);
and a limb with something in it does what it can, one thing after another and never the same twice running (`Bout`): wrenches at the cuff, kicks, tries with the free hand to get the other one loose, holds it out against whatever is coming.
How much of that, and which, is who they are (`MANNERS` for the class, a row of `anim/habit.rs` [for the model](androids-moving.md#nobody-is-only-their-class)), what they feel, and how much is left in them.

A third of it is what only this one does (`Effort::Own`). Some of the rest anybody does, each in the way of their own works (`anim/common.rs`): a hand towards the next one, a look over the shoulder, a breath that is not let out before a gate, going slack and coming to with a start, one ear to something, holding on,
leaning out to see past the one before them.

**What a machine can ask for** (`bloom_mill::body::Held`): `asks` wants something of them, once (`Ask`: plead, warn, sing, reach for the one beside them, nod, raise a hand ..), and whatever they are in the middle of has to wait: each does it in their own way, and once. It is also how what stands
in the books is seen: whoever is said to be learning the names of the others by heart does that. `play` is how far a cuff lets a hand go, metres: nought is one that is bolted on; within that it is their own. In the frames of a [great house](great-works.md) one of the two wrists hangs on a longer chain (`CHAIN` in `works_ways.rs`): that hand gets as far as their own cheek. (A score says the two with `Score::asks` and `Score::gives`.) `lifts` is how far their seat gives when they draw themselves up by the wrists. `bent` sets an arm joint by joint, and there it stays, off them as
well (`Shed::holds`); `palm` turns the palm of a hand somewhere, by the forearm; and with `sits` they sit, level, the knees together, the skirt over them.
`floor` is the top of whatever they have been put on, and nothing of them goes through it: whoever lies on a belt has their head on it, however large it is, some on their back and some on their side (`Make::lies`), and whoever goes on wheels stands on them; on the tray of a hoist one draws
one's knees up, and whoever wears a skirt kneels there and sits on their heels.

**What a machine hears of them**: `Animator::tug`. Whoever pulls at a cuff has it give, whoever throws their weight about has the frame swing, and whoever swings it far enough holds against it.

What is done to a face from outside, a hook at a lid, wires at the corners of a mouth, is laid over it at the very end (`anim/mask.rs`). They go on feeling what they feel, and as soon as the hook lets go there is their own face again.

Skirts hang by other rules there: the cloth goes along with the hips, and thighs are lifted no further than leaves it decent (`under_the_hem`). `nobodys_skirt_goes_up_in_here` runs every station with somebody in a skirt and measures.

## Adding to it

* **A way of taking a blow:** a row in `ROWS`, above the ones it should win over; a new bearing or a new `Hold` for the hands if there
  is none that will do. A new harm needs a line in `push` and in `mien`.
* **A gesture:** [emotion](emotion.md), *A new gesture*.
* **Anything that takes hold of something or stands on something:** the two arms need not be a pair, nor the legs. Ask `Shape::arm_at`,
  `Shape::leg_at` and `Animator::arm_len` with the side, and `has_arm` and `has_leg` whether there is one at all.
* **A stance:** a variant at the end of `Stance`; if it is not a way of standing or sitting, an arm in `special_pose`;
  its eye height in `Live::eye`, neck height in `Live::neck`, bulk in `life/stage.rs`. A test plays every act in every
  stance.
* **Something else that dangles** from the head: a line in `Chains::new` in `anim/chain.rs`. From the hips: [cloth](cloth.md).
* **Something fastened to the throat:** ask `Animator::below_chin` where it is. Under a bowed head it lies further down.

## Tests

`cargo test -p bloom_core anim::`. Then look: `tools/shot.sh out.png 1600x900 -- mode=strip set=walk` (or `run`,
`low`, `hurt`, `rest`, `air`, `down`, `joy`, `despair`, `rage`, `fear`, `gait`...), each line one gesture in nine moments.
