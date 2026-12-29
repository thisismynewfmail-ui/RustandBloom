# The great machines

**Code:** in `rust/crates/bloom_mill/src/station`: `rust/crates/bloom_mill/src/station/regulator.rs` (the Tongue),
`rust/crates/bloom_mill/src/station/tower.rs` (Monday and Tuesday), `rust/crates/bloom_mill/src/station/two.rs` (the Two),
`rust/crates/bloom_mill/src/station/points.rs` (the Pointsman), `rust/crates/bloom_mill/src/station/old.rs` (the old lady),
`rust/crates/bloom_mill/src/station/hat.rs` (what she wears) and `rust/crates/bloom_mill/src/station/stand.rs` (the rolls). What they
have in common is in `rust/crates/bloom_mill/src/station/tower_kit.rs`: the beat, a frame that comes to them wherever the rail runs, and
a few shapes that are too large for a bay.
**Seen without the game:** `great`, an example of the same crate; see "Looking at them".

## The idea

They are [machines that move](machines-that-move.md) like all the others, with a rig, a habit and a score. Three things are different.

**They are too large to stand in a bay.** Somebody is as high as a shoe of Monday's. So each of them has a form that can be told from
all the others at fifty metres by its outline alone, against fire: a head on four legs whose jaw falls, two who lean out over a rail, a
cage on a mast, a furnace with four eyes, a hat. And close by there is somebody in it, or a head that runs it, at the height of one's
own, with a lamp.

**They do not wait for anybody.** What is heavy in a great house strikes on the same beats whether anybody lies under it or not. A
machine in a bay begins when somebody comes; Monday goes on, and whoever is brought to her is rolled in between two blows. So a habit
asks which beat of the house it is (`Now::beat`, through `beat` in the kit), and a score asks on which one it began (`Job::beat`,
`first`) and when the next one comes that it has to wait for (`next`). Then nobody can see where the one ends and the other begins. Where nobody
tells them a beat, they count by how long they have run.

**What leaves one is laid before the next.** Tuesday's bar is as long as the first of the rolls expects, what the first lets out is what the
second takes in, and whoever is let down into the hat is from then on in the old lady. Sizes that two of them have to agree on are said once,
by a function: `comes_out` in the towers, `lets_in` and `lets_out` in the rolls.

## What each does

| id | who | what it does by itself | what it does with somebody |
|---|---|---|---|
| `regulator` | the Tongue, in the round window | with nobody in it a motor swings the yoke, and it limps | they hang under the pivot and go there and back once in two beats; an iron at their heels touches a leaf of copper at either end, and that is the beat |
| `tower` | Monday (`Spec::long` 1), Tuesday (2) | falls on every eighth beat, she on 0, he on 4 | two blows or three, eight beats apart, and turned in between; a brick, or a bar with three hoops; or it is let down slowly; or it stops a thumb's breadth over them |
| `two` | the Two, before the fires | look after the heads that go by over there | hold on to somebody until their own head is over the slot (`Job::much`: how much of a minute that is) |
| `points` | the Pointsman, under the wheels | turns to whoever goes by, every four beats | a lever for each of eight gates (`Job::place`); two who hang side by side are asked which of them it is to be |
| `old` | the old lady | breathes, once in eight beats, and one sees it by the seams | a head is posted, face to the hall; and she is tapped, for forty beats, while everybody turns their back, she and her companion as well |
| `lantern` | beside her neck | burns; shuts its leaves while she is tapped | |
| `hat` | on her throat, over the roofs | burns | one lid shuts over them before the other opens under them |
| `stand` | five in a row (`Spec::long` 1 to 5) | turn, a notch a beat | what is done to them is done where nobody sees it; they come out flatter, and look back |

## Adding to one of them

1. An option goes to the **end** of its list: they are saved by their place as well as by their id. It wants a row in
   `life/mill/taste.rs` (who among the staff likes to do that) and lines in `LINES`.
2. Whatever is heavy strikes on a beat: ask `next` for the second. `mill check` counts, and wants eight in ten.
3. If the habit does something by the beat and the score has to do otherwise, take the part over with `Score::mine` for the whole of
   the score, and write down everything it does in between (`It::alone` in the towers is an example).
4. What is heard of them with nobody there is in `rust/crates/bloom_mill/src/heard.rs`: parts that nothing is seen of, whose only use is that they are listened to,
   go past a mark in the moment in which something strikes.

5. Let something go wrong in it now and then: a hand that slips, a bolt that sits fast, somebody who goes up with the die and is let fall.
   The dice of the score say so (`Score::dice`), and nothing heavy leaves its beat for it. Whoever stands there for a quarter of an hour sees
   eight people go through it; a test wants at least three ways among them.

## Looking at them

`rust/crates/bloom_mill/examples/great.rs` draws them without the game: `great out.png tower:1#brick t=24.9 beside=-3,0,-5.6,150` is Monday, somebody
who sits under her, and somebody who stands beside it, by whom one sees how large that is. Several names are several machines on one beat
(`tower:1 tower:2@16,0,0`), `house=1` is the black house, `seed=` somebody else, `grain=0.13` what one sees from far off. It wants a folder of
dolls in `DOLLS`; the example `doll` of `bloom_core` makes them.

It also says things: with `cues=1` what is heard and done, and on which beat; with `through=1` which part of a machine goes through whoever is in
it, and from when to when. What holds them is among that. Whatever else is there has to be mended: `mill check` does not look for it.

## Do not

* Do not draw out the time of a score to fit a queue. Three blows that fall between the beats are worse than somebody who waits.
* Do not make one of them larger by scaling it. A bolt is as large as a hand, a rail is 1.05 m high, a door is a door: that is by what one
  sees how large the rest is.
* Do not let a hand of theirs go to a face. They take somebody by the shoulder, the wrist, the collar, the shoe.

## Tests

`cargo test -p bloom_mill -- station::` goes through all of them. In each file there is one that says what must never go wrong there: that
whoever hangs in the window is at the one side at every even beat; that the lid is shut before the floor opens; that nobody is let go
before both of them are there.
