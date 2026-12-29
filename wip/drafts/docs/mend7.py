D='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/docs/'
def sub(f, pairs):
    p=D+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)

sub('systems/androids.md',[
("""| `berth` | where it is, when it is not going about: in hands, in a bag, in a socket of something that stands there or drives |""",
"""| `berth` | where it is, when it is not going about: in hands, in a bag, in a socket of something that stands there or drives, or in a [scrap works](scrap-works.md), under a docket (`Berth::Line`) |"""),
("""| `past` | what has been done to it: lost, fitted, mended, sold, set free |""",
"""| `past` | what has been done to it: lost, fitted, mended, sold, set free |
| `pressed` | it has been between two walls: what there was of its body is a block or a plate now, and its head is in there and awake (`droid/pressed.rs`; what that is to it, `life/pressed.rs`) |
| `marks` | it has hung in the scrap works and has come out: what is left of that |
| `twin` | there is another one of it, and what it knows of that ([made a second time](machines-with-heads.md)) |"""),
])
sub('systems/law.md',[
("""in three days it goes to the yard, unless whoever speaks for it is believed""",
"""in three days it goes to the yard, as they call the [scrap works](scrap-works.md), unless whoever speaks for it is believed"""),
])
sub('systems/androids-talking.md',[
("""or down the street with the yard at the end of it (`Cog::Yard`).""",
"""or down the street with the yard at the end of it (`Cog::Yard`). What is said in there is another matter: [the scrap works](scrap-works.md) has words of its own (`life/mill/words.rs`)."""),
])
sub('systems/androids-carried.md',[
("""lamp, to the yard for a few coins, back to whoever has the papers,""",
"""lamp, to the scrap works for a few coins, back to whoever has the papers,"""),
("""theirs, or the yard's, or in the lamp,""","""theirs, or the works', or in the lamp,"""),
])
sub('systems/androids-drawn.md',[
("""## Adding to it

* **A model:**""","""**Those who work in the scrap works** are of no trade that sells anything: three makes (`droid/knackers.rs`), of which the trunk and the head are the works' own and the limbs whoever's they were, whole, in their own colours, with
what it took to make them fit. They stand in the lists of the labour robots and the basic humanoids, and none of them is ever seen in a street (`book::sold`).

**Somebody who is not in one piece.** `droid/pressed.rs` draws whoever has been between two walls: the same parts and the same clothes, folded, pushed in upon one another and driven into the mould, with their own face where it has got to.
`droid/pieces.rs` has a head in the pieces that it is put together from, a skull, two eyes, the shell, the face, the hair in bunches, for [the machine that makes a second one](machines-with-heads.md).

## Adding to it

* **A model:**"""),
])
sub('systems/androids-on-screen.md',[
("""## In somebody's hands
""","""**Where a machine has them** it is the machine that says where they are. A head that sits in a lamp, in a till or on a rack is where that has it just then (`Cast::set`, told by `bloom_godot/src/heads.rs`). Whoever hangs in the
[scrap works](scrap-works.md) is held by the points by which something has them (`Cast::milled`, `bloom_godot/src/milled.rs`): it is their own body, moving as it can, and a limb that comes off is the same limb in the grip that took it. Whoever has been
pressed is the block that they are, with a face in it that looks about (`bloom_godot/src/pressed.rs`). And where there are a hundred of them, those who are a dozen metres off are drawn a dozen at a time (`bloom_godot/src/works_many.rs`) and their dolls
are put away (`Cast::veiled`): ask `Cast::head` and the like all the same.

## In somebody's hands
"""),
])
sub('systems/written-things.md',[
("""**A page** (`Page`) is a title,""","""**What the [scrap works](scrap-works.md) prints** is written by the works and not by anybody at a desk (`life/mill/slips.rs`): the half of a ticket, a docket, form nine, the list of dues, the strip that comes out of the side of a desk. Each is about
one lot, whose number it carries with it, so that it is as good as a name to whoever finds it. How such a sheet looks is said by marks at the beginning of its lines.

**A page** (`Page`) is a title,"""),
])
