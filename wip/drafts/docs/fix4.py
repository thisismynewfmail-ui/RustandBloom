P='/tmp/claude-0/s/988394540130/scratchpad/mill/docs/pages/'
def sub(f, pairs):
    t=open(P+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:70])
        t=t.replace(a,b)
    open(P+f,'w',encoding='utf-8').write(t)
sub('heads_b.md',[
("""for some of them one has to have a say in it (`THEIRS`). Anybody may wipe her face, and anybody with a screwdriver may see to her contacts (`SEEN_TO`).""",
"""for some of them one has to have a say in it (`THEIRS`). Wiping her face and seeing to her contacts is anybody's to do (`SEEN_TO`), if they can reach that high."""),
("""**Where it is done**: at the works of the town, by the station (`life/mill/copies.rs`; for somebody who brings one of their own and takes both home again, `life/mill/brought.rs`). A town whose works has no such station has it done in the frames of its factory, by the clock and by the same functions (`the_copyists`). It goes on whether anybody looks or not. The player asks for it at a works' machines (*Another one*) or at the copyist's own desk; other people come to it by themselves, rarely, at midnight (`would_have_another`).""",
"""**Where it is done** (`where_they_copy`): at the scrap works of the town, by the station (`life/mill/copies.rs`; for somebody who brings one of their own and takes both home again, `life/mill/brought.rs`). Where there is no works with a copyist in it the factory does it, in the frames in which heads are woken, by the clock and by the same functions (`the_copyists`). It goes on whether anybody looks or not. The player asks for it at a machine in the factory (the tab *Twice*) or at the copyist's own desk (*The form*); other people come to it by themselves, rarely, at midnight (`would_have_another`)."""),
])
sub('scrap_c.md',[
("""**What it costs** is what can be seen of it.""",
"""**The hours of the house** (`keeps_the_hours` in `life/mill/routes.rs`). There are three shifts, that change at six, at two and at ten, and with the hooter whoever chews has their dinner: for forty seconds the jaws stand still, whoever is in them. So many kilos are due in a shift, seven hundred in the municipal house and five hundred and twenty in the black one, and a fifth more or less if somebody has asked for it. How far behind the shift is makes everybody quicker, and more careless. What somebody has stopped is turned on again after a minute or so by whoever of the staff comes past and wonders why it stands, and one of them remembers who that was.

**What it costs** is what can be seen of it."""),
("""## Who is in there

**Those who hang there** know it.""","""## Who is in there

**How many.** On the first morning of a world some hang in every works, enough for it to run on (`life/mill/fitted.rs`). When somebody first comes near enough to look it is as full as it has always been (`is_full_of_people`): in a great house forty to forty-six on the Line, three quarters of the wall, some forty cubes in the stack; in a small one about thirty, and less of the rest. Each of them has a name, a past, somebody they belonged to who goes about in the town, a day on which they were given up and a reason; and it stays as full as that. None of it costs anybody who was born a hair: all of it is thrown with dice of its own.

**Those who hang there** know it."""),
])
