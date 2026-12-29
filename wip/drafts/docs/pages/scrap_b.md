## Who comes in, and where they come out again

**In.** Whoever is brought over the counter waits in the hall until the scales are free (`sent_to_the_yard`, `stands_in_the_hall`), is weighed, gets a number and a page, and goes down through the back wall on a plate. A town alone would be eaten in a month, so there is also the cart, all day (`the_cart_comes`): scrap by the hundredweight goes down the mouth in the yard into the crop, trunks that are nobody's are hung up like anybody else, and now and then somebody comes with them. When the house runs low while somebody looks a lorry stands in the yard (`a_lorry_comes`): some of those on it have come from another works that has no time for them (`is_sent_on`), and have been through their pockets already.

**The letter.** On the first floor down they are hung up, their pockets are emptied, and Auntie looks at them. She says a letter (`which_letter`: what they would fetch, what somebody has ordered, what has been ticked and paid for upstairs, how far behind the shift is, and which bays stand about). It is written on the docket, and from then on the house goes by that and never by the face.

| | what it means | where that leads |
|---|---|---|
| A | apart, with care | `undoer`, `header`, `drain`, `lamps` (six in ten), `unwind` |
| B | apart, fast | `pull`, `header`, `drain`, `unwind`; one in five goes to the deck as they are |
| C | into the cube | some to the `drain` first, one in four to the `mangle`, the rest to the `cuber`; while somebody looks half of them lose their arms and legs before that, for those are worth more than what they weigh |
| D | into the fire | `furnace` |
| H | the head is wanted | `header` first, and then like an A |
| S | for the staff | `interview`, `rebuild`: they are offered a post |
| K | kept for an owner | nowhere. They go round and round, for as long as has been paid for |
| X | a load, or nobody's | wherever such things end |
| W | to be sold whole | `gills`, to be polished, `hang`, and up to the Store |

What comes next is worked out anew each time out of the docket (`next_for`, `course` and `ends` in `bloom_mill/src/works.rs`), so it does not matter what has happened in between: somebody who has lost an arm on the way is somebody with one arm.

```
somebody     the street door > weigh > receive > hang > THE LINE > strip > sorter: the letter > THE LINE >
                                                                                        gills, if they are filthy; interview, one in three
               A, H   undoer > header > drain > lamps > unwind      a good trunk > pegs; one that is no good, and whoever is still on theirs:
               B      pull   > header > drain > unwind              jaws, shredder, hopper, cuber
               C      (drain) > cuber, or mangle > stacker
               D      in.furnace, the hoist over the pit > furnace
               S      interview > rebuild > a post in the house
               W      gills > hang > hang.store > Store
               K      THE LINE, round and round

a head       header, or by itself over the scales > riser, weigh.riser >
               ring21, past   headline > exam > wipe (one in three) > quiet (few) > vault: the wall
               ring28, past   rebuild, graft, copyist                             when somebody has ordered one
               out again      vault.store, graft.store, rebuild.store, header     to whoever has paid
               and down       chute.breaking > jaws, shredder, cuber, furnace, forge     when nobody has

arms, legs   undoer > parts.wash > scullery > pegs > Store, rebuild, forge          the good ones
             pull   > pull.mouth > hopper                                           and the others

scrap        the cart > yard > hopper > jaws, shredder, cuber, furnace              jaws, shredder > magnet > furnace
cubes        cuber, mangle > stacker > Store, yard, forge (a hoop), furnace (the oldest)
iron         furnace > ladle > cast > Store; forge > hang (new hooks); mangle (plates)
                             > book > Store
pockets      strip > strip.store, the wire > Store
```

**The Line** is a ring. It winds down round the shaft past every floor, goes once round over the pit, and comes up again nearly three times as fast (`up`). On every floor with work for whole people there is a switch off it on to a loop along the gallery, and on that a switch before every bay. Whoever is not called goes on and comes round again; so the Line is where they wait. Before a gate there is room for two who look in and see what is done to the one before them.

Heads ride in cups on two rings of their own (`ring21`, `ring28`), limbs lie on belts and slide down chutes, what goes far up goes by hoist, coats go along a wire and washing along a rope: seven sorts of way (`Kind` in `bloom_mill/src/flow.rs`), a hundred and seventy-five of them in the municipal house and a hundred and sixty-nine in the black one. A way has one name for ever, and is called after what it joins: `hopper.jaws`, `cast.forge`.

**Out again.** There is one place where that happens (`leaves_there` in `life/mill/routes.rs`), and four ways:

* over the scales, to somebody who has paid for them (`is_handed_over`). While somebody on the Line has been paid for a bell rings all the way down, and the whole of it goes three times as fast until they are up;
* up in the Store, with a ticket: whole, as a head, as a cube, or as parts of what they were (`is_up_in_the_store`); from there with whoever buys them;
* on their own feet with a broom in their hands, if they have taken the offer;
* loose. A cuff has given, or somebody has undone it (`life/mill/loose.rs`), and if they get as far as the street they are out, and nobody's.

And there is one door for whoever does not come out again (`ends` in `life/mill/deeds.rs`): jaws, hooks, fire. Everybody who was fond of them hears of it from somebody. **Whoever is pressed does not go through that door.** They are half a metre each way or as flat as a door, and awake; the Mason lays them in his wall, they can be bought or fetched, and at a factory they can be cut open again, a limb at a time (`life/pressed.rs`, `droid/pressed.rs`).

