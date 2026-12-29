# The table for two

**Code:** the table, `rust/crates/bloom_mill/src/station/cradle.rs`; what one asks of whoever sits at it, and what they do meanwhile,
`rust/crates/bloom_mill/src/station/cradle_asks.rs`.
**Seen without the game:** `mill one cradle out.png`; see [machines that move](machines-that-move.md#looking-at-them).

## The idea

Whoever goes through the great works goes through them sitting down, and beside herself. A small table hangs from the rail. At the
end of it there is a cup with a collar of brass, and her head is in it; and on a chair on the other side of the cloth sits what she
was, headless, upright, hands on the felt, with leads from the one to the other. It does whatever she wants it to, half a second late.
So she can be asked to do things: to take hold, to let go, to open her hand. That is what all of these machines are about. None of
them ever takes hold of anybody who would do it by themselves, and nearly everybody does.

## How it works

### The table

`cradle::Table` is what a score has of it. `Table::of(rig, job)` measures her: chair, footstool and ring are put where her knees, her
soles and her wrists want them, so nobody is ever stretched (`sits`). `comes` brings it in within eight beats and sets it down;
`goes` clears the way and has it gone within four. `on(p)` is a place on it, `cup` where the neck is, `over_there` what she looks at when
she looks at whoever sits opposite. `strap`, `leads`, `turns` and `opens` do what they say, and `sees_who_it_is` is the second in which she
finds out.

What lies on the cloth lies there as the thing itself says (`lies`): a hand mirror on its back, a sword along the edge. One
number, `Job::kind`, says what it is (`WARES`; they are saved, so the list only grows at its end), and `Job::place` how far it has got.
What else may be different about somebody at the table is in `Job::many`, by the words in `cradle::with`: her head is on a shelf and only
her chair comes; what was hers is wanted no more; both arms are wanted though one would do.

### She in two places

A score has always been able to say that a head is held somewhere else. Three things have been added for this table, and any machine may use them:

* `Score::parted`: she goes on being one person, with a part of her drawn at another place. Her mouth, her eyes and her fright are where her head is,
  her hands where they were. `Score::joins` ends it: from then on her head is on whoever it has been put on.
* `Score::shuts`, `bends`, `share_of`: a hand of somebody's that is a part of something else shuts, joint by joint, and stays as it was left. That is
  true of a hand on a tray as well (`Limb::Thing`).
* `Score::goes`, `paces`: another body than the one she came with, on four, on wheels, on two legs or on nothing. It is put somewhere, the ground is
  drawn away under it so and so fast, and its feet come after. `Score::gone` says how far it has got, for a wheel or a roller that has to keep up with it.

### What she is asked, and what she does

`cradle_asks::asks` puts a question three times. How she takes it is a matter of her temper (`Job::temper`; nobody said: thrown): who pleads does it
at once and goes on talking, who fights has to be asked again, and whoever will not is helped, which takes a clamp and no force. Whoever has signed for her may do the
asking (`Job::asked`, `Voice::Owner`), and that goes faster. `cradle_asks::bides` is all the rest of the time: what she looks at, where her fingers go, when she
finds that they still do what she says.

### In time

Every score is written in beats of 1.1 seconds, and what strikes, strikes on one of them; a house that beats slower draws the whole of it out
(`rust/crates/bloom_mill/src/pulse.rs`). At twenty-seven beats comes the one for which the machine is there. Eight tables stand in a row, and it comes at all eight at once.

## What a machine says of it

What a machine takes off her is `Deed::Off`, as everywhere. If something is being made (`Score::work`), `Deed::Fit` says that a part has become a part of that, `Deed::Bead`
that one more of the eleven is over, `Deed::Serve` how far the thing is now; and `Deed::Pass` and `Deed::Frame` are the table with somebody on it, and without.

## Another machine that works at the table

1. `cradle::build_at` in its `build`, `cradle::habit` in its `habit`. Keep the way in from the right and the way out to the left free, from two metres up.
2. In its `score`: `Table::of`, `comes`, and from the second that this gives you count in beats. Everything the machine itself moves is `Score::mine`.
3. Whatever a hand of the machine holds, hold with the phrases (`fetches`, `carries`, `holds`, `puts_back`): then hand and thing cannot come apart.
4. If it asks her anything, `asks` wants lines about `"for you"`, `"asks her"`, `"does it"`, `"will not"`, `"helped"`, `"here for you"` and `"did not come"`.
5. `mill check`; and then look at it with somebody large, with somebody who has no left arm, with nobody's head in the cup, and asleep.

## Do not

* Do not give her a second token of herself. She is one person until something is written down, and that is somebody else's trade.
* Do not let anything go to her face, her mouth or her lap. Everything here is done to a hand, a wrist, a collar or a neck, and in daylight as it were.
* Do not take hold of whoever would do it by themselves.

## Tests

`cargo test --profile quick -p bloom_mill -- cradle`: everybody reaches the cloth, whatever size they are.
