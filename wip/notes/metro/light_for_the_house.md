# What the picture has to be told of a great house, for whoever builds it (`light` -> `house`, `control`, `street`)

State 21:30, 29 December. In the tree since 20:56 (1ef4c99): the trial hall, which IS house 2 | 3 for everything that draws. The second package (marked *2*) stands at the gate. How it works: docs/systems/great-works.md. To copy from: `bloom_godot/src/mill_hall.rs`, fn `raise`: it says all of the following once; the real house does the same and `mill_hall.rs` is not touched by it.

## One call: `great::tells(Great { .. })` (bloom_godot/src/great.rs)
Once, before the first `Look` of the house is heard; the first word counts. From then on works.rs, works_ways.rs, mill_lamps.rs, mill_air.rs go by it. All places in the house's own room: x = 92 - a, y the pavement at 0, z = b.

| field | what |
|---|---|
| `house` 2 or 3, `wide` [92, 92] | |
| `plan: Layout` | your machines, `Machine.at` as in the towns. Their place in the list is their `St` |
| `net: Net`, `drawn: Vec<bool>` | your ways, `Lay::new`, `.turned(from, to)` for those on which nobody looks where they go. Of whoever falls the way is called `drop.<..>` and is a `Kind::Lift`: then a frame hangs in it |
| `solid` | is there anything of the house at a place (for hoses and brackets of the ways) |
| `lamps: Vec<Lamp>` | everything that hangs: `mill_hall::lamps`. `Fixture::Hood` = the sixteen bells (always burn, reach 26, first in every count); left `Shade`, right `Carbide` |
| `air: Works` | `lo hi` everything under the pavement; `slab` floor of the nave and its rectangle; `lid` its roof; `hut` the nave over the pavement; `bank` [-18, -10, .055]; `fires` at most eight, the first is her mouth; `vents`; `rays` the windows (*2*: `Shines::Sun`, `Lamp`, `Always`); `lamps` small ones that only glow (the forty of -35) |
| `doors` | which station's door, or which ladle, is which of the fires: ("furnace.a", 1) .. |
| `stroke` | `fall::Stroke::default()`: the times within a stroke. With which beat each wall sets out is said by `Look::walls` *4*, filled in by `look_at` out of `flow.gangs` |
| `shade` | the two places of the great lamp |
| `window` *2* | the round window or the slit as the street sees it: middle, half as large, round?, metres from bar to bar. The glass is a card just outside the wall: the wall behind it may be anything |
| `cases` *2* | small ones in glass cases: (station, where, how large). `control` wants .05 |

## What `Look` has to say
`now` = seconds of the house's own clock such that now / 1.165 s is the beat (`Pulse::at_secs`), and beat % `every` = 0 is the moment in which the slabs begin to run. `power` 0 = blackout: the bells die from the street to the fires, one a bar (*2*); say `dark` of the stations yourself.
Whoever hangs in a frame: their `Way.on` with `s` out of `Leg::along(&stroke, u)` (bloom_mill/src/fall.rs): never a speed of their own.

## What has been learnt by looking, for the drawing
1. **From light to light.** The row that falls is seen from across the hall only if there is a lamp in the edge of the slab over the place where it hangs and one over the place where it comes home (blocks, two wide: b 41+8k and 42+8k of the edge, `mill_hall::edges`), and dark between. (Said yes to by the lead, 20:39.)
2. **Distance ends in black.** No light "so that one sees something" in the nave. One lamp to a box, the bells, the fires.
3. **The bells at b 59 and 73 are in the way** of whoever comes out of box F: beams of bells only between b 42+8k+2.4 and 50+8k-2.4: b 31, 45, 61, 77. Those over the bridges hang at the ends of the bridges (a 30.5 and 61.5), or whoever stands on one has the light in their eyes and sees nothing.
4. From the middle of the bridge on -28 the cabin hides the left wall down to b 56. One stands at a 38.
5. The balcony: from (42.5 | 49.5, 28.7) one looks down past the walk to the mast; from its middle the walk hides the fires.
6. Nobody hangs in a wall: `mill_hall.rs`, test `nobody_in_the_hall_hangs_in_a_wall`, goes along every way with a body of .8 m and 3.1 m under it. Take it over for your net.

## What it costs, by the crate alone (triangles of a machine: as it is, from 20 m, from 43 m)
28,000 on the average, 13,000, 6,700. The furnace 31,600, 21,500, 15,100 is the worst.

## Seen from the town
A `Mass` with `windows: true` AND `glow: true` is a hall of the works (*2*, `world/far.rs`): tall panes with fire behind all of them, that push on the beat. For the nave over the pavement and the upper halls.
