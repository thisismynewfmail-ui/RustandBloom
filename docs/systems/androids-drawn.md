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

## Who draws what

A hundred models are more than anybody can keep in one file. Each trade has its catalogue, its bench, and then its drawings in lots:

| the trade | catalogue | what all of them are drawn with | faces and hair | the drawings, in the order of the catalogue |
| --- | --- | --- | --- | --- |
| nandroids | `droid/nan.rs` | the same file: `DOLL`, the wigs, the porcelain | the same file | the same file, and the gowns in `body/gown.rs` |
| fembots | `droid/fem.rs` | `droid/fem_brush.rs`: brushes, and pieces that more than one of them wears | `droid/fem_face.rs` (the plate and what is painted on it), `droid/fem_look.rs` (twenty faces), `droid/fem_wig.rs` | `droid/fem_art.rs` the first ten, `droid/fem_work.rs` the rest |
| basic humanoids | `droid/basic.rs` | `droid/basic_kit.rs` | `droid/basic_face.rs`: a cursor, a dial, a price, a row of slats | `droid/basic_art.rs`, `droid/basic_more.rs`, `droid/basic_rest.rs` |
| labour robots | `droid/labor.rs` | `droid/yard.rs`: plate, rams, chain, cages, tread | with the drawings | `droid/gang.rs`, `droid/relief.rs`, `droid/nights.rs` |
| service machines | `droid/misc.rs`, `droid/trade.rs` | the same two | with the drawings | `droid/rovers.rs` (wheels), `droid/crawlers.rs` (scrap, pipes, a lamp that goes about), `droid/paws.rs` (four legs), `droid/trade_street.rs`, `droid/trade_hall.rs`, `droid/trade_night.rs` |

**Those who work in the scrap works** are of no trade that sells anything: three makes (`droid/knackers.rs`), of which the trunk and the head are the works' own and the limbs whoever's they were, whole, in their own colours, with
what it took to make them fit. They stand in the lists of the labour robots and the basic humanoids, and none of them is ever seen in a street (`book::sold`).

**Somebody who is not in one piece.** `droid/pressed.rs` draws whoever has been between two walls: the same parts and the same clothes, folded, pushed in upon one another and driven into the mould, with their own face where it has got to.
`droid/pieces.rs` has a head in the pieces that it is put together from, a skull, two eyes, the shell, the face, the hair in bunches, for [the machine that makes a second one](machines-with-heads.md).

## Adding to it

* **A model:** a line at the END of its class's `MODELS` (saved worlds know them by their place), and whatever only it has:
  a mould, an `Art`, pieces in `part`, a face. Look at it from four sides, at every grade, loose, and with a stranger's arm on.
* **A wig:** a `Wig`, a list of `Lock`s along curves. `wigs_are_whole` holds them to their size.
* **A gown:** a `Front` painted in `body/paint.rs`, an `Extra` for the pieces in `body/gown.rs`, and a line at the end of the wardrobe.
  Clothes are cut to the body as it has been put together; nothing can be sewn for labour robots and service machines (`goes_on`). A hat is made for the head it is to go on, and a wig lies flat under it (`press`). Whatever is added to the wardrobe is tried on every sort of them that
  wears anything, whole and in part, by `everything_there_is_to_wear`.
* **Something every class could use:** `droid/bench.rs`.

## Tests

`cargo test -p bloom_core --lib -- droid:: body::gown`: everybody goes together, out of any two makes, at every grade, in clothes and
out of them, and stands on the ground; the catalogue is filled in and no two are alike; porcelain is porcelain.
