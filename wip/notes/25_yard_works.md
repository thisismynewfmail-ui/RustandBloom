# 25. The present scrap yard, the works, the parts trade and ownership: what is there, what must go, what must stay

Read at commit 9b61704, code only, nothing compiled or run. Paths: C=/home/user/RustandBloom/rust/crates/bloom_core/src, L=C/life, G=/home/user/RustandBloom/rust/crates/bloom_godot/src, U=/home/user/RustandBloom/godot/scripts/ui. A bare `scrap.rs:108` is in L. `Place=(u16 town,u16 lot)`, `Id=u32`. Time: HOUR=60, DAY=1440 game minutes; `Society.pace`=0.6 game min per real second (society.rs:441), so 1 game hour = 100 s, a quarter hour = 25 s, a day = 40 min.

## 1. In short

- There is no plant. A "yard" is: a queue `works.belt: Vec<(Place, Load)>` (works.rs:111), one ticket `Ask::Undo` per victim worked off on a CONVEYOR prop, HEAD_SHELF racks, and a CLIMBING_BELT + CRUSHER pair that moves things only within 52 m of the player. No stations, rails, lifts, cubes, melt. The bales are furniture (`SCRAP_BALE`), not anybody.
- One intake door: `Society::sent_to_the_yard(&mut self, id: Id, by: Id, l: Place) -> f32` (scrap.rs:108). Everybody sold, abandoned, condemned or unsold comes through it, EXCEPT the player's button "Onto the belt" = `Stage::scrap_droid` (scrap.rs:710), an instant kill by arithmetic that never touches a belt.
- One death door: `under_the_press(id, l, by, seen)` (scrap.rs:314) -> `die_before(id,"the press",by,seen)` (society.rs:2676).
- Nobody made works there: `calls_for` (made.rs:512) has no line for the yard, so all its staff are born people, at world start and later. Robot staff is new.
- Hardly anybody dies there: the racks hold 192 (Meridian) or 162 (Kurogane) heads, 8..30 sit on them, and out of sight a head goes to the press only if it is broken, fetches under 4 coins, or the racks are 95 % full (scrap.rs:295), which never happens.
- The yard has no purse: RECYCLER is `civic()` (trade.rs:16), its till is half the town's treasury (bay.rs:252). The factory is a shop with its own coins.
- Nothing anywhere clones a mind (section 8).

## 2. Data, and where it is saved

- `Droid` C/droid/mod.rs:458: head, torso:Option<Limb>, limbs:[Option<Limb>;4], own:[f32;5], owner:Id, firm:Option<Place>, berth, on, govern, price:Option<f32>, past:Vec<Past> (24, the first is kept), dread, boot, charge, away. Lives in `Person.droid` (person.rs:502), one JSON file per person; the dead stay in `Society.people` for ever because an id is an index.
- `Limb` mod.rs:191 is Copy+Eq+Hash: class, model, seat, grade 0..5 (0 broken), wear 0..99, seed, cast, soil, holes, off, mended, coat, `first` (whose when new), `soul` (of a head: who is in it). `Lump{limb,on:[Option<Limb>;4]}` :340, also Copy+Eq+Hash. A lump is carried in `Stack.lump` (item.rs:453): bags, chests, `Firm.stock`, `Stage::things`, carts. `Stack::locked()` = the ticket for a head with somebody in it.
- `Berth` mod.rs:415 {Free, Held(Id), Bagged(Id), Set(prop,place), Rig(vehicle,place)}; `Perch` berth.rs:50 (turn, by, since, quiet, mute, done, kind, seen); `Change` :441 {Lost,Fitted,Mended,Broke,Shot,Sold,Freed,Woken,Switched,Scrapped}.
- `Works` works.rs:102 with `#[serde(default)]` on the struct: stocked, jobs:Vec<Job>, next, wants:FxHashMap<Id,Want>, belt, unfelt, seen; not saved: touched, stirred, word. Saved whole in society.json as `Books.works` (C/save.rs:238, copied :430, restored :758). `Works::rename` (:126) is called by `inhabit` (estate.rs:288).
- `Load{Part(Lump),Head(Id)}` scrap.rs:42. `Job` bay.rs:76 {id,lot,who,what:Held,ask:Ask,coins,hours,left,taken,hands,stand,kind,at,yaw,slot,wake,way(skip)}. `Held{Part(Lump),On(Id,Seat),New(Id,Vec<(Seat,Limb)>)}` :52. `Ask{Mend(u8),Spray(u8),Fit(Lump),Make,Undo}` :62.
- `Want{aim,whom,seat,much,coins,since,tried}` owners.rs:53; `Aim{Mend,Fill,Swap,Sell,Buy,Hawk,Lift,Curb,Ease}` :32; `Dealt` :70. `Leave{Own,Trust,Papers,Dark,Force}` works.rs:305, sting .20/.35/.75/1.0/1.6.
- `Firm` folk.rs:29 (economy.json): owner, staff, benches:Vec<(spot,Id)>, stock:Bag (49 slots in both houses), coins, trade, had (parts that ever came in; seeds `next_in`).
- The two houses are kinds 298..301 in C/civ/own/machina.rs:28: RECYCLER 33x37, RECLAIM_YARD 27x33 (one size each); `arch::kin` maps the second to the first, `Society::arch(l)==RECYCLER` is true for both. Drawings `town_yard` :946 and `head_wall` :1524 (three galleries at y 1, 7, 13). Rooms: partsyard, crusher, rackhall, partsorting, partshop, office(s), partstore.

## 3. The life of an android, step by step

**World start** folk.rs:1314: born -> made::populate -> comedown::people_the_places -> bay::open_houses. Parts are hung by `bay::lay_out` (:995): `due`= 26-2·tier in a yard, 8+2·tier in a factory. Old worlds run the missing ones by flags (save.rs:634-645).

**Who wants to be rid of one.** midnight -> `night_of` (made.rs:992) -> `thinks_of(id)` (owners.rs:477). Not for the player's, priced, benched, fixed or bodiless ones. Per night: chance (.10·(.42-health)₊ + .02·(-like-.3)₊ + .012 if the owner has under 6 coins + .04·(uneasy-.40)₊)·(1.2-soft)·(1-like₊). Then, if health<.34, with .45-.05·means: `put_out` (:616: left in the street, nobody's); else `Want Sell`. A firm's own with health<.30: 3 % a night straight to the yard. Poor owner with a grade 4+ limb: `Swap`. Missing part: `Fill`; worst part: `Mend`.

**Going there.** `part_pull` :190 feeds `Goal::Refit` (mind.rs:316, minors never); `where_about_parts` :163: Sell goes to the factory if health>.62, else the yard; whoever it is about is told to come along and walks (society.rs:1105-1118). Arrival out of sight `about_a_part(id,lot)->Option<Dealt>` :210 (society.rs:1578; three tries); in sight `Stage::over_a_part` :892 through Step::Haggle at the counter (stage.rs:1663, counter.rs:141). `is_rid_of_them` :378: the factory takes health>=.45 with a torso into its window at worth·1.08; anything else -> yard.

**Other doors into the yard**: unsold after the ticket has sunk under 52 % of worth, ×.985 a night (bay.rs:849-869); condemned by the watch after three days (custody.rs:302); head stolen or found and sold (finders.rs:407-411, nobody asks whose it is); dark, unowned, lying in the street: 16 % a night (scrap.rs:397-405); the dead: `gather_the_fallen` (:549, nightly, parts plus an empty head into stock).

**sent_to_the_yard**, exactly: value = Σ gives_for(all parts); paid out of the till as far as it goes, to `by`, else to its firm, else into the town's treasury; leaves post, moves to the town list, role None, home = yard; Past Sold; owner 0, price None. If it can walk, `compelled`<.24 and it is out of sight: gone, free, nobody's. Else firm=yard, dread +.25(.6+neuro), fear, safety .1, tie to `by` like -.35 trust -.7, Memory Parted -.8. No torso: `onto_a_shelf`. Otherwise it is put at `entry(l)` and booked: `book_in(l,0,Held::On(id,Torso),Ask::Undo,hours .6+.35·n)`, n = parts besides the head (whole: 2.35 h, about 4 real minutes), `slot=n`.

**The bench clock** `the_two_houses` bay.rs:380, called every tick from `Society::pass` (society.rs:766), acts every 15 game minutes with catch-up; a gap over 2 days counts as one quarter. Per house `at_the_benches(l,.25)` :406, and for a yard `in_the_yard(l)`. Workers = `at_work`: staff Mechanic|Engineer|Scientist with a hand, present, at Goal::Work. `takes_up` :481 (those who paid first, then by date), `free_stand` :315 (yard: CONVEYOR only, |y-door|<2.5, one per prop), `sees_it_coming` :507. `left -= .25·deft`, deft=(.55+.9·skill)(.9+.08·tier). `gets_on` :631 -> `comes_apart(k,done)` scrap.rs:191: the next of arms, legs, torso comes off when done >= i/(n+1); Leave::Force if awake, else Dark; pieces go through `kept_or_not`. At the end `comes_to_the_end` -> `onto_a_shelf` :232: broken or under 4 coins -> belt; else a free HEAD_SHELF, else WAKING_FRAME|HEAD_HEAP, else belt; **`q.wear` is thrown away (:242), closet, trunk, bag and coins stay in the head's books**; price = `for_a_head`, charge at least .5, on.

**Sorting** `kept_or_not` :221: broken with nothing on it, or worth<.6 -> belt; else stock; if the 49 slots are full `shelve` presses it (bay.rs:799).

**The press out of sight** `in_the_yard` :265: every quarter FIRST everything still in `works.belt` of that yard is pressed by arithmetic, also while the player stands there: only what `load_up` has lifted onto a visible belt within those 25 s is ever seen. Then, with a hand present (not Keeper, Guard, Clerk), chance .10+.05·hands (max .4): the worst broken part goes on; any part if stock > due+4.

**Out at the gate** `yard_at_night` :388: up to 2 good parts to the factory at .8 of asking; up to 4 parts "by the cart", invented by `next_in` (bay.rs:965); 14 % a night a head for a street lamp or signal, 16 % one for a shop's till or terminal (cheapest one that is on with grade>=2); tickets ×.985, never under 4.

**Who buys** `would_like_one` owners.rs:768: class>=3 with none 2.2 % a night, class>=4 with one .8 %, lonely singles 1.0 %, times (1.15-1.2·uneasy); purse (coins-8)·.6. `has_one_of_them` :411 weighs a fixed taste per model, health, warmth, price; factory window first if anything there is affordable, else the yard's racks. Places buy through `a_place_would_like_one` :798 (22 % a night, window only). **There is no trade-in: nobody brings the old one when buying a new one.** Buying: `bought` bay.rs:1618 -> `sell_android` made.rs:1377 -> `give_android` :1266 (people only: an android can own nothing).

**Parts between people**: `best_buy` owners.rs:140 looks through the stock of both houses for the right sort, not broken, at a price they can pay: the poor take what is cheap, the rich what is good and of the same make. `has_one_put_on` :303: class>=3 at a factory accepts only its own make with grade>=4, else a new one is made (`one_like_it` bay.rs:290). `with_a_spanner` :676: on 2..24 % of nights somebody poor, sly or greedy gets `Want Lift` and steals a limb (`lifts_a_limb` :719, in sight `unscrew` :931); a loose part in anybody's bag becomes `Want Hawk` and is sold to the yard (`sells_what_is_in_the_bag` :454). Wants die after 40 days, three failed visits, or 9 days for an android with papers.

**Staff today**: benches Meridian 5 Keeper, 2 Mechanic, 1 Clerk, 1 Engineer, 1 Guard; Kurogane 3, 2, 1, 2, 1; besides them "labourer*2,foreman,guard" (foreman = Engineer). Only Mechanic, Engineer and Scientist work off tickets: without one the tickets wait for ever.

**Rescue today**: hardly possible. Somebody waiting for the belt has no price, so `buy_droid` says "It has been sold."; `with_leave` (works.rs:340) says "belongs to the house" unless they are held down. Carried off, they lose the bench but the ticket stays and goes on when they are in the yard again (bay.rs:418,489); neither `bought` nor `give_android` nor `free_android` cancels it, only `nothing_more_for(id)` (bay.rs:445).

**Giving away**: `would_have_it` theirs.rs:104, `hands_it_over` :129, `sets_it_free` :344; at a death `left_it_its_papers` :355 else `falls_to` made.rs:1124.

## 4. Belt and press in sight

`Stage::belts(dt)` scrap.rs:782, from `at_the_works` bay.rs:1416 each tick. Every 1.5 s the props CONVEYOR|CLIMBING_BELT|CRUSHER within 52 m (26 m up or down) are copied into `Stage::moving`; one runs if `fill`>.5 or ==GOING. SPEED .1875 m/s, slope .554, foot at x=-.95. Lies on a belt: |z|<.46 and between top-(.10+.5·long) and top+.12..27. `over_the_end` throws into a press less than 3.2 m ahead; `in_the_mouth` |x|<1.05, |z|<1, y 1.45..2.35. Things: `pressed` (metal/25 to the town's building store, SCRAP to stock). Heads: `put_into_it` :879 charges whoever last touched them within 60 s (`Lay.by`). Solid shapes: `bed_of(q,time)` :616, used by berth.rs:510.
The Undo bench in sight (bay.rs:1421-1486): walks there by itself (`over_to`), lifted across after 50 s, dropped from the bench if over 40 m away, `walks_out` (scrap.rs:176) flees for 14 s if `compelled`<.24, lies at .66 m with Act::Serviced; the fitter stands beside it with random work acts (`fitting` :1514, `bends_over` :1579). Limbs vanish and appear in stock; nobody carries them.
Handover books -> stage: `works.touched` (body or berth changed), `works.stirred` (mood), `works.word` (toast), applied each tick by `Stage::stirred` works.rs:936.

## 5. Death, law and witnesses

- `under_the_press`: skips the dead and `fate.deathless`; `seen_from_the_shelves`; Past Scrapped; head to grade 0; off; `nothing_more_for`; `die_before`. In sight then `gone_for_good` (:768) removes the body at once.
- `die_before`: died+cause; coins to heirs or treasury; off the town's list and out of custody; `by`!=0 -> `wrong_iron(Killed,..)` spark.rs:634; those with like>.3 grieve and remember Killed/Died with by=0; `all_who_knew` (:669: everybody in town who knew it, plus the owner); five random people hear of it; **a line in the town's news and in `notable`**, which is shown to the player as a toast if it is the town they are in (tidings.rs:158); estate, staff lists, `left_lying`.
- **Law trap**: a victim in the yard has firm=yard, so it is "owned"; a worker given as `by` is not the owner, so `to_be_paid_for` (whose.rs:120) makes a case of Broke against the yard's own robot whenever there are witnesses. Today it never happens because by=0 out of sight. Pass law-`by`=0 for staff and carry the hands separately.
- `seen_from_the_shelves(l,who,by)` :335: every awake head on the racks, no line of sight asked: fear (.35+.5·known)(.4+neuro) (a mere part .05), dread +.05·nerve, grief, Memory Unmade -.8 (scrap.rs:54).
- `unmade_by` :364 (only from `scrap_android`): friends hear Unmade WITH the name and like that person less.
- What a taken limb does to its owner: `felt` works.rs:393: dread +(.05+.13·bond)·sting·size·nerve, Memory Unlimbed (note = the part, so arm and arm are two memories), a journal note, tie to `by`. If off: `Works.unfelt`, told by `finds_out` when it wakes.
- Sentences: Unmade by 0 "went up the belt in ..", else "had .. taken to pieces" (society.rs:2316). Cause "the press" is asserted in tests.

## 6. Heads in the racks at world start

comedown.rs:128 `people_the_places`, own dice hash(seed,[ti,0x4EAD5]), after everybody else: yard found by `machina::unmakes`; 20..30 heads in a capital, 8..14 in a town, at most 4+.16·souls; HEAD_SHELF places only, rack by rack from `lot.entry`, 92 % each. `come_down_to` :73 is a normal `android()` with 4..26 years, `wretched`, torso taken, Past Lost, Perch since and mute, no clothes, price None, firm = that lot.
A place is known by prop number = hash(0x9A0B,[stand.x,stand.z,**index of the prop in the plan**])&0x7FFF_FFFF|1 (C/world/berths.rs:222, bay.rs:956). Heads' furniture must therefore be set down first, and a redrawn building renumbers all of it. In sight `what_holds` (attended.rs:695) finds them again by place (<.3 m), then by the same KIND within 2.5 m, else they fall out onto the ground.

## 7. The factory bench and how a new one is made

`bench_of(l)` bay.rs:222: factory best grade [3,3,4,5,5][tier]+1 if skill>.70; street benches 2..3 and rough; **a yard has none**. Player's side: `bench_parts` :1077, `mend_part` :1166, `respray` :1193, `tickets` :1238, `take_back` :1243, `call_for` :1278, `for_sale` :1292, `buy_droid` :1311, `part_with` :1209.
**Making** `begins(l, who, (class,model,coat), coins) -> Id` :578: `make_android` at the door; torso and limbs are taken off into `Held::New(id, rest)`; off, naked, the head in a WAKING_FRAME|HEAD_SHELF; ticket Ask::Make, `put_together(price)`=3+.004·price hours. `gets_on` fits rest[0] each time done>=(on+1)/(all+1) and switches the head on at done>.12 (boot 8, likes the fitter). `finished` :751 clothes it, gives it to `who` or puts it in the window. So a person exists from the first quarter hour and is built up piece by piece: exactly what a cloning station needs.
**A new person** `made::android(id,&Draft,&Clock,&mut Rng)->Person` made.rs:261 (founder genome, model, names+number, parts stamped, skills, tags, dream, dread); `Society::make_android(&Draft,at)->Id` :1243 pushes it, `grow()`, town list, `shown_round`, `next`. It throws `Society.oil`, the androids' dice. To add somebody without moving any dice copy `somebody_for` (comedown.rs:260): own Rng, `android` or `come_down_to`, push, `grow`, town list, `faces`, `noted`, `shown_round`, `next` (between two `other_dice(id)` if they can walk). Only other pushes: garden.rs:108, society.rs:2657 (birth), comedown.rs:274, estate.rs:326.

## 8. Cloning: nothing exists; what a clone needs

Nearest: `inhabit` (estate.rs:228) swaps two ids everywhere and refuses androids; its list :236-323 is the full list of fields that hold ids. `post_android` clones one record and writes the same one back.
- COPY: genome with `dev` (look seed, person.rs:704), male, culture, drawn, tags, skills, habit, dream, haunts, lore, memory, journal, outgoing ties, mood, need, crowded, stand, outlook, ink, hair, makeup; droid.head class/model/seed/cast/coat, govern, dread; `given`.
- MAP original id -> clone id inside the copy: memory.by/to/from, journal.who, haunts, lore.dread.by, outlook, `first` of its past limbs. Otherwise its own memories are somebody else's (checks like `m.to==id` bay.rs:522 fail).
- FRESH: id=people.len(), head.soul, head.first, the number in `family`, born=now, past=[Woken], owner/firm/price/berth/perch, boot/charge/on, body, coins 0, bag/hand/wear/closet/trunk empty (a weapon's `Stack.piece` is unique; a `locked` lump is a ticket), home/post/role/house/rota, follows 0, told/plan/word/plight/custody none, wanted 0, favourite false, gist: vows were made to the original, fate = `decree`, pheno None.
- Nobody else has a tie to it. `alike` (whose.rs:158) already takes one of a model for another: good for confusion on purpose.
Recommend a new file L/double.rs: `fn double(&mut self, of: Id, l: Place) -> Id`: push like `make_android`, then `Held::New(id, parts)`, so that parts already in the store can be used for it.

## 9. Money

- `Limb::worth` = price·(.42 head/.22 torso/.09 limb)·[.03,.11,.27,.50,.76,1][grade]. Model prices: basic 300..1200, service 95..1900, nandroid 1290..2600, fembot 900..3200, labour 1500..8800.
- `resale` works.rs:154 = worth one grade lower. GIVES .40, MOST .46, ASKS .86 (:144-149, const assert scrap.rs:994). `gives_for` scrap.rs:80 (+.05 if on the weekly `short_of` list, ×`tide`). `asks_for` bay.rs:1613: factory 1.05, else .86. Head on a rack worth·.72, at least 3 (:1665). Private people .36/.96 (`part_price` works.rs:631). Pawn .34. Governor turn 16, rough 9.
- A town starts with 120+260·wealth coins (society.rs:421): one whole nandroid costs the yard about 300. If `by`=0 and it has no firm, the yard's payment goes from the treasury into the same treasury: cartloads are free.
- Coins only move from purse to purse; tests add up `money()` (bay.rs:1686). `prices_leave_no_way_round` (:1974) tries every buy-mend-sell path: anything new that can be sold (cube, ingot, grafted head, clone) must be put into it.

## 10. Public surface (outside its own file; tests left out)

| function | called from | verdict |
|---|---|---|
| `sent_to_the_yard` | bay:867 custody:302 finders:410 owners:384,549 | KEEP name and meaning (intake); new inside |
| `gives_for`, `short_of` | bidding:409,557 fitter:99,111 owners:351,391,459 works:634 G/droids:977 | KEEP |
| `on_the_shelves`, `head_price` | owners:415 bay:1313 | KEEP, narrow to racks (see trap 6) |
| `kept_or_not` | owners:335..468,758 | KEEP: becomes "into the sorting machine" |
| `walks_out` | bay:1444 | KEEP, ask at every handover to a machine |
| `comes_apart`, `comes_to_the_end`, `in_the_yard`, `belts` (with `load_up`, `put_into_it`) | bay:636,691,401,1417 | REPLACE by the plant |
| `under_the_press`, `seen_from_the_shelves` | inside | REPLACE by one door `ends(id,l,station,hands,law_by,seen)` |
| `bed_of` | berth:510 | REPLACE or extend for every moving bed |
| `through_the_heap` | handle:1125 | KEEP |
| `yard_at_night` | owners:648 | SPLIT: supply, Store, sales |
| `heap_for`, `gleaned`, `gather_the_fallen` | society:969,1528,2495 | KEEP (gleaning in sight looks for PART_HEAP or PART_BIN within 26 m, stage:1652) |
| `unmade_by` | made:1406 | KEEP |
| `Stage::yard_of`, `take_from_yard`, `scrap_part` | G/droids:951,987,992 | KEEP for the Store; address by what it is, not by index |
| `Stage::scrap_droid` | G/droids:999 | REPLACE: an instruction to the intake |
| `house_in` | owners ×11, scrap ×3, theirs:79,95 bay:866 | KEEP |
| `being_seen_to` | bidding:313,403 owners:262,487,874 sayso:543,601,681,732,787 scrap:399,714 society:1244,1261,1421 theirs:64,391 | KEEP; **must say yes for everybody who is inside the plant** |
| `called_over` | stage:1934 | same |
| `till`, `from_the_till`, `into_the_till`, `left_in_the_till` | owners, scrap, bidding:333,410 society:1706 | KEEP |
| `free_place`, `sits_in`, `shelve`, `out_of_stock` | scrap, owners:326,363 | KEEP (the vault uses them) |
| `on_offer`, `into_the_window`, `asks_for`, `bought` | owners | KEEP |
| `buy_droid` | coax:932 scrap:679 G/droids:936 | KEEP |
| `racked`, `off_the_peg` | G/parts:400 carry:241 | KEEP |
| `over_to`, `fitting`, `mends_for_one`, `at_work`, `bench_of` | stage:1668 sense:1065 hands:476,1340 bidding:309,310,553 owners works:542 G/droids:818 | KEEP |
| `lay_out`, `open_houses`, `put_together`, `is_house` | folk:994,1319 save:644 G/droids:904 works:632 | KEEP |
| `works.belt` | scrap only (and two tests) | REPLACE; keep it readable for old saves |
| `works.jobs` | bidding:448 owners:165,191,194,212,905 works:675 G/droids:560 | KEEP for the factory |
| `works.touched/stirred/word` | also custody:193,281,292,585 owners:435 | KEEP |

## 11. Tests that hold it as it is

- scrap.rs: :1025 intake to shelf (4+ stages, awake all the time, 3+ Unlimbed memories, 3+ pieces in stock, price on the head; an ungoverned one is gone); :1073 buying a head; :1106 `scrap_droid`; :1129 the racks see it; **:1165, :1196, :1251 need CLIMBING_BELT and CRUSHER in every yard's furniture and heads dead in under 22 s and 30 s**; :1328 sixty nights without coins out of nothing; :1378 gleaners, strays, the fallen.
- bay.rs :1721..:2038, :1974 above all. works.rs:1404 (a `Job` literal with every field; rename). owners.rs:1029 (money adds up), :1298 forty days. comedown.rs:332: 20..=74 heads in a capital, 10..=31 in a town (counts `Berth::Set` with `perch.kind`), **those with a perch and no ticket are one unbroken run, and after them come only people with a ticket (:374-376)**, 90 % of yards have a rack with 4+.
- finders :856..:988; bidding :857, :966 (HEAD_SHELF opens page 1, CRUSHER page 2); fitter :140,:160; custody :797; theirs :715..; berth, attended :838.
- made.rs: `in_order` :1745 (soul==id, in exactly one town list, home set, owner or firm, never both); :1781 the born are the same people as without androids; :1883 on foot <=37 % of people, all but racks <=64 %, per people .42/.52 (somebody with a `perch` or a ticket is not on foot); :1960 sixty days: number on foot within 25 %, **fewer than 5 % of those alive on day 0 may die**.
- save.rs:778 (jobs, wants, belt, unfelt come back; 60+ parts hang in the houses), :1009 old worlds.
- machina.rs: :1794 number 298; :1883 light; **:1913 7..18 benches, each somebody's, 2 Keeper, 2 Mechanic, 1 Clerk, 1 Engineer, 1 Guard**; :1938 every room walkable to 86 %; :1967 a 3 m android reaches 16 squares of rooms "partsyard" and "crusher"; :1998 heads' furniture first, 40+ places, 4+ pegs, 4+ heaps; :2016 nothing floats, no two solid props in one place; :2061 two ground plans at least; :2077 mirrored. Several look rooms up by name.
- Godot: drill_droids.gd `_yard` :412 (hot spots y/0, p/0, t1, buy, t2, belt twice -> dead), drill_palms.gd:173, soak.gd:186, studio_windows.gd:12 find the lots by "recycling centre" and "reclamation yard". C/../tests/docs.rs checks the pages; tests/bridge.rs the EDITION string in game.gd:6 and G/lib.rs:43, which changes with every `#[func]`.

## 12. What the screens show and offer

- U/yard.gd (tabs Parts, Heads, The belt; reads again every .7 s): buy a part `yard_take(lot,index)`, sell from the bag `yard_sell(lot,slot)`, what the yard is short of, choose a head behind glass, talk, look it over, take it away `showroom_buy(lot,{id})` + `droid_lift`, "Onto the belt" twice over `yard_belt(lot,id)`. Lists everybody owned who stands within reach (`with`).
- U/works.gd (Mend, Spray, Plate): works_finds, works_mend, works_spray, works_back, works_call, works_turn; who is on the bench. U/showroom.gd (Here, and to order): showroom, showroom_buy. U/droid.gd: parts by dragging, bids, switch, cell, sell (`droid_sell` -> `sell_off` -> `part_with`), free, rename. F6: droid_make, droid_tweak. Base page droid_page.gd (`_glass_for`, `_sit`, `_twice_over`), cards droid_card.gd.
- G/droids.rs: works_finds :815, showroom :886, yard :948, yard_take :986, yard_sell :991, yard_belt :996, droid_make :1019, droid_tweak :1070. `house()` :551 reports `till`=f.coins: wrong for a yard, whose till is the treasury.
- From the world: `Stage::opens(&Prop)` bidding.rs:517 -> `Then::OpenYard{lot,page}` -> G/play.rs:491 -> game.gd:658. "Yard" is also the town's store of building stuff (yard.rs, TownState.yard, `Upshot::OpenYard(u16)` talk.rs:923).

## 13. Who else knows of the yard

attended.rs:197 (heads waiting in an `unmakes` lot lose safety); clockwork.rs:686,696 (within 34 m),760,1039 and Cog::Yard, cogs.rs:411-415,888,1646,1784,1855; llm/clockwork.rs (dread>.65: "terrified of the yard: of the belt, the bins, and being sorted"); council.rs:306; yard.rs:222 (makes metal .7, fine .1); folk.rs:285,405; society.rs:328 (uses Shop, Charge); arch.rs:153; ward.rs:140; lately.rs:459-483 (every town and capital of METRO and KURO has both); bearings.rs:222; fitter.rs. Docs: androids-parts, -places, -carried, -windows, androids, economy.

## 14. Traps

1. JSON maps with tuple keys fail: keep `Vec<(Place,..)>`. No NaN. `Limb`/`Lump` are Copy+Eq+Hash: new fields must be integers, and must go into `Limb::key()`/`Droid::key()` or the picture is not rebuilt.
2. A person keeps 48 memories, 90 ties, 420 notes (person.rs:594-632); the same deed by and to the same people within 90 minutes is one, except Unlimbed. Thirty racked heads each remembering every death forget their whole lives in two weeks: one memory a day with a count, and full ones only for those they knew. The same for 20 stations on one victim.
3. Dread saturates: five limbs by force already take it near 1. Scale per station.
4. Every death writes news, is shown to the player, and tells five random people with `self.rng` (so everybody's dice shift): strangers off a cart need a quiet end.
5. New dice only (`hash` with an own tag, `daily` works.rs:1006, `other_dice`), never `self.rng`: nobody who was born may lead another life because of the yard; at world start `the_same_people` (made.rs:1781) checks it.
6. `on_the_shelves` (:89) does not ask in WHAT they sit: a head working in the yard's own till, terminal or signal (firm=yard, owner 0) is on sale and can be pressed.
7. `fixed()` berths recharge the cell and count as being at work (made.rs:69-81), and `thinks_of` skips them.
8. A yard run by robots only: `rank_with` (sayso.rs:132) gives whoever was made no say over anybody, so their orders do nothing; `vacancies` (society.rs:2866) hires a human wherever no human is on the staff; `Firm.owner` is never an android, and with owner 0 `where_they_buy` (finders.rs:227) does not find the yard and `landlord` lets the player take anything.
9. `free_stand` believes that everything is within 2.5 m of the door's height. `counter(l)` (stage.rs:1810) takes the first counter it finds: Intake and Store must be told apart by `Spot.room`.
10. Old saves: lot size, `entry` and `spots` come from towns.lz4 (C/civ/atlas.rs:240-263), not from the new drawing, while benches and posts point into `spots` by index. The building itself is drawn anew from `order` (w, d as saved: 33x37, 27x33).
11. `yard_take` by index buys the wrong thing if stock changed since the last look.
12. Sleeping, or moving the clock: `let_pass` (stage.rs:1055) takes everybody off the stage and runs the books; the plant must arrive at the same state.
13. "machine" is forbidden in androids' lines (tests). Under 18s: `Person::adult` before anything here.
14. `put_android` drops the errand, enters the roll and queues a new one (made.rs:1430): call it once at a handover, never each tick; carried bodies are moved by writing pos, yaw, stance, seat, act as bay.rs:1480 does.
15. `Land::raise` keeps 640 drawn buildings, so `furniture()` is cheap when warm but walks all props: cache stations as `places_in` does (finders.rs:359).

## 15. How to add one

- **Saved plant state**: a field in `Works` (struct default, nothing in save.rs changes), `Works::rename`, the literal in works.rs:1404, the comparison in save.rs:925.
- **A new Berth variant** (saved by name, so old saves are safe): mod.rs:415-437; berth.rs:109-126 (Roll), 151-178, 249-263, 350-435, 463; society.rs:815; made.rs:69-101,1507-1514,1626; attended.rs:53,80,113-122,173-186,671; bidding.rs:448-464,494; clockwork.rs:309,352,440-452; finders.rs:46-93,489; works.rs:951-968; bay.rs:311,321,824; scrap.rs:93; scrawl:142; whose:503; porter:43; aboard; llm/clockwork:115; G/droids.rs:504, G/parts.rs:650, G/sim.rs:171. comedown's test counts only `Set`.
- **A new Aim**: enum, `where_about_parts`, `about_a_part`, `part_pull`, whoever sets the Want (`thinks_of`, `would_like_one`), the words in `Dealt.what`; in sight the goal's script (stage.rs:1663) and `over_a_part`. **A new Ask**: `finished`, `gets_on`, `sees_it_coming`, `Job::label` works.rs:992. **A new Change**: mod.rs:441, bidding.rs:572. **A new Deed**: `weigh` and `verb` person.rs:121,161, `tell` society.rs:2270, `price` in law.rs if it is a crime.
- **Androids on the staff**: a line `RECYCLER => &[(Role::Labourer,n,w),(Role::Guard,..)]` in `calls_for` moves who gets which android elsewhere in the world; better an own pass with own dice after `open_houses` using `assign_android(id,l,role)`.
- **Furniture**: end of `props!` (props.rs:1383), ledger/furniture.txt, berths.rs tables, fitter.rs, `opens`. **A page**: extends DroidPage, SCREENS game.gd:7, drill, soak, studio lists, docs.
- **Old worlds get a new drawing**: in `atlas::read` take `town::inspect(&order, stand)` (C/civ/town.rs:1526) for the two kinds instead of the saved spots, entry and mass; then clear and refill `benches` and `post.spot` of those lots.

## 16. Does the planned backbone fit?

Yes, with these changes.
- `bloom_mill` beside `bloom_arms`: right. It has been begun (uncommitted, kit/shapes/rig/body/paint; no score yet) and takes a `Body` of joints, not a `Droid`: keep that. Its names Body, Held and Lump clash with med::Body, bay::Held, droid::Lump.
- Score stateless in t: right, and `comes_apart(done)` proves it: what is off follows from progress and can be applied twice without harm. But t must be the job's PROGRESS, not the wall clock (stopping, sabotage, skipping hours, saving in the middle). The cues must be a list the core can ask for (`cues(kind,option,seed,body)->[(t,Cue)]`) and must be carried out in `Society` in both halves; the stage only shows them.
- One integrator `run(plant, until)` with `plant.seen`: called every tick for yards in sight, every quarter for the others. That replaces the 25 s steps and the arithmetic drain in front of the player with one rule.
- Tokens (real ids and Lumps) live in the books; the stage only places bodies, as `at_the_works` does, and needs `Person.at/yaw` kept right, because `as_it_was_put` puts them back there. `put()` ones are embodied without limit (stage.rs:981); walking androids only 30 at once.
- A crushed android is a state of the Droid and of the Lump, not a prop: e.g. `pressed: Option<Pressed{form:u8,size:[u8;3],seed:u32,turn:u8}>` with serde default; parts stay on with grade 0, so `go()`==Not and it is prone and portable under 110 kg; `tumble::Stone`, `Lay`, `form` and the key must know it.

## 17. Questions the design must decide

1. **Is the cube alive?** Yes: as long as the head has grade>=1 and is on. Only furnace, shredder or a crushed head ends it, all through one door. It is the point of the request, and keeps deaths few.
2. **Where do 20 stations get their victims?** The world alone sends one every few days per town (estimate, not measured). Seed each plant at world start with 10..16 real androids spread over the stations, inside `people_the_places` (test :376), with a perch, and fewer where few people live (all androids but racks must stay under 64 % of the people, and it already takes 4+.16·souls for heads); let carts bring at most 3 a day as real persons (`Draft{wretched:true}`, by=0, no firm: costs nothing), only in the town where the player is; elsewhere parts as today.
3. **How do they end?** Mostly as heads in the vault, grafts, cubes and parts; the furnace for those off the carts. Then the sixty-day test holds, for it counts only those alive on day 0.
4. **Time.** Station hours = seconds/100. 20 stations of 20 s plus the rails are 5 to 8 game hours, 8 to 13 real minutes per android; run several at once.
5. **Where is it saved?** `Works.plants: Vec<Plant{lot,seen,stations,tokens,rails}>`; prop `fill` only mirrors a station's switch.
6. **The player's belt button.** It becomes an instruction to the intake ("for the press"), can be taken back and interrupted; pay as now.
7. **Trade-in.** New `Aim::Trade`: owners of a worn one with the money for a better one go to the factory with it (`where_about_parts` returns the old one as companion), choose as `has_one_of_them` does with the old one's value added; the old one becomes the factory's (owner 0, firm=factory) and is sent at night with the existing `sent_to_the_yard(old,0,yard)`, which pays the factory. About 60 lines.
8. **The yard's money.** Leave it the town's, but cap a day's buying at a tenth of the treasury, or a few sales empty a town.
9. **Belongings.** Strip wear, closet, trunk, bag, hand and coins at a station into the Store's stock (clothes as `Stack.wear`, item.rs:438), to be bought and worn by others; today they vanish or stay with the head. 49 slots are too few: a bag of its own for the Store.
10. **Who is a clone?** A real copy that believes it is the original until told: ids mapped, own number, no papers but the yard's. The original keeps its memories and gets one of watching.
11. **Staff.** Robots of the yard's own (own pass, own dice), a born keeper at the Store's counter for the law and the till, by=0 for the law.
12. **Racks.** Keep HEAD_SHELF as the kind for the vault's places (new look): then saved heads, `on_the_shelves`, finders and tests go on working.
13. **Kinds.** Redraw the two; no new kinds and no other size: every old world then has the new house, going up and down on 33x37 and 27x33: today 40 and 44 high and 5 deep, elsewhere 168 high (crown.rs:3224) and 20 deep (deep.rs:2066) are in use.
14. **Old worlds.** A flag in Books like `heads`; at open: fresh spots, Undo tickets and `belt` become tokens at the intake, heads are seated again by kind.
15. **What people hear.** Deaths of strangers as one line a day; those of people somebody knew as now.
