# Androids at work: what one does all day and all night, and what can come between

**Code:** `life/duty.rs` (how hard its work pulls, what holds against it, the road, the wall, owners, and what all of them say about it), `life/chores.rs` (the small jobs a day is made of,
and the hands that do them). The hooks are one or two lines each in `life/mind.rs`, `life/stage.rs`, `life/sense.rs` and `life/society.rs`.
**Seen in the game:** in any library, shop, ward or office of those who build them, at any hour; along the gutters from nine in the evening until six; in front of anybody's larder. Look at one, and
the line under its name says what it is doing. Ask one to come along, and wait.

## The idea

Nobody tells it to do anything. There are two weights and a table.

The first weight is the work. A governor that is well screwed down pulls, a little while it is at its work and a good deal after a morning away from it (`Droid::pull`). The other is whatever keeps
anybody anywhere: whom it is with, and what it thinks of them (`Society::torn`). When the first is the heavier, it goes back, whatever is going on just then. That is all there is to it; and the whole misery
of it is that it can say so. Those who are their own have a looser one and are drawn back a good deal later, or never; and with a broken one there is nothing to be drawn by.

The table (`ROWS`) is of things that want doing: what stands in the room, whose work that is, and what a hand does about it. A librarian shelves a book because there is a book on the table, and not because
it is ten o'clock.

## How it works

### Being pulled

| | |
|---|---|
| `Droid.away` | hours since it was last at its work: up by the hour, down six times as fast once it is back |
| `Droid::pull` | what that amounts to, in the units in which things are wanted. `mind::weigh` puts it on `Work` and `Guard` and takes a little of it off `Charge`: it will see to itself later |
| `Society::torn` | the pull against the hold. The hold is liking, trust, curiosity and a little fear of whoever it is with; with whoever has the papers the pull is a quarter of what it was, for they say where it belongs |
| `Tug::level` | 0 it is thinking of something else, 1 it has crossed its mind, 2 it does not leave its mind, 3 it cannot stay |
| `Stage::itch` | once a second for each of them: says it, feels it, and at 3 turns round (`goes_back`), sooner the further over it is |

Whoever has been asked along has left the desk: what was in its hands is put down and the shift is over as far as it got (`leaves_off`). What the minutes are to it is not what stands in the diary (`really`):
walking behind somebody is walking, and standing with one's face to a wall with no socket in it is standing. An errand of its own can end in the same way (`homesick`, asked by `pressing`).

### A round

`Goal::Work` at its own place is `Stay::Tend` (`at_its_own_place`): one job after another, as long as the errand lasts. In this order, every step:

1. **Whoever stands before the counter** is why there is one (`somebody_waits`). It leaves off, comes to its place and asks; in a shop what they will have, anywhere else what they are looking for.
2. **The door goes**, or somebody laughs. The head goes up and the rest stops (`looks_up`). How often is a matter of temper and make: a nandroid looks round nearly every time, a labour robot does not.
3. **The job in hand** (`Chore`): on the way to it, at it, on the way with it, at the other end. If more than a second and a half have gone by since it was last at it there is `where_was_i`: go on, begin
   again, or stand there and not know. That goes by self-control, conscience, the governor, dread, and how long it was.
4. **Finding another** (`choose_a_job`). Everything within fifteen paces is looked at once; the rows that suit the hands, the hour and the trade are weighed with some dice, less for what it has just been doing; and
   the first that has a thing, a place for it and a way there is begun.
5. **Nothing.** It does what its make does with nothing to do, and the hours are counted (`Tally::nothing`). At night that is a good deal of it.

The chore is kept in `Live::chore` through everything: talk, fright, a shift that has run out, being sent for. When somebody goes out of sight it is kept in `Stage::threads`.

What a body can do of it is asked of `Frame`: how many hands, how clever, how strong, how high they reach. With one hand it takes longer. With no legs it does what can be done from the floor. With no hands it
says where the thing goes. What was drawn for some work does it without hands (`Row::bare`). Hands made for girders break cups (`Frame::breaks`), and it minds.

### What it is out for

`Society::sent_out` is asked before anything else when one of them means to work: whatever goes on wheels and has its post at some place of the town's is on the road most of the night and part of the day
(`next_stretch`); what sees people home goes to where they come out; a servant whose house has nothing to eat goes for it with the money of whoever has the house; a carrier takes things to people who are not in. In sight those
are steps (`on_an_errand`), and out of it the same thing comes of them (`been_out`), to the coin.

### At the wall

A socket is wherever there is current: under the roofs of those who build them, and in a few places elsewhere (`Society::has_current`). `Stay::Charge` stands there and fills up, and does not if there is nothing to
fill up from. Where there is none for miles, a cell comes on a cart and the owner pays for it; or does not. Whoever comes to the end of the cell stops where it stands. `Stage::dark` is who has, near here, and
everybody who comes within eight paces of one makes up their mind about it once (`mind_the_dark`): most step round. A lead gives it as much as gets it home.

### Out of sight

`Society::shift` reckons the same hours by the same table: so many of each job, so many hours of nothing. `Droid::gets_done` says how much gets done in an hour against somebody with two hands, and both the goods
and the wage go by that. What a shift takes off its parts is taken off by the hour (`used_up`), seen or unseen. What it has picked up in the road is handed in where it is kept. At midnight it sums up
(`sums_up`), and now and then writes the number down.

### Those they live with

`Manner::of` says how somebody is with what belongs to them: kind, fair, careless or cruel, by temper and tags, and never by class or trade. Every night they share a house something may come of that (`lives_with`):
nearly always nothing. In sight they give it orders in passing (`gives_an_order`, `Msg::Bid`), and the cruel ones do not always leave it at words. What passes between two people in a house is remembered by both of
them and told to nobody.

`who_works_here` is what they do to everybody else: a household that is short of money lets theirs out by the day, and has the wage; and a shop that hardly pays, with one of them behind the counter who does not want paying, lets
somebody go. Whoever was let go says so to the face of whoever stands there now. And whoever has nobody goes where there is a light on and somebody who has to be civil (`at_the_counter`).

### Whoever sits on top of it

In places without much money a good part of what goes along the gutter has a head on it that was made for something else (`discarded`): a nandroid or a fembot whose own body is gone, on the first body that was to be had.
It goes where that body goes. It knows what was in the library. `way` has a sixth way of saying things for them, after the five classes.

## Adding to it

* **A job.** A row in `ROWS`, before the last one (which is nothing at all). Say whose it is, what it needs to have in the room (`At`), what is in the hand, what the hands do, and what is different afterwards (`End`). The
  words of it are what the player reads: "watering". If it can be counted in the evening, a line in `tale`. Whatever cannot be seen or reached is never begun: there is nothing to guard against.
* **What comes of a job.** A variant of `End`, and an arm in `done_with`. If it is worth something out of sight, the same in `shift` or `been_out`.
* **A trade.** Its name in the rows that are its work. A test wants three things for everybody that some building would have one for.
* **Something to say.** A variant of `Says`, in `Says::ALL` too, with lines for all six. Short; plain; no exclamation where a full stop hurts more.
* **An errand.** An arm in `sent_out`, its steps in `on_an_errand`, its outcome in `been_out`. Money goes from one hand to another and is not made.

## Do not

* push a goal at one of them because it ought to be at work. Put it on the scales.
* look for anything in `at_its_work` before it is time (`Tend::next`), or without taking one of the two turns there are in a step (`Stage::tasks`). There may be forty of them in one street.
* write to a prop because somebody has it in their hand. `borrow` takes it off the table and `tidied` says when it is there again; what is in nobody's hand is put back by itself.
* let one of them have coins. What it is paid goes through `purse_of` or `paid_for`.
* have a child do anything to one, or give one an order.

## Tests

`cargo test -p bloom_core --lib -- life::duty life::chores`. A book on a table, and whoever has it in her hand when somebody speaks to her; one arm, no legs, no hands; a real library at three in the morning; the same four hours
seen and unseen; a cell that runs out; a gutter at night; sixty nights with a kind owner and with a cruel one. With `SHOW=1` the library says what she is doing, line by line.
