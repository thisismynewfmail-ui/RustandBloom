import sys
root=sys.argv[1]
p=root+'/docs/systems/machines-with-heads.md'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:80]); s=s.replace(a,b)
i=s.index("**Everybody else** does it on foot."); j=s.index("A till has seen a hand in the drawer, and a\nsignal holds up")
s=s[:i]+'''**Everybody else** does it on foot, by themselves, and all day long. Whoever has bought or eaten something goes up to the till and pays there (`pays_at`), and so does whoever comes in where that costs something
(`steps_to_come_in`); some want to know first what it comes to. Whoever does not know the way asks at the post (`steps_to_the_post`). Whoever visits rings (`steps_to_the_bell`), and at a house that is open to
everybody some do as well: strangers, and whoever knows whoever is in the box (`some_ring_first`). Most of those who come to read or to learn ask the terminal first, and so do many strangers
(`steps_to_the_files`). A buyer has them come forward on the rack, one after the other, and says which (`has_them_come_forward`). Whoever comes past stops at one now and then without wanting anything, looks into
a heap, holds something out to the till (`somebody_stops_at_it`).

**Whoever works or lives where one stands** has something to do about it every hour or two (`somebody_sees_to_it`): looks something up or files it, tries a face in the frame, takes a cloth to the glass, goes over
those on a rack, turns over what lies in a heap, counts out the till before the shop shuts. It is whoever is nearest and can be spared, and they go back to their bench afterwards. Towards evening whoever goes round
with the lamps finds the switch of one that has gone out, and in a house whoever works there does, once a day (`somebody_finds_the_switch`); and once a day somebody of the house winds the glass (`somebody_winds_it`).

What anybody asks goes by who they are, what they are about and what they have in their hand (`would_put`), and it is never what was asked of it last. Whoever cannot get at it does what they have come for without
it. Nobody looks through all the people for any of this: it is looked at once a second for those that are near, and what is not due yet costs nothing.

And they do things of their own. '''+s[j:]
sub("signal holds up a cart that has not stopped for it. And they do things of their own: a lamp looks after","signal holds up a cart that has not stopped for it. A lamp looks after")
sub('''## How a use of one goes
''','''## Who is in them

When a world begins there is somebody in half of the lamps, on many of the racks and in a few of everything else (`people_the_places` in `life/comedown.rs`, and [another page](androids-carried.md)). After
everybody else, with dice of their own, so that nobody who is there is anybody else for it, come those without whom there would be nobody in most of the tills (`and_more`). Then there is somebody awake

* in **two of three** of the tills, terminals, answering boxes, question posts, fortune boxes and signals where there are people about who want something of them: in a shop or an office in which somebody works, beside a
  door behind which somebody lives, and in the street (`AT_WORK`, `wanted_there`);
* and in a town or a capital in two glass bells and two waking frames at the least, if there are so many (`TO_BE_SEEN`).

No town has more of them for that than a fifth of those who live there (`AT_MOST`); where that is not enough, every sort gets the same share of it. @COUNT@

A world that was put away before there were so many has them once, when it is next opened (`manned` in `save.rs`). **Nobody is ever put where somebody has been taken out.** From now on those places are written down
until there is somebody in them again (`emptied` in `save.rs`, `Roll::left` in `life/berth.rs`). In a world from before that one goes by those who are gone: if somebody who belongs to a house is not in anything any
more, nobody new comes into that house; and if it is somebody out of the street, only into what the player has never been near.

## How a use of one goes
''')
sub('''The first goes through everything that can be asked of any of them, by anybody:''','''`attended_day hours=17` is a day in a town, from one corner to the next, in which nobody is told to do anything. It counts what all of them are asked for (`used` in `heads_ready`, from `Stage::used_so_far`), and it is red if
fewer than nine sorts of the eleven have been about something, or if people have not gone up to the tills, the terminals and the answering boxes many times. The same without a picture and in a few minutes:
`TRIAL=street CULTURE=3 FROM=7 HOURS=17 cargo test -p bloom_core -- life::doing::tests::a_day_in_a_town --nocapture`. How many of each there are in every town, and what it costs to have them, is said by the two tests in
`life/comedown.rs` that are only run when they are asked for (`-- --ignored how_many_there_are what_it_costs`).

The first goes through everything that can be asked of any of them, by anybody:''')
open(p,'w').write(s)
print('ok')
