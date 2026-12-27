# What is done to an android, and what comes of it

**Code:** `life/iron.rs` (the blow: what it costs, what it opens, what it takes off), `life/spark.rs` (everything afterwards: what
goes on inside, what they say, what lies in the road, who may raise a hand, what the street does), `sound/arms/iron.rs` (what one
hears of it). **On the screen:** the rows of `IRON` and `seizure` in `anim/reel.rs`, `shorts` in `bloom_godot/src/blaze.rs`,
`_rent` in `godot/scripts/blaze.gd`, the last part of `godot/scripts/blaze_mixes.gd`, `_pool` in `godot/scripts/fx.gd`,
`iron` and `_grille` in `godot/scripts/arms_noise.gd`, the tint in `godot/shaders/stain.gdshader`.

## The idea

A blow goes into a part, and what it costs is what that part is still worth. Nothing in an android festers, and nothing closes again
by itself. So there is no wound to be written down: there is a part that is a little worse than it was, for good, until somebody
at a works makes it better.

Two things are not like that. **A joint** has something pulling at it, and for a moment it remembers how much: that is how a limb
comes off. And **current** is not done to a part at all. It is done to whoever is in there.

`Person::suffer` is the one door, for whoever was made and for whoever was born. Nobody else calls `Body::take`.

## The blow (`Droid::struck`)

1. **Which part.** `Droid::part_at` goes by where its own joints are: a loader has its shoulders where other people have their hats.
   What is not there cannot be hit; it goes into what is behind it (`Droid::found`).
2. **What it is cased in** (`Skin`, by the class of the *part*). `Skin::gives` is what each kind of harm is worth against it, and
   `bites` what that kind is worth against iron at all.

   | | blades | clubs, hammers | lead | fire | acid | frost |
   |---|---|---|---|---|---|---|
   | porcelain (nandroid) | takes flakes off | shatters | holes, and pieces round the hole | little: it was fired once already | little | goes at the next touch |
   | lacquer (fembot) | shows for ever | cracks | holes | blisters | eats the coats | |
   | casting (basic) | | cracks along a line | holes | | | |
   | plate (labour) | skates | dents | stops some of it | blackens | gets into the bolts | slower than the rest |
   | sheet (service) | opens it | buckles | holes | | goes through | |

3. **What it opens.** Lead, points and rays leave holes (`Limb::holes`), and it runs out of those. In the trunk one of them may find the
   cell. On the head it loosens the governor a little: that sits just behind the eyes.
4. **Whether it holds** (`comes_apart`). What pulls at a joint is added up in `Wires::strain`, which is as good as gone after three
   seconds: a load of shot is one good tug. A joint holds as long as what hangs from it is any good. The neck is a joint like any
   other; whoever loses the trunk is a head on the ground, and awake.
5. **Whether anybody is still in.** A knock on the head is some seconds of darkness (`Droid::boot`). The end is a head at nought.

What is frozen through (`Body::chill`) is worth half as much against a blow, whoever made it.

## Current (`SEIZES`)

There is a line for each class: how long it has hold of them, how much of that is a matter of will, how much of it puts the light out,
what it leaves behind.

| | while it has hold of them | when it lets go |
|---|---|---|
| basic | stops where it stands | dark, still standing; begins again at the beginning, and says how many seconds are missing |
| fembot | fights it, and loses by how well she has herself in hand | on her feet, if it was only once |
| nandroid | rigid, on her toes, every joint running, for longer than anybody cares to watch | comes down like something that has been dropped; limbs that will not answer; a voice in pieces for minutes |
| labour | hm | turns round. Slowly |
| service | everything it does, all at once, round and round | |

The order matters: **nobody is out while it has hold of them.** `Wires::fit` runs first, and only then `boot`. However often it is
done and with whatever, `fit` is never more than `LONGEST`, and all of it comes to an end.

A nandroid does not forget that sound. `never_forgets` sees to how deep it goes, `knows_that_sound` to its not wearing off, and
`hears_that` to what it does to her when somebody lets one crackle at the other end of the street.

## Afterwards (`Wires`)

`Body::wires` is there as long as something is the matter, and is not written down when nothing is. Nobody who was born has one.

| in it | what it is | how it ends |
|---|---|---|
| `fit`, `grip`, `after`, `slack` | the current | by itself, in seconds |
| `garble` | the voice | by itself, in minutes (`SEIZES`, `mends`) |
| `torn` | the end of a cable, spitting | the valves shut: `SHUT` |
| `smoulder` | what has caught in there, and goes on when the flames are out | burns out: `OUT`; or somebody puts their hand in |
| `low`, `plugs`, `holes` | how much has run out, and what somebody has stopped up | an oil can, or a works |
| `drain` | a hole in the cell: it is off when the charge is | another cell |
| `enough`, `by` | how much of this it has had, and whose hand it was | very slowly |
| `off` | what has come away and is not lying anywhere yet | see below |

Everything that goes by itself is worked out for any length of time at once (`Droid::run`, `Wires::burnt`), so an hour out of sight
comes to the same as an hour of being looked at. What runs out runs out by the hour (`Person::seep`), and what runs dry is slow
(`hale`) and grinds at night.

**Nothing is ever lost.** `Droid::take` gives the limb to `Wires::off`, and there it stays until somebody has put it somewhere: in sight
`Stage::shed` lets it fall where they stand; out of sight `Society::gather_up` puts it in its owner's own bag, if there is a hand
left to do that with, and `put_back` puts it on again some night. What lies in the road twitches for up to a minute (`Stage::quick`
says how much, for whoever draws its fingers).

## What they do about it (`answers`)

What they are like, as far as the governor lets them. `Society::may_strike` is asked before anybody who was made raises a hand to
somebody who was born: not as long as `govern` holds, and not until there has been `enough`. A guard may; and nobody has written
their own kind into it, nor animals. Until then they turn round and look; or give in; or cower; or run. And nobody has written
anything into it about what is in somebody's *hand*: whoever is strong enough may close their own round it (`takes_it_away`).

`steps_between`: there are those who cannot see somebody set upon and stay where they are. They stand in front of them
(`React::Shield`), and whatever was coming finds them first (`shielded`).

## The street (`crowd`, `takes_it`)

Everybody who sees it makes up their own mind, once: by how they feel about whoever it is, how much they feel for anybody, and what
is hard in them. Some shout, and come and help when there is no current in it any more; some laugh; most look somewhere else. Nobody
who is not grown laughs. The watch asks whose it is. Whoever is made themselves looks, and goes on looking, and has a little less
patience left.

What it comes to in law is in `wrong_iron`: one's own is nobody's business, somebody else's has to be paid for (`Deed::Broke`), and there
is no line in the book for one that is nobody's. When the head is at nought everybody who knew it hears (`all_who_knew`).

## From here to the screen

`Event::Rent` is told **before** the `Strike` it belongs to: it says what they are cased in and whether that has given, and by it the
scripts know that there is nobody there who bleeds. `Event::Leak` has the colour of whatever it is. The slider for blood has nothing to say
about oil. While `Woe::fit` is more than nothing the body goes through its row of `IRON` again and again. What flashes goes through
`waver`, and there is a third as much of it for whoever has turned flicker down.

The names of the noises are in the head of `sound/arms/iron.rs`. Every class has a voice that comes out of a grille, and a human throat
is never asked for.

## Adding to it

* **A new kind of harm:** a line in `bites`, one in `Skin::gives` for whatever it is good against, one in `tears` if it pulls. The table in
  `iron::tests::what_each_weapon_does_to_each_of_them` prints what comes of it.
* **A new thing that goes wrong inside:** a field in `Wires`, what makes it pass off in `settle` or in `Droid::run`, and a place in `quiet`.
  If it can be looked at once an hour it must come to the same as twenty times a second.
* **More for them to say:** the tables in `life/spark.rs` have a line for each class. Whole words; `voice` breaks them.
* **A voice that is speaking for one of them:** give it to `spark::voice(text, person, dice)` last of all.

## Do not

* Do not write to the `Body` of an android. `Droid::shadow` writes all of it again from what there is; only `shock limp alight acid
  chill ring` and `wires` are its own.
* Do not take a limb off with `Droid::take` and drop it by hand while something else might be doing so. `Droid::let_go` puts it
  where it will be seen to.
* Do not let anything that goes on for a time depend on somebody looking.

## Tests

`cargo test -p bloom_core -- life::iron life::spark sound::arms::iron`: every harm on every class at every part; the table by weapon; a
limb off is one lump, and there are as many in the world as before, in sight and out of it; the longest seizure ends; nothing
bleeds, festers or heals; what the street does; and that nothing the simulation tells is dropped between it and the scripts.
