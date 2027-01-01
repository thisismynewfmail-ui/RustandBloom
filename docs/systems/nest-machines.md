# Nest machines

**Code:** `rust/crates/bloom_mill/src/nest/`: `bloom_mill/src/nest/forms.rs` (the two lists), `bloom_mill/src/nest/score.rs` (what somebody goes through in each machine, from one moment to the
next), `bloom_mill/src/nest/benches.rs` (the machines), `bloom_mill/src/nest/shells.rs` (what has closed round somebody), `bloom_mill/src/nest/places.rs` (where they are then), `bloom_mill/src/nest/gear.rs`, `bloom_mill/src/nest/carriers.rs` (rail,
racks, bearers, the crane), `bloom_mill/src/nest/flesh.rs`, `bloom_mill/src/nest/stuff.rs` (what it is all made of), `bloom_mill/src/nest/figure.rs` (somebody from afar), `bloom_mill/src/nest/craft.rs`. What one sees,
`rust/crates/bloom_godot/src/nest_show.rs` (and the one thing there that comes out of Blender, `tools/blender/nest.py`: the effigy over the altar, whose joints are moved in `looks_down`); what hangs and swings, `rust/crates/bloom_godot/src/cords.rs`; what one hears,
`rust/crates/bloom_core/src/sound/nest.rs` and `godot/scripts/nest_noise.gd`; the page of a desk, `godot/scripts/ui/nest_desk.gd`.

## The two lists

`Form` is what somebody can be made into, `Works` is what makes it. A form has places (`Plan::seats`), a use, and a way out.

| Form | Made by | What for |
|---|---|---|
| brick (`Cubed`) | Square | folded, closed into a warm block with only the face free, and built into a wall: heat |
| ball (`Balled`) | Turn | the same, round; something turns on her, or they play with her |
| leaf (`Leaved`) | Roll | a door that knows everybody by their hands; she can be asked |
| pillar (`Posted`) | Set | holds up a balcony, and feels every step on the floor |
| lamp (`Lamped`) | Glass | it is light wherever she looks |
| voice (`Voiced`) | Crown | one of the choir that counts |
| `Tapped` | Tap | stones grow on what goes round through her, and drop on the belt |
| `Reeded` | Fit | breathes for the bellows |
| `Spun` | Thread | turns the wheel that cord comes from |
| `Helmed` | Helm | goes where the helmet goes, and carries what it wants carried (`life/nest/toil.rs`, `carriers::armful`) |
| `Hearted` | | there is one, and everything goes by hers |
| `Shown` | | on a [display stand](display-stand.md), to be looked at |
| `Jarred` | Vat | is being put right |
| `Caged`, `Celled` | Comb | waits |

Besides those: Count (scales, and reading), Table (everything somebody has with her), Hang and Let (on to the rail and off it), and **Undo**, which does it
all backwards.

## How a machine is written

`score::moment(w, t)` says, for `t` from 0 to 1, where whoever is in it is, how that has her, and how far it has closed. The clockwork, the picture and
the hold on a real body all ask there, so they agree. `benches::pose` moves the arms to match. Forwards it goes from the hook on the rail to the
cradle beside it; backwards is the same with `t` running down, which is why everything can be undone.

`cargo run --release --example nest -p bloom_mill -- rigs out.png of=bench.turn,shell.cubed,place.caged yaw=26 t=0.5` draws any of them.

## What is not rigid

Leads, the hoses between a frame and whoever hangs in it, a wright's fingers: `Cords`. Each is a `Links`, the very thing that the
[collar's chain](collar-and-chain.md) is: it falls, swings, lies against walls and furniture and against the limbs it hangs on. Where one of them moves on somebody's skin, that is told to the
simulation (`Sim::touches`), and she feels it there (`Feel::Crawl`): she looks, pulls that arm away, says something about it.

## Far and near

Whoever is near enough to have a face is on the stage as herself (`look::FACES`), up to thirty of them; the others are a figure in the machine's own picture, in her
own colours. Somebody who comes nearer turns from the one into the other where she is.

## Adding to it

A `Form` and a `Works` at the end of their lists; `score::moment`, `benches`, `shells` or `places`; seats in `civ/own/nest/numbers.rs`; `held::sits_in` and `bears`; what
it is good for in `Nest::serves`; what she says in `life/nest/words.rs`; whether hands can undo it, in `life/nest/touch.rs`.
