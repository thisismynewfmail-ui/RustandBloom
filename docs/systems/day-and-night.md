# Shops that shut, lamps that go out, and where one goes at night

**Code:** `life/hours.rs` (hours, keys, the round of the watch), `life/lamps.rs` (who has a light on),
`life/nights.rs` (evenings, feasts, market days); the steps are played in `life/stage.rs`; the board by the door is
drawn by `world/goods/small.rs` and lettered by `rust/crates/bloom_godot/src/marks.rs`.
**Seen in the game:** go into any shop a quarter of an hour before it shuts, and stay.

## The idea

A town at night is not a town with the sun turned down. A shop is open because somebody stands in it, and dark
because they have gone home; a street is loud because tomorrow is a day off and there is a light in it. So nothing here
switches a town over. There are four questions, each asked of one place or one person:

| Question | Who answers | From |
|---|---|---|
| When is it open? | `hours(..)`, once a day at midnight (`keep_hours`) | trade, people, quarter, size of the place, how many pairs of hands |
| Is the door locked? | `barred(l)` | is anybody at work in there; is it a home, who is up, how wary are they |
| Does a lamp burn? | `burns(part)` | is anybody awake who needs it; the street asks the sun |
| Do I go out? | `mind::weigh`, with `eve(id)` and `feast` | nothing to get up for, friends out already, money, weather, temper |

## Shutting up shop

`Firm` has `open`, `noon` (shut in the middle of the day) and `rest` (the day it does not open), and everybody who
works there has a `Rota`, made from the same numbers. When the last of them leaves off work in sight,
`close_up` puts these steps in front of whatever they do next:

`Usher` (up to three times to each guest, less politely each time; whoever still will not go is a trespasser) ·
`Lamps` (two or three by hand, or the switch by the door) · out · `Sign` · `Key` · `Try` the handle · home.

In the morning `open_up` does it the other way about. A quarter of an hour before, `last_orders`. Guests get
`Msg::Out`, finish up or go, and read the board, so they know better next time (`read_board`). Whoever comes too late
does the same. Nobody plans to stay longer than the place is open (`last_orders_at` in `life/society.rs`, some with a quarter of an hour
too much, for somebody has to be asked), and before a door that is locked already nobody waits for long, not even two in love (`in_vain`).
Out of sight the rest is reckoned in `leave_off`; now and then a careless keeper forgets the key
(`Society::ajar`), and one of the watch, trying doors on the round (`next_door`), finds it (`found_ajar`), or somebody
else does.

`mind_doors` only makes a street agree with `barred` when it comes into sight. It leaves a door alone while
somebody has a `Step::Key` for it in their plan.

## Lamps

A lamp of a building is a block or a piece of furniture. Out, a block has the bit `block::OUT` in its state: it is drawn with
the same picture gone grey (`tex::out`) and gives no light. `tend` finds the lamps on fresh ground and puts out those
nobody needs before anybody has seen it; after that a part of a house (a shop, a flat, a guest's room) is only
touched when the answer of `burns` *changes*, so a lamp the player has switched stays as it was left. The player's own
rooms are never touched. Nothing of this is saved. Where something has been built, or a house goes by another number, `sort_lamps`
has that ground looked over again: a lamp in no list burns day and night, and one in the wrong list never.

## Nights

Where people live the last glass is drawn by half past ten (`LAST_GLASS` in `life/hours.rs`), however late that people goes to bed
otherwise, and though it be one who never sleeps that draws it: whoever wants another goes where the lights are.

`civ/ward.rs` says which quarter is the one that lives at night, and `Planner::evening` (`civ/site.rs`) builds it its
houses before anybody else gets the ground. `draw(l)` makes places there more tempting the later it is, and a pub among
the homes less. A house that is full has a line at the door (`stand_in_line`). On a mild, dry night
half of those inside stand in front of it, by twos and threes to either side of the door, glass in hand (`out_in_front`,
`Stay::Outside`); when it rains or the lamps go out behind them they are gone. Whoever comes out (`homeward`) may
be sick round the corner, or see somebody home who ought not to walk alone (`Along`). Somebody musical with nothing
better to do plays where people pass (`Goal::Busk`). The watch goes where there will be trouble (`beat`).

`FEASTS` is the calendar: two days or more for each people. On a feast shops are shut, work is off for whoever can be
spared (`spared`), and people go to the square, or to the graves if it is one for the dead (`Goal::Revel`).

## Adding to it

* **Hours for a new trade:** a line in `trade` (`life/hours.rs`). If it never shuts, `sleepless`; if it is where one
  goes in the evening, `merry`. A building of one people's own keeps the hours of its `kin`.
* **A feast:** a line in `FEASTS`. A month may have four days, so use 1 to 4.
* **A house for the night quarter:** the lists in `Planner::evening`, by people. Saved towns stay as they are.
* **A new lamp block:** give it a kind that `block::lamp` knows, and a picture; the grey twin is made by itself.

## Do not

* lock a door with `space::latch` because of the time. Change what `barred` says, or `mind_doors` opens it again.
* mark ground as `edited` for a lamp. Every street one has walked through at night would be saved.
* test `Role::shift()`. That is what a trade usually does; `Person::shift()` is what this person does.

## Tests

`cargo test -p bloom_core life::hours life::lamps life::nights`: everybody keeps hours a person can stand, a whole day
behind every counter in the world, no keeper no shop, who turns the key, the lamps of one street at eight, at three and
at ten, one quarter awake and the rest asleep (in the capitals, and in every town that has both), who stands in the street at half past ten
where the lights are and where people live, a feast kept. That there is a board with the hours beside the door of every single shop is seen to
in `civ::plan` (`a_board_beside_every_door`): on the cladding where the front is clad, and by the arch where a house has no door.
