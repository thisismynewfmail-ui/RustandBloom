# 32 · The station book, version B: the work

By a master of three trades: steel mill, slaughterhouse, tax office. Everything here works, has been done ten thousand times, and is written down in triplicate. (DECIDED) = the frame left it open; (P) = a pastime.
TRIED: all 28 were blocked out in a scratch copy of the crate and looked at with real androids in them. Pictures: scratchpad/mill/try_b_silhouettes.png, try_b_silhouettes2.png, try_b_heads.png; code to start from: scratchpad/try_b/bloom_mill/src/station/b.rs, b2.rs (600 to 16,000 triangles each). The measures below come from there, corrected.

## A. The house: true for all, not repeated
1. AXES as in the crate; +x is the LEFT of whoever stands before it. Work comes in at +x and leaves at -x (DECIDED: rigs cannot be mirrored). Places are (x y z), metres.
2. DOCK (DECIDED, after `hanger.rs`, `undoer.rs`): the rail lies at y 5.05, z -.75 in galleries and bays, so one walks under the soles of those who hang. A bay for whole bodies has a *dropper*: 1.4 m of rail on two rams, 1.77 m down in 2.2 s (Oil, the last of it Notch 2), up in 1.6. Then, *hung*: seat y 1.42, neck 1.86, face 2.10, wrists (+-.38 2.16 -.81), ankles (+-.16 .84 -.65). *Handed*: the station takes them out, the hanger waits above, empty.
3. WAYS OUT (`Pass`, `Out`): 0 the Line, 1 cup chain and 2 parts belt along the back wall, 3 the mouth (flaps 1.2x1.2 in the floor under the dock, down to `hopper`), 4 up to the Store, 5 the desk, 6 the floor, on foot.
4. THE DOCKET (DECIDED, the spine of this version): a zinc plate on every hanger, cup, peg and cube: lot, kilos, a yellow route letter, 28 squares. Each station ends by clipping its own: `clip`, a hard double click that the whole house knows. The house obeys the zinc and never the face, so it can be read, painted over, swapped. A apart with care, B apart fast, C cube, D fire, H head wanted, S staff, K kept for an owner, X loads.
5. QUOTA: a board of flaps over the shaft, DUE and DONE in kilos a shift (13 min 20 s). Behind: haste h 0..1. `Hands`: tempo .75+.6h, worn .2+.3h, cruel = relish x (1-h). (P) only when ahead. Seconds below: h .5.
6. TEMPER shows in the hands. *Exact*: Oil, never looks twice; low, it repeats the last check. *Fond*: Stalk, stops a hand's breadth off for .6-2 s, light to the face; high, slower. *Sour*: Line, starts .5 s late, lets go 14 cm too soon. *Soft*: trembles (.005, 7 Hz), opens and shuts once before it takes hold, eye away at the deed. *Keen*: Snap, Hit, overshoots, does a thing twice. By-names belong to the post; whoever fills it has a name and a past of their own, another in every yard.
7. WHO IS IN IT sees the bay before, hears the one behind, counts the clips. FIGHTS (>.6): a hand leaves the work and holds (`seize`), +15 %; fond slows, exact adds a strap. PLEADS: at `Ask` all stops until they have said it (1-3 s x cruel), then goes on. SILENT 8 s: fond wakes them (lamp, tap, cold water), sour is a fifth quicker.
8. SIZES: *giant* (over 2 m, to 3.06 m, 980 kg): two trolleys and a yoke, heels dragging in a groove worn into every deck; chains, no cuffs. *Small* without legs, *trunk*: a flat-iron basket on the hook, seat 1.42. *Head*: cup.
9. STOPPED: rate 0 in .4 s, wheels run down in their own time, rams sink 4 cm and hiss, lamps half; they hang there and can talk. After 20 s one `bell`, and the nearest of the staff comes to look.
10. PLAYER anywhere: choose, start, stop, read or repaint a docket, free somebody (4 s a cuff by hand; all at once with the key off the desk), throw 3 kg into a gear = WRONG. NPC at the desk: weights from relish, haste, tie, order; not the same twice running.
11. DICE: approach, slip, stuck bolt, setting down are thrown in `phrases.rs` and not counted. DICE names what a station throws besides, for each of its options.
12. COST, measured: a large arm 57 parts and 4,600 triangles, a small one 30 / 3,000, 2 m of hose 27 / 1,800. Chains under r .10 are not seen at 13 m; nor is anything without a light behind or inside it.
13. SOUND: `arm.mill.X`, loops `arm.on.mill.X`. Whole-body bays all use sink (hold 70>55 1.8 s, thump 60), cuff (5 ticks, clunk), vent (tear 4200>900 .8 s), clip (two snaps 40 ms apart, bar 2100), besides tap clamp slip bolt strain tear drop; the house has bell (bar 640 1.4 s), tube (tear 300>1600, thud), hooter (hold 92+138 3 s). Below stand only a station's own.
14. DEEDS: never `Peel`. Wanted (DECIDED): `Loose(part, thing)`, drawn apart but still theirs; a negative share undoes (`Drain(-.5)` fills).
15. BEATS: second, who>where, deed; WL WR wrists, SL SR shoulders, HL HR hips, AL AR ankles, N, H, F, C. Every one ends with clip and Pass. Lines: under 130 letters, never the word "machine".

## B. The stations

### 1 `weigh` · the Scales
Street, Intake; 5.6x3.0x5.4; anybody, on foot or set down, and loads, to 1,200 kg; out 6 to `strip`, sheets 5; 10-38 s.
SEEN A balance as high as the hall, a pan at either end, somebody standing on one of them.
BODY Black iron column 4.2 high, a bone spine up its back; brass beam 4.6 long on a knife-edge at y 4.35; tread pans 1.35x1.25 on four straight cables each; enamel dial r .55, its needle hung from the beam; a brass poise like a loaf that crawls on a worm. At the foot the ticket press, iron 1.1x.8x1.6: seven digit wheels, a pot of molten type under a ribbed gullet, a platen on a toggle, three rolls of paper. Amber lamp over the dial.
MOVES beam RZ 7, pans Y .24, poise X, wheels RX, platen Y .12, flap RX. ARM Clinic Stamp 1.1+1.0, foot (.9 0 1.2).
RUNS the born Keeper; in the press a head that reads out, exact, thirty years a cashier. Low, it says kilos more quietly than names.
HABITS weighs the empty pan, finds 40 g; cracks the skin on the pot; shivers when the Line passes below; runs the wheels back; you near: your side dips, and a slip with your kilos drops out.
**sell** 24: 1 poise out, Notch 7, till the beam floats; 7 wheels; 8 number cast (Slag); 9 platen x3: white to the bringer, yellow to the docket, pink up the tube; 13 Ask "Sign here, please."; 16 stamp>nape, the slug still warm: Stamp; 18 slug back into the pot: the number is nowhere now but on them; 20 coins, Serve 0. **trade** 38: the new one stands on the other pan; up and down, face to face, till it settles; the new one is handed the apron. **leave** 12: no papers. **keep** 18: K, the slug on a nail. **back** 26: sheet, nail, hanger called up: "Is this the one?"
DICE 3-5 swings; the bringer looks, turns away, wants the apron, is gone before the stamp; a sheet sticks; number cast twice; poise overshoots. WRONG poise jams: the Keeper guesses, low.
IN IT free, nearly sure it is a repair, until the stamp. Fights: steps off; the poise walks home and begins again. Pleads to the bringer: the platen waits for the answer. Giant: pan on the deck.
PLAYER sells, redeems, leans on a pan; steals a slug, and a K is anybody's. NPC owners all day: want, haste, shame.
SOUND poise (worm, 9 ticks/s), platen (thump 80, clack), coins; loop simmer.
IMAGE The one on the pan watches the pen.

### 2 `tally` · the Counting-house
Street, office; 6.4x3.4x5.6; paper by tube, voices by wire, nobody but the Clerk; out: letters, new letters on dockets; 3-45 s.
SEEN A lit wall of number wheels, and a head on a long neck going along it.
BODY Twelve posts of seven enamel drums r .185 (a bone each, or one a post if parts are short); five brass speaking-tubes like windpipes through the ceiling; two bone spines as buttresses; a hide-topped desk; along it a brass rail at y 1.0 on which the Clerk's neck travels: Spine 1.6, a head at its end (its tool points up: turn the seat over). Two rubber stamps on hooks: REFUSED, worn to the wood; GRANTED, its paper still on. A knotted rope: the hooter. Warm light out of the wall.
MOVES drums RX in waves, neck X 5.6, stamps, slips. RUNS the Chief Clerk, exact, vain of never having been wrong. High, the carries ripple faster; low, it adds one post again and again.
HABITS recounts yesterday; reads a slip with its lips moving; blows dust off a drum; winds the shift clock; you near: it slides along till it is opposite, asks your name, writes it down and gives you a number, in case.
**find** 12: a name or a lot; drums run; a card falls: where, in what state, which bay next, what price. **close** 20: kilos in against kilos out; what is missing is looked for, and if it is not found it is *made up*: the next A on the Line becomes a B. **quota** 8: DUE up or down. **appeal** 45, form 9 in triplicate: they are heard by tube from where they hang, every word typed; 34 a stamp is lifted, goes to one pad, stops, goes to the other. GRANTED (4-35 %: years served, who speaks for them, money in the tray) is K for two days. **hooter** 10. **stop** 3: one floor stands still.
DICE which posts carry; a slip has to be read twice; the wire crackles and a word is lost; how long the stamp hangs; it asks them to spell it. WRONG a slip in the wheels: every figure is one too high till somebody looks.
IN IT only a voice, asked to speak slowly. Fights: noted. Silent: "Nothing to add." PLAYER finds a lost favourite here; appeals; forges a slip; sets the pace of the whole house. NPC the Keeper, morning and night.
SOUND carry (12 bars, 1,800 falling, .4 s), stampdown; loop drums (ticks, uneven).
IMAGE The paper being torn off the stamp that says GRANTED.

### 3 `strip` · Lost Property
-7; 6.8x5.0x5.6; whoever still has something on or with them; out 6 to `hang`, things 4; 16-46 s.
SEEN Sixty pigeon-holes with other people's things in them, and three thin arms over somebody who holds their hands out.
BODY Green enamel rack 6.6x4.9, 10x6 holes, filled by `much`; half a ring of black iron r 1.5 at y 2.9, like the curtain rail of a sickbed, on bone brackets; a steel plate that lifts .6 and turns; two wrist rests (+-.55 1.15 -.85), the padding worn through; a counter with a small scale; three wires from it up through the ceiling, with brass baskets (a draper's cash railway). A cream lamp, the only honest one on the floor.
MOVES plate Y, RY; baskets 6 m/s. ARMS Insect 1.1+1.05 on the rail: Tongs (-1.45 2.9 -.3), Shears (0 2.9 .8), Claw 3 (1.45 2.9 -.3).
RUNS the Storekeeper, an android at the counter, fond: calls the list aloud, item and price.
HABITS folds the same apron; holds a hat to the light and puts it back; snips air; turns whatever lies upside down; you near: takes your sleeve between two fingers and names a figure.
**list** 46: hat, bag, papers, coat, apron, shoes (plate up), spectacles last; each is held up, named, weighed, sent: Strip 1/7. **sack** 16: shears up the back seams, all in one: Strip 1. **search** 30: hands opened finger by finger, hems felt, seams tapped; finds what the list misses. **keep** 34 (P): they may keep one thing and must say which; it is written on the docket, and is what the next bay takes first. **return** 14: sheet shown, sack comes down.
DICE order; what is hidden and where; a letter is read aloud or not; a basket sticks half way up; a button rolls to the drain. WRONG a wire jumps its wheel: it rains belongings, and everybody waiting picks up what they can.
IN IT Fights: one thing (dice) is not let go: tongs pull thrice, then the claw lifts finger after finger. Pleads for the letter: then it is read. Giant: lantern, hard hat. Small: its brush, its flag.
PLAYER takes things off the wire, puts something into a pocket after the search. NPC staff wear what they liked.
SOUND snip, zing (wire, 900>2400 .7 s), drawer; loop wires.
IMAGE A folded apron and a pair of spectacles going up into the light, very fast.

### 4 `hang` · the Cloakroom
-7; 6.8x5.2x5.8; whole, trunk, small, to 980 kg; out 0; 14-34 s.
SEEN A wheel as high as the room with empty frames on it like coats of ribs, turning a little, stopping.
BODY Two A-legs of rusted plate, a bone spine for a buttress. Wheel r 1.9, axle (0 3.7 .85), two black rims, bone spokes, five hangers that stay upright on their pins (r 2.35 was tried and hits the floor). It meets whoever stands on the plate (1.61 .1 .85) at -32 deg, takes them over the top, and sets the hanger on the rail on the other side at +45. Ratchet and steam cylinder; a measuring rod with a brass slide. Amber lamp behind the wheel.
MOVES wheel RZ, hangers minus that, ribs, rod Y. ARM valet Clinic Tongs 1.2+1.1, foot (2.9 .1 -.2).
RUNS the Attendant, an android in somebody's striped waistcoat: exact manners, fond beneath. "Arms back, please."
HABITS swings an empty frame and oils it where it squeaks; opens and shuts its ribs; counts frames; brushes a hook; you near: the next frame stops behind your shoulders and opens.
**upright** 20: 0 frame swings in behind; 1.5 rod down on the head; 3 ribs close: hips, waist, chest (cuff x3); 6 valet leads WL, WR; 9 ankles; 11 up till only the toes touch, and there it waits 1-3 s x cruel; 13 over the top, the whole shaft under them for the first time; 18 rail, docket, Pass 0. **yoke** 30, giants: two frames, chain under the arms, the wheel groans. **basket** 14. **pair** 34 (P): two who know each other hung face to face; at the points they part. **down** 16: the same backwards, onto their feet.
DICE order of cuffs; a frame one rib too narrow (two clicks more); how long the toes touch; which way they are turned on top, to the shaft or the wall. WRONG the pawl slips a tooth: all five drop 20 cm.
IN IT Being helped into one's coat by somebody polite. Fights: the rod between the shoulder-blades, ankles first. Pleads: "I only do the coats."
PLAYER sends the wheel backwards; hangs an empty frame with a docket on it, and the count is right. NPC the Attendant always; never `pair` in haste.
SOUND pawl, squeak (420>610), hiss; loop wheel.
IMAGE The heels leave the plate; then, for a while, nothing; then the toes.

### 5 `sorter` · the Assessor
-7, two bays; 12x5.4x5.8; everybody, hung; parts on a tray; out 0 by one of five sidings; 10-60 s.
SEEN A green wall of lit numbers wide as a house front; before it an iron hoop round somebody hanging; five signal arms.
BODY Hoop of sixteen dark plates, 1.55x1.30, round the dock on four steel screws r .13 that turn as it climbs; in it eight bone talons, which close to a finger's breadth, three hammers on tendons, an eye that runs round. The wall: green enamel 7.4x4.2, six brass windows with amber numbers, over each a bone spine like an organ pipe; a bell. On the right a post with five signal arms over the points where the rail parts.
MOVES hoop Y .5-2.4, screws, talons, hammers RX, eye RY, arms RZ 62. ARM Insect Stamp 1.3+1.25, foot (1.9 .1 .2).
RUNS the Assessor, a head behind the middle window, forty years in rates: exact, proud, not to be bribed. It goes by ear, and so can be fooled.
HABITS strikes its hoop to hear that it is in tune; adds up again; lets one signal fall and rise; runs the hoop up empty; you near: one tap in the air, then what it would give for your coat.
**assess** 34: 1 hoop to the feet; 3-19 it climbs, two taps a part, a number and a word each: "Arm, left. Three."; 20 talons once round the chest; 22 the sum: "As a whole, eleven. In pieces, two hundred and six."; 25 letter>C; 28 an arm falls; 30 points, Serve route. **glance** 12: taps skipped, one part in six graded wrong. **thorough** 60: finds hidden mends and what is in hollow places. **wanted** 26: the Store has asked for one arm of this make; it is marked, the rest goes back on the Line. **again** 34: a second opinion, for money. **tray** 10.
DICE from feet or head; where it doubts and taps twice; order of windows; a hammer cracks shell (it reports itself and is docked); it hangs between two letters. WRONG a screw sticks: the hoop tilts.
IN IT They hear what they are worth. Perfect all over: the bell, everybody looks round, letter A; it is the worst luck there is. A rag in a cracked shin rings a grade better. Fights: talons stay shut.
PLAYER bribes nobody, but stuffs rags, swaps zincs, pays for `again`. NPC haste: glance.
SOUND ring3, ring1 (tap on good and on bad shell: bar 1200 / plank 300), semaphore; loop screws.
IMAGE "As a whole, eleven. In pieces, two hundred and six."
### 6 `header` · the Barber
-14; 5.0x4.6x5.8; hung, route H, and whatever `fast` has left; out head 1, trunk 0 or 3; 9-30 s.
SEEN A steel ring at the height of a throat, and over it five bone fingers, waiting.
BODY Two half rings r .46, geared outside, four brass keys each pointing in, hinged behind the neck (0 1.90 -.13), 70 deg open. Two rusted posts ribbed inwards; motor, pinion. Crown: Spine 3.1 from (0 5.6 -1.6), so that it comes down before the face, not behind it; Claw 5 .36. At the back the cup chain, two in it already, looking. A mirror of steel on a brass stalk. Cold lamp behind the neck.
MOVES halves RY, gear, keys Z, mirror. ARM crown. RUNS the Barber, a head beside the mirror, fond, talks all day: weather, the neck before, is this your natural colour.
HABITS turns the ring a third and listens; combs a lock that hangs on a nail; fingers practise on a bottle; blows dust off the keys; you near: tilts the mirror till you see your own neck in it.
`unscrew` 28: 0 ring shuts; 2 "Chin up."; 3 fingers settle round the skull one after another; 5 eight bolts in pairs, the ring a quarter on between; 18 a quarter turn left, the seal sighs; 20 6 cm up, cables come out of their holes one by one; 22 Off Torso; 23-27 it turns them round and shows them the back: theirs, hanging there, the hands still busy; 28 cup. `wire` 9: a loop of steel, one pull, a grade lost. `tugs` 14 (P): no keys. `rejoin` 24: head onto trunk, Fit. `trim` 8, lone heads: neck cut square, corked.
DICE which bolt first; a cable that holds and stretches; what it talks about; how long it shows the back; the hands find the ring, or the hair, or nothing. WRONG a bolt shears: saw, and an apology.
IN IT The hands go on for 4-9 s after the head has left. Without a chest the voice comes out thin. Fights: bites at nothing; the fingers close one notch. Silent: "Quiet one." Giant: neck too thick, sent to `jaws` crack. Small: head lifts off its stalk like a lamp.
PLAYER brings a trunk and a head and asks for `rejoin`; stops it before 22: all goes back. NPC staff have themselves trimmed on Mondays.
SOUND keyturn (ratchet 14 Hz), seal (tear 700>200 .5 s), comb; loop ringgear.
IMAGE "And how is that at the back?"

### 7 `undoer` · the careful bay
-14; 6.6x4.6x5.4; handed, route A; out limbs, trunk 2, head 1; 26-80 s. The lead's build stands (spine, ring, two tables, five arms, 283 parts); this adds to it.
SEEN Somebody held up in the light like the drawing of themselves, every part a hand's breadth from the next.
BODY to add: eight thin telescopes of steel out of the spine, a cup on each; a frame with the drawing on it (enamel 1.2x.9, black lines); a felt-lined tray with forty numbered holes for bolts; white light, the only clean place in the house. Giger: the ribs bent to the ring. Mill: fitter's bench.
MOVES telescopes Z .45, tray X, besides the lead's. RUNS the Fitter, an android with a loupe: exact, in love with good work. Speaks to the parts, "Look at you", never to whose they are.
HABITS wipes a clean key; compares its own hand with the drawing; counts bolts, one is missing, finds it; two arms hand a screw to and fro; you near: the eye takes your measure, joint by joint.
`whole` 51, `quick` 40, `one` 18: as built. `drawing` 78: 6-40 joint by joint the key undoes, a cup kisses the shell, the limb is drawn out .42 on its telescope, still wired: Loose; "Make a fist, please", and it does, over there; 40-46 the head .30 up; 46-56 nothing touches anything, all of them is there, the eye goes round once and compares; 57-76 the wires are unclipped, thumb side first: each an Off, each limb goes slack; the head last. `asleep` 52: Quiet first. `remake` 60: backwards, out of what lies there.
DICE order; which part it admires, and how long; the apprentice is called to look; a bolt rolls; which wire last. WRONG a telescope sags: the arm touches the floor, "Pick that up", and it tries.
IN IT Till 57 everything can be put back without loss; they know it, for it is said. Fights: ring one notch. Pleads: answered to the hand. Giant: limbs by the crane, no drawing. Trunk, small: the same, shorter.
PLAYER stop at 46-56, Run back, and they walk out whole. NPC the Fitter never in haste; then it goes to `fast`, and it minds.
SOUND unclip, kiss; loop lamp (118 Hz).
IMAGE She closes her hand, and forty centimetres away her hand closes.

### 8 `fast` · the Pull
-14; 7.0x4.6x5.9; hung, route B; out limbs 3 or 2, the rest 0 to `header`; 12-34 s; 60 an hour are written on the wall.
SEEN A black gate, four striped drums in its corners, four chains, and where they cross somebody small.
BODY Rusted posts .62x.9, 5.6 high, five pairs of bone ribs bent in from each. Drums r .40x.64 with hazard flanges r .56 at y 4.1 and .75, each with a gear of 20 and a pawl. Chains r .12 of pale steel, a choker at each end. A pelvis of bone comes on a ram from behind and holds the trunk. A quadrant with four levers worn to the brass; a slate with chalk strokes. Amber lamp behind the crossing.
MOVES drums RZ, chokers, pelvis Z, chains straight between (cord `long` 0). RUNS two labour androids, the Lever and the Mate, sour in the morning, fond by noon: they bet.
HABITS chains paid out and wound in, a link counted; the Mate spits oil on a pawl; one drum creeps and is slapped; the slate is wiped with a sleeve; you near: a choker is held up to your wrist for size.
`four` 14: 0 chokers thrown over WL WR AL AR; 3 slack comes in, the chains rattle, then stop rattling; 4 dropper gives way .18, four chains hold them; 5-8 pawls, slower, slower; 8-11 Off four, in the order the dice say, each with Jolt .3 and the limb at its drum in .35 s; 12 mouth opens. `single` 24: one after another, slack between. `bet` 34 (P): both name a limb, chalk it, then all four at once; the loser pays. `arms` 12: legs left on, set down, walks to the next bay itself. `bolts` 26: undone first, no grade lost.
DICE the order; a thrown choker misses; one pawl skips; which way the trunk swings when three have gone; what is chalked. WRONG a strong one drags a drum: the chain snaps and takes the lamp.
IN IT The quiet second when the four chains stop rattling. Fights: thin wrists slip out, thrown again. Pleads: they stop the pawls, look at each other, and bet on that. Giant: bolts first, always. Small: two chains.
PLAYER cuts a chain and they hang by three; bets, and wins. NPC route B in a rush, 60 an hour.
SOUND pawl, taut (hold 60>140), whip; loop winch.
IMAGE Four chains stop rattling, all in the same moment.

### 9 `drain` · the Lamps
-14; 5.2x4.6x5.9; hung, or a trunk in the basket; out 0; oil, coolant, charge as loads; 18-60 s.
SEEN Two leather lungs, a row of twelve bulbs, and somebody under them by whose light one can read.
BODY Two bellows of hide, five folds, 1.75 high, in bone ribs, on iron boxes (+-1.75 1.3 .55); behind the dock three brass gauges 3.4 high with a slot where a column creeps up: oil black, coolant green, the third clear. A board with twelve bulbs at y 4.5, .32 apart. They burn on what is in whoever hangs here, and on nothing else (DECIDED): the bay is as bright as they are full. Gullets into the floor.
MOVES bellows folds Y, gauges Y, needles. ARMS two Insect Needle .8+.8, feet (+-.85 2.95 .15); a hand, Clinic Claw 3 .8+.7 (-1.9 .1 -.3). RUNS the Nurse, the android who cannot bear it: soft. She says what she does before she does it, and leaves four in the hundred where the gauge does not show it.
HABITS lungs breathe, never together; a drop hangs on a needle and is caught; she warms the needle in her hand; tries a dead bulb; you near: she stands so that you do not see the face behind her.
`cell` 20: 2 needle>N, 4 the first bulb, one a second; 14 all twelve, then they brown from the left; 18 Drain. `oil` 26: AL, AR opened, lungs draw, Bleed. `both` 44. `dry` 60: to nought, dark, Quiet by itself. `hall` 24 (P, not hers): switched to the hall lamps: outside it grows light. `fill` 30: Drain(-1): for staff, or for yours, at a price.
DICE which vein first; lungs out of step; a bubble climbs; a bulb goes; how much she leaves. WRONG a hose clots: she kneads it; or it bursts, Gush.
IN IT It is like falling asleep in a draught. Speech slows, sinks. Fights: burns brighter, sooner over. Pleads: she answers. Silent: she hums. Giant: twelve bulbs burst; two rows. Head: a bulb.
PLAYER fills somebody here in secret; wakes, further down, those she has left a little in. NPC another hand than hers turns it to `dry`.
SOUND breath (tear 500>200 1.6 s), drop, filament; loop lungs.
IMAGE The twelfth bulb, and who is reading by it.

### 10 `unwind` · the Bobbins
-14; 6.6x4.8x5.9; hung, after `drain`; out 0, Wire 2; 16-52 s; .6 kg an arm, 3.1 kg in all.
SEEN A loom, and in place of cloth somebody, sixteen bright threads going from them to eight turning reels.
BODY Black iron side frames 3.9 high; a creel of eight reels (hide flanges r .24, copper growing .10>.20) on spindles at y .85; above, a brass bar with twenty-five baleen hooks that goes up and down .5; a treadle, a rocking beam, a flywheel r .6; threads straight, doubled over the hooks (sixteen cords of eight links). Yellow lamp under the comb: the copper shines.
MOVES reels RY to 6/s, comb Y, treadle, flywheel, threads. ARM picker Insect Tongs 1.2+1.1, foot (1.0 2.9 .9). RUNS the Seamstress, an android of forty years' service, exact; hums; does not care whose it is. "That one's the little finger."
HABITS joins a broken thread with one hand; licks a finger that has no tongue to it, for the look of it; wind of the flywheel dies and is trodden up; bites off; you near: winds a loose end round a card and writes down your height.
`hands` 26: 2 picker>WL, a thread end drawn out, laid over a hook, tied on; 5 treadle; as each runs out a finger closes; at its end it whips through the comb and the finger hangs. `all` 52: hands, elbows, shoulders, hips; Unwind. `copper` 16: the thick ones only, both feet. `one` 20 (P): one thread, slowly, to see what it moves. `rewind` 40: Unwind(-1), for staff and for yours.
DICE order; two threads crossed: the left hand moves when the right is drawn; a knot goes three times to and fro at the comb; a break; her tune, and so the tempo. WRONG a reel overruns: a nest of wire, picked out by hand.
IN IT They are played like a puppet by the thread that leaves them. "There are 212 metres in one of you. People are always surprised." Fights: threads snap, slower. Trunk: from the sockets. Giant: cable, two reels.
PLAYER cuts all threads: what is still in stays in. NPC she does twelve an hour and will not be hurried.
SOUND treadle, whip2, twang; loop reels.
IMAGE Her fingers close one after another, in time to somebody else's tune.
### 11 `headline` · the Roundabout
-21; 6.0x5.0x5.2; heads off the chain, eight at once, a new one every 4 s; out 1 to `exam` or `vault`, 3; 12-40 s.
SEEN A fairground roundabout with heads where the horses were, going round one place at a time.
BODY Foot of black iron; table r 1.55 at y .95 with eight brass cups at r 1.22; under it a gear of 32 and the pin wheel that shoves it an eighth in .7 s; up its middle a bone spine .42 thick; a crown r 1.7 at y 3.4 with eight tools on rods that sink .6 while the table stands; a tin roof coming to a point, its stripes flaking; nine pipes of a steam organ. Cold lamps in the crown.
MOVES table RY 45 (Snap), tools Y, pin wheel, pipes' flaps. ARM setter Bone Claw 3 1.1+1.0, foot (2.3 .1 0). RUNS nobody. It goes when there is steam to spare, sluggish in the morning, too fast at night.
HABITS slips back a finger's breadth after each place; tools drip; the organ gives one note when the pressure rises; a brush goes on turning; you near: only the eight take notice, each for as long as it has you before it.
`round` 32: 1 set down, 2 rinsed (copper rose), 3 brushed, 4 hot air, 5 lamp and chart ("Which line can you read?"), 6 neck ring tightened, 7 priced: Stamp, 8 off. `rinse` 12. `grade` 16: places 5 and 7. `express` 14: two places at a time, tools take what comes. `again` 40 (P): no tools, only the organ.
DICE water hot or cold; the pin misses, half a place, and the tools come down between two; two cups turned face to face; a brush sheds; who starts to talk. WRONG stuck: the rose runs on in somebody's eyes till the cock is shut.
IN IT They tell one another: "What's the third?" "Brushes. It's only brushes." Whoever comes off at eight is not seen again, and the others notice. Fights: nothing to fight with. Giant: his head takes two places.
PLAYER lifts somebody off in passing; puts them on again, to miss the shelf. NPC sets it going and walks away.
SOUND pin (clunk 120, slide), rose; loops organ (three bad pipes), drip.
IMAGE Eight faces; each looks at you for exactly as long as it takes to pass.

### 12 `exam` · the Interview
-21; 5.4x4.6x4.9; a head on the post, or whole, hung with the back to you; out 1, 0; 24-50 s.
SEEN A wall of drawers, a desk with nobody at it, two small green lights in a dark pane, and a head on a post, facing them.
BODY Eighty green drawers with brass pulls, 5.4x4.7, ten of which slide out .7 by themselves; a green desk 2.6x.95; on it a typewriter as big as a stove, its bars like ribs, carriage, sheet, two carbons; a drum with three needles; a lamp with a green shade on Spine 2.0; a slot under the edge of the desk. In brass at (0 3.05 1.5) a pane black as oil and behind it the eyes, which is all anybody has seen of the Examiner. Post and cup (0 1.32 -1.35).
MOVES drawers Z, eight type-bars RX, carriage X, needles, lamp. RUNS the Examiner, a head, fond, courteous: "Purely for the form."
HABITS a drawer opens, thinks better of it; carriage goes home, bell; lamp looks into a drawer; needles draw a line though nobody is there; you near: the lamp comes round, and a sheet with your name on it is half filled in.
`particulars` 24: name, number, last address, typed as fast as they speak; price and use: Serve: shelf, fitting, staff, fire. `skills` 36: a sum, seven figures backwards, a song. `else` 40: who else is at home, who ran, where to: it goes up the tube and somebody puts his coat on (DECIDED: real errands for finders). `sane` 44 (P): one question, nine times, till the answer is another. `statement` 50: all they have to say, in triplicate, read back to them; the third copy goes into the slot, and one hears it.
DICE which question comes twice; bars jam; how near the lamp; a drawer opens on something of theirs; the pause before "Thank you." WRONG the ribbon is dry: nothing of it was ever written, and nobody says so.
IN IT It is the first time that anybody has asked. Fights: lamp nearer, the question again. Silent: silence is typed. Lies: needles jump, the lights blink once. Giant: kneels.
PLAYER reads the drawers, answers for them, takes the third copy. NPC a clerk with a quota of forty.
SOUND type (tick 3 kHz, thud), home (zip, bell), slot (small teeth in paper); loop needles.
IMAGE The third copy going into the slot.

### 13 `quiet` · Lights Out
-21, half a bay; 2.4x2.2x3.3; heads; whole ones on a stool; out 1 or 5; 3-60 s.
SEEN A cupboard, quilted inside, with its two doors open like arms: the only warm light on the floor.
BODY Hide-covered boards 2.0x2.2 on a box .9 high; twenty cushions the red of sinew; doors RY 62; a cup (0 1.30 .25), over it a brass snuffer r .32 on a cord with a counterweight; a metronome; a small amber lamp; on the door a slate with names and the hour they are to be woken. Most have none.
MOVES doors, snuffer Y 1.0, beat RZ 20, lamp. ARM hand Clinic Claw 3 .5+.45, foot (-.7 .95 .5). RUNS Matron, a head over the doors: soft, certain that she is kind; says the name and never the number. No voice in the house is feared more.
HABITS the beat goes on with nobody in it; the snuffer is tried, a hand's breadth; cushions are plumped; doors breathe; you near: "You look tired."
`goodnight` 20: 0 the name; 2 doors to; 5 she counts with them from ten, and it falls at seven, at four, at two, never at nought, so that nobody need lie waiting for it: Quiet. `once` 3: no name. `slow` 60: lamp and they go down together. `hush` 8: only the voice; the rest stays awake. `wake` 10: Wake, "It is Thursday." `tell` 16 (P, others'): woken to be told how long it was, and put out again.
DICE the number; what she straightens (hair, spectacles that are not there); a door sticks; the beat hurries; whether she sings. WRONG the cord catches: it hangs a hand above them, and she says she is so sorry.
IN IT "How long for?" "Only till morning." Fights: some count on, aloud, past where it falls. Pleads: she hears it out, and it is no reason. Giant: his head alone fills it.
PLAYER may put somebody to sleep here before the fire; may wake a whole shelf. NPC the pitying and the hurried, for different reasons.
SOUND beat (wood 800), felt (a thud under cloth), latch; loop lampgas.
IMAGE She always begins at ten, and nobody has ever heard her say one.

### 14 `wipe` · the Mangle
-21; 6.0x4.6x4.7; heads; out 1; 22-70 s.
SEEN A wash-house mangle as high as the room; a pale ribbon runs down through it into a small blue flame. Beside it a lit glass, and three stools.
BODY Two rusted legs 4.3 high, six bone rollers r .17 in zigzag, ribbon 1.0 wide in gullet stuff whose paint runs; at the third roller a loupe with a lamp; a brass-framed glass 1.3x1.0 on a post, green, on which one sees, unsharp, what is passing; an iron pan with a gas flame. On the left the post (-2.1 1.42 0) and a copper cap with combs, from which a neck of sinew goes to the top of the mangle.
MOVES rollers RX, cap Y .5, glass, flame. ARM cutter Insect Shears .8+.75, foot (-.95 3.0 .3). RUNS the Operator, an android on the middle stool: sour, except that he likes the pictures. After the shift others come and sit: Tuesdays are weddings.
HABITS threads a blank strip; winds a little back to see something twice; holds a snippet to the lamp; moves his stool; you near: the glass goes dark and he looks round.
`days` 22: what they have seen here: Wipe(.05). `name` 40: one person cut out, every time they come: Wipe(.15). `trade` 52: all but the work: Wipe(.7). `blank` 70: down to the core: Wipe(1). `show` 45 (P): burns nothing. `back` 30: a kept reel wound in again: Wipe(-.7). He burns less than he writes down; the reels are under his stool (DECIDED: they can be bought).
DICE where it begins; one second sticks and runs five times; the cutter takes the next one along with it; the flame goes out; who comes to watch. WRONG it tears: a gap that nobody chose.
IN IT They say what goes by, because it is going: "There was a blue door, and there was, there was something." Fights: ribbon taut, thinner. Pleads for one name; he cuts beside it, if he likes them.
PLAYER sits down and sees where they lived; buys a reel; `back`. NPC does `days` to every head before the shelf, by rule.
SOUND rustle, snick, stick (one frame, a stutter); loops rollers, gas.
IMAGE The first voice they ever heard is wound next to the core, and so it is the last to burn.

### 15 `vault` · the Stacks
-21, two bays; 12.8x5.4x5.8; heads in 160 places; out 1 to `graft`, 4, 5 at the hatch; 10-60 s.
SEEN A library at night: eight shelves of small faces, most with their eyes alight, and a thin mast with a lamp that goes along them.
BODY The places stay `HEAD_SHELF` (saves, sales and tests know them), rows .66 apart. The rig: rails at the floor and at y 5.6, a mast of bone-pale lattice 5.3 high, on it a lift with a fork of two stages .9 long, a cup, a card index, a candle lamp on a stalk, and the Librarian.
MOVES mast X 12, lift Y 4.9, fork Z, cup RY, lamp. RUNS the Librarian, a head on the lift: exact, whispers, knows every name; fond, in the way of people who own books.
HABITS goes along and touches each with the light; stops at one; straightens another by a finger; dusts; what is before it falls silent and what is behind it begins to whisper; you near: comes down to your height and waits for a name.
`shelve` 14: by price. `fetch` 12: for a fitting, a customer, for you. `count` 60: each says "Present." `part` 26 (P): two who have begun to talk go to opposite ends. `wall` 10: face to the back. `dark` 20: a row is put out. `show` 24: three brought down to the hatch.
DICE along first, or up; whom it stops at; a wrong one fetched and taken back; how it wakes them, with light or a word; who asks to go in their place. WRONG the place is taken: it stands and thinks, somebody held out over five metres of nothing.
IN IT "Are you new?" They know what the house does, by hearsay, and pass things along: ask on the left at noon and by one the answer comes from the right. Fights: turned to the wall. Silent for a week: the cheap end. Giant: bottom row, two places.
PLAYER the lost favourite is here, if anywhere: a name, a price, or patience. NPC customers at the hatch; staff who talk to one of them every night.
SOUND glide, forkout, hush; loops whisper (forty voices, no words), mast.
IMAGE The whispering stops where the lamp comes and begins again where it has been.

### 16 `graft` · the Fitting
-28; 6.4x4.8x5.4; a head and a fitting; out 4 to the Store, to street or shop; 40-54 s.
SEEN Somebody's head a metre above a shop till, and two dozen wires going up from the one to the other.
BODY Turntable r 1.0; on it whatever has been ordered; a rusted column 4.8 high from which a bone spine bows forward and holds the head in three talons (-.17 2.75 0); fourteen wires, eight of them live cords; on a board a bell, a lever, a coin on a string, for trials; finished ones along the wall, waiting to be fetched, who talk. Kitchen-yellow lamp.
MOVES table RY, holder Y 1.3, and the fitting's own parts. ARMS Clinic Key 1.05+1.0, foot (1.7 .1 .3); Bone Rod 1.05+1.0, foot (-1.9 .1 .3). RUNS the Outfitter, an android, keen, proud of it: "You'll never have to walk again."
HABITS rings the bell to hear it; shuts a drawer that has opened by itself; strikes an arc at nothing; turns the table once to look; you near: looks at your neck, and then at the till.
`till` 54, `lamp` 40, `signal` 46, `door` 40, `kiosk` 50, `desk` 48: 3 head down to .4; 5-17 wires, and every clip moves the wrong thing: the drawer jumps, the lamp blinks; 18 ring, six bolts; 24 solder (Arc); 30 trials, three or more: "Left hand." and the drawer flies open; "Now say good morning."; 48 Fit. Each has its own first movement: arms up is the signal, a swallow is the bolt of the door, opening the eyes is the lamp. `undo` 30: out again.
DICE which wire is what; a crossed pair (in haste it stays: at every good morning the drawer opens); drops of solder; how many trials; what they do first of their own accord. WRONG smoke at the neck: all wires off, from the beginning.
IN IT They look for their hands, and find a drawer. Fights: will not open it: Crackle, till it does. Pleads, later, with the bell. Giant: signals only.
PLAYER orders one, with a head of theirs; `undo` for somebody found behind a counter. NPC works off the street's orders.
SOUND solder, trial (one bell, too soon), drawer2; loop mains (100 Hz).
IMAGE "Raise your right arm," and a lamp goes on.
### 17 `muster` · New Hands
-28; 6.8x5.4x5.8; trunk, four limbs and a head from the racks; out 6, on foot; 26-70 s.
SEEN A puppet theatre without its curtain: a body in a cradle, four limbs on wires above it, no two of them related.
BODY Rusted posts 5.4 high, a beam, five hoists with hooks and enamel name-tags (cords `long` 0); a cradle with a bone spine that tips RX -80 to 0; a striped plank of four paces with a brass line at its end; a rail with leather aprons, a looking-glass. Amber lamp.
MOVES cradle RX, hoists Y, aprons. ARMS Mill Key 1.35+1.3, foot (2.1 3.4 .9); Bone Tongs 1.35+1.3, foot (-2.1 3.4 .9). RUNS the Foreman, an android out of eleven others: keen, hearty. "This one was a cook's."
HABITS pulls a tendon and a hanging hand shuts; blows the dust out of an elbow; calls a number, and a hoist goes up; walks the plank himself; you near: looks at your hands.
`labourer` 64, `clerk` 60, `guard` 66: 0 trunk in the cradle; 4-34 limbs come down, the tag read out, a quarter turn, key; a hand opens by itself before anything is wired; 36 head: Fit; 42 Wake; counts its fingers; 46 upright; 50-58 four steps to the brass line; 60 apron, a name, Pass 6. `spare` 70: a third arm. `repair` 30. `offer` 26: one from the Line is let down, an apron held out: "You're strong. Do you want to work, or do you want to go on?" Yes is staff; no is "No hard feelings", and up.
DICE whose parts (real ones, off the racks); left arm on the right; one leg longer, and so a limp for good; which step fails; the name. WRONG down at the third step: hook under the arms, again.
IN IT Wakes with somebody's hands. `offer`: weighed by dread, pride, who hangs beside them; whoever says yes will work the bay they were bound for. Giant: becomes the porter.
PLAYER orders a body for a head of theirs, chooses the parts by name-tag; talks to whoever thinks about the offer. NPC the Foreman, as soon as staff are fewer than eight.
SOUND hoist, step (uneven), sole; loop hoistmotor.
IMAGE Two hands that have never met take hold of each other.

### 18 `wash` · the Scullery
-28 and up the shaft; 6.8x5.0x5.9; loose limbs, trunks, small ones; 13 pegs, 110 kg each; out 4; 26-40 s, then 28 m up in 60.
SEEN A washing line of arms and legs that climbs out of a steaming copper, up the shaft and out of sight.
BODY Copper vat r 1.5x1.35 over embers; an endless steel chain with pegs over four black wheels: in at the left, y 5.3, down through the vat, up between two brush rollers 1.7 high, away at the right. It is the store lift (DECIDED): it runs up beside the Line, which comes down. A wire drum r .8 for small parts, on a swinging arm; a pot of shell-white paint. Red under the vat, yellow over it.
MOVES pegs along the path, brushes RY 2/s, drum RZ and dip, steam. ARMS the Missus: two arms on a trolley round the rim, Clinic Claw 5 .6+.55, shell. RUNS nobody but the Missus: a pair of hands, no head, no trunk, eleven years at it; nobody knows whose they were. They know the work.
HABITS wring a cloth when there is nothing to do; dry each other; one holds a peg while the other thinks; test the water with a finger; you near: they stop, and turn themselves palm upward for yours.
`wash` 26: pegged by the wrist, under for 8, brushes, up. `boil` 40: old soil. `gloss` 30: for the window: Mend, one step of looks. `paint` 34: old colour off, one colour on. `basket` 30: somebody small or limbless, awake, dipped and dried.
DICE order; a hand shuts on the brush; two in the drum have taken hold of each other; a tag comes off (whose was it?); too hot. WRONG the chain stops with somebody's arm under water: a grade.
IN IT `basket`: they wash the face last, and carefully. They are the only gentle hands in the house, and there is nobody there.
PLAYER reads the tags; hangs a head on a peg, and a minute later it is out of the works, among the parts in the Store. NPC none needed.
SOUND slosh, peg, wring; loops boil, chainrun.
IMAGE In the drum, forty clean hands, two of them holding each other.

### 19 `hopper` · the Grizzly
-28, through the floor; 5.6x5.0x5.9; loads, limbs, trunks, whoever fell in; out by four flaps to `jaws`, `shredder`, `cuber`, `furnace`; 12-60 s.
SEEN A tilted grid of steel bars as wide as a barn door, red light coming up between them, and a long iron arm raking.
BODY Funnel 4.4x3.4 to 1.4x1.2, rusted outside, bright inside from what has slid; seven bars at .60 (at .47 they read as boards: tried), tilted 14 deg, on springs, shaking .012 at 9 Hz; three chutes out of the ceiling, the mouths of the bays above; at the throat four flaps on counterweights; embers of the foundry below.
MOVES grid, flaps RX, chute lids. ARM rake Mill Hook 2.1+2.0 from (0 5.7 0). RUNS the Raker, a head in the arm's shoulder, was a gardener's: exact in a way nobody asked for: lays limbs all one way, by length, then by colour, before it lets them through.
HABITS draws lines; sets one foot straight; stops the bars to listen; turns something over and puts it back; you near: holds the rake before you like a gate, and draws a line you are not to cross.
`jaws` `shred` `cube` `fire` 20 each: rake, flap, slide. `hold`: fills. `search` 40: bars stand, a lamp: one may climb on and look for somebody. `beds` 30 (P): sorted, for the look of it.
DICE the pattern; what hooks itself on a bar; two flaps at once; somebody shaken back up the slope; dust. WRONG a thigh across the throat: all above it stands still, floor by floor.
IN IT Whoever is still somebody lies on the bars and sees where the light comes from. Holds on; the rake waits, the shaking does it. Pleads: it turns their face out of the dust. Trunk: slides at once. Giant: never here.
PLAYER crosses on `search`; gets somebody out; jams it, and the whole house waits. NPC the emptiest of the four below is fed.
SOUND bars (rattle 9 Hz), slide, flapdown; loop shake.
IMAGE Hands that belong to nobody hold on to the bars as well.

### 20 `jaws` · the Jaws
-47, free; 7.0x5.2x6.4; limbs, trunks, whole, giants; out metal for the furnace, a head by cup if the docket says H; 100 kg in 30 s.
SEEN Two spoked wheels three metres high, a slot between them, and the slot opens and shuts.
BODY Cheeks of rusted plate 4.4 high; one jaw still, one hung on an eccentric shaft at (0 4.6 .6); seven ribs of bright steel on each; flywheels r 1.55 with bone spokes; toggle and spring behind; a belt of slats up to the lip, a catwalk round it. Red from below, a lamp behind the wheels so that the spokes chop it.
MOVES wheels RX 1.1/s, jaw RX 16 to 7 every .9 s, toggle, two hooks on a hoist, let down .2 a bite. RUNS Dobbin, a head between the wheels, was a pit pony: sour, slow, keeps the hours. At the hooter he stops for his dinner, forty seconds sharp, whoever is in it, and then goes on (DECIDED).
HABITS bites at nothing; shifts sideways, as if on something; wheels run on for minutes; blows crumbs; you near: he slows, and counts you.
`feed` 30. `feet` 34: hooks under the arms, lowered; a bite, a bite: Shred .1 each; at the collar bone the cup takes the head, or it does not. `bite` 6 (P): one, and up again; they will not walk. `crack` 26: giants whose neck fits no ring: shoulders only, until the collar bone gives and the head is lifted out whole.
DICE what is bitten twice; something spat back over the lip; a hook slips a link; how they turn; whether the hooter goes. WRONG something harder than he is: the toggle breaks, as it is meant to, and the slot falls open.
IN IT Pleaders have one word a bite. Fights: feet on the lip, which is worn there. Silent: Dobbin is quicker, out of respect. Head alone: refuses. Small: whole, two bites.
PLAYER a crowbar in the toggle; the forty seconds of the dinner are long enough for two cuffs. NPC feeds by the shovel and does not look up.
SOUND bitebig (thump 70, crackle), toggle, dinner (steam let off); loop flywheel (chop 1.1 Hz).
IMAGE Between two bites there is time for exactly one word.

### 21 `shredder` · the Twins
-47; 5.2x3.2x5.8; the Line ends over it; limbs, whole, loads; out strips by belt to the furnace; 5 kg/s.
SEEN A tall black throat, lit from below, and at the foot of it two rollers of hooks turning towards each other.
BODY Cheeks 4.4 high, narrowing (with low ones it was an armchair: tried); a back of bright steel; two shafts at (0 2.0 .08) and (0 2.0 .92), seven hooked discs r .47 on each, .35/s; combs between; four motors r .46 like shoulders; embers under it, hot light at the lip. The cheeks are polished at the height of hands.
MOVES shafts RX, both ways; dropper over the throat; pusher Z. RUNS the Twins, two heads, one on each gearbox, face to face. They were sold as a pair; fond, bored, finish each other's sentences across whoever is between them. When they quarrel the shafts run unevenly, and whoever is in it is turned about.
HABITS a quarter backwards, to clear their teeth; one hums and the other beats time; hooks meet within a hair; a late strip falls; you near: both stop talking.
`slow` 44: down .05 a second, Shred in eighths. `drop` 12. `knees` 20 (P): to the knees, out again, back on the Line. `spare` 30: stops at the collar, a claw takes the head: 1. `strips` 10: loads.
DICE which takes hold first; backwards one to three times; which way they are turned; what the Twins talk about; something rides round on the hooks. WRONG a steel thigh: stop, back, on, back; the hum climbs; the pusher is asked.
IN IT It is not fast and it does not stop. Fights: climbs, and there is a hold, and it is worn smooth. Pleads: they answer, half a sentence each. Head: Form 12, switched off first, unless in haste. Giant: jaws.
PLAYER reverses it from the desk, and they come out as far as they went in. NPC feeds loads and never `slow`; the fond ones always.
SOUND grab, back, stripfall; loops shafts (22 Hz, uneven), growl.
IMAGE The Twins stop talking while a face goes between them, and then go on where they had left off.

### 22 `cuber` · the cube
-47; 5.2x4.2x6.4; anything to 980 kg; out a cube, 2; moulds .5 (to 110 kg), .75, 1.0; 20-46 s. The lead's build stands; this adds to it.
SEEN Four legs of rust like shin bones, a steel lid on bright rods, and a box that is open towards you.
BODY to add: a front door of one plate, RX 95, with a peephole worn to a slot; a roller table to the left with a turntable; the grille of the Packer in the crown; a third arm. Light in the box: whoever is folded there is lit until the door shuts.
MOVES lid Y, sides X, door, rollers. ARMS picker and feeler as built, a second Bone Tongs opposite the first. RUNS the Packer, a head in the crown, twenty years folding shirts in a shop: exact, low-voiced: "Chin in. There."
HABITS lid sinks a hand and rises; the two arms fold a rag, and again, smaller; oil beads on the rods; a crumb is picked out of the corner; you near: the feeler takes your width.
`whole` 34: 1 sat on the bed; 3 WL, WR tucked; 5 knees; 7 chin; 8 lid (Oil 2.6); 10 door; 11 sides; 14-17 the last hand's breadth: Steam, Oil, Jolt; Crush .3 .6 1; 18-24 held, so that it stays; 25 door, out on the rollers, quarter turn, stamped. `dark` 34 (P): face inwards. `pair` 46 (P): two in the metre mould, friends or not. `parts` 20: nobody's. What they have on them makes the variant: trunk alone, with an arm, limbs and head, head and nothing.
DICE which wrist first; what sticks out and is tucked in again; a second squeeze; which way up it comes out; what it says first. WRONG a knee in the lid: up, "Once more, please."
IN IT They are folded, they do not fold themselves. Fights: the second pair of tongs. Pleads: "In a moment." Afterwards: ears, eyes, a voice as from under a blanket. Alive (frame 13).
PLAYER looks through the slot; stops the lid at a hand's breadth. NPC C for whatever fetches less in pieces than by weight.
SOUND fold, lid, out (rollers), breathe; loop pump.
IMAGE The door opens, and the cube blinks.
### 23 `stacker` · the Wall
-47, the best go up to the yard; 8.0x5.6x6.4; cubes to 980 kg; out 4, `furnace`, 5; 14-60 s.
SEEN A wall of blocks as high as a house, with eyes in it, one block missing, and something tall on wheels that stands astride with that block in its hands.
BODY The wall is what is really there (tokens, half-lapped, 14 long, 9 high). A straddle carrier of yellow legs 5.6 high on rubber wheels, 2.4 wide; between them a bone spine that lengthens, a grab of two steel plates, a turntable; a bucket of grease and a trowel. Lamps on its knees, so that the faces are lit from below.
MOVES carrier X 8, Z 1.4, spine Y 4.5, grab X, RY by quarters, trowel. RUNS the Mason, a brick-chested android's head on the carrier: exact; loves a bond: stretchers, headers. "A wall wants to look at you."
HABITS taps a course level; takes one out, looks at the hole, puts it back; greases; stands back to judge; you near: turns one block, so that its face is to you.
`stack` 16. `faces` 40: a course turned to look out. `dark` 40 (P): to look in. `fetch` 20-60: one lot, wherever it lies, those above it set aside. `yard` 30: by the chain to the front, where the street sees it. `fire` 20: the oldest. `course` 50 (P): those who knew each other as far apart as the wall is long.
DICE the bond; which way up; how often it is tapped; who is set beside whom; one is left out and put on top. WRONG a course leans: nine rows breathe out, and it holds them up with its back.
IN IT Dark, weight, voices through the neighbour's shell: they sing, count, say who is in the wall. Fights: hums. Three weeks: nobody answers, and then they all do. Giants: the bottom row.
PLAYER here a lost favourite is a cube with a number, up to 110 kg in both arms; pulls out a lower one, and the wall comes down. NPC by weight, never by name.
SOUND set (thud 60, grit), tap3, lean (groan); loop carrier.
IMAGE Forty pairs of eyes, all of them on the gap.

### 24 `magnet` · the Moon
-47, spans the hall; 9.0x4.0x9.0; loads and limbs, 24 at a time, one person; 16-60 s; 2 t.
SEEN A black disc goes through the dark with a beard of arms and legs.
BODY Lattice bridge at y 8.2, trolley, three chains r .10, 2.9 long; disc r 1.15, dished, nine ribs like the underside of a mushroom, copper coil r .72 below; a feed hose that loops; a cab on the bridge with a head and a reading lamp. A ring of cold lamps round the disc shines downward, or it is not seen.
MOVES bridge, trolley, chains Y 7, disc swings (RX, RZ, a real pendulum of 3.4 s), limbs as things that fly up .6 m in .15 s. RUNS the Night Crane, a head in the cab: keen, playful, alone up there for too long. Low: carries nothing, and swings.
HABITS lets it sway, to feel the period; switched on and off, and every loose thing below hops; draws a circle in the air; hangs over whoever sleeps; you near: comes down behind you without a sound, and your keys lean.
`load` 24: heap to basket. `one` 30: a person, taken by the back out of a heap. `sweep` 20: low over the floor, nails and fingers jump. `ball` 26: a ton of iron let fall on a riveted chest in the pit. `keep` 60+ (P): somebody left up there for the shift.
DICE what clings, what falls on the way, and where; swing at the end; two of them back to back; a pause in the middle of the hall. WRONG the current goes: everything it has, at once.
IN IT Held by the back, arms drawn wide, face down, the hall going by nine metres below. Thoughts lean toward it: words come out in the wrong order; the last ten seconds are gone (Wipe .01). Pleads: cannot get a sentence straight. Head alone: clings by its crown, upside down.
PLAYER works it from a desk with two levers (the best toy in the house, and it takes people); cuts the current. NPC in a rush drops half.
SOUND on (thunk, 50 Hz), hop (patter of iron), let (falling clatter); loops coil, chainsway.
IMAGE When it is switched on, every loose hand in the heap lifts its fingers.

### 25 `furnace` · the Sun
-47, free; 9.0x7.0x9.0; loads, cubes, one person; 800 kg a charge; out steel to the ladle, slag; 14-52 s.
SEEN An iron pot as big as a cottage, its lid swung aside, the light standing up out of it like a post, three black rods above.
BODY Sooted vessel r 2.15x2.3, firebrick within, a molten bath r 1.8 that rises, on rockers (RX -10 to slag, +35 to tap); a lid on an arm RY 70 from a mast 7.4 high with a bone spine; three rods r .17, each with its own Y, and slack copper cables between, which jump when the arc strikes; a slag door .9x.7 on a counterweight; a basket whose bottom opens like eight petals; a hood that is a ribbed throat to the chimney; a quartz window with a head behind it.
MOVES all that; hall light with it (hearth .25 to 1.2). RUNS the Stoker, thirty years at that window, fond by faith: "There's no such thing as scrap. Only steel that hasn't been told." House rule, Form 12: heads go in switched off. He thinks it a pity.
HABITS the lid lifts a hand and breathes; rods try three short arcs; the skin cracks and heals; sparks climb the throat; you near: the slag door opens a hand's breadth and shuts, like a lid of another kind.
`charge` 44: 0 lid aside; 4 basket over it; 7 petals: 800 kg, Jolt, Fire; 10 lid; 13 rods, one after another; 15 the arc, the hall goes white; to 38 roar; Melt. `cubes` 36: by the door, one in six seconds. `one` 52: 0-24 by the hook across the hall, everybody can see who; 30 Ask; 34 down, .3 a second; Melt; when the head is in, that is the one death, and it goes through the one door. `turn` 40 (P): down, "Not today", up; three times. `tap` 30. `slag` 14.
DICE the arcs wander; a cold heap slides late; copper burns green; the lid sticks; who stands at the rail. WRONG a rod breaks: on two, and the light limps.
IN IT Heat comes before light. The shell browns from the feet. Fights: the hook swings. Silent: he tells them what it is like, and means it kindly. Giant: by the Moon.
PLAYER till 34 the hook still goes up; Form 12 in the right hand, or Lights Out before; drops anything in for good. NPC alone never `one`: it takes two, and one signs.
SOUND strike, dropload, petals; loops roar (100 Hz, torn), bath.
IMAGE For one second the hall is white, and one sees how many there are.

### 26 `ladle` · the Bearer
-47, crane over the length of the hall; 9.0x4.0x8.0; 1.5 t of steel, or an empty ladle and whoever is in it; 26-40 s a way.
SEEN A black bucket with fire at its lip, high up and coming nearer, and all the shadows walking.
BODY Two lattice girders 9 long at y 6.6 on crane rails; a trolley; a hazard-striped yoke 2.7 wide with two laminated hooks; the ladle, sooted iron .80>1.05x1.9, firebrick, bath, lip, trunnions; a tail chain to tip it; a cab of riveted plate with one window, a sheet of copper before it against the heat; a stand with a gas flame that keeps the empty one warm.
MOVES bridge .8 m/s, trolley, yoke Y 6, ladle RX 75, tail chain; Embers and Fire at the lip, a lamp of 9 m that goes with it. RUNS the Bearer, a head in the cab: exact, solemn, goes as one goes with a full cup through a room of guests. It has spilt once.
HABITS breaks the skin with a rod; waits for the swing to die before it moves; a drop falls, and lies there as a star; comes back empty more slowly than it went; you near: it stops, and passes a metre to your left.
`moulds` 34: tap, cross, tip 2 to 24 deg (Pour) six times. `pigs` 40: into the sand of the floor, a sow and twelve. `slag` 26: down the pit under the chain-link, the whole hall orange. `carry` 30: parts, or people, in the warm empty one. `over` 36 (P): slowly along the end of the Line, tipped by two degrees.
DICE sway; where the drops fall; the skin tears early; the way round; how long it hangs still. WRONG a spill: two kilos run through the gratings like mice; `bell`; for a day it goes at half speed.
IN IT On the Line: the warmth on one side of the face, then on the other. `carry`: warm brick, and girders going by. Fights: it waits till the ladle is still.
PLAYER calls it, rides in it, pours: on floors, doors, others. NPC taps by the bell: three strokes, and everybody turns their back.
SOUND lip (hiss and crackle), drip (tick, sizzle), threebells; loops bridge, pour.
IMAGE It passes over, and everybody's shadow goes once round them.

### 27 `cast` · the Book
-47; 6.8x5.2x5.0; steel from the ladle, and somebody for a pattern; out 4, ingots of 25 kg; 24-90 s.
SEEN An iron book higher than a man, open, and in each of its pages the glowing hollow of somebody.
BODY Two iron boxes 1.7x2.6x.5, filled with oiled sand (hide), hinged on a post (0 .35 1.35) with a bone spine; a bridge above with a sand hopper, a pouring cup and four rammers; a round of six ingot moulds r 1.2 beside it; a shaking grid, a water rose. Light: the hollows themselves; between jobs a gas ring under the hopper.
MOVES pages RY 80 to 0, rammers Y .5, moulds RY 60, grid. ARM Bone Claw 5 1.3+1.2, foot (2.7 .1 -.4). RUNS the Pattern-maker, an android with a sculptor's thumb: exact and vain; signs everything on the sole.
HABITS smooths sand with a thumb; opens the book, looks, shuts it; knocks a rammer clean; blows a face out; you near: opens the book and stands aside, politely.
`ingots` 30: six cups, set, tipped out ringing. `iron` 36: hooks, ribs, railings. `likeness` 90: 0 stood between the pages; 6 "Eyes shut, please."; 8 pages close on them, Oil 4; 12-20 sixteen blows; 22 open: they are lifted out, dusty, unharmed; 28 the book shuts on nobody; 32 Pour; 44-66 the seam glows, goes out; 70 open; 72 it stands before them, red, their own size; goes on the chain for the Store. People buy them for the garden. `plates` 24: zincs. `core` 70 (P; may fall away): one is not lifted out.
DICE the pose they are given; a cheek of sand falls (a scar on the casting); where the feeder is broken off; how often he goes back over the mouth; two halves a finger out. WRONG wet sand: it spits, everybody down.
IN IT To be looked at that closely. Fights: a blurred one, sold cheaper. Pleads: "Hold still, and it will be over." It is, and they go on to where the docket says. Trunk: a bust.
PLAYER may have one made of anybody, of himself; blank zincs lie here. NPC railings are always wanted: the patterns cost nothing.
SOUND ram4, crack (shell of sand), ringout; loop gasring.
IMAGE Their own figure, red hot, looking at them.

### 28 `forge` · the Hammer
-47, free; 7.0x4.4x9.4, a pit beside it; bars, bent limbs, one head; out 4 hooks, ribs, chain; 16-48 s.
SEEN Two crooked legs nine metres high, a black block hanging between them, and under it a bar that is the only red thing for a long way.
BODY Legs of riveted plate, 1.0x1.7 at the foot, knees at y 3, a bone spine down each; a crown, a steam cylinder r .62; tup 1.25x1.75x1.1 on a rod r .17, 1.5 fall; anvil 1.9x.75, dies; a rusted steam main; a valve lever as long as a man. Beside it the quench: a pit 1.6x1.6 of black oil with a cage that goes down. On a shelf of the leg an egg in an egg-cup.
MOVES tup Y 1.5 (In .18 s down, Soft .7 up), lever, cage Y 1.8, bar RX by quarters and heat 1 to .4. ARM tongs Mill 1.9+1.7 on a trolley (3.2 .3 -.6). RUNS the Smith, a head in the crown between the legs: exact to the hair, and fond of being seen to be.
HABITS short dry strokes, keeping time; steam from both knees; lays the tup down on the anvil like a cat its chin; at noon it touches the egg and does not break it; you near: one stroke for you, full, that stops a finger short.
`bar` 40: 0 out of the fire, 3 on the anvil, 12 blows with a quarter turn between each, Slag, Jolt .5; 34 quench: a pillar of steam, a flame over the oil. `links` 36: chain. `straighten` 24: a bent limb, warm, small blows: Mend one grade. `flat` 30: a limb or a trunk to plate. `egg` 34 (P): a head on the anvil, facing up; full strokes that stop at a hand, a finger, a hair; the staff lay money; it has been wrong twice, and has told nobody of the second (.02, in haste .06).
DICE rhythm (3+1, even, a double); a glancing blow, the bar jumps; scale flies; who lays money; how near. WRONG tup sticks at the top, hisses, comes when it comes.
IN IT One sees the maker's name on the die. Fights: tongs. Pleads: drowned by the next stroke. Silent: it bows. Giant: thighs straightened here.
PLAYER brings a bent arm to `straighten`; lays the egg somewhere else. NPC bars, and at the end of a good shift the egg.
SOUND blow (thump 48, ring 900), dry, quench (tear 3000>200 2 s); loop steamwait. Its beat, 1.1 s, is the pulse of the house.
IMAGE The egg.
