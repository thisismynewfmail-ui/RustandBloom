# What one has on, and what it does to one

**Code:** `life/attire.rs`; the garments, `body/wardrobe.rs`; the steps `Dress`, `Borrow` and `Lend`, `life/stage.rs`;
arms and hems, `CoverUp`, `HugSelf` and `Tug` in `anim/clip.rs`.
**Seen in the game:** take somebody's coat in winter; go into a good restaurant after a week in the mines; ring the bell at
three in the morning and look at what comes out of the houses.

## The idea

Clothes are not a costume. Everybody knows what they are wearing, what it is for and what the place they are in asks for,
and knows whether anybody is looking. Whatever follows comes from weighing the one against the other:

`worn(person)` (what it is, how torn, bloody, wet, filthy, warm, formal; is it a uniform they have a right to) and
`asks(place)` (street, home, bed, bath, work, temple, a good house, a feast, mourning) and who is there (`eyes_on`)
go into a `Case`, together with temper, drink, fear and how proper their people are (`strict`).

A small network (`mores`, one for each people, kept in `Society::mores`) turns the case into nine numbers, `Sits`:
**shame, cold, pride, cover, hide, hurry, ask, home, brazen**. It was taught by `raised` how one is brought up to see
it, and goes on learning in the street: each laugh makes the next one of that people blush sooner, each shrug later
(`learn_dress`). When a language model is somebody's mind it can say the nine numbers itself (the tool `weigh_dress`),
and is believed for three minutes.

## What is done about it

| Number | What one sees |
|---|---|
| shame | blushes, does not meet eyes, smaller steps (`anim/affect.rs`); kept up for as long as it lasts |
| cover | arms across the chest, or pulling at a hem that is too short (`carry_oneself`) |
| hurry, hide | faster, eyes on the ground, on the side of the street where the wall is |
| hide | round a corner, or wherever `hideaway` knows, until there are fewer people |
| ask | to somebody who likes them and has a coat on: `Borrow` |
| home | by the shortest way, and `Dress` |
| brazen | answers back |

Others decide too, by temper, by how fond they are, by how drunk, by people (`sees_dress`): look away, stare, laugh, lend a
coat, say so, call it nothing. In Meridian nobody looks up. One of the watch takes people home. All of them remember
(`Deed::Exposed`), and it is talked about. Whoever is in the watch's uniform and not of the watch is asked where they got
it (`Deed::Posed`). A good house does not serve a state (`turned_away`). **The player is subject to all of it**
(`mind_yours`).

## Changing

A person has one set on and the others in `Person::trunk`. `garb_for(errand)` says what one puts on for it, `change` does it, and
`change_between` puts the step in the plan: into the nightshirt before bed, into a towel at the baths, into work
clothes before leaving for work, into black for a burial, into one's best for a feast. Whoever is woken by the bell goes
out in what they slept in.

## The watch, each in its own

Nine peoples have nine watches, and none of them looks like another: a green coat and a broad hat in Hearthvale, a tunic and
a kepi in the Crownlands, a tunic and a peaked cap in Meridian, a shell with a lit seam in Kurogane, the town's tabard and a
kettle helm in Grauholt, an indigo surcoat and a lacquered hat in Yukimori, a leather coat and a brass helm in the Deepworks, a
dark coat and a red cap in the Saltmarch, linen and a striped cloth in Ossuun. Whoever puts out fires has a coat and a helmet
that nobody else has. The trousers are the same for all of them.

* The garments are tagged for that watch alone (`watch0` … `watch8`, `fire`), and `Def::private` keeps them from everybody else.
  Whoever has a calling with clothes of its own is dealt those and no others (`called`). Soldiers wear armour, and the hat of
  the people they serve (`levy0` … `levy8`).
* It goes by whose town it is and not by where one was born: `work_clothes(person, of, …)`.
* Whoever was here before ([lost cities](lost-cities.md)) has no clothes for work: their watch keeps watch in what they always wear
  (`has_work_clothes`, `Person::elder`).
* `WATCH` in `life/attire.rs` lists the coats the watch is known by. In one of those, without being of the watch, one is an impostor.
  Whoever puts out fires is not: before there was a coat for that they were given the constable's tunic, and in old worlds some have it yet.
* `Person::suited` says for which work the clothes in the trunk were made. With other work come other clothes, and the old ones
  are handed in (`change`). The same goes for whoever has nothing left of them, and for everybody in a world put away before it was
  noted: they are fitted the next time they go to work.
* For work that has no clothes of its own one puts on what one wears by day.

## Children

They have no part in any of this. They are dressed, they stay dressed, and nobody can change it: `change`, `take_coat`,
`lend_coat` and `sees_dress` all ask for somebody grown, on both sides, and `Def::for_minors` lists the only garments a
child is ever given. `children_stay_dressed` goes through every child in the world. Keep it so.

## Adding to it

* **A garment:** at the END of `defs!` in `body/wardrobe.rs`, then `cargo run -p bloom_core --example ledger`. If it is for one
  occasion only, tag it `bed`, `bath` or `mourning`, and nobody will be dealt it as ordinary clothes.
* **A people of its own:** a coat and a hat with the tag of its watch, the coat in `WATCH`, the tags in `WATCH_TAG` and `LEVY_TAG`
  (`life/folk.rs`).
* **An occasion:** a `Garb`, its set in `make_up`, when it is worn in `garb_for`, how it is recognised in `worn`.
* **Something else to weigh:** a field at the end of `Case` and a term in `raised`. Networks of saved worlds are of the
  old size: `mores_of` begins them anew.

## Do not

* take more off anybody than a coat, a hat, gloves, a scarf or a bag. What is beneath stays where it is, always.
* write a rule such as "if in a nightshirt, run home". Put what is missing into the `Case`, and let it be weighed.

## From above (F6)

The *Wear* page of whoever is chosen in F6 has what they wear at the top, with the hotbar and the inventory of that person under it,
then one's own hotbar and inventory, and the skins last. It is for grown people only (`admin.gd`, `_wardrobe`); under eighteen the
page is not there, and nothing is taken off or put on them from above (`garden.rs`, `undress`). Everything moves as it does in
the bag: a press picks up, a second press uses, a drag puts down, and a garment dragged onto their clothes goes on them, with
what they had on there going back into the hand (`dress_them`). What is under everything, underwear and bras (`Slot::locked`),
stays on, and is shown as *it stays on*.

## Tests

`cargo test -p bloom_core life::attire`: the network says what it was brought up to say; off with one thing and on with
another; children; in a nightshirt in the street at eleven in the morning; each thing in its place; nine watches in nine
uniforms and nobody in another's; new work, new clothes, and what somebody out of an old world has in the wardrobe.
