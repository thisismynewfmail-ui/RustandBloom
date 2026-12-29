# heads · the eleven machines out in the towns that run on a head (29 December, 15:12)

**The upload need not wait for me any longer, but one test is not seen green yet.** It is my own new one about heaps of heads (section 4). Everything of mine is in the shared tree: ee23aaa, b7a6dae, 87bb677, d45996f, 67f2486, d3bec63. Four of these change Rust, so the libraries have to be made from **d3bec63 or later**.

Paths below without a beginning are under `mill/heads/`.

## 1. The last counts

**A day in Kurogane** (running game, new world, seed 5; `live/k3/log`). It is 15 hours, 7 to 22, not a whole day: the game ran into its limit of 75 minutes. Nobody was told to do anything.

| what | how often |
|---|---|
| lamp looks after somebody going past | 18 |
| rack: a price goes down (all between 8 and 9) | 11 |
| lamp comes on by itself | 9 |
| signal lets across / holds up | 5 / 1 |
| rack: somebody is brought | 3 |
| post: somebody asks the hour / looks at the map | 2 / 1 |
| fortune box: somebody plays | 1 |
| till, terminal, answering box, bell, frame, heap | 0 |

That is five sorts of eleven. In Meridian this morning it was seven in 14 hours (`live/c/log`). The self-test asks for six, so this day would have been red.

What I know about the noughts: hardly any of those machines have anybody awake in them. Counted twice today, it was 1 to 2 of 14 tills, 0 to 3 of 16 terminals and 0 to 2 of 9 answering boxes. I stood for two hours before one of each. At a till at noon there were the keeper, two waiters and a guard, and no guest (`live/k4/log`). I looked no further into it and changed nothing.

**When somebody is sent up to one, it works** in Kurogane: post, fortune box, bell, answering box (`live/k3/log`), till, terminal, frame (`k6_kept.log`). Rack and heap were not seen there with anybody else, because nobody was near the ones tried.

**What six of them cost:** 0.01 ms a picture without them, 0.54 at rest, 0.88 with all of them about something. That is the middle one of 160 pictures, with the quick library, no window and a heavily loaded machine; the graphics card's part is not in it.

**The towns of the others:** one town of each of the seven peoples was listed. There are fortune boxes and glass bells, and one answering box in Oku-Yukitani, which turned the self-test red. By the code (`arrive` in civ/lately.rs) such a box only comes to a house built by people from Meridian or Kurogane, and there are quarters of one people in the towns of another. The self-test now asks who built the house (67f2486). I have not run it again since, and have not looked at that house.

Fortune box and bell in Honeystead were gone through with keys and window: 76 checks, none red (`k6_kept.log`). The first round had 32 red ones, nearly all because my part about the cost had left a head in the player's hands; it cleans up now. The other peoples' machines were not gone through to the end.

## 2. The pictures

All in `album/`, one sheet of them in `eleven.jpg`, log `al_kept.log`. Saved world works5, library of 10:51, each in the middle of an option, from in front and from the side. Lamp, signal, bell, fortune box, rack and heap are from Kurogane; frame, terminal, post, till and answering box from Meridian. So **each sort was seen in one town only**.

Ten of the eleven stand right, are lit, and nothing floats or is doubled. In the side view of the rack the option was over already, and in the front view of the post a passer-by stands before it.

**The heap was not right.** A sheet of iron lay in it, with a head half inside. Measured then: one of the two in Kurogane's streets hung half a metre above the ground, and grass grew through both of Meridian's. It is mended in three steps (b7a6dae, d45996f, d3bec63): nothing lies or grows in a heap, and it lies on the ground. Seen in the game, in the saved world: only the first step; the hanging one lies on the ground now, the grass was still there (`k6_kept.log`). The other two steps have only the test. **There is no picture of a mended heap.**

`docs/img/android_night.jpg` is new (1280 x 720, 259 KB): a head in one's hands, and a nandroid in a street lamp looks on. The caption in README.md still fits.

`docs/systems/machines-with-heads.md`: I held the table of the eleven against the code. Put right: when a lamp that is out is woken (towards evening, not at three in the morning). Added: the glass that is wound, the box that knows who lives there, the signal that lets one across. The part about somebody made a second time I left to copyist.

## 3. Layers and masks

I searched all of bloom_godot and godot/, scripts and scenes. **There is nothing else to mend.**
* Bodies and things go through `conv::layers`, except in rig.rs:122 and milled.rs:159. Those two set the layers of a node just made, before it is hung into the scene, when no lamp can hold it yet.
* Two lamps have a mask of their own, ui/droid_page.gd:41 and player.gd:103. Both get it before they are hung up, and it is not changed afterwards.
* All other masks are cameras', which the engine does not pair with bodies.

This comes from reading, the engine's source for 4.6.2 included. I ran nothing on an old engine.

## 4. Tests

* Build with b7a6dae in it, 14:27 (`tb11.log`): **70 green, 1 red.** Green: life::doing 36, life::attended 6, life::berth 12, life::comedown 2, world::berths 6, civ::lately 5, civ::land 3 of 4.
* The red one is new: `civ::land::tests::nothing_lies_in_a_heap`. It found 5 of 96 heaps above the ground, and after d45996f still 1 of 96 (`heap_test2.log`, 14:57). d3bec63 looks further up and down for the ground. That compiles, but **the test has not been run with it.** The run is in the line (`tb13.log`); otherwise `tb civ::land::tests::nothing_lies_in_a_heap`. If it is still red, it is about one heap at the edge of a town.
* Not run by me: life::clockwork, coax, say, talk and works, which this job had touched during the night.

## For whoever goes on

* `drill=attended..` as the book writes it did not run until this afternoon, because drill.gd let go of the part before it was called. intake has mended that in the shared tree. My runs loaded the script into an open game instead, so I have not seen the call from the book work.
* No new files in the game.
