## What one can do there

Everything is done through the same functions by which the house does it to itself. A lever is a lever, whoever has it in their hand; what is different is that somebody may have something to say about it, and that whoever is in the thing has seen who pulled. And **nothing on any page is refused without a sentence**: a function that will not do it returns why.

| where | page | what is behind it |
|---|---|---|
| the scales in the Intake | `godot/scripts/ui/works_intake.gd` | `life/mill/desk.rs` for everybody, `life/mill/bargain.rs` for whoever has a form before them |
| the counter and the racks of the Store | `godot/scripts/ui/works_store.gd` | `life/mill/shop.rs`, `life/mill/bargain.rs` |
| the desk before a station | `godot/scripts/ui/works_desk.gd` | `life/mill/own_hands.rs` |
| the wall of drums on the first floor down, or the files upstairs | `godot/scripts/ui/works_tally.gd` | `life/mill/wall.rs` |
| the map (M), *Places*, a reclamation area | `godot/scripts/ui/works_house.gd` draws the house beside it | `works_known` in `bloom_godot/src/works_pages.rs` |

They all go through `bloom_godot/src/works_pages.rs`, and what they have in common is in `godot/scripts/ui/works_page.gd` and `godot/scripts/ui/works_iron.gd`.

**The Intake.** One puts somebody on the scales, or a part out of the bag, and there are four ways of leaving them there (`Way`): *for money*; *for a new one* out of the window of the works in the same town, and the difference is paid; *without a name*, for nothing, and then there is no ticket either; or *kept*, for a day up to a fortnight. What may be ticked is on the board by the door and costs extra (`BOARD`): off before the fire, the days here cut out, nobody is shown them, whole and not in parts, so much a day for keeping. One writes down a reason and signs. What one is given is one's half of the ticket.

**The Store** has eight boards (`BOARDS`): parts, heads, whole, cubes, plates, metal, clothes, odds. Everything has a number on it, and the card says what it was before it was a thing: off whom, who signed, which machine had it. The price comes down by a seventh, or it does not, three times a day. An arm can be tried on whoever stands beside one.

**A desk.** The levers are what the station can do (its options), and one that will not go down has a pin in it and says why. The dial is how slowly it is done, which is in the score, and she feels it. The handle pulls. *Hold* stops it in the middle with whoever is in it, and lets it go on from there. The red one stops the whole floor; nobody is asked first, and nobody can take it out of one's hand. When something is between its teeth there are three ways of dealing with that (`JAM`): the bar, which goes through whatever is there and costs whoever is in it a grade; turning it back; or ringing for somebody. While one stands at a desk the house does nothing at that station by itself. Whoever has the lever there may not have it: the exact ones do not let a stranger near it before he has come on three days, and those from whom one has let somebody get away do not either.

**The counting-house.** Ask the wall for a name, a number, what they looked like or whose they were. The drums run through everybody who has ever come over the scales, which takes as long as it takes, and where there is no current they do not turn at all (`Search`). Beside that is the drawing of the house with everybody in it as a point that moves; and there one can object (form nine), have more asked of a shift or less, pull the hooter, stop a floor or all of it, throw one of the mains, leave something in an envelope so that somebody is off before it begins, and close the books.

**With one's bare hands** (`life/mill/touch.rs`, `life/mill/loose.rs`; what one points at is known to `bloom_godot/src/works_hand.rs`, because by now it has swung to one side):

* read the plate of whoever goes by: their number, their letter, how they are;
* undo somebody's cuffs. They come down on their feet, if they have any, and run for the street or stay behind one. Whoever works on that floor and likes it comes after them, has them by the wrists, and holds them until a frame comes by with nobody in it;
* take a head out of its cup, an arm off a belt, off a peg or off the washing line, a cube out of the wall, a basket with somebody's coat in it; the frame goes on without them, and it is written down that they are missing;
* put something there: an arm between two others, a head into a cup that goes by empty, somebody without legs into an empty frame. The house does not ask who that was. It reads the zinc;
* hold on to an empty frame that goes by, or be caught by one if one jumps up among the hooks, and go where it goes, along the gallery, out over the shaft, down past every floor. One can tear oneself loose.

## The ledger; and having somebody back

Every lot has a page (`Ticket`, in `life/mill/ledger.rs`): the number, the name, the head they came with, who brought them, why, what was paid, what was ticked, and up to fourteen things that were done, the last thing last. A number is given once in the whole world, so half a ticket is enough to find somebody by, whoever has it (`lot_on` in `life/mill/slips.rs`; what is printed there are things one can carry, lose and find). A limb that has come off has the number of whoever it came off. When there are more than nine hundred pages in a house those go of whom nothing is left there, the oldest first.

What has been found is a `Card`: where they are, how much there is of them, what comes next and in about how many seconds, where the rest of them has got to, and what it would cost. That is what was paid for them and a third on top, less for what has gone in the meantime, a coin for every day up to thirty, and thirty-eight more if they are to be put together again out of whatever has their number on it. `Still` says how things stand: hanging, kept, pressed, built in, gone with somebody, or ended. As long as it is not the last of these, somebody can be had back: a hanger is called up, the bell rings, and they stand on the scales. After that the ledger says when it was over, and that is all it says.

An objection is granted now and then, oftener on some grounds than on others (`GROUNDS`), and it stands nowhere on which. It stops everything for three days.

