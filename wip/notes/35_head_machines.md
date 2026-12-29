# 35 · Every machine that runs on a head, and the copyist

Builds on 30 (wins), 22 §5 §15, 24 §6, 26 §8, 27, 29. `M/` = rust/crates/bloom_mill/src, `C/` = bloom_core/src, `G/` = bloom_godot/src. Metres, seconds; the machine looks to -z, +x is the LEFT of whoever stands before it.
**Sketched and tried**: all twelve stand as rough rigs in a copy of the crate, `scratchpad/designer_heads/crates/bloom_mill/src/station/heads.rs` (not in the repository; take it as a quarry), pictures `scratchpad/mill/try_heads_*.png`, with heads of all five classes in them. `mill check` finds nothing wrong with the eleven small ones. Measures, parts and triangles below come from there.
Shorthand: **S** = the second at which the use has its effect (light, sentence, coin on the counter). **D** = what the dice throw. Times are nominal; every score is stretched +-20 % by them besides.

## 1. The idea (DECIDED)
**Whoever has become a head is given back exactly one limb: the one the work needs.** The till has a hand. The signal has two arms and no hands. The lamp has a neck, and lids. The question post has a finger. The terminal has teeth, and writes with them. The box by the door has ribs, ears and a fist. The fortune box has thumbs that are not its own. The rack has one spine for six. The waking frame has somebody else's eyelids. The glass bell has been given breath, and nothing to do with it. The heap has nerves with nothing at the end of them.
So nobody sits *in* a thing: the thing has been grown on to them. They use it, are good with it, hide behind it, are hurt through it. No gloves, no curtains, no faces drawn on housings, no neon jokes. What frightens is that it fits.
1. **The limb obeys the head; the collar obeys the house.** Mood changes how the limb moves, never whether the collar holds.
2. **The limb is taken first and given last**: going out it dies before the neck is free, going in it moves before the face does.
3. **Nothing is used without something being seen to serve**: it comes out, is written, lit, laid in a palm, opened.
4. In each there is one **kindness** (when it is glad), one **omission** (when it has gone quiet) and one **tell** (when it is afraid). They are what one learns to read.

## 2. What they share

### 2.1 Furniture and rig
* The prop keeps number, `Def.size`, use, box, `Seat` (29 §10). Its builder in goods/heads.rs becomes the part that never moves, out to the full size (its tests go on holding): foot, trunk, back, mast. The rig stands on its foot and draws all the rest. `Sort::Head`, one file each: `station/head_rack.rs` .. ; the throat in `station/throat.rs`.
* Lamp and signal are looked at from afar and bend: their prop is foot, a thin mast (r .025, at z +.10) and, for the signal, the cross-bar its arms rest on; the rig is drawn to 110 m, its pose frozen beyond 45.
* Others: every frame to 12 m, habits ten times a second to 40 m, then nothing but the prop.
* Budget: 64 parts, 6,000 triangles; rack 70 and 8,000, frame 90 and 9,000. One solve is 10 to 40 us (measured, opt-level 1). What is dear: a vertebra 144 triangles, an arm with its hoses 2,100 and 50 parts. So: spines of at most 14 bones; the plug is a lathe, not vertebrae; thin arms go without hoses (wanted: `Size.bare: bool` in `M/arm.rs`).
* Dress by `Spec.house`: 0 bone, gullet, green enamel, brass, black iron, amber; 1 dark plate, dark sinew, black iron, cold lamps, no brass. `variant` 1 (class 0 and 1): rusted plate, hide straps, webbing, a rib missing. Never a missing finger at the collar: that part is always looked after. Bell and fortune box abroad: house 0 in hide and brass, no electric light.

### 2.2 The throat: `throat(k, n, at, leads) -> Id`
One bone `seat{n}`, its joint at the end of the neck, equal to `berths::seat_at` to the millimetre (a test). On it: a gullet that widens from r .055 to a ring of r .115 (y -.13 .. 0) with six keyed contacts; **three fingers** of bone hinged at r .10, y -.05, at 122, -122 and 0 degrees (behind), up round the jaw to y +.24 (as on the cup of the chain, `station/cup.rs`: the same hand holds them everywhere): 0 shut, 34 open, by the size of the head -14 to +10; **the plug**, three rings on a stalk, that rises 8 cm into the neck; **two leads** on the seat, each 46 cm: the thick one into the nape (0, .08, .185), the thin red one under the jaw (-.07, .06, .12); **three beads** at the front right, a part each so that each has a brightness of its own: green awake, amber gone quiet, red switched off, none empty. 24 parts, 700 triangles; on the rack without moving leads 8 parts.
Free: 28 cm to either side and 62 cm up from the collar. A test for rigs like `a_head_fits`: in habit and in every score no solid enters the head's box but fingers, plug, leads and what is named `touch.*`; and like `one_can_see_who_it_is`: at rest six tenths of the face are free from two metres in front.
Heads over .56 wide or .60 high are refused by lamp, bell, niche and fortune box: "{name} is too wide for it. Somebody would have to take something off, and there is nothing left to take off."

### 2.3 What it is told (additions to `M/station/mod.rs`, `M/score.rs`)
```rust
pub struct Mind { pub there: bool, pub on: bool, pub glad: f32 /*-1..1*/, pub fear: f32, pub cross: f32, pub mute: f32, pub pain: f32, pub talk: f32, pub size: Vec3, pub class: u8 }
pub struct Clocks { pub near: f32, pub stare: f32, pub lost: f32, pub empty: f32, pub night: f32, pub rain: f32 }
//  Now += heads: [Mind; 6], clocks: Clocks          Job += place: u8, mind: Mind, at: Vec3 (a road, a door, a bearing, in its own room), kind: u8
pub struct Mask { pub lid: [f32; 2], pub smile: f32, pub power: f32, pub gaze: Option<Vec3>, pub show: Option<(Feeling, f32)> }   // NaN: not touched. Held += mask, by: Option<J>
//  Score += mask(who, t, long, ..), perch(who, t, long, spot of the end of the neck, turn, ease)
```
* `Clocks` are seconds since somebody came within 3 m, since a gaze or the crosshair rests on the face, since a neighbour's head went, since it is empty; below nought: since that ended. Habits are functions of them and need no memory: `k = smooth(0, 1.2, near)`. The bridge keeps them; `Mind` it reads from the head's own `Puppet` (29 §8).
* **Bodies handed to `solve`**: 0..n-1 the heads by place, **n = whoever uses it** (`Doing.by`), from `Cast::bone`; the player's hand from the eye. So the till takes the coin out of a real palm (`Spot::Of(1, J::HandR, ..)`), the lamp follows a real walker, the box by the door looks into real eyes.
* `Mask` goes into `FaceState` after `express` (`lid`, `smile`, `power`, `gaze`; C/body/face.rs:60). Thumbs, hooks, wires and the running through of the face need it.

### 2.4 Mood is movement: `Manner::of(&Mind)`
| | waits first | pace | goes | how far | besides |
|---|---|---|---|---|---|
| glad (> .3) | .05 | 1.1 | Soft, Snap | all the way | its kindness |
| afraid (> .5) | 0 | 1.35 | Snap, 8 % too far, trembling 12 mm x fear^2 | close to its own face | its tell; the leads beat double |
| cross (> .4) | .2 | 1.0 | Hit | too hard | no word |
| quiet (mute > .7) | .9 | .7 | Notch(3) | two thirds | its omission; head hung 6 degrees |
| despair (mute > .9, or dread > .8 with fear low) | | | stops half way for 1 to 3 s | | **then the house finishes it**: one hard beat in the leads, and the limb is driven through the rest like an arm that somebody else is moving. The eyes watch it do it. |

### 2.5 The scores every one of them has
**`in` 4.4** (3.2-6.0). 0 the limb lies as it fell; the seat comes 6 cm up to meet the neck, the fingers open one by one. .5 neck on the ring, which turns up to 20 degrees until its key finds the slot. 1.2 the fingers come home, one after another; the last waits until the head has stopped looking round. 1.9 the plug rises, stops at the contacts, a quarter turn, home: `power` 2 for .08 s, and the face runs through everything it can do, six feelings, .09 s each. 2.5 the leads lift their ends, feel along the jaw, find their ports; the oil in them begins to beat. 3.3 **the limb tries itself, once, before there is anybody in the eyes.** 3.8 bead green; the first word (`Cue::PutIn`). *D: 0-2 misses of the key, a scrape each; order of the fingers; how long the last one waits (.2-.9); order of the feelings; which lead is first, and whether it tries the ear before (15 %).*
**`out` 5.2** (4.0-7.5). 0 the limb is laid down and goes dead: from here on nothing in this thing is hers. .7 the nape lead is looked for by feel, a quarter turn, drawn; three drops; the lids sink by a third. 1.6 the red lead: her voice is thin from now on (pitch 1.25, loud .6). 2.3 whatever else is on her: tape, rods, wires. 3.0 the plug turns back and sinks: `power` .3, then .8 on her own cell. 3.6 the fingers. 4.4 the seat lifts 8 cm and tips her 8 degrees towards the hands; the neck is free: the first word (`TakenOut`, `Stolen`). Then: the plug goes after the neck for a hand's breadth, feels about for 6-20 s and sinks; the leads drip for 20. *D: 0-2 wrong places for the first lead (hair, a pipe that is only a pipe); which finger sticks (30 %, +.5-1.1 s, bent up by hand); order; whether she shuts her eyes; how long the plug goes on looking.*
**`torn` .8**: whoever takes her walks off (> 1.6 m), a blow, a thief in a hurry: all at once, `Crackle`, `Gush` .5, the leads whip, two fingers stay bent out until somebody mends it. *D: which two; what the limb was doing; one lead goes along for a metre.*
**`dark` 1.8**: a rod beside the nape presses 3 mm. The limb runs down first and stays where it is, then sinks for 6 s; the face goes out from the rim inwards, one eye last. *D: where the limb stops; which eye, how much later (.2-1.1); the word it was in the middle of is cut there.*
**`wake` 2.6**: the limb twitches before there is anybody; the lids flutter; the eyes come on, not together, and look for whoever they saw last. *D: 1-3 twitches, 2-5 flutters, .1-.7 s between the eyes.* The longer it was dark, the longer (to 5 s). (DECIDED: whoever works there wakes a dark one once a day, 29 §11; in the street the lamplighter's hour, 17-19 h, any caretaker.)
**`mend` 9** (7-12), in place, by a mechanic, a caretaker, or the player from the page: the seat tips her 25 degrees forward, so that she looks at the floor and one has her nape before one. A needle tries the four contacts; at each the limb does one thing by itself. One answers in the wrong place (40 %: an eye shuts instead of the hand) and is changed over. Bent fingers are straightened; wear -3, no grade. *D: order; which is wrong; what the limb does; whether she says "warm" and "cold" or nothing.*
**`wiped`** as long as the chore: the limb holds itself off the cloth, the eyes are shut; glad, she leans 3 degrees into it.
**A neighbour's head** (within 8 m) taken, torn, broken: the limb stops where it is for 2 s, the eyes go there, the leads beat double for 40 s; then the work goes on, more quietly than before.

### 2.6 How a head lifts and turns while its berth stays (22 §15.8)
1. `G/`: `rigs.socket(prop, place) -> Option<Affine3A>` = foot of the prop x bone `seat{n}`; asked in cast.rs:653 beside `cradle`, before the core's `lie`; `still` is false and `every` 1 as long as a score runs. At rest it is the berth exactly, so nothing jumps when a rig is made or freed.
2. **The core does not wait for the picture.** `lift` and `put_in` change the berth at once, as every test wants; only the drawing holds back: during `out` the head, though already `Held`, is drawn in the socket until 4.6 s, and `palms.rs` shows empty hands at work; during `in` it is drawn from where the hands had it (blend .35 s from its last transform) to the socket. An NPC stands still until `Doing` is over (`bears` waits for it); whoever leaves early gets `torn` (feel pain .3, no grade).
3. Limits: habits 4 cm and 12 degrees; scores 25 cm and 40 degrees; only `in`, `out`, `thief` go farther. In scores that go over 10 cm the core sets `Live.lie` from the same score at 20 Hz (never saved), so that one can still aim at her and she sees from where she is.
4. Voice, bubble, name go by the doll (`cast.crown`) and need nothing.

### 2.7 What the simulation sends, once and for all of them
```rust
pub struct Doing { pub prop: u32, pub place: u8, pub what: &'static str /*Choice.id of its make*/, pub head: Id, pub by: Id, pub t: f32, pub rate: f32, pub seed: u32, pub much: f32, pub at: [f32; 3] }
impl Stage { pub(super) fn does(&mut self, q: &Prop, place: u8, what: &'static str, by: Id, much: f32, at: Vec3) -> f32; pub(super) fn asks(&mut self, by: Id, q: &Prop, what: &'static str) -> Option<f32>; }
```
* Kept in `Minding`, published in every snapshot (`Out.doing`, `Out.seated: Vec<(prop, place, Id, mute)>`), never saved. One at a time to a prop, one waiting, a third replaces the waiting one. `seed = hash(prop, use count, head)`.
* Coin, `done`, purpose, memory: at once (tests); sentence, light, card, cry: at the cue `Deed::Serve(n)`, dropped if the asker is over 6 m away. The core builds the same `Score` from a rig without paint and runs its cues.
* **One door, `asks`, for the player and for everybody else.** NPCs call it at the first tick of `handling` (29 §8) with their gesture's seconds: the score has a middle marked `again` (new dice each round) that is repeated until they are done. They pay, get the sentence, remember it; the head has a `done` and a tie. No child gets anything but the harmless uses (marked o).
* `fill` no longer means "in use" for these kinds; for lamp and signal it means lit. An empty lamp has no switch.
* A test runs every `what` in `C/` against `Make.options`, and every cue name through `sound::make`.

### 2.8 Sound and light
One-shots `arm.mill.head.*`: ring key finger plug port draw drip tooth drum drawer coin punch ticket tick knuckle bar leaf carbon plate pane. Loops `arm.on.mill.head.*`: gut (beats 50 a minute, 110 when afraid, pitch by size), breath, arc, paper, clockwork. Reach 5 m, lamp and signal 14, the knuckle 9. The gut is never louder than .2: one hears it when one has bent down to her.
Block light only from lamp and signal, only at S. All else is emission, and at most one `Glim` a machine, near.

## 3. The eleven

### 3.1 `rack` · head rack · 596 · six places · one spine for six
**Form.** A chest, open in front, with six faces where the heart would be. Prop: pump box .50 high with three drawers and three sight glasses in which the common oil rises and falls; four thin uprights. Rig: a spine (12 bones) at z .25 from .40 to 2.14; from it four ribs a side to each row, out to x +-1.0 and forward past the outer heads, their ends open; two collar bones (y .64 and 1.37) that carry the throats; an upright rib between neighbours. From the spine one hose to each nape: six necks, one pump. Under each place, on two hooks, an enamel ticket 20 x 10 cm with four number drums. Under the lid a rail, and on it **the reader**: a carriage and a thin arm (.56 + .52) with lens and lamp. It is not theirs. It is the house's.
**Moves.** Seats (14 cm out, 35 degrees), fingers, plugs, reader, drums, two lamp strips, pump.
**Habits.** The pump goes 14 times a minute and all six rise and sink 4 mm with it, together, like one sleeper. Every 40-90 s the reader goes to somebody (new ones and frightened ones more often): `read`. Night: strips at .15, the reader's lamp is the only one that moves. Somebody passes: the chest draws breath, ribs open 2 cm, all faces up 2 degrees; it lets it out when they have gone. Stared at: that place comes 3 cm forward by itself and its neighbours go back 1. Switched off: the reader taps it once and goes by. Quiet: sunk 2 cm. One taken: its collar stays open and feels about; the reader swabs it and turns its ticket to nought; the two beside it stand 4 degrees turned to the gap for ten minutes; the pump goes a little quicker, for there is more for each.
**Uses.**
* `read` 4.4: runs there, unfolds, one claw under the chin lifts it 6-14 degrees, lamp into the eyes, then behind to the number; the drums turn to what it found; it lets the chin fall. *D: eyes or neck first; how long the lamp stays (.3-1.6 by `cruel`); misreads and goes back (18 %); passes one by without a look (10 %).*
* `chosen` 3.4, S 1.6 (`at` = the buyer): its strip up, the others' down to .25; the place slides out, overshoots, turns to the buyer; the ticket is held up. *D: .1-.8 s late; whether the neighbours look; whether the reader comes to hold the lamp.*
* `passed` 2.8: back, slower than it came; its light goes out last. *D: stops half way (.4-1.2 s), in case; which neighbour's light is first; whether the head still looks after them.*
* `price` 3.2 (`much`): marked down. The reader hooks the ticket, the drums run down digit by digit, over her head and upside down to her: she hears how far. *D: sticks between two figures; runs past and comes back; order of the drums.*
* `sold` 3.6, S 2.0: punched, once, twice; the ticket drops into the drawer; then `out`. *D: 1-3 bites; the drawer; whether the others shut their eyes.*
* `look` o 2.6: the foot's drawers, for whoever only wants the drawers. *D: which first; one sticks; how far.*
**Kindness**: beside a frightened one it leans over until the temples touch. **Omission**: does not come forward when chosen; the house pushes. **Tell**: ticket rattles on its hooks.
**In 3.6, out 4.6**: the place comes out to take and to give. **NPC**: a buyer has two to four `chosen` in turn, and the others `passed`, before one is `sold`; the police only `read`.

### 3.2 `frame` · waking frame · 597 · three places · somebody else's eyelids
**Form.** Three ribbed pillars under a steel table, and behind each place a heron: a neck of bone (`Make::Spine`, 14 bones, reach 1.4) bent over the crown, at its end a hood r .18 with a ring lamp, a lens, two lid hooks and three needles. At the table's edge a strip of paper and a pen for each. Prop: pillars, table, back rail with the paper boxes to 2.31.
**Moves.** Three herons, six hooks, three pens, three throats.
**Habits.** The herons sway 2 cm over whoever is dark, as over eggs; now and then one goes down, listens, comes up. Night: hoods down to the crown, lamps .1. Somebody passes: one heron looks up. Stared at: the hood comes between: not finished. While one of the three says its first words the other two pens stop.
**Uses.**
* `wake` 8.4 (6.5-10.5), S 5.2: hood down behind the crown; needles at nape and temples, one after another; a hook lifts one lid, the lamp goes across the eye, then the other; current: the face runs through itself; the first look; the first words, and the pen writes them down as fast as they are said (`much` = letters); then a tick if it said something, a cross if it asked something, nothing if it said nothing. *D: which needle, and whether one is drawn and set again (20 %); which eye; what it looks at first: lamp, hood, neighbour, you; how long until it speaks (.3-2.4).*
* `again` 6.0: it is awake and has said no. The hood waits over it as if it were thinking; needles; dark; .8 s; `wake` in half the time. On the back rail a drum counts: some have a four there. *D: how long it waits (.6-2.0); whether it gets the word out; what it says instead the second time.*
* `test` 9.5 (NPC 14): joy, fear, grief, anger, pain, nothing, each driven by two needles, looked at, ticked. *D: order; one comes out as another (it smiles at pain) and is done again; the last one stays on the face a moment after the needle is out; which that is.*
* `study` 3.4, S 1.8: the strip of the last one is run back and read: name, hour, first words. *D: how far back; overrun; which line the lens stops at.*
**Kindness**: the hood turns its lamp aside. **Tell**: it looks up into the hood, not at you. (New ones have no omission yet.) **In 4.4, out 5.0**: the heron takes and gives. **NPC**: fitters `wake`, `again`, `test`; they look at the paper, not at the face, if they are that sort.

### 3.3 `terminal` · attended terminal · 598 · 1.09 · teeth
**Form.** A desk on a windpipe; on it, in a half circle of r .36 before the chin, **forty type bars standing like a lower jaw**, four to a part; under the chin a roller, and paper that comes up out of the desk, over it and down into a basket. Behind: a tower with ten card drawers for ribs, a spine between them, two fans for lungs. Two rods from the tower end in pads at the temples, each with a hook for a lid. The leads bring the cards in at the nape; what she makes of them goes out under the chin.
**Moves.** Ten gangs of teeth, roller, paper (a strip of 12 slats), ten drawers, fans, pads, hooks.
**Habits.** Now and then a tooth lifts and lies down. Every 20-50 s half a line, of nothing anybody asked. Fans as fast as it is afraid. While staff work, `file` at a third. Night: so soft that one hears only the paper. Somebody passes: it stops in the middle of a word until they have gone. Stared at: the jaw closes, the pads draw back. Quiet: one figure, again and again, every two seconds. Off: teeth half up.
**Uses.** All: pads press, hooks take the lids, drawers open in a wave, the eyes go over the cards, the teeth strike, the paper climbs, pads let go. E goes round the first three (DECIDED: `comes_to` in three pieces, a sentence each).
* `sum` 3.0, S 2.1, takings: only the right-hand teeth, figures; the last one struck twice. *D: 2-4 drawers, order, rhythm of the teeth, a slip struck over.*
* `way` 3.2, S 2.3, what it gains or loses: seven drawers, one a day backwards; then one long stroke up or down the paper (`much`). *D: a day it stops at; order of closing; how hard the stroke.*
* `staff` 3.4, S 2.4, who is on the books: one drawer, a card for each (`much`); the last card stays flat: it is hers. *D: speed, one card twice, whether she looks at it.*
* `find` 4.6, S 3.4, somebody by name (talk, clerks, the watch): a hook runs down the tower, past it, back; one card comes right out before her eyes. *D: 0-2 wrong drawers; how far past; how long she looks (longer if she knows them).*
* `none` 3.4, S 2.6: all the drawers at once, all shut; one stays open. *D: which; order; whether she tries again by herself.*
* `print` 4.0, S 3.2, F: a page: the paper runs 40 cm, a bar tears it, the jaw holds it out. An item. *D: tears askew; lines; which teeth hold it.*
* `file` 14 and round again, staff: cards in, stamped, back. *D: drawers, one put back wrong and fetched, speed by the clerk.*
* `empty` 1.8: paper runs blank round the roller. *D: how far, whether one tooth strikes, which drawer.*
**Kindness**: a line more than was asked ("He is late with it because of the child."). **Omission**: figures, no word. **Tell**: holes torn, paper doubled. **In 5.2, out 6.0**: the paper is threaded, or cut: it hangs from her nape for as long as one carries her. **NPC**: three to five questions, `find` for the watch.

### 3.4 `lamp` · attended light · 599 · 2.81 · a neck, and lids
**Form.** The best silhouette of the eleven: a clawed foot, a neck of black vertebrae (18, `Cord`, 1.72 long) with one thick gut climbing it, and at the top **seven leaves of black plate with a spur of bone each, hinged under the head and closed over it like a hand.** No leaf stands before the face; the front two overlap when shut. Behind the skull two carbons and the arc: the light falls between the leaves and out through the eyes, which is where it always seemed to come from (cogs.rs: "It gets into your eyes. It's behind them."). A thin mast stays upright and holds the neck by a hook at 3.4 m.
**Moves.** Leaves, `head` (the lantern; the neck follows), carbons, chain and ring at 1.5 m.
**Habits.** Day: shut, a slit before one eye. Night: open, 2 cm of sway. Whoever walks under it is lit from the front, never from behind: the leaf on their side sinks as they come, and the next, and the next. Stared at: the arc goes down a third so that one can see her. Rain: the leaves over the crown close, those round it stay. Quiet: lit, and not once looks down. Fog and fear: lit early. Off or empty: shut, dead.
**Uses.**
* `lit` 2.8, S 1.7: a swelling climbs the gut from the ground; the carbons touch, part, spark; the eyes go amber, then white; the leaves come down one by one. *D: 1-3 strikes; order of the leaves (first where somebody stands); one jerks.*
* `out` 2.6, S .9: at dawn the leaves close, the east one first; the arc sinks to a coal. *D: order; one time in four a slit stays open for some minutes, to see the morning; how long the coal glows.*
* `pull` 1.4 (chain): awake, she does it with her lids shut tight, and undoes it two seconds later if she thinks otherwise. *D: how long she holds out (1-3 s), which leaf goes first, a flicker (not with CALM).*
* `after` 5-9 (by = the walker; `much` = how bright): **looking after somebody**: alone, drunk, limping, followed. The leaves on that side sink 12 degrees more, the neck leans 8 cm, the light goes along with them to the edge of its nine metres and stays there until they are out of sight. .6 for a drunk; 1.2 and hard on whoever is behind them, if they are followed. *D: how soon she notices; how long she looks after them; whether she says it.*
* `keys` 4.5 (`at`): somebody is looking for something on the ground: leaves in to a narrow cone, on that spot. *D: tries beside it first; wanders; stays on after.*
* `warn` 1.6: something is coming that people ought to run from: all leaves down past the level, white; then shut but for two slits. *D: 1-2 flares, which slits, whether the voice breaks.*
* `thief` 7.5: at night, by somebody with a screwdriver: nobody has told it to bow, so he works from above, cap, four screws, leaf after leaf; she opens and shuts the ones she still has, for whoever might be looking. *D: order of the screws; one dropped; how many times she signals.*
**Kindness**: a pace further than its nine metres. **Omission**: as above. **Tell**: leaves half shut, light jumping from shadow to shadow.
**In 5.4, out 6.2**: **it bows.** The neck leaves the mast, comes down in 1.9 s to breast height before whoever stands there, opens all seven, and takes her out of their hands, or gives her into them; tried: `try_heads_lamp2.png`. Empty, it stands bowed for a minute.
**NPC**: caretakers at dusk go round and look up; only that.

### 3.5 `post` · question post · 600 · 1.33 · one finger
**Form.** A black upright case, narrow at the shoulder, with a cowl of ribs round the head; in its breast a sheet of paper behind iron, and a needle over it. Out of the back, over the roof, **an arm of bone (.62 + .58) that ends in a single finger 40 cm long**, folded like a sting. Prop: case, ribs, roof, the lit letter over it, very small.
**Moves.** Seat (18 cm out, 40 degrees), arm, two knuckles, needle.
**Habits.** The finger lies on the roof and taps, four taps and a pause. Somebody passes: it lifts 5 cm; stands; lies down. The needle goes back over an old scratch. Stared at: the finger is drawn in behind the head. Night: it points at the nearest light. Rain: it lies over her like a roof. Off: hangs down in front to the ground.
**Uses.**
* `way` 5.8, S 3.4 (`at` = the true place): the seat comes out, she looks at who asks; the needle scratches the way into the paper, from here; the finger unfolds over the roof and points, truly, higher the farther it is; it nods once for each turning; holds; folds. The asker's eyes follow it. *D: finger or needle first; corrects itself by some degrees (20 %); 1-3 nods; how long it holds.*
* `hour` 2.8, S 1.2 (`much`): the finger beats it on the iron. *D: rhythm, a miscount taken back, where.* o
* `map` 3.6, S 1.0: the needle goes to where one stands and taps, twice. *D: from which side; goes on to a place she likes; how long she watches one read.* o
* `lost` 3.6, S 2.4: she does not know it. The finger goes once round the horizon, stops, and is laid on her own crown. *D: which way round; stops at a wrong one first; how long.*
* `twice` 2.4: the same one asks again: the finger is there before the question. *D: how much earlier; needle or not; whether it stays out after they have gone.*
* `always` 2.6: "Is it always like this?" It lifts, thinks better of it, lies down. *D: how high, how long, whether it points at her.* o
* `empty` 1.8: points at the ground. *D: one of three places; speed; whether it scratches there.*
**Kindness**: points a second time, at the corner where people go wrong. **Omission**: points without turning her face. **Tell**: the finger stays over her like a roof. **In 4.2, out 4.8**: finger down first. **NPC**: whoever is lost really comes here, asks (`look_for`), gets `way`, and goes where it points.

### 3.6 `signal` · attended signal · 601 · 2.5 · two arms, no hands
**Form.** A mast like a shin bone, on it a ribbed chest .42 wide with a lamp in front and one behind, two shoulders; two insect arms (.62 + .62) that end in **blades .70 long, oxblood enamel with a white band**. At rest both stand folded before the chest. The head is above the shoulders, on a neck of its own. Prop: mast, cross-bar 1.8 wide on which they rest.
**Moves.** Arms, seat (40 degrees), lamps (red and green each a part).
**Habits.** The blades open and shut a hand's breadth, as if counting. She looks at whoever is waiting, never at the carts. Night: arms down, one lamp. Nobody for an hour: one arm is stretched out, all the way, and folded. Stared at: the blades cross before the chin. Off: they hang; carts creep.
**Uses** (all from `Signal.cross`; `at` = the road).
* `stop` 2.4, S .5: one blade falls across the road, level, and stands; her face turns to that road. *D: which arm; from above or from the side; it trembles after the fall; the second follows or not.*
* `go` 2.6, S .6: it folds; the other sweeps them over, in strokes. *D: 2-4 strokes; the last one held; hers or the walkers' direction first.*
* `hold` 3-6, S .5 (a cart comes on): both blades out, one above the other, red; she leans towards it; as long as it takes. *D: order; how far she leans; whether they beat.*
* `slow` (by = the walker): somebody slow is still on the road: the green is held, the free blade goes along beside them at their pace, a metre off, until they are over. *D: how soon; how near; a small stroke behind them at the end.*
* `hit` 5 and 20 s: a cart did not stop: the blade is flung round and hangs by a tendon; lamps mad; then the other arm takes it, sets it back in its shoulder, and holds it there until it stays. *D: how it hangs; 1-3 tries; whether it is ever quite straight again (wear).*
* `pull` 1.6 by hand; `empty`: folded over the hollow of the neck, like something dead on its back.
**Kindness**: `slow` for dogs. **Omission**: goes by the clock, looks at nobody. **Tell**: both blades before her face, and the road is nobody's.
**In 5.6, out 6.2**: **its own arms fetch its head**: they come down, lay the blades side by side at breast height, take her from the hands, carry her up, set her on the neck, and feel whether she sits (tried, no arm falls short: `try_heads_signal2.png`). Out: they lift her off, and hold her out, and stay like that, held out, until night.
**NPC**: walkers wait, look up, go when it sweeps; drivers brake at the blade.

### 3.7 `bell` · glass bell on a stand · 602 · 1.04 · breath
**Form.** For drawing-rooms, and for peoples without current: three brass claws, a turned column in dark wood with a slit through which clockwork is seen, a round table that turns in teeth, a dome. Rigs have no clear glass: the dome is ten ribs of glass thin as straws on two rings, with a knob (`try_heads_fit.png`); a third, transparent surface may come later. Two wires as thin as hair go from the table to the corners of her mouth. In the column a bellows: **it has been given breath, so that the glass mists before its lips and it looks as if it were alive.** It is alive. A brass plate with two dates.
**Moves.** Table (30 degrees, in ticks), dome (12 cm up on three rods; 45 cm for `out`), wires, bellows.
**Habits.** Nine breaths a minute, a patch of mist, gone. The table ticks after whoever crosses the room, two ticks behind. Night: breath four a minute, eyes open. Stared at: the wires draw. Every second day it has to be wound; unwound, the breath stops first, and the mist, and she goes on looking.
**Uses.**
* `look` o 3.2, S 1.4: ticks round to face one, breathes in, the wires draw up the corners of her mouth for as long as one looks, and let go. *D: 3-9 ticks, overshoot by one; left corner first or right; one wire slips.*
* `close` 5.0, S 2.0: the dome rises a hand; one hears her; it sinks when one straightens up. *D: how high, how evenly, whether it waits for the end of her sentence.*
* `tap` o 1.6, S .1: she starts, the wires slip, one sees her own face for half a second; they draw again. *D: which wire, how long, a tick back.*
* `dust` 6.5: dome off, cloth, lids shut by the cloth, dome on; the wires are set anew, with a fingertip. *D: order; left smiling wrong until next Monday (15 %); whether anybody speaks to her.*
* `guest` 8.0: the owner shows her: dome up, she says something, dome down in the middle of it. *D: where it cuts; who laughs (grown people only); whether she goes on inside.*
* `witness` 3.0 (`at`): something was done in this room: the table ticks round to the door they went out by and stays there for an hour, whatever the wires do. *D: speed, how long the mist is gone, whether she says it.*
* `wind` 4.0: a key in the back, 12-20 turns; the breath begins. *D: turns, a tooth missed, first breath long or short.*
* `empty` 2.0: it looks for a face to turn to anybody.
**Kindness**: one long breath over the inside of the glass until it is clear. **Omission**: breath so shallow that nothing shows. **Tell**: mist all over. **In 4.8, out 5.6**, the gentlest of all, with a cloth. **Broken**: the ribs fly, the wires hang from her mouth.

### 3.8 `till` · attended till · 603 · 1.02 · a hand
**Form.** A counter on a trunk of ribs; behind the head a back of bone that stands up and leans over her with a small amber lamp; before her chin, on one axle, five number drums. Out of the counter beside her **one forearm with a hand of four steel fingers** (.34 + .32): no shoulder, no other hand. Two rods run from the back of the drawer up behind her ears, so that every time it opens it goes right through her (cogs.rs:1461). A glass gullet for coins.
**Moves.** Arm, drums, drawer (34 cm), rods, seat.
**Habits.** The hand lies beside her, palm down, and drums; turns a coin over and over; when somebody passes, it squares the coin dish. Goods in somebody's hand: drums creep up by themselves. Stared at: it goes flat under the edge of the counter. Night, shut: a strap over the wrist; the fingers go on. Quiet: it lies open, palm up. Off: a fist.
**Uses.**
* `price` 2.6, S 1.5 (`much`): she leans out over the thing, the hand turns it once without taking it, the drums run. *D: hand or eyes first; runs past and back; which drum last.*
* `naught` 2.2, S 1.0: nothing in one's hand: the hand opens beneath one's own, waits, shuts; drums to nought. *D: how long; whether it taps the counter; order of the drums.*
* `sale` 4.8, S 2.6: takes the coin out of the palm, holds it to her eye, rings it, lets it down the gullet; the drawer shoots out, her head is flung back 1.5 cm by the rods; change is counted out, coin by coin; the drawer is pushed shut. *D: eye or ring first; a coin that sounds wrong and is tried again (8 %); how the change is laid: row, pile, into the palm; drawer sticks.*
* `short` 4.2, S 2.4: not enough: counted, looked at, pushed back one by one. *D: which one she keeps longest; whether she counts twice; a finger left on the last.*
* `refuse` 3.4, S 1.2: not to them, or not at this hour: the hand lies flat over the goods and draws them back a hand's breadth. *D: slow or at once; finger raised; whether she looks away.*
* `thief` 3.2, S .3 (`at`): the hand comes down on the counter like a trap, a hand's breadth from theirs or on the thing itself; the drums ring; then one finger goes after them, to the door, and stays up when they have gone. *D: near miss or hold (.8 s, `Tugged`); 2-5 rings; how long it points.*
* `count` 8.5: the evening's cashing up, by the keeper: drawer out and held out, her head held back by it all the while; the hand counts into rolls; it is short, or it is not. *D: order, one fallen, one found, how often the drawer is jerked.*
* `empty` 1.8: the drawer comes out, and goes in. *D: how far, a coin rolls, the rods clack.*
**Kindness**: one coin too many, covered with a finger until one has shut one's hand. **Omission**: pushes the change over uncounted. **Tell**: holds on to the edge; the drawer chatters.
**In 4.4**: the hand lies there dead, palm up; the neck goes in, and it closes. **Out 5.6**: it knows where the leads are: if she trusts whoever it is, it undoes them for them; if not, it has hold of their sleeve until it goes dead (`Tugged` .2).
**NPC**: customers pay here (new `Step::Pay`, 29 §8): `price`, `sale`, sometimes `short`.

### 3.9 `niche` · answering box · 604 · on the wall, 1.1 above the step · ribs, ears, a fist
**Form.** The front of a chest let into the wall beside the door: a black arch, five ribs from each side that nearly meet before her face; above, two ears of bone like small horns; beside the plate a short arm of iron that ends in **knuckles**, on the inside, where the house is. A lamp in the arch looks out, at whoever comes.
**Moves.** Ten ribs, two ears, the knuckles, lamp, six name plates that drop.
**Habits.** The ears turn after steps, one to the street, one to the stairs. Whoever goes by is followed through the gaps. Stared at: the ribs close by a finger. Night: shut; a noise opens one rib. She knows the step of whoever lives here: ribs open before they are at the door.
**Uses.** All begin: the ribs open from below upward, lamp into one's face, she reads it (.6-1.2 s).
* `answer` 3.4, S 2.0 (`much` = how many are in): a plate drops for each, the knuckles knock inside. *D: rhythm of the knock by who it is for; order; a plate sticks.*
* `nobody` 3.8, S 2.8: knocks; both ears turn inward; waits; the ears come back. *D: how long she listens; knocks again; a plate half falls.*
* `refuse` 3.0, S 1.4: ribs shut, one after the other, she speaks through them. *D: from above or below; the last one waits; lamp stays on or off.*
* `lie` 4.0, S 2.6: she has been told to say so (new order from whoever lives there: `Order::NotIn`). The ears go inward, to where the steps are; the knuckles do not knock; the lamp goes out a moment too early; her eyes go to the door and back. **Whoever has learnt it can tell.** *D: which of the three signs is left out; how long; how she says it.*
* `friend` 2.4, S .9: no lamp in the face. *D: ribs, words, whether she asks something.*
* `night` 3.0, S 1.6: one rib, one eye. *D: which rib; which eye; how long until the voice.*
* `empty` 2.0: rings somewhere; the ribs do not open. *D: one twitches, ears, how long.*
**Kindness**: open before one has rung. **Omission**: the plate drops, no word. **Tell**: ears flat, ribs locked. **In 3.8, out 4.6**: a rod to the bolt of the door is hung in, or unhooked: the door is not hers any more. **NPC**: every visitor and postman; whoever is in comes to the door when it knocks.

### 3.10 `fortune` · fortune box · 605 · 1.03 · thumbs that are not its own
**Form.** An oxblood pulpit with a brass table; behind her head **a wheel of nine enamel plates, r .41, like the glory behind a saint**; over it a rib of bone. Two thin arms with a pad of rubber at the end: thumbs. A needle on the axle that takes a plate. A slot under her chin; a gullet for the coin. No curtains, no sign: nine small lamps, one to a plate; the ninth is black.
**Moves.** Wheel, plates 1-9, thumbs, needle, card, lamps.
**Habits.** The wheel creeps, a plate a minute; at the ninth it shudders and goes back. Somebody passes: a thumb taps the brass. Stared at: she looks at one's hands. Night: the lamps go round. Rain: nothing. Off: thumbs on the lids, for good.
**Uses.**
* `tell` 6.6, S 4.4 (`much` = plate 1-8): the coin falls; **the thumbs shut her eyes**; the wheel runs and slows; the needle lifts the plate off and presses it to her forehead; she says what is on it; a card comes out; the thumbs let go. *D: which thumb; how the wheel stops; how long the plate lies there; card askew.* Each plate has a way of its own: 1 *a journey*: the wheel goes two too far and comes back. 2 *somebody has not forgotten you*: taken off, turned round, laid on again. 3 *you will lose something*: the needle drops it and has to fetch it. 4 *a door, knock first*: three knocks with the plate on the brass. 5 *warm this winter*: all the lamps up. 6 *I see you standing where I am; no, walking past*: one thumb slips; she looks at you while she says it. 7 *you will be asked, and say yes before you have thought*: two plates at once, one pushed back. 8 *it was not your fault; it says so here*: the wheel does not run: it had stopped there already.
* `ninth` 9.0, S 7.0 (one in thirty, never for a child): it jams, shudders, goes back, goes on by itself; the lamps out; the black plate; the thumbs open her eyes. **It is the truth**: `truth_about(id)`: somebody's errand tonight that ends at them (the watch, a thief, a visitor), what they owe, who thinks worst of them, what they need and do not say; and if there is nothing: "There's nothing on it. I didn't know that they made one blank." *D: 1-3 jams; which lamp stays; how long nobody says anything.*
* `broke` 2.4, S 1.0: no coin: she looks at the slot, and at one; a thumb pushes the empty gullet an inch nearer. *D: order, how long, tap.* o
* `stuck` 3.4: the coin sticks; a thumb is sent down after it. *D: 1-3 tries; it comes up again; two come.*
* `small` 4.6, S 3.0: for children: plates 1, 4, 5 only; she shuts her eyes herself; no thumb touches her. *D: plate, lamps, card.* o
* `empty` 2.0: thumbs close over nothing.
**Kindness**: the wheel is helped on to 5 for whoever needs it. **Omission**: a card, no voice. **Tell**: only 1, 4 and 5. **In 4.4, out 5.0**: thumbs folded behind her first. **NPC**: they pay the coin, hear it, and carry it with them (mood +-.1, a memory).

### 3.11 `heap` · heap of heads · 628 · three places · nerves
**Form.** No machine was ever meant here. An iron ring on four bent legs stands over the heap, put up by somebody who could not listen to it, or who sold the current: out of it a dozen leads go down into the pile, and into every neck they can find, somebody's or not. That is why those three never run down (29 §2). The painted heads go: nine **real shells** (`Lump`, soul 0, dealt from the prop's seed, grade 0-2, `parts::look`), the rest rusted castings. No light in the eyes of anybody who is not there.
**Moves.** Three seats, eight live leads, the heap (four parts that settle 1-3 cm).
**Habits.** The leads feel about in the wind without wind. A lead in an empty neck: the lids of a shell lift, nobody, and fall. Those who are awake look up; the one on top tells the ones below what the weather is. Somebody passes: it settles; something rolls a hand's breadth. Rain: they fill; the voices gurgle. Night: three pairs of eyes, and they are all looking at the same thing.
**Uses.** `thrown` 2.6 (one more lands; the leads turn to it, and one has it: **S 2.0 it is awake now, whether it wanted or not** if the neck is whole) · `out` 4.2 (a lead holds on; the hollow closes) · `look` 4.4, S 2.0 (the nearest shell opens its lids) · `settle` 1.6. *D for each: which lead, how many reach, what rolls, who speaks.* **Kindness**: one leans so that the other has the dry place. **Omission**: does not look up. **NPC**: whoever throws one does not stay to see it; finders pull with a foot on the ring.

### 3.12 Heads in the great machines, desks
Whoever runs a station of the works sits in the same throat behind a front of ribs as in 3.9, at eye height towards the gallery, and gets `Mind` and `Manner` in the same way: fear makes its arms quick and near, despair makes the house finish. Its *limb is the station*. Desks have no head: levers, a dial, a stop. The desk of the copyist: see 4.9.

## 4. The copyist

### 4.1 What it is (DECIDED)
A **pantograph**, as sculptors have it: a feeler on the original, a tool on the copy, one beam. **Whatever touches the one on the left touches the one on the right, at the same place, at the same moment.** At first there is nobody on the right, and the second hand works in the air, on a face that is not there yet. Later the one on the left can feel on her own cheek what is being done to the other. She has to watch: "It comes out better if it can see."
Nothing is moved. The desk says "moved over" to customers. The staff know. The one in the left cradle finds out.

### 4.2 Form (sketch: 179 parts, 29,000 triangles, `try_heads_copy2.png`)
5.8 wide, 4.4 deep, 4.8 high: one bay in the works, and any room of five clear metres in a factory (the architect says which; both of today's lack a free 6 x 5). Four shin bones, a girder at 3.95, two rows of spine up the back posts and over the top, six ribs 4.1 wide behind everything, so that one looks into a chest.
* **Table**: a round plate r 1.46 at z -.45 that can turn (`table`). On it, 2.1 m apart, necks 1.30 high and turned 26 degrees to one another: left (+x) **the cradle**: throat, two temple pads on steel ribs that hold her face to the right, warm lamp over it; right **the pot**: a rust-brown vessel r .36, black to the brim, on a windpipe; in it, under the surface, the second throat (`seat1`), cold lamp over it.
* **The beam**: carriage with two equal arms (`Make::Bone`, 1.25 + 1.20, heft .15, feet at x +-1.05, y 3.72): **guide** with a brass feeler and a ball of bone r .018; **maker** with a turret of five tools (part `turret`, 72 degrees each): burner, cup, key, brush, lens. The score has one phrase, `both(place, long, ease)`, that moves the two by the same offset from the two faces.
* **Two that sew** behind the pot, **one nurse** beside the cradle (thin, no hoses, feet within .80 of what they reach): hair and wire; lids, chin, current.
* **The pane** between them at 2.16: .86 x .56, on a rod; **the thread**: four lengths of copper wire: her nape, reel, a lens under the pane (the gate), reel, the other nape; six beads that run on it.
* **The magazine** behind the pot: a windpipe with a drum of two trays (y 1.3 and 1.75: lower ones the maker cannot reach) of eyes, jaws, ears, crowns, all clean; five spools of hair on the post. The eyes lie looking up. When she speaks, those that have current turn to her.

### 4.3 The second head comes in pieces that are its own
`droid::form::kit_of(head: &Limb, cast) -> HeadKit` (C, tailor thread, about 60 ms, ordered at t 0): the copy's real head built twice, at grade 1 (`shell::open`: black inside, cogs, eyeballs, hoses: that is the frame) and at the grade it is going to have, every quad with a piece number in `COLOR.a`: 0 frame, 1-2 eyes, 3 back, 4 crown, 5-6 cheeks, 7 jaw, 8 face plate with its picture, 9-22 hair in bunches from the nape up. By place in the head (thirteenths: crown y > 10, jaw y < 3.3, back z > 2, cheeks by the sign of x); hair by a mark where `wig::build` (form.rs) and `lay` (fem.rs) begin, a lock's number to each. The pieces are the `things` 0..22 of the score, their home `seat1`. The bridge draws the kit as one mesh with 24 matrices from `Frame.things`; at the end all are in place, and the doll that takes over is the same mesh. The swap cannot be seen. In `mill`, `doll.rs` cuts its dolls the same way.
Growing out of the pot needs no trick: the frame rises through an opaque surface. Hair grows by drawing a bunch from its root along the spool's wire (`Rests.grow` on one axis is enough). The face is painted by a mask over the 52 x 52 picture: ground, cheeks, lids, brows, mouth last.
Other classes: Basic and Labour: beat 4 is a tube or two lamps slid in from behind, beat 7 is paint through stencils, stripes, the number; Fembot as Nandroid; Service: lens, aerials. A `kind` of 0-4 in the job.

### 4.4 `true`: 162 s (118-180), beat by beat
| s | what | hands, tools | dice | her, and the cues |
|---|---|---|---|---|
| 0-10 | **Seated.** She comes out of a cup or out of hands into the cradle (`in`). The pads close and turn her face to the pot. The surface is quite still. | fingers, pads, nurse lifts the chin | how she comes; pads twice; the nurse straightens a lock | asks what it is for. "Look over there." |
| 10-27 | **Traced.** The ball goes over her: brow, cheek, the crack in the cheek, nose, lip, ear, each lock, 11-16 places; over the pot the burner makes the same movements in the air, unlit, exact. | `both`; guide `Stalk`, a stop at each | order; two places twice; how long at the lips; it finds a scar and goes along it | she flinches (fear): the tool over there jumps as well. `Dread` .1 |
| 27-39 | **Lit through.** A lamp is swung behind her skull: her frame shows through the shell (`wash` above 1). The nurse touches nine contacts; at each something in her face moves by itself, and the magazine clicks a tray on. | nurse, rod; maker's lens | order of nine; one answers in the wrong place and is written down so; how strong by `cruel` | `Hurt` .05-.2 each. She learns that her left eye is contact four. |
| 39-53 | **Drawn.** The surface bulges and breaks: crown, sockets, teeth of the jaw, black and dripping, rise out of it with the throat, 46 cm in 9 s, looking at her. The pot sinks away. | `seat1` `Oil`, pot; both hands wait, open | stops 1-2 times; a skin tears; it leans and is set straight | she sees her own bones from in front. `Fx::Oil`, `Say` |
| 53-65 | **Eyes.** The drum offers pairs; the cup holds each beside hers. The third, or the seventh. They are pressed home; they look down; then the wire is on, and they snap to where she is looking. **From here on they look where she looks** (gaze and lids of the copy = hers). | maker, cup, drum | how many pairs; one eye goes in first and looks alone for 1-3 s; a wrong colour kept (3 %) | she looks away: so does it. She shuts them. She tries that twice. |
| 65-81 | **Plates.** Back, crown, cheeks, jaw; the ball lies on hers while each is laid on; bolts, porcelain in steam. | `both`; cup, key; `undoes` backwards | order; one does not fit, is ground (sparks, 1.2 s), tried again (25 %); bolts dropped | she feels the cold place where the ball is. `Deed::Fit(i)` |
| 81-91 | **Thursday.** A card is held before her: a word. She says it; under the plate a reed answers, wrong; a screw; again; the third time it is her voice, out of there, with no face on it. | sewing arm at the reed; nurse holds the card | which word (seven); 2-4 tries; which half was wrong | she says it more softly each time. So does it. |
| 91-107 | **Hair**, bunch by bunch, 12-14, quicker and quicker, combed once. | both sewing arms, spools run | side; one pulled out again; the comb catches | the ball goes along her own parting meanwhile |
| 107-117 | **Painted.** Ground, cheeks, lids, brows. The mouth last: it gets the one she has now. | brush on it, ball on hers | order; a hair of the brush left in; paints round a crack, or paints the crack | if she is weeping, that is the mouth it gets. She may see to it that it is another |
| 117-139 | **The thread.** 4.5 | nurse hooks it into her nape; reels; both arms fold up and are still | 4.5 | `Deed::Begin`, `Bead(k)` |
| 139-151 | **The moment.** 4.6 | nobody | 4.6 | `Deed::Copy` at 143.5 |
| 151-162 | **After.** The pads open. For some seconds nobody comes. Then a lever, or a cup, or hands. | pads, fingers of one, then of the other | which first; how long nobody comes (2-9) | 4.10 |
What works while something else is being looked at: spools thread, the drum turns, the reels wind, the pen at the desk writes (`habit` never stops). `cruel` stretches the traced lips, the current, the choosing of the eyes, the wait before 143.5.

### 4.5 The thread: which memories, and what one sees of them
**Beads.** `Society::beads(id) -> [Bead; 11]`: of her real `memory` the nine most `vivid`, the one with the highest `feel` whatever its age, and the last one: this cradle, that pot, the hair, the mouth: she remembers watching it being made. In the order of time. `Bead { act, when, face: Id, text /*tell_as, at most 60 letters*/, feel, cut }`, kept with the job.
**On the wire** each is a bead: amber if `feel` > .2, cold if < -.2, dull between, its size by how vivid. It leaves her nape, runs up to the reel (.7 s), stops in the gate (1.0-2.6 s), and goes down into the other.
**On the pane**, while it is in the gate, in green lines on black: the face of whoever it is about, 52 x 52, painted by the painter of all faces (`face_look` in body/build.rs:1466 made `pub`) with the look they had by `feel`; the date; her sentence. The pane is glass: she reads it from behind, mirrored, and so do you if you stand behind her.
**In the mouths.** Beads 1-3: her lips move with the sentence, no sound. 4-6: she says it, and the mouth over there moves. 7-9: she begins and *it* finishes, with the voice from beat 6. 10: they say it together. 11: it begins, and she finishes: "and they painted the mouth last". (`speak_from(copy, ..)`; it is switched off still: the rule that the dark have no words has this one exception.)
**From the first bead on there is somebody** (DECIDED): at `Begin` the core makes the person, dark, with nothing in it; each `Bead(k)` gives it all memories up to that date. Before that it is a thing, and may be thrown away.
*D: which two beads go too fast to be read; one goes back and comes again; the wire slackens and sings; how long each stays, by `cruel` and by `feel`: the staff who like it stop the reel at the coldest.*

### 4.6 The moment (12 s)
139.0 the wire falls slack. **Everything stops**: reels, drum, pump, spools; it is the only moment of its life at which this machine stands still by itself, and one hears the hall. 139-143.5 nothing. The eyes over there, which have done what hers did for eighty seconds, stop doing it: hers move, and they do not. She sees that first. 143.5 `Copy`: they open. It looks at the ball of bone, which is nearest. Then across. It was sitting *there*, a moment ago, watching this face being painted. Its look goes to the pads at her temples, to feel for its own. .8-2.4 s. She sees it understand, and knows how that feels, to the last thing.
Then, by class (weighed, never cued): Nandroid "I was over there." / "I still am." · Basic "MY POSITION HAS CHANGED." / "No. It has not." · Fembot "That's my face." / "Look at it. You haven't got the crack." · Labour "Hm." / "Hm." and, after a while, both: "Which." · Service "There's two of me! Oh. There's two of me." / "There's one of me. And you."
**In step.** For the next minute both blink by the same dice (the copy takes her seed) and say the same thing at the same moment whenever both would speak within 1.2 s; they stop; they begin again, together. *The first difference between them is which one keeps quiet.* From then on the dice are their own.
*D: how long nothing happens (3-6 s); what it looks at before it looks at her; who speaks; how many times together (1-3); who gives way: the more agreeable, and if they are equal, they are equal.*

### 4.7 What can be asked for
| id | on the form | secs | what is different |
|---|---|---|---|
| `true` | A true copy | 162 | nobody tells it. As she *is*, or as she *was* (a switch: with or without the crack; without costs more and is what they all take, and then she sees that the other is the better one) |
| `gentle` | Without the pain | 172 | at every bead below -.35 (at most 5) the nurse puts shears to the wire in the gate, cuts it out, knots the ends; it drops into a dish before her and goes on glowing. The copy wakes and is glad. It asks her what is the matter. She keeps hers; the dish is tipped down the drain |
| `knows` | One that knows what it is | 168 | before the first bead a blank one is woven in: *You are the second. That is the first.* A 2 is stamped into the nape. It opens its eyes and greets her by name. It is calm, and `govern` .95. It makes her wish it were not |
| `other` | Into another head | 126 | no pot: an empty head of another model from the magazine (or one that was brought). The feeler goes over her, and the tool finds nothing where her lip is; it draws its line beside the mouth. Wakes in a face that it looks for with its eyes; asks for a mirror; the drum has one |
| `voice` | The voice, for a machine | 58 | beats 0, 2, 6, and nine sentences of hers (real ones, out of `words` and what she says at work). No face: a reed box with a grille, the size of a fist, an item. Not somebody: it says nothing that she did not say here. It is what calls "Mind your hands" in the press hall, and the floors in the lift. She hears herself for ever |
| `part` | Unfinished | 48-120 | a lever with four notches: frame (grade 1), plates (2), hair (3), paint (4): stops there and wakes it. Cheap. Memory as far as was paid for, oldest first: it does not know what year it is |
| `moved` | Moved into a new head | 178 | what customers ask for: "the same one, in a new head". `true`, as she was; the copy is turned to the customer, and **when it says their name, the old one is switched off** behind their back, unasked, and goes down the chute: 9 s. She has 11 s in which she knows it. She may say something |

### 4.8 What goes wrong, and how either is hurt
| | odds | seen | leaves |
|---|---|---|---|
| she flinches while traced | .05 + .25 fear | the burner jumps over there | the copy has a scar that she has not |
| the frame tears in the pot | 6 % | half a face slides back in; the pot is stirred; again (+11 s) | the first half lies in the bin, nobody |
| a wrong contact | 10 % | it shuts an eye when it means to smile | for good, or until `mend` |
| the wire breaks | 5 % (25 % if somebody touches it) | both cry out; a bead rolls on the floor; knotted | that memory is gone in **both** (`Wipe`); each asks the other what it was |
| two beads in the wrong order | 7 % | | it remembers being sorry before it had done it |
| it wakes too soon | 4 % | eyes open in beat 7, bald, and it watches its hair being put on; cannot speak until the paint is dry | dread +.25 |
| current too strong | by `cruel` | her light goes out for 2 s; `power` 2 | `Hurt` .4; the copy begins with that |
| a face half painted when the works fail | E-stop | | `part` |
**Stopped** at any second it stands still and sags: arms 4 cm, the wire slack, her pads shut, she is awake. Started again it goes on. Before `Begin`: a blank (a `Lump` without a soul, grade by what is on it). After: somebody, dark, with as much memory as had gone over; any android works can finish it (`part` -> `true`), or wake it as it is. **Robbed**: the original comes out by `out` (the pads first); the copy lifts out of its collar as soon as the hair is on.

### 4.9 Who is asked
The form at the desk has five lines: *Whose is it. What is wanted. As it is, as it was. Paid. Has it been told* (yes / no / not required). The owner is asked, or whoever has the say; a free one signs for itself, and may choose. She is not asked. If anybody asks her all the same she answers out of what she is (weights: dread, trust, need of company, what she loves, whether she has been told): *yes, then there would be somebody; no; what will it be told; which of us goes home; give it the good ones; make it not remember this.* `gentle` and `knows` can be asked for by her, and count if whoever is at the desk listens.
**The player**: brings a head, or points at one of theirs; form; lever. Has their hands free for the 160 seconds: may talk with her (she answers in short, between beats), open a pad (she may look away: +15 % flinching, and it is the kindest thing one can do), touch the wire, stop it, take either out. At the end both look at you. There is no menu: **whichever you pick up first is the answer**, and both remember it.
**A customer** (new `Aim::Copy`; per night in a town .03 for an owner whose android is worn and dear: `moved`; .02 for a library or shop whose clerk is good: `true`, `knows`; .01 rich houses: `voice`): stands at the desk, looks at the pane while it is about them, looks at the floor for the hair, looks at the new one and says its name. One in five asks "And the old one?" One in twenty takes both home.
**Staff who enjoy it** (`relish` > .6; one at the lever): lets her choose the eyes and then takes the others; holds the reel at the coldest bead and plays it two or three times; tells her what `moved` means at the painting of the mouth, and has that mouth painted. And **the turn** (their own idea, 14 s, after 151): lights out, the table goes round once and a half or twice, lights on; the tickets 1 and 2 are hung up as they please. Nobody can say any more which is which, but the two; and they are believed as anybody is who was made. The simulation knows; the papers may be wrong (`swapped: bool` on both `Past`s).
**The one who cannot bear it**: stands so that she cannot see the pot; lets the wire run fast; asks her, and writes it down.
Cruelty stops at the lever: nothing here is done by hand to her face.

### 4.10 Afterwards
* **How they look at each other.** First minute 7 of 10 looks, first hour 3 of 10; then by temper: the warm ones cannot leave it, the anxious cannot bear it, and each notices when the other has looked away. Side by side on a shelf they do not ask each other anything: there is nothing to ask. New `Cog::Twin` (six lines a class): "You begin." "I was going to say that." "Do you still think about the cup?" "Don't. I know." In the tie: like +.2 + .4 warm, fear .15 + .3 anxious, `kin: Sibling`.
* **Names.** The same, with /2 behind the number; "the second one". It may take another (journal, `want`); then it wants to be called by it, and she is relieved, or she is not.
* **Papers.** The copy belongs to whoever paid; hers do not change; a free one's copy is nobody's until somebody signs, and may be taken. Two of one number: the watch asks (`alike`, whose.rs:158).
* **Work.** The post is hers, the pull is in both: next morning both stand at the desk in the library. The house keeps the one with the better head, which is the new one; the other is "spare", and spare ones come here. That is where a good many on the line are from.
* **Love.** The copy has all her ties; nobody has one to it. It says good morning to people who say good morning to her. Told, they give it half of what they had for her (`known` .5, `like` x.6) and stand off by .15; children ask which is theirs; whoever loved her either will not look at it or will not look at her.
* **Memory.** `Deed::Copied` (-.2, .7) on both, `Change::Copied` in `past`, news at 0.45: a town that has seen it does not take its android to be moved for a while.
Person made by `Society::double(of, option, beads)` as 25 §8 says: ids inside mapped, journal and vows left out, `made` dice of its own.

### 4.11 What the simulation sends and saves
Job `{station "copyist", option, seed, t, who[0] = original, who[1] = copy once there is one, by, hands, beads, kind, switches: crack, swapped}`; cues it must run: `Begin, Bead(k), Cut(k), Fit(i), Hurt, Copy, Quiet (moved), Stamp`. Unseen it runs by the same cues. For the pane: `beads` in the snapshot, once. For the picture: `lie` of both from `seat0/seat1`; copy hidden until all pieces are home and drawn as the kit; gaze and lids of the copy = the original's from 60 to 139.
Sounds: `arm.mill.copy.` feel pot tear eye plate bolt reed comb brush bead knot; loops `.wire` (a note that rises with each bead) and `.stir`. At 139 every loop stops within .3 s; that silence is the loudest thing in the works: bed and hall down to a third. Light: her lamp warm, the other cold; with each bead the cold one loses an eleventh and a warm one beside it gains it: at 143.5 both faces are in the same light. No flicker in this bay.

## 5. The table
`in out torn dark wake mend wiped` have all of them; `by` always. m = `much`, a = `at`.
| no. | make | options and events | states the picture must have |
|---|---|---|---|
| 596 | rack | read chosen(a) passed price(m) sold look | six minds, prices, who was taken when |
| 597 | frame | wake(m letters) again test study | three minds, count of `again` |
| 598 | terminal | sum way(m) staff(m) find none print file empty | house at work (file) |
| 599 | lamp | lit out pull after(m) keys(a) warn thief | lit, dusk, fog |
| 600 | post | way(a) hour(m) map lost twice always empty | rain |
| 601 | signal | stop(a) go(a) hold(a) slow hit pull empty | `cross`, blade broken until |
| 602 | bell | look close tap dust guest witness(a) wind empty | wound until |
| 603 | till | price(m) naught sale(m) short(m) refuse thief(a) count empty | shop shut |
| 604 | niche | answer(m) nobody refuse lie friend night empty | who is in, told to lie |
| 605 | fortune | tell(m 1-8) ninth broke stuck small empty | - |
| 628 | heap | thrown look settle | three minds, seed of the shells |
| - | copyist | true gentle knows other voice part(m) moved, and `turn` | 4.11 |

## 6. If time runs short
1. Throat with `in out dark wake`, `Manner`, `socket()`, `Doing`/`asks`. Without it nothing here lives; with it all eleven are already alive.
2. **Copyist** `true` with beats 0, 1, drawn, plates, hair, thread, moment; then `moved`, `knows`, `part` (each some thirty lines on top); then `gentle`, `other`, `voice`, the turn. May fall away: lit through, the reed screws, mirrored text, grinding.
3. Till (`price sale thief`), lamp (`lit out after`, bowing), rack (`read chosen passed`, one taken): what the player meets daily.
4. Signal, niche, frame `wake`. 5. Terminal, post. 6. Fortune, bell. 7. Heap.
Falls away first anywhere: `mend`, `wiped` in the rig, `stuck`, `keys`, `guest`, `count`, `hit`'s second half, variants 1.
**Doubts.** (a) `kit_of` for five classes: if it takes more than a day, only frame, plate-with-face and hair as three pieces, the rest from the crate's own castings. (b) Lids and mouths pushed from outside have no way in today (`Mask`). (c) Faces of remembered people on the pane cost one 52 x 52 painting each: cheap, but a second small picture per station has to be fed. (d) Seventy solves a frame in a yard with 32 racks: beyond 12 m the reader must sleep. (e) The bell without clear glass looks like a birdcage. That may be better.
