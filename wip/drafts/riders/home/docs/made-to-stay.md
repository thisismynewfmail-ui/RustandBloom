# Made to stay at home

**Code:** what these four do, `life/wrought/home.rs`; the box beside a door goes on as ever, `life/porter.rs` and `life/doing.rs`; their feet, `world/goods/heads.rs`; the rest of them, `rust/crates/bloom_mill/src/station/fixture.rs`; whose arms they have,
`rust/crates/bloom_godot/src/lent.rs`; and all of it as one still shape, for a card and for the felt, `droid/wrought/fitted.rs`. The tests: `life/wrought/stood.rs`.
**Seen in the game:** in creative mode, in the bag, on the page *Great works*: take one, and put it down.

## The idea

Four of the things that [have been made out of somebody](things-with-somebody-in-them.md) go nowhere: one hangs beside a front door, one stands on a post in the garden, one is clamped to a bench, one is a cabinet on a shelf. For the house each of them is a piece of furniture with a
place for one head in it, like [any machine that runs on a head](machines-with-heads.md), and whatever is so of those is so of these. Two things are different. She is in it for good: whoever picks up the thing picks up her (`goes_with_it`), and in a bag it is dark. And she has an arm, or two,
and goes on using them.

## How it works

They are rows at the end of the list of furniture (`world/props.rs`), with a foot and a seat each in `world/goods/heads.rs`, and `world/berths.rs` says which machine belongs to each. The page (`Wrought`) goes by the piece of furniture for as long as it stands (`stands_there_now`), and by the
thing in the bag else. `Stage::they_stand_there` goes round twice a second, and whatever one of them does is one job of her machine (`it_does`), with the sentence that belongs to it.

| | what only she does | where |
|---|---|---|
| **doorward** (`answer`, `nobody`, `refuse`, `lie`, `friend`, `night` as the box beside a shop) | draws the bolt: for whoever lives there, for whom she has been told to let in, for whom she likes (over .35), and for whoever comes with both arms full | `has_been_at_the_door`, `draws_the_bolt_for`, `is_to_let_in` |
| | knows the last nine who came, when, and what they had with them | `who_has_been` |
| | has a hand that is at her lock by the wrist: eight seconds, by as much as she cares to, and calls. And nobody comes for the limbs of whoever sleeps in a house with her | `holds_on_to_the_hand`, `has_a_doorward` |
| **night watch** | from nine in the evening until half past four she sees what comes, as far as sixty metres, and rings: whoever sleeps nearer than twenty-nine metres is awake, everybody within ninety goes in and bolts the door, whoever is on duty goes to look; and the next one along the street takes it up | `she_watches`, `she_rings` |
| **journeyman** | a bench within 2.2 m of her is a grade better, or two if her hands are deft; and one can leave her five things to make, with what they take: one an hour, whether one is there or asleep | `lent_a_hand`, `is_left_to_her`, `they_work_on` |
| **wireless** | the news at seven and at seven, and when somebody asks; she hums in between, and whoever sits near is a little less sad. At five past nine in the evening she reads out who hangs in the works of that town, and whoever hears a name that is theirs may get up and go. On the dial there are eleven days of hers | `it_is_on`, `reads_the_names`, `the_names_are_heard` |

Townspeople have all of this as the player has. Whoever has had one made comes home with it in the bag, and it stands there as soon as that house is near enough to be there at all and nobody looks on (`they_are_put_up`): beside the door, before it under the open sky, on a table, or against the first wall
with room before it (`a_place_at_home`). From then on it is in the world like any furniture. To a journeyman in
somebody's shop nobody leaves any orders: one thing an hour off the shelf goes through her hands, and is a grade better for it (`gone_over`).

What each of them will not do: the doorward says to nobody who is crying that there is nobody in (`would_not_say_it_to`); the night watch does not ring for whoever is running from the works; the journeyman pushes hooks, cuffs and collars back over the edge (`not_with_that`); the wireless does not read a name to whoever has signed for it, and says so.

The arm is the one that stands on the page. The machine has only the place where it begins (`hand.0`, and at the bench `hand.1`) and says how it is bent (`bent.0`); `Stage::whose_arms` says whose it is, and `lent.rs` draws that limb there, as one skin on five joints (`Joints` in `droid/wrought.rs`).

## Adding to it

One more that stands somewhere:

1. a row in the list of things with `Way::Fixture` and `Goes::Stands` (`life/wrought/wares.rs`), and its words (`life/wrought/words.rs`);
2. a machine in `station/fixture.rs`: a place for a head, brackets for the arms, an option for whatever it does;
3. a row at the end of the furniture, a foot, a seat, and the two lines in `world/berths.rs` and in `TIMES` and `BUTTONS` of `life/doing.rs`. A test holds the seat against the neck of the machine, to four millimetres;
4. what it does by itself in `they_stand_there`, and what one can ask of it in `with_whoever_stands_there`.

## Do not

* Do not put anybody else's head into one of them, and do not take hers out: she is not in it, she is it.
* Do not ring, open or read anywhere but through `it_does`: what one hears and what one sees her do is the same thing.
* Nobody who is not grown is let in by her, asks her anything, or is told what she is.

## Tests

`cargo test -p bloom_core -- life::wrought::home life::wrought::stood droid::wrought::fitted life::doing world::berths`
