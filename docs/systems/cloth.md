# Skirts, robes and capes

**Code:** the cut, `body/drape.rs`; how it hangs and moves, `anim/cloth.rs`; the cloth one sees, `skirt`, `cape` and `patch` in
`body/build.rs`, and on whoever was born `skirt` in `body/folk/tailor.rs`. `Animator::update` in `anim/mod.rs` moves it, last of all but the hair.
**Seen in the game:** on anybody in a skirt. In the studio: `mode=dresses`.

## The idea

A skirt is not a few strips that swing. It is one piece of cloth, closed all the way round, with **both** legs inside it. So
whatever hangs from the hips is one net of knots, `COLS` round and `ROWS` down, sewn to the hips along its upper edge. However
many such garments somebody has on (a dress, the skirts of a coat, an apron, a cape), they share that net, and what is worn
over something stays over it.

## How it works

`Drape::of` looks at what can be seen of somebody's clothes and says how long, how full and how stiff the net is. The knots
are bones like any other (`B::knot`), and the meshes in `body/build.rs` are tied to them by where they lie (`Drape::at`,
`Drape::carry`).

Every frame, `Cloth::step`:

1. **`guide`** says where the cloth would lie if it had only its cut to go by: straight down from the seam; over a lap or in
   bed, along thigh and shin as far as its length goes.
2. Every knot falls, and is carried along by most of what the hips do (`WITH`). Air slows it as measured against the *body*,
   so walking does not blow a skirt out behind.
3. **`sew`** keeps neighbours at their distance, and keeps some of the cut, more in felt than in silk.
4. **`hold_out`** takes each piece of the ring, from one knot to the next, and moves it outside both legs. Not the knots: the
   *line between them*, as it will be drawn. **`bridge`** keeps what hangs in front of the legs in front of the gap as well.
5. **`off_hips`** and **`rest_on`**: the belly, the seat, the floor. What somebody sits or lies on is held flat under them. The hips of whoever was born have corners, and
   **`round_corners`** does for those what `hold_out` does for the legs.

A tight skirt shortens the step (`Drape::stride`). What a skirt hides (`Drape::hides`) is made a little slimmer than it is
(`Ctx::under`, `Maker::slim`), so that there is room for the cloth.

It costs about 0.1 to 0.15 ms a person in a build that has not been optimised. Whoever is far away or behind the player is
animated less often, and their clothes with them.

**Long steps.** At ten frames a second somebody who runs is half a metre further on in the next one. Were the body there from
the first moment, everything that hangs from it would be thrown up. A skirt is therefore carried along by most of what the
hips have done (`WITH`), and what swings by itself (an apron, a ponytail, the ends of a sash: `Chains::step` in
`anim/chain.rs`) is worked out in short steps through which limbs and shoulders *move*, from where they were to where they
are. Of a step longer than a tenth of a second, both simply come along for the rest of the way.

## Adding to it

**A garment that hangs.** In its line in `defs!` in `body/wardrobe.rs`, `skirt` in its cut is the length, in rows of a leg (25 is
to the ankle), and `flare` how full it is. Nothing else needs to be said. Then look at it walking, running, sitting and
crawling (below).

**Something that lies on a skirt** (a pocket, a sash, a tail): `patch` in `body/build.rs`. It rides on the net. Do not give it a
chain of its own: it would swing through what it lies on.

**A cloth that falls differently.** `Fabric::body` in `body/wardrobe.rs`: 0 is silk, 1 is felt.

## Do not

* push single knots out of the legs. The cloth between two of them would still go through; that is how it was, and a thigh came
  out at every step.
* give it more room to be on the safe side. It looks like a bell, and moves like one.
* add another round of pushing-out at the end. It undoes `sew`, and the cloth trembles.
* measure clipping between knots and legs. `nothing_shows_through` measures what is *seen*: rays outward from the skin.

## Tests

`cargo test -p bloom_core cloth`:

* `over_the_legs_and_never_through`, `it_hangs`, `it_has_weight`;
* `long_steps_do_not_lift_it`, and `long_steps_do_not_lift_what_swings` for aprons, tails and sashes: at two frames a second
  they hang as they do at sixty;
* `nothing_shows_through`: ten outfits in seven ways of moving, with their real meshes. Less than 2.5 % of the skin that
  a skirt covers may show. Nearly everywhere it is 0.00 %; the worst is a short pleated skirt at a run, 1.7 %;
* `a_ballroom_is_cheap`.

```bash
tools/shot.sh out.png 1600x900 -- mode=dresses how=walk          # or stand, run, sit, low, lively
tools/shot.sh out.png 1600x900 -- mode=dresses how=run pick=3    # one of them, through a stride
```
