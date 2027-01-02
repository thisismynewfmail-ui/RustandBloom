# The realism mode

**Code:** everything under `body/real/`; the sculptor it asks, `rust/crates/bloom_sculpt/src/lib.rs`; what it is drawn with, `godot/shaders/person_real.gdshader` and the three beside it.
**Seen in the game:** Settings, *Picture*, the first line: *Realism*. Off unless somebody turns it on. Whoever stands on the title page changes at once, and everybody in a world that is running, the nearest first.

## The idea

It is the same game with the same people in it, drawn by somebody else. Who somebody is, what their genes have made of them, what they have on, how they wear their hair, what has been done to them and what they
are feeling is asked of the very things that [the blocks](people-drawn.md) are made from. They stand on the same bones, are moved by the same hands ([animation](animation.md)), their skirts hang in the same net
([cloth](cloth.md)) and their hair on the same strings, and a blow finds them where they are. All that is different is what hangs on those bones: a smooth figure of seven heads, in two tones, with a line round it.

So there is one switch, `real::set`, and two places where the ways part: `Shape::new` (how somebody is measured) and `build::build` (how somebody is made). As long as it is off nothing of this is asked anything.

So far it is people. Whoever was put together in a works, whoever comes out of a nest, weapons, and the world they all stand in are as they are in the other mode.

## How it works

| Step | Where | What |
|---|---|---|
| all of it | `body/real/mod.rs` | the switch, how finely somebody is made (`Grade`), and everything below in its order |
| measures | `body/real/frame.rs` | `Measure` of the blocks, held against somebody usual in both ways (`USUAL`): whoever is a tenth broader in the hips there is about that much broader here |
| the face | `body/real/visage.rs` | what is where in it, by the genes, and what goes on in it, by `FaceState` |
| hair | `body/real/comb.rs` | every way of wearing it in `STYLES`, as locks |
| clothes | `body/real/outfit.rs` | every `Garment`, as something that is cut and sewn |
| what tells a people | `body/real/signs.rs` | beads, pins, flowers, paint, by the same dice as in the other mode |
| what was done to them | `body/real/harm.rs` | wounds, scars, bandages, holes and blood, and both ends of a limb that is gone |

The sculptor (`rust/crates/bloom_sculpt/src/body.rs`, `rust/crates/bloom_sculpt/src/head.rs`, `rust/crates/bloom_sculpt/src/hair.rs`, and one file for every sort of thing that is worn) knows nothing of any
game. It is told everything in centimetres and hands back a mesh, a painted sheet and what of it swings.

**A face is not painted again when it changes.** What it is made of is told to the shader as a few numbers (`visage::drawn` once, `visage::moves` whenever it stirs), and the shader draws it, as sharp as the screen
is. **The line** round everybody is the mesh once more, a little larger and seen from inside; which way it goes from each corner is in the tangents (`conv::add_inked`). Light is the game's own, and nothing in here
changes it.

**How finely.** Somebody in blocks is made in two thousandths of a second. Here it takes twenty times that for whoever is at the other end of a street and two hundred times for whoever one looks in the face. So
`cast.rs` has an `Atelier` with hands of its own: whoever is nearest is made first, and everybody only as finely as they are seen (`finely`), and once more when they come closer. Whoever is wanted at once, for a
picture or for the title page, is made as `Grade::now` says.

**What somebody weighs, and how tall they are, is the same in both modes**, so nobody is carried, outrun or starved any differently for the way they are drawn.

## Those under eighteen

They have the body plan they have in the other mode: the same for girls and boys, straight from the shoulder to the hip, whatever their genes will make of it later. `a_child_has_the_body_of_a_child_here_too`
says so. And everybody has an under-layer that nothing takes off (`rust/crates/bloom_sculpt/src/skin.rs` paints it with the skin). Keep both so.

## Adding to it

* **A garment:** nothing, if it is made like others: it is cut by its `Def`. A cut of its own gets a line in `body/real/outfit.rs`, where `sewn` is translated.
* **A way of wearing hair:** a line in `body/real/comb.rs`, under the number it has in `STYLES`.
* **A measure:** it comes by itself, if it is one that `Measure` already has. Otherwise a field in the sculptor's `Build`, and what it is for somebody usual in `USUAL`.

## Do not

* decide anything about somebody in here. If the other mode does not know it, it is not true of them.
* ask `real::on` anywhere in the simulation. It goes by `Shape`, and that knows.
* leave a corner without a place. One root of a number below nought, and a spike goes through the whole street; the first check below looks for that.

## Tests

* `cargo run --profile quick -p bloom_core --example real` dresses a woman, a man and a child in every garment there is, and some of each of the nine peoples, and says what is odd about them. `real 0 kimono geta`:
  only these. `real cost`: what somebody takes to make, in each grade. `real who salt 6 m 34 0.5`: what somebody in the studio has on.
* `cargo test -p bloom_sculpt`, and `real` in the tests of the core: whoever is as usual is as they were drawn; each gene does here what it does there; an outline hangs together.
* The studio takes `real=1` with any of its pages ([people, as they are drawn](people-drawn.md)), and the game `realism`.
