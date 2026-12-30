# What the house, the bridge and whoever orders need to know of pickup, proof, graver, parlour, the four at home (proving)

Times are counted from the moment the table stands (`cradle::COMES` after a job begins); how long a job is differs from one to the next: go by `Score::long`.

## A table that only stands there
`proof`, `graver`, `parlour` with an option they do not have (255, as with the other tables): they look on, nothing is done, `Pass(0)` as ever, no `Serve`; `much` over 1.5: so many beats, otherwise twenty. The proof in the short hall with `picture` or `far` does the same, with a hat that is lifted on beat 27.

## Two new fields
* `Now::show: [u32; 4]`: what a machine with many lamps has to show. **Pickup**: 0 a bit for each door that is amber (somebody may come and look), 1 green (ready), 2 red (more than a fortnight); 3: how many are about that can speak (the plate of the licence, three wheels) | minutes of the day << 16 (its clock; from 960 to 1005 the blind is down: *GONE ROUND*). Bit n is door n.
* `Job::word: [u8; 20]`: a name to be written, in capitals and small letters, nought where it ends: whoever has signed. **Graver** draws it before one's eyes, on the sheet and in brass. Empty: a scrawl that nobody can read, out of `seed`.

## `pickup` (one, 12.8 wide; in the black house the other way round)
* **Places** `station::place("pickup", spec, n)`: 0 to 23 the little doors (six across, four down, as they are numbered, less one), 24 to 26 the three stands in the window, 27 to 38 hooks, 39 to 63 shelves: your 64. How a thing lies there: `pickup::lies(spec, kind, n)` (its own origin and turn); what is hung or stood in the window is drawn there while no job has it.
* **What fits where**: `customer_hands::size(kind)`: `Small` behind a door or on a hook or a shelf; `Large` (doorward, night watch, journeyman, roadster, wireless) and `Goes` (hound, burden, scout, orderly, post) on a stand. A `Large` job with a place under 24 is put on a stand of its own accord.
* **The job**: `kind` the ware, `place` which place, `at` where whoever has come stands (nought: nobody), `asked` as with the ushers (it says the first words: "You came." / "You did not come."), `awake` whether somebody is in it, `mind.glad` under -.3: at `lost` it says that it has never seen them.
* `over` 24 beats, `Serve(8)` at beat 20: from then on it is theirs. `show` 10: only looks; with `many` & 1 it **comes in** from the table (`Serve(8)` when it lies behind its door and the lamp is green), with `many` & 2 it **goes round** (`Out(i, 0)` when it lies on a table again). `wrong` `Wrong(1)`. `late` `Serve(0)`: the ticket back. `lost` 31, `Serve(8)` or `Wrong(4)` (it does not know them). `back` 31, `Out(i, 1)` or `Pass(1)` through the door without a number at beat 17, `Serve(0)` a new half at 27.
* **Brought back** (`back`): what is small goes in on the tray, what is large is pushed, whoever has feet goes in by themselves, all by the door without a number (Meridian x 3.88, black house -3.88; z .70; as high as a person, and it opens inwards into the dark). At beat 17 (`Out(i, 1)` / `Pass(1)`) they are at z 1.10 and go on by themselves to 2.60, so that nobody stands in the door when it shuts at 19.5: take them from there (`out.1`, z 1.6).
* **The table stops** where you have it: x -5.80 (Meridian), +6.80 (black house), z -.50, on its rail at 5.05 and shut: she takes the thing out between two ribs, from above, 2.8 m over the floor (`pickup::stop(spec)` is the floor under the middle of the table there, `customer_hands::on_cloth(kind)`, soon `cradle::lies(kind)`, how it lies on it). It is taken to hang there as it stands in any machine: her end to -x, the chair to +x of Pickup's own room. If it hangs otherwise in the hall, tell me by how many degrees.
* Under 24 doors there is ONE lining (newspaper and a lamp): a job sets it behind its own door. Two jobs at once are not possible.

## `proof` (two; `Spec::long` 13.4: the lane, `picture` and `far` only there)
* The same table as everywhere; in the long one it stands at x +3.10 and comes and goes by gates at x +5.6 and -5.6 (`cradle::goes_by`).
* `Serve(stop or 6)` when the card says THANK YOU, `Wrong(3)` when it says AGAIN: one in twenty-five. `picture`: AGAIN if she would shoot at whoever has ordered her. `much`: 2 or more she would, -1 or less she would not / it fails; 0 to 1: it is thrown, by how she takes things.
* `many` & 64 (`proof::with::GOODS`): nobody is in it and nobody has ordered it: it goes by the belt behind (`out.1`, `Out(i, 1)`) and the table leaves with nothing on it.
* `names`: `at` is where whoever she is asked for hangs just now, in the machine's own room (nought: over there somewhere).
* Socket `likeness` (on the coat, a hand's breadth square, it looks to +x): the face of whoever has ordered her, if somebody can draw it. The part `open`, slid along x from 0 to 1: how far an umbrella is open.

## `graver` (two)
* `ask`, `name`: `Stamp`, `Fit(i)`, `Serve(stop or 6)`. She is asked every four beats; the proud say it at the ninth time, and the job is so much longer.

## `parlour` (one, 6.9 x 5.6 x 5.4)
* **The table does not stand in the middle**, but beside the stage: x -2.25, z -1.45. It comes along the front of the box and turns in at the far end: `parlour::way_in()` and `way_out()`, from the same gate at which all the others begin to the same point at which they end (`cradle::GATE`, `cradle::AWAY`).
* What is tried there: `step`, `burglar` a doorward (`kind` 9), `garden` a night watch (10), `bench` a journeyman (11), `shelf` a wireless (12); `kind` 0: the one that belongs to the option.
* **On the cloth lies her arm** (at the bench both), as a limb of the score (`Score::limb`, how much of it: `fixture::share(kind)`): it is the one that is written on the page of the thing, and not one out of the store. She herself is lifted out of the cup (`Held::apart`) and put into the machine; at the end both are where they were.
* `Serve(stop or 5)` once: with her answer to the last question, with what she did when somebody ran, with what she pushed over the edge, with the name that she read or left out. `Pass(0)` when the table goes. No other deeds. How long: 63 to 78 beats.
* `many` & 32 (`cradle::with::LEFT`): the left arm is meant. What she does is thrown out of `mind` (fear, cross, glad, mute), `fight` and `temper`.

## The four at home: `doorward`, `nightwatch`, `journeyman`, `wireless`
* They are heads like the others (`Sort::Head`, one place, the seven shared options first). **They have become larger than 73 says**: a real head with its hair did not go in. Width, depth, height: doorward .62 x .46 x .92, night watch .60 x .56 x 2.06, journeyman 1.60 x .75 x 1.70, wireless .74 x .42 x .70 (`Make::room`): so please take the props from there.
* **The arm is hers.** The part `hand.0` (at the bench `hand.0` the right one, `hand.1` the left) is where her limb begins, and the limb goes along its -y; `bent.0`, `bent.1` say how it is bent: `fixture::bent(&pose, bone)` gives the four degrees, `fixture::share(make)` how much of the limb there is, `fixture::turned(right, share)` a turn that comes before it. So: `frame.bones[hand] * turned(right, share)`, and there the limb with that bend. The picture tool does it like that (examples/mill.rs, "where the machine has given them an arm").
* `nightwatch`: `Job::kind` 1 from her left, 2 from her right, 3 from behind, 0 the dice. `wireless`: `day` `kind` 1 to 11 the mark; `knob` `much` over .5 louder, under it down.
* `doorward`: options by the words that the answering box has (`answer nobody refuse lie friend night empty`), and `bolt`, `holds`. `holds`: `much` over 1: so many seconds.
