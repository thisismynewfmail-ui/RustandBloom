# 61 · Behind the Intake: the row that takes everything off them (from 29 December, 08:25)

**THE USER, 29 December, 08:17, binding: (what was asked for: notes/50_asked_for.md)**
(what was asked for: notes/50_asked_for.md)
(what was asked for: notes/50_asked_for.md)
(what was asked for: notes/50_asked_for.md)

What is there so far is one bench a floor down (`strip`, "lost property"), that does all of it at once, once they hang on the rail. It stays: from now on it is there for what they have ON (hat, coat, scarf, shoes). What they
have WITH them (in their hands, in the bag, in their pockets, in the drawers of their casing, their money) is taken off them in the new row, at once behind the Intake, before anything else is done to them.

Everything else in the house stays as it is and looks as it does ((what was asked for: notes/50_asked_for.md), (what was asked for: notes/50_asked_for.md)). This is an addition.

## 1. The row

Where: on the ground floor, in the hall over the shaft, at once behind the back wall of the Intake (the bays 3 to 8 of that floor have no machine in them; the player gets there through the yard and the strips of black rubber, without a
key). Whoever has been weighed goes through the wall at the end of the lane and does not sink with the plate at once any more: they stand in the row first, one behind the other, and each sees what is done to the one before them. Behind the
last machine the plate takes them down to the tongue (`receive`), as before. Only if that hall really cannot take it: on -7, between the tongue and the cloakroom.

They come STANDING, on a round plate, feet together in a shoe of felt, a cuff at each wrist when the machine wants one. Five machines, ids for ever:

| id | what people there call it | takes | made by |
|---|---|---|---|
| `porter` | *the porter* | what they hold in their hands, and the bag with whatever is large in it | porter |
| `magpie` | *the magpie* | whatever shines: money, keys, medals, watches, needles, small tools | porter |
| `rattle` | *the tremble* | whatever is loose and small: they are shaken, standing, until nothing rattles any more | locks |
| `locks` | *the locksmith* | whatever they have hidden: the drawers and hatches of their casing (between the shoulder blades, in the forearm, in the shin), a letter in the lining, what is in the closed fist | locks |
| `broker` | *the broker* | nothing off anybody: every single thing the four have taken comes past it, is taken up, looked at, named, weighed, given the number of whoever it was, and sent where it goes | locks |

Names may be bettered if one of them exists already as a post or a machine; ids are decided by you in the first quarter of an hour and written down HERE (section 7), then they stand.

**Porter**: a hotel porter who has grown together with his trolley: a rail of brass and vertebrae with six or eight arms on it that are not from the same person, gloves white once, a cap on a peg where there is no head. Most polite. "May
I?" It opens hands finger by finger, for some hold on; takes the strap over the shoulder; hangs the bag on a hook, turns it out over a grating: every real thing in it falls, one by one, and is caught or is not. **Magpie**: a neck of vertebrae
two metres long, a beak of brass, an eye that is a jeweller's glass, a nest behind it of thousands of other people's keys, spectacles, watches, medals, that grows with the number the game keeps (`Now::state`). It cocks its head, hops along
its rail, sees something shine, has it. A crown of magnets on a boom besides: keys and coins strain toward it in the pocket, then fly. **The tremble**: four padded jaws, an eccentric shaft with a flywheel, ear trumpets that turn and listen;
it begins softly, finds the pitch at which whatever they have still got begins to rattle, stays there; things drop through the grating between their feet; it listens; it is quiet; it begins again. Their teeth chatter, their voice shakes,
lamps flicker. **The locksmith**: a crab of picks and a carousel of three hundred keys, a stethoscope of bone; it finds a seam in the casing that they said was not there, tries key after key, the hatch springs open, drawers come out on little rails one behind the other
like the drawers of a sewing box, are turned over, tapped at the back, pushed in again, or left hanging. What they had hidden there is what they would have liked to keep. **The broker**: a head runs it (`Runs::Heads(1)`), built in behind a
grille between two pans; a tongue of leather brings it the things, six thin arms hold each to the light, an eyeglass comes down, a stamp, a string with the number; and it has throats: the Store, the money box, the stove for paper (letters
are read first, aloud, not always to the end), the crate for whoever is only kept, the staff's own shelf.

That is a sketch, not an order: make each of them stranger, more exact and more terrible than that, and each unlike the others. Mechanical horror after Giger: ribs, vertebrae, tendons of cable, bone and black oil, and over it the manners of a good hotel.
Two houses, two builds: Meridian pale enamel, brass, porcelain numbers, municipal (house 0); Kurogane black iron, bone, tar (house 1); three variants each, as with all the others.

**Options** (four to six each, each a different sequence and not the same one with another word; `name` and `about` in the tone of the others). Beginnings: porter: one by one · all of it at once · hold on (whoever does not let go) · carry it for them (they may carry the bag themselves
as far as the grating) · give back. Magpie: by the eye · by the magnet · to the last button · what does it cost you (it takes the one thing they look at) · turn the nest over. Tremble: softly · until it is quiet · in one blow · listen only. Locksmith: key after key · by ear · with the bar ·
only the one they looked at · shut again. Broker: piece by piece · in a heap · read aloud · whose is this (the thing is held up before the row and somebody has to say) · back upstairs. They fit what the game can really do: section 3.

**What nobody has**: whoever has nothing of that sort is through in a few seconds, and the machine has a way of its own of finding nothing (it is disappointed, it does not believe it, it looks once more). A machine reads off `Job::things` what is there. Trunks without a head, loads and heads by
themselves do not come through here (a trunk goes past to the tongue as before).

## 2. Decency, absolute, for every picture

They are grown adults, dressed, and stay dressed: nothing they wear is opened, lifted, torn or taken off in this row (that is `strip`, a floor down, and there it is hat, coat and shoes). Pockets are gone into with a beak, a hook, a magnet, never with a
hand under anything. No hand, hose or arm of a machine goes to a mouth, a chest, a lap, between legs or under a hem; hatches are between the shoulder blades, in a forearm, in a shin, never in front. Knees and ankles together, skirts hang over the knees and stay
there while they are shaken (the plate shakes them up and down by a hand's breadth at most). Nobody is ever upside down here. No line may be taken in two ways. What is terrible about it is that it is done so politely, that it is their own things, and that they look on.

## 3. Whose things, and what becomes of them (core; `intake`)

* One function says of every `Stack` somebody has (bag, hand, closet as far as it is no clothing they wear, coins) at which of the four machines it is found: `kept_in(&Stack) -> Nook` {Hand, Bag, Pocket, Hidden}. Large things in the bag, what shines and money in the pocket for the
  magpie, what is small and light for the tremble, papers, photographs, voice boxes, what was somebody's, a spare cell, whatever is stolen or worth most in a hiding place. Whoever has much to lose has more in hiding (who they are decides it).
* When a job begins at one of the four, its `Job::things` are filled from the real things (size, mass, `sort`); at `Deed::Take(n)` exactly that thing leaves them and lies, as itself, on the belt to the broker, with their number on it. `Take(255)` the rest. No thing is ever in two places or in none:
  if the works is saved in the middle of it and opened again, or stopped, or somebody jams it, or they are torn loose and run: what has not been taken yet is still theirs.
* The broker's `things` are what lies before it, `Thing::to` where each goes: 1 the Store (for sale there under their number, with whose it was on the card), 2 the money box (the till), 3 the stove (papers nobody wants; what was in the letter is remembered by whoever read it), 4 the crate (whoever has a K, or is to be fetched: kept
  for them and given back at the scales), 5 somebody of the staff keeps it (as `keeps_the_coat` does now), 6 upstairs again: a head is somebody and is handed over the scales like anybody who comes. Food that spoils and things nobody buys go down the mouth of the crop as scrap.
* It is all theirs again if they are fetched or give in a form nine that is granted (`has_it_back`), as far as nobody has bought it.
* Who comes through: everybody who comes over the scales, whoever brought them (the player, people of the town), and whoever comes on the cart or the lorry and has not been through their pockets. Whoever is fetched goes past it, up.
* **Awareness.** They know what is about to go, and mind some of it more than the rest: what somebody gave them, a photograph, the key of the house. Before it is taken they may beg for one thing, hide it in their fist, give it to the next one, throw it away, say whose it was, or not say a word (`victims.rs`, `talk.rs`: a new
  moment for each machine, `{thing}` for the thing itself, only said if it is so). Whoever stands behind them sees it and draws a conclusion (`Inside`): some swallow a key, some hand something over before they are asked. Afterwards it is remembered what was taken and by whom, and weeks later, if they get out, a hand goes to a pocket that is empty (`Marks`). The staff
  and the head in the broker know what they hold: they say something about THIS thing. If the player's own android goes through, they look at the player; and whoever brought them hears it through the wall.
* The player: a desk at each, every option by hand; one can hold it, stop it, take a thing off the belt before the broker has it, put it back into somebody's hand, pay for it up in the Store, ask the broker whose it is. Anybody of the town who has brought somebody can stand at the grating and look.
* The kilos of a shift are not less than before (`TRIAL=kilos`, one twentieth at most), nobody waits longer than a few minutes, twenty works far away cost next to nothing.

## 4. What the machines get from the core, and give (the same words for all three)

`rust/crates/bloom_mill/src/station/mod.rs`: `Job::things: [Thing; 8]`, `Thing { size, mass, sort, to }`, the words in `station::sort`; `score.rs`: `Deed::Take(n)`. The n-th thing of the score IS the n-th of `Job::things`: the score makes all of them first, in that order (`Score` says where
each is in every picture, as with `Off`), at first hidden where they are kept on somebody (at the hand, at the hip, in the hatch: a point on the body that goes with it), then in the machine's hand, then on the belt: `Deed::Out(n, 0)`. The bridge draws the real thing there, whatever it is; so a hand that takes it goes by `size` and
`mass`: a sack of flour is not taken like a needle. What belongs to a machine itself (its nest, its keys, its drawers) it draws itself.
Ways out: `0` whoever was in it, on to the next; `1` the things. The broker: things only; its ways out are numbered as `Thing::to`.
A machine takes no more than 4.6 m by 4.4 m of floor and 4.4 m of height, with whoever is in it in the middle, looking the way it looks (the broker: with its belt from the left). One job: 12 to 40 seconds, the slow ones up to 60. Habits: each lives while nobody is in it, and sees who comes near.
Somebody runs them: porter and locksmith one of the staff (or by themselves), magpie and tremble by themselves, the broker its head.

## 5. Who has which files

* `intake` (the lead of the three): `bloom_mill/src/{plan,flow,works}.rs`, the lists in `station/mod.rs`; `civ/own/mill*`; `life/mill/*` (new: `life/mill/belongings.rs`, whatever else is needed); `bloom_godot/src/{works,works_ways,works_goods,works_hand,mill_*}.rs` as far as this needs; the pages (`works_desk.gd` needs nothing but the options), `docs/systems/scrap-works.md`, a drill
  `godot/scripts/drill_intake.gd`. Beside `copyist` and `heads` in works.rs, look.rs, run.rs, own_hands.rs: small hand-ins, often, and `takein` before each.
* `porter`: `station/porter.rs`, `station/magpie.rs` (and files that begin like that), their sounds (`sound/arms/mill/{once,going}.rs`: only new arms, at the end; names in the list in `sound/arms/mill.rs`).
* `locks`: `station/rattle.rs`, `station/locks.rs`, `station/broker.rs`, and their sounds, the same way.
* Nobody touches another station, a shader, a texture that is there, a body, a face.

## 6. In what order

1. `intake` in the first quarter of an hour: ids, where each machine stands in either house (measured: nothing in the way, one can walk round it, the lane of whoever is in the row), how they go from one to the next, section 7 below. Then the plan with the five in it as soon as the machines have a first `MAKE` (the two builders hand in an empty one with `room`, `options` and
   a score of ten seconds within the first half hour, so that nobody waits for anybody).
2. Machines: rig, habit, the first option of each; `mill check`; a film strip in either house, looked at; then all options, variants, both houses, with nothing, one thing, eight things, a sack and a needle, somebody small and somebody of three metres, awake and asleep, one arm.
3. Everything through the row in the running game, both houses, a new world and an old one (`DRAWN` + 1; a world saved while somebody was between the scales and the tongue goes on).
4. Tests as sentences, pictures, the page of the book.

## 7. Decided (written by `intake`, with the time)

**10:38 (machine), intake.** The hall on the ground floor takes it, in both houses. Ids as in the table: `porter magpie rattle locks broker`, for ever. Options as settled in asks.txt (08:31), for ever.

*How they come.* Out of the wall behind the scales the plate goes straight on, and there is no floor under it any more: the slot runs on a backbone of iron across the corner of the SHAFT, forty-seven metres over the fire, and there they wait for the porter, one behind the
other, with their bags and hats, and look at what is done to the one in front. Then the porter and the magpie along the east side of the shaft, the tremble and the locksmith along the south side; and with nothing about them any more they go back on the other side, past the broker, who has it all before him, and
down through the floor to the tongue as before. All fronts look to the shaft: from the strips of rubber in the gate one sees all five over the hole, like boxes in a theatre.

Middle of each machine in the house's own room (x, z), floor at y 1.0, and which way it looks (its own -z):

| | METRO (house 0) | KURO (house 1) | behind it (its own +z) |
|---|---|---|---|
| `porter` | (26.5, 23.25) west | (21.6, 17.5) west | open: one walks behind it, 1.4 to 3 m away. The back is seen, please finish it |
| `magpie` | (26.5, 28.35) west | (21.6, 22.6) west | the same |
| `rattle` | (22.6, 33.55) north | (19.55, 29.55) north | the wall, 0.2 m behind the room |
| `locks` | (17.5, 33.55) north | (14.75, 29.55) north | the wall |
| `broker` | (12.9, 33.55) north | (10.25, 26.25) east | the wall |

(The table is the one of 12:04; the first one of 10:38 is gone.) (By a hand's breadth this may still change; whoever writes machines does not notice.) What you can go by:
* The room 4.6 wide (x -2.3 .. 2.3), 4.4 deep (z -2.2 .. 2.2), 4.4 high; next to it, wall to wall, stands the next one. There is no ceiling: the hall is fifteen metres high and dark up there; whatever hangs from above hangs from a gallows of your own.
* Whoever looks stands before it, z -2.6 to -5, or on the other side of the shaft, 15 to 20 m off (so each needs a shape one knows from there), and in KURO at the porter and the magpie at z -2.4 to -3.6: there the edge of the shaft is right behind one's back.
* Slot and plates in the machine: `rattle_plate.rs`. Between the machines I draw both, with `rattle_plate::disc`: people stand on it as they do in the machine and look where they go.
* THE BELT behind the first four is one belt of the house's and runs through all four rooms, x from +2.3 to -2.3, its middle at z 1.95, its top at y 0.80, half a metre wide. Keep free: z over 1.62, y 0.45 to 1.70, over the whole width. (What stands on the floor under it and what goes up behind it is welcome.) `out.1` as settled:
  (-2.30, 0.80, 1.95) looking to -x. A thing is on it as soon as `Out(n, 1)` is said, wherever in x you let go of it: put it down on the belt anywhere, with its middle half its height over 0.80, and say it then.
* The broker: `in.1` (2.30, 0.80, 1.95) looking to -x, from there on the belt is its own. Whoever comes past on the slot stands there with no more than a step of time (they do not stop), and may be looked at and spoken to; you need not reckon with them. `Thing::to`: 1 the Store, 2 the money box, 3 the stove, 4 the crate, 5 the shelf of whoever works
  there, 6 upstairs again (a head), and 7 (new): the mouth, for what is of no use to anybody. 2 to 5 stay in the broker: say `Out(n, to)` when it is in there. 1, 6 and 7 are ways of the house's: sockets `out.1` at the back, over 2.2 m high, looking up or to -x (it goes up along the wall and over to the Store on a wire); `out.6` at -x, z over 0.6, about 1 m high,
  looking to -x (a cup takes it); `out.7` in the floor at the back, looking down.
* Runs: porter and locks one of the staff (who stands at -x beside the front, 1.2 m free as with the others; the desk is there too), magpie and rattle nobody, broker one head (`neck.0`).
* The light over whoever is in it hangs from the house (one hooded lamp for each, over (0, -.55)): keep a hole of a metre free above 4.4 m at that place, and tell me if you want none.

**12:04 (machine), intake.** What has come of it since:
* The belt behind the first four begins at the porter's own +x end (his `Out(n, 1)` may lie anywhere from x +2.3 to -2.3), goes past behind the magpie and round the corner to the tremble and the locksmith, and ends at the broker's `in.1`. In KURO it climbs behind the magpie to four metres and a half, goes round the south-east corner over
  everybody's head and comes down again before the tremble: under it one gets to the stair. A thing lies on it just as the machine has put it down, and stays where it was put down: the way takes the place out of the score (`Out`), not from the mouth.
* Broker, the seven numbers: `out.1` (the Store) and `out.6` (up to the scales) are both a wire of the house's with little baskets on it (`broker.store`, `broker.hall`): they go straight up from your sockets. In both houses they are laid now from `out.1` at (-1.60, 2.60, 1.20) and `out.6` at (0.90, 2.90, 1.30) of the broker's room; if you want them
  elsewhere, write to me and I lay them anew. 2, 3, 4, 5 and 7 (money box, stove, crate, shelf, the flap with the mouth behind it) are ends within your own four walls: say `Out(n, 2..5 | 7)` when it is in there; what is seen of it after that is yours to end.
* The crate holds sixty things and is emptied of what is oldest; the shelf of whoever works there is empty again in the morning.
* Lamps: hooded, one over each of `porter magpie locks broker`, 5.35 m up over z -1.75, on a chain out of the dark. None over the tremble (it lights whoever is in it by itself, as asked).
* In the clockwork: who is in the row is `works::ROW`, what lies on the belt `works::TRAY`; everything that is on somebody is `Docket.pockets` (how many things in the hands, bag, pockets, hiding places) and `Docket.goes`.
* **The switch.** As long as the five machines are stand-ins or half finished, the row stands only for whoever asks for it: `WITH=row` in the environment (`bloom_mill::plan::row_stands`). Without it both houses are as they were before this morning, so that nobody else's pictures, tests and uploads are touched by it. (In the tests of
  `bloom_mill` it always stands.) When all five are finished I take the switch out, and it is always there.
