P='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/'
def sub(f, pairs):
    t=open(P+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:70])
        t=t.replace(a,b)
    open(P+f,'w',encoding='utf-8').write(t)
sub('tables.py',[
("""'undoer': "The careful bay. Arms and legs come off somebody who is worth it, in order, one grade the worse and no more. It can put them on again.",""",
 """'undoer': "The careful bay. Arms and legs come off somebody who is worth it, in order, one grade the worse and no more. (`remake` it can do, but there is no lever for it: what comes off is gone by the belt at once, and people are put together two floors down.)","""),
("""'ladle': "Carries the iron from the furnace to the wheel or to the book, or empties itself into the pit.",""",
 """'ladle': "Carries the iron from the furnace to the wheel or, where there is one, to the book, or empties itself into the pit.","""),
("""Whoever has an S on them is asked whether they can work.\"""","""Whoever has an S on them goes there before they are offered anything.\""""),
(""" 'undoer': 'Valet (and Dresser at the second)',""",""" 'undoer': 'Valet, and Dresser at the second',"""),
])
sub('pages/scrap_c.md',[
("""the hum of what is running, voices. Sixteen things at once at the most, the nearest and the loudest.""","""the hum of what is running, voices. Sixteen things may happen at once and fourteen go on, the nearest and the loudest."""),
])
sub('pages/scrap_e.md',[
("""Few lamps and black between them; everything on the floors that glows stands in that file.""","""Few lamps and black between them; whatever glows down there and is neither a machine nor furniture stands in that file."""),
("""cargo test -p bloom_mill                                     # the machines, the plan, the clockwork: seconds""","""cargo test --profile quick -p bloom_mill                     # the machines, the plan, the clockwork: without the game"""),
])
