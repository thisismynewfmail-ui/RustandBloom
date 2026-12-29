# the page of the book: run once on the copy
P='/tmp/claude-0/s/988394540130/scratchpad/copy/intake/docs/systems/scrap-works.md'
s=open(P).read()
def sub(a,b):
    global s
    if s.count(a)!=1: print('COUNT',s.count(a),a[:90]); return
    s=s.replace(a,b)
sub('house with rails, belts and three dozen machines in it','house with rails, belts and forty machines in it')
sub('''| -7 Receiving | `receive`,''','''| in the hall behind the counters | the row: `porter`, `magpie`, `rattle`, `locks`, `broker`, round the mouth of the shaft | the same, and closer together |
| -7 Receiving | `receive`,''')
sub('''`stands_in_the_hall`), is weighed, gets a number and a page, and goes
down through the back wall on a plate. A town alone''','''`stands_in_the_hall`), is weighed, gets a number and a page, and goes
out through the back wall on a plate: along the row, where everything is taken off them that they have with them, and then down through the floor. A town alone''')
sub('''lorry stands in the yard (`a_lorry_comes`): some of those on it have come from another works that has no time for them (`is_sent_on`), and have been through their pockets
already.
''','''lorry stands in the yard (`a_lorry_comes`): some of those on it have come from another works that has no time for them (`is_sent_on`), and have been through their pockets
already.

**The row behind the Intake.** Behind the wall there is no floor. A slot runs out over the shaft on a backbone of iron, and in it stand round plates no larger than a tray, and on each of
them somebody, with their bag and their hat, one behind the other. From there they can see what is done to the one in front. Four machines take off them whatever they have with them, each
its own sort (`ROW` in `bloom_mill/src/works.rs`), and behind the last of them they have two hands and nothing in them. Nothing that they wear is touched: hat, coat and shoes come off a
floor further down, in `strip`.

| | what it finds | where that was |
|---|---|---|
| `porter` | whatever they are holding, and the bag with everything in it | in their hands, over their shoulder |
| `magpie` | whatever shines, and the money | in their pockets, where it sees it through the cloth |
| `rattle` | whatever is small and loose | in the other pockets, until it lets go |
| `locks` | whatever nobody was to know of | behind a hatch in a shoulder, a forearm, a shin; in a lining; in a fist |

Where somebody has a thing follows from what it is and from who they are (`kept_in` in `life/mill/belongings.rs`): whoever is afraid, or sly, or has one thing that matters has more of it
behind a hatch. And a thing is itself all the way. The hammer that was in the bag is in the glove of the machine, lies on the belt as large as it is, with their number on it, and can be
taken off there like anything on a belt. It is theirs up to the second in which it is taken (`is_taken_off`), so whoever is let loose before that has it still.

The belt runs along behind the four, and ends before a fifth, who is a head behind a grille and says what it is worth (`is_bound_for`):

| | |
|---|---|
| up on a wire, into the Store | whatever somebody would give something for. It hangs there under their number, and anybody can buy it |
| the money box | money. It is in the till from then on, and on their page how much it was |
| the stove | letters, once he has read them; and what is dear to somebody and worth nothing |
| the crate | everything of whoever is kept for an owner (K), or has been paid for upstairs |
| a shelf | now and then something that one of the staff has taken a liking to. It is not written down |
| a flap in the floor | crusts, rags, and what is of no use to anybody |
| up on another wire, to the scales | somebody. A head that was in a bag gets a number of its own, and is weighed like anybody who comes |

Whoever cannot stand does not go through it, nor does a head or a limb by itself: they sink through the floor with the plate, as everybody does behind the row. Whoever is to be fetched goes
past the four without being touched, and gets back whatever is there still: off the belt, out of the crate, out of the Store, out of the till (`has_it_back`).

*What they do about it* (`life/mill/row.rs`). For half a minute each of them is next, and knows it, and does one thing about the one thing they mind most (`Parting`): begs for it, shuts a
hand on it, gives it to whoever stands behind them, throws it down the shaft so that nobody has it, says who gave it to them, or says nothing. Whoever has seen how it goes holds the rest out,
or hides it better. What went is in them afterwards (`Inside::lost`), and stays there if they get out (`Marks::pocket`): weeks later a hand goes to a pocket. If somebody has looked for the
thing upstairs, and has bought it, and puts it into their hand, that is over.
''')
sub('''somebody     the street door > weigh > receive > hang > THE LINE''','''somebody     the street door > weigh > porter > magpie > rattle > locks > receive > hang > THE LINE''')
sub('''pockets      strip > strip.store, the wire > Store
''','''their things porter, magpie, rattle, locks > row.belt > broker > broker.store, the wire > Store; the till, the stove, the crate, a shelf, the flap
             (and whoever was in somebody's bag: broker.hall, the other wire > weigh, like anybody)
coats        strip > strip.store, the wire > Store
''')
sub('''Heads ride in cups on two rings of their own (`ring21`, `ring28`), limbs lie on belts and slide down chutes, what goes far up goes by hoist, coats go along a wire and washing
along a rope: seven sorts of way (`Kind` in `bloom_mill/src/flow.rs`), a hundred and seventy-five of them in the municipal house and a hundred and sixty-nine in the black one. A''','''Heads ride in cups on two rings of their own (`ring21`, `ring28`), limbs lie on belts and slide down chutes, what goes far up goes by hoist, coats go along a wire and washing
along a rope, and behind the Intake people stand on plates that run in a slot: eight sorts of way (`Kind` in `bloom_mill/src/flow.rs`), a hundred and eighty-three of them in the municipal house and a hundred and seventy-seven in the black one. A''')
sub('''Thirty-five sorts of station.''','''Forty sorts of station.''')
sub('''| `receive`, *the tongue* | -7 | Usher''','''
**In the hall behind the counters: the row**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `porter`, *the porter* | the hall | Boots, of the staff | A hotel's porter who has grown together with his trolley. Six gloves go round on a rail over whoever stands in it; he asks "May I?", and takes what is in their hands, and the bag, and turns that out over a grating. | `one` One by one · `all` All of it at once · `hold` Whoever holds on · `carry` They carry it themselves · `back` Give back |
| `magpie`, *the magpie* | the hall | nobody | A bird of vertebrae and brass. It puts its head on one side, sees through the cloth what shines, and has it out with a beak that is a pair of tweezers. | `eye` By the eye · `magnet` By the magnet · `last` To the last one · `dear` What is it to you? · `nest` Turn the nest over |
| `rattle`, *the tremble* | the hall | nobody | The plate shakes, up and down, no further than a finger is thick, and trumpets of bone listen for the note at which something in a pocket answers. What lets go falls on a fan, and is swept together. | `softly` Softly · `quiet` Until it is quiet · `blow` In one blow · `note` One note · `listen` Only listen |
| `locks`, *the locksmith* | the hall | Tumbler, of the staff | Three rings of keys and a face that is a keyhole. A frame of brass is set between their shoulder blades, one of the keys fits, and drawers come out of their back like those of a sewing box. Behind the last drawer is one more. | `keys` Key after key · `ear` By ear · `bar` With the bar · `looked` The one they looked at · `shut` Shut again |
| `broker`, *the broker* | the hall | Broker, a head | A head behind a grille past which every single thing comes. It is held to the light, named, weighed, and sent where it is of use. | `piece` Piece by piece · `heap` In a heap · `aloud` Read aloud · `whose` Whose is this? · `back` Back upstairs |

**On Receiving (-7)**

| | where | who runs it | what it does, and to whom | what can be asked of it |
|---|---|---|---|---|
| `receive`, *the tongue* | -7 | Usher''')
sub('**In the street, and on Receiving (-7)**','**In the street**')
sub('''| Takes off them what they have on them and about them. All of it goes up to the Store along a wire, under their number. |''','''| Takes off them what they have on: hat, coat and shoes, and whatever has come into their pockets since. All of it goes up to the Store along a wire, under their number. |''')
sub('''There are eight to twelve of them, by how good a street it is.''','''There are ten to fourteen of them, by how good a street it is.''')
sub('''* take a head out of its cup, an arm off a belt, off a peg or off the washing line, a cube out of the wall, a basket with somebody's coat in it; the frame goes on without them,
  and it is written down that they are missing;
''','''* take a head out of its cup, an arm off a belt, off a peg or off the washing line, a cube out of the wall, a basket with somebody's coat in it, somebody's locket off the belt behind the row;
  the frame goes on without them, and it is written down that they are missing;
''')
sub('''* put something there: an arm between two others,''','''* give somebody back what was theirs. They have it, and know who has brought it; the next door they come to takes it off them again;
* put something there: whatever one likes on to the belt behind the row, an arm between two others,''')
sub('''Every lot has a page (`Ticket`, in `life/mill/ledger.rs`): the number, the name, the head they came with, who brought them, why, what was paid, what was ticked, and up to
fourteen things that were done, the last thing last.''','''Every lot has a page (`Ticket`, in `life/mill/ledger.rs`): the number, the name, the head they came with, who brought them, why, what was paid, what was ticked, up to
fourteen things that were done, the last thing last, and up to a dozen things that they had with them, and where each of those is now (`what_became_of_it`): that one can also ask the broker, or over the
counter.''')
sub('''**Something in the house: a wall, a stair, a machine moved.**''','''**Something that somebody may have with them.** Nothing: every item there is goes through the row. What a thing is to a machine that has never seen one is worked out from what it is for
(`sort_of`: a bottle is held upright, paper is read, somebody has a face), how large it is from its own model (`form_of`), and where they have it from both. For what does not come out right there
is one line to add in each of those.

**Something in the house: a wall, a stair, a machine moved.**''')
sub('''`life/mill/touched.rs` about bare hands, and `life/mill/whole_way.rs` goes along with one of them from beginning to end.''','''`life/mill/touched.rs` about bare hands, `life/mill/searched.rs` about the row and every single thing, and `life/mill/whole_way.rs` goes along with one of them from beginning to end.''')
sub('''godot --headless --path godot -- play drill=house_cage seed=5 culture=2 patience=400
```
''','''godot --headless --path godot -- play drill=house_cage seed=5 culture=2 patience=400
godot --headless --path godot -- play drill=intake_row,intake_town,intake_hands seed=5 culture=2 patience=400
```
''')
sub('''the third is the cage (`godot/scripts/drill_house.gd`).''','''the third is the cage (`godot/scripts/drill_house.gd`), the fourth the row behind the Intake, with a bag full of real things (`godot/scripts/drill_intake.gd`).''')
open(P,'w').write(s)
