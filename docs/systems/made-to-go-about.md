# Made to go about

**Code:** how anybody gets what is theirs, `life/wrought/given.rs`; the roadster, `life/wrought/ride.rs`, and what she looks like, `droid/wrought/roadster.rs`. The tests: `life/wrought/ridden.rs`.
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

## Do not

* Do not put her anywhere by hand: `a_roadster` makes the vehicle, and `Stage::is_given` calls it.
* Do not lift her head out of it, and do not take her apart for the iron. A hammer breaks her up like any other, and then she lies there and has lost nothing but the wheels (`is_broken_out_of`).
* Nobody under eighteen rides her, has her or is told anything about her but "That's not for you."
* Do not fetch her home with the carts. That she is not where one left her is the whole of it.

## Tests

`cargo test -p bloom_core -- life::wrought::ridden life::wrought::ride droid::wrought::roadster drive::`
