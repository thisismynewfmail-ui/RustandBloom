D='/tmp/claude-0/s/988394540130/scratchpad/mill/giants/work/rust/crates/bloom_mill/src/'
def edit(f,subs):
    t=open(D+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(D+f,"w").write(t)

# ------------------------------------------------------------------------------------------------ letters that can be read
edit("kit.rs",[
('''    /// The same in the middle of the face.
    pub fn sign(self, on: F, s: &str, size: i32, c: u32) -> Self {''','''    /// Letters in the middle of the face that somebody goes over with a brush every year: nothing of them has come off.
    pub fn kept(self, on: F, s: &str, size: i32, c: u32) -> Self {
        self.draw(on, |t, _| {
            let w = s.chars().count() as i32 * 4 * size - size;
            let (u, v) = ((t.w - w) / 2, (t.h - 5 * size) / 2);
            t.stencil(u, v, s, size, c, 0.0);
        })
    }
    /// The same in the middle of the face.
    pub fn sign(self, on: F, s: &str, size: i32, c: u32) -> Self {'''),
])

# ------------------------------------------------------------------------------------------------ Monday and Tuesday
edit("station/tower.rs",[
# the light of an eye sits where the eye is
("                k.lamp([0.0, -0.1, -0.9], d.rgb, if i == 0 { 8.5 } else { 5.0 });","                k.lamp([x, y, -0.34], d.rgb, if i == 0 { 8.5 } else { 5.0 });"),
# the bed: a link of the chain is longer than the others
('''        s.go(self.bed, Dof::Z, t, long, far, Ease::Oil);
''','''        if s.dice.chance(0.35) {
            // (one link of the chain is longer than the others: there it stands still for a moment)
            let from = s.now(self.bed, Dof::Z, t);
            let half = from + (far - from) * s.dice.range(0.35, 0.60);
            s.go(self.bed, Dof::Z, t, long * 0.5, half, Ease::Oil);
            s.sound(t + long * 0.5, "arm.mill.stall", Spot::On(self.bed, Vec3::ZERO), 0.45, 0.8);
            s.cue(t + long * 0.5, What::Jolt(0.05));
            s.go(self.bed, Dof::Z, t + long * 0.5 + 0.32, long * 0.5 - 0.32, far, Ease::Oil);
        } else {
            s.go(self.bed, Dof::Z, t, long, far, Ease::Oil);
        }
'''),
# what is tucked in first
("    if s.dice.chance(0.5) && out.len() > 2 { out.swap(0, 1); if out.len() > 3 { out.swap(2, 3); } }","    if s.dice.chance(0.5) && out.len() > 2 { out.swap(0, 1); if out.len() > 3 { out.swap(2, 3); } }\n    // (the wrists first, or the knees)\n    if s.dice.chance(0.4) { out.reverse(); }"),
# nobody sits quite straight
("    let turn = if bar { Quat::from_rotation_y(FRAC_PI_2) } else { Quat::IDENTITY };\n    s.fold(0, t3 - 0.3","    // (nobody is quite straight before the first of them)\n    let turn = if bar { Quat::from_rotation_y(FRAC_PI_2) } else if j.option == 0 { Quat::from_rotation_y((s.dice.sign() * s.dice.range(5.0, 24.0)).to_radians()) } else { Quat::IDENTITY };\n    s.fold(0, t3 - 0.3"),
# two or three
('''/// Three blows, eight beats apart; and in between they are turned, and spoken to.''','''/// Three blows, eight beats apart, or two where that is enough; and in between they are turned, and spoken to.'''),
('''    let blows = [first, first + secs(GEAR), first + secs(GEAR * 2.0)];
    let room = Room::round(s, first - 0.5, half, turn, k);
    const DONE: [f32; 3] = [0.52, 0.82, 1.0];
    let high = |i: usize| { let h = room.at(DONE[i]); if bar && i == 1 { h.x * 2.0 } else { h.y * 2.0 } };
    let lies = |t: f32| (0..3).find(|i| (blows[*i] - t).abs() < 0.2).map_or(0.0, |i| BED - ANVIL + high(i) - DEEP);
    let end = blows[2] + secs(12.0);''','''    let many = if bar || !s.dice.chance(0.3) { 3usize } else { 2 };
    let last = many - 1;
    let blows: Vec<f32> = (0..many).map(|i| first + secs(GEAR * i as f32)).collect();
    let room = Room::round(s, first - 0.5, half, turn, k);
    let done: &[f32] = if many == 3 { &[0.52, 0.82, 1.0] } else { &[0.66, 1.0] };
    let high = |i: usize| { let h = room.at(done[i]); if bar && i == 1 { h.x * 2.0 } else { h.y * 2.0 } };
    let lies = |t: f32| (0..many).find(|i| (blows[*i] - t).abs() < 0.2).map_or(0.0, |i| BED - ANVIL + high(i) - DEEP);
    let end = blows[last] + secs(12.0);'''),
('''    let (round, late) = (s.dice.sign(), s.dice.range(-0.18, 0.18));
''','''    let (round, late) = (s.dice.sign(), s.dice.range(-0.18, 0.18));
    // (by one quarter at a time, or by two: in the end it has gone round by whole halves)
    let quarters = if many == 3 && s.dice.chance(0.5) { 1 } else { 2 };
    // (what else may happen between two blows: it jumps from under the die by a hand's breadth, and has to be put straight; or it goes up with the die, until it is heavier than that)
    let (which, how) = (s.dice.int(0, last as i32 - 1), s.dice.f());
    let (jumps, sticks) = (if how < 0.40 { which } else { 9 }, if how > 0.60 { which } else { 9 });
    let aslant = [s.dice.sign() * s.dice.range(0.07, 0.13), s.dice.range(-0.09, 0.04), s.dice.sign() * s.dice.range(6.0, 14.0)];
'''),
('''    for i in 0..3 {
        let t = blows[i];
        room.shuts(s, t - 0.035, 0.045, DONE[i], [0.45, 0.78, 1.0][i], q, bar && i == 1, Ease::Line);
        s.cue(t, What::Hurt([1.0, 0.7, 0.5][i]));
        s.deed(t + 0.02, Deed::Crush([0.4, 0.7, 1.0][i]));''','''    for i in 0..many {
        let t = blows[i];
        // (how far on it is, of the three)
        let on = if many == 3 { i } else { i * 2 };
        room.shuts(s, t - 0.035, 0.045, done[i], [0.45, 0.78, 1.0][on], q, bar && i == 1, Ease::Line);
        s.cue(t, What::Hurt([1.0, 0.7, 0.5][on]));
        s.deed(t + 0.02, Deed::Crush([0.4, 0.7, 1.0][on]));'''),
('''        s.fight(0, t, 0.3, if j.awake { [0.45, 0.28, 0.12][i] } else { 0.0 });''','''        s.fight(0, t, 0.3, if j.awake { [0.45, 0.28, 0.12][on] } else { 0.0 });'''),
('''            if i < 2 { s.sees(0, t + secs(6.2), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0]))); }''','''            if i < last { s.sees(0, t + secs(6.2), Some(Spot::on(it.jaw, [0.0, 0.3, 0.0]))); }'''),
('''        s.say(t + secs(1.35), Voice::Head, ["one", "two", "three"][i]);''','''        s.say(t + secs(1.35), Voice::Head, ["one", "two", "three"][on]);'''),
('''        if i == 2 { break; }
        // ---- from both sides: a quarter, and another quarter
        let h = room.at(DONE[i]);
''','''        if i == last { break; }
        // ---- from both sides: a quarter, and another quarter
        let h = room.at(done[i]);
        let up = if bar && i == 1 { h.x } else { h.y };
        if i as i32 == jumps {
            s.moves_room(0, t + secs(LIES) + 0.02, 0.16, Spot::at([aslant[0], BED + up, aslant[1]]), Quat::from_rotation_y(aslant[2].to_radians()) * q, Ease::Out);
            s.sound(t + secs(LIES) + 0.16, "arm.mill.hop", Spot::at([0.0, BED, 0.0]), 0.6, 0.7);
            s.moves_room(0, t + secs(2.0), 0.35, Spot::at([0.0, BED + up, 0.0]), q, Ease::Soft);
        }
        if i as i32 == sticks {
            let was = FAR - lies(t);
            let mut v = 0.0;
            for w in [LIES, 0.75, 0.95, 1.14, 1.5].windows(2) {
                v = stands(w[1], was, was) + was;
                s.moves_room(0, t + secs(w[0]), secs(w[1] - w[0]), Spot::at([0.0, BED + up + v, 0.0]), q, Ease::Line);
            }
            let (from, long) = (t + secs(1.5), (2.0 * v.max(0.0) / 9.8).sqrt().max(0.05));
            s.sound(from, "arm.mill.unstick", Spot::at([0.0, BED + 2.0 * up + v, 0.0]), 0.7, 0.8);
            s.moves_room(0, from, long, Spot::at([0.0, BED + up, 0.0]), q, Ease::In);
            s.sound(from + long, "arm.mill.hop", Spot::at([0.0, BED, 0.0]), 0.9, 0.7);
            s.cue(from + long, What::Jolt(0.12));
            s.cue(from + long, What::Hurt(0.2));
            s.fx(from + long, 0.3, Fx::Dust, Spot::at([0.0, BED, -0.4]), [0.0, 0.3, -0.8], 0.7);
        }
'''),
('''            for n in 0..2 {
                for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] {
                    s.point(h_, Way::Dir(Vec3::new(-o * 0.95, -0.20, if n == 0''','''            for n in 0..quarters {
                for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] {
                    s.point(h_, Way::Dir(Vec3::new(-o * 0.95, -0.20, if n == 0'''),
("                let to = Quat::from_rotation_y((2 * i + n + 1) as f32 * FRAC_PI_2 * round);","                let to = Quat::from_rotation_y((quarters * i + n + 1) as f32 * FRAC_PI_2 * round);"),
('''                q = to;
            }
        }
        for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] { s.open(h_, 1.0, 0.2, Ease::Out); h_.t = h_.t.max(blows[i + 1] - secs(2.2)); aside(s, it, h_, o, 0.8); }''','''                q = to;
            }
            if quarters == 1 {
                // (and with the time that is left a finger goes along the upper edge, whether it is level)
                let (h_, o) = if late > 0.0 { (&mut b, 1.0f32) } else { (&mut a, -1.0) };
                let (wide, deep) = if i % 2 == 0 { (h.z, h.x) } else { (h.x, h.z) };
                let edge = |x: f32| Spot::At(Vec3::new(o * x * wide, BED + h.y * 2.0 + 0.015, -deep * 0.92));
                s.point(h_, Way::Dir(Vec3::new(-o * 0.25, -0.85, 0.42)), 0.45);
                s.open(h_, 0.05, 0.30, Ease::Soft);
                s.over(h_, edge(0.9), 0.60, Ease::Soft, [o * 0.12, 0.24, 0.0]);
                s.sound(h_.t, "arm.mill.index", edge(0.9), 0.35, 1.0);
                s.to(h_, edge(-0.7), 0.80, Ease::Oil);
                s.wait(h_, 0.15);
            }
        }
        for (h_, o) in [(&mut a, -1.0f32), (&mut b, 1.0)] { s.open(h_, 1.0, 0.2, Ease::Out); h_.t = h_.t.max(blows[i + 1] - secs(2.2)); aside(s, it, h_, o, 0.8); }'''),
("    away(s, rig, j, it, blows[2] + secs(1.15), half, turn, [l, r], bar, talks);","    away(s, rig, j, it, blows[last] + secs(1.15), half, q, [l, r], bar, talks);"),
# it leans: in five goes, or in four; one of the arms gives in before the other
('''        s.pin(0, w, b(16.6) + 0.2 * o, 0.7, at, 0.0, Ease::Out);''','''        s.pin(0, w, b(16.6) + 0.35 * o * weak, 0.7, at, 0.0, Ease::Out);'''),
('''    if talks { s.say(b(13.2), Voice::Victim, "lean"); }''','''    if talks { s.say(b(13.2), Voice::Victim, "lean"); }'''),
('''    for (i, to) in [0.30f32, 0.52, 0.72, 0.88, 1.0].into_iter().enumerate() {
        let t = b(17.0 + 1.2 * i as f32);
        let long = secs(1.0);
        room.shuts(s, t, long, to, [0.10, 0.35, 0.60, 0.85, 1.0][i], turn, false, Ease::Oil);''','''    let goes: &[f32] = match s.dice.int(0, 2) { 0 => &[0.30, 0.52, 0.72, 0.88, 1.0], 1 => &[0.22, 0.58, 0.80, 1.0], _ => &[0.40, 0.54, 0.90, 1.0] };
    for (i, to) in goes.iter().copied().enumerate() {
        let t = b(17.0 + 4.8 / (goes.len() - 1) as f32 * i as f32);
        let long = secs(1.0);
        room.shuts(s, t, long, to, ((to - 0.20) * 1.25).max(0.1), turn, false, Ease::Oil);'''),
('''    s.fold(0, b(11.0), secs(1.2), 0.80, Ease::Soft);
    for (w, p, o)''','''    s.fold(0, b(11.0), secs(1.2), 0.80, Ease::Soft);
    let weak = s.dice.sign();
    for (w, p, o)'''),
# a thumb's breadth; or two
("    let stop = BED + 0.70 * k + 0.035 - DEEP - UP;","    let stop = BED + 0.70 * k + s.dice.range(0.035, 0.085) - DEEP - UP;"),
# the one that stops is over when they are gone
('''    it.goes(s, j, b(15.0), b(32.0), &nothing);
    it.beats(s, j, b(15.5), b(32.0), &nothing);
    let mut q = b(16.0);
    while q < b(31.0) { it.with_a_blow(s, q, 1.0); q += secs(GEAR); }
''',''),
('''    let e = d.rolls(s, up + 1.0, secs(2.4), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
    d.takes_away(s, rig, e);
    s.end((e + 0.6).max(l.t));''','''    let e = d.rolls(s, up + 1.0, secs(2.4), &[[x0, 0.0, 0.0], [-1.2, 0.0, 0.0]], [0.0, 90.0], Ease::In);
    d.takes_away(s, rig, e);
    // ---- and it goes on striking, as before
    let mut end = (e + 0.6).max(l.t).max(r.t);
    let mut q = b(16.0);
    while q < end { it.with_a_blow(s, q, 1.0); end = end.max(q + secs(2.0)); q += secs(GEAR); }
    it.goes(s, j, b(15.0), end, &nothing);
    it.beats(s, j, b(15.5), end, &nothing);
    s.end(end);'''),
])

# ------------------------------------------------------------------------------------------------ the old lady
edit("station/old.rs",[
('.sign(F::Front, "ONE BY ONE"','.kept(F::Front, "ONE BY ONE"'),
('''    let t = secs(1.2);
    s.go(lip, Dof::RX, t, 0.7, 84.0, Ease::Oil);''','''    let t = secs(1.2);
    // (it does not always open at the first go)
    if s.dice.chance(0.4) { s.go(lip, Dof::RX, t - 0.75, 0.22, 17.0, Ease::Notch(2)); s.go(lip, Dof::RX, t - 0.45, 0.16, 0.0, Ease::In); s.sound(t - 0.29, "arm.mill.lid", Spot::On(lip, Vec3::ZERO), 0.4, 1.0); }
    s.go(lip, Dof::RX, t, 0.7, 84.0, Ease::Oil);'''),
('''    s.go(cup, Dof::RX, g + 0.15, secs(0.95), 58.0, Ease::In);
''','''    if s.dice.chance(0.45) {
        // (once it stops on the way, and they see where it goes)
        s.go(cup, Dof::RX, g + 0.15, secs(0.36), 17.0, Ease::Out);
        s.sound(g + 0.15 + secs(0.36), "arm.mill.ratchet", Spot::On(cup, Vec3::ZERO), 0.4, 1.1);
        s.go(cup, Dof::RX, g + 0.15 + secs(0.52), secs(0.43), 58.0, Ease::In);
    } else {
        s.go(cup, Dof::RX, g + 0.15, secs(0.95), 58.0, Ease::In);
    }
'''),
('''    let blows = [6.0f32, 7.0, 8.0];
''','''    let blows = match s.dice.int(0, 3) { 0 => vec![7.0f32, 8.0], 1 => vec![6.0, 8.0], _ => vec![6.0, 7.0, 8.0] };
'''),
('''    s.go(clay, Dof::Y, open, secs(0.8), -1.52, Ease::In);
''','''    if s.dice.chance(0.5) {
        // (or first the upper half of it, and a beat later what is left)
        s.go(clay, Dof::Y, open, secs(0.5), -0.64, Ease::In);
        s.go(clay, Dof::Y, open + secs(1.0), secs(0.55), -1.52, Ease::In);
        s.sound(open + secs(1.0), "arm.mill.crumble", Spot::On(clay, Vec3::Y), 0.7, 0.75);
    } else {
        s.go(clay, Dof::Y, open, secs(0.8), -1.52, Ease::In);
    }
'''),
])

# ------------------------------------------------------------------------------------------------ her hat
edit("station/hat.rs",[
('.sign(F::Front, "NEVER BOTH"','.kept(F::Front, "NEVER BOTH"'),
('''    wings(&mut s, rig, shut - secs(1.4), secs(1.4), 0.0, Ease::In);
''','''    wings(&mut s, rig, shut - secs(1.4), secs(1.4), 0.0, Ease::In);
    if s.dice.chance(0.45) {
        // (it jumps up once more by a hand's breadth)
        wings(&mut s, rig, shut, 0.10, 0.07, Ease::Out);
        wings(&mut s, rig, shut + 0.10, 0.12, 0.0, Ease::In);
        s.sound(shut + 0.22, "arm.mill.lid", Spot::at([0.0, RIM + 0.2, 0.0]), 0.6, 0.8);
    }
'''),
('''    for (b, o) in traps { s.go(b, Dof::RZ, open, 0.22, o * 86.0, Ease::Drop); s.go(b, Dof::RZ, open + secs(2.0), secs(1.4), 0.0, Ease::Oil); }
''','''    // (its two halves do not always let go together: then whoever stands there has one foot on nothing first)
    let (sticks, late) = (s.dice.int(0, 1) as usize, if s.dice.chance(0.45) { s.dice.range(0.22, 0.34) } else { 0.0 });
    for (i, (b, o)) in traps.into_iter().enumerate() { s.go(b, Dof::RZ, open + if i == sticks { late } else { 0.0 }, 0.22, o * 86.0, Ease::Drop); s.go(b, Dof::RZ, open + secs(2.0), secs(1.4), 0.0, Ease::Oil); }
    if late > 0.0 { s.sound(open + late, "arm.mill.clang", Spot::at([0.0, LID, 0.0]), 0.6, 0.75); }
'''),
('''    for (w, p) in [(J::AnkleL, Part::LegL), (J::AnkleR, Part::LegR)] { if j.has & p.bit() != 0 { s.pin(0, w, open, 0.05, Spot::at([0.0, LID, 0.0]), 0.0, Ease::Line); } }
    s.floor(0, open, None);
    s.seat(0, open + 0.05, 0.50, Spot::at([0.0, -1.6, 0.0]), Quat::IDENTITY, Ease::Drop);
    s.deed(open + 0.40, Deed::Melt(1.0));
    s.sound(open + 0.55, "arm.mill.far.fall", Spot::at([0.0, -2.0, 0.0]), 0.7, 0.8);''','''    for (i, (w, p)) in [(J::AnkleL, Part::LegL), (J::AnkleR, Part::LegR)].into_iter().enumerate() { if j.has & p.bit() != 0 { s.pin(0, w, open + if i == sticks { late } else { 0.0 }, 0.05, Spot::at([0.0, LID, 0.0]), 0.0, Ease::Line); } }
    s.floor(0, open + late, None);
    s.seat(0, open + late + 0.05, 0.50, Spot::at([0.0, -1.6, 0.0]), Quat::IDENTITY, Ease::Drop);
    s.deed(open + late + 0.40, Deed::Melt(1.0));
    s.sound(open + late + 0.55, "arm.mill.far.fall", Spot::at([0.0, -2.0, 0.0]), 0.7, 0.8);'''),
('''    s.go(flame, Dof::Long, f, 0.35, 1.5, Ease::Out);''','''    let high = s.dice.range(1.2, 1.8);
    s.go(flame, Dof::Long, f, 0.35, high, Ease::Out);'''),
('''    for i in 0..3 {
        let v = [0.16f32, 0.10, 0.05][i];''','''    for i in 0..s.dice.int(2, 4) as usize {
        let v = [0.16f32, 0.10, 0.05, 0.03][i];'''),
])

# ------------------------------------------------------------------------------------------------ the Two
edit("station/two.rs",[
('.sign(F::Front, "WAIT"','.kept(F::Front, "WAIT"'),
('''        k.arm("holds", at([1.10, 2.62, -0.86])''','''        // (bone and string, and nothing round it: there are three of them, and each has to be one thing from the end of the street)
        k.bare = true;
        k.arm("holds", at([1.10, 2.62, -0.86])'''),
('''Size { upper: 1.66, fore: 1.62, heft: 0.095 }, look, Tool::Hand(0.24))
    });''','''Size { upper: 1.66, fore: 1.62, heft: 0.095 }, look, Tool::Hand(0.24))
    });
    k.bare = false;'''),
('''    // ---- the lamp goes higher, and is swung to and fro: here. Here
''','''    // ---- the hand slips, once; and has them again before anybody has said a word
    let from = (t0 + 2.5).max(7.6);
    let mut quiet = from;
    if near - 3.0 > from && s.dice.chance(0.6) {
        let q = s.dice.range(from, near - 3.0);
        a.t = a.t.max(q);
        s.open(&a, 0.6, 0.10, Ease::Out);
        s.to(&mut a, collar.off([-0.05, -0.17, 0.10]), 0.15, Ease::In);
        s.sound(a.t - 0.08, "arm.mill.scrape", collar, 0.6, 1.1);
        s.to(&mut a, collar, 0.20, Ease::Snap);
        s.open(&a, 0.12, 0.10, Ease::Snap);
        s.sound(a.t, "arm.mill.finger", collar, 0.7, 0.75);
        for (i, v) in [3.6f32, -2.4, 1.4, -0.6, 0.0].into_iter().enumerate() { s.go(d.swing, Dof::RZ, q + 0.10 + 0.55 * i as f32, 0.55, v, Ease::Sway); }
        s.cue(q + 0.1, What::Jolt(0.05));
        if j.awake { s.fight(0, q, 0.2, 1.0); s.fight(0, q + 1.1, 1.0, 0.25 + 0.4 * j.fight); }
        quiet = q + 3.0;
    }
    // ---- and the lamp goes out; is shaken; and burns again
    if near - 4.0 > quiet && s.dice.chance(0.6) {
        let (q, light) = (s.dice.range(quiet, near - 4.0), lamp_on(rig, "glow.lamp"));
        c.t = c.t.max(q + 0.7);
        s.lamp(light, q, 0.12, 0.15);
        s.lamp(light, q + 0.12, 0.10, 0.6);
        s.lamp(light, q + 0.22, 0.10, 0.0);
        s.sound(q, "arm.mill.snick", Spot::On(rig.arms[c.arm].tool, Vec3::ZERO), 0.4, 0.8);
        for _ in 0..2 { s.to(&mut c, up.off([0.0, -0.13, 0.0]), 0.14, Ease::In); s.sound(c.t, "arm.mill.clink", up, 0.4, 1.2); s.to(&mut c, up, 0.16, Ease::Out); }
        s.lamp(light, c.t - 0.1, 0.25, 1.3);
    }
    // ---- the lamp goes higher, and is swung to and fro: here. Here
'''),
('''    b.t = b.t.max(t);
    s.open(&b, 1.0, 0.5, Ease::Soft);
    s.wait(&mut b, 0.4);''','''    // (the one at the shoe first, and then the one that has them; or the other way about, and for a moment they hang by a shoe)
    let shoe = s.dice.chance(0.6);
    b.t = b.t.max(t + if shoe { 0.0 } else { 0.55 });
    s.open(&b, 1.0, if shoe { 0.5 } else { 0.3 }, Ease::Soft);
    s.wait(&mut b, if shoe { 0.4 } else { 0.25 });'''),
('''    a.t = a.t.max(t + 0.45);
''','''    a.t = a.t.max(t + if shoe { 0.45 } else { 0.0 });
'''),
('''    let g = a.t;
    if talks { s.say(g, Voice::Victim, "go");''','''    let g = a.t.max(b.t - 0.35);
    if talks { s.say(g, Voice::Victim, "go");'''),
])

# ------------------------------------------------------------------------------------------------ the Pointsman
edit("station/points.rs",[
('.sign(F::Back, "NO"','.kept(F::Back, "NO"'),
('''            s.open(&h, 0.0, 0.15, Ease::Snap);
            throws(&mut s, rig, i, t, secs(2.4), 0.9);''','''            s.open(&h, 0.0, 0.15, Ease::Snap);
            if s.dice.chance(0.35) {
                // (it does not want to; he feels that before it has to go)
                let b = rig.bone(&format!("lever.{i}"));
                s.go(b, Dof::RX, t - 0.86, 0.13, 6.5, Ease::In);
                s.go(b, Dof::RX, t - 0.73, 0.22, 0.0, Ease::Snap);
                s.sound(t - 0.73, "arm.mill.stall", Spot::on(b, [0.0, GRIP, 0.0]), 0.45, 1.25);
            }
            throws(&mut s, rig, i, t, secs(2.4), 0.9);'''),
])

# ------------------------------------------------------------------------------------------------ the Tongue
edit("station/regulator.rs",[
('.sign(F::Front, if black { "STILL" } else { "UPRIGHT" }','.kept(F::Front, if black { "STILL" } else { "UPRIGHT" }'),
])

# ------------------------------------------------------------------------------------------------ the rolls
edit("station/stand.rs",[
('''struct Goes { bar: bool, turn: [Quat; 2] }
impl Goes {
    fn seat(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, x: f32, after: bool, e: Ease) -> f32 {
        if self.bar { s.seat(0, t, long, Spot::at([x, LINE, 0.0]), self.turn[after as usize], e) } else { s.go(rig.bone(if after { "slab" } else { "billet" }), Dof::X, t, long, x, e) }
    }''','''struct Goes {
    bar: bool,
    turn: [Quat; 2],
    /// what does not go as it should: it is thrown back once by the two of them before they bite; it comes out askew, by so many degrees; it stands still for a beat, half out
    refuses: bool,
    askew: f32,
    halts: bool,
}
impl Goes {
    fn seat(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, x: f32, after: bool, e: Ease) -> f32 {
        self.lies(s, rig, t, long, x, after, 0.0, e)
    }
    /// The same, and not quite straight.
    #[allow(clippy::too_many_arguments)]
    fn lies(&self, s: &mut Score, rig: &Rig, t: f32, long: f32, x: f32, after: bool, deg: f32, e: Ease) -> f32 {
        if self.bar { return s.seat(0, t, long, Spot::at([x, LINE, 0.0]), Quat::from_rotation_y(deg.to_radians()) * self.turn[after as usize], e); }
        let b = rig.bone(if after { "slab" } else { "billet" });
        if s.now(b, Dof::RY, t) != deg { s.go(b, Dof::RY, t, long, deg, e); }
        s.go(b, Dof::X, t, long, x, e)
    }'''),
('''        self.seat(s, rig, t, a - t, -0.34 * way, flat, Ease::Line);
        self.seat(s, rig, a, b - a, 0.0, flat, Ease::Line);''','''        if self.refuses && first {
            // (its edge comes against the two of them, and is thrown back; and at the second go they have it)
            let hits = t + (a - t) * (3.2 - 0.90) / (3.2 - 0.34);
            self.seat(s, rig, t, hits - t, -0.90 * way, flat, Ease::Line);
            self.seat(s, rig, hits, 0.28, -1.20 * way, flat, Ease::Out);
            let g = hits + 0.72;
            self.seat(s, rig, g, a - g, -0.34 * way, flat, Ease::In);
            s.sound(hits, "arm.mill.stall", Spot::at([-0.3 * way, LINE, 0.0]), 0.7, 0.8);
            s.fx(hits, 0.3, Fx::Sparks, Spot::at([-way * (HIDES + 0.05), LINE, -0.3]), [-way, 0.3, -0.4], 0.8);
            s.cue(hits, What::Jolt(0.18));
            if self.bar { s.cue(hits, What::Hurt(0.3)); s.fight(0, hits, 0.2, 0.7); s.fight(0, hits + 1.0, 0.6, 0.2); }
        } else {
            self.seat(s, rig, t, a - t, -0.34 * way, flat, Ease::Line);
        }
        self.seat(s, rig, a, b - a, 0.0, flat, Ease::Line);'''),
('''        self.seat(s, rig, c, d - c, 3.2 * way, true, Ease::Line);
''','''        if first {
            // ---- out of the lips: askew, till a finger has put it straight; and it may stand still for a beat, when it is half out
            let x = |q: f32| (0.34 + (3.2 - 0.34) * (q - c) / (d - c)) * way;
            let straight = d - secs(8.0) + 1.80;
            self.lies(s, rig, c, straight - c, x(straight), true, self.askew, Ease::Line);
            let q = straight + 0.30;
            self.lies(s, rig, straight, 0.30, x(q), true, 0.0, Ease::Line);
            if self.halts {
                let stops = c + secs(5.4);
                self.seat(s, rig, q, stops - q, x(stops), true, Ease::Line);
                self.seat(s, rig, stops + secs(1.0), d - stops - secs(1.0), 3.2 * way, true, Ease::Line);
                s.sound(stops, "arm.mill.stall", Spot::at([way * 0.8, LINE, 0.0]), 0.6, 0.7);
                s.cue(stops, What::Jolt(0.10));
                s.sound(stops + secs(1.0), "arm.mill.start", Spot::at([way * 1.6, LINE, 0.0]), 0.5, 0.9);
            } else {
                self.seat(s, rig, q, d - q, 3.2 * way, true, Ease::Line);
            }
        } else {
            self.seat(s, rig, c, d - c, 3.2 * way, true, Ease::Line);
        }
'''),
('''    let goes = Goes { bar: some, turn: [if n == 0 { lies_long() } else { lies_flat() }, lies_flat()] };
''','''    // (behind the last a number is struck into them as they go by: there nothing may stand still)
    let goes = Goes {
        bar: some,
        turn: [if n == 0 { lies_long() } else { lies_flat() }, lies_flat()],
        refuses: s.dice.chance(0.40),
        askew: if s.dice.chance(0.65) { s.dice.sign() * s.dice.range(1.6, 3.6) } else { 0.0 },
        halts: n != 4 && s.dice.chance(0.35),
    };
'''),
])
print("laid in")
