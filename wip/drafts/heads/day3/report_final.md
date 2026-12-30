# heads · somebody in the machines, and people who use them (29 December, 22:02)

**All six points are done and in the shared tree, and nothing of mine is open there.** This morning a day in Kurogane had five sorts of machines in it. Now it has all eleven, in a new world and in works5, and somebody uses a till 64 and 56 times. Meridian has ten sorts in a new world and nine in works5.

- **The players do not have all of it yet.** The second upload (from 3a447a6) has everything but the last piece. With it, a day in Kurogane has ten sorts, but only 7 uses of a till. The last piece goes out with the next upload: a25ab62, aab123a and d571234.
- **Two tests need somebody's eye** (section 4). One is mine: it is mended, and I have not seen it green. The other is about the copying of heads, is red, and I do not know why.
- **No whole day has been seen in the running game.** All days here were counted without it.

Commits: fe8c692, 84c0304, a50ab65, c720393, 6262b37, 8876fca, 3a447a6 (uploaded); a25ab62, aab123a, d571234 (not yet). Files without a path are in `mill/heads/day3/`.

## 1. How many there are

There / with somebody in them before / now. Seed 5, a new world; every town, and seed 8, is in `counts2.log`. Everybody is awake, except some of those in the heaps.

| | till | terminal | box at a door | post | fortune box | signal | bell | frame | lamp | rack | heap |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Meridian | 9/2/5 | 16/1/9 | 1/0/1 | 6/0/4 | 4/0/3 | 9/4/5 | 4/2/2 | 1/0/1 | 58/16/16 | 44/7/7 | 3/1/1 |
| Kurogane | 14/1/9 | 16/0/10 | 9/0/6 | 6/0/4 | 5/2/3 | 10/2/6 | 8/1/2 | 6/1/2 | 97/23/23 | 36/9/9 | 3/2/2 |
| the 17 towns | 81/6/38 | 87/5/34 | 10/1/8 | 65/10/43 | 32/6/22 | 101/21/45 | 44/7/31 | 54/0/28 | 390/100/100 | 675/58/58 | 29/7/7 |
| the villages | 44/8/35 | 16/3/14 | 39/1/27 | 64/19/40 | 7/1/7 | 32/10/31 | 35/6/6 | none | 341/104/104 | 8/0/0 | none |
| seed 8, both capitals | 19/2/11 | 30/1/18 | 13/1/9 | 12/5/8 | 10/3/7 | 19/1/11 | 12/0/4 | 7/0/3 | 155/41/41 | 79/16/16 | 6/3/3 |

- **361 people more** in seed 5 (17053 instead of 16692), 183 in seed 8. They come last and with dice of their own, so nobody else changes.
- **The smaller towns have less than two of three**, because of the limit: at most one to every eight who are in a town, and never more made than born.
- **works5:** after opening, Kurogane has somebody in 9 of 14 tills, 10 of 16 terminals and 6 of 9 boxes. Before, all towns of both peoples together had 17 tills, 9 terminals and 3 boxes with somebody in them.
- **Nobody comes where somebody has been taken out.** The world remembers such places for good. In a world from before that, a house is left alone if somebody who belongs there is gone.

## 2. What it costs

Seed 5, without the game, on the loaded machine, two runs each (`costs.log`). That build still had 386 more people and not 361.

| | without them | with them |
|---|---|---|
| a day of everybody out of sight (24 minutes of play) | 58 and 62 s | 76 and 66 s |
| putting the world away | 5.3 and 4.1 s | 4.3 and 4.9 s |
| opening it | 4.3 and 4.1 s | 3.4 and 4.3 s |
| having them come, once in the life of a world | | 15 s of work, 47 s on the clock |

The day costs nearly a fifth more. In 8 of 14 samples it was explorers finding their way, and in one somebody asking at a post. **An old world pays the last line once, the first time it is opened.** I have not measured that on a machine with nothing else to do.

## 3. A day, 7 in the morning to midnight

Counted without the game, each hour somewhere else in the capital (`u3`, `n3`, `o3`, `n2`, `o2.log`). "This morning" is 15 hours in the running game, so compare that column only roughly.

| | this morning, Kurogane | uploaded, Kurogane, new world | now, Kurogane, new world | now, Kurogane, works5 | now, Meridian, new world | now, Meridian, works5 |
|---|---|---|---|---|---|---|
| till | 0 | 7 | 64 | 56 | 27 | 19 |
| terminal | 0 | 14 | 15 | 19 | 18 | 18 |
| box at a door | 0 | 28 | 41 | 31 | 4 | 5 |
| post | 3 | 9 | 14 | 13 | 11 | 10 |
| fortune box | 1 | 6 | 10 | 5 | 8 | 0 |
| signal | 6 | 32 | 38 | 25 | 26 | 41 |
| bell | 0 | 8 | 12 | 10 | 3 | 9 |
| frame | 0 | 2 | 2 | 2 | 1 | 1 |
| lamp | 27 | 35 | 26 | 52 | 38 | 51 |
| rack | 14 | 2 | 6 | 4 | 2 | 3 |
| heap | 0 | 0 | 2 | 4 | 0 | 0 |
| **sorts of eleven** | **5** | **10** | **11** | **11** | **10** | **9** |
| all uses | 51 | 143 | 230 | 221 | 138 | 157 |

What for, in Kurogane now, new world:

- **Till:** 51 pay, 9 ask what it comes to, 2 have too little with them, 2 cash up. Whoever has eaten, drunk, bought something, bathed or come about a part pays before they go. Passers-by step in for a trifle.
- **Terminal:** 5 ask what the house takes, 4 where somebody is, 3 who is on the books, 2 which way it goes, 1 files something.
- **Box at a door:** 32 come home and are let in, 8 ask who is at home, 1 is wiped.
- **Post:** 6 map, 4 the hour, 3 the way, 1 what it always says. **Fortune box:** 7 are told, 3 have no coin.
- **Bell:** 5 looked at, 2 wound, 2 dusted, 2 tapped, 1 closed. **Rack:** 3 brought, 2 tickets read, 1 looked at. **Heap:** 1 looked into, 1 settles.
- **By themselves:** signals let across 38 times, lamps come on 11 times, frames go out twice. Lamps look after somebody 15 times.

## 4. Tests

- **`civ::land::tests::nothing_lies_in_a_heap` is green**, on the build of the upload (18:34) and again after the last piece. One heap of 96 lies 8 m lower than the books say, and whoever is in it was looked for only 7 m up and down. It is 17 m now.
- **97 tests have been green since the last piece**, 142 counting the build of the upload. Among the 97 are both that say nobody who was born has changed, all of `life::society` and `life::recall`, and both worlds in `save::tests`.
- **One red was the game, and is mended:** where two fortune boxes or posts are in sight, the wrong one could have somebody in it. It is the nearer one now (aab123a, test green).
- **Mended, not seen green:** `life::doing::tests::some_ask_first_what_it_comes_to`. By the time they ask, the errand of whoever stands there is over. The scene is set anew in d571234. On the next build: `bin/tb life::doing::tests::some_ask_first`. Two others that were red for a similar reason are green.
- **Red, cause not found:** `life::double::tests::it_can_be_saved_in_the_middle`, on the builds of 19:56 and 21:24 (double.rs:3660: five memories are to be over there, or she is not to be on yet). It was green at 12:23. I cannot rule out that it is mine, because the world it takes its people from has 361 more in it since this afternoon. I was looking whether it is red in the upload as well when you stopped the tests.
- **Cut off by the pool's 40 minutes, so neither red nor green:** `life::made` (`sixty_days_without_a_heartbeat`, `a_head_on_a_shelf_is_there_tomorrow`), `life::duty` (`a_library_and_whoever_is_in_it`, `both_halves_say_the_same`), `life::chores` (`it_does_not_know_its_own_strength`), `life::berth` (`two_people_want_the_same_head`, green at 17:02).

## 5. What is still not so

- **In the running game** I have seen only three hours of works5 with the library of 17:13, before the last piece. Nobody has looked at a busy till with a window yet.
- **Frames only go out by themselves.** In none of the five days did anybody work at one.
- **Heaps** are used two to four times a day in Kurogane and never in Meridian.
- **Meridian has a single box at a door**, and it is used four or five times a day.
- **The use of machines in the smaller towns** has not been counted.

## 6. For the next one

- The self-test `drill=attended_day` asks for nine sorts now, and for tills, terminals and boxes many times. In the running game: `day.sh <name> <2|3> <new|works5>`, about 75 minutes.
- The same day without the game: `core_day.sh <build of the tests> <2|3> <log> [folder of a world]`, 10 to 20 minutes.
- `androids_carried.diff` has two sentences for docs/systems/androids-carried.md, which is not mine. The page docs/systems/machines-with-heads.md is up to date.
- The pool writes down green tests at once, and red ones only when their batch ends. Look into the `.out` file before you say that nothing is red.
