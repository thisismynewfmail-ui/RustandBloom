# Lost cities, and those who were never lost

**Code:** `civ/history.rs` (`KEPT`, `Settlement::lost`, `Settlement::kept`, `keep_alight`), `civ/fallen.rs` (`plan_fallen`, `hearth`), `life/elders.rs` (the first meeting),
`civ/names.rs` (`elder`), `body/wardrobe.rs` (`elder`), `life/patter.rs` and `life/inkwell.rs` (what they say and write).
**Seen in the game:** seven cities of black stone in the wild, on nobody's map. In two or three of them the middle is swept and there are lamps lit.
On the map, once one has been there, those have an eye beside them: *A hidden people's town*.

## The idea

Somebody was here before the nine peoples, built in all their styles at once, and went. That is what everybody would say who has ever seen one of those walls;
hardly anybody has. In a few of them people have gone on sweeping, for whoever built it, who said that they would come back. They went inside to wait until it should
be over. The gates are open. Nobody has come in by them to say that it is, or what it was.

To the world they are places that ended. That is not a trick of the text but how it is written down: `ended` is set and the kind is `Ruin`, as for every
other lost city, so whatever asks who is alive (`living`), who is near (`neighbours`), where a road goes, whom the machines count or what a book may mention does not
come upon them. Only what has to know looks at `kept`.

## How it works

**Which.** `keep_alight` takes the two or three of them that lie some days' walk from the nearest town (not so near that somebody would have smelt the bread, nor so far that nobody ever will), and gives each thirty-six to fifty-two people. It has dice of its own: everything else in a world is where it
would have been. Somebody once saw a light, said so at home, and was not believed; that is in the chronicle. The only other trace is one clue in one book, letter
or wall somewhere (`LIVED_IN`), and reading it puts the place on the player's map as a rumour.

**The place.** `plan_fallen` lays the city out as it lays out all of them, and `hearth` says what of it is kept: the middle, the gates, and as many homes further out as it takes to find everybody a
bed. There the houses are whole and the streets are there; round about it is a ruin like the others. There are no signposts.

**The people** are made like everybody else (`settle_town`), with `Person::elder` set: names of their own and one of fourteen houses, each of which has something to look after; undyed cloth or black, long and
tied, with a band in the colour of the house. Their children are the same. They work, eat, marry, quarrel and die as people do. They send nobody
out, found nothing and build nothing (`midnight`), what they gather grows between their own ruins and not beyond the wall (`arrange`), and they talk of what they know: stairs, lamps, the gate. What lies on their tables was written there (`from_the_house`), and the stones over their dead have a name on them and no years (`KEPT_STONES`). What
they carry and what hangs in their gatehouses was made there too, by makers there are no others of (`Person::arms_of`), and on a bier in a house that is lived in lies what was laid on it
(`as_it_was` in `life/armoury.rs`). A language model is told who they are, and not about nine peoples (`prompt::who`; for whatever is written, `from_within`; for what stands over their doors, `ask_names`).

**The first from outside.** `first_met` happens to a city once, and `TownState::first` keeps who and when. It may be the player: whoever of them sees somebody they do not know comes over (`outsider` in `life/sense.rs`) and says what has been
ready to be said since before there were years. It has to be in the city: whoever runs into one of them out in the wood has not been there. Or explorers see smoke where there should be none (`seen_from`), their town sends somebody to say good day (`Aim::Call`), and it is
said to them. Either way it is in the newspapers, and from then on what happens there is news like any other (`heard_of`), there may be a pact and a road. They still build nothing: it is all there.

**Old worlds** have the lost cities they had, with nobody in them: which are lived in is settled when a world is made.

## Adding to it

* **A line:** `at_last` (the greeting), `from_outside`, `house_hello`, `house_talk`, `no_way_on`, `no_such_word` (of the machines) in `life/patter.rs`; for a stone `KEPT_STONES` in `life/inkwell.rs`.
* **A book of theirs:** a title and its paragraphs at the end of `KEPT_BOOKS`. A name, or something to wear, goes into `names::ELDER` or `wardrobe::elder`.
* **Something only they do:** ask `Person::elder` of a person, `kept` of a place.

## Do not

* let anybody hear of them by accident. Whoever lists places asks `living`, and whoever passes on news asks `heard_of`; the test reads some thousands of pages to see.
* have them know of anybody else. The test reads theirs as well.

## Tests

`cargo test -p bloom_core life::elders civ::fallen civ::history`.
