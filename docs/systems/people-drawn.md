# People, as they are drawn

**Code:** everything under `body/folk/`; what it is moved by, [animation](animation.md); what it is told, `PersonLook` in `body/build.rs`.
**Seen in the game:** anybody who was born, in the street, in a mirror, in F6. To look at them by the dozen without a window, the picture maker below.

## The idea

Whoever was born and whoever was made have nothing in common but the wardrobe. An [android](androids-drawn.md) is cast from a mould (`Shape::cast`); a person is **measured**. The genes say how wide the hips
are, how long the neck, how heavy the brow; `Measure` turns that, with age, flesh and strength, into a list of lengths; and everything else, the body, the clothes over it, the wounds in it, what a blow finds,
what lies on the ground when they fall, is laid over the same rings that come out of that list. So whatever fits one body fits them all, and there is no second table of anybody's size anywhere.

The figure is four heads high and built in blocks, after the pictures in `NPC_refs/`: a large square head, a short trunk, long straight legs. A curve is in the outline and never in the surface.

## How it works

`build::build` sends everybody who was born to `folk::build` in `body/folk/mod.rs`, which makes them from the inside out:

| Step | Where | What |
|---|---|---|
| measures | `body/folk/measure.rs` | five inherited cuts of a body (`HERS`, `HIS`), and one for everybody under eighteen |
| rings | `body/folk/rings.rs` | every part cut across, and which bones each ring follows (`J`) |
| the sheet | `body/folk/sheet.rs`, `body/folk/dye.rs` | where everything is painted, and how: weave, pattern, folds, and the years a thing has seen |
| skin | `body/folk/skin.rs` | the figure and its skin, and **the under-layer, which is painted into them and never comes off** |
| clothes | `body/folk/wear.rs`, out of the words in `body/folk/tailor.rs`, by the table in `body/folk/cut.rs` | trousers, skirts, shirts, coats, shoes, packs |
| what tells a people | `body/folk/trim.rs`, `body/folk/token.rs`, `body/folk/manner.rs` | thread, iron and glass on the cloth; earrings, paint and marks of a trade; how they do their hair |
| the head | `body/folk/locks.rs`, `body/folk/hats.rs`, `body/folk/mien.rs` | fifty-six ways of wearing hair, hats made to it, and the face |
| a drawn skin | `body/folk/suit.rs` | a player skin worn as it was drawn ([skins](creative-and-switches.md)), over a body of their own |
| what was done to them | `body/folk/gore.rs` | wounds, scars, holes in the cloth, blood, bandages, and both ends of a limb that is gone |

`body/folk/maker.rs` has the tools they are all made with, and `body/folk/strand.rs` what hangs and swings: a tail, a sash, a cape, an earring. How it swings is `anim/strand.rs`.

**The face** is painted whenever it changes, sixty-four texels each way: two eyes, and over each of them one bar that is lash, lid and brow at once. The bars stand off the face as well, on bones of their own
(`folk::lift`), and go where the painted ones go. Eyes look at what they look at, each of them. One that has been shot out is shut, sunk and dark for good; one that has been struck is swollen for a while.

**Nine peoples** (and three more: raiders, whoever was here before, and those who live out in the wood) are a `Custom`: a number in `Outfit::custom`. The same blouse is another blouse in Kurogane, because
`trims` puts other things on it and `shop` fastens it with other metal; and a garment that has been sold on keeps its maker (`Garment::by`).

**Quality.** A `Garment` has one from 1 (new) to 5 (in rags), and it goes down by one whenever the thing changes hands. `dye::Cloth` tells it as a story: faded, then dirty from the hem up, a stain, a mend in
another cloth, frayed, and a hole through which whatever is worn under it is seen.

**What runs in a family.** All measures, the face, the colours and the curl of the hair are genes ([bodies](bodies.md)): half of each parent, and now and then a letter that neither of them had. What is done with
the hair is seen at home and not in the blood: `HairStyle::after` gives a girl mostly her mother's way of wearing it and a boy his father's, and his beard for later, a little longer or shorter each time; what
that is called among their people is up to `body/folk/manner.rs`. Weight goes back to where it is in the family, a little every day, however well somebody eats (`Pheno::fat_set`).

**A limb that comes off** is made by the same hands as whoever it came off: `folk::piece` goes through all of the above once more and keeps only what followed the bones below the cut (`Maker::only`), so it
lies there in its own sleeve, with the wounds it had. How it flies, rolls and lies is `life/bits.rs`, by the boxes of `folk::limb`: [health and fighting](health-and-fighting.md).

## Those under eighteen

They have a body plan of their own, the same for girls and boys, straight from the shoulder to the hip; plain clothes (`Def::for_minors`); and no paint, no guise and none of what is on this page about hips.
`minors_use_the_neutral_plan` and `grown_women_have_the_bodies_they_were_given` in `body/shape.rs` say so. Keep it so.

## Adding to it

* **A measure that is inherited:** a locus ([bodies](bodies.md)), a field in `Measure`, what it moves in `Measure::of` (one thing, one way, enough to be seen), and a line in `a_gene_does_what_it_is_named_for`.
* **A garment:** the recipe in [EXTENDING](../EXTENDING.md). It is worn at once, looking plain. Then a line in `sewn` in `body/folk/cut.rs`: its collar, cuffs, how it fastens, what it is tied with.
* **Something that only one people puts on things:** a `Trim` at the end, drawn in `body/folk/trim.rs`, and its chance in `trims`. On hats and shoes: `on_hat`, `on_shoe`.
* **A way of wearing hair:** a line at the **end** of `STYLES` in `body/folk/locks.rs` (it is saved by its number), and who wears it in `style` in `body/folk/manner.rs`.
* **Something new that hangs:** `Maker::strand`. Sixteen links from the chest, sixteen from the hips, forty-four from the head, for everything together; whoever has no more left gets it stiff.
* **A people:** a `Custom` at the end, a `Shop`, its lines in `trims`, `hem`, `on_hat`, `on_shoe`, `token` and `manner`.

## Do not

* paint anything that has a thickness. It is a block, and stands off.
* take the under-layer off, or draw what is under it. There is nothing under it.
* measure anybody by eye. Ask `Shape` (`torso`, `leg`, `arm`, `eye`, `outlook`) or the `Stand` in `Shape::born`.
* change anything here for the sake of an android. Nothing here is about them, and what they are wearing is drawn by `body/build.rs`.

## Looking at them

```bash
cd rust
cargo run --profile quick -p bloom_core --example folk -- /tmp/peoples.ppm what=peoples
cargo run --profile quick -p bloom_core --example folk -- /tmp/tops.ppm what=wear slot=outertop only=yuki
```

`what` is `bodies`, `ages`, `hair`, `peoples`, `wear`, `ways` (standing, walking, crawling ..), `acts` or `marks`; `examples/folk.rs` says what else it can be told. In the game's own light:
`tools/shot.sh out.png -- mode=turn`, `crowd`, `ages`, `marks`.

## Tests

`cargo test -p bloom_core -- body::`: every gene does what it is named for; everything in the wardrobe can be made; every mark ends up on the limb it was made on; whoever is under eighteen is straight; and grown
women have the bodies they were given.
