D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)

sub('systems/androids-places.md',[
("""**Code:** the two houses, `civ/own/machina.rs`; what has come into everybody else's houses and streets since,
`civ/lately.rs`; the furniture, `world/goods/heads.rs` (with a place in it for a head), `world/goods/fitter.rs` (the
works), `world/goods/limbs.rs` (parts nobody is using); where on it somebody goes, `world/berths.rs`; how it is handled,
what it sounds like, and what is wanted this week, `life/fitter.rs`.""",
"""**Code:** the factory, `civ/own/machina.rs`; the works that takes them apart, `civ/own/mill.rs`, with [a page of its own](scrap-works.md);
what has come into everybody else's houses and streets since, `civ/lately.rs`; the furniture, `world/goods/heads.rs` (the foot of
whatever runs on a head), `world/goods/fitter.rs` (the factory), `world/goods/limbs.rs` (parts nobody is using); where on it somebody
goes, `world/berths.rs`; how it is handled, what it sounds like, and what is wanted this week, `life/fitter.rs`."""),
("""they go. Both are houses like any others, with a keeper, hours, wages and a till. The rest is furniture. Nothing about it
is a scene: who is in a lamp is a person with a `Berth`, and the lamp only says where the end of their neck goes.""",
"""they go. Both are houses like any others, with a keeper, hours, wages and a till. Nothing about it
is a scene: who is in a lamp is a person with a `Berth`, and the lamp only says where the end of their neck goes, and what it
has given them to do its work with ([machines that run on somebody's head](machines-with-heads.md))."""),
("""| where they are taken apart (`RECYCLER`) | a yard behind a wall, a crane, a machine at the end of it, a long quiet room behind | `RECLAIM_YARD`: a slot under a travelling crane, and one of its walls is three floors of shelves behind glass |""",
"""| where they are taken apart (`RECYCLER`) | an office with a tiled hall, a shop and a yard behind chain-link; under them a shaft forty-seven metres deep with a machine in every bay | `RECLAIM_YARD`: the same in black, on less ground, with a chest that bulges out over the street |"""),
("""`makes` and `unmakes` say it of any number, and `both` gives a people its pair. Every other one is built the other way
round (`turn_over`): draw it once, write on it afterwards.""",
"""`makes` and `unmakes` say it of any number, and `both` gives a people its pair. Every other factory is built the other way
round (`turn_over`): draw it once, write on it afterwards. A works never is, and is the same in every town of a people but for its
colours, because the machines in it are: [the scrap works](scrap-works.md) says how it is put together."""),
("""Inside, by the names of the rooms: `showroom`, `fitters` (the bay for repairs, open to the street), `assembly`,
`headroom`, `partstore`, `charging`; and `partsyard`, `crusher`, `rackhall`, `partsorting`, `partshop`. Whoever comes
in on foot uses the door, and whoever is three metres tall uses the way in beside it: everything on the ground floor
that matters can be reached through openings four high.""",
"""Inside a factory, by the names of the rooms: `showroom`, `fitters` (the bay for repairs, open to the street), `assembly`,
`headroom`, `partstore`, `charging`; upstairs in a works, `intake`, `partshop`, `scrapyard`, `office`, `partsorting`, which only name
what stands there. Whoever comes in on foot uses the door, and whoever is three metres tall uses the way in beside it: everything on
the ground floor that matters can be reached through openings four high."""),
("""way they look, `trade_of` what is wanted of them there:

| | what they do | where |""",
"""way they look, `trade_of` what is wanted of them there. What stands in the room is only the foot of such a thing; all that moves of it is a
machine that has been grown on to it (`make_of`), and what one can have it do is on [their page](machines-with-heads.md).

| | what they do | where |"""),
("""* **A piece of furniture with a place for a head.** Draw it in `world/goods/heads.rs` with a `Seat` beside it, and
  `collar` in the seat; a line at the end of `props!`; the kind in `spots` and in `trade_of`. The tests put an average
  head into it, whoever owns it, on, off and moving, and look whether it can be seen from the front.""",
"""* **A piece of furniture with a place for a head.** Its foot in `world/goods/heads.rs` with a `Seat` beside it, everywhere a finger's
  breadth inside the machine that stands on it; a line at the end of `props!`; the kind in `spots`, `trade_of` and `make_of`. The tests
  put an average head into it, whoever owns it, on, off and moving, and look whether it can be seen from the front. The machine:
  [machines that run on somebody's head](machines-with-heads.md)."""),
("""`own::machina`: both houses in every town and capital of three worlds, every bench somebody's, every room reached on foot
and the main ones by a labour robot, nothing in the air or inside anything else.""",
"""`own::machina`: both houses in every town and capital of three worlds, every bench somebody's, every room reached on foot
and the main ones by a labour robot, nothing in the air or inside anything else. `own::mill`: the works, walked through on foot
from the street to every station and back."""),
])
