# What is made of them, and the workshops that make it

**L/** = rust/crates/bloom_core/src/life/, **M/** = L/mill/, **D/** = ../droid/, **W/** = ../world/, **A/** = rust/crates/bloom_arms/src/, **K/** = rust/crates/bloom_mill/src/, **G/** = rust/crates/bloom_godot/src/, **U/** = godot/scripts/. Lines are those of commit c49eeec, each looked up again today.
A *beat* is 1.165 s. A *grade* is a limb's: 5 as it left its factory .. 1 hardly more than the frame, 0 broken. A *day* is 40 minutes of playing. "She" is whoever it is. *Ways of being in a thing* (r_products 1.1): A her head on another body, B in furniture, C on wheels, D a limb by itself, nobody in it, E awake in something carried or worn. Nothing was built or started; three toys of my own were run (0.5, 3.1: lost.py, east.py, round.py in goods_tmp, two folders above this file); all other numbers are read in the code or reckoned.

**Where this departs from the decisions.** (a) To 16: not a bare `soul` on the stack but one small record, `Wrought`, that holds the look *and* the somebody, in the same places; furniture, which can take no field, has it in a list by the number of the prop. One thing to save, to compare, to rename and to ask. (b) To 16 and 20: somebody who weighs five kilos has to get into something that weighs a hundred grams, and a face is only ever the own head. So for way E *the core* is drawn out of the head, as large as an egg, her two irises after it, and the empty head goes its way without her. (c) To r_products 3.2 and 3.3: nothing is woven, strung, twisted or stuffed out of hair, and there is no soap, no shade, nothing of teeth. That has been done to people, and is not played with. Hair gives the *colour* of cord and cloth, and stays on her own head. (d) The bicycle's frame is an open one: both arms go down to the crank, neither is the upper tube, for that lies between a rider's knees. (e) To 11 and 22: what nobody has ordered and nobody buys is neither kept nor melted, it goes *round* (3.1): made again, a grade worse, as something else. (f) Seven things more than the list in 18: lock-feeler, fishing hand, walking stick, boots, pushcart, walking lamp post, shock hand; they hang on the same hooks as the rest.

**In one breath.** An ordinary thing plus one record is somebody. One table says what each sort is and does; the game asks for tools, keys, lights and benches in some fifteen places already, and in those places it asks the thing. Where she is, is read off the thing, never the other way round, so nobody can be lost and nobody can be there twice. Twenty-eight things follow, eighteen of them with hardly more than a row, a drawing and their lines. Seven workshops make them on one beat, with twenty-three new machines that nearly all serve several of them. And because no workshop ever stands still, the same sixty people are made into one thing after another until there is nothing left to begin with.

## 0. The smallest engine

**0.1 Six pieces, each written once**
1. *One record* (`Wrought`, section 5): what it is, out of whom, who is awake in it. In one new field of `Stack` (L/item.rs:429), `Garment` (body/wardrobe.rs:346) and `Vehicle` (L/drive/fleet.rs:29), and for whatever stands about in one saved list by the prop's number (`Prop` is read by position, W/props.rs:218; `Berth::Set` goes by that number already). Default none: old worlds open, and nothing that exists changes.
2. *One table*, L/wares.rs: a row for each sort: id, name, department, way, what carries it (body, prop, make, item, garment, piece), fee, worth, which parts it wants, road, what it does, need, voice, shape. Saved by id, so rows can go in anywhere.
3. *One door*: `helped(who, Does) -> Option<(how much, by whom)>`: the best thing somebody has for that: in the hand, on the body, in the belt (a function of `Person` alone), then whoever follows and what stands within reach (a function of the stage). It is asked at the places in 0.2, where the game asks today whether somebody has a tool. That is all that makes the things *work*: for the player, for townspeople, near and out of sight.
4. *One voice*: `Perch::Made` (L/clockwork.rs:156) and the row's word in `thing()` (:347); `from_the_bag` (:2360, every 3 s) goes over whoever is in things as well as over heads. On the player it is `Event::Call` (L/stage.rs:86), whose name, fixed today to "A box on the wall" (G/play.rs:2192), becomes the thing's. She sees from where the thing is: `clarity` (L/sense.rs:43) takes any eye and any look. Eleven cues at the end of `Cue` (L/plaint.rs:19): taken up, put down, asked, done, will not, behind you, one I know, lent or sold, dark, alone, out of it; five classes, four lines each: 220 lines; and five of its own for every sort (section 2).
5. *One shape*: D/wrought.rs, `shape(&Wrought) -> Loose`. `loose_as` (D/form.rs:328; written, tested, used by nobody yet) draws any limb of any of the 103 models in any bend, measured from its joint. `join` puts up to four of them and a handful of painted boxes into one mesh and one painting of 256 × 256 (pattern: `of_parts` D/pressed.rs:867). Out comes a `Loose`, and with that everything is served at once: picture in the bag, own hand, other hands, ground, shelf, salver, the little door at Pickup (`Bit::bear` G/parts.rs:385, on the fitter's thread, some 2,000 to 4,000 triangles). *One rule makes 103 models fit:* the thing is built round the limb. One that is too short gets a brass collar, one that is too long a bend at the elbow.
6. *One look round.* Twice a second near the player, once a night everywhere, the walk of `rename_lumps` (L/made.rs:1483, 1703) over bags, hands, wires, stocks, carts, premises, chests and the ground, and besides over what people have on. Whoever is found is written down as `Berth::Made(bearer)` at that place. Found twice: the one her berth named stays her, the other falls silent. Found nowhere two nights running: she comes out as a head on the counter of Pickup, under her number.

**0.2 The door: what is asked, where, and what a thing answers**

| `Does` | asked at | answer |
|---|---|---|
| `Key` | `has_key` L/hands.rs:1557 | yes, for the houses written in it |
| `Pick` | L/hands.rs:1599 | .45 + .45 × deft of *that hand*, at most .98, never snaps (today .35 + .6 × your stealth) |
| `Dig` | `toughness` L/hands.rs:878 | k = 7 − .6 × quality + 1.2 × min(lift of that model, 3), at most 10 (best tool today 6.4) |
| `Sew` | `sew_up` L/handle.rs:239 | no thread used, a grade better |
| `Fish` | `angle` L/water.rs:170 | half the wait, never a miss |
| `Lean` | `gait` L/person.rs:756 | never under .62 |
| `Stride` | the same; jump G/play.rs:1082, landing :1195 | gait × 1.18; 1.45 m for 1.23; hurts from 12.0 m/s for 10.2 (a fall of 3.3 m for 2.4) |
| `Light` | `clarity`, by where the bearer stands | within 9 m as by day, for both sides |
| `Behind` | every half second, `peers` L/attended.rs:525 from the bearer's head, turned round | who follows, who draws, what beast |
| `Seek` | `whereabouts` L/society.rs:817 | the way to one person, or a lie |
| `Worth` | `value` L/item.rs:553, `owner`, `limb.first` | said aloud; 5 in 100 better in `deal` L/hands.rs:1802 |
| `Bench` | `grade` L/rooms.rs:262 | one better, two with deft hands |
| `Bolt` | `answers_the_door` L/porter.rs:235 | opens, reports, sends away |
| `Hold` | `After::Holds` L/doing.rs:190; a blow with `Tame` L/fight.rs:773 | 6 s; 2.5 s |
| `Pull` | before the shot: G/trigger.rs:357 for you, L/fight.rs:379 for others | yes, or a slack trigger and a word |

**0.3 What all of them do, written once**
* *They know their own.* Two things of one lot within 3 m: the hand opens, the lamp turns, the hound lies down beside the spade. Not a word. (One look a second over a room.)
* *They know who gave them up.* Within 9 m they fall silent, or say the last sentence that was said to them on the scales. If whoever gave them up is the one who holds them, they do neither: they say that name, once, the first time they are taken up.
* *They are known.* Whoever knew her stops and looks (`off_theirs` L/whose.rs:541, one condition more: "used to be ours"). Those who signed themselves have nothing to say, and say that.
* *Eight notes* out of her seed (r_music, idea 5): the bicycle's freewheel ticks them, the pistol hums them when it is drawn, the door's hinge has them, the bell on the collar, the lantern's handle. The last one is heard for the first time when somebody fetches her.
* *Will.* What a thing with somebody in it does is multiplied by .85 to 1.15: .85 + .3 × (half + .4 liking + .2 trust − .3 fear), as she stands to whoever holds it. Kindness is worth a grade, and one finds that out by oneself.
* *What one can do with them* besides using them: speak (the window that is there for anybody), ask what they see, have them be quiet until evening, oil, a cell, wipe the glass, stand them where there is something to look at, lend, give away.
* *They ask once.* After six days (three, if she has no patience) she asks to be taken out: one more vow (`Vowed` L/clockwork.rs:176). It is done at Pickup for 10 coins; she comes out on a plain body, a grade worse. Refused, she does not ask again. She only looks up when one goes past that street.

**0.4 Good as, awake, need, end**
* *What she would be good as.* `suits(row, who)` = .35 + .25 × her best skill for it + .20 if her trade, post or model fits + .10 × what that part can do + .10 × how sound it is. Grade of the thing = .6 × grade of the part + 2.4 × `suits`. The clerk says it as a sentence: "Eleven years at a till. She'd make a teller." So a life is worth something here for the first time, and one sees at once what for.
* *Awake.* A, B, C: always, for her own head is in it. E: 95, 85, 70, 45, 20 in 100 by the grade of the head, 5 to 1, for a core comes out whole or it does not; if not, that was the end of her, and the house says so and gives the fee back. D and what is worn: nobody, but the fingers go on moving for good (in the street they stop after 20 to 55 s, L/spark.rs:963). A tick on the sheet, *off first*: silent, a grade worse, never refuses. Any bench can wake her later, and then one has to explain.
* *Need.* A cell gives .34 (L/bidding.rs:37, 274). A core lasts 21 days as a head does (L/made.rs:47), a burning lantern three nights, a body 40 h; furniture lives off the house, whatever rolls off being ridden. One GUN_OIL in ten days for each wrist, or it squeaks at every use (heard at 8 m). A word: after three days without one, liking falls by .02 a day.
* *End.* Every tenth use takes 5 hundredths of a grade (`wear_by` D/mod.rs:272; less than one is rounded away there, so `uses` counts), 200 uses a grade; worn down to nothing it falls silent, and is mended like any limb (L/bay.rs:1166). Sold, given, inherited: like any thing of its sort, and she is told to whom. Stolen: she shouts for 8 s, and calls the old owner by name whenever one passes. Brought back: the scales pay a tenth. Out in the world nothing melts somebody by itself; if a hand throws her in, the books know it that second (`Step::Ended`).

**0.5 Why it does not break**
* *Doors that nobody thought of.* Things change hands in dozens of places, and no list of them will be complete. The look round needs none. Tried in a toy whose doors lose, copy and forget things, 40 runs of 20,000 events: after every look nobody was nowhere and nobody in two things; 8,275 found again, 6,275 doubles put right. It costs a few hundred places looked at twice a second, and at night some 100,000 in one go, one or two milliseconds of the night's thread (reckoned).
* *Never:* joined to another stack (`joins` L/item.rs:583, `same` L/hands.rs:697), counted among the 400 on the ground (:794) or the 90 of the Store (M/shop.rs:201), rotted (`lasts` :112), stripped, taken by a recipe. The limb is in the record and not in `lump`, so it is not `locked` (L/item.rs:511): it goes into a box, a sale, a gift, a hand.
* *Licence.* On the wall at Pickup, in enamel: LICENSED FOR 120 SPEAKING ARTICLES, and beside it a counter with three wheels. So many with somebody in them may be about from one works. At 100 the window sells none, at 120 townspeople wait; the player is never refused. It is the bound on the books, and it hangs on the wall for all to read.
* *Eighteen.* `may_have` (L/hands.rs:1796) refuses the new numbers to whoever is younger, as it refuses weapons and some furniture today: shop, gift, bag and talk all ask it. Both makes ask for 18 (L/drive/trip.rs:195). Nobody under age hangs in these works or is made into anything, and children who ask are told "That's not for you", and nothing else.

## 1. The lines

Heavy below, light above, all along the east front, each a bay 12 m deep and open to the nave, so that whoever hangs in the west looks into it. The signs are a department store's; the black house has a number and one word. The Barrows call them out as they roll past.

| department, id | floor | Meridian / Kurogane | what it makes | row (3.1) | what people say of it |
|---|---|---|---|---|---|
| **Cycles** `wheels` | −42 | CYCLES & CARTS / WHEEL | what rides | heavy, 4 stops | "It knows the way home. It just isn't my home." |
| **The Kennels** `kennel` | −35 | THE KENNELS / BEAST | bodies on other legs | heavy, 4 | "You get used to the hands." |
| **The Gun Room** `arms` | −28 | GUN ROOM / EDGE | weapons | light, 5 | "It has never shot anybody I liked." |
| **The Glove Counter** `hands` | −21 | GLOVES & TOOLS / HAND | limbs with a use | light, 3 | "Left hands are cheaper. Don't ask me." |
| **The Outfitter's** `wear` | −14 | OUTFITTER'S / PLATE | armour, helm, boots | light, 5 | "It's warm when you put it on. Nobody has worn it, they say. It's just warm." |
| **House & Garden** `house` | −7 | HOUSE & GARDEN / HOUSE | furniture with a mind | heavy, 4 | "We go round the back when we've had words. She takes sides." |
| **The Lamp Room** `lamproom` | +7 | LAMPS & INSTRUMENTS / LAMP | lights, voices, instruments | light, 5 | "Talk to it now and then. The light is better." |

Seven sorts beside cubes, metal, oil, wire and charge. The Glove Counter lies straight across from the undoers: whoever hangs there sees her own arm being filed, 40 m away, in good light. On −7, behind House & Garden, is the proving floor (the Customer, 3.3), at the street Pickup (4.4) and the window of the Store with a ninth board, `made` (M/shop.rs).

## 2. Twenty-eight things

**Holds for all of them.** *The same:* the iron (black, pins of steel, a collar of brass where the limb ends), the posture, what it is for, the place of the enamel plate with lot and name (Kurogane: black steel for brass, the number large, the name small). *Never the same twice:* which of 103 models the limb is and how that casting came out (`cast`, D/mod.rs), her seven colours as they are now, sprayed and yellowed (`tints` D/shell.rs:67; `wig`, `iris` D/code.rs:71, 75), the colour of the cord, the flecks of the iris, holes (a dent with a brass plug), staples for every mending, grade, left or right, how the fingers lie (each up to 6 degrees off the form), and which of its lines come first (names in them are put in out of the world). *What is left of her:* the thing is built round what there is, and costs the same: with one arm the hound goes on three legs, the bicycle has one tube of plain iron, the bench one hand. *Class* is the shape: a basic's hand is a smooth tool, a fembot's slender and lacquered, a nandroid's jointed china, a labourer's a shovel, a service model's a grip. *Held:* in the hand like any tool; put down, it lies there as itself for good; on a hook, a shelf or a belt it is the same shape again. *Fee* is what the order costs, *worth* the price in the window at grade 4 (each grade ± .17). The ten that need code of their own beyond table and lines are marked ◆; the other eighteen are the ones to be sure of.

### The Kennels: her head on another body (way A)
She is a person on the stage like anybody: speaks, sees, remembers, works by the jobs of the body (L/duty.rs:211), is owned, followed, freed and looked for by her people (L/whose.rs:548). The trunk comes out of the sand, sprayed in the one of 24 colours that is nearest to hers (`Limb.coat`). Awake always. Cell every 40 h.
**1. The hound** · `hound` · fee 28 · worth 210
* *Does:* follows and keeps watch. Her role is Guard, so she may go for whoever was born (`may_strike` L/spark.rs:620), and she takes up every fight of whoever she follows, to 18 m (L/sense.rs:1026: that is so today, for whoever has more than .2 of the skill; the body brings .35). Pace 1.45, armour .62; her blow is that of her better arm (`able` D/mod.rs:772; at grade 4 a nandroid's .40, a basic's .88, a labourer's 2.6), or 2.1 "shod", on a hound's own forelegs, for 6 more. A stranger behind you within 18 m is growled at, once, and she stands between (`Behind`). At night she lies across the door.
* *Look:* its back as high as a table. Spine, ribs and hind legs of a Mutt; in front her own two arms on flat hands (*seen*, r_products: readprod/own_arms.png): a doll's stand straight, a labourer's, far too long, are bent double, as in somebody about to get up. Head level, hair tied back with cord, collar, bell, plate.
* *In it:* "I had a chair. I keep going to sit on it." · "Behind you. Two. One of them is holding his breath." · "That's the one who signed. I'd know that step with my head in a bucket." · "I won't go for him. He used to say good morning." · "It's all right, being lower. One sees who drops things."
* *Town:* night porters, guards and shopkeepers go the round with one; it sits before the shop. Sold, stolen, freed like anybody; put back on two legs whenever somebody pays.
* *Quietly:* when she gives paw it is a hand.
**2. The mule** ◆ · `mule` · fee 26 · worth 230
* *Does:* 24 more places that come along: her own bag (L/folk.rs:570), and looking into it is no theft (`belongs` L/hands.rs:751). New is one verb, *Look in the baskets*, for somebody awake who is yours (today only the dead and the unconscious, L/hands.rs:476). Pace .92 whatever she carries. Never ridden: *Get on* is not offered.
* *Look:* a Burro, its back a metre high, on its own four legs, between the two baskets it has today. Her own two hands are the clasps of the lids, wrists in iron hinges: they open for you; for anybody else they have to be bent open one finger at a time, and meanwhile she calls.
* *In it:* "I used to carry trays. It's the same, only the corridor has no end." · "Thank you. That was the heavy one." · "That makes twenty-four. I counted twice, because I had hoped." · "Somebody has had his hand in the left basket. It wasn't yours." · "Don't stop here. She'll ask whether I'm eating."
* *Town:* traders, couriers and pedlars take one along the high road; it stands in the stable at night and is no trouble.
* *Quietly:* she thanks you when you take something out of a basket.
**3. The lookout** ◆ · `lookout` · fee 30 · worth 320
* *Does:* a new word, `Order::Look` (at the end of L/sayso.rs:58). You point, up to 60 m; she goes there at 1.45, turns once round in 4 s seeing what `peers` sees (26 m, by name whom she knows, who is armed), is back within 45 s and tells up to six of them. Without a word she hangs at your shoulder and looks the other way. She hovers at 1.5 m and takes no stair and no wall (L/space.rs:400), and the clerk says so.
* *Look:* four rotors in a ring of black iron, 5.5 kg, her head in the middle on two hoops, so that it stays level when all the rest leans; hair tied down; a red bead when she comes back with something.
* *In it:* "I can see our kitchen from up here. They've moved the table." · "Three, at the pump. The one in the green coat is Marten Voss, and he's early." · "I could go off. I looked into that. I'd have nobody to tell." · "It's all roofs. I never knew we had a cat on ours." · "I have looked. You wanted it to be somebody else."
* *Town:* guards, hunters, reporters, and whoever wants to know who is at the pump. Hit, she falls like a thing, and is then a head with a ring.
* *Quietly:* she could fly home, and she comes back to tell you what she saw there.
**4. The sister** · `sister` · fee 28 · worth 260
* *Does:* dresses wounds by herself as soon as her owner is hurt (plight over .30, within 12 m): the work *seeing to a patient* (L/chores.rs:298), 5 to 9 s, as well as a nurse of skill .35 + .5 × `suits`. *Send* her to somebody else: that works today (L/duty.rs:1419). At nine she goes once through the house, and in the morning she tells who coughed.
* *Look:* a Kidney's stand on wheels, 1.5 m, two bottles, a chart on the back of which is her own card from the scales; her own two hands, scrubbed pale to the wrist.
* *In it:* "This will sting. I'm told." · "Keep your thumb on it. It's only oil. ... No. With you it isn't." · "You needn't be brave. You need to keep still." · "He had a cough when he brought me in. Nobody has looked at it." · "I have seen my own arms being washed. I'm quite calm."
* *Town:* doctors, old people, houses in which somebody is ill.
* *Quietly:* she dresses a hand, and looks for a moment at how it is fastened on.
**5. The linkman** ◆ · `linkman` · fee 24 · worth 180
* *Does:* goes three steps ahead and lights the way, 9 m of it (`Light`). In the books whoever stands in it is seen as by day; in the picture it is a lamp without shadow for the three nearest, whatever the finery. The same line of code lights every walking lamp post there is today. Machine beasts see it too, from twice as far.
* *Look:* the post of a Lantern on its small wheels, 1.6 m; where its lamp was sits her head (*seen*), so the light is her eyes, in their own colour made warm: she lights what she looks at, and it goes dark when she looks at something else.
* *In it:* "Mind the step. There's a step. That was the step." · "I light the street. Nobody put it to me as a question." · "That's their window. I'll go out for a moment, if you don't mind. ... There." · "If I go out you will hear me say so." · "Somebody's standing where the light stops. He has noticed it too."
* *Town:* the quarter without lamps hires one; old people are seen home.
* *Quietly:* she goes in front so that whoever comes after can see where he is going, and nobody has told her where that is.

### Cycles: what rides (way C)
Two makes at the end of `makes!` (L/drive/makes.rs:109), with one place for a head that is *part of the frame* (`Berth::Rig`, as today). Owner, thief, loan and parking place exist (L/drive/fleet.rs:29). Awake always. Her cell fills by being ridden, .46 an hour; left standing she runs down in 21 days.
**6. The bicycle** ◆ · `cycle` · fee 52 · worth 130
* *Does:* rides as a bicycle rides, 8.6 m/s, and she helps: .9 more if she likes whoever is on it (over .25), 1.1 less if she is afraid of them. She calls instead of the bell (`ring` L/drive/driver.rs:262), lights herself at dusk, warns of what lies in the road. A thief is shouted at and finds the brake on for 8 s. By morning she is home (`carts_home` L/drive/trip.rs:402; its exception for the player's things, :411, is lifted for her), and home is the door of *whoever gave her up*, until she likes you better: over .35, five days running. They open, and there she leans.
* *Held:* ridden, pushed, leaned; a basket of 4. No bump and no fall takes her head off (L/aboard.rs:166, 185), nobody lifts it out (L/porter.rs:50), no *Strip* (L/drive/ride.rs:241). From eighteen; `keeps` never deals one out (L/drive/fleet.rs:319).
* *Look:* her two arms run down side by side from the steering head to the crank: 18.9 texels, and an arm is 19.0 from the joint to the fingertips (D/book.rs:75). Both fists are shut round the axle that the pedals turn. From there to saddle and hind wheel plain iron; plain leather saddle, rubber grips, mudguards of back plate. Her head on the stem before the handlebar, looking ahead, hair tied in the nape. A labourer's arms, too long for it, are bent out at the elbows, and the frame is broad and heavy; a doll's is slender and straight.
* *In it:* "You sit very straight. He used to lean into the corners." · "Good morning. I know. I know I don't live here." · "This isn't him! This isn't the one! Somebody!" · "Up here I always help. I don't think they ever noticed." · "Not down there without a lamp. I'll hold the brake if I have to."
* *Town:* couriers, traders, doctors. In the rack before the exchange three of them talk low until somebody comes out. Squeaks without oil; a crash hurts her as it hurts a head (L/berth.rs:625).
* *Quietly:* both her hands are shut round the axle your feet turn, and they are warm.
**7. The pushcart** ◆ · `pushcart` · fee 34 · worth 75
* *Does:* a handcart (18 places) that pushes along: 3.9 m/s for 3.4. Stands by itself on a slope, stops before a kerb she has seen, shouts when anybody but you opens the back (`Verb::Back`, L/drive/ride.rs:208).
* *Held:* the handles are hands. They shut on yours when you take the shafts, and open half a second after you have let go.
* *Look:* the last 40 cm of each shaft are her forearms, palms up; her head looks out of the front board, cut round her as on a ship.
* *In it:* "You have been crying. It's in the grip." · "Left a little. There was a stone there yesterday as well." · "What have we got in the back? Don't tell me. It's heavier on my bad side." · "That's not yours! He's at the back! That's not yours!" · "You may let go now. I can't, first. You have to."
* *Town:* porters, greengrocers, builders. Wheels wear like a cart's.
* *Quietly:* the handles let go last.

### The Gun Room: weapons (way E, or nobody)
Real weapons (`Piece` A/piece.rs:34) by a seventeenth maker, the works itself, that nobody forges by chance: icon, holster, rack, wear, price, thieves and heirs are there. `Piece.of` puts her colours over the finish in `build` (:153) and into `look_key` (:144). Her hand is borne where the grip would be, as magazines are (G/arms.rs:319). In the holster it is dark, and she says so.
**8. The sidearm** ◆ · `sidearm` · fee 95 · worth 95
* *Does:* a pistol (30, a shot every .24 s, 9 rounds) out of a slight hand, a revolver (44, .44 s, 6) out of a heavy one. *She* pulls: the question comes before the shot (`Pull`). Willing: spread × .7, never jams. Afraid: × 1.5. She will not at somebody she likes (over .3), nor at anybody born while her governor holds at .34 (`may_strike`), nor while a child is in the line: slack for .9 s, and a word. If they have gone for you first, the second pull within 4 s goes; never twice slack against somebody who attacks. The black house cuts the governor, for 12 more: then she fires at anybody, and by herself if whoever gave her up stands before the barrel within 12 m.
* *Held:* hand in hand: your palm on the back of hers.
* *Look:* slide, barrel, hammer of iron; no grip but her shut hand, pinned through the wrist, the forefinger along the trigger; a cuff of brass; over the hammer one of her irises.
* *In it:* "Not him. He's got a little basket." · "All right. All right. I've looked away." · "I was good with my hands. That is what it said." · "You have only drawn me to frighten them. That's what I'd do." · "I know that coat. I sewed that button on. ... No."
* *Town:* guards, hunters, shopkeepers who are afraid of the night. Stolen oftener than other pistols, and brought back oftener.
* *Quietly:* the finger is hers, and one can feel it making up its mind.
**9. The long rifle** ◆ · `longeye` · fee 400 · worth 400
* *Does:* 94 a shot, 4 rounds, 260 m; her eye brings things 2.9 to 3.6 times nearer (`glass` A/piece.rs:128, by the grade of her head), and before you fire she says who that is and how far, by name if she knows them. While a child is in the glass her lid is shut, and there is no shot. Governor as above.
* *Look:* the barrel lies in her forearm, bolted along it, the open hand under it as a rest for yours; butt plate from her shoulder; the iris behind the front lens, a lid of brass.
* *In it:* "Three hundred and ten metres. She is hanging out washing." · "Nobody. It is a post. You were going to shoot a post." · "There's a child at the window. I'm shut. I stay shut till it goes." · "He has seen the light on the glass. He's waving. He takes us for somebody he knows." · "I used to read to them. Small print. They said I had the eyes for it."
* *Town:* two or three hunters in a capital, and the captain of the watch.
* *Quietly:* she shuts her eye before the shot, and asks afterwards whether it is over.
**10. The lash** · `lash` · fee 18 · worth 18
* *Does:* a whip, 19 a blow for 16, reach 4.2 m for 3.8, `Dread` for whoever is struck and whoever sees it. Nobody in it.
* *Look:* fourteen vertebrae on a cable, one for each length a whip has (`LASH` A/piece.rs), smaller to the end, numbered in case it is taken apart; the ball of a shoulder for a pommel; grip bound with cord. Rolled up at the belt.
* *Town:* drovers; and the wrong people. After a blow the last four bones go on for two seconds.
* *Quietly:* laid on a table it curls up on its left side.
**11. The clasp** · `clasp` · fee 66 · worth 66
* *Does:* a shock baton (9 and the shock, .60 s, 20 to a cell) with her hand at the end: what it touches it takes by wrist, sleeve or ankle and holds for 2.5 s (`Tame`). Nobody in it. It opens when you say so, or when the time is up.
* *Look:* her forearm, the cell in the wrist shining through the seams in her own `glow`, the trigger where the elbow was.
* *Town:* guards, wardens, cattle dealers.
* *Quietly:* it is a handshake, and only one of the two can end it.

### The Glove Counter: limbs with a use (way D)
Nine new items at the end of `things!` (L/item.rs). The stack is a tool and not a piece of somebody, because the limb is in its record; so hand, ground and bag show that very arm. Nobody is in it. She may be awake somewhere else, and then the two know each other. A left hand costs a coin less.
**12. The latchkey** · `latchkey` · fee 9 · worth 30
* *Does:* opens every door of up to six houses in which she lived or worked (`Key`). They are written down on the scales, for her home is changed there. Whoever is found inside is still found inside.
* *Look:* a forearm, wrist pinned, fist shut but for the forefinger, which is filed to a bit. The steps are cut by the numbers of the houses: no two alike, and two who served in one house have one step the same. A ring through the thumb; on the plate NOT TO BE COPIED. One turns the whole arm.
* *Town:* thieves, landlords, and people who want to go back. Households who know of it have the lock changed, one in twenty of them a day (12 coins).
* *Quietly:* the door knows her, and lets you in.
**13. The feeler** · `feeler` · fee 10 · worth 25
* *Does:* picks locks with her skill in place of yours (`Pick`; at grade 4 a nandroid's .98, a basic's .84, a labourer's .68; you without gift .35), in 6 s, all but silent, and never snaps.
* *Look:* a hand with two fingers filed as thin as wire and blackened; the others are folded away. Lies along the back of yours.
* *Town:* thieves, locksmiths.
* *Quietly:* while it works one can feel it listening.
**14. Pick, spade, axe, hammer** · `hand_pick` `hand_spade` `hand_axe` `hand_hammer` · fee 8 each · worth 22
* *Does:* the four tools on her forearm (`Dig`): a labourer's goes through rock half as fast again as the best from a smith, a doll's is an ordinary one. Blow 20 to 22 (G/play.rs:1660).
* *Look:* forearm for a haft, elbow for a pommel, the fist shut round a blade that is brazed through it; 52 to 70 cm by class.
* *Town:* miners, builders, woodcutters, gravediggers, by the dozen. Whoever has shaken that hand on somebody knows it.
* *Quietly:* when you put it down it goes on holding.
**15. The seamstress** · `stitcher` · fee 9 · worth 26
* *Does:* mends any garment a grade better than you could, without thread (`Sew`); set beside an open wound it closes it, 9 s, as a suture does (L/med.rs:657). One time in five there are two small initials inside the collar: those of whoever it used to sew for.
* *Look:* a hand on a brass foot, thimble, needle through the forefinger, a reel of cotton at the wrist, dyed in the colour of her hair. Stands on the table and works while one looks away.
* *Town:* tailors, nurses, widowers.
* *Quietly:* they are never your initials.
**16. The angler** · `angler` · fee 6 · worth 20
* *Does:* a bite in 3.5 to 11 s for 7 to 22, and never a miss (`Fish`).
* *Look:* a forearm on a short iron rod, the line through two fingers; it sits up when something pulls.
* *Town:* fishers. At six in the morning five of them stand along the pier, a hand each, and nobody is there.
* *Quietly:* it shuts on whatever pulls.
**17. The walking stick** · `stick` · fee 7 · worth 22
* *Does:* whoever leans on it never goes slower than .62 of an ordinary pace (`Lean`): with a broken leg, at eighty, after a shot.
* *Look:* her whole arm, straight, on an iron ferrule, brass at the elbow, the hand at the top and open. One takes it by the hand, and it takes yours.
* *Town:* the old and the lame; after a month there is somebody in every street who goes along hand in hand with theirs.
* *Quietly:* it squeezes back on the stairs.

### The Outfitter's: what is worn
**18. The harness** · `harness` · fee 12 a piece, 30 for three · worth 40 a piece
* *Does:* back and breast .80, shins .75, forearms .70 (`armour` L/fight.rs:30; a smith's .85, .80, .70). Nobody in it.
* *Look:* cuirass, greaves, gauntlets in forms that exist, beaten out of plates that had been taken off already: back, shoulder, shin, forearm, never a chest. Her two colours; her holes stay in it (`Garment.torn`).
* *Town:* guards, hunters, carters on the high road. Whoever gave her up sees that blue go by on somebody else.
* *Quietly:* there is a hole in it already, and it is not where you were hit.
**19. The rearguard** ◆ · `rearguard` · fee 12 · worth 60
* *Does:* a helm (.50) that looks the other way: 16 m (`Behind`): who has followed for more than 6 s, who draws, what beast. It is said into the wearer's ear, loud .3, and nobody else hears it. Townspeople under one cannot be crept up on.
* *Look:* her skull plate on a leather band, two brass sockets at the back with her irises in them, open when yours are shut. A new form, 60 lines.
* *In it* (E): "Grey coat. He has stopped because you stopped." · "I can only see where we've been." · "That's our street. It's getting smaller. Don't turn round for me." · "Nobody. Still nobody. I'll say if it changes." · "She's standing at the gate. She isn't waving. She has got her hand up, though."
* *Town:* couriers, guards, whoever owes money.
* *Quietly:* she watches everybody you leave.
**20. The striders** · `striders` · fee 12 · worth 45
* *Does:* walk 3.7 m/s for 3.1, run 6.4 for 5.4, and jump and fall as in 0.2 (`Stride`; townspeople: L/stage.rs:2802). Nobody in it.
* *Look:* shin shells hinged at the back over one's own boots, her ankle joints with their springs, iron soles, two buckles.
* *Town:* couriers, thieves, dancers.
* *Quietly:* they take one step more after you have stopped.

### House & Garden: furniture with a mind (way B)
Five kinds at the end of `props!`, each with one place for a head (`Trade`, `spots`, `make_of` in W/berths.rs), drawn by one shared machine, `fixture`. New: lifted, they keep her (today she falls out, `taken_away` L/berth.rs:1375), and in the bag it is dark. Awake always, off the house's current.
**21. The doorward** · `doorward` · fee 20 · worth 70
* *Does:* at *your* door (`Bolt`; the box beside the door of shops exists): asks who it is, draws the bolt for those she knows, tells others that nobody is in (`Order::NotIn` L/sayso.rs:78), and in the evening who came and what they carried. Nobody takes a limb off a sleeper in a house with her (`Lift` L/owners.rs:796). She opens to whom *she* likes: also to the one who gave her up.
* *Look:* a niche of 50 × 70 cm left of the door, frame in her two colours; head behind a flap; one arm through a cuff in the frame, the hand on the bolt.
* *In it:* "They are in. They said to say that they are not." · "The same man as on Monday. He has changed his hat." · "I know you. Come in, it's open. It's open because of me." · "I'm afraid there's nobody here of that name." · "I used to go through these. Both ways."
* *Town:* old couples, doctors, houses at the edge.
* *Quietly:* she opens to everybody she knows, and they go past her.
**22. The night watch** ◆ · `watch` · fee 22 · worth 80
* *Does:* sees beasts and machines by night to 60 m, rings and calls, loud 160 (a head in a street lamp sees machines to 26 m, no beasts, and calls with 42: `peers` L/attended.rs:533, 561; raids come between 21 and half past four, and nobody is told, L/beast.rs:1140, 1161): a sleeper wakes at 29 m, whoever is up starts at 96. Guards run to where she looks (`alarmed` L/sense.rs:654), others start or flee, and the town's alarm goes up by .3: people stay in and the armed go out (L/mind.rs:331, 390). The next watch within 90 m takes it up, and so on: a street of them is a wall.
* *Look:* an iron post of 1.7 m in the garden, a tin hood, under it her head, once round in a minute; one arm on the rope of a bell.
* *In it:* "Four, from the north, low down. Wake up. Wake up!" · "It was a fox. I let you sleep. I'm telling you now, because I'd want to be told." · "Nothing. I only say so because it has been nothing for nine hours." · "They go round by the pump. They have learnt where I am." · "When it rains, would you put the hood down? I can't reach it."
* *Town:* farms, and the last houses before the fields.
* *Quietly:* in the morning somebody has to tell her that it is morning.
**23. The journeyman** · `journeyman` · fee 24 · worth 90
* *Does:* whatever is made or mended within 2.2 m comes out a bench-grade better (`Bench`: .55 for things, L/hands.rs:1684; half a grade for weapons, :1695), two if her hands are deft (over 1.1: a nandroid's that is still sound, the best fembots'). She holds, turns, passes, and sighs at bad work.
* *Look:* a vice; to the left and right of it her arms, elbows on the board; her head on a bent neck where the lamp would be, and the light on the work is that of her eyes.
* *In it:* "Give it here. Let me hold it." · "That'll do for them. It wouldn't have done for him." · "You're in a temper. Put the file down. Now pick it up again." · "That's a left hand you're mending. Somebody will come for it. Somebody always comes too late." · "I had a bench of my own. ... This is it."
* *Town:* smiths, tailors, cooks. Shops with her have better goods on the shelf.
* *Quietly:* two of the four hands at that bench are tired, and they are not yours.
**24. The strongbox** · `strongbox` · fee 18 · worth 65
* *Does:* 18 places that open to you and to whom you name; a stranger's wrist is held for 6 s (`Hold`) while she calls (loud 42: heard to 49 m). She keeps count, and says what is gone, and by whom, if she saw the hand.
* *Look:* 70 × 45 × 45 cm, back plates riveted to a box, her arms folded over the lid, her head let into the front above the lock.
* *In it:* "Nine things. You had ten." · "I've got him! I've got him by the sleeve! Come down!" · "Take it. I'd rather you didn't tell me what it's for." · "It's only papers. Everybody puts papers in and looks round first." · "He had the lid up for a minute, and put something back. I thought you should know."
* *Town:* shopkeepers, bankers, misers.
* *Quietly:* she folds her arms over it the way one does when one is cold.
**25. The wireless** · `wireless` · fee 16 · worth 55
* *Does:* says the town's real news morning, evening and when asked (`notable`, as the tube does, L/closely.rs:247), hums in between (`hum` L/clockwork.rs:2402: whoever sits within 9 m is a little less sad), breaks off to warn of beasts and robbers on the roads.
* *Look:* a cabinet of 60 × 40 × 35 cm; her head in the lit arch in the middle, the dial round it like a ruff, the cloth below in her second colour; one hand comes out at the side and turns the knob when somebody says "louder".
* *In it:* "And now a little music. I'm afraid it's me." · "That was the news. I've left out one thing. Ask me when they've gone to bed." · "There are beasts on the north road. I'd say it twice, but you don't like it when I do." · "Good evening. It's raining; you'll have noticed. Somebody has been found who wasn't looked for." · "I used to hum when I was happy. Now they turn a knob."
* *Town:* taverns, barbers, whoever lives alone.
* *Quietly:* if you turn her down she goes on, and moves her lips.

### The Lamp Room: lights, instruments (way E)
**26. The lantern** ◆ · `lantern` · fee 12 · worth 40
* *Does:* the first light one can carry: 9 m, in the hand, at the belt, on a hook (`Light`; the picture after G/carts.rs:494, no shadow). Turns to whoever comes up behind and says so (12 m). What one is looking for she finds first, as street lamps do (`looks_after_somebody`, L/doing.rs). Burns brown for an hour before she goes out.
* *Look:* 28 cm. Her hand is the cage: five fingers bent round the glass, wrist up, the ring through it. In the glass the core and her two irises, and the light has their colour. No two hands shut alike, so no two throw the same bars on a wall.
* *In it:* "You were looking at the wrong dark." · "I don't sleep when I'm out. I'm only out." · "Somebody's behind you. I've turned round. Now you." · "I'm getting brown. That's the cell. It isn't sadness, I asked." · "A little lower. I know that face. ... No. Go on."
* *Town:* night porters, doctors, gravediggers, whoever is afraid on the stairs.
* *Quietly:* in the daytime she hangs on the hook behind the door, lit side to the wall.
**27. The compass** · `seeker` · fee 12 · worth 35
* *Does:* points to one person: whoever gave her up, or whom you name, if she knows them (`Seek`, where a compass has the nearest town, L/bearings.rs:527), and says: near, far, coming, indoors. She may lie: .1 + .5 × liking for them + .4 × fear of you − .4 × liking for you. Then the iris is narrow, for whoever looks closely.
* *Look:* 7 cm of brass, a lid with her number; in it one iris floats, as large as a coin, with its own flecks.
* *In it:* "Still at home. It's Tuesday. She does the accounts." · "She isn't anywhere." · "That way. ... It was that way. ... I'd sooner not, really." · "He's coming here. He's quite near. What did you tell him?" · "You asked me for the post office. I pointed to her."
* *Town:* those who have lost somebody; bailiffs.
* *Quietly:* when she cannot find them the iris opens as wide as it goes, and stays so.
**28. The teller** · `teller` · fee 11 · worth 38
* *Does:* says what anything is worth, whose it is, whether it was stolen; of a limb, whose it was and out of which lot (`Worth`). On the wrist: 5 in 100 better prices. The tool for it is in the game and does nothing (`Scanner` L/item.rs:39).
* *Look:* a till's window on a strap over the sleeve: 5 cm of brass, three wheels with figures, an iris behind a slot.
* *In it:* "Me? Eleven. I looked." · "Forty, and he'll take thirty. His foot's going." · "That was a wedding ring, twice." · "Stolen. Not by him. He doesn't know, and you're about to tell him." · "This one's lot 4,102. She was two before me."
* *Town:* traders, pawnbrokers, heirs.
* *Quietly:* ask her what you would fetch.

**Never made**, besides r_products 3.4: nothing out of a face, a chest, hips or whole legs; nothing out of whoever is a cube, bar, plate or brick (they have their own trade); no collar, cuff or cage for people; nothing that shuts round whoever wears it. *Fell out:* mace and horn (they only beg), pack with arms (closes round somebody), cart on eight arms, boat, organ, stove, clock: good, and each needs something of its own.

## 3. The making

**3.1 How a workshop goes**
* *A row on one stroke.* Three to five stops side by side, open to the nave; a rail in the floor; *all* move on the same beat, and before it a bell. Heavy rows 96 beats (111.8 s, six phrases of the music), light ones 64 (74.6 s, one part of it). A stop works 78 to 94 or 50 to 62 beats, then folds its hands until the bell. Where a thing has no business it stands for its stroke all the same, and the machine looks at it. Every 192 beats, three minutes and forty-four seconds, all seven fronts kneel at once, and for that moment the whole east side makes no sound.
* *The salver* carries everything of one person (their head at one end, up to seven pieces on hooks) from the undoing to the end of the row: one token, one job (r_clockwork 3.5). Four salvers to a row, 28 in the house: nobody is begun before one kneels empty. Between two stops she rides *backwards* and sees where she came from; at a stop the neck turns her to the work.
* *One person, several things:* one with her in it, up to four without. A lantern leaves an arm for a spade, back and shins for a harness, the spine for a lash.
* **The round.** No workshop is allowed to stand. What the house makes on its own account stands in the window for a day, with a card: "until four o'clock". What has not been sold by then goes up on the express, is taken apart, and is made into something else, a grade worse each time. Sixty people at most are in the round at once; whoever is down to grade 0 goes to the fire, and one off the Line takes the place. Those in the window know what time it is. "This is my third. I was a lamp on Monday." To be bought is the only way out.
* *Tried in a toy* (ten runs of 60 hours of playing; 55 pieces an hour with nobody in them beside the round): 127 an hour go out; stops are busy 29 to 46 in 100, the Glove Counter 76; one person is made into something 3.4 times; 22 new ones an hour are drawn in, that is one in five who come through the door; 40 stand in the window, never more than 53. An ordered piece is 7 minutes in the Glove Counter's row, lift and proof, 11 in a heavy one, the longest 16. Nothing ever waited for ever.
* Posts in the plan: rows 31, `pattern` 2, `litter` 1, `enamel` 1, proof 6, `pickup` 1: 42 of 200.

**3.2 The way there, the same for all.** *Scales:* the sheet is pinned to her collar, picture outwards. *Behind the Intake* her things are taken, as from everybody. *`pattern`, 62 beats:* second 0 the frame stands, two tapes run out of the Tailor's sleeves by themselves; to 24 height, shoulders, arm, head, called out and written down; to 40 chalk, at wrist, shoulder and neck ("It's chalk. It comes off."); at 40 a linen comes down before her, as large as life, and on it is the thing, in her colours; "That's you."; at 58 she is asked which colour she would like for the cord, and the other one is noted; at 72 the linen goes up. *In the west* she comes apart as others do (`undoer`, `header`, `drain`, `unwind`, `scullery`), but clean, and what is wanted is laid on the salver under her eyes. *The bridge:* 40 m over the nave, 16 s, facing back: somebody else is already hung where she was.

**3.3 The twenty-three new machines** (≤ 45,000 triangles, most half of that; all in dark iron, bone, hide and brass as r_kit has it; in the black house black iron for bone, steel for brass; blows on the beat with `on_beat`; `setter` and `quicken` stand in six of the seven rows, `corer`, `braze` and `jeweller` in three, and of one make the second costs the card nothing, r_light 3 B)

| id | m: wide × high × deep | look: posture first, one thing wrong | new in it | options | who runs it |
|---|---|---|---|---|---|
| `salver` | 1.0 × 1.5 × 1.9 | a white enamel tray on four bowed bone legs in iron shoes; at its head a brass collar on seven vertebrae; hooks with paper tickets. One leg is a chair's | kneels until the tray is as high as the machine's hands; the neck turns | `bare` `cover` (a lid over the pieces, she looks out) `waits` (stays on its knees and counts the hooks) | nobody |
| `pattern` | 3.4 × 3.6 × 2.2 | two rolls of linen like lungs, five tape drums, chalk on an arm as long as a fishing rod; one tape is a wooden rule | a drawing as large as life, by the same builder that makes the thing | `drawn` `brisk` (not shown) `choose` (two linens: which would she rather?) `wrong` (somebody else's sheet, measured twice) `blank` (for the house: a number, and nobody who wants it) | the Tailor |
| `corer` | 1.9 × 2.9 × 1.6 | somebody bowed over a wash-basin: a column of dark plate with a clock's weight; in the basin a funnel of glass; beneath it eleven hooked needles, shut like an umbrella. One is new | light that goes down storey by storey, eyes, mouth, neck, glass, and the voice with it (one repainting of the face a beat) | `talk` `slow` (waits for the end of each sentence) `brisk` (all at once; she loses two days) `dark` (she is off; nobody speaks) `twice` (it slips back) `home` (the other way, into an empty head) | a head that listens; a Glassman |
| `setter`, the bonesetter | 3.2 × 2.6 × 1.8 | two iron men without heads who lean apart as in a tug of war, an arm between them; a hammer on a crank. One has a wooden foot | a hand shut on a form, finger by finger; a rod driven in eleven strokes | `straight` `fist` `point` `cage` `fold` `loose` | a Glassman |
| `last` | 2.8 × 2.4 × 1.6 | a shoemaker's tree with six iron forms on a wheel, steaming; over it a belt of hide with weights. The skull is a size too small, and has a ring of felt | a plate that takes another form | `back` `shin` `forearm` `skull` `boot` `guard` | nobody, it goes off the shaft |
| `filer` | 1.7 × 1.9 × 1.2 | a cricket: two files for hind legs on a crank, a loupe for an eye | the bit is cut by the houses on her ticket; filings are caught and weighed | `bit` `thin` `edge` `needle` `hook` | a head that talks shop |
| `braze` | 2.6 × 2.8 × 1.8 | a long neck bent into a ring, two flames that go round inside it, bellows, a tub. One flame is blue | a joint that goes from white to brown while one looks | `frame` `rivet` `haft` `hinge` | a Glassman |
| `stringer`, beside the corer, a second first stop | 1.6 × 4.4 × 1.4 | a heron: a thin mast, a weight that drops three metres at each click, a row of bones in its lap | beads that travel along a cable | `fourteen` `neck` `cable` | nobody |
| `quicken`, the quickener | 3.0 × 4.6 × 2.4 | a harp that bends over whoever stands in its lap like a music mistress: a bowed spine, eleven strings of sinew over brass pegs, a hand with eleven fingers | a string is plucked and something moves at the other end; the first eight notes are hers | `walk` `hands` `finger` `eye` `light` `arm` | a patient head |
| `saddler` | 2.4 × 2.5 × 1.8 | somebody on one knee, an awl for a hand, three rolls of hide across the back | buckles that shut one after another | `collar` `baskets` `bag` `hood` | a head |
| `enamel` | 2.2 × 2.4 × 1.7 | a baker's oven with a letter-box, a rack of small plates from white hot to cold | real letters, up to 18; the plates go by tube to the end of every row | `hers` `ordered` `number` `runs` (done again, and both are kept) | nobody |
| `litter` | 6.5 × 1.4 × 4.2 | a bed of black sand, five bodies side by side in it, ribs open, while the pot goes over them | cold, they shake the sand off by themselves | `hound` `mule` `eye` `stand` `post` | two Glassmen |
| `fitting`, the fitting room | 7.5 × 3.2 × 7.5 | a carpet, three tall looking-glasses, a roundabout with ten bodies that stand as if told not to move; in the middle a wide iron hand (three rigs on one clock) | one head on several trunks within one score | `try` `straight` (the right one at once) `all` (all ten) `choose` (she may say which; it is written down) `back` (on a plain body: the way out) | a head with a shop voice |
| `wheeler` | 2.6 × 2.9 × 1.4 | two fingers that hold a wheel by its axle, a third that listens to the rim | 32 spokes, each plucked and tightened | `pair` `true` `cart` | a head that hums |
| `breech` | 2.2 × 1.9 × 1.5 | a crab on a table of lead, a barrel in each claw | a trigger tied to a finger; eleven dry pulls, the ninth is not dry | `pistol` `long` `cell` `haft` `cut` (the governor; black house) | a Glassman |
| `jeweller` | 1.3 × 1.8 × 1.0 | ten fingers as thin as pens over a cushion; a loupe on a long neck that comes near | irises carried on a thread, set, and opened | `needle` `glass` `behind` `lamp` | a head that whispers |
| `carcase` | 4.2 × 3.4 × 2.6 | four iron men on their knees round a box, each pushing | furniture put together out of its boards within the score | `niche` `post` `bench` `box` `set` | two Glassmen |
| `reeds` | 2.0 × 2.6 × 1.4 | a squatting chest of bellows with one pipe and a brass ear | one sentence nine times; the voice is turned while one hears it | `loud` `low` `news` `few` `still` | a head with a good ear; the Tuner looks in |
| `rollers` | 5.5 × 2.8 × 2.6 | a road that runs on the spot between two hedges of painted tin | *the Customer* | `run` `ride` `push` `step` `round` | the Customer |
| `butts` | 14 × 2.8 × 2.4 | a lane; at its end a man, a man with a basket and a small one, of iron; a stone; a plate | what somebody declines is written down | `three` `far` `crack` `hold` `stone` `plate` | the Customer |
| `darkroom` | 5.0 × 2.9 × 5.0 | a room in a room: six doors with six locks, a chest of drawers, four steps, one lamp on a cord | it gets dark, and one sees by the thing alone | `names` `locks` `find` `behind` `steps` `asks` | the Customer |
| `pickup` | 8.0 × 3.2 × 2.0 | section 4.4 | 24 doors, each with its own lamp | `over` `shows` `wrong` `late` `tries` `back` | the Tailor's other end |
| `fixture` | .5 to 1.7 | the five things of House & Garden in people's homes | one rig, five dresses | `asked` `does` `refuses` `warns` `in` `out` | whoever is in it |

**The Customer** is a lay figure of black iron with an egg of smooth steel for a head, a felt hat, a good coat and grey gloves. It is polite, says nothing, and tries everything, in six rooms at once: two each of `rollers`, `butts`, `darkroom` (one sub-rig, K/station/customer.rs). A small card rises out of its breast pocket: THANK YOU, or AGAIN. *Used that exist:* `weigh receive strip undoer header drain unwind scullery quiet ladle cast forge exam lamps`, and whatever takes people's things from them behind the Intake. *If less can be built:* with eleven, `setter quicken corer last filer jeweller rollers butts darkroom pickup fixture`, and four that exist (`rebuild` for the fitting room, `forge` for ring fire, crab and clamps, `unwind` for the stringer, `cast` for sand and wheels) all twenty-eight can be made; there is only less to see.

**3.4 The roads**, make and option, as they stand in the table of roads (r_clockwork 3.6); after the arrow the proof; – is a stop passed
* **wheels:** cycle `setter:straight braze:frame wheeler:pair quicken:hands` → `rollers:ride` · pushcart `setter:loose braze:haft wheeler:cart quicken:hands` → `rollers:push`
* **kennel:** hound `fitting:try setter:straight quicken:walk saddler:collar` → `rollers:run` · mule `fitting:straight – quicken:walk saddler:baskets` → `rollers:run` · lookout `fitting:try – quicken:eye saddler:hood` → `darkroom:names` · sister `fitting:straight – quicken:arm saddler:bag` → `rollers:round` · linkman `fitting:straight – quicken:light saddler:hood` → `darkroom:steps`
* **arms:** sidearm `corer:talk setter:fist breech:pistol jeweller:needle quicken:finger` → `butts:three` · longeye `corer:slow setter:loose breech:long jeweller:glass quicken:eye` → `butts:far` · lash `stringer:fourteen – breech:haft – –` → `butts:crack` · clasp `– setter:loose breech:cell – –` → `butts:hold`
* **hands:** latchkey `setter:point filer:bit braze:hinge` → `darkroom:locks` · feeler `setter:point filer:thin –` → `darkroom:locks` · the four tools `setter:fist filer:edge braze:haft` → `butts:stone` · stitcher `setter:loose filer:needle braze:rivet` → `darkroom:asks` · angler `setter:point filer:hook braze:haft` → `darkroom:find` · stick `setter:straight – braze:haft` → `darkroom:steps`
* **wear:** harness `– last:back braze:rivet – –` (or `shin`, `forearm`) → `butts:plate` · rearguard `corer:talk last:skull braze:rivet jeweller:behind quicken:eye` → `darkroom:behind` · striders `– last:boot braze:hinge – –` → `rollers:step`
* **house:** doorward `carcase:niche setter:loose quicken:arm reeds:low` → `darkroom:names` · watch `carcase:post setter:fist quicken:eye reeds:loud` → `darkroom:behind` · journeyman `carcase:bench setter:loose quicken:hands reeds:few` → `butts:stone` · strongbox `carcase:box setter:fold quicken:hands reeds:loud` → `darkroom:locks` · wireless `carcase:set setter:point quicken:finger reeds:news` → `darkroom:asks`
* **lamproom:** lantern `corer:talk setter:cage jeweller:lamp quicken:light reeds:few` → `darkroom:find` · seeker `corer:talk – jeweller:needle quicken:eye reeds:few` → `darkroom:find` · teller `corer:talk – jeweller:glass quicken:eye reeds:few` → `darkroom:asks`

**3.5 Seven people, second by second** (seconds from the bell; one for each workshop; the others go by the same machines)

**A hound** (heavy; she is one from second 70 of the first stop)
* *Fitting room:* 0 the wide hand lifts her head off the salver by the collar. 7 to 62, five bodies, 11 s each: on, a quarter turn, a click. "Stand." She tries, and something stands up that is not hers. "And that?" Off again. She says what she notices, which is mostly how high it is. 62 the sixth, the one on the ticket; four bolts, and this time the hand lets go. 74 her own arms are brought and put in in front: "They're yours. That ought to help." 98 the roundabout goes on by one place and takes the five away. One of them is still lifting a foot.
* *Bonesetter:* the iron men lean apart, both arms come straight; eleven strokes; the wrists are bent back until the palms lie flat. She watches from a hand's breadth, for she is fixed to them. *Quickener:* eleven strings are hooked on, one a beat. She is told to raise her right hand, and the left hind leg moves. A peg is turned. Again. At 88: "And where are you?" "On the floor." "Yes. And what are you?" It waits.
* *Saddler:* collar, bell, plate. "Not too tight?" The strap is through already. Then she gets down by herself and walks to the lift on four feet, for nobody carries a hound. *Proof:* the Customer whistles; she runs, 18 s; it drops a glove, and she brings it, in her hand.

**A bicycle** (heavy; from second 71 of the last stop)
* *Bonesetter:* both arms in one trough, eleven strokes each. "They won't bend again. You'll be glad of that." *Ring fire:* 14 to 58 the flames go round each shoulder and round the crank; the joints go from white to brown; the frame is dipped, and for a while one cannot see her for steam. *Wheeler:* each wheel is spun before the third finger, 32 spokes plucked and tightened, and she is asked to say when it runs true. "Now." "No."
* *Quickener:* 0 her head is set on the stem; 9 eleven strings are hooked on, one a beat; from 22 the hand plucks a spoke and then a string, until the two agree: her eight notes. "Left hand." The brake opens. "Right hand." The lamp goes on. 66 "Now shut them." 71 both fists are shut round the axle; a spanner gives each one turn, and they are not asked to open again. 72 the strings are cut, one a beat; the last is the one she was speaking on. 88 "And where are you?" "In the works." "No. What are you *in*?"
* *Proof:* the Customer gets on, hat straight, and rides 22 s. It raises a finger, and she has to call out, three times, until it is loud enough for a street.

**A sidearm** (light; from second 61 of the first stop)
* *Corer:* 0 the collar shuts on the ring of her neck; nothing touches her face. 11 the plate at her nape is unscrewed, two screws, and laid in a dish. 17 "Say who you are, please, and go on until I tell you. It's so that I can hear where you are." 23 the needles come up from below, inside, one a beat, eleven; with each something stops that she does not need for talking: a brow, a lid, the corner of the mouth. At the ninth the mouth stands still and the voice goes on. 40 to 52 a turn on every beat; something gives. 52 it goes down. The light leaves her eyes and is behind her mouth, then in her neck, then in the glass, as when somebody walks down through a house with a lamp, and the voice goes down with it: the sentence begins in her mouth and ends in the basin. 61 the irises follow on two threads. The face is still turned to the door. 66 "Thank you. That will do."
* *Dark, and only hearing:* the bonesetter shuts a hand on a form, finger by finger, and asks nobody; the crab puts in a barrel; a wire goes through the forefinger; eleven pulls. The ninth is not dry, and that is how she learns what she is. *Jeweller:* an iris over the hammer. The first thing she sees is a very large eye. "What do you see?" *Quickener:* "Don't pull." "I'm not." "You are. Gently, then."
* *Proof:* the man, the man with the basket, the small one. The Customer aims at each. What she will not do is written on her ticket in pencil: *declines 2, 3*. In Kurogane she goes back to the crab for that.

**A key** (light; the hand is hers until the undoer's `Off`, and nobody's from second 14 here)
* *Bonesetter:* the hand still opens and shuts on the salver. 6 it is pulled straight; 14 the rod goes in, eleven strokes, and it stops, and then begins again, differently, as if it had thought of something else. *Filer:* forty strokes on the beat; the head holds the finger up to the light and reads out the houses. She hangs 40 m away, across the nave, and tries to hold still a finger that is not there. *Ring fire:* a ring through the thumb.
* *Proof:* six locks. It opens the ones it knows before the Customer has turned it.

**A harness** (light; nobody is in it)
* *The last:* 0 a plate from her back is laid on the iron back, wet hide over it, weights on; 9 steam; 31 the belt goes over it, to and fro, and one hears it give; 58 it has the shape of somebody who has not come yet. On the way past the salver of its owner it is held up to her for a moment. She has never seen her back.
* *Ring fire:* eleven rivets. The holes are left; a head asks each time whether they should be filled, and each time the sheet says no. *Proof:* the Customer puts it on and is shot at once. The dent stays in.

**A doorward** (heavy; from second 71 at the quickener)
* *The clamps:* four iron men push the frame shut round the ring of her neck, slowly, as a cooper shuts a barrel; she is told that it is oak. *Bonesetter:* one arm comes through a cuff in the wood, loose. The other goes to the Glove Counter, and she asks which. *Quickener:* "Open. Shut. Open." The bolt is in her hand, and there is no door to it.
* *Reeds:* "Who is it, please?" Nine times: louder, lower, not so frightened, as if one were pleased. *Proof:* the Customer knocks nine times, with nine hats. She has to know that it is the same one.

**A lantern** (light; from second 61 at the corer, as above)
* *Bonesetter:* her own hand is bent round an empty glass, and she hears it done. *Jeweller:* the glass is opened, she is put in, eyes last; for the first time she sees her fingers from the inside. *Quickener:* "Brighter. No, that's fright. Brighter." *Reeds:* her voice is made small, for one person.
* *Proof:* the lamp on the cord goes out. The Customer has lost a thimble and stands there. She finds it, and it pats the wrist that is over her.

**3.6 What is the same everywhere**
* *What is asked.* Each stop puts one question that serves the work: which hand did you write with (that one gets the fine tool); are you left- or right-handed on the stairs; spell your name (so that the plate is right); does that hurt ("No. I keep waiting for it to."); and at the harp: where are you. It counts as finished when the answer is the thing. Whoever says her name instead is done again, `twice`, and most have learnt it by then.
* *Who they are.* A basic reports each step in the past tense, correctly. A fembot asks for the looking-glass, and which side. A nandroid begs the machine's pardon, and wants to know whether it will be of use to somebody. A labourer says one word at each stop and counts the strokes. A service model asks where the wheels are, and who does the round today. Hope (M/victims.rs) makes them helpful at the first two stops; whoever hangs beside a friend asks whether the friend could be the other half of the cart.
* *What goes wrong.* The harp does not take: 4, 8, 15, 25, 40 in 100 by the core; once more, then the thing is made silent and half the fee comes back. A finger breaks, 4 in 100: it stays so, a coin less, and it is how one knows it. A frame warps, 3. The wrong plate, 2: nobody notices until Pickup, and then it is the thing that says "That's not me." The proof fails, 8: put right on the spot by whoever stands there, once; the second time the fee is paid back and it goes into the round.
* *What one can do for them.* Stand by: if somebody she likes is at the stop, the harp fails half as often and she holds still. Order her oneself. *Off first.* Buy her out of the window before four. Have her taken out again. None of it is offered; one has to think of it.
* *A visitor* may stand at every stop, speak to whoever is on the salver, and take the lever as anywhere. Watched, the machines hold each piece up to whoever it was from before they use it.

## 4. Ordering

**4.1 What the Intake shows and says.** A fifth mark: *Made into something for me* (`Way::Make`, M/bargain.rs:59; the page after r_counter 3A). Then a sheet with seven tabs, up to nine small drawings on each and one large, all of them *of this person*, in her colours, by the builder of section 0.1; under each a price and one line: "Eleven years at a till. She'd make a teller." / "It would dig. She was never strong." / "Not with these hands." Below: name on the plate (18 letters), *off first*, *left or right*, and in Kurogane *without the governor*. What it says of itself: "Nothing is paid for her. The lantern is 12 coins. What is left over belongs to the house. It takes in 85 of 100, and she is awake in it. If it does not, that is the end of her, and you have your 12 coins back." She stands beside it and reads it upside down, and says something of her own to every drawing one stops at: "Would that be outdoors?"
**4.2 Who can become what.** *Whole, with two arms:* everything. *One arm:* everything, built round it. *No arms, or none that close:* the kennels (a hound "shod"), compass, teller, rearguard, harness, boots, lash; House & Garden with an iron arm, never deft. *A head alone:* kennels, compass, teller, rearguard, House & Garden with iron arms, a lantern in a cage of iron. *A body without a head:* gloves and tools, clasp, harness, boots, lash: nobody is in those anyhow. *Off:* anything, but woken for it, unless *off first*. *Cube, plate, bar, brick:* nothing. *Fees:* 15 of the 31 pieces (four tools counted singly) cost 12 or less.
**4.3 Refusals, word for word.** The cube: "There is somebody folded up in that. We can't get at the pieces." · The plate: "That one is finished. You may sell it as it is." · No arms: "No hands came with her. This one wants a hand. The Kennels would take her as she is." · Broken fingers: "These don't shut. It would drop you." · Not the owner: "That isn't your name on the plate. Bring whoever's it is, or a paper." · One of the free: "She belongs to nobody but herself. She would have to sign, and she says no. We did ask." · Made once already: "This has been through. If you want her taken out of it, that is Pickup, and another form." · Under eighteen: "Not under eighteen." · One of the staff: "One of ours. No." · The licence is full, to townspeople: "We are at a hundred and twenty. It can be done silent, or it can be done on Thursday."
**4.4 Pickup.** On the street floor, 9 × 7 m, across from the scales, so that whoever fetches sees who is being brought, and the other way round. A wall of 24 small doors (.55 × .5 m, four rows of six), a lamp over each: dark empty, red still being made, amber ready; three stands of 2.2 × 1.1 m in a window to the street for hounds, bicycles, posts; a counter; the enamel with the licence; the Tailor's other end, on the rail that runs along all her fronts and comes out here through the wall: two sleeves, five tapes, a head with pins in its collar.
* *Handed over* (`over`, 24 s): half a ticket on the counter; it is laid against its other half, which is riveted to the thing. The lamp goes out, the little door opens inwards. The thing is set down with its plate towards you and turned round once. "One lantern. Out of 4,117. You'll find she's quite awake." The last of the eight notes. A thing that is somebody is told: "This is who it was for." *Large ones* come down off their stand by themselves.
* *Shown* (`shows`): the door open, nothing given. *The wrong half* (`wrong`): "That is half of somebody else." *No half at all:* the name on the plate will do, and a coin. *Too late* (`late`): "She went into the window yesterday. She is there until four." *Tried* (`tries`): one may hold it for a minute before one signs, and give it back; it goes into the round. *The way out* (`back`): the thing on the counter, 10 coins: express, `corer:home`, `fitting:back`, and in half an hour of playing she stands before the counter on a plain body and asks what day it is.
* *Behind the little door it is awake.* It knows the step of whoever ordered it, and taps. It hears everybody else fetched.
**4.5 How long, and how one hears of it.** Scales to undoing 8 to 10 minutes of playing (r_clockwork 3.6), coming apart 3, row, lift and proof 7 to 11: 18 to 24 altogether, that is 11 to 14 hours of the world: brought at breakfast, ready at supper. Ordered pieces go first in every row and go on at full pace when nobody is there. The ticket says what: "To be: a lantern. Door —". Until the first cut she is to be had back, fee and all. Then: "Lot 4,117 is ready. Door 7." for the player, wherever they are; the half in their bag is printed anew; the box in the hall calls the number every hour of the world's (100 s) until somebody comes. If she cannot be made (stolen on the way, let out, over): the fee back at once, and one is told which.
**4.6 If nobody comes.** The tenth day: a second card, and she is told as well: "They have been written to." After the fourteenth she goes into the window at 1.4 times the fee, for one day, and then into the round. Half a ticket without its thing is worth nothing, and says so when one shows it.
**4.7 Townspeople.** They order as they tick (M/desk.rs:164): `what_they_order`, by trade: guards and night porters hound or clasp; couriers bicycle, boots; carriers pushcart, mule; miners and builders a tool; tailors the seamstress; the old and the lame a stick; farms and last houses a watch; old couples a doorward; shopkeepers strongbox or teller; hunters the rifle, fishers a hand; doctors a sister; whoever lives alone a wireless or a lantern; whoever has lost somebody a compass. They can spend (coins − 6) × .3, so 46 coins buy a lantern. Three to five orders a day in a capital; as many again buy out of the window. When it is ready they come for it (`Aim::Call`, at the end of L/owners.rs:32), and half of them talk to it on the way home. Those who gave somebody up and now see her in a neighbour's hand say the least.

## 5. In the books

```
struct Wrought {                 // on Stack, Garment, Vehicle; of what stands about: Society.stands[number of the prop]
  kind: Kind,                    // the row, saved by its id
  of: Of,                        // A/of.rs, 36 bytes, numbers only: lot, class, model, 7 colours, holes, grade. The same in Piece.of
  parts: Vec<Limb>,              // at most 3, as they were on that day: model, casting, dirt, holes, paint, whose first
  soul: Id, off: bool,           // who is in it; 0 nobody. Put out first, or since
  name: String, plate: String,   // whose it was, and what the customer had written on it (18)
  gave: Id, by: House, made: f64, times: u8,   // who signed, which works, when, how often she has been made
  opens: Vec<House>,             // at most 6: key, doorward
  uses: u32, spoken: f64, hush: f64,           // wear; the last word it got; told to be quiet until
}
```
* *Where she is.* A: on a body, `Free`. B: `Set(prop, 0)`. C: `Rig(vehicle, 0)`. E, and B while it is carried: `Berth::Made(bearer)`, at the end of the list, read off the thing (0.1, 6) with some ten arms (r_products, limit 16): it has a bearer like `Bagged`, but it sees. `Droid.into` keeps `kind`, day, giver and parts, so that she can be put back and says what she misses; one line of `past` for every making, twenty at most.
* *One item and somebody at once.* The item is the stack: it is counted, sold, dropped, given to a carrier like any other. The somebody is the `Person` under the same number as ever: memory, ties, mood, words, everything she had. The stack knows her number, she does not have to know the stack's. Nothing of the thing is worked out for her but voice and sight. She is not on the stage, needs no food, no bed and no way.
* *Not somebody:* `soul` 0. The thing still knows whose it was (`parts[k].first`), and so does whoever knows that hand.
* *States of an order* as in r_counter 3A: signed, hung, first cut, pieces, made, tried, ready, fetched; `Order.kind`, `Order.ready`; `Step::Made(kind)` on the wall, so that whoever asks for her is told: "is a bicycle now; at Pickup, door 7". In the clockwork `It::Work` with its road (r_clockwork 3.6). A finished thing goes over as what it is, never through `as_goods` (M/shop.rs:57).
* *Size, reckoned:* 400 to 600 bytes a thing, and a person like any other. At most 60 in the round and 120 about, for each works: about as many as hang in it at any moment.
* *What the language side is told* (llm/clockwork.rs, beside `told_where_it_hangs`, :137): what she is in, which of her is in it and which is not; how she sees (through the glass, behind, not at all); who has her about them and whether they are kind; who gave her up, when, and the reason on the form, in their words; how often she has been made; that she may refuse, and what happened the last time she did; that she does not talk of it unless asked. One tool: do it, or not, and why. No other talk changes.

## 6. What it costs to build

| step | what | files | size, reckoned |
|---|---|---|---|
| 1 | record, table, door, voice, look round; berth and its arms; gates; names; look keys by number *and* record | A/of.rs, L/wares.rs, L/wrought.rs, D/of.rs new; edits in L/item, hands, handle, made, berth, clockwork, plaint, whose, bearings, water, person, rooms, fight; G/terrain.rs:702, play.rs:1787, 1850, 2069, 2298, cast.rs:1121 | 2,300 new, 500 changed; one hand, alone, first |
| 2 | shapes: `join` and one function for each of the 21 that are not bodies or makes | D/wrought.rs, one example that puts them all on a sheet, of twelve people each | 1,400 |
| 3 | lines: 220 shared, 90 own, 28 × 6 for clerk, buyers and people in the street | L/wares_lines.rs | 700 |
| 4 | the eighteen sure ones: hound, sister, lash, clasp, latchkey, feeler, four tools, seamstress, angler, stick, harness, striders, doorward, journeyman, strongbox, wireless, compass, teller | rows, props, items, garments, `fixture` | 900 and the rig |
| 5 | the ten ◆: lantern and linkman (one lamp), rearguard and watch (one look), mule, lookout, bicycle and pushcart, sidearm and rifle | G/carts.rs, W/carts.rs, L/drive/*, G/trigger.rs, L/fight.rs, A/parts | 1,900 |
| 6 | roads, letter, orders, wants, the round, window, licence; the common stroke of a row (r_clockwork 4.1, 40 lines in K/flow.rs) | M/roads.rs, M/wishes.rs, edits in M/routes, desk, shop, slips, bargain | 1,300 |
| 7 | machines: 23, of which `customer.rs` and the row's stroke are shared | K/station/* | 900 to 1,600 each, the fitting room 2,000 |
| 8 | pages: sheet, window, Pickup | U/works_order.gd, U/works_pickup.gd | 500 each |

* *Shared:* one engine for all that is somebody, twenty-eight rows in one table; one builder of shapes for picture, hand, ground, linen and door; one rig for five pieces of furniture; one Customer for three rooms; seven rows out of one function (`row(stops, beats)`).
* *Order:* 1 before all else, for without it nothing holds; 2 and 6 beside each other; then 3 and 4: from that day there are eighteen things in the world, made at a stand-in machine (K/station/plain.rs), and everything afterwards only makes it more beautiful. 5 by whoever knows wheels and weapons. 7 by five hands, first the eleven of 3.3, then the rest. By what was measured for the town works (35 machines, eight builders, a first look at each after 25 minutes, then a second round three times as long) this is two thirds of that again.
* *Before anything is drawn:* the road of each of the 28 walked in the toy from the scales to Pickup, 60 seeds; the round for 100 days.
* *Tests, as sentences:* nobody is ever in two things or in none · a thing that is somebody goes into a box, a sale, a gift, another town and back, and she remembers it · it is never joined, melted, lost from the ground or used up by a recipe · nobody under eighteen has one, rides one or was made into one · a key opens her houses and no other · she never fires at a child · whoever is attacked is not refused twice · the bicycle is at the door of whoever gave her up in the morning · the watch wakes the house before the beasts are there · every sort has five lines and no two people get them in one order · an old world opens and is the same · a hundred days, and never more than 180 speaking articles to one works, the player's own not counted · every shape fits all 103 models, one picture each.
* *If time is short, in this order fall:* rifle, lookout, pushcart, feeler, angler, striders; `stringer`, `litter`, `enamel`; the shown linen; the window's card. Never the look round, the fitting room, the corer, the round.
* *Five pictures to be right first,* by which all the rest can be judged: the paw; the light on its way down out of a face; an old man and his stick on the stairs, hand in hand; the bicycle at a strange door at seven in the morning; the window at five minutes to four.
