import sys
S='/tmp/claude-0/s/988394540130/scratchpad/'
D=S+('mill/giants/work' if sys.argv[1:]==['work'] else 'copy/giants')+'/rust/crates/bloom_mill/src/station/'
t=open(D+'hat.rs').read()
def sub(x,y,n=1):
    global t
    assert t.count(x)==n,(t.count(x),x[:110]); t=t.replace(x,y)
sub('''/// How high the rail is that comes up to it; where the middle of the crown is; how high its rim, and the floor in it that opens.
const RAIL: f32 = 5.0;
''','''/// How high the rail is that comes up to it, and how high it has climbed where it goes over the crown: whoever hangs there comes over the lid with their feet clear of it, shut or not. How high the rim
/// is, and the floor in it that opens.
const RAIL: f32 = 5.0;
const HIGH: f32 = 6.25;
''')
sub('''    let feet = RAIL - super::hanger::SEAT''','''    let feet = HIGH - super::hanger::SEAT''')
sub('''/// Something at such an angle from the front''','''/// The way in, up over the edge, and the way out again, as the frame goes that hangs over the middle of the crown.
const COMES: [P3; 5] = [[0.0, RAIL - HIGH, -3.8], [0.0, RAIL - HIGH + 0.08, -3.55], [0.0, -0.10, -2.05], [0.0, 0.0, -1.80], [0.0, 0.0, 0.0]];
const GOES: [P3; 5] = [[0.0, 0.0, 0.0], [0.95, 0.0, 0.05], [1.25, -0.06, 0.07], [3.35, RAIL - HIGH + 0.08, 0.19], [3.6, RAIL - HIGH, 0.2]];
/// Something at such an angle from the front''')
# ---- the pipes: three of them go over, and the one that stood in the way of whoever goes out has been cut off
sub('''    // ------------------------------------------------------------------ the feathers: four pipes, up out of the brim, bent back, and all into one
    for (i, deg) in [46.0f32, 140.0, -138.0, -48.0].into_iter().enumerate() {''','''    // ------------------------------------------------------------------ the feathers: pipes, up out of the brim, bent back, and all into one. The first of the four stood in the way of whoever goes out: it has been
    // cut off, and has a cowl from another roof
    {
        let (x, z) = (at(46.0, 2.16, 0.0)[0], at(46.0, 2.16, 0.0)[2]);
        grown_soft(k, &[([x, 1.20, z], 0.20), ([x + 0.02, 1.90, z - 0.02], 0.19), ([x - 0.03, 2.62, z + 0.02], 0.18)], 2, 10, S::PLATE);
        k.flange([x, 1.32, z], [0.0, 1.0, 0.0], 0.20, 8, S::IRON);
        k.lathe([x - 0.03, 2.56, z + 0.02], [-0.10, 1.0, 0.06], &[[0.19, 0.0], [0.23, 0.02], [0.23, 0.10], [0.16, 0.12], [0.16, 0.22], [0.36, 0.26], [0.31, 0.36], [0.08, 0.48], [0.03, 0.56]], 12, S::TANK);
        k.socket("air.smoke.1", [x - 0.05, 2.80, z - 0.20], [0.0, 0.5, -0.5]);
    }
    for (i, deg) in [46.0f32, 140.0, -138.0, -48.0].into_iter().enumerate().skip(1) {''')
sub('''[0.34, 3.60], [0.20, 3.95], [0.17, 5.10], [0.24, 5.16], [0.24, 5.30], [0.15, 5.32]], 12, S::SOOTED);''','''[0.34, 3.60], [0.20, 3.95], [0.17, 6.20], [0.24, 6.26], [0.24, 6.40], [0.15, 6.42]], 12, S::SOOTED);
    for (x, y) in [(0.44f32, 6.40f32), (-0.44, 6.55)] { k.beam([x, y, 1.40], [x * 0.40, y + 0.35, 2.40], 0.05, 0.05, S::IRON); }''')
sub('''    k.part("glow.flare", [0.0, 6.50, 2.46], |k| {''','''    k.part("glow.flare", [0.0, 7.60, 2.46], |k| {''')
# ---- the gallows
sub('''k.ibeam([x, 1.20, 1.86], [x * 0.55, 5.62, 1.30], 0.20, 0.26, S::BLACK_IRON); }
    k.ibeam([0.0, 5.66, 1.60], [0.0, 5.66, -3.95], 0.26, 0.34, S::BLACK_IRON);
    k.beam([-0.62, 5.50, 1.32], [0.62, 5.50, 1.32], 0.20, 0.24, S::IRON);
    for z in [-3.70f32, -2.10, -0.70] { k.beam([0.0, 5.50, z], [0.0, RAIL + 0.10, z], 0.10, 0.10, S::IRON); }
''','''k.ibeam([x, 1.20, 1.86], [x * 0.55, HIGH + 0.62, 1.30], 0.20, 0.26, S::BLACK_IRON); }
    k.ibeam([0.0, HIGH + 0.66, 1.60], [0.0, HIGH + 0.66, -3.95], 0.26, 0.34, S::BLACK_IRON);
    k.beam([-0.62, HIGH + 0.50, 1.32], [0.62, HIGH + 0.50, 1.32], 0.20, 0.24, S::IRON);
    for (z, y) in [(-3.70f32, RAIL + 0.03f32), (-2.80, 5.64), (-1.90, HIGH - 0.02), (-0.70, HIGH)] { k.beam([0.0, HIGH + 0.50, z], [0.0, y + 0.08, z], 0.10, 0.10, S::IRON); }
''')
sub('''        k.cube([0.0, RAIL + y, -2.22], [w, h, 3.16], if y < 0.0 { S::STEEL } else { S::IRON });
        k.beam([0.62, RAIL + y, 0.02], [3.60, RAIL + y, 0.20], w, h, if y < 0.0 { S::STEEL } else { S::IRON });
    }
    k.ibeam([0.0, 5.66, 0.10], [3.62, 5.66, 0.24], 0.18, 0.24, S::BLACK_IRON);
    for x in [0.9f32, 2.2, 3.5] { k.beam([x, 5.56, 0.12], [x, RAIL + 0.10, 0.10 + 0.03 * x], 0.08, 0.08, S::IRON); }
    let piece = berth(k, s, [0.0, RAIL, 0.0], 0.52);
''','''        let m = if y < 0.0 { S::STEEL } else { S::IRON };
        // (it stops before the middle: the piece over that goes down with whoever hangs from it)
        for (way, z, x) in [(&COMES, -0.64f32, None), (&GOES, 0.0, Some(0.62f32))] {
            for q in way.windows(2) {
                let (mut a, mut b) = (q[0], q[1]);
                match x { None => b[2] = b[2].min(z), Some(x) => a[0] = a[0].max(x) }
                k.beam([a[0], HIGH + a[1] + y, a[2]], [b[0], HIGH + b[1] + y, b[2]], w, h, m);
            }
        }
    }
    k.ibeam([0.0, HIGH + 0.66, 0.10], [3.62, HIGH + 0.66, 0.24], 0.18, 0.24, S::BLACK_IRON);
    for (x, y) in [(0.9f32, HIGH), (2.2, 5.77), (3.5, RAIL + 0.03)] { k.beam([x, HIGH + 0.56, 0.12], [x, y + 0.08, 0.10 + 0.03 * x], 0.08, 0.08, S::IRON); }
    let piece = berth(k, s, [0.0, HIGH, 0.0], 0.52);
''')
sub("    k.lathe([-0.42, 5.92, 0.0], [1.0, 0.0, 0.0],","    k.lathe([-0.42, HIGH + 0.92, 0.0], [1.0, 0.0, 0.0],")
sub("k.cube([x, 5.90, 0.0], [0.08, 0.40, 0.30], S::IRON);","k.cube([x, HIGH + 0.90, 0.0], [0.08, 0.40, 0.30], S::IRON);")
sub("(crate::kit::BASE, [x, 5.76, 0.0])","(crate::kit::BASE, [x, HIGH + 0.76, 0.0])")
# ---- how it goes
sub('''secs(3.0), &[[0.0, 0.0, -3.8], [0.0, 0.0, -1.9], [0.0, 0.0, 0.0]], [180.0, 0.0], Ease::Oil);''','''secs(3.0), &COMES, [180.0, 0.0], Ease::Oil);''')
sub('''    s.sees(0, 0.0, Some(Spot::at([0.0, 5.4, 2.4])));''','''    s.sees(0, 0.0, Some(Spot::at([0.0, 6.4, 2.4])));''')
sub('''"arm.on.mill.fan", Spot::at([0.0, 6.4, 2.4])''','''"arm.on.mill.fan", Spot::at([0.0, 7.4, 2.4])''')
sub('''[(rig.bone("trap.l"), -1.0f32), (rig.bone("trap.r"), 1.0)]);
    let e = wings(&mut s, rig, t - secs(1.6), secs(1.6), 1.0, Ease::Oil);
    s.sound(t - secs(1.6), "arm.mill.lid", Spot::at([0.0, RIM, 0.0]), 0.7, 0.6);
    s.hum(t - secs(1.6), secs(1.6), "arm.on.mill.winch", Spot::at([0.0, RIM, 0.5]), 0.5, 0.8);
    s.fx(t - secs(1.4), 2.2, Fx::Smoke, Spot::at([0.0, RIM + 0.1, 0.0]), [0.0, 1.0, 0.3], 1.1);
    s.lamp(lamp_on(rig, "glow.throat"), t - secs(1.4), 1.0, 1.8);
''','''[(rig.bone("trap.l"), 1.0f32), (rig.bone("trap.r"), -1.0)]);
    // (it stands open before they are over the edge)
    let e = wings(&mut s, rig, t - secs(2.7), secs(1.5), 1.0, Ease::Oil);
    s.sound(t - secs(2.7), "arm.mill.lid", Spot::at([0.0, RIM, 0.0]), 0.7, 0.6);
    s.hum(t - secs(2.7), secs(1.5), "arm.on.mill.winch", Spot::at([0.0, RIM, 0.5]), 0.5, 0.8);
    s.fx(t - secs(2.3), 2.6, Fx::Smoke, Spot::at([0.0, RIM + 0.1, 0.0]), [0.0, 1.0, 0.3], 1.1);
    s.lamp(lamp_on(rig, "glow.throat"), t - secs(2.4), 1.2, 1.8);
''')
sub('''    s.go(piece, Dof::Y, g.max(e), secs(3.0), -down(j.tall), Ease::Oil);
    let low = g.max(e) + secs(3.0);
    s.hum(low - secs(3.0), secs(3.0), "arm.on.mill.winch", Spot::at([0.0, 5.9, 0.0]), 0.6, 0.9);''','''    s.go(piece, Dof::Y, g.max(e), secs(3.5), -down(j.tall), Ease::Oil);
    let low = g.max(e) + secs(3.5);
    s.hum(low - secs(3.5), secs(3.5), "arm.on.mill.winch", Spot::at([0.0, HIGH + 0.9, 0.0]), 0.6, 0.9);''')
sub('''    s.go(piece, Dof::Y, up, secs(2.2), 0.0, Ease::Oil);
    s.hum(up, secs(2.2), "arm.on.mill.winch", Spot::at([0.0, 5.9, 0.0]), 0.5, 1.1);''','''    s.go(piece, Dof::Y, up, secs(2.5), 0.0, Ease::Oil);
    s.hum(up, secs(2.5), "arm.on.mill.winch", Spot::at([0.0, HIGH + 0.9, 0.0]), 0.5, 1.1);''')
sub('''    let o = d.rolls(&mut s, up + secs(2.2), secs(2.6), &[[0.0, 0.0, 0.0], [0.7, 0.0, 0.03], [3.6, 0.0, 0.2]], [0.0, -92.0], Ease::In);
    d.is_sent_off(&mut s, o);
    // ---- the one: on the beat
    let shut = next(j, up + secs(3.4), 4.0, 0.0);
''','''    // ---- the one: on the beat, when there is nothing between its two halves any more. Then the frame can go home, over it
    let shut = next(j, up + secs(4.0), 4.0, 0.0);
    let o = d.rolls(&mut s, shut + secs(0.4), secs(3.0), &GOES, [0.0, -92.0], Ease::In);
    d.is_sent_off(&mut s, o);
''')
# (their left foot is on the half that is on its right)
sub('''    for (i, (w, p)) in [(J::AnkleL, Part::LegL), (J::AnkleR, Part::LegR)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, open + if i == sticks''','''    for (i, (w, p)) in [(J::AnkleR, Part::LegR), (J::AnkleL, Part::LegL)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, open + if i == sticks''')
sub('''    s.sound(f, "arm.mill.roar", Spot::at([0.0, 6.8, 2.4]), 0.9, 1.1);
    s.fx(f, 2.4, Fx::Fire, Spot::at([0.0, 6.7, 2.46]), [0.0, 1.0, 0.2], 1.6);''','''    s.sound(f, "arm.mill.roar", Spot::at([0.0, 7.9, 2.4]), 0.9, 1.1);
    s.fx(f, 2.4, Fx::Fire, Spot::at([0.0, 7.8, 2.46]), [0.0, 1.0, 0.2], 1.6);''')
sub('''        let v = [0.16f32, 0.10, 0.05, 0.03][i];''','''        let v = [0.10f32, 0.07, 0.05, 0.03][i];''')
sub('''    let e = d.rolls(s, g, secs(3.6), &[[0.0, 0.0, 0.0], [0.7, 0.0, 0.03], [3.6, 0.0, 0.2]], [0.0, -92.0], Ease::In);''','''    let e = d.rolls(s, g, secs(3.6), &GOES, [0.0, -92.0], Ease::In);''')
sub("    k.block([0.0, 0.0, 0.0], [3.0, 2.8, 3.0]);","    k.block([0.0, 0.0, 0.0], [3.0, 2.8, 3.0]);")
open(D+'hat.rs','w').write(t); print("laid in",D)
