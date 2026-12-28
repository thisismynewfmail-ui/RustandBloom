# Machines with joints

**Code:** `world/rig.rs` (what one is), `world/rigs/mod.rs` (all there are), `world/rigs/shapes.rs` (what they are built out of),
`life/engine.rs` (whoever sits in one that is not in a plant, what has been asked of it, and what comes of that). What a beat does to somebody in a
plant: [the plant under the yard](reclamation.md). On the screen: `rust/crates/bloom_godot/src/mills.rs`. The window: `godot/scripts/ui/engine.gd`. The texture sheet: `world/tex/mill.rs`.
**Seen in the game:** everything under a yard; the four in the tiled room under every android works; every rack, lamp, till, bell and bench with a place for a head. F6, *Furniture*.

## The idea

A pendulum has to be told nothing but the time. What takes somebody by the wrists has to be told whose wrists they are. So a machine is a piece of furniture like any other,
and beside its drawing there is a `Rig`: what it can be asked to do (`Way`), what that takes, one `Beat` after another, how its joints stand at any moment of
that (`pose`), where that puts whoever it has hold of (`hold`), and what flies off it (`fx`). All of these are functions of a `Cue`, the moment it is at, and of
nothing else. Whoever keeps the books, whoever puts people into places, and whoever draws it a hundred times a second ask the same functions. So what is seen to
happen to somebody and what does happen to them cannot come apart.

No two times are alike, because every plan is thrown anew (`dice`): the order, a second try, how long it waits, whom it looks at. And
it knows who is in it: how tall they are and what they have left (`Cargo`), whether they are awake and how frightened, who has come to look
(`Cue::eye`), and who is speaking.

## How it works

### Beats

A `Way` makes a plan out of what it has been given: a list of beats, each so many seconds long. Between two beats it goes over from the one pose to the other by itself. A beat may
do something to whoever is in it (`Does`), at a moment of it (`Beat::at`), and it is only named there: `Mill::does` does it in a plant, and `Society::engines_go_on` anywhere
else. And a beat is something to them (`Touch`), and what they say is said to that.

### Those that hold a head

`Op` is what somebody can ask of one that comes to anything, and `asks_there` says what it costs, or why not. What has been begun is in the books (`Works::engines`) and goes on by
the clock (`sets_it_going`); whoever is looking sees it do that.

| | | |
| --- | --- | --- |
| duplicating cradle | two collars, face to face, and between them whatever builds the second from below upwards | there are two of them afterwards, and both remember it; and what the one can do or remembers can be drawn over into the other |
| reading chair | a crown, a drum of paper, a pen on a long arm | what they know is read out and written down; a name is looked for; what they have dreamt |
| blanking hood | a bell, and what comes down inside it | one day, or all of it; the governor let out, or drawn tight |
| splicing frame | two trays that go into one another | two become one, who answers to both names; or they go home with each other's voices |

Everything else with a place for a head has joints as well. Nobody has asked a lamp for anything, but it breathes, and turns to whoever goes by, and draws its shutters when somebody
lifts a hand to it (`the_engines`, `what_moves_it`).

People use them as well: what a works buys in is mostly emptied before it is put into the window, and one whose owner has the money for it is built a second time
(`duplicates_one`).

### On the screen

A machine is one mesh. In every corner stands the number of the joint it goes along with, and where the joints of all of them are goes over once a frame, as one sheet of numbers. What
stands still in it is lit corner by corner, as walls are; what moves is lit by the place where it is just now.

## The files

Those of the plant, from the counter to the fire: `world/rigs/front.rs` (the marks, the hatch), `world/rigs/weigh.rs`, `world/rigs/hanger.rs`, `world/rigs/valet.rs`,
`world/rigs/hose.rs`, `world/rigs/assayer.rs`, `world/rigs/picker.rs`; `world/rigs/spread.rs`, `world/rigs/crown.rs`, `world/rigs/winder.rs`, `world/rigs/stitcher.rs`,
`world/rigs/choir.rs`, `world/rigs/library.rs`; `world/rigs/jaw.rs`, `world/rigs/teeth.rs`, `world/rigs/separator.rs`, `world/rigs/grab.rs`, `world/rigs/compactor.rs`,
`world/rigs/hammer.rs`, `world/rigs/stacker.rs`; `world/rigs/crucible.rs`, `world/rigs/ladle.rs`, `world/rigs/caster.rs`, `world/rigs/quench.rs`, `world/rigs/sump.rs`. Between
them: `world/rigs/yoke.rs`, `world/rigs/points.rs`, `world/rigs/belts.rs`, `world/rigs/throat.rs`, `world/rigs/desk.rs`; and what lies on the belts, `world/rigs/stuff.rs`.

Those that hold a head: `world/rigs/twinner.rs`, `world/rigs/reader.rs`, `world/rigs/blanker.rs`, `world/rigs/splicer.rs`.

## Adding to it

* **A machine.** A file in `world/rigs/`, with a `RIGS` that has everything about it, and its name in `world/rigs/mod.rs`; a line at the end of `props!` with its size. Read
  `world/rigs/spread.rs` first: that is what one looks like when it is finished. Everything that moves is moved by something one can see. Everything it holds it holds by
  something. Then look at it: `cargo run --profile quick -p bloom_core --example rigs -- out.ppm "kind=disassembly frame" n=12`, and with `check=1` it says what is wrong with it.
* **Another thing it can do.** One more `Way` at the end of its list. The numbers of the ways are used by whoever asks (`what_moves_it`, `way_for`), so nothing goes before
  the last.
* **Something that comes of it.** An `Op`, what it costs and what has to be so before (`may_be_asked`), and what it does (`comes_of_it`).

## Do not

* Let a joint, or a hand that has somebody in it, jump within a beat. It is a wrist.
* Use a fixed size for a body. There are some of three metres and some that are only a head.
* Take a limb off somebody in the drawing. Name it (`Does::Takes`), and say where the hand is that has it now.
* Give a machine an eye that is lit like somebody's. Its own is a lens, or a slit, or a lamp.

## Tests

`cargo test -p bloom_core -- world::rig life::engine`: every plan of every machine is gone through with everybody it could be given, looking for joints that jump, things given back where
nobody can take them, and faces inside of something; and whoever has been doubled, emptied or made one with somebody else is asked what they remember.
