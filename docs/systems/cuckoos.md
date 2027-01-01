# Cuckoos

**Code:** their bodies, `rust/crates/bloom_mill/src/nest/cuckoo.rs` and `bloom_mill/src/nest/mien.rs` (faces that move), hung on the skeleton everybody has in
`rust/crates/bloom_core/src/body/cuckoo.rs`; who is one, and whose face they have on, `life/nest/kind.rs`; what they do at home,
`life/nest/duty.rs`; how they get their people, `life/nest/sortie.rs`; what gives them away, `life/nest/tells.rs` (and the breath that others have before their mouths when it is cold, `rust/crates/bloom_godot/src/frost.rs`); how they go after somebody,
`life/nest/hunt.rs`; what they say, `life/nest/words.rs`. On F6, `godot/scripts/ui/cuckoo_bench.gd` and
`rust/crates/bloom_godot/src/nest.rs`. Where they live: [nests](nests.md).
**Seen in the game:** at home in a nest, with their own faces. Elsewhere one would have to look twice.

## The idea

A cuckoo is a person to everything that has to do with people: it has a diary, needs, somebody it would rather stand beside, a view of its own; it
sees, hears, is tired and lonely. What it is besides stands in `Cuckoo`. With a man's face on (`Mask`) everything that anybody could see, hear or look up
about it is that man's; what is its own is put by, and is there again when that comes off.

They take **women**, for the lines, and go about **as men**, for a woman they would have taken along. Each face was taken from somebody who is alive, lives a
good way off, and knows nothing of it. That he exists is the weak spot in it.

| | |
|---|---|
| Skimmer | goes out at night and looks where there is light |
| Caller | takes a face off the wall and goes to live among people |
| Drover | lies beside the road; leads whoever has been brought |
| Ferrier | has the craft |
| Teller | reads what is written in somebody, and writes it down |
| Wright | at the machines, and at the long tables; it has hoses where others have hands |
| Tender | sees to it that nobody is worn out altogether |
| Warder | stands at the gate, and goes after whoever has no number |
| Proctor | says what is wanted |

## At home

`Society::weighs_it_up` weighs whatever there is to be done against who one is and how one is: a machine with somebody in it and nobody at its desk, a post
where nobody stands, a round nobody has gone for an hour, a free place at the tables, the book, the chart; and tired, cold, bored, too long
alone. Nothing is given out. `Duty` is what one of them is about, `Duty::place` where that is, `Stage::at_their_duty` what it looks like. The
nest itself only ever says one thing: that somebody waits to be led, or that somebody is there who has no number (`is_bidden`).

## How they get their people

A nest knows of a place only what somebody has brought home (`Known`): `Society::where_there_is_light` makes it most likely the town next door, and once in a
while one behind three hills. And **whoever is read has it written in her where she is from**, however far off that is: an explorer who is caught
gives her town away (`has_told_them`).

| Leg | |
|---|---|
| `Looks`, `Counts` | over the country in the dark, and an hour outside the last houses. A party that comes by is followed home. |
| `Goes`, `Among` | a stranger comes to town and looks for work. He does what strangers do (`mind.rs`); in between he looks for one who is a good deal alone, and talks to her, where she is, as often as it takes. |
| `Lurks` | beside a road, or behind the last field, for whoever comes home late. Before one's eyes he looks at everybody who comes by (`Stage::somebody_comes_by`) and gets up when the moment is good. She may see him first; and there are other things in a wood at night. |
| `Takes` | to her, when the moment is good (`how_good_a_moment`: how many could hear it, how dark it is, how far she trusts him). It does not have to go well. |
| `Brings` | with her on a lead, over the hill. Whoever kills him, or knocks him down, or tears it off her neck, has her free. |
| `Home` | with nothing, or in a hurry. |

A place where it has gone wrong gets too hot for them (`Known::heat`), and cools down again over some weeks. The craft goes by night, for those who have been
picked out and are by themselves; it is seen by everybody it passes over, comes back no faster than one can run, and lands in the yard. F6, *Have them fetched*,
sends it for somebody by name.

## What gives them away

`Tell`: no breath to be seen in the cold; he does not blink; a cold hand; dogs; the edge of the face, which comes loose with time, and near a fire
sooner; and somebody who knows the man himself. None of it is proof. It adds up in whoever is near him (`Mask::doubts`), faster in people who notice things and in
those who have heard of it, slower in whoever is fond of him. Whoever is certain says so, out loud; it comes off; and it stands there.

Whoever has heard of them can *look at a stranger closely*, lay a hand on his shoulder, and, when they are certain, take hold of his face. A language model that speaks for one of them is told what it is and what it says it is
(`words::what_it_is`); what one can read about him anywhere is that man's (`Person::says_from`).

People remember it (`Deed::Snatched`, `Watched`, `Unmasked`), tell each other, put up bills with names on them, and send for the watch. Whoever has been in a nest
and has come home knows at once.

## Adding to it

* **Another caste:** in `bloom_mill/src/nest/cuckoo.rs` (at the end: it is saved), its build and body; a line in `BROOD`, in `bent` and in `words::caste`.
* **Something else they do at home:** a `Duty` (at the end), its `goal`, `lasts` and `place`, what draws them to it in `weighs_it_up`, what it looks like in `at_their_duty`.
* **Another tell:** `Tell`, how much it is worth, when it is there (`tells_of`), and what one sees.

## Do not

* let one of them know something nobody has told it: neither where a town is nor who lives there;
* give one a woman's face, or a face that nobody has.
