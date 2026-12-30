# Those who work in the great works

In the great works of the two capitals nobody works who has been put together out of what came in, as in the works of a town ([scrap-works](scrap-works.md)). Twelve makes were drawn for these houses, and are found nowhere else: in no
shop, in no street, on no heap, on no peg. When one of them is worn out it goes up the Line like anybody.

| who | what they are | where | what they want |
|---|---|---|---|
| the Matron, twice | rides under the ceiling, on a spine of four metres; a hood with a lamp in it, a head under that, six arms | before the queue on the street floor; between the two tracks of the ring of Receiving | to be thanked |
| the Glassmen, twelve | two metres and a half of rod, and a looking-glass for a face | at the levers; two are always being mended | that one looks |
| the Tappers, sixteen | a trolley as large as a cat, with an ear and a hammer | on the Line's own rails | an answer |
| Fetch, twice | a hound with a padded clamp for a muzzle | across the top step; in the lane | that they run again |
| the Pointsman | hangs by a wheel, a lever grown into each of eight arms | under the roof | the night on which nobody answers |
| the Tuner | a ring of ribs, four batons, eight ear trumpets | round the mast, under the wheels | one night without a wrong note |
| the Tailor | a coat hanger on lazy tongs, five tapes, a sheet with a drawing | along the right wall | to hear that it suits them |
| Underfoot, four | a tray under the floor, with twelve fingers | under the galleries | somebody who stays |
| the Notary, twice | a writing desk for a chest, a rack with six faces | beside the last door; beside the scales | a sentence he has not had yet |
| the Barrows, eight | a sack barrow that stands up by itself | one to a storey | to be asked how far it is |
| the Two | one trunk, two heads, three arms, and the arms are the right one's | before the fires | the left one to be forgiven, the right one that the left one looks |
| the Foreman | the cabin over the middle of the hall: six windows with lids, four legs, two arms | there | that the books balance |

They are of four sorts. **On foot** go four of them (`droid/staff.rs` draws them; `droid/labor.rs`, `droid/misc.rs` and `droid/basic.rs` say what they are like): they are in the crew of the house like anybody, twenty-four and no more. **Parts of the
house** are six, each a station with a real head in it (`bloom_mill/src/station/matron.rs`, `bloom_mill/src/station/tailor.rs`, `bloom_mill/src/station/tuner.rs`, `bloom_mill/src/station/points.rs`, `bloom_mill/src/station/two.rs`, `bloom_mill/src/station/foreman.rs`); three of these ride on a rail of their own, and what they have in common is in
`bloom_mill/src/station/matron_kit.rs` (the twenty-three drawings that the Tailor has are in `bloom_mill/src/station/tailor_sheet.rs`). **Nobody** is in the other two (`bloom_mill/src/station/tapper.rs`, `bloom_mill/src/station/underfoot.rs`): the picture moves them.

## Where they are

`life/mill/staff.rs` has a list of who works where in a great house: post, make, storey, names and manners in the one house and in the other, and which levers are whose. A place that is empty is filled in the night
(`Society::fills_a_great_house`). Whoever has a lever is asked for by it (`has_a_great_lever`): a Glassman may have three at a time, for he is only wanted while it goes down.

Where somebody is who rides is four numbers in the books (`life/mill/riders.rs`, `Rider`): from where to where on the rail, since when, and because of whom. Everybody who wants to know where that is works it out from these and the works'
clock: whoever draws it, whoever hears it speak, whoever looks for the nearest of them. When they have got there they begin a job of their station about somebody who is **not** in it: the job has no token, and says who it is about in
`Task::near`.

Whoever's head is put into one of these bodies becomes like it, in nine nights (`Rider::like_the_body`): for the first she weeps, for the second she combs, and then she asks for a name.

## What they live on

That somebody is afraid of them (`Ways::fed`, `Rider::fed`): it goes up by what they cause, and down by the hour. Whoever is hungry takes what hurts and what lasts (`life/mill/taste.rs`, `Humour::leans`), haunts whoever is afraid, and does not
hurry; whoever has had enough is bored. They have favourites and keep them, on every floor, to the end. And it matters whether one looks (`life/mill/staff_seen.rs`, `Eyes`): whoever is stared at does it for whoever stares, and whoever has just been
looked away from is quick about it. That is the only mercy a visitor has.

## When somebody is loose

`life/mill/hunt.rs`. Fetch lies on the top step and lets them come as far as the daylight, and says how many metres it is, and nothing else. Whoever hangs there is asked which way they went, and one tells, one lies, and one has had their
eyes shut: Fetch goes where it has been told. Whoever stands still over the plates is had by the heel. Then they are walked back by the wrist, past everybody. It is written down, and goes on in a world that is opened again.

Whoever has let somebody down there, and is seen, is taken by the collar and put out into the street, and may come back tomorrow. Nobody is hurt by that, and it never happens in creative mode.

## Their words

`life/mill/staff_words.rs` has a table for each of them who talks, with the same twenty-four moments in each, and another for the black house, where it is a word, or what stands on a card; and what those who hang there say about all of
them. The Glassman has one word, Fetch has numbers, and there is nobody in the others who could say anything. What they say at their stations is with the stations.

## How it is seen

`bloom_godot/src/works_staff.rs`: whoever rides is put where they are in every picture, turned to whoever it is about; and has hold of nobody: their hands go by where that one hangs just then (`beside`). What taps goes to the frame that
the simulation has named; what is under the floor goes a step behind whoever walks there. The Glassman's face is painted anew from the face of whoever it is held before, as that one looks at this very moment (`Puppet::wears`,
`droid::staff::worn`), and the last one stays in it for a minute; if nobody else is there it is one's own.

To look at them without a great house: `WITH=staff` before the game. Then those on foot work in the works of any town in which nobody has been counted yet, and the trial hall (`bloom_godot/src/mill_hall.rs`) has whoever rides, and whatever taps.
