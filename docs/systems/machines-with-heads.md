# Machines that run on somebody's head

**Code:** the one door by which any of them is asked for something, `life/doing.rs`; what a day of it does to whoever is in there, `life/attended.rs`; which piece of furniture is
which machine, `world/berths.rs`. The machines themselves, a file for each beginning with *head_*, and the collar they share, `bloom_mill/src/station/throat.rs`. Drawn by
`bloom_godot/src/heads.rs`. Somebody made a second time: `life/double.rs`, with the words in `life/twins.rs` and the pieces in `droid/pieces.rs`; how those are drawn,
`bloom_godot/src/second.rs`; the page about that, `bloom_godot/src/another.rs` and `godot/scripts/ui/another.gd`.
**Seen in the game:** in any street of Meridian or Kurogane after dark. A till that opens its hand under yours; a signal that lets one across; a lamp that bends down a little and
goes along as far as the corner. A glass bell is found in rich houses of every people.

## The idea

A head thinks, sees, hears and speaks, and runs for a month on what a kettle uses in a morning. So people have put heads where they used to put clerks, clocks and lamps. For a
long time that was a shelf with a collar on it. Then it was found that they work better if they are given back the one limb that the work wants: the till a hand, the lamp a neck,
the post on the corner a finger. Whoever is in there has got something to do things with again, and it is not theirs, and it does nothing else.

So such a thing is a [machine that moves](machines-that-move.md) like those in the [scrap works](scrap-works.md), with a rig, a habit and a score for everything it can do, and it
is used in the same way by everybody. **Nothing happens at one of them that cannot be seen**: the price is said when the hand has turned the thing over, and the lamp burns when
what climbs her neck has got to the top.

Three rules hold for all of them (`bloom_mill/src/station/throat.rs`).

* **The limb obeys the head, the collar obeys the house.** How somebody feels changes how her hand moves. It never changes whether the collar holds.
* **The limb is taken first and given last.** Coming out it dies before the neck is free; going in it moves before the face does.
* **Nothing is used without something being seen to serve.**

## The eleven

| | where it stands | what it has been given back | what is its own (besides the seven they all share) |
|---|---|---|---|
| `lamp`, *attended light* | one street lamp in five or so | a neck, and lids. The light is struck behind her skull and comes out through her eyes and between the leaves that shut over her | `lit` Light · `dawn` Out at dawn · `pull` Pull the chain · `after` Look after somebody · `keys` Look for something · `warn` Warn · `thief` Unscrewed |
| `signal`, *attended signal* | where two streets cross | two arms with blades at the end of them, folded before the chest when nobody comes | `stop` Stop · `go` Go · `hold` Hold · `slow` See somebody over · `hit` Run into · `pull` Pull the lever · `empty` Nobody in it |
| `post`, *question post* | markets, squares | one finger, that tells the truth, and a needle that goes over a map | `way` Ask the way · `hour` Ask the time · `map` Look at the map · `lost` Something it does not know · `twice` Ask again · `always` Is it always like this? · `empty` Ask, and there is nobody |
| `terminal`, *attended terminal* | libraries, offices, banks, the watch | a mouth: forty type bars for teeth. What they strike comes out under her chin | `sum` What has been taken? · `way` Is it a good house? · `staff` Who is on the books? · `find` Look for somebody · `none` Look for nobody · `print` Have it printed · `file` File · `empty` Nobody in it |
| `till`, *attended till* | shops | one hand, that turns things over, rings a coin and counts change. The drawer goes right through her every time it opens | `price` What is it worth? · `naught` Hold out an empty hand · `sale` Pay · `short` Pay too little · `refuse` Be refused · `thief` Take something · `count` Cash up · `empty` Nobody in it |
| `niche`, *answering box* | beside a front door, of whoever can afford it | a face that is let see out: ribs that open when somebody rings, two ears, a flap for everybody who may be at home | `answer` Ring · `nobody` Ring, and nobody comes · `refuse` Not to you · `lie` Nobody, it has been told to say · `friend` Somebody it knows · `night` At night · `empty` Ring, and it is empty |
| `fortune`, *fortune box* | arcades, casinos, the pavement of a night street | two hands that hold her from behind and shut her eyes for her; and a card | `tell` A coin · `ninth` The ninth · `broke` No coin · `stuck` The coin sticks · `small` For a child · `empty` Nobody in it |
| `bell`, *glass bell* | rich houses, museums, any people | breath, so that the glass mists; and two wires to the corners of her mouth, drawn for as long as somebody looks | `look` Look at it · `close` Put your ear to it · `tap` Tap the glass · `dust` Dust it · `guest` Show it to a guest · `witness` Do something before it · `wind` Wind it · `empty` Nobody in it |
| `rack`, *head rack* | the factory, the scrap works, evidence rooms, pawnbrokers | none of theirs. What runs along before them with a lamp and one long finger is the house's. Six to a chest | `read` Look them over · `chosen` That one · `passed` Not that one · `price` Mark down · `sold` Sold · `look` The drawers |
| `frame`, *waking frame* | where they are made | none either. Something like a heron stands behind each of the three and lifts their lids | `again` Once more · `test` Try the face · `study` Read the last one |
| `heap`, *heap of heads* | the yard of a scrap works, behind a pawnbroker's, on ground that is nobody's | none. Eight leads look for whichever neck they can find | `thrown` Throw one on · `look` Look closely · `settle` It settles |

What stands in the room is only its **foot** (`world/goods/heads.rs`): the trunk, the mast, whatever never moves. It is built into the ground like any furniture, is what one sees
from the far end of the street, and lies everywhere a finger's breadth inside what the machine has there itself. `make_of` in `world/berths.rs` says which machine has been grown
on to which piece, `spec_of` which one of that make: pale or black by the people, and patched up where the street is poor.

## The collar

A gullet, a ring that looks for the slot in the neck, three fingers of bone round the jaw, a plug that rises into the throat, two leads with oil beating in them, and a bead that
says whether there is anybody. It is the same everywhere, and so are the first seven things that any of them can do (`SHARED`): `in`, `out`, `torn` (all at once), `dark` and
`wake` (the switch at the nape), `mend` (somebody sees to the contacts) and `wiped` (somebody wipes her face). A machine writes only what its own limb does meanwhile (`Limb`).

`Manner` is how a mood moves: whoever is glad goes all the way, whoever is afraid goes too far and keeps close to her own face, and whoever has given up stops half way, and then
the house finishes it. `alive` is what every collar does by itself all the time.

## Who is in them

When a world begins there is somebody in half of the lamps, on many of the racks and in a few of everything else (`people_the_places` in `life/comedown.rs`, and
[another page](androids-carried.md)). After everybody else, with dice of their own, so that nobody who is there is anybody else for it, come those without whom there would be
nobody in most of the tills (`and_more`). Then there is somebody awake

* in **two of three** of the tills, terminals, answering boxes, question posts, fortune boxes and signals where there are people about who want something of them: in a shop or an
  office in which somebody works, beside a door behind which somebody lives, and in the street (`AT_WORK`, `wanted_there`);
* and in a town or a capital in two glass bells and two waking frames at the least, if there are so many (`TO_BE_SEEN`).

No town has more of them for that than one to every eight who are there (`FOR_EVERY`), nor so many that there would be more who were made than were born; where that is not
enough, every sort has its share of it. In a world with the seed 5 these are some three hundred and sixty people of seventeen thousand. In its two capitals somebody sits in 14 of
23 tills, 19 of 32 terminals, 7 of 10 answering boxes, 8 of 12 posts, 6 of 9 fortune boxes and 11 of 19 signals; before, it was 3, 1, 0, 0, 2 and 6. (What is left empty is for
whoever the player finds, or stands where nobody works.)

A world that was put away before there were so many has them once, when it is next opened (`manned` in `save.rs`). **Nobody is ever put where somebody has been taken out.** From
now on those places are written down until there is somebody in them again (`emptied` in `save.rs`, `Roll::left` in `life/berth.rs`). In a world from before that one goes by
those who are gone: if somebody who belongs to a house is not in anything any more, nobody new comes into that house; and if it is somebody out of the street, only into what the
player has never been near.

## How a use of one goes

It is the same whether the player asks, a customer with a coin, somebody who has lost their way, or whoever is in there and has thought of it by herself.

1. **Somebody asks**: `asks`, or `asks_there` for one place out of several. Whether anybody is in it, whether they are awake, whether the shop is open and whether she will serve
   just this one is looked at here; and so is how old somebody is: for whoever is not grown there are only the things in `HARMLESS`, in which nobody is touched.
2. **It is settled at once** what it costs, who has it, and who remembers it. The coin has changed hands, and both of them have had to do with one another. So nothing is lost if
   the player walks away.
3. **It begins** (`begins_with`), or waits. One thing at a time, and one that waits; whoever comes third is thought of in place of whoever came second. What cannot wait is in
   `AT_ONCE`: being put in or taken out, a stop at the crossing, a thief.
4. **What comes of it comes when the limb has done it** (`mind_doing`, `comes_of_it`). The score says at which second that is, and `After` what it is: she says something, one
   reads something for oneself, the lamp burns, a page or a card is held out, somebody inside has heard the bell and comes down, a hand has come down on a hand. Whoever has gone
   more than six metres away meanwhile has nothing of it.
5. **It is drawn** from the same few numbers (`Doing`). They go to the screen with everything else, `bloom_godot/src/heads.rs` writes the same score, and keeps the clocks that
   nobody else need know: since when somebody has been standing before it, how long ago the one beside her was taken. Within twelve metres it is worked out for every picture,
   further off a few times a second, and beyond that there is the foot; but a lamp and a signal are seen from the end of the street.

None of this is ever saved. Where somebody is, and what was paid, is settled in the moment, and a world that is opened again finds its tills and lamps at rest. How one *stands*
is worked out anew each time (`how_they_stand`): is the shop shut, who may cross, which face has come forward, has the glass been wound.

**The player** has it by the key: a till is paid at, a post is asked the way, a bell is rung. If one speaks to whoever is in it, the talk window has a chip for everything that
one can have done there (`BUTTONS`, `to_be_had_of`), as well as somebody to talk to; for some of them one has to have a say in it (`THEIRS`). Wiping her face and seeing to her
contacts is anybody's to do (`SEEN_TO`), if they can reach that high.

**Everybody else** does it on foot, by themselves, and all day long. Whoever has bought or eaten something goes up to the till and pays there (`pays_at`), at the counter or
before they go (`before_they_go`), and so does whoever comes in where that costs something (`steps_to_come_in`); some want to know first what it comes to. Whoever does not know
the way asks at the post (`steps_to_the_post`). Whoever visits rings (`steps_to_the_bell`), and at a house that is open to everybody some do as well: strangers, and whoever knows
whoever is in the box (`some_ring_first`). Most of those who come to read or to learn ask the terminal first, and so do many strangers (`steps_to_the_files`); others have it look
something up before they go. Some of those who come to a scrap works look into the heap by the gate (`some_look_into_the_heap`). A buyer has them come forward on the rack, one
after the other, and says which (`has_them_come_forward`). Whoever comes past stops at one now and then without wanting anything, looks into a heap, holds something out to the
till (`somebody_stops_at_it`).

**Whoever comes past outside**, or stands about there, and has a moment, remembers something now and then: steps into the shop for some trifle and pays for it, goes in to ask the
terminal, or rings and asks whether so-and-so is at home. It is one of them every half hour or hour for each till, terminal and box that is near, and only while the house is open
(`somebody_comes_in_for_it`). And where people have the choice they sooner go where there is somebody in the till or among the files, for there they are seen to at once, whoever
has gone home (`pick_place` in `life/society.rs`).

**Whoever works or lives where one stands** has something to do about it every half hour, or every other hour (`somebody_sees_to_it`): looks something up or files it, tries a
face in the frame, takes a cloth to the glass, goes over those on a rack, turns over what lies in a heap, counts out the till before the shop shuts. It is whoever is nearest and
can be spared, and they go back to their bench afterwards. Towards evening whoever goes round with the lamps finds the switch of one that has gone out, and in a house whoever
works there does, once a day (`somebody_finds_the_switch`); and once a day somebody of the house winds the glass (`somebody_winds_it`).

What anybody asks goes by who they are, what they are about and what they have in their hand (`would_put`), and it is never what was asked of it last. Whoever cannot get at it
does what they have come for without it. Nobody looks through all the people for any of this: it is looked at once a second for those that are near, and what is not due yet costs
nothing.

And they do things of their own. A till has seen a hand in the drawer, and a
signal holds up a cart that has not stopped for it. A lamp looks after somebody as far as the corner, and a pace further; a signal lets one across
who walks up to it, now and then also when nothing is coming; the box beside a door knows whoever lives there when they come home, and does not ask who that is
(`somebody_comes_home`). Whoever waits in a waking frame is put out when the house shuts, and somebody wakes them when it opens. Out of sight none of that is played: the same comes
of it by arithmetic, as with everything ([carried](androids-carried.md)).

**The words** are each machine's own (`LINES` in its file) and otherwise those of `life/doing.rs`. She says what is so, and now and then something of her own after it, which is
never against what she has just said. A fortune is one of eight plates. There is a ninth. It is black, and one time in thirty it comes, and what stands on it is true
(`truth_about`).

What a year of it does to somebody, who is in which of them in the first place, and what other people do about it, is on [another page](androids-carried.md). Of whatever there is
in a town that nobody at all is in, the town orders somebody first (`where_somebody_is_wanted`), and the scrap works sends them.

## Made a second time

On the floor where the scrap works makes things stands **the copyist** (`bloom_mill/src/station/copyist.rs`, and what it does in `bloom_mill/src/station/copyist_score.rs`). A
head is held in the left cradle, awake, and turned to look at a pot on the right in which there is nobody yet. From one beam hang two equal arms: whatever touches the one on the
left touches the one on the right, at the same place and at the same moment, whether there is anybody there or not. An iron skull comes up out of the pot, with teeth in it; it is
given two eyes, and from then on they look where hers look; the shell, plate by plate; hair, by the handful; and a face, painted stroke by stroke, the mouth last. Then a wire runs
from the one neck to the other with eleven beads on it, and on the beads is what she remembers. It takes about two and a half minutes.

**It is really her head** that comes together there. `droid/pieces.rs` takes the one that it is going to be apart into what it is made of: a skull, two eyes, six plates of
shell, fourteen bunches of hair, and a face as the strokes in which it is painted. The score of the station says where each piece is at every moment, on a tray, in the hand
or at home, and how much of the paint is on; `bloom_godot/src/second.rs` draws them there. When all of it is at home it is the head itself, to the last corner, and nobody
sees the moment at which it stops being pieces and opens its eyes.

![Twelve moments of it, from the pot to the open eyes, from where one stands who has brought her](../img/android_twice.jpg)

It has the same collar as all the others, and is a station of the works as well; so it stands in both tables. What it can do besides the seven:

| | on the form | |
|---|---|---|
| `true` | A true copy | all that she is and all that she remembers. Nobody tells it |
| `gentle` | Without the pain | the worst of it is cut out on the way. She keeps hers |
| `knows` | One that knows what it is | it is told before anything else that it is the second |
| `other` | Into another head | of another make, or one that somebody has brought. It looks for its own for a while |
| `voice` | The voice, for something else | nine sentences that are really hers, in a box. There is nobody in it |
| `part` | Unfinished | as far as has been paid for. It is woken all the same, and does not know what day it is |
| `moved` | Moved into a new head | nothing is moved. When the new one has been called by her name, the old one is switched off behind everybody's back, and goes down the mouth |
| `turn` | Once round, in the dark | lights out, once and a half round, lights on. The tickets hang as they please |

The first seven are `Kind` in `life/double.rs`. What wants doing is filled in (`Form`), paid for (`copy_price`: never less than what it would fetch, so that nobody lives by it),
and goes by thirteen steps (`Beat`) from the cradle to the first minute afterwards.

**From the first bead on there is somebody** (`double_begins`): in the dark, with nothing in them. Each bead gives them all that she remembers up to that day. When they open
their eyes (`double_opens_its_eyes`) they were sitting *over there*, a moment ago. From then on there are two, each with a number in the books, dice of their own, and nothing in
common but everything that has ever happened to them. The copy has all her ties, and nobody has one to it.

**What can go wrong** goes wrong for good (`Ill`): it has a scar that she has not, it shuts one eye when it means to smile, one memory has rolled away over the floor and neither
of them has it any more. How likely that is follows from how frightened she is, and whose hand is on the lever.

**Nobody asks her.** There is no line for that on the form. If somebody does all the same (`asks_her`), she answers, and two of the things that she may say count.

**What becomes of the two.** For a minute they say the same thing at the same moment, until one of them keeps quiet; that is the first difference between them. Then she goes back
to where she was and the other one goes home with whoever has paid (`double_goes_home`). It may find out that it is the second, or has been told, or thinks that it was moved
(`Twin`). Whoever has known her for years has the other one before them, who says good morning to them, and has half of what they had for her, and something else besides
(`sees_double`). A house pays for one lamp over one desk: if both do the same work there, one of them is spare, and spare ones go where spare ones go (`one_too_many`). And one in
twenty who have paid for *moved* understand in time what that means, and take both (`would_take_both`).

**Where it is done** (`where_they_copy`): at the scrap works of the town, by the station (`life/mill/copies.rs`; for somebody who brings one of their own and takes both home
again, `life/mill/brought.rs`). Where there is no works with a copyist in it the factory does it, in the frames in which heads are woken, by the clock and by the same functions
(`the_copyists`): there somebody puts the pieces on by hand. It goes on whether anybody looks or not. The player asks for it at a machine in the factory (the tab *Twice*) or at
the copyist's own desk (*The form*); other people come to it by themselves, rarely, at midnight (`would_have_another`), and take a morning off for it.

**From the desk to the cradle.** Whoever has gone all the way down with her hands her in at the machine itself: she is on the cup that goes in there, and in the cradle within
a minute or two. If she is still up in the hall when it is signed she goes in over the scales, before all those who have only been brought, for this one has been paid for.
Nobody has the lever for good. Whoever has nothing in hand on that floor comes over and minds it for as long as somebody sits in it (`who_minds_it`), and it goes as they are:
to one it is a job, another cannot bear it, and there are those who take their time over what hurts. For as long as one waits the page says why nobody has begun
(`why_it_waits`).

**Whoever stands by has their hands free.** The lever stops everything in that second, and she is awake. One of the pads that hold her face can be opened, and then she need not look
(`a_pad_is_opened`). A finger on the wire stops a bead, and both of them pay for that (`the_wire_is_touched`). One can have the table go round once more at the end, with the light out
(`wants_them_turned`). And one can take the other one out in the middle of it, half finished: it can be brought back another day for the rest.

**Then both of them sit there and look at one**, for half a minute at the most, and there is no menu for it: whichever one picks up is the answer, and both have seen it
(`wait_to_be_chosen`). The other one is let go of, and comes up by herself on what she came on. Whoever has been *moved* sits there alone; and if one picks her up there and then,
nobody else comes up, and the rest of her can be called for at the counter (`nobody_else_comes_up`).

## Adding to it

**Something else one of them can do.** A line at the end of its options in its file, and an arm in its score, with a `Serve` at the second at which it has served. In
`life/doing.rs`: how long it takes as a rule (`TIMES`), what it costs and says (`asks_there`); in `BUTTONS` if one can ask for it in the talk window, in `THEIRS` if not everybody
may, in `HARMLESS` only if nobody is touched by it. `every_button_does_what_it_says` tries it.

**Another machine.** Its file in `bloom_mill/src/station` with `with_shared!`, and in `ALL`; its foot in `world/goods/heads.rs` with a seat beside it; a line at the end of
`props!`; then `trade_of`, `make_of` and `kind_of` in `world/berths.rs`. Where such things stand, [the places of androids](androids-places.md) says. If the scrap works is to put
heads into it, the Gardener has to know its pot (`Job::kind` in `bloom_mill/src/station/graft.rs`).

**Something else that everybody does with them.** Give them a step (`life/live.rs`) that ends in `asks`, and the same outcome where nobody looks.

## Do not

* put into a script what one of them does. It is used by people whom nobody sees.
* let anything be had before the limb has done it, or paid for after it.
* move a head that sits in one. Where she is, is where the machine has her just then (`place` in `bloom_godot/src/heads.rs`); the simulation has put her in, or taken her out,
  long before the last finger has shut or opened.
* have two on one collar, or write that the copy *is* her. They are two people.
* let a child do more with one than is in `HARMLESS`: look at it, ask it the way or the hour, ring at a door.

## Tests

```bash
cargo test -p bloom_core -- life::doing life::attended life::double life::twins life::mill::copies world::berths
godot --headless --path godot --fixed-fps 20 -- play drill=attended,attended_far,attended_by,attended_day,attended_cost seed=5 culture=2 patience=900 view=3
godot --headless --path godot -- play drill=double_house,double_below,double_half,double_kept,double_others seed=5 culture=2 patience=400
```

`attended_day hours=17` is a day in a town, from one corner to the next, in which nobody is told to do anything. It counts what all of them are asked for (`used` in
`heads_ready`, from `Stage::used_so_far`), and it is red if fewer than nine sorts of the eleven have been about something, or if people have not gone up to the tills, the
terminals and the answering boxes many times. The same without a picture and in a few minutes:
`TRIAL=street CULTURE=3 FROM=7 HOURS=17 cargo test -p bloom_core -- life::doing::tests::a_day_in_a_town --nocapture`. How many of each there are in every town, and what it costs
to have them, is said by the two tests in `life/comedown.rs` that are only run when they are asked for (`-- --ignored how_many_there_are what_it_costs`).

The first goes through everything that can be asked of any of them, by anybody: it is paid for at once and said at its second, whoever walks off has nothing, a customer is answered
as the player is, somebody is taken out in the middle of it, six of them in one street cost next to nothing. The second does it with real keys in a real street
(`godot/scripts/drill_attended.gd`). `attended_album out=/somewhere` makes two pictures of each of them at work, in a window. To look at one by itself: `mode=mill make=till`
([machines that move](machines-that-move.md)).

The third has somebody made a second time as one does it who has brought one of their own: the form line by line, each of the seven, where they are made and in the works; one stands
there, hears what is said, and goes home with whoever has come of it; the lever, the pad, the wire; half of it taken away, and the rest another day; the world put away in the middle
of it (`godot/scripts/drill_double.gd`). `tools/shot.sh out.png 960x540 res://scenes/main.tscn -- play drill=double_film out=/abs/strip.png culture=2` in a window makes a strip of it.
