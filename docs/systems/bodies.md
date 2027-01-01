# Genes, bodies, faces and clothes

**Code:** `genome.rs`; `body/shape.rs` (the outline everything else goes by), `body/skeleton.rs`, `body/mesh.rs`, `body/folk/mod.rs` and what is beside it
([people, as they are drawn](people-drawn.md)), `body/face.rs` (what a face can do), `body/hair.rs`, `body/wardrobe.rs`, `body/drape.rs` (the cut of what hangs from the hips: [cloth](cloth.md)),
`body/guise.rs` (player skins), `body/mod.rs`, `color.rs`. For whoever was made: `body/build.rs`, `body/paint.rs`, `body/tone.rs`, and `body/gown.rs` (uniforms that are more than one piece).
**Seen in the game:** any mirror, F2, F6. In the studio: `tools/shot.sh out.png -- mode=turn`, `crowd`, `ages`, `marks`.

## From genes to somebody

`Genome` is two sets of alleles over a table of loci (`loci!`). `Genome::cross` makes a child by real meiosis;
`Pheno::of` reads off height, build, colouring, features, temperament, constitution and blood group. `Measure::of` turns
that, age, fat and muscle into lengths, and `Shape::new` those into cross-sections for every part: which is what moves, hits, clothes and
lays down everybody. `build::build` draws them. It runs on a worker thread and is made again whenever `look_key` changes.

A face, a body and what they like to wear are three sorts of genes. The oldest loci are as they were, letter for letter, so whoever is in an old world has the parents they had; the ones that came with these
bodies (the cut of a body, thighs, a neck, the shape and set of the eyes, freckles, ears ..) are in `LATER`, and for a genome written down before there were any of them they are read out of the ones it has.

A wound lies where it was made (`Wound`, `Mark`) in a layout that is older than these bodies; `place` in `body/folk/gore.rs` finds it again on them, and on everything that was worn there. It goes from fresh to healed;
a scar is as large as the wound was (`Wound::worst`). What it went through on the way in keeps a hole of its own (`Garment::torn`): it is
there when somebody else wears the coat, and a new coat has none. Look at them with
`tools/shot.sh out.png 1600x700 -- mode=marks how=shock,gun`: on the day, a week later and healed; `bare=1` for the skin under the clothes. What
the body does about a blow is in [animation](animation.md#being-struck).

Everybody has an under-layer, `InnerTop` and `InnerBottom`. It comes off like anything else: `Slot::InnerTop` and
`Slot::InnerBottom` are ordinary slots to every command, tool and take-off, and what is seen is what is on. Those under
eighteen have a body plan of their own, and are built the same way as everybody else.

## Adding to it

* **A gene:** a row in the `loci!` table in `genome.rs`, and where `Pheno::of` reads it. Genomes are saved as strings of
  alleles by position: add at the end of a chromosome's list, and to `LATER`.
* **A measure, a way of wearing hair, a people:** [people, as they are drawn](people-drawn.md).
* **A garment:** the recipe in [EXTENDING](../EXTENDING.md). If it hangs from the hips, [cloth](cloth.md) as well.
* **A hat:** a `Form`, and it is drawn twice: in `hat` in `body/folk/hats.rs` for whoever was born, whose hair is made to it (`HeadRoom`), and in `hat_mesh` in `body/build.rs` for whoever was
  made: how far down it presses a wig flat is a line in `press` in `droid/wig.rs`. There a swatch is eight texels square and has another colour beside it: whatever is larger than that is drawn with
  `tiled`, and not with `slab`. Look at `mode=hats` in the studio (`cut=0` to `4` for ways of wearing hair).
* **Something the face can do:** a number in `FaceState`, painted in `paint` in `body/folk/mien.rs`, set in `anim/expr.rs`.
* **Skins:** any 64x64 player skin works, slim or classic. They are for grown people only, and the under-layer stays.

## The look

The standard is the user's own references in `NPC_refs/`. `PersonLook::reference` is somebody to judge every change against. Blocky and gentle, not squat; arms end at the hip.

## Tests

`cargo test -p bloom_core -- body:: genome`.
