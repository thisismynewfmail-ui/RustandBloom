# What `table` has added to the kit, and what of it the bridge and the animator have to draw (29 December; kept up by `table`)

All of it is in `bloom_mill` alone, every field has a default, and no machine there is says any of it: until somebody draws it nothing looks different.

## 1. Somebody in two halves (`Held.apart`, `Score::parted`)
`Held.apart: Option<Affine3A>`, in the machine's room: the end of the neck of their head, which is not on them any more and is theirs. Everything else in the same `Held` goes on being said:
* **of the head:** `sees` (from where the head is, not from the trunk), `mask`, `fight`;
* **of what is left:** `seat`, `pins`, `floor`, `sits`, `bent`, `palm`, `fist`, `numb`, `fold`; and `fight` as well, for as long as it is not numb it lives and does what the head wants.
That is what `Parted` in `milled.rs` is already. Do as if `(Part::Head, apart)` stood in `Milled::off`, with these differences:
1. The trunk is not dead: give it `fight` of the `Held` (with `sees: None` and no mask) and let `numb` do the rest; its hands do not go on shutting by themselves (`late`) as long as `bent` says anything of them.
2. `Pieces::body`: the joints are those of the trunk (`J::Neck` too: where the head was on); only `J::Head` and `J::Face` are those of the real head, where it stands.
3. A job may begin like that (every machine on the right wall but the usher): then nobody was whole a picture ago. Head and rest come from what lies on the table (`It::Work`), `long_ago` holds.
4. The rest may be somebody else's, or nobody's; the cup may be empty (`Job.has` without the head: then `apart` is `None`), the chair as well (`has` without the trunk).
`Score::joins(who, t)`: from then on the head is on somebody again (`fitting`): the head goes on standing in `apart`, at `J::Neck` of the second one in the score, until `Deed::Fit(0)`; from that second she is the second one, and the first is a trunk that nobody is in.

## 2. A hand that is shut joint by joint and stays so (`Held.bent`, `Score::bends`, `shuts`, `pose_left`)
`Held.bent[side] = [elbow, wrist, fingers, thumb]`, degrees, each `None` as long as nobody has said it; goes before `fist` (which is fingers 88, thumb 40 at 1). In `anim/held.rs`: fingers `rz(-side * deg)`; thumb `rz(-side * deg) * ry(side * 30 * deg / 40)`; the wrist `rz(-side * deg)` on the hand as it lies otherwise (towards the palm; below nought back); the elbow only as far as the wrist is not pinned.
When the arm comes off it goes on holding: for the n-th thing `s.limb_of(n).map(|l| s.bent(l, t))` says how, and `Shed` goes there and not to `slack`. `s.share_of(n)`: how much of the limb it is (`All`, `Lower` = forearm and hand, its place is the elbow; `Upper` = to the elbow; `Hand` = a hand's breadth over the wrist, its place is the wrist).
`s.pose_left()` when the score is done is what goes on the page (`Wrought.pose`, `[[i16; 4]; 2]`).

## 3. How a hand lies (`Held.palm`), and that somebody sits (`Held.sits`)
`palm[side] = Some((way, much))`: the palm is turned that way, by the forearm, so much of the way. With `Vec3::NEG_Y` and a wrist pinned on a table the hand lies flat on it.
`sits` 0 .. 1: the thighs go out level before them, knees and ankles together, the skirt over the knees as in the street (`Stance::Sit`): `under_the_hem` in `held.rs` lets a thigh go only 18 degrees ahead, and so nobody in a dress can sit on a chair in a machine as it is.

## 4. Somebody who goes by themselves (`Held.goes`, `Score::goes`, `paces`)
`Goes { at, gait, speed, gone, strides, sits, falls }`: nothing holds them, they stand on `at` (y up, looking along -z) and the ground comes towards them. The animator needs nothing new for it but to be left alone: `held_by(None)`, stance from what they are, and let them walk in a world of their own: `Drive.pos` = where `at` is plus `gone` metres ahead, `vel` = `speed` ahead, the ground level at `at`; and the node is drawn `gone` metres further back. `sits`, `falls`: `Stance::Floor` or its like, and down on one side.
`Held.has: Option<u8>`: what there is of whoever that is, if it is not what the job says: a body that has no head yet.

## 5. What is being made (`Score.work`, `Score::making`)
`score.work = Some(n)`: the n-th thing is what is being made here. `Frame::things[n]` is where the root joint of its first part is, and it goes from there along -y, as a limb does (`loose_as`). The game draws `shape(&Wrought, step)` there; `Deed::Serve(n)` takes the next step.

## 6. Places on every table
`cradle.zinc` (0.34 x 0.072 m, looks to the hall): number, road, name. `cradle.sheet` (a part, 0.15 x 0.21 m, lying): the Tailor's copy. `cradle.felt`, `cradle.cup`, `cradle.hook0`, `cradle.hook1`.
For whoever draws tables on their way: make `cradle`, option `rides`; its origin hangs `cradle::UNDER` (3.05 m) under the rail; `cradle::on_the_way(tall, has, fight, sees) -> Held` says how whoever is on it is held, in its own room.

## 7. What a score of the right wall may say that no other does (18:35)
* **`Job.option` past the last one** (255, say): the table stands here for the stroke and nothing is wanted of it (the `-` in 3.4 of 73). Every machine of mine then looks at whoever sits there, and lets the table go again. `Job.much` = so many beats it is to stand (0: twenty).
* **`Job.kind`** = what is being made (`cradle::kind_of("hound")`, 1 .. 23). **`Job.place`** = the stop on its road, which `Deed::Serve(n)` says. **`Job.temper`** 1 .. 7 (0: thrown). **`Job.asked`** 0 the house, 1 whoever has signed stands at `Job.at`, 2 they were going to come.
* **`Job.many`** = `cradle::with::` HEAD_OFF 1, REST_OFF 2, HEAD_ON 4, BLANK_OFF 8, BOTH 16 (both arms are wanted though one makes a thing by itself: road 7, two hands to a table), LEFT 32.
* **Beats** are those of the scores, 1.1 s, as everywhere (`score::BEAT`); the house draws the job out (`Pulse::slow`). Beat 0 = the table stands = beat 8 of the score. After the last thing is done a machine takes 1.4 beats to clear the table, and the table 4 to be gone.
* **`Voice::Head` where nobody is built in** (clasp.a .b .c .h, all ushers, round): then whoever stands next door says it (Voice::Staff), out of the lines for `Head`. One condition in `talk.rs`, where `Voice::Head` finds nobody.
* **`Voice::Owner`** is new: whoever has signed for whoever is in it, and stands there (the guest of that lot). Nobody there: nothing is said.
* **An `about` that begins with `=`** ("=one", "=what are you called", "=open") is said as often as it comes, also twice within five minutes: numbers, commands, a question that is always the same. One condition in `pick`: `about.starts_with('=') || !said(..)`.
* **`Voice::Second` at the crossing** is she herself, out of the brass on the cloth and no longer out of the cup: to be heard from `brass` (a part), a third as loud. There is no second token.
* **Whose things:** what a machine takes off her, `Off(part, n)`, is hers as everywhere. **`Fit(n)` where `score.work` is some** means: that thing has become part of what is being made; it never goes back on her. At the fitting `Fit` of her head means that she is the second one from then on (`Score::joins`); `Off(ArmL ..)` after that is said of what sits at the table, and `Fit` of that arm of the new body.
* **At the ushers** the table with her leaves by `out.0` (`Pass(0)`), the empty frame by `out.1` (`Frame(1)`). Whoever is had back leaves by `out.1` (`Pass(1)`), and the empty table by `out.0` (`Frame(0)`). At `usher.c` what she was in is `Out(n, 1)`, the fall. The table comes in there by `in.1` (`usher::LIFT`), at `usher.c` by the gate of the frames.
* **At the crossing** the empty head leaves by `out.2`: `Off(Head, n)`, `Out(n, 2)`.
* **At the round** there may be a rest under the cloth (`REST_OFF`): `Take(255)` while the table is drawn up.

## 8. Places somebody may paint
`cradle.zinc`, `cradle.sheet`, `cradle.words` (black house) · crossing: `lens` (her iris, .88 across), `sheet` (one of her days, 1.0 x 1.7, on `day0` .. `day4`: hide those while the real one stands there; when, says the size of that part), `likeness` (whoever signed, .23 x .30), `brass.eye` (a part: her iris, .056 across) · usher: nothing.
Without it there stands something of ours, painted in the crate, so that no place is ever empty.

## 9. Since 21:00
* **Nothing at the table goes twice in the same way** (`cradle_asks::goes_wrong`): the light gutters, a hand comes out from under its strap and feels for the head that used to be there or holds on to the other arm, the cup nods, heels drum, a lead arcs at the collar, what sits there goes over forwards. All of it is said with pins, bends, lamps and parts, as everything else is: nothing new has to be drawn. Which of it, goes by the seed and by how she takes things.
* **`round`, "Nine metres out":** the way she flies may now go to the street first or to the fire first (by the seed); it stays within x -4.0 .. +3.4, y 0.9 .. 8.1, z -11.3 .. -1.7 of the machine. Keep that clear in front of the box, as far as the house can.
* **`crossing`:** which of the five pictures stands on the sheet for which day goes by the seed (`day0` .. `day4`: the one whose size is not nought); the eleventh is always the scales (`day4`). Whoever paints the real days hides ours and goes by that.
* **What is made, drawn at `Frame::things[score.work]`:** the drawings of `pages` begin at the shoulder; move them back by `cradle::below_the_shoulder(kind, upper, fore)` along +y (0 for a whole arm or none).
* **A head on another body** (`goes`) turns up to 63 degrees and nods, as on a neck; `Body::at(J::Head)` says how.
* **`Job::many` LEFT (32):** throw it by the seed, one time in three, where they have both arms and the sheet says nothing about it: then two of a kind that are made one after the other differ in the hand. `grip`, `open`, `blade`, `pinch` and `bolt` of the clasp go by it (a deed `Off(ArmL, n)` instead of `ArmR` says so).
* **`Now::clocks.empty`** says more than it did: below nought (somebody is in it) it is minus one minus the seconds nobody had been in it before that job. Machines with a table begin to practise only three seconds after one has gone, and by this know that they have not been at anything.
* **`Held::elbows`** (0 .. 1): elbows go up and out while somebody leans over the table. If the bridge fills a `Held` by hand and not by `Score::held`, 0 is right.
