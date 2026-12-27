# Animation

**Code:** `anim/mod.rs` (the animator), `anim/clip.rs` (gestures), `anim/affect.rs` (posture and gait from
feeling), `anim/ik.rs` (limbs and springs), `anim/chain.rs` (hair), `anim/cloth.rs` ([skirts](cloth.md)),
`anim/links.rs` (iron chain), `anim/expr.rs` (faces). On screen: `bloom_godot/src/rig.rs`, `bloom_godot/src/cast.rs`.

## The idea

There are no recorded animations. Each frame `Animator::update` is told what somebody is *doing* (`Drive`: where they
are, how fast, their stance, their act, what they look at and work on, how they feel, where they are hurt) and works out
a pose:

1. feet are planted on real ground and stay there until they have to step (`Ground` gives the height anywhere);
2. the pelvis rides between them; the spine balances, breathes, leans into turns and slopes;
3. the act pulls hands and spine toward its targets, weighted in and out;
4. [feeling](emotion.md) bends all of it;
5. blows are springs on each bone (`hit`), a hand goes to the wound (`clutch`), wounded limbs are favoured;
6. eyes go first, then the head, then the shoulders;
7. hair swings after, and [skirts, robes and capes](cloth.md) last of all.

The core moves people twenty times a second; the screen interpolates and animates every frame, with fewer joints for
those far away.

## Adding to it

* **A gesture:** [emotion](emotion.md), *A new gesture*.
* **A stance:** a variant at the end of `Stance`; if it is not a way of standing or sitting, an arm in `special_pose`;
  its eye height in `Live::eye`, neck height in `Live::neck`, bulk in `life/stage.rs`. A test plays every act in every
  stance.
* **Something else that dangles** from the head: a line in `Chains::new` in `anim/chain.rs`. From the hips: [cloth](cloth.md).
* **Something fastened to the throat:** ask `Animator::below_chin` where it is. Under a bowed head it lies further down.

## Tests

`cargo test -p bloom_core anim::`. Then look: `tools/shot.sh out.png 1600x900 -- mode=strip set=walk` (or `run`,
`low`, `hurt`, `rest`, `air`, `down`, `joy`, `despair`, `rage`, `fear`, `gait`...), each line one gesture in nine moments.
