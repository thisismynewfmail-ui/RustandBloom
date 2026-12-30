//! The ways of the great works, one by one, as they were measured when the house was drawn: `metres in Meridian|metres in Kurogane`, or one number where both are the same. Nothing is decided here; how it is read,
//! and what it means, stands in `plan_great.rs`. As long as nobody has laid them they are as long as is written here.
//!
//! In a chain every way lies between two joints and is called after the one at which it ends. `@strip.a` is the switch before that station and `strip.a@` the one behind it; on the river `cup@exam.b` and
//! `exam.b@cup`. Where something falls or rises with a wall there are three numbers with a stroke between them: out to the edge, down or up, and in again.

/// Rings, and the loop under the square: what they are called, and from joint to joint once round.
pub const RINGS: &[(&str, &str)] = &[
    ("ring7", "R7.a -1.81|1.22- R7.w -1.51|1.32- R7.rise -7|4.82- R7.cross -44.2|45.72- R7.square -6.17- R7.back -3.4- @strip.a -7.14- strip.a@ -0.8- @strip.b -7.2- strip.b@ -0.8- @sorter.a -7.2- sorter.a@ -0.8- @sorter.b -7.2- \
        sorter.b@ -0.8- @interview.a -7.2- interview.a@ -0.8- @interview.b -7.2- interview.b@ -0.8- @hang.c -6.8- hang.c@ -2.8|2.18- R7.a"),
    ("square", "R7.square -41.17|33.17- @gills -8.6- gills@ -1- SQ.express -122.71|130.71- R7.back"),
    ("great", "G.rise -17.62|24.57- G.p4 -4.95|8- G.p3 -5.43|5.68- G.p2 -6.61|7.96- G.p1 -24.23|3.58- G.dn -12.68|52.86- G.up -37.12|5.06- G.rise"),
    ("small", "S.rise -24.73|2.42- S.up -8.16|2.02- S.dn -8.95|36.44- S.skip -14.55|2.76- S.drop -25.25|34.76- S.rise"),
    ("floor", "F.drop -7.03|12.23- @press.w -5.8- press.w@ -3.2- book@ -2.2- @cuber.a -5.6- @book -1.2- cuber.a@ -1.2- @cuber.b -6.8- cuber.b@ -1.2- @mangle -3.4- F.out -54.4- @press.e -6.6- press.e@ -11.23|6.43- F.express \
        -12.6|12.2- F.drop"),
    ("ring0", "Q.over -4- Q.down -3.13- @crossing.d -6.81- crossing.d@ -1.6- @proof.a -13.4- proof.a@ -1.8- @proof.b -7.2- proof.b@ -0.8- @round -7.2- round@ -0.8- @graver.a -7.2- graver.a@ -0.8- @graver.b -6.6- graver.b@ -2.6- \
        @pickup -3.66- pickup@ -0.8- Q.hang -3.8- Q.south -5.4- Q.34 -8- Q.42 -8- Q.50 -8- Q.58 -9.9- Q.68 -7.5- Q.over"),
    ("river", "broker@cup -124.16- cup@exam.b -1- exam.b@cup -32.8|34.8- cup@copyist -1- copyist@cup -11.5- header.d@cup -9.33- header.c@cup -9.33- header.b@cup -8- header.a@cup -7.5- cup@headline -1- headline@cup -8|10- cup@exam.a \
        -1- exam.a@cup -7- cup@wipe.a -1- wipe.a@cup -41.65- cup@quiet -1- quiet@cup -47.45|49.45- cup@wipe.b -1- wipe.b@cup -103.27|105.27- cup@old -62.27- cup@wipe.c -1- wipe.c@cup -139.1|143.1- cup@graft.b -1- graft.b@cup \
        -8.5|10.5- off.saddler.c@cup -7.5- cup@graft.a -1- graft.a@cup -7- cup@crossing.a -1- crossing.a@cup -8.33- cup@fitting -1- fitting@cup -8.63- cup@crossing.b -1- crossing.b@cup -6.7- cup@crossing.c -1- crossing.c@cup \
        -7.5- off.clasp.g@cup -125.46|127.46- crossing.d@cup -0.8- cup@rebuild.a -1- rebuild.a@cup -118.26|99.46- weigh.a@cup -57.96|60.76- broker@cup"),
];
/// From a switch into a station beside a ring, and out of it again: metres in, metres out. People in frames; and tables, along the proving floor.
pub const SIDINGS: &str = "\
    strip.a 6.8 3.26 ; strip.b 3.26 3.26 ; sorter.a 3.26 3.26 ; sorter.b 3.26 3.26 ; interview.a 3.26 3.26 ; interview.b 3.26 3.26 ; hang.c 3.26 3.16 ; gills 2.02 1.43 ; press.w 5.06 5.13 ; press.e 5.46 5.06 ; \
    book 5.21 2.56 ; cuber.a 10.93 10.94 ; cuber.b 10.93 10.94";
pub const SIDINGS_0: &str = "\
    crossing.d 3.91 3.07 ; proof.a 3.14 3.07 ; proof.b 3.07 3.07 ; round 3.07 3.07 ; graver.a 3.07 3.07 ; graver.b 3.07 2.93 ; pickup 6.49|4.06 3.62|6.51";
/// The river of heads has a way over the gallery to every station that wants one, and back: both as long.
pub const SPURS: &str = "\
    exam.b 6.82 ; headline 6.82 ; copyist 6.82 ; exam.a 6.82 ; wipe.a 6.82 ; quiet 6.82 ; wipe.b 6.82 ; wipe.c 6.82 ; graft.b 6.82 ; graft.a 6.82 ; crossing.a 6.82 ; fitting 5.49 ; crossing.b 6.82 ; \
    crossing.c 6.82";
/// What moves with the walls: four piers, four rows down, seven roads up. The ways of a row are called after the storey they leave (`row1.14`), the first of them is `row1.in`; the last of a road is `road1.end`.
pub const WALLS: &[(&str, &str)] = &[
    ("pier1", "P1.14 -0/7/0- P1.7 -0/7/0- P1.0 -0/7/0- P1.-7"),
    ("pier2", "P2.14 -0/7/0- P2.7 -0/7/0- P2.0 -0/7/0- P2.-7"),
    ("pier3", "P3.14 -0/7/0- P3.7 -0/7/0- P3.0 -0/7/0- P3.-7"),
    ("pier4", "P4.14 -0/7/0- P4.7 -0/7/0- P4.0 -0/7/0- P4.-7"),
    ("row1", "P1.-7 -0/7/6.32- undoer.a -6.45/7/6.45|8.42- header.a -6.45/7/6.45|8.42- drain.a -6.45/7/6.45|8.42- lamps.a -6.45/7/6.45|8.42- unwind.a -6.45/7/6.45- jaws"),
    ("row2", "P2.-7 -0/7/6.45- undoer.b -6.45/7/6.45|8.42- header.b -6.45/7/6.45|8.42- drain.b -6.45/7/6.45|8.42- lamps.b -6.45/7/6.45|8.42- unwind.b -6.45/7/6.45- shredder"),
    ("row3", "P3.-7 -0/7/6.45- undoer.c -6.45/7/6.45|8.42- header.c -6.45/7/6.45|8.42- drain.c -6.45/7/6.45|8.42- lamps.c -6.45/7/6.45|8.42- unwind.c -7.36- E3"),
    ("row4", "P4.-7 -0/7/6.45- pull -6.45/7/6.45|8.42- header.d -6.45/7/6.45|8.42- drain.d -6.45/7/6.45|8.42- unwind.d -6/7/0- E4"),
    ("road1", "seat.1 -6.66|8.64- husk.a -6.45|8.42/7/6.45- last.a -6.45|8.42/7/6.45- last.d -6.45|8.42/7/6.36- fitting -6.58|8.51/7/6.45- clasp.a -6.45/7/6.45- saddler.a -6.45/7/0- Q.34"),
    ("road2", "seat.2 -2.4/7/6.45- clasp.b -6.45|8.42/7/6.45- husk.b -6.45|8.42/7/6.45- last.b -6.45|8.42/7/6.45- crossing.a -6.45|8.42/7/6.45- saddler.b -6.45/7/6.45- rasp.c -8.7- V7"),
    ("road3", "seat.3 -2.4/7/6.45- husk.c -6.45|8.42/7/6.45- last.c -6.45|8.42/7/6.45- clasp.c -6.45|8.42/7/6.45- graft.a -6.45|8.42/7/6.45- parlour -8.7- V14"),
    ("road4", "seat.4 -2.4/7/6.45- husk.d -6.45|8.42/7/6.45- clasp.d -6.45|8.42/7/6.45- harp -6.45|8.42/7/6.45- saddler.c -8.7|10.7- V21"),
    ("road5", "seat.5 -6.46|8.46- clasp.e -6.45|8.42/7/6.45- rasp.a -6.45|8.42/7/6.4- crossing.b -6.53|8.47/7/6.45- rasp.d -6.45/7/6.45- saddler.e -6.45/7/0- Q.42"),
    ("road6", "seat.6 -6.46|8.46- clasp.f -6.45|8.42/7/6.45- crossing.c -6.45|8.42/7/6.45- saddler.d -6.45/7/6.45- rasp.e -6.45/7/0- Q.50"),
    ("road7", "seat.7 -6.46|8.46- clasp.g -6.45|8.42/7/6.45- rasp.b -6.45/7/6.45- clasp.h -6.45/7/0- Q.58"),
];
/// All the others: sort and metres a second, and then each with its name, from where to where, how long, and its floor; `cap3`: no more than three at once, though there would be room; `table`, `both`: for tables, for tables
/// and frames; `frame`: a hoist that takes a frame with whoever hangs in it; `^`: straight up or down, and whoever comes after somebody has to keep further off; `stroke`: goes with the walls.
pub const OTHERS: &[(&str, f32, &str)] = &[
    ("Rail", 1.0, "\
        to.express SQ.express>X7 22.59|17.79 f-7 ; last.fall E3>two 7 f-49 cap2 ^ ; up.w W2>U7 49.01 f-49 ^ ; up.w0 U7>U0 18.01|24.41 f-7 ^ ; express.in F.express>X49 5.4 f-49 ; \
        hat.home hat>O.w 81.01|59.17 f0 cap6 ^"),
    ("Rail", 0.5, "\
        cross R7.cross>usher.a 6.33|5.59 f-7 ; edge.1 usher.a>usher.b 2.1|1.7 f-7 both ; edge.2 usher.b>usher.c 2|1.5 f-7 both ; edge.3 usher.c>T7 13.63|9.7 f-7 both ; \
        tongue.on G.p1>regulator 12.02|13.27 f14 cap1 ^ ; tongue.off regulator>P1.14 18.92|18.11 f14 cap1 ^ ; last.steps two>@furnace.a 7.39 f-49 cap1 ; fire.by @furnace.a>FA 1.4 f-49 ; fire.home FA>W1 5.6 f-49 ; \
        up.w7 U7>R7.w 5.78|12.58 f-7 ; in.hang.a O.h>hang.a.1 2.51 f0 cap1 ; in.mangle @mangle>mangle 10.93 f-49 ; out.mangle mangle>FO 12.25 f-49 ; floor.home F.out>FO 4.6 f-49 ; \
        floor.fire FO>@furnace.a 11.75 f-49"),
    ("Rail", 0.8, "\
        over.hc O.e>O.hc 7.36|2.51 f0 both ; over.u2f O.hc>O.u2f 4.6|4.1 f0 both ; over.u2c O.u2f>O.u2c 2.6 f0 both ; over.u1f O.u2c>O.u1f 4.7|4.3 f0 both ; over.u1c O.u1f>O.u1c 2.6 f0 both ; \
        over.w O.u1c>O.w 10.51|4.33 f0 both ; rise R7.rise>W.low 20.18|20.15 f-7 ^ ; rise.great W.low>G.rise 26.27|19.27 f7 ^ ; rise.small W.low>S.rise 25.65|20.61 f7 ; swap.up S.up>G.up 8.97|9.6 f7 ^ ; \
        swap.down G.dn>S.dn 9.58|9.57 f7 ^ ; fan.1 G.p1>P1.14 16.79|11.87 f14 cap1 ; fan.2 G.p2>P2.14 10.15|3.47 f14 cap1 ; fan.3 G.p3>P3.14 5.09|1.67 f14 cap1 ; fan.4 G.p4>P4.14 1.97|1.6 f14 cap1 ; \
        row4.on E4>E3 5.22|3.33 f-42 cap1 ; lane.w W1>W2 3 f-49 ; home.w U0>O.h 2 f0 ; over.home O.w>O.h 5.04 f0 ; out.hang.a hang.a>R7.a 15.86|15.13 f-7 ^ ; hang.b.home hang.b>Q.hang 20.82|7.83 f0 ; \
        to.over Q.over>O.e 4.2|1 f0 both ; to.shaft Q.down>T0 4.4 f0 table ; shaft.0 T0>T7 7 f-7 table ^ ; shaft.7 T7>T14 7 f-14 table ^ ; shaft.14 T14>T21 7|9 f-21 table ^ ; shaft.21 T21>T28 7|9 f-28 table ^ ; \
        shaft.28 T28>T35 7|9 f-35 table ^ ; shaft.35 T35>T42 7|9 f-42 table ^ ; shaft.42 T42>T49 7 f-49 table ^ ; to.seat.7 T21>seat.7 4.4|5.44 f-21 cap1 table ; to.seat.6 T28>seat.6 4.4|5.44 f-28 cap1 table ; \
        to.seat.5 T35>seat.5 4.4|5.44 f-35 cap1 table ; to.seat.1 T42>seat.1 2.4|3.12 f-42 cap1 table ; out.rebuild.a rebuild.a.2>Q.68 18.93 f-7 ^ ; foot.74 T49>B74 9.8 f-49 table ; \
        to.seat.2 B74>seat.2 2.4 f-49 cap1 table ; foot.66 B74>B66 8 f-49 table ; to.seat.3 B66>seat.3 2.4 f-49 cap1 table ; foot.58 B66>B58 8 f-49 table ; to.seat.4 B58>seat.4 2.4 f-49 cap1 table ; \
        riser.21 V21>V14 7 f-21 table ^ ; riser.14 V14>V7 7 f-14 table ^ ; riser.7 V7>Q.south 9.78 f-7 table ^"),
    ("Lift", 0.8, "\
        frame.d usher.a.1>O.u1f 7 f-7 frame ^ ; frame.e usher.b.1>O.u2f 7 f-7 frame ^ ; cradle.d O.u1c>usher.a.1 7 f-7 table ^ ; cradle.e O.u2c>usher.b.1 7 f-7 table ^ ; cradle.h O.hc>usher.c.1 7 f-7 table ^ ; \
        hooks.a J.i7>hang.a.2 9.93|17.83 f-7 ; hoist.1 J49>J46 7.8 f-56 ; hoist.2 J46>J28 21.2 f-49 ; hoist.2b J28>J21 6.8 f-28 ; hoist.2c J21>J14 6.7 f-21 ; hoist.3 J14>J7 7 f-14 ; hoist.4 J7>D0 6.9 f-7 ; \
        trunk.up TE>X42 23.8 f-56 ; trunk.up2 X42>X35 6.8 f-42 ; body.last.d X35>last.d.2 13.92|17.86 f-35 ; thread ladle.a.1>book.1 36.12 f-49 cap1"),
    ("Lift", 0.5, "\
        in.furnace.a @furnace.a>furnace.a 1.25 f-49 cap1 frame ; out.furnace.a furnace.a.2>FA 1.88 f-49 cap1 frame"),
    ("Drop", 1.2, "\
        jaws.home jaws>W1 7.76 f-49 cap1 stroke ; shredder.home shredder>W2 3.4 f-49 cap1 stroke"),
    ("Rail", 2.0, "\
        drop S.drop>F.drop 72.79|68.63 f-49 cap8 ^"),
    ("Rail", 3.0, "\
        express.1 X49>X7 42 f-49 ^ ; express.2 X7>hang.b.1 9.41|9.56 f-7 ^"),
    ("Rail", 0.4, "\
        skip S.skip>hat 90.8|73.39 f7 ^"),
    ("Rail", 0.6, "\
        in.rebuild.a T7>rebuild.a.1 7.3 f-7 cap1"),
    ("Cups", 0.4, "\
        off.saddler.c saddler.c.2>off.saddler.c@cup 6.82 f-21 cap3 ; off.clasp.g clasp.g.2>off.clasp.g@cup 6.82 f-21 cap3 ; in.rebuild.a.h cup@rebuild.a>rebuild.a 6.82 f-7 cap3 ; \
        out.rebuild.a.h rebuild.a>rebuild.a@cup 6.82 f-7 cap3 ; back.heads crossing.d.2>crossing.d@cup 11.46 f-7 cap3 ; slot cup@old>old 1.46 f-42 cap2 ; weigh.head weigh.a.2>weigh.a@cup 4.76 f0 cap4 ; \
        broker.head broker.6>broker@cup 9.91 f0 cap3"),
    ("Cups", 0.6, "\
        up.header.a header.a.1>header.a@cup 17.09 f-21 cap5 ; up.header.b header.b.1>header.b@cup 17.09 f-21 cap5 ; up.header.c header.c.1>header.c@cup 15.77 f-21 cap5 ; \
        up.header.d header.d.1>header.d@cup 17.09 f-21 cap5"),
    ("Plate", 0.55, "\
        slot.a weigh.a>R.row 15.35|18.15 f0 ; slot.b weigh.b>R.row 16.92|24.92 f0 ; slot.1 R.row>porter 3.66 f0 ; porter.magpie porter>magpie 3.4 f0 ; magpie.rattle magpie>rattle 3.4 f0 ; \
        rattle.locks rattle>locks 3.4 f0 ; locks.receive locks>receive 15.95 f0 ; hang.b.store hang.b.2>store 26.6|29.13 f0"),
    ("Belt", 0.3, "\
        receive.hang receive>hang.a 1.5 f0 ; arms.a undoer.a.1>A1 1.75|9.75 f-14 ; arms.b undoer.b.1>A2 1.75|9.75 f-14 ; arms.c undoer.c.1>A3 1.75|9.75 f-14 ; arms.1 A1>A2 8 f-14 ; arms.2 A2>A3 8 f-14 ; \
        arms.3 A3>A4 16.65 f-14 ; limbs.1 L1>L2 8 f-21 ; limbs.2 L2>L3 8 f-21 ; limbs.3 L3>L4 2.71 f-21 ; limbs.4 L4>SL 3.23 f-21 ; wash.in S.foot>WA 7.68 f-42 ; wash.a WA>scullery.a 6.6 f-42 ; \
        wash.b WA>scullery.b 5.4 f-42 ; wash.crop scullery.b.1>hopper.a.2 9.03 f-42 ; cubes.1 C1>C2 7.8 f-49 ; cubes.2 C2>TW 5.1 f-56 ; brick.out press.w.1>TW 14.06 f-56 ; ingots.a cast.a>TM 34.26 f-56 ; \
        ingots.b cast.b>TM 19.61 f-56 ; book.out book.1>TM 27.05 f-56 ; forge.out forge.b.1>TM 12.29 f-56 ; oil tank>TW 21.04 f-56 ; hooks.c J.i7>hang.c.2 3.03|11.03 f-7 ; trunks lane>hang.c 12.79|20.79 f-7 ; \
        bar.1 press.e.1>stand.1 2.2 f-49 ; bar.2 stand.1>stand.2 1.6 f-49 ; bar.3 stand.2>stand.3 1.6 f-49 ; bar.4 stand.3>stand.4 1.6 f-49 ; bar.5 stand.4>stand.5 1.6 f-49 ; plates stand.5>J46 56.09 f-49 ; \
        arms.e scullery.c.1>E14 3.8|11.8 f-14 ; arm.clasp.g E21>clasp.g.1 3.21|9.2 f-21 ; arm.clasp.e E35>clasp.e.1 3.21|5.2 f-35 ; trunk.husk.d X42>husk.d.2 3.58 f-42 ; trunk.husk.b X35>husk.b.2 7.6|9.46 f-35 ; \
        trunk.husk.c X42n>husk.c.2 4.45 f-42 ; blank.c crossing.c.2>Y3 1.81|7.8 f-21 ; blank.b crossing.b.2>Y2 1.81|7.8 f-21 ; blank.a crossing.a.2>Y1 1.81|7.8 f-21"),
    ("Belt", 0.42, "\
        row.belt porter.1>broker.1 27.4 f0"),
    ("Wire", 6.0, "\
        wire.strip.b strip.b.1>S1 10.02|18.02 f0 ; wire.strip.a strip.a.1>S1 6.06|14.06 f0 ; wire.1 S1>S2 12.6 f0 ; wire.broker broker.1>S2 41.03|49.03 f0 ; wire.2 S2>store 72.67|21.86 f0 ; \
        coats store>saddler.b.1 50.92|107.04 f-14"),
    ("Chute", 3.0, "\
        limbs.a undoer.a.2>L1 4.1|11.23 f-21 ; limbs.b undoer.b.2>L2 4.1|11.23 f-21 ; limbs.c undoer.c.2>L3 4.1|11.23 f-21 ; tip.a lane>hopper.a.1 38.79 f-42 ; tip.b lane>hopper.b.1 38.79 f-42 ; \
        pull.crop pull.1>hopper.a.2 31.41|36.55 f-42 ; crop.mangle KN0>mangle.1 6.86 f-49 ; crop.cuber.b KS0>cuber.b.1 4.92 f-49 ; crop.cuber.a KS1>cuber.a.1 4.92 f-49 ; jaws.scrap jaws.1>H1 1.98 f-49 ; \
        shredder.scrap shredder.1>H0 2.03 f-49 ; cuber.b.out cuber.b.1>C1 2.26 f-49 ; cuber.a.out cuber.a.1>C2 2.31 f-49 ; arms.21 E14>E21 8.56 f-21 ; arms.28 E21>E28 4.8 f-28 ; arms.35 E28>E35 9.2 f-35 ; \
        rest.fall Z2>ZA 10.01 f-21 ; rest.fall2 ZA>ZZ 6.6 f-28 ; rest.end ZZ>press.e.1 27.45 f-49 ; edge.fire usher.c.1>furnace.b.1 28.86 f-35"),
    ("Line", 0.05, "\
        hands A4>scullery.c 69.82|65.56 f-14"),
    ("Chute", 0.6, "\
        receive.limbs receive.2>L4 40.71|45.22 f-21 ; mangle.out mangle.1>C1 10.35 f-49"),
    ("Chute", 2.0, "\
        slide SL>S.foot 47.92 f-42"),
    ("Line", 0.467, "\
        washing scullery.a>store 166.81|117.42 f-42"),
    ("Chute", 1.5, "\
        copyist.crop copyist.1>hopper.b.2 36.57|39.45 f-42 ; crop.tunnel KS2>TW 20.14 f-56 ; arm.clasp.f E28>clasp.f.1 3.77|7.47 f-28 ; arm.clasp.b E35>clasp.b.1 13.19 f-42 ; rest.7 clasp.h.1>Z7 4.69|12.08 f-14 ; \
        rest.6 rasp.e.1>Z6 4.69|12.08 f-14 ; rest.5 saddler.e.1>Z5 4.69|12.08 f-14 ; rest.1 saddler.a.1>Z1 4.69|12.08 f-14 ; rest.2 rasp.c.1>Z2 4.4|11.92 f-14 ; rest.3 parlour.1>ZA 4.96|12.05 f-21 ; \
        rest.4 saddler.c.1>ZZ 4.7|9.96 f-28"),
    ("Belt", 0.45, "\
        crop.b hopper.b>KN0 6.38 f-49 ; crop.a hopper.a>KS0 6.38 f-49 ; crop.n1 KN0>KN1 8 f-42 ; crop.n2 KN1>KN2 5.6 f-42 ; crop.s1 KS0>KS1 8 f-42 ; crop.s2 KS1>KS2 2.6 f-42 ; crop.jaws KN1>jaws.1 3.8 f-42 ; \
        crop.shredder KN2>shredder.1 5.31 f-42 ; crop.heap KN2>H0 23.61 f-49 ; tunnel.1 TW>TM 33.25 f-56 ; tunnel.2 TM>TE 28.6 f-56 ; tunnel.3 TE>J49 22.8 f-56 ; to.lorry D0>lorry 3.39 f0 ; \
        to.store J7>store 39.09|89.07 f-7 ; store.14 E14>J14 49.41 f-14 ; arm.clasp.c E28>clasp.c.1 33.48|37.12 f-28 ; trunk.n X42>X42n 4.95 f-42 ; trunk.husk.a X42n>husk.a.2 20.29 f-42 ; blank.1 Y3>Y2 7.7 f-21 ; \
        blank.2 Y2>Y1 16.3 f-21 ; blank.3 Y1>J21 21.05 f-21 ; rest.b7 Z7>Z6 8 f-14 ; rest.b6 Z6>Z5 8 f-14 ; rest.b5 Z5>Z1 8 f-14 ; rest.b1 Z1>Z2 7 f-14 ; limbs.rebuild E14>rebuild.a.2 11.44|19.44 f-14 ; \
        graft.store graft.b.1>J28 8.05|12.04 f-28 ; goods.proof.a proof.a.1>G1 2.4|10.4 f0 ; goods.G1 G1>G2 12 f0 ; goods.proof.b proof.b.1>G2 2.4|10.4 f0 ; goods.G2 G2>G3 8 f0 ; \
        goods.round round.1>G3 2.4|10.4 f0 ; goods.G3 G3>D0 20.7 f0"),
    ("Belt", 0.6, "\
        scrap.1 H0>H1 8 f-49 ; scrap.heap H1>heap 26.15 f-49 ; scrap.fire H1>furnace.a.1 41.98 f-56 ; magnet.fire magnet>furnace.b.1 40.83 f-49 ; hooks forge.a>J.i7 94.33 f-56"),
    ("Belt", 0.25, "\
        bars.a cast.a.1>forge.a 20.98 f-49 ; bars.b cast.b.1>forge.b 13.96 f-49"),
    ("Pipe", 12.0, "\
        pipe.cells unwind.d.1>Q2 45.9|47.9 f-35 ; pipe.coils unwind.c.1>Q2 39.7 f-35 ; pipe.out Q2>J49 117.08 f-56"),
    ("Lift", 0.4, "\
        pour.a furnace.a>ladle.a 2.72 f-49 ; fill.a ladle.a>cast.a 1.04 f-49 ; tap.a old>ladle.a 2.94 f-49 ; pour.b furnace.b>ladle.b 4.08 f-49 ; fill.b ladle.b>cast.b 2.02 f-49 ; tap.b old>ladle.b 2.94 f-49"),
    ("Belt", 0.4, "\
        slag old.1>lock 67.09 f-56"),
    ("Lift", 1.6, "\
        slag.up lock>lane 55.8 f-56"),
];
