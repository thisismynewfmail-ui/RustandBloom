R='/tmp/claude-0/s/988394540130/scratchpad/copy/docs/'
def sub(f, pairs):
    p=R+f
    t=open(p,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1, (f, t.count(a), a[:90])
        t=t.replace(a,b)
    open(p,'w',encoding='utf-8').write(t)
sub('README.md',[
("""**In every modern town and capital** there is an android factory, where you can buy one, have one made,
and stand at a machine that finds every part you have with you and mends what you choose; and a recycling yard,
where they are taken to pieces, and the heads are kept on racks. The heads are awake too.

![The showroom of an android factory](docs/img/android_houses.jpg)

![On the bench: she has been left there to have her arm seen to](docs/img/android_bench.jpg)

![A recycling yard](docs/img/android_yard.jpg)

![The hall where they are kept. They are all awake](docs/img/android_racks.jpg)

![Beside the belt that goes up to the press](docs/img/android_press.jpg)

![Night: a head in one's hands, a rack of them, and somebody in the lamp](docs/img/android_night.jpg)
""","""**In every modern town and capital** there is an android factory, where you can buy one, have one made,
and stand at a machine that finds every part you have with you and mends what you choose.

![The showroom of an android factory](docs/img/android_houses.jpg)

![On the bench: she has been left there to have her arm seen to](docs/img/android_bench.jpg)

**And there is a scrap works**, where they go when nobody wants them any more. In the street that is an office with a
tiled hall and a shop. You can give somebody up there for money, for a newer one, or for a fortnight; and in the shop everything
has a number on it, and came through that door. The rest goes down forty-seven metres: a shaft, galleries round it,
and a machine in every bay. Whoever is given up hangs on a rail that winds down past all of it. A head they call Auntie says
what becomes of them, and from then on they are gone through, taken apart, drained, read, pressed, melted, sold in pieces,
and now and then put together again. None of that is a show. It is done to somebody who has a name, by others who were put
together out of what was left over and mostly like their work, and it goes on when nobody looks.

![The front of the one in Meridian, and the scales in its hall](docs/img/works_front.jpg)

![Down the shaft, from one of the galleries](docs/img/works_shaft.jpg)

![Six of its machines at work: above, in Meridian; below, in Kurogane](docs/img/works_stations.jpg)

You can go down there. Every machine has a desk with levers on it, and whoever is in it can see who pulls. The red one stops
the whole floor. You can read the plate of whoever hangs there, undo their cuffs and run for the stairs with them, take an arm off a
belt, or take hold of an empty hanger yourself and see where it goes. In the counting-house a wall of drums looks for
somebody by a name, a number, or what they looked like; and as long as there is anything left of them you can have them back.

![The counting-house: somebody has been found](docs/img/works_wall.jpg)

**A head can be put to work.** A street lamp, a signal, a till, a terminal, the post one asks the way, the box beside a front door,
a box that tells fortunes: each has been built round somebody's head and has given it back the one limb that the work wants. A
hand turns your coin over, a finger points down the street, a blade comes down before your chest and folds again. Speak to whoever is in
there, and you see what else they can do. And there is a machine that makes a second one out of a head while the first
one watches; from then on there are two, and both of them remember having been the first.

![Night: a head in one's hands, and others who look on](docs/img/android_night.jpg)
"""),
])
