# The great works: one hall, two walls that move

**Code:** the picture: `rust/crates/bloom_godot/src/great.rs` (what is known of such a house), `rust/crates/bloom_godot/src/great_stroke.rs` (the moment in which its walls
move, heard and felt), `rust/crates/bloom_godot/src/great_shade.rs` (its great lamp), `rust/crates/bloom_godot/src/great_window.rs` (what the street sees of it), `rust/crates/bloom_godot/src/great_far.rs`
(whoever hangs there and never had a doll); when who falls: `rust/crates/bloom_mill/src/fall.rs`; its light: `Dusk` in
`rust/crates/bloom_mill/src/hall.rs`; what is seen of a machine from afar: `rust/crates/bloom_mill/src/coarse.rs`. To try it in: `rust/crates/bloom_godot/src/mill_hall.rs`, `godot/scripts/studio_hall.gd`.
**Seen in the game:** nowhere yet but in the studio: `mode=hall`.

## The idea
In the two capitals the scrap works is not a shaft with floors round it ([the scrap works](scrap-works.md)) but a pair of scales as large as a quarter. One hall, forty metres by sixty-four and
eighty high; its side walls are open boxes, seven wide and eight high, with one machine in each. On the left whoever is given up goes down, a storey and a box nearer to the fire at every stroke;
on the right comes up what has been made of them. Nothing hides anything in there, so everything has to be cheap from afar, and every light has to have a reason.

## How it works
**Which house it is.** Houses 0 and 1 stand in the towns, 2 is the great one of Meridian, 3 that of Kurogane. `n & 1` is what a house looks like (`great::black`), `n >> 1` whether it is a
great one (`great::is`). Whoever makes a lamp, a rail or a machine for it asks for the first; only the names of models have the whole number.

**Who knows it.** Whatever draws a works asks the tables of the town houses (`civ/own/mill/numbers.rs`). Of a great one somebody says it all at once, `great::tells`: what stands in it, its
ways, where it is solid, its lamps, what it is to the air, which fire burns behind which door, where its great lamp hangs, and how often its walls move. From then on `works.rs`, `works_ways.rs`,
`mill_lamps.rs` and `mill_air.rs` go by that.

**How far one sees** is a matter of the house as well (`Sight`): in a town machines are drawn to 62 metres, in a great hall to its end.

**Who hangs there.** In a town whoever hangs in the works has a doll first, and is one of a dozen only when they are far off ([speed](speed.md)). Here there are a hundred and fifty, and one comes near to three. So whoever is
far off gets none: the tailor has made what they are made of, and how they hang in the frame is worked out once, by the same body in the same way, on the thread on which the dozens are put together (`great_far.rs`). Who comes
near has a doll in the next picture. Four of them are asked for in one picture, and a dozen are those who hang nearest to one another: neighbours on a rail stay neighbours.

At every hook there is a small lamp, before and over the head of whoever hangs there: from far off it is a point of light with a face under it, and lights nothing else (`Floor::hooked` in `mill.rs`, `godot/shaders/mill.gdshaderinc`);
from near by it is a lamp. So a row that comes down is a string of faces.

**Distance ends in black.** The smoke in there is seen only where a lamp or a fire stands in it; between two lights it is dark (`Dusk::MERIDIAN`, `Dusk::KUROGANE`: `haze` and `column` are a tenth of what they are in a town).

**The stroke.** `fall.rs` has it in beats of the house (`rust/crates/bloom_mill/src/pulse.rs`): a bell at -4; out to the edge by 8; there they hang until 12, and nothing is done; at 14 they are all home, seven
metres lower, with one knock; in by 22. Nobody asks how fast somebody falls, only where they are (`Leg::along`): so none of them comes home a hair later than the next.
What it is like (`great_stroke.rs`): in the four beats before it the whole house holds its breath, and with the knock the lamps over their boxes go out and come up again one by one.

**Eight fires** in place of four, two of which are carried about (`Air::carries`): a ladle that goes over the hall lights storey after storey. The shaders take the second four only where there are any
(`hearth_far_too` in `godot/shaders/hearth.gdshaderinc`). Half way up hangs a bank of smoke (`works_bank`), lit from underneath.

**What is in the air.** Some hundreds of embers go up through all of the hall, and nobody flies them: where one is follows from its number and the clock (`godot/shaders/mill_embers.gdshader`). Light comes in
slanting through the windows, as the sun stands, with the bars of the panes in it (`mill_shaft.gdshader`, `Works::rays`), and whoever goes by in a frame cuts it. Fires of which there is much have tongues as high as
somebody (`Stuff::Blaze` in `rust/crates/bloom_mill/src/fly.rs`). The iron of the floor is wet, and whatever burns stands in it upside down (`godot/shaders/voxel_solid.gdshaderinc`). And when something very heavy
comes down, every ember in the hall jumps and the lamps give way for a moment (`Air::blow`).

**The great shadow** (`great_shade.rs`) is one lamp with a shadow picture of its own. It hangs behind the wheels, and whoever goes by before it goes by on the bare wall too, as high as a house. When the furnace is
tapped it goes on in her mouth instead. The street does not see into the hall, and from there it is not even loaded: the window is told where sixteen of those are who hang on the wheels, and draws them itself
(`great_window.rs`, `godot/shaders/great_window.gdshader`).

**The house breathes.** Its blowers go on the beat, and all fires with them (`Hearth::blown` in `hall.rs`): with every beat a push, so that one knows even in the farthest box which beat it is.

**Without current** (`Look::power` nought) the bells over the hall die one after another, from the street to the fires, one in every bar; what is left is the fire, and the eyes of whoever hangs there. When it comes
back they come up again the other way round (`Walls::dark` in `great_stroke.rs`).

**In a glass case** stands one of the machines once more, a twentieth as large (`Great::cases`, `Floor::twin` in `mill.rs`). It reads the numbers of the great one, and so does in the same moment what that one does,
with the same person in it; it is not worked out, and costs one thing more to draw.

## Trying it
`tools/shot.sh /abs/out.png 1280x720 -- mode=hall at=v3` looks at it from one of the great views (`v3` to `v13` in `godot/scripts/studio_hall.gd`); `beats=-4,6,11,12.6,13.3,14.1` shows the stroke
beat by beat; `out=112` takes the current from all of it with that beat; `cost=1` says what a picture costs; `live=/abs/folder` keeps it open (`godot/scripts/studio_live.gd`).

## Do not
* Ask `house == 1`. The black great house is 3, and would come out brown. A test compares their colours (`hall.rs`).
* Give somebody who falls a speed of their own, or a spring at the end. One of them would come home late, and it would be a row of lifts.
* Put a second lamp with a long shadow into the hall. The picture of the shadows has one large tile, and this one has it.

## Tests
`cargo test -p bloom_mill -- fall:: hall:: coarse::`: a storey in two beats, all at once; the great houses have the colours of their people; from afar a machine is a fraction of itself, and its rails are still there; the fires go on the beat. `cargo test -p bloom_godot great`: nobody in the hall to try things in hangs in a wall; every machine has its
turn, and never more than fourteen in one picture; the dark comes down the hall from the street; whoever goes by on the window is larger the nearer they are to the lamp. `cargo test -p bloom_godot great_lamp`: it is in one place at a time.
