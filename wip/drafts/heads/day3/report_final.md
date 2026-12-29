# heads · somebody in the machines, and people who use them (29 December, @TIME@)

**All six points are done and in the shared tree.** Most tills, terminals, answering boxes, posts and signals now have somebody awake in them, in new worlds and, once on opening, in old ones, and people use them by themselves. A day in Kurogane had five sorts of machines in it this morning. Now it has all eleven, in a new world and in works5, with 64 and 56 uses of a till.

**What the players have already:** the second upload (from 3a447a6) has everything but the last piece. With it a day in Kurogane has ten sorts, and tills are used 7 times. The last piece (a25ab62, with aab123a and @H10@) goes out with the next upload.

@STATE@

Commits: fe8c692, 84c0304, a50ab65, c720393, 6262b37, 8876fca, 3a447a6 (uploaded); a25ab62, aab123a, @H10@ (not yet). Files without a path are in `mill/heads/day3/`.

## 1. How many there are

There / with somebody in them before / now, seed 5, new world. All are awake except in the heaps. Every town, and seed 8, is in `counts2.log`.

| | till | terminal | box at a door | post | fortune box | signal | bell | frame | lamp | rack | heap |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Meridian | 9/2/5 | 16/1/9 | 1/0/1 | 6/0/4 | 4/0/3 | 9/4/5 | 4/2/2 | 1/0/1 | 58/16/16 | 44/7/7 | 3/1/1 |
| Kurogane | 14/1/9 | 16/0/10 | 9/0/6 | 6/0/4 | 5/2/3 | 10/2/6 | 8/1/2 | 6/1/2 | 97/23/23 | 36/9/9 | 3/2/2 |
| all towns (17) | 81/6/38 | 87/5/34 | 10/1/8 | 65/10/43 | 32/6/22 | 101/21/45 | 44/7/31 | 54/0/28 | 390/100/100 | 675/58/58 | 29/7/7 |
| all villages | 44/8/35 | 16/3/14 | 39/1/27 | 64/19/40 | 7/1/7 | 32/10/31 | 35/6/6 | none | 341/104/104 | 8/0/0 | none |
| seed 8, both capitals | 19/2/11 | 30/1/18 | 13/1/9 | 12/5/8 | 10/3/7 | 19/1/11 | 12/0/4 | 7/0/3 | 155/41/41 | 79/16/16 | 6/3/3 |

- **361 people more** in seed 5 (17053 instead of 16692) and 183 in seed 8. They come last, with dice of their own, so nobody else changes.
- **The towns have less than two of three** (tills 38 of 81, terminals 34 of 87). The limit does that: at most one to every eight who are in a town, and never more made than born.
- **works5:** when it is opened, Kurogane has 9 of 14 tills, 10 of 16 terminals and 6 of 9 boxes with somebody in them. Before, all its towns together had 17 tills, 9 terminals and 3 boxes.
- **Nobody comes where somebody has been taken out.** The world remembers such places for good. In a world from before that, a house stays as it is if somebody who belongs there is gone.

## 2. What it costs

Seed 5, without the game, on the loaded machine, measured twice each (`costs.log`; that build had 386 more people, not 361).

| | without them | with them |
|---|---|---|
| a day of everybody out of sight (24 minutes of play) | 58 and 62 s | 76 and 66 s |
| putting the world away | 5.3 and 4.1 s | 4.3 and 4.9 s |
| opening it | 4.3 and 4.1 s | 3.4 and 4.3 s |
| having them come, once in the life of a world | | 15 s of work, 47 s on the clock |

The day costs nearly a fifth more. Fourteen samples say that most of that is explorers who take other ways, not the heads. **An old world pays the last line once, the first time it is opened.** I have not measured that on a machine that has nothing else to do.

## 3. A day, 7 in the morning to midnight

Without the game, each hour somewhere else in the capital (`n3`, `o3`, `n2`, `o2`, `u3.log`). The first column was counted this morning in the running game, over 15 hours, so compare it only roughly.

@TABLE@
What they were used for in Kurogane, new world:

- **till:** 51 pay, 9 ask what it comes to, 2 have too little, 2 cash up. Whoever has eaten, drunk, bought something or bathed pays before they go; passers-by step in for a trifle.
- **terminal:** 5 what the house takes, 4 where somebody or something is, 3 who is on the books, 2 which way it goes, 1 files something.
- **box at a door:** 32 let in or greeted, 8 ask who is at home, 1 wiped.
- **post:** 6 map, 4 the hour, 3 the way, 1 other. **Fortune box:** 7 told, 3 had no coin.
- **bell:** 5 looked at, 2 wound, 2 dusted, 2 tapped, 1 closed. **Rack:** 3 brought, 2 tickets read, 1 looked at. **Heap:** 1 looked into, 1 settles.
- **By themselves:** signals 38 times let across, lamps lit 11 times (and 15 times looked after somebody), frames 2 times out.

## 4. Tests

@TESTS@

## 5. What is still not so

@NOT@

## 6. For the next one

- The self-test `drill=attended_day` asks for nine sorts now, and for tills, terminals and boxes many times. In the running game: `day.sh <name> <2|3> <new|works5>`, about 75 minutes.
- The same day without the game: `core_day.sh <build of the tests> <2|3> <log> [folder of a world]`, 10 to 20 minutes.
- `androids_carried.diff` has two sentences for docs/systems/androids-carried.md, which is not mine.
- The pool writes green tests down at once and red ones only when their batch ends. Look into the `.out` file before you say that nothing is red; I said so too early today.
