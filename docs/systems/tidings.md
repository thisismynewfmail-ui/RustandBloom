# What the player is told

**Code:** `life/tidings.rs`; on its way out, `happenings` in `bloom_godot/src/play.rs` and `faces` in
`bloom_godot/src/dash.rs`; on the screen, `godot/scripts/ui/notes.gd`, and `godot/scripts/ui/hud.gd` for names and
bubbles.
**Seen in the game:** the lines at the upper left, what is said below them, names over people's heads, the dots on the
small map.

## The idea

A line at the edge of the picture is only the telling of something. Nothing is decided here, and nothing may be told that
the player could not have noticed or heard: their own blows, what is handed to them, what the town they are standing in is
talking about, a shadow going over when they are out of doors to see it.

## How it works

`Stage::toast(tone, words)` leaves an `Event::Toast`; `happenings` hands it to `godot/scripts/fx.gd`, and `Hud.toast` puts
it at the upper left. The `Tone` says what sort of line it is, and `KINDS` in `godot/scripts/ui/notes.gd` gives each sort
its picture and colours:

| `Tone` | For | Picture |
|---|---|---|
| `Word` | what is simply so: a town that is on the map now, a message, a room that has become a business | a cog |
| `Gift` | something comes to the player: a present, coins, the day's takings, a calf | a parcel |
| `Harm` | a blow given or taken, being taken hold of, somebody carried off | a pistol |
| `News` | what the town is talking about | a newspaper |
| `Omen` | nobody could say what it was | an eye |
| `Warn` | it cannot be done, or had better not be: seen stealing, arrested, the bell | a triangle |

A line stays nine seconds. Said again while it is there, it is not written twice: it gets a number.

* **News.** `hear_news` looks at what `Society` has found `notable` in the town the player is in, and tells one thing at a
  time: not what is older than three hours of the world, not what the player had a part in, and nothing that happened
  before they came.
* **Blows.** `say_blow` puts into words what the player does and what is done to them, and has some for every kind of harm there
  is, in both directions. What others do to one another they can see. One shot is one line, however many pellets there were
  in it and whoever else stood in the way; what comes in a stream, a flame or a machine gun, is told when it begins and then
  every few seconds (`tells`); and what goes on burning by itself is nobody's blow.
* **Omens.** `forebode`, when a raid has really set out for where the player is, and only under the open sky.
* **Names.** `called` is how the player would call somebody: by name if either knows the other a little, otherwise by what
  they are ("the baker"). Use it in every line about a person.
* **What somebody is about.** `Stage::doing` says it in two or three words: on fire or dazed before anything else, then
  what they are doing about it (running, hands up, after the player), a weapon they are turning over, and only then what
  they had meant to do today. `faces` lists everybody near enough to be told apart: name, doing, health, whether they are
  after the player. The bridge leaves out whoever is behind a wall. Names over heads and the dots on the small map come
  from this.

**What is said** is not a toast. `Hud.said` puts a bubble over the head of whoever says it, and `Notes.hear` writes it
down below the other lines, in blue-green, if it is said to the player or near enough to be overheard. Whoever is struck in
the middle of it gets no further (`broken_off`).

## Adding to it

**Something to tell.** From a `Stage`, `self.toast(Tone::Gift, "...")`. From a script,
`game.hud.toast("...", "gift", "coin")`: the sort of line by the name `Tone::name` gives it, and, if its own picture will
not do, another painted icon.

**Something the town talks about.** Not a toast: a `News` in `notable`. Whoever is there is told of it, and it goes into
the newspaper. A `Deed` that weighs enough gets there by itself ([memory of events](memory-of-events.md)).

**An omen.** A line in `OMENS`. It has to be something one would notice standing in a street at night.

**A sort of line.**

1. A variant at the end of `Tone`, and its name in `Tone::name`, in the same order.
2. A line by that name in `KINDS` in `godot/scripts/ui/notes.gd`: its painted icon, the light down its left edge, what is
   behind it at the left and at the right, its letters.
3. One of them in the list for `log=1` in `_photograph` in `godot/scripts/game.gd`, and look at it beside the others.

**Something somebody can be seen doing.** An arm in `Stage::doing`: what has hold of them first (their body, then `React`), then what
they have in mind (`doing` in `life/society.rs`). Three words at most: it stands under a name in the street.

## Do not

* tell what nobody told them. A murder nobody saw is not news.
* write more than two lines of 300 units. What takes longer is a window, or somebody saying it.
* leave a decision behind a toast: a player who looks away misses it.

## Tests

`cargo test -p bloom_core life::tidings`: news is told once and in turn; a blow can be told, with every kind of harm, and one
shot is one line; a face has a name once one knows it; one can see what has hold of somebody; shootings get about.
