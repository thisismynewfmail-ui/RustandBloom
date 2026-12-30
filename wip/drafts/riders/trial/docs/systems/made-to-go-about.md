# Made to go about

**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`; the two weapons, `life/wrought/trigger.rs` and `droid/wrought/weapon.rs`;
whoever goes about on another body, `life/wrought/beasts.rs` and `droid/wrought/borne.rs`. The tests: `life/wrought/ridden.rs`, `life/wrought/aimed.rs`, `life/wrought/walked.rs`.
**Seen in the game:** in creative mode, in the bag, on the page *Great works*: take one, and it stands there.

## The idea

What [has been made out of somebody](things-with-somebody-in-them.md) goes into a bag, most of it. This page is about the others: those who go about by themselves, on two wheels or on another body, and those that have
to agree before anything happens. For the world each of them is what it has always known: a bicycle, a dog, a donkey, a rifle. The page about her (`Wrought`) says who she is, and here stands only what she has that others of that kind have not.

## How somebody gets one

`Society::is_handed` and, where somebody is there to see it, `Stage::is_given`: what can be carried goes into the bag, and whatever there is no room for lies on the ground (`Given::Bag`, `Ground`); whoever has another body stands beside them and
goes along (`Beside`); whoever is on wheels leans there (`Leans`). `is_fetched_home` is the same for townspeople whom nobody sees doing it, and puts the wheels at the kerb nearest to their door. Nobody else puts anybody anywhere.

One cannot have in a bag what goes about by itself. Where things are laid out to be chosen from there lies a slip in its place (`given::slip`): it has its name, its likeness and its card, and whoever takes it has the thing standing before them (`has_one_made`).

## The roadster

`Make::Roadster` is a make like any other (`life/drive/makes.rs`), and stands in [the fleet](carts-and-boats.md) with an owner, a place and a basket. The page and the vehicle have the same number (`Vehicle::wrought`), and she is at `Berth::Rig`. What is different:

| | | where |
|---|---|---|
| **whose arms those are** says how fast it is, how heavy, and how much goes on behind | basic 8.6 m/s, 15 kg, room for 6; fembot 9.4, 14, 4, and sees 18 m instead of 13; nandroid 9.0, 13, 4, and is the first away; labour 7.4, 34, 16; the rest 8.0, 17, 9 | `Vehicle::built` |
| **she pushes** | a quarter faster still, by as much as she cares to for whoever rides her | `flat_out` |
| **her eyes are the lamp** | she opens them when it gets dark; the key for the lantern asks her to shut them | `she_has_a_say`, `she_shuts_her_eyes` |
| **she calls**, where others ring | | `she_calls_out` |
| **she has the brake** | for whoever steps into the road before her, if she cares to (over .4); eight seconds against whoever has no business on her; and forty metres before a scrap works, for good | `what_she_sees_ahead` |
| **she feels the road** | what hits a wall from 4 m/s on costs her what a fall costs; and she stays where she is, for her head is a part of the frame | `it_goes_through_her` |
| **by night she goes home** | to the door of whoever gave her up, until she has liked whoever has her for five days on end. Nobody sees her go. In the morning they open, and there she leans | `they_slip_away`, `where_she_leans`, `she_stands_at_the_door` |

When she is frightened she folds her hands more firmly, and one feels it in the steering. When nobody pedals, the wheels tick, and what they tick are [her eight notes](things-with-somebody-in-them.md).

`she_has_a_say` comes after whoever drives has said what they want (`Vehicle::want`) and before the wheels turn, for the player and for townspeople alike, so nobody drives past her.

What she looks like is drawn in pieces (`Drawn::shape`), because it turns in pieces: the frame, the fork with everything that goes round with it, a wheel, the crank, a pedal. Two arms run side by side from the crank up to the steering, bent by as much as they are too long for the
way (`reaching`), and both hands are shut round the collar in which it turns, one over the other. Over the wheels lie the caps of her shoulders. Everything that is not her is plain iron. Her head is drawn as heads are, and `NECK` says where.
Where the bars, the saddle and the pedals are, and how large the wheels, stands once, as numbers at the top of that file; the vehicle is measured by it.

## The two that have to agree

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

* Do not put her anywhere by hand: `a_roadster` makes the vehicle, and `Stage::is_given` calls it.
* Do not lift her head out of it, and do not take her apart for the iron. A hammer breaks her up like any other, and then she lies there and has lost nothing but the wheels (`is_broken_out_of`).
* Nobody under eighteen rides her, has her or is told anything about her but "That's not for you."
* Do not fetch her home with the carts. That she is not where one left her is the whole of it.
* Do not ask her twice for one shot, and do not decide anywhere else whether she would: `before_the_barrel` is asked when the trigger is pulled, and what it says is carried along (`Before`).
* Do not hang anything round a neck that is somebody's own, and give nobody anything to whistle for her with.

## Tests

`cargo test -p bloom_core -- life::wrought::ridden life::wrought::ride droid::wrought::roadster drive::`

`cargo test -p bloom_core -- life::wrought::aimed life::wrought::trigger droid::wrought::weapon`

`cargo test -p bloom_core -- life::wrought::walked life::wrought::beasts droid::wrought::borne life::sayso`
