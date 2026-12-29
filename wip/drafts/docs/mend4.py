D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)
sub('README.md',[
("""[machines that move, and take hold of somebody](systems/machines-that-move.md) ·
[where androids are made, kept and taken apart](systems/androids-places.md) ·""",
"""[where androids are made, kept and taken apart](systems/androids-places.md) ·
[the scrap works: who comes in, what is done to them, and where they come out again](systems/scrap-works.md) ·
[machines that run on somebody's head, and somebody made a second time](systems/machines-with-heads.md) ·
[machines that move, and take hold of somebody](systems/machines-that-move.md) ·"""),
("""[the windows about androids: one of them, the works, the showroom, the yard](systems/androids-windows.md) ·""",
"""[the windows about androids: one of them, the factory, the showroom](systems/androids-windows.md) ·"""),
])
sub('ARCHITECTURE.md',[
("""| Gunsmith | `rust/crates/bloom_arms` | No engine and no people. Any weapon follows from a handful of numbers. |""",
"""| Gunsmith | `rust/crates/bloom_arms` | No engine and no people. Any weapon follows from a handful of numbers. |
| Millwright | `rust/crates/bloom_mill` | No engine and no people. Machines that move and take hold of somebody, and the clockwork of a scrap works. |"""),
("""| `life/bearings.rs`, `world/chart.rs`, `world/seals.rs` | what the player knows of the country; the map; going there | [the map](systems/map.md) |""",
"""| `droid/`, `life/made.rs`, `life/works.rs`, `life/bay.rs` | those who were made: what one is, whose, its parts, and who mends them | [androids](systems/androids.md), [parts](systems/androids-parts.md) |
| `life/mill/mod.rs` and beside it, `civ/own/mill.rs` | the scrap works: who is in it, what is done to them, what is written down about it; and the building | [the scrap works](systems/scrap-works.md) |
| `life/doing.rs`, `life/attended.rs`, `life/double.rs` | whatever runs on somebody's head; and somebody made a second time | [machines with heads](systems/machines-with-heads.md) |
| `life/bearings.rs`, `world/chart.rs`, `world/seals.rs` | what the player knows of the country; the map; going there | [the map](systems/map.md) |"""),
])
sub('EXTENDING.md',[
("""**A structure only one people builds:** [own structures](systems/own-structures.md).""",
"""**A structure only one people builds:** [own structures](systems/own-structures.md).

**Something in the scrap works: a station, something else a station can do, a way, a lamp, a page:** [the scrap works](systems/scrap-works.md).
**Another machine with somebody's head in it, or something else that one can do:** [machines with heads](systems/machines-with-heads.md)."""),
])
sub('systems/map.md',[
("""On the page *Places* stands what lies about in the country (`map_finds`), and with every town one has heard of its reclamation areas, where androids are taken apart (`yards_known`): each at its door, under the
name that is written over it.""",
"""On the page *Places* stands what lies about in the country (`map_finds`), and with every town one has heard of its reclamation areas, where androids are taken apart (`yards_known`): each at its door, under the
name that is written over it. Whoever has been inside one has its [works](scrap-works.md) drawn beside it, floor by floor as far as they have been (`works_known`, `godot/scripts/ui/works_house.gd`)."""),
])
sub('systems/screens-and-bridge.md',[
("""| `droids.rs` | androids on the page: one from head to foot, parts and their pictures, what a works, a showroom and a yard have to say, the androids of F6: [the windows about androids](androids-windows.md) |""",
"""| `droids.rs`, `another.rs` | androids on the page: one from head to foot, parts and their pictures, what a factory and a showroom have to say, the androids of F6; somebody made a second time: [the windows about androids](androids-windows.md) |
| `works.rs`, `works_ways.rs`, `works_goods.rs`, `works_many.rs`, `works_hand.rs`, `works_cage.rs` | the scrap works one stands in or before: every machine and whoever it has hold of, everything under way, what lies about, many of a kind as one, one's own hands and feet there, the cage: [the scrap works](scrap-works.md) |
| `works_pages.rs` | what the pages about a scrap works ask |
| `mill.rs`, `milled.rs`, `pressed.rs` | machines, all from one sheet of numbers; whomever one has hold of; and whoever is between its walls: [machines that move](machines-that-move.md) |
| `mill_air.rs`, `mill_lamps.rs`, `mill_growth.rs`, `mill_ear.rs` | fire, sparks and smoke of the works; its lamps; what has grown in it; what is heard of it |
| `heads.rs` | whatever runs on somebody's head, in the street and in the houses: [machines with heads](machines-with-heads.md) |
| `mill_show.rs`, `mill_hall.rs`, `works_trial.rs` | for looking at them: a machine by itself, a hall of fire and air, a whole works in a meadow |"""),
("""What weapons say, and people they are used on, is made in `sound/arms.rs` and played by `godot/scripts/arms_noise.gd`.""",
"""What machines say, those of the scrap works and those with a head in them, is made in `sound/arms/mill.rs` and played by `godot/scripts/mill_noise.gd`: names begin with
`arm.mill.` (once) or `arm.on.mill.` (until it is told to stop), and it is the machine itself that says what is to be heard of it.

What weapons say, and people they are used on, is made in `sound/arms.rs` and played by `godot/scripts/arms_noise.gd`."""),
])
