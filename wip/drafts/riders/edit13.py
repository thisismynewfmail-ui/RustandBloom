# the page of the documentation about those who have been made to go about: the two weapons, and the five bodies
import sys
ROOT=sys.argv[1]+'/'
def ed(f,*prs):
    p=ROOT+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('docs/systems/made-to-go-about.md',
 ("""**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`. The tests: `life/wrought/ridden.rs`.
""","""**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`; the two weapons, `life/wrought/trigger.rs` and `droid/wrought/weapon.rs`;
whoever goes about on another body, `life/wrought/beasts.rs` and `droid/wrought/borne.rs`. The tests: `life/wrought/ridden.rs`, `life/wrought/aimed.rs`, `life/wrought/walked.rs`.
"""),
 ("""## Do not

* Do not put her anywhere by hand:""","""## The two that have to agree

A sidearm and a longeye are weapons like any other ([weapons](weapons.md)): a piece out of the same table, with a barrel, an action and a load. Only the pull of the trigger is asked first, once, in one place, for whoever has it in their hand:
`Stage::before_the_barrel` says whom she sees before it, and what she makes of that (`Would`).

| in this order | |
|---|---|
| she is switched off, or there is no page about her | never: a thumb that is not hers does not reach |
| somebody who is not grown within two metres of the line | never, whoever has it, whoever pays, governor or none |
| nobody there, or a beast | yes |
| whoever has it was struck by that one, and pulls a second time within four seconds | yes |
| the longeye has not yet said the name of whom she sees, or not a second and a half ago | not yet: she says it first |
| her governor has been taken out | yes |
| she is fond of whoever that is (over .30) | no |
| they were born, have done nothing for twenty seconds, and her governor holds | no |

`No` is always said, never only a click: with a line for it (`BORN`, `CHILD`, `FOND`, and in answer to a second try `TWICE`), and in the sights the lid goes down over her eye. What she has seen, whom she has hit and whom she would not hit is written down (`she_has_hit`, `Seen`), and
comes back when they meet: she knows them. Whoever has had the governor taken out has a weapon that asks nobody; and one time in forty that is she herself (`HERSELF`), when whoever signed for her stands within fourteen metres.

What the weapon looks like is told by the piece itself: `print_of` packs class, model and casting into the number a weapon is saved by, so it is whole without a page. The iron, with everything on it that moves, comes out of the gunsmith's table
(`bloom_arms`, `parts/great.rs`); her arm is a second model on the same joints (`weapon::model`), out of the drawing of her own class. The one breaks at the elbow, the other has the slide for an elbow, the third is pumped; and whoever holds her holds her by the hand (`Points::palm`).

## Those who go about on another body

`borne::another` puts trunk and legs of a service body under her own head: new, in whichever of the twenty-four colours of the spray cans is nearest to hers, and without collar, chain, bell or rope (`Figure::free`). From then on she is somebody on the stage like anybody, `Droid::into` says by which page, and every question about her
(`able`, `go`, `may_strike`, what she is to do about the house) has its answer where it always had. What of hers is on it is hung there by its joint, for the player's eyes and for the likeness on a card alike: her own back, beaten until it fits; for a scout the two hoops her head hangs in; on the lids of the two baskets her own two hands (`Society::borne_by`).

| | what only she does | where |
|---|---|---|
| **hound** (`mutt`), in front on her own two hands | a blow of 2.4, and she may lay hold of whoever was born; of nobody who is not grown, and of nobody she is fond of: before those she stands between | `is_hers_to_hold`, `would_sooner_not`, `a_hound_looks_about` |
| | whoever holds something of somebody's out to her is taken to them (`Order::Seek`), and she waits when one falls behind | `is_shown_something` |
| | by night she is across the door, one night in nine across her old one; and a strange step within fourteen metres ends the sleep of whoever lies behind it | `lies_across_a_door`, `a_strange_step` |
| **burden** (`burro`) | twenty-four places. They open for whoever has her papers; anybody else has to bend her hands open for forty-five seconds, and she calls. She stops forty metres before a scrap works, and waits | `may_look_in`, `at_the_lids`, `a_burden_minds_the_way` |
| **scout** (`bead`) | goes where one points (`Order::Look`), up to sixty metres, looks round for four seconds and comes back and says whom she saw, up to six | `is_sent_to_look`, `what_she_saw` |
| **orderly** (`kidney`), with her own two hands | dresses whoever is worst within four metres, six a day; wounds knit 1.3 times as fast in a house with her in it | `an_orderly_looks_round`, `knits` |
| **a post, with hours** | the work of that body, out of its `jobs` | `droid/trade.rs` |

Townspeople have all of it as the player has: they take a hound along sooner than anything else that is theirs, more comes home with a burden behind them, whoever has a scout points, and nobody is fetched away in the dark who has a hound by them. For the player there is one key to point with (`Stage::points`): with something in one's hand that belongs to somebody it is held out to the hound, else it is the scout who goes and looks.

There are two sizes of such a body, and whoever was built for the docks gets the larger (`LARGE` in `droid/form.rs`).

## Do not

* Do not put her anywhere by hand:"""),
 ("""* Do not fetch her home with the carts. That she is not where one left her is the whole of it.
""","""* Do not fetch her home with the carts. That she is not where one left her is the whole of it.
* Do not ask her twice for one shot, and do not decide anywhere else whether she would: `before_the_barrel` is asked when the trigger is pulled, and what it says is carried along (`Before`).
* Do not hang anything round a neck that is somebody's own, and give nobody anything to whistle for her with.
"""),
 ("""`cargo test -p bloom_core -- life::wrought::ridden life::wrought::ride droid::wrought::roadster drive::`""","""`cargo test -p bloom_core -- life::wrought::ridden life::wrought::ride droid::wrought::roadster drive::`

`cargo test -p bloom_core -- life::wrought::aimed life::wrought::trigger droid::wrought::weapon`

`cargo test -p bloom_core -- life::wrought::walked life::wrought::beasts droid::wrought::borne life::sayso`"""),
)
ed('docs/systems/weapons.md',
 ("nobody comes by one by chance: [things with somebody in them](things-with-somebody-in-them.md)) |","nobody comes by one by chance: [things with somebody in them](things-with-somebody-in-them.md). Two of those have to agree before they go off: [made to go about](made-to-go-about.md)) |"),
)
# (the eight parts of the great works, at the end of the list of all parts, for whatever is saved by its place)
p=ROOT+'rust/crates/bloom_core/ledger/gun_parts.txt'
t=open(p).read()
if not t.endswith('\n'): t+='\n'
new=['forearm','forearm that breaks at the elbow','forearm of somebody built to lift','whole arm, palm up','eye under a hood','eye in a tube of brass','cup of china','cartridges in her hand']
if new[-1] not in t: open(p,'w').write(t+''.join(n+'\n' for n in new))
