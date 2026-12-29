# What the house, the bridge and whoever orders need to know of pickup, proof, graver, parlour, the four at home (proving)

Times are counted from the moment the table stands (`cradle::COMES` after a job begins); how long a job is differs from one to the next: go by `Score::long`.

## Two new fields
* `Now::show: [u32; 4]`: what a machine with many lamps has to show. **Pickup**: 0 a bit for each door that is amber (somebody may come and look), 1 green (ready), 2 red (more than a fortnight); 3: how many are about that can speak (the plate of the licence, three wheels) | minutes of the day << 16 (its clock; from 960 to 1005 the blind is down: *GONE ROUND*). Bit n is door n.
* `Job::word: [u8; 20]`: a name to be written, in capitals and small letters, nought where it ends: whoever has signed. **Graver** draws it before one's eyes, on the sheet and in brass. Empty: a scrawl that nobody can read, out of `seed`.

## `pickup` (one, 12.8 wide; in the black house the other way round)
* **Places** `station::place("pickup", spec, n)`: 0 to 23 the little doors (six across, four down, as they are numbered, less one), 24 to 26 the three stands in the window, 27 to 38 hooks, 39 to 63 shelves: your 64. How a thing lies there: `pickup::lies(spec, kind, n)` (its own origin and turn); what is hung or stood in the window is drawn there while no job has it.
* **What fits where**: `customer_hands::size(kind)`: `Small` behind a door or on a hook or a shelf; `Large` (doorward, night watch, journeyman, roadster, wireless) and `Goes` (hound, burden, scout, orderly, post) on a stand. A `Large` job with a place under 24 is put on a stand of its own accord.
* **The job**: `kind` the ware, `place` which place, `at` where whoever has come stands (nought: nobody), `asked` as with the ushers (it says the first words: "You came." / "You did not come."), `awake` whether somebody is in it, `mind.glad` under -.3: at `lost` it says that it has never seen them.
* `over` 24 beats, `Serve(8)` at beat 20: from then on it is theirs. `show` 10: only looks; with `many` & 1 it **comes in** from the table (`Serve(8)` when it lies behind its door and the lamp is green), with `many` & 2 it **goes round** (`Out(i, 0)` when it lies on a table again). `wrong` `Wrong(1)`. `late` `Serve(0)`: the ticket back. `lost` 31, `Serve(8)` or `Wrong(4)` (it does not know them). `back` 31, `Out(i, 1)` or `Pass(1)` through the door without a number at beat 17, `Serve(0)` a new half at 27.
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

(The proof whole, the graver whole, the four at home and the show house follow one after the other; what they need besides is written here when they are handed in.)
