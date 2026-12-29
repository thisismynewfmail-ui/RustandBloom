# What a picture costs

**Code:** `world/sight.rs` (what can be seen from where), `world/mesh.rs`, `world/far.rs`; `crew.rs` (threads that keep out of
the way); in the bridge `bloom_godot/src/terrain.rs`, `bloom_godot/src/laps.rs` (the clock), `bloom_godot/src/cast.rs` and
`bloom_godot/src/flock.rs` (who is worth drawing), `bloom_godot/src/works_many.rs` (many of a kind, drawn as one); `godot/scripts/smooth.gd` (*Keep it smooth*), `godot/scripts/bench.gd`
(the measuring), `godot/scripts/prefs.gd` (what is asked for to begin with).
**Seen in the game:** Settings, *Picture*; F7.

## The idea

A picture is due sixty times a second, which leaves sixteen milliseconds for it, and most machines are not good ones. There are two
ways to be fast: to do things quickly, and not to do them. Nearly everything here is of the second kind. What cannot be seen is not
drawn, what is far off is drawn as something simpler, what is not moving is not told anything, and whatever takes long is done
beforehand, by somebody else.

## How it works

**The ground** is kept in sections of 32 metres. Each has up to six meshes (`SectionMesh`): `solid`, `cut` (whatever is not a whole
block), `blend` (glass and water), `plant` and `small` (grass and odds and ends, which stop being drawn at `GRASS` and `SMALL`
metres), and `hull`: only the faces a light can stand before, joined into large ones, whatever they are painted with (with `fence`,
for what has holes in it). Shadows are cast by the hull and by nothing else, so a street casts its shadow for a tenth of what it takes
to draw it. With the roofs off the hull is put away, and what is drawn casts them itself.

* Faces that lie in one plane, show the same picture and stand in the same light are one face. From some way off (`FARTHER`,
  and back again at `NEARER`) a section is made with `Look::Far`, where the light may differ a little and still be the same.
* Nothing is worked out before it is known what it is to be worked out from. New ground comes with every lamp in it burning; first somebody
  goes round and puts out what is not wanted (`mind_lamps` in `life/lamps.rs`, `FRESH` columns in every step), and only then is it lit, once
  (`light_up` in `bloom_godot/src/terrain.rs`; after `PATIENCE` it does not wait any longer). The other way about every column of a city was
  lit four times and built three times over, and whoever arrived there stood in it for ten seconds before it was whole.
* What nobody can see from there is not made either: grass, cups and the furniture in the houses (`Look::Bare`), a third of all the
  bytes in the middle of a city. Through a glass one does see that far: then it is made, but only for where one is looking (`glass`,
  `furnish` in `bloom_godot/src/terrain.rs`), and with the roofs off for everything that is not too far away. `cargo run -p bloom_core
  --example weigh -- 5 0 capital 8` puts a town on the scales, by what it is and how far off (`ALL=1`: as if nothing were left out;
  `THINGS=1`: which things have the most faces).
* `Ways::of` works out for every section which of its sides are joined through air. `seen` goes out from the viewer through those,
  never back, and what it does not come to is not drawn: whatever lies under the ground, inside houses, or behind the hill. With
  the roofs off (`see_all`) all of it is.
* Meshes are not nodes. They go to the engine's `RenderingServer` in the bytes the card wants (`Packed`; `layout` asks the
  engine how it packs them, and checks, so another version of it cannot make a mess), and are taken back when they go.
* Beyond the near distance the land is one surface with its large flat parts in one piece (`world/far.rs`).

**The light** is worked out once for each corner in `light_on`, not for each dot on the screen; the picture is looked up once, or a
few times on a floor that runs away from the eye (`pick`). There is one shadow map, and clouds do not cast into it: their shade is a
picture of the sky from above that is drawn a few rows a frame (`cloud_shade`).

**People and animals** are drawn if one could see them: not behind one's back, not where they would be smaller than a dot, and not
behind a wall. (`Cast::show` and `Flocks::show` look for them along a few lines, ten times a second.) Whoever stands behind a wall
goes about their business all the same, and is only not animated. Faces are painted again when their look changes, and no oftener
than one could tell from where one stands.

**A scrap works** has some thirty-five machines in it, a hundred and seventy ways with something on them, forty people on the rail, a wall of heads and a stack of cubes, and
costs what can be seen of it. A machine of which nothing is to be seen (one looks for its corners a few times a second, and believes the second time that there is nothing)
goes on in its own time, and nobody works out where its arms are. All machines are drawn from **one sheet of numbers**, a line to each part, and only those pages of it go to the
card on which something has changed. Many of a kind are one model: all ways of a floor with everything on them that is alike, and from a dozen metres off a dozen heads, bodies, arms or cubes
(`bloom_godot/src/works_many.rs`, put together on a thread; whoever comes near has a doll of their own again in the same picture). Nothing that flies is touched again after
it has set out: the card works out the rest. And what has gone to the card is not kept a second time beside it; that was seven hundred megabytes.

**Every machine is in its own model three times** (`bloom_mill/src/coarse.rs`, `bloom_godot/src/mill.rs`): as it is, without what is finer than six centimetres, and without what is finer than thirteen. The engine
takes the coarser one where such a grain is hardly more than a dot of the picture. That is no node more and no call more, and the same holds for ways, lamps, growth, crowds and shadows. The outermost faces
of every piece stay where they are, or rails and chains would vanish.

**In a great hall** ([the great works](great-works.md)) a hundred machines are in the picture at once. The ten that count most are worked out in every picture, fourteen in every other, the rest in every sixth, and never more
than fourteen in one. Whatever goes all through the hall stands in one light, a place every four metres, and has none of its own. All pages of the sheet are laid out when one comes near, and three hands
put the machines together.

**The thread that draws waits for nobody.** The simulation has the stage to itself for a while, twenty times a second. What is
asked for over and over uses `BloomWorld::glance`, which takes what it last heard if the stage is busy. The plans of houses come
from `Land::at_hand`, sounds from `BloomArt.noise`: each of them says *not yet* and has it made on another thread.
Threads that make things (`crew::humble`) stand back whenever the one that draws wants the processor.

**Keep it smooth.** `godot/scripts/smooth.gd` looks at how long pictures take, a second and a half at a time. If they come too slowly twice
running it takes away what is missed least: `CARD` is the order when the graphics card is behind, `HEAD` when the processor is.
(The first of those is only felt in one of the great halls of the works: what is far off in there moves in larger steps, and fewer of whoever hangs near have a doll of their own, `great::Sight::EASY`.)
When there has been room for a while the last thing comes back, and if that was too much, it is not tried again for a long time.
What the player has chosen in the settings is the most there is, and nothing is written into it. The overseer's view is a picture of its
own: what has to go from that one comes back to the street with whoever plays. Any other page over the picture puts all this off. Where there are to be fewer dots than
the screen has (`Game.prefer`), they are drawn out along their edges (FSR), and at a half simply twice as large: never blurred.

## Measuring

```bash
godot --headless --path godot -- play bench=8 seed=5 culture=0
```

stands, looks round, walks and flies, eight seconds of each, and says how long pictures took (half of them, 95 and 99 in a hundred,
the longest), what the time went on, and what the simulation was busy with. With `--fixed-fps 60` before the two dashes nothing is
waited for, and a picture takes as long as the work in it. With `only=fly hitch=15` it says of every picture that took more than
fifteen milliseconds where they went. With a screen it also says how much the card was given, and with `split` which things that was
for: one sort after another is left out.

| In a village at noon, as the game is set when it comes | before all this | now |
|---|---|---|
| the thread that draws, standing | 2.9 ms | 1.5 ms |
| the same, looking round | 4.2 ms | 1.6 ms |
| one picture in a hundred takes longer than | 7 to 9 ms | 3 to 4 ms |
| the longest in walking about | 17 to 46 ms | 6 ms |
| triangles, shadows and all | 3.0 million | 1.0 million |
| things to draw | 1200 | 750, of which 320 are the interface |
| a picture, drawn by a processor in place of a card | 1370 ms | 310 ms |

(On four threads of a server, without a graphics card. What counts is how the two columns compare.)

**In a scrap works** `tour descent cost=1` goes down through all of it on foot and says floor by floor what it has taken, and which picture took longest and over what
(the head of `godot/scripts/studio_descent.gd`). In the municipal house, full of people, the works itself took 3.8 to 5.7 ms of a picture in walking and 4.1 to 4.8 ms in standing on the gallery, the longest 9 to 11 ms, with a
library that was only half optimised (`--profile quick`); the machines are some 1.7 times as fast in a finished one, and how fast all of it is in that has not been measured yet. The fronts, what has grown there and the lamps are
0.04, 0.18 and 0.25 ms of it. The people in it come on top, as people do everywhere, and here there are more of them in sight than in any street. Compare such numbers only with `tune=laps.own:1`, which counts what the
thread itself has worked and not how long it was kept waiting. For the simulation twenty works cost next to nothing: a test holds them to half a millisecond a picture (`twenty_works_cost_next_to_nothing`).

**Memory.** A world takes about 1.3 GB, and the next one no more than that: `drill=keep again=3` puts it away and opens it three times
more, says how much there is in use each time, and of how many worlds something is still there (`BloomWorld.leftovers`: three noughts).
`crew::sweep` gives back what the last one had.

`cargo run --release -p bloom_core --example weigh -- 5 0 village` counts the faces of a town, sort by sort, without drawing it.

## Adding to it

* **Something of which there are many:** one `MultiMesh` for all of them, `visible_instance_count` for as many as there are, and
  whoever cannot be seen left out before it is told where they are.
* **Something that is asked for every frame, or every second:** `glance`, and what one knew before if there is nothing (or, in a
  script, `BloomWorld.at_rest` first).
* **Something that takes longer than a millisecond:** on another thread (`crew::run`), and the asking says *not yet*.
* **A chore on the drawing thread:** put `laps::lap("what it is", ..)` round it, or `BloomWorld.took` in a script, and it is on the
  list of the measuring.
* **A number of one's own in the shaders:** ask first whether the corner can carry it. A corner is worked out some thousand times a
  picture, a dot some million times.

## Do not

* make a node for each piece of the ground. Four thousand of them were a third of what the drawing thread did.
* give a material `discard`, or move its corners, if it is not needed: then the card cannot tell beforehand what lies in front.
* send the engine what has not changed. Each parameter of a shader is a letter to another thread (`Told` in `bloom_godot/src/sky.rs` keeps count).
* lock the stage in anything that runs by itself. It takes thirty milliseconds when a town wakes up.
