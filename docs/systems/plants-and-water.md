# Plants and water

**Code:** `life/plant.rs`, `life/water.rs`; how plants look, `world/flora.rs`, `world/props.rs`.

**Crops** ripen from what is in the ground and the season. **Saplings** become trees like the ones they came from, and
cross with whatever flowered near them (`Kin`: form, leaf and vigour in one number). **Flowers** have a genome of their
own; everything the eye can see of one fits in a number (`encode`), so a plant, a packet of seed and a picture agree.
Every new cross is a `Strain`, entered in the world's register under whoever first raised it. In creative mode one can also have them
out of a catalogue: `to_order` works out genes for a colour, a build and petals (`colours`, `BUILDS`, `PETALS`), and always the same ones for the same
three numbers. Whatever is had from there breeds true.

**Water** that was there when the world was made is a spring and never fails. What runs from it falls first, spreads
second and thins as it goes. Only water beside something that has changed is thought about (`wake_water`). Floodgates and
levers move it (`work_gate`, `pull_lever`).

**Kelp, seagrass and coral** are water with something growing in it (`sea_grown` in `world/block.rs`). They leave water behind, and go back
into water and nowhere else.

## Adding to it

* **A crop:** a `Crop` block with eight stages, its seed in `things!`, and how fast it grows in `grow_things`.
* **A visible trait of a flower:** a gene, bits in `encode` (there are some to spare at the top) and its shape in
  `world/props.rs`. Old seed packets keep their number, so nothing already there may move. If one is to ask for it, a word in `PETALS`, and what
  that means for the genes in `to_order`.
* **Something worked by water:** ask `store` for the water beside it when it `changed`.

## Tests

`cargo test -p bloom_core -- life::plant life::water`.
