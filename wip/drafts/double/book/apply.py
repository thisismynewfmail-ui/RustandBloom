# what the book has to say about it: python3 apply.py <the copy>
import sys
C=sys.argv[1]
p=C+'/docs/systems/machines-with-heads.md'
s=open(p).read()
def put(old,new):
    global s
    if new in s: return
    assert s.count(old)==1,(s.count(old),old[:80])
    s=s.replace(old,new)
put('''`bloom_godot/src/heads.rs`. Somebody made a second time: `life/double.rs`, with the words in `life/twins.rs` and the pieces in `droid/pieces.rs`; the page about that,
`bloom_godot/src/another.rs` and `godot/scripts/ui/another.gd`.''','''`bloom_godot/src/heads.rs`. Somebody made a second time: `life/double.rs`, with the words in `life/twins.rs` and the pieces in `droid/pieces.rs`; how those are drawn,
`bloom_godot/src/second.rs`; the page about that, `bloom_godot/src/another.rs` and `godot/scripts/ui/another.gd`.''')
put('''left touches the one on the right, at the same place and at the same moment, whether there is anybody there or not. A skull comes up out of the pot, then teeth, eyes, the shell,
a face, hair. Then a wire runs from the one neck to the other with eleven beads on it, and on the beads is what she remembers.
''','''left touches the one on the right, at the same place and at the same moment, whether there is anybody there or not. An iron skull comes up out of the pot, with teeth in it; it is
given two eyes, and from then on they look where hers look; the shell, plate by plate; hair, by the handful; and a face, painted stroke by stroke, the mouth last. Then a wire runs
from the one neck to the other with eleven beads on it, and on the beads is what she remembers. It takes about two and a half minutes.

**It is really her head** that comes together there, and not just any. `droid/pieces.rs` takes the one that it is going to be apart into the pieces it is made of: a skull, two
eyes, six plates of shell, fourteen bunches of hair, and the paint as strokes. The score of the station says where each piece is at every moment, on a tray, in the hand or at home, and how
much of the paint is on; `bloom_godot/src/second.rs` draws them there. When all of it is at home it is the head itself to the last corner, and so nobody sees the moment at which it
stops being pieces and opens its eyes.
''')
put('''**Where it is done** (`where_they_copy`): at the scrap works of the town, by the station (`life/mill/copies.rs`; for somebody who brings one of their own and takes both home
again, `life/mill/brought.rs`). Where there is no works with a copyist in it the factory does it, in the frames in which heads are woken, by the clock and by the same functions
(`the_copyists`). It goes on whether anybody looks or not. The player asks for it at a machine in the factory (the tab *Twice*) or at the copyist's own desk (*The form*); other
people come to it by themselves, rarely, at midnight (`would_have_another`).
''','''**Where it is done** (`where_they_copy`): at the scrap works of the town, by the station (`life/mill/copies.rs`; for somebody who brings one of their own and takes both home
again, `life/mill/brought.rs`). Where there is no works with a copyist in it the factory does it, in the frames in which heads are woken, by the clock and by the same functions
(`the_copyists`): there somebody puts the pieces on by hand. It goes on whether anybody looks or not. The player asks for it at a machine in the factory (the tab *Twice*) or at
the copyist's own desk (*The form*); other people come to it by themselves, rarely, at midnight (`would_have_another`), and take a morning off for it.

**From the desk to the cradle.** Whoever signs at the scales sends her in with the others, but before all those who have only been brought, for this one has been paid for. Whoever
has gone all the way down with her hands her in at the machine itself: she is on the cup that goes in there, and in the cradle within a minute or two. Nobody has the lever for good.
Whoever has nothing in hand on that floor comes over and minds it for as long as somebody sits in it (`who_minds_it`), and it goes as they are: to one it is a job, another cannot
bear it, and there are those who take their time over what hurts. For as long as one waits the page says why nobody has begun (`why_it_waits`).

**Whoever stands by has their hands free.** The lever stops everything in that second, and she is awake. One of the pads that hold her face can be opened, and then she need not look
(`a_pad_is_opened`). A finger on the wire stops a bead, and both of them pay for that (`the_wire_is_touched`). One can have the table go round once more at the end, with the light out
(`wants_them_turned`). And one can take the other one out in the middle of it, half finished: it can be brought back another day for the rest.

**Then both of them sit there and look at one**, for half a minute at the most, and there is no menu for it: whichever one picks up is the answer, and both have seen it
(`wait_to_be_chosen`). The other one is let go of, and comes up by herself on what she came on. Whoever has been *moved* sits there alone.
''')
put('''```bash
cargo test -p bloom_core -- life::doing life::attended life::double life::twins world::berths
godot --headless --path godot --fixed-fps 20 -- play drill=attended,attended_far,attended_by,attended_day,attended_cost seed=5 culture=2 patience=900 view=3
```
''','''```bash
cargo test -p bloom_core -- life::doing life::attended life::double life::twins life::mill::copies world::berths
godot --headless --path godot --fixed-fps 20 -- play drill=attended,attended_far,attended_by,attended_day,attended_cost seed=5 culture=2 patience=900 view=3
godot --headless --path godot -- play drill=double_house,double_below,double_half,double_kept,double_others seed=5 culture=2 patience=400
```
''')
put('''([machines that move](machines-that-move.md)).''','''([machines that move](machines-that-move.md)).

The third has somebody made a second time as one does it who has brought one of their own: the form line by line, each of the seven, where they are made and in the works; one stands
there, hears what is said, and goes home with whoever has come of it; the lever, the pad, the wire; half of it taken away, and the rest another day; the world put away in the middle
of it (`godot/scripts/drill_double.gd`). `tools/shot.sh out.png 960x540 res://scenes/main.tscn -- play drill=double_film out=/abs/strip.png culture=2` in a window makes a strip of it.''')
open(p,'w').write(s)
print('the page is as it should be')
