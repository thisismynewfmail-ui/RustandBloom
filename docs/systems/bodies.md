# Genes, bodies, faces and clothes

**Code:** `genome.rs`; `body/shape.rs` (proportions), `body/skeleton.rs`, `body/mesh.rs`, `body/build.rs` (putting it
together), `body/paint.rs` and `body/tone.rs` (skin and cloth), `body/face.rs`, `body/hair.rs`, `body/wardrobe.rs`,
`body/drape.rs` (the cut of what hangs from the hips: [cloth](cloth.md)), `body/gown.rs` (uniforms that are more than one piece),
`body/guise.rs` (player skins), `body/mod.rs`, `color.rs`.
**Seen in the game:** any mirror, F2, F6. In the studio: `tools/shot.sh out.png -- mode=turn`, `crowd`, `ages`, `marks`.

## From genes to somebody

`Genome` is two sets of alleles over a table of loci (`loci!`). `Genome::cross` makes a child by real meiosis;
`Pheno::of` reads off height, build, colouring, features, temperament, constitution and blood group. `Shape::new` turns
that, age, fat and muscle into cross-sections for every part. `build::build` lofts the mesh, paints the atlas and the
face, grows the hair and cuts the clothes to fit. It runs on a worker thread and is made again whenever `look_key`
changes.

Skin, shirt and coat share one layout on the atlas, so a wound lands on all of them in the same place. On the skin it is painted
by `mark` in `body/build.rs` (on the front of the head by `on_face`), from fresh to healed; a scar is as large as the wound was
(`Wound::worst`) and lies where the wound lay. What it went through on the way in keeps a hole of its own (`Garment::torn`): it is
there when somebody else wears the coat, and a new coat has none. Look at them with
`tools/shot.sh out.png 1600x700 -- mode=marks how=shock,gun`: on the day, a week later and healed; `bare=1` for the skin under the clothes. What
the body does about a blow is in [animation](animation.md#being-struck).

Everybody has an under-layer, `InnerTop` and `InnerBottom`. No slot, tool, skin or command takes it off, and those under
eighteen have a body plan of their own.

## Adding to it

* **A gene:** a row in the `loci!` table in `genome.rs`, and where `Pheno::of` reads it. Genomes are saved as strings of
  alleles by position: add at the end of a chromosome's list.
* **A hair style:** a `Fringe`, `Back` or `Beard`, drawn in `build` in `body/hair.rs` as slabs.
* **A garment:** the recipe in [EXTENDING](../EXTENDING.md). If it hangs from the hips, [cloth](cloth.md) as well.
* **A hat:** a `Form` drawn in `hat_mesh` in `body/build.rs`, and its line in `hidden` in `body/hair.rs`: how
  far down it hides the fringe, where hair shows round the sides, and whether hair must lie flat
  under it. Leave that out and there will be a bald strip, or hair growing through felt. Look at
  `mode=hats` in the studio (`cut=0` to `4` for ways of wearing hair). A swatch is eight texels square and has another colour
  beside it: whatever is larger than that is drawn with `tiled`, and not with `slab`. Androids wear it too: how far down it presses a wig flat is a line in `press` in `droid/wig.rs`.
* **Something the face can do:** a number in `FaceState`, painted in `paint`, set in `anim/expr.rs`.
* **Skins:** any 64x64 player skin works, slim or classic. They are for grown people only, and the under-layer stays.

## The look

The standard is the user's own references in `NPC_refs/`. `body/build.rs` has a test and a `reference` person to
judge every change against. Blocky and gentle, not squat; arms end at the hip.

## Tests

`cargo test -p bloom_core -- body:: genome`.
