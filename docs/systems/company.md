# Company and solitude

**Code:** `life/presence.rs`.
**Seen in the game:** F2 page *Mind* (*Sociable*, *Had enough*), and under the needs of whoever is chosen in F6.

This page is about how much of other people somebody can take. Those who walk with the player are on
[the map, travelling, and who comes along](map.md).

Two meters pull against each other:

| Meter | Fills | Empties |
|---|---|---|
| `need.company` | with people | alone |
| `crowded` | with every face in view | alone |

`Social::of(person, ..)` turns temperament and persona tags into six numbers: `warm` (0 a hermit,
1 never better than in a crowd), `fill` and `ease` (how fast `crowded` runs up and down), `pine`
(how fast being alone tells), `loud` (how loudly they would say so) and `room` (metres they like to
have round them). Strangers weigh most; those they love, hardly at all.

* **Too much:** `crowded` feeds boredom and temper, adds a sense to the nervous system and pulls
  toward `Goal::Solitude`: they leave, and look for a spot nobody can see (`hideaway`).
* **Too little:** `lonesome`. The quiet mutter and hug themselves; the loud call down the street,
  and whoever hears may answer or tell them to be quiet (`heed`). `Goal::Chat` and `Court` win more
  often, and they go where there were people last time.
* **Not clumping:** `give_room` steps away from an elbow in the ribs; `mixed` does the same sums
  for people out of sight.
* **Those who were made** are company to whoever thinks of them as somebody, somebody too near for whoever they make uneasy, and furniture to
  the rest (`counts_as`, [what people make of androids](androids-and-people.md)). They tire of nobody themselves.

A gothic fifteen-year-old has had enough of a room full of strangers in well under an hour. The
life of the party lasts a whole evening, and is calling out of the window after a day alone.

## Adding to it

**A persona with a social life of its own:** a line in `WORDS`: the tag, how much warmer or colder
it makes them, how much louder or quieter. To have people born with it, add it in `folk::persona`,
and if it should show in the wardrobe, in `folk::style_tags`.

**Something that should be good or bad company** (a cat, a crowd at a hanging): add to the load in
`mix`, for people on the stage, *and* in `mixed`, for people who are not. The two must agree, or
people change character when the player walks away.

## Tests

`cargo test -p bloom_core life::presence`. For how people stand about in a real town:
`cargo run --release --example hearts -- 5 0 town 3 11` prints the distance to the nearest
neighbour and who is in a press of five or more, and why.
