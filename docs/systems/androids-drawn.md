# How androids are drawn

**Code:** `droid/form.rs` (putting one together out of whatever parts it has), `droid/kit.rs` and `droid/bench.rs` (the
bench: rods, drums, shells, stencils), `droid/shell.rs` (paint, and what years do to it), `droid/visage.rs` (faces, what
they share), `droid/wig.rs` (hair); one file for each class: `droid/nan.rs` (maid nandroids), `droid/fem.rs`,
`droid/basic.rs`, `droid/labor.rs`, `droid/misc.rs` and `droid/trade.rs` (service machines, two halves). The catalogue is
`droid/book.rs`. The gowns they are sent out in are `body/gown.rs`.
**Seen without the game:** `cargo run --profile quick -p bloom_core --example droids -- out.ppm class=nandroid model=clementine view=three grade=5,3,1`.

## The idea

A person is grown out of genes and drawn in one piece (`body::build`). An android is made of up to six, and every one of them
was drawn by the works it came from: so each part is drawn **by its own class, to its own size, on a skeleton whose joints are
where this particular set of parts puts them** (`Shape::joined`). A labour robot's arm on a nandroid is still the arm of a
labour robot; her other sleeve is still her sleeve.

What comes out is an ordinary `PersonMesh`, so everything that shows, moves, lights and wounds people goes on working.

* **`Mould`**: the outline of a body, drawn by hand from the feet up: rows of cross-sections, the heights of the joints, the
  size of the head. `DOLL` is what every made woman in the world is drawn over. `Build` changes a line of it here and there.
* **`Kit`**: the bench. It knows where the joints of *this* body are (`arm()`, `leg()`, `head()`), and draws solids in texels,
  each carried by a bone. Never draw at a fixed height: the part is also worn by bodies of other makes.
* **`Ink`**: whoever paints says what is there when it is new: a colour, a stuff, how far to the next seam. `Coat` does the rest.

## The look

The standard is the user's own pictures of nandroids. Blocky and refined, never smooth: `FACET` keeps every face of a casting
flat, and it is the outline and the paint that make the curve. She was measured against the picture row by row; whoever
changes `DOLL` should do that again. Shells and wigs are painted twice as fine as cloth (`shell::FINE`). Porcelain is
white or cream, and only nandroids are porcelain.

Polished metal shows what is round it: sky on whatever looks up, the ground on whatever looks down. `Kit::polish` settles which
face shows which, once, so that it holds in any light.

## Wear

`age` runs from 0 (grade five, unmarked) to 5 (broken). Square blots come first, small ones and larger ones over them, down to
one of four shades of what is under the glaze (`blot`, `BARE`); then crazing; from grade two there are holes, and one can see
in (`open`): the shell has a dark inside, and the frame is drawn behind it. At grade one there is hardly more than the frame:
a stack of discs for a spine, struts that hold nothing now, cables nobody has tied up. What life has done to it on top of
that (`Soil`, bullet holes, tape, a coat of somebody else's paint) is laid over all of it.

## Faces

Painted anew on the same 52 by 52 texels as a person's, from the same `FaceState`: so whatever makes a person frown makes a
porcelain brow come down, a pair of lamps narrow, or a line of text say that it is WORKING. A head that is switched off must
look as if nobody is in.

## Adding to it

* **A model:** a line at the END of its class's `MODELS` (saved worlds know them by their place), and whatever only it has:
  a mould, an `Art`, pieces in `part`, a face. Look at it from four sides, at every grade, loose, and with a stranger's arm on.
* **A wig:** a `Wig`, a list of `Lock`s along curves. `wigs_are_whole` holds them to their size.
* **A gown:** a `Front` painted in `body/paint.rs`, an `Extra` for the pieces in `body/gown.rs`, and a line at the end of the wardrobe.
  Clothes are cut to the body as it has been put together; nothing can be sewn for labour robots and service machines (`goes_on`).
* **Something every class could use:** `droid/bench.rs`.

## Tests

`cargo test -p bloom_core --lib -- droid:: body::gown`: everybody goes together, out of any two makes, at every grade, in clothes and
out of them, and stands on the ground; the catalogue is filled in and no two are alike; porcelain is porcelain.
