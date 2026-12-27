# Feelings, and the body that shows them

**Code:** `mood.rs` (twelve feelings), `life/passion.rs` (what gets out), `anim/affect.rs` (how
they stand and walk), `anim/clip.rs` (gestures), `anim/expr.rs` and `body/face.rs` (faces).

## Three layers, all at once

1. **Mood and heat.** `Person::mood` is how they are in general and lasts for hours; `Live::heat`
   is this moment and burns off in seconds. `passion::felt` puts the two together. `live.feel(name,
   amount)` is how anything in the world makes somebody feel something now.
2. **Posture and gait** (`affect::of`). Always on, for everybody. The mixture of feelings bends the
   spine, lifts or drops the head, squares or folds the shoulders, brings the arms in, widens the
   stance, adds a tremor, a bounce, a drag of the feet. `affect::gait` changes the stride: anger
   walks fast and heavy, grief hardly lifts its feet. Faces come from the same mixture.
3. **Outbursts** (`SHOWS`). When a feeling is stronger than whoever is having it, a few seconds of
   the day belong to it: a leap, a twirl, stamping, tearing the hair, wiping the eyes, a wail on the
   knees, both hands and knees on the ground. How strong it has to be depends on temperament, age,
   who is looking, and the ways of their people (`manners`). Sobs, laughter and gasps are heard.
   Others see it: some come over and put a hand on a shoulder (`moved_by`).

Everything is computed each frame from joints and springs. There are no recorded clips; a "clip" is
a handful of targets for hands, spine and feet that the solver chases, over whatever the legs are
doing.

## Adding to it

**A new gesture**
1. A line in the `clips!` table in `anim/clip.rs`: length, looped or once, whether the feet stay
   put, then spine and head keys, right hand, left hand, and feet if they move. Hands aim at anchors
   on the body (`Sh` shoulder, `Hip`, `Chin`, `Eyes`, `Tgt` whatever they are working on), so it fits a
   child and a giant alike. Write it for the right hand: whoever has only a left one does it with that.
2. Look at it: add it to `STRIPS` in `godot/scripts/studio.gd` and run
   `tools/shot.sh out.png 1600x900 -- mode=strip set=yours`.

**A new way of showing a feeling:** a line in `SHOWS`: which feeling, how strongly, the act, the
stance, how long, whether it is done for an audience, how loudly something is said, and whether it
can be done sitting down. A test checks that every feeling has a mild and a strong way out.

**A new feeling:** add its name to the `mood!` list in `mood.rs`, **at the end**. Then: a posture in
`affect::of`, a face in `anim/expr.rs`, lines for `Topic::Burst` in `life/talk.rs`, and `SHOWS`. The
F2 and F6 pages pick it up by themselves.

## Tests

`cargo test -p bloom_core -- anim:: life::passion`: every act solves in every stance without a joint
bending the wrong way; feet do not slide; there is a way out for every feeling.
