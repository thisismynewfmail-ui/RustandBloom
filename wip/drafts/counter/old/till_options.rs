
/// Where somebody lays what they want to know the price of; where whoever pays holds out their hand, as nearly as one knows; and where they have their face.
const WARE: Vec3 = Vec3::new(0.02, TOP + 0.03, -0.36);
const HELD_OUT: Vec3 = Vec3::new(0.02, 1.03, -0.53);

/// What is it worth? She leans out over the thing; the hand turns it once, and does not take it; the figures run.
fn price(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let thing = w.user(J::HandR, [0.0; 3]);
    let face = w.user(J::Face, [0.0; 3]);
    let eyes_first = s.dice.chance(0.5) || w.m.omits();
    let (t_eye, t_hand) = if eyes_first { (0.0, w.secs(0.42)) } else { (w.secs(0.45), 0.0) };
    let turn = s.dice.range(-5.0, 9.0);
    // ---- the eyes
    if !w.m.omits() {
        w.sees(s, t_eye, thing);
        w.leans(s, t_eye, w.secs(0.5), s.dice.clone().range(0.045, 0.070), s.dice.clone().range(11.0, 17.0), turn, w.e(Ease::Stalk));
        let t = t_eye + w.secs(0.55);
        w.squints(s, t, t + w.secs(0.7), 0.55);
    }
    // ---- the hand
    p.h.t = t_hand;
    let mut said = w.secs(1.5) + if eyes_first { 0.0 } else { 0.1 };
    match w.m.mood {
        Mood::Quiet => {
            // it lies where it is, and one finger lifts itself
            let f = w.fingers[0];
            let t = p.h.t + w.m.waits;
            s.go(f, Dof::RX, t, 0.35, 24.0, Ease::Notch(3));
            s.go(f, Dof::RX, t + 0.9, 0.5, OFFERS[0], Ease::Soft);
            said = t + 0.5;
            p.h.t = t + 1.4;
        }
        Mood::Afraid => {
            // from as far off as it can, with one finger; and back at once, to where it can hold on to something
            w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
            let a = aim(HELD_OUT + Vec3::new(0.03, 0.0, 0.05), FORE, Vec3::new(-0.25, -0.12, -1.0), Vec3::Y);
            p.goes_to(s, Spot::At(a.tip), a, w.secs(0.34), Ease::Snap, [0.0, 0.08, 0.0]);
            s.shake(&p.h, 0.5, w.m.tremor.max(0.004), 10.0);
            for _ in 0..s.dice.int(1, 2) { let b = Aim { tip: a.tip + Vec3::new(0.0, 0.03, 0.07), ..a }; p.goes(s, b, 0.10, Ease::Out, [0.0; 3]); p.goes(s, a, 0.11, Ease::Snap, [0.0; 3]); s.sound(p.h.t, "arm.mill.head.tick", Spot::At(a.tip), 0.3, 1.2); }
            w.clings(s, p, 0.28);
        }
        _ => {
            w.shapes(s, p, &READY, w.secs(0.30), Ease::Soft);
            let from = Vec3::new(-0.42, -0.66, -0.62);
            let a = aim(HELD_OUT + Vec3::Y * 0.02, PINCH, from, Vec3::new(-0.15, 0.62, -0.77));
            let act = w.m.act(s, p.h.t, 0.42 * w.k);
            p.h.t = act.t;
            p.goes_to(s, thing, a, act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Stalk) }, [0.05, 0.14, 0.0]);
            act.house(s, &w.q, Grip { off: false }.at(w.rig));
            w.shapes(s, p, &PINCHES, 0.10, Ease::Hit);
            s.sound(p.h.t + 0.08, "arm.mill.head.finger", thing, 0.3, 1.2);
            p.waits(s, 0.10);
            // once round, one way or the other; there may be something written underneath
            let round = s.dice.sign() * s.dice.range(65.0, 105.0);
            let long = w.secs(s.dice.range(0.28, 0.46));
            let e = *s.dice.pick(&[Ease::Snap, Ease::Soft, Ease::Notch(4)]);
            s.roll(&p.h, a.roll + round, long, w.e(e));
            p.waits(s, long + w.secs(s.dice.clone().range(0.05, 0.25)));
            if s.dice.chance(0.4) { s.roll(&p.h, a.roll + round * 0.2, long * 0.8, Ease::Soft); p.waits(s, long * 0.8); }
            w.shapes(s, p, &READY, 0.12, Ease::Out);
            said = said.max(p.h.t - w.secs(0.15));
        }
    }
    // ---- what it comes to
    let t = (said - w.secs(0.85)).max(0.05);
    w.runs(s, t, w.secs(0.85), j.much);
    s.deed(said, Deed::Serve(0));
    if w.q.n == 0 && throat::awake(j) { s.say(said, Voice::Head, "till.price"); }
    if !w.m.omits() { w.sees(s, said - 0.05, face); }
    w.leans(s, said, w.secs(0.5), 0.0, if w.m.kind() { 4.0 } else { 0.0 }, 0.0, Ease::Soft);
    // ---- and then: the counter is knocked on, or the thing is patted, or the hand only goes
    if !matches!(w.m.mood, Mood::Quiet | Mood::Afraid) {
        if w.m.kind() {
            w.shapes(s, p, &FLAT, 0.16, Ease::Soft);
            for _ in 0..2 { let a = aim(HELD_OUT + Vec3::new(0.0, 0.035, 0.02), PALM, Vec3::new(-0.35, -0.15, -1.0), Vec3::Y); p.goes(s, a, 0.13, Ease::Soft, [0.0, 0.02, 0.0]); p.goes(s, Aim { tip: a.tip - Vec3::Y * 0.022, ..a }, 0.09, Ease::Soft, [0.0; 3]); }
        } else if w.m.is(Mood::Cross) || s.dice.chance(0.35) {
            w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
            p.goes(s, aim(WARE + Vec3::new(0.09, -0.026, 0.05), FORE, Vec3::new(-0.35, -0.42, -0.84), Vec3::new(-0.2, 0.9, -0.4)), w.secs(0.22), Ease::Hit, [0.0, 0.04, 0.0]);
            let n = s.dice.int(1, 3) as usize;
            w.knocks(s, p, n, w.m.hard);
        }
    }
    w.goes_home(s, p, w.secs(0.45));
    let t = p.h.t.max(said + w.secs(0.75));
    w.naughts(s, t - 0.15);
    s.end(t + 0.25);
}

/// Nothing in one's hand. Its own opens beneath, and waits; and shuts, finger by finger.
fn naught(s: &mut Score, w: &Work, p: &mut Palm) {
    let theirs = w.user(J::HandR, [0.0; 3]);
    w.sees(s, 0.0, theirs);
    if s.dice.chance(0.4) && !w.m.omits() { p.h.t = 0.05; let n = s.dice.int(1, 2) as usize; w.knocks(s, p, n, 0.8 * w.m.hard); }
    let act = w.m.act(s, p.h.t, 0.44 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &OFFERS, act.long * 0.9, Ease::Soft);
    // (whoever has given up holds it out only two thirds of the way; whoever is afraid keeps it near)
    let out = match w.m.mood { Mood::Quiet => 0.13, Mood::Afraid => 0.10, _ => 0.0 };
    let at = Vec3::new(0.03 + out * 0.5, TOP + 0.075, -0.455 + out);
    let f = Vec3::new(-0.45, 0.10, -0.90);
    p.goes(s, aim(at, HOLLOW, f, Vec3::new(0.10, -1.0, -0.10)), act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Soft) }, [0.02, 0.10, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    if act.tremor > 0.0 { s.shake(&p.h, 1.2, act.tremor, 9.0); }
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(at), 0.2, 0.8);
    w.leans(s, act.t, w.secs(0.5), 0.030, 9.0, s.dice.clone().range(-4.0, 4.0), w.e(Ease::Soft));
    // ---- well?
    let said = p.h.t + w.secs(s.dice.range(0.35, 0.6));
    let beckons = if w.m.omits() { 0 } else { s.dice.int(0, 2) };
    p.waits(s, w.secs(0.18));
    for _ in 0..beckons {
        let mut c = OFFERS;
        for i in [0usize, 3, 6] { c[i] -= 34.0; c[i + 1] -= 30.0; }
        w.shapes(s, p, &c, 0.15, Ease::Snap);
        p.waits(s, 0.17);
        w.shapes(s, p, &OFFERS, 0.16, Ease::Out);
        p.waits(s, 0.19);
    }
    s.deed(said, Deed::Serve(0));
    if throat::awake(w.j) { s.say(said, Voice::Head, "till.naught"); }
    w.sees(s, said, w.user(J::Face, [0.0; 3]));
    // the drums go once all round, and come to nothing
    for (i, d) in w.drums.into_iter().enumerate() {
        let i = if s.dice.chance(0.5) { i } else { 4 - i } as f32;
        let t = said - 0.30 + 0.05 * i;
        let e = s.go(d, Dof::RX, t, w.secs(0.55), 360.0, Ease::Out);
        s.sound(e, "arm.mill.head.drum", Spot::On(d, Vec3::ZERO), 0.32, 0.9 + 0.05 * i);
        s.go(d, Dof::RX, e + 0.6, 0.001, 0.0, Ease::Line);
    }
    let w_ = w.secs(s.dice.range(0.15, 0.7)) * if w.m.is(Mood::Cross) { 0.4 } else { 1.0 };
    p.h.t = p.h.t.max(said + w_);
    // ---- it shuts, a finger at a time, and is drawn in
    let mut order = [2usize, 1, 0];
    if s.dice.chance(0.3) { order.reverse(); }
    for f in order {
        let (a, b) = (w.fingers[f * 2], w.fingers[f * 2 + 1]);
        s.go(a, Dof::RX, p.h.t, w.secs(0.13), FIST[f * 3], w.e(Ease::Snap));
        s.go(b, Dof::RX, p.h.t + 0.02, w.secs(0.13), FIST[f * 3 + 1], w.e(Ease::Snap));
        s.sound(p.h.t + 0.10, "arm.mill.head.finger", Spot::On(a, Vec3::ZERO), 0.25, 1.1 - 0.1 * f as f32);
        p.waits(s, w.secs(0.085));
    }
    w.leans(s, p.h.t, w.secs(0.5), 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.35); }
    p.waits(s, 0.06);
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// Money. Taken out of the palm, held to her eye, rung, swallowed; the drawer goes through her; change is counted, and pushed over.
fn sale(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let n = if j.kind > 0 { j.kind.min(4) as usize } else { s.dice.int(1, 3) as usize };
    // whoever stands too far off to give it has put it in the dish
    let dish = Vec3::from(DISH) + Vec3::Y * 0.013;
    let far = j.at != Vec3::ZERO && -j.at.z > 1.25;
    let (from, about) = if far { (Spot::At(dish), dish) } else { (w.user(J::HandR, [0.0; 3]), HELD_OUT) };
    if far { w.lies(s, 0, 0.0, dish); s.sound(0.0, "arm.mill.head.coin", from, 0.4, 1.1); }
    let omits = w.m.omits();
    w.sees(s, 0.0, if omits { w.user(J::Chest, [0.0; 3]) } else { from });
    w.runs(s, 0.05, w.secs(0.9), j.much);
    // ---- it comes over the palm, stops, looks, and takes it
    let act = w.m.act(s, 0.0, 0.46 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &READY, act.long * 0.7, Ease::Soft);
    let a = w.from_above(s, about);
    let arc = [s.dice.range(-0.04, 0.06), s.dice.range(0.10, 0.18), 0.0];
    p.goes_to(s, from, a, act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Stalk) }, arc);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    if act.tremor > 0.0 { s.shake(&p.h, 0.4, act.tremor * 0.6, 10.0); }
    w.shapes(s, p, &PINCHES, 0.09, Ease::Hit);
    p.waits(s, 0.07);
    if far { w.is_there(s, w.loose[0], p.h.t, false); }
    w.is_there(s, w.coin, p.h.t, true);
    s.sound(p.h.t, "arm.mill.head.coin", from, 0.3, 1.4);
    p.waits(s, 0.05);
    // ---- to the eye and to the plate, one or the other first; whoever has gone quiet does neither
    let eye_first = s.dice.chance(0.5);
    let looks = !omits && (!w.m.is(Mood::Afraid) || s.dice.chance(0.5));
    let rings = !omits;
    for step in 0..2 {
        if (step == 0) == eye_first {
            if !looks { continue; }
            let face = Spot::Of(0, J::Face, Vec3::new(0.070, -0.012, -0.105));
            let a = aim(Vec3::new(-0.10, 1.245, -0.255), PINCH, Vec3::new(-0.88, 0.40, -0.16), Vec3::new(0.10, 0.20, -1.0));
            p.goes_to(s, face, a, w.secs(0.38), w.e(Ease::Soft), [0.07, 0.03, -0.05]);
            let t = p.h.t;
            w.sees(s, t - 0.15, Spot::On(w.rig.arms[w.arm].tool, Vec3::new(0.0, -GRIP, 0.0)));
            let hold = w.secs(s.dice.range(0.26, 0.60)) * if w.m.is(Mood::Cross) { 1.5 } else { 1.0 };
            w.squints(s, t - 0.1, t + hold, 0.45);
            // turned over between two fingers, once or twice
            for i in 0..s.dice.int(1, 2) { let b = w.coin; let v = s.now(b, Dof::RX, t); s.go(b, Dof::RX, t + 0.06 + 0.2 * i as f32, 0.14, v + 180.0, Ease::Snap); let f = w.fingers[0]; let v = s.now(f, Dof::RX, t); s.go(f, Dof::RX, t + 0.05 + 0.2 * i as f32, 0.07, v + 7.0, Ease::Out); s.go(f, Dof::RX, t + 0.13 + 0.2 * i as f32, 0.07, v, Ease::Soft); }
            p.waits(s, hold);
        } else if rings {
            let plate = Vec3::new(0.045, TOP + 0.024, -0.205);
            let a = aim(plate, PINCH, Vec3::new(-0.42, -0.76, -0.50), Vec3::new(-0.05, 0.52, -0.85));
            let up = Aim { tip: a.tip + Vec3::Y * 0.045, ..a };
            w.sees(s, p.h.t + 0.1, Spot::At(plate));
            p.goes(s, up, w.secs(0.30), w.e(Ease::Soft), [0.04, 0.03, 0.0]);
            let wrong = s.dice.chance(0.08) || w.m.is(Mood::Cross) && s.dice.chance(0.35);
            for again in 0..if wrong { 2 } else { 1 } {
                let bad = wrong && again == 0;
                for i in 0..s.dice.int(1, 3) {
                    p.goes(s, a, 0.06, Ease::Hit, [0.0; 3]);
                    s.sound(p.h.t, "arm.mill.head.coin", Spot::At(plate), 0.6 * w.m.hard, if bad { 0.72 } else { 1.7 } + 0.05 * i as f32);
                    p.goes(s, Aim { tip: a.tip + Vec3::Y * 0.030, ..a }, 0.08, Ease::Out, [0.0; 3]);
                }
                if bad {
                    // that is not how it ought to sound. It hears it out; it looks at whoever gave it
                    w.sees(s, p.h.t + 0.1, w.user(J::Face, [0.0; 3]));
                    s.go(w.q.seat, Dof::RZ, p.h.t, 0.25, 8.0, Ease::Soft);
                    let hold = w.secs(s.dice.range(0.45, 0.9));
                    p.waits(s, hold);
                    s.go(w.q.seat, Dof::RZ, p.h.t, 0.25, 0.0, Ease::Soft);
                    w.sees(s, p.h.t, Spot::At(plate));
                }
            }
        }
    }
    // ---- down it goes
    let a = aim(MOUTH + Vec3::Y * 0.018, PINCH, Vec3::new(-0.40, -0.80, -0.40), Vec3::new(-0.35, 0.40, -0.85));
    p.goes(s, a, w.secs(if omits { 0.42 } else { 0.30 }), w.e(Ease::Snap), [0.0, 0.06, 0.0]);
    w.shapes(s, p, &READY, 0.09, Ease::Out);
    let down = w.swallows(s, p.h.t + 0.03);
    w.sees(s, p.h.t, Spot::At(MOUTH));
    // ---- and through her
    let out = down + w.secs(s.dice.range(0.05, 0.22));
    let open = w.opens(s, out, 1.0);
    s.deed(out + 0.04, Deed::Serve(0));
    if !omits { w.sees(s, open + 0.25, w.user(J::HandR, [0.0; 3])); }
    // ---- change: one dip into the drawer, and then it deals: into a row, on a pile, or into the palm. Whoever has given up brings a heap, and does not count
    p.h.t = p.h.t.max(out + 0.10);
    let well = [0.163f32, 0.275, 0.387][s.dice.below(3)];
    let into = Vec3::new(well, 0.795, -0.545 + s.dice.range(-0.03, 0.05));
    p.goes(s, aim(into, PINCH, Vec3::new(-0.12, -0.90, -0.42), Vec3::new(0.0, 0.42, -0.90)), w.secs(0.34), w.e(Ease::Soft), [0.0, 0.05, 0.0]);
    w.shapes(s, p, &PINCHES, 0.10, Ease::Hit);
    s.sound(p.h.t + 0.05, "arm.mill.head.coin", Spot::At(into), 0.35, 0.95);
    p.waits(s, 0.10);
    w.is_there(s, w.coin, p.h.t, true);
    let kind = w.m.kind();
    let all = n + kind as usize;
    let mode = if omits { 3 } else if kind { 0 } else { s.dice.weighted(&[1.0, 0.8, if far { 0.0 } else { 0.7 }]) };
    let place = |i: usize| match mode { 1 => Vec3::new(0.045, TOP + 0.0045 + 0.0068 * i as f32, -0.348), 3 => Vec3::new(0.06 + 0.024 * (i as f32 - 0.8), TOP + 0.0045 + 0.004 * (i % 2) as f32, -0.335 + 0.017 * ((i * 7 % 3) as f32 - 1.0)), _ => Vec3::new(0.100 - 0.050 * i as f32, TOP + 0.0045, -0.350) };
    let mut lying = vec![];
    if mode == 2 {
        // into the palm, one after another, and each is let go a finger's breadth above it
        for i in 0..all {
            let a = w.from_above(s, HELD_OUT);
            p.goes_to(s, w.user(J::HandR, [0.0; 3]), a, if i == 0 { w.secs(0.36) } else { 0.11 }, w.e(Ease::Soft), [0.0, if i == 0 { 0.08 } else { 0.03 }, 0.0]);
            w.shapes(s, p, &READY, 0.06, Ease::Out);
            s.sound(p.h.t + 0.04, "arm.mill.head.coin", w.user(J::HandR, [0.0; 3]), 0.35, 1.1 + 0.07 * i as f32);
            p.waits(s, 0.05);
            if i + 1 == all { w.is_there(s, w.coin, p.h.t, false); } else { w.shapes(s, p, &PINCHES, 0.06, Ease::Hit); p.waits(s, 0.05); }
        }
    } else {
        for i in 0..all {
            let at = place(i);
            let up = at + Vec3::Y * if omits { 0.05 } else { 0.026 };
            let a = aim(up, PINCH, Vec3::new(-0.30, -0.78, -0.55), Vec3::new(-0.10, 0.52, -0.85));
            let long = if i == 0 { w.secs(0.36) } else if omits { 0.02 } else { w.secs(0.125) };
            p.goes(s, a, long, if i == 0 { w.e(Ease::Soft) } else { Ease::Snap }, [0.0, if i == 0 { 0.07 } else { 0.012 }, 0.0]);
            // (the thumb lets one go)
            let b = w.fingers[7];
            s.go(b, Dof::RX, p.h.t - 0.02, 0.05, PINCHES[12] + 16.0, Ease::Out);
            s.go(b, Dof::RX, p.h.t + 0.04, 0.05, PINCHES[12], Ease::Hit);
            w.falls(s, i, p.h.t, up, at, 0.42 * w.m.hard);
            lying.push((i, at));
            if !omits { p.waits(s, 0.045); w.sees(s, p.h.t, Spot::At(at)); }
        }
        w.is_there(s, w.coin, p.h.t, false);
        p.waits(s, w.secs(0.10));
        if kind {
            // ---- one too many. It is covered with a finger until the others have been taken
            let (last, at) = lying[all - 1];
            w.shapes(s, p, &COVERS, 0.20, Ease::Soft);
            p.goes(s, aim(at + Vec3::Y * 0.010, FORE, Vec3::new(-0.55, -0.30, -0.80), Vec3::new(-0.1, 0.95, -0.3)), w.secs(0.24), Ease::Soft, [0.0, 0.03, 0.0]);
            w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
            s.smile(0, p.h.t, 0.4, Some(0.5));
            let hold = w.secs(s.dice.range(0.35, 0.8));
            // the others are in their hand; and now this one, quickly
            for (i, at) in &lying[..all - 1] { let t = p.h.t + s.dice.range(0.10, 0.3); let e = w.puts(s, *i, t, 0.16, Vec3::new(at.x, at.y, -0.415), Ease::Soft); let e = w.puts(s, *i, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop); w.is_there(s, w.loose[*i], e, false); s.sound(e, "arm.mill.head.coin", w.user(J::HandR, [0.0; 3]), 0.25, 1.1); }
            p.waits(s, hold);
            let to = Vec3::new(at.x + 0.01, at.y, -0.418);
            let t = p.h.t;
            p.goes(s, aim(to + Vec3::Y * 0.010, FORE, Vec3::new(-0.55, -0.30, -0.80), Vec3::new(-0.1, 0.95, -0.3)), 0.20, Ease::Soft, [0.0; 3]);
            let e = w.puts(s, last, t, 0.20, to, Ease::Soft);
            let e = w.puts(s, last, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
            w.is_there(s, w.loose[last], e, false);
            s.smile(0, p.h.t + 0.5, 0.4, Some(0.0));
            s.smile(0, p.h.t + 0.95, 0.02, None);
        } else {
            w.pushes(s, p, &lying, w.secs(if omits { 0.7 } else { 0.48 }));
        }
        w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
    }
    // ---- shut
    if w.m.tells() { w.chatters(s, p.h.t - 0.1, 0.45); }
    let shut = w.shuts(s, p);
    w.goes_home(s, p, w.secs(0.55));
    w.naughts(s, shut + 0.15);
    s.end(p.h.t.max(shut + 0.55) + 0.1);
}

/// Not enough. Drawn apart and counted, looked at, and pushed back one by one. It keeps a finger on the last.
fn short(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let n = if j.kind > 0 { j.kind.min(4) as usize } else { s.dice.int(2, 4) as usize };
    // ---- they have been laid down, as they fell
    let mut lying: Vec<(usize, Vec3)> = (0..n).map(|i| (i, Vec3::new(0.055 + s.dice.range(-0.030, 0.030), TOP + 0.0045 + 0.004 * (i % 2) as f32, -0.330 + s.dice.range(-0.028, 0.028)))).collect();
    for (i, at) in &lying { let t = 0.02 + 0.07 * *i as f32; w.falls(s, *i, t, *at + Vec3::Y * 0.06, *at, 0.4); }
    w.sees(s, 0.1, Spot::At(WARE));
    w.leans(s, 0.1, w.secs(0.45), 0.035, 12.0, s.dice.clone().range(-3.0, 3.0), w.e(Ease::Soft));
    // ---- one finger draws them apart, into a row; the drum counts with it. Twice, if it cannot believe it
    let act = w.m.act(s, 0.12, 0.40 * w.k);
    p.h.t = act.t;
    w.shapes(s, p, &POINTS, act.long * 0.8, w.e(Ease::Soft));
    let f = Vec3::new(-0.38, -0.46, -0.80);
    let b = Vec3::new(-0.15, 0.88, -0.44);
    let on = |at: Vec3| aim(at + Vec3::Y * 0.010, FORE, f, b);
    let step = if s.dice.chance(0.5) { 1.0 } else { -1.0 };
    let place = |i: usize| Vec3::new(0.055 - step * 0.052 * (i as f32 - (n as f32 - 1.0) * 0.5), TOP + 0.0045, -0.300);
    p.goes(s, on(lying[0].1), act.long, if act.halts.is_some() { act.ease } else { w.e(Ease::Soft) }, [0.0, 0.05, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    let small = w.drums[3];
    let total = j.much.max(0.0);
    let mut sum = 0.0;
    for i in 0..n {
        if i > 0 { p.goes(s, on(lying[i].1), w.secs(0.13), Ease::Snap, [0.0, 0.03, 0.0]); }
        let to = place(i);
        let long = w.secs(0.15);
        w.puts(s, lying[i].0, p.h.t, long, to, w.e(Ease::Snap));
        p.goes(s, on(to), long, w.e(Ease::Snap), [0.0; 3]);
        s.sound(p.h.t, "arm.mill.head.coin", Spot::At(to), 0.3, 1.0 + 0.08 * i as f32);
        lying[i].1 = to;
        sum += 1.0;
        s.go(small, Dof::RX, p.h.t - 0.05, 0.10, sum * 36.0, Ease::Hit);
        w.sees(s, p.h.t, Spot::At(to));
    }
    if s.dice.chance(0.35) || w.m.is(Mood::Cross) {
        for i in (0..n).rev() { p.goes(s, on(lying[i].1), w.secs(0.10), Ease::Snap, [0.0, 0.020, 0.0]); s.sound(p.h.t, "arm.mill.head.tick", Spot::At(lying[i].1), 0.35, 1.1); }
    }
    // ---- so much it is, and so much it ought to be: they stand beside one another
    let said = p.h.t + w.secs(0.15);
    if total > 0.0 { w.runs(s, said - 0.25, w.secs(0.5), total); }
    s.deed(said, Deed::Serve(0));
    if throat::awake(j) { s.say(said, Voice::Head, "till.short"); }
    if !w.m.omits() { w.sees(s, said, w.user(J::Face, [0.0; 3])); }
    w.leans(s, said, w.secs(0.4), 0.015, 2.0, 0.0, Ease::Soft);
    let look = w.secs(s.dice.range(0.35, 0.8)) * if w.m.is(Mood::Afraid) { 0.4 } else { 1.0 };
    p.waits(s, look);
    // ---- back they go; which one it finds it hardest to part with is a matter of taste
    let keep = s.dice.below(n);
    let mut order: Vec<usize> = (0..n).filter(|i| *i != keep).collect();
    if s.dice.chance(0.5) { order.reverse(); }
    order.push(keep);
    for (o, i) in order.into_iter().enumerate() {
        let (c, at) = lying[i];
        let last = o + 1 == n;
        p.goes(s, on(at), w.secs(if last { 0.24 } else { 0.14 }), if last { Ease::Stalk } else { w.e(Ease::Snap) }, [0.0, 0.03, 0.0]);
        if last {
            // a finger stays on it
            let hold = w.secs(s.dice.range(0.4, 1.3)) * if w.m.is(Mood::Afraid) { 0.3 } else { 1.0 };
            w.sees(s, p.h.t, Spot::At(at));
            for r in 0..2 { let v = s.now(w.fingers[1], Dof::RX, p.h.t); s.go(w.fingers[1], Dof::RX, p.h.t + 0.10 + hold * 0.4 * r as f32, 0.10, v - 9.0, Ease::Soft); s.go(w.fingers[1], Dof::RX, p.h.t + 0.22 + hold * 0.4 * r as f32, 0.10, v, Ease::Soft); }
            p.waits(s, hold);
            w.sees(s, p.h.t, w.user(J::Face, [0.0; 3]));
        }
        let to = Vec3::new(at.x, at.y, -0.418);
        let long = w.secs(if last { 0.34 } else { 0.17 });
        let t = p.h.t;
        p.goes(s, on(to), long, w.e(Ease::Soft), [0.0; 3]);
        let e = w.puts(s, c, t, long, to, w.e(Ease::Soft));
        let e = w.puts(s, c, e, 0.10, Vec3::new(at.x * 0.7, TOP - 0.055, -0.475), Ease::Drop);
        w.is_there(s, w.loose[c], e, false);
        s.sound(e, "arm.mill.head.coin", Spot::At(Vec3::new(at.x, TOP - 0.05, -0.47)), 0.3, 1.2 - 0.07 * o as f32);
    }
    w.leans(s, p.h.t, w.secs(0.4), 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.3); }
    w.goes_home(s, p, w.secs(0.5));
    w.naughts(s, p.h.t - 0.30);
    s.end(p.h.t + 0.1);
}

/// Not to them, or not at this hour: the hand lies flat over it, and draws it back a hand's breadth. `kind` 1: the shop is shut, and the hand is under its strap; only a finger says so.
fn refuse(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let said;
    if j.kind == 1 {
        w.holds(s, &FLAT);
        let f = w.fingers[0];
        let t = w.m.waits + 0.15;
        s.go(f, Dof::RX, t, 0.22, 44.0, Ease::Stalk);
        s.go(w.fingers[1], Dof::RX, t, 0.22, 24.0, Ease::Soft);
        said = t + 0.55;
        let mut u = t + 0.40;
        for i in 0..s.dice.int(2, 4) { u = s.go(f, Dof::RZ, u, 0.13, if i & 1 == 0 { 15.0 } else { -15.0 }, Ease::Soft); }
        s.go(f, Dof::RZ, u, 0.12, -4.0, Ease::Soft);
        s.go(f, Dof::RX, u + 0.25, 0.10, 12.0, Ease::Hit);
        s.go(w.fingers[1], Dof::RX, u + 0.25, 0.10, 20.0, Ease::Soft);
        s.sound(u + 0.35, "arm.mill.head.knuckle", Spot::On(f, Vec3::ZERO), 0.4, 1.3);
        w.sees(s, 0.1, w.user(J::Face, [0.0; 3]));
        s.deed(said, Deed::Serve(0));
        if throat::awake(j) { s.say(said, Voice::Head, "till.shut"); }
        s.go(w.q.seat, Dof::RY, said, 0.5, s.dice.sign() * 14.0, Ease::Soft);
        s.go(w.q.seat, Dof::RY, u + 0.9, 0.7, 0.0, Ease::Soft);
        s.end(u + 1.7);
        return;
    }
    // ---- it is over it before one has let go, or it takes its time, and one sees it coming
    let slow = s.dice.chance(0.5) && !w.m.is(Mood::Cross);
    w.sees(s, 0.0, Spot::At(WARE));
    let act = w.m.act(s, 0.02, if slow { 0.80 } else { 0.28 } * w.k);
    p.h.t = act.t;
    let f = Vec3::new(-0.62, -0.05, -0.78);
    w.shapes(s, p, &FLAT, act.long * 0.9, Ease::Soft);
    p.goes(s, aim(WARE + Vec3::new(0.0, 0.004, -0.030), PALM, f, Vec3::Y), act.long, if act.halts.is_some() { act.ease } else if slow { Ease::Stalk } else { w.e(Ease::Hit) }, [0.0, if slow { 0.10 } else { 0.05 }, 0.0]);
    act.house(s, &w.q, Grip { off: false }.at(w.rig));
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(WARE), if slow { 0.35 } else { 0.75 } * w.m.hard, 0.75);
    if !slow { s.cue(p.h.t, What::Jolt(0.02)); }
    said = p.h.t + w.secs(0.35);
    s.deed(said, Deed::Serve(0));
    if throat::awake(j) { s.say(said, Voice::Head, "till.refuse"); }
    // ---- drawn back
    p.waits(s, w.secs(s.dice.clone().range(0.10, 0.45)));
    let back = w.secs(s.dice.range(0.35, 0.7));
    p.goes(s, aim(WARE + Vec3::new(0.012, 0.004, 0.080), PALM, f, Vec3::Y), back, if slow { Ease::Oil } else { w.e(Ease::Soft) }, [0.0; 3]);
    s.sound(p.h.t - back, "arm.mill.head.leaf", Spot::At(WARE), 0.25, 0.7);
    // she looks at them all the while, or she looks away
    if s.dice.chance(0.5) && !w.m.is(Mood::Cross) || w.m.is(Mood::Afraid) {
        let side = s.dice.sign();
        w.sees(s, said - 0.1, Spot::On(w.q.seat, Vec3::new(side * 1.5, 0.05, -1.4)));
        s.go(w.q.seat, Dof::RY, said - 0.1, w.secs(0.5), -side * 17.0, Ease::Soft);
    } else {
        w.sees(s, said - 0.1, w.user(J::Face, [0.0; 3]));
        w.leans(s, said - 0.1, w.secs(0.4), 0.02, -5.0, 0.0, w.e(Ease::Soft));
    }
    // ---- and one finger stands up
    if s.dice.chance(0.55) {
        let (a, b) = (w.fingers[0], w.fingers[1]);
        let t = p.h.t;
        s.go(a, Dof::RX, t, 0.18, 52.0, w.e(Ease::Snap));
        s.go(b, Dof::RX, t, 0.18, 24.0, Ease::Soft);
        let mut u = t + 0.24;
        for i in 0..s.dice.int(2, 4) { u = s.go(a, Dof::RZ, u, 0.12, if i & 1 == 0 { 14.0 } else { -16.0 }, Ease::Soft); }
        s.go(a, Dof::RZ, u, 0.10, -4.0, Ease::Soft);
        s.go(a, Dof::RX, u + 0.15, 0.09, 12.0, Ease::Hit);
        s.go(b, Dof::RX, u + 0.15, 0.09, 20.0, Ease::Soft);
        s.sound(u + 0.24, "arm.mill.head.knuckle", Spot::On(a, Vec3::ZERO), 0.45, 1.35);
        p.h.t = u + 0.30;
    } else { let t = w.secs(s.dice.range(0.4, 0.9)); p.waits(s, t); }
    if w.m.tells() { w.clings(s, p, 0.3); }
    s.go(w.q.seat, Dof::RY, p.h.t, w.secs(0.6), 0.0, Ease::Soft);
    w.leans(s, p.h.t, w.secs(0.6), 0.0, 0.0, 0.0, Ease::Soft);
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// Somebody has taken something. It comes down like a trap; the figures ring; and then one finger goes after them, to the door (`at`), and stays there when they have gone.
fn thief(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let holds = s.dice.chance(0.45);
    let theirs = w.user(J::HandR, [0.0; 3]);
    let to = if j.at.length() > 0.5 { j.at } else { Vec3::new(0.4, 1.0, -4.0) };
    // ---- .3 s: no more than that
    w.shapes(s, p, &TRAP, 0.12, Ease::Out);
    s.go(w.fingers[0], Dof::RX, 0.0, 0.05, 30.0, Ease::Out);
    let f = Vec3::new(-0.45, -0.42, -0.80);
    let b = Vec3::new(-0.10, 0.88, -0.46);
    let at = WARE + Vec3::new(s.dice.range(-0.05, 0.06), 0.03, s.dice.range(-0.05, 0.0));
    let hit = s.dice.range(0.22, 0.30);
    if holds {
        p.goes_to(s, theirs, aim(HELD_OUT + Vec3::Y * 0.02, PINCH, f, b), hit, Ease::Hit, [0.0, 0.18, 0.0]);
        w.shapes(s, p, &PINCHES, 0.07, Ease::Hit);
        s.deed(p.h.t, Deed::Serve(1));
    } else {
        p.goes(s, aim(at, Vec3::new(0.0, -0.17, 0.11), f, b), hit, Ease::Hit, [0.0, 0.18, 0.0]);
        s.cue(p.h.t, What::Jolt(0.08));
        // what stands on it jumps
        let d = w.rig.bone("dish");
        let e = s.go(d, Dof::Y, p.h.t, 0.05, 0.016, Ease::Out);
        s.go(d, Dof::Y, e, 0.06, 0.0, Ease::Drop);
    }
    let t = p.h.t;
    s.deed(t, Deed::Serve(0));
    s.sound(t, "arm.mill.head.knuckle", Spot::At(at), 1.0, 0.62);
    if throat::awake(j) { s.say(t + 0.1, Voice::Head, "till.thief"); }
    w.sees(s, 0.0, theirs);
    w.leans(s, 0.02, 0.22, 0.055, 8.0, 0.0, Ease::Snap);
    for e in 0..2 { s.lid(0, e, 0.0, 0.05, Some(1.2)); s.lid(0, e, t + 1.6, 0.4, Some(1.0)); s.lid(0, e, t + 2.1, 0.02, None); }
    // ---- the drums ring: all of them, round and round, two times to five
    let rings = s.dice.int(2, 5);
    for r in 0..rings {
        let t = t + 0.02 + 0.21 * r as f32;
        for (i, d) in w.drums.into_iter().enumerate() {
            let dir = if (i + r as usize) & 1 == 0 { 1.0 } else { -1.0 };
            s.go(d, Dof::RX, t + 0.012 * i as f32, 0.17, dir * 360.0 * if r & 1 == 0 { 1.0 } else { 0.0 }, Ease::Hit);
        }
        s.sound(t + 0.15, "arm.mill.head.drum", Spot::On(w.drums[2], Vec3::ZERO), 0.7, 1.5);
    }
    let still = t + 0.02 + 0.21 * rings as f32 + 0.1;
    for d in w.drums { let v = (s.now(d, Dof::RX, still) / 360.0).round() * 360.0; s.go(d, Dof::RX, still, 0.001, v, Ease::Line); s.go(d, Dof::RX, still + 0.02, 0.001, 0.0, Ease::Line); }
    // ---- it has hold of them, for as long as it can
    if holds {
        let hold = 0.8;
        s.shake(&p.h, hold, 0.010, 9.0);
        p.waits(s, hold);
        w.shapes(s, p, &TRAP, 0.05, Ease::Out);
        p.goes(s, aim(HELD_OUT + Vec3::new(0.02, -0.02, 0.10), PINCH, f, b), 0.12, Ease::Out, [0.0, 0.02, 0.0]);
        w.shapes(s, p, &FIST, 0.08, Ease::Hit);
        p.waits(s, 0.12);
    } else { let r = s.dice.range(0.20, 0.45); p.waits(s, r); }
    // ---- one finger goes after them; and stays
    let hand = Vec3::new(0.17, 1.20, -0.36);
    let way = (to - hand).normalize_or(Vec3::NEG_Z);
    let way = Vec3::new(way.x, way.y.clamp(-0.35, 0.18), way.z);
    w.sees(s, p.h.t, Spot::At(to + Vec3::Y * 0.3));
    let turn = (-way.x).atan2(-way.z).to_degrees().clamp(-32.0, 32.0);
    w.leans(s, p.h.t, 0.30, 0.040, -3.0, turn, Ease::Snap);
    w.shapes(s, p, &POINTS, 0.16, Ease::Snap);
    let a = aim(hand + way * 0.20, FORE, way, Vec3::Y);
    p.goes(s, a, w.secs(0.34), if w.m.is(Mood::Afraid) { Ease::Snap } else { Ease::Snap }, [0.0, 0.08, 0.05]);
    s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(hand), 0.25, 1.4);
    if w.m.tremor > 0.0 { s.shake(&p.h, 2.0, w.m.tremor, 9.0); }
    // (it jabs, if it is angry)
    let jabs = if w.m.is(Mood::Cross) { 3 } else { s.dice.int(0, 2) };
    for _ in 0..jabs { p.goes(s, Aim { tip: a.tip - way * 0.045, ..a }, 0.10, Ease::Out, [0.0; 3]); p.goes(s, a, 0.08, Ease::Hit, [0.0; 3]); }
    let long = s.dice.range(0.9, 2.2) * if w.m.omits() { 1.6 } else { 1.0 };
    p.waits(s, long);
    // they are gone. It is still pointing; then it notices
    let droop = Aim { tip: a.tip + Vec3::new(0.0, -0.10, 0.05), ..aim(hand + Vec3::Y * -0.06 + way * 0.2, FORE, Vec3::new(way.x, way.y - 0.6, way.z), Vec3::Y) };
    p.goes(s, droop, 0.55, Ease::Soft, [0.0; 3]);
    w.sees(s, p.h.t - 0.2, Spot::At(WARE));
    w.leans(s, p.h.t - 0.3, 0.7, 0.0, 0.0, 0.0, Ease::Soft);
    if w.m.tells() { w.clings(s, p, 0.3); }
    w.goes_home(s, p, w.secs(0.55));
    s.end(p.h.t + 0.1);
}

/// The evening: the drawer is out and held out, and her head with it. It counts into piles, sweeps them in, and what stands on the drums is right, or it is not (`much`: how much too little).
fn count(s: &mut Score, w: &Work, p: &mut Palm) {
    let j = w.j;
    let end = s.dice.range(7.4, 9.4);
    let open = w.opens(s, 0.15, 1.0);
    // the keeper holds it: her head stays thrown back, as far as the rods want it
    s.go(w.q.seat, Dof::RX, open + 0.1, 0.35, 6.5, Ease::Soft);
    s.go(w.q.seat, Dof::Z, open + 0.1, 0.35, 0.014, Ease::Soft);
    w.sees(s, open + 0.1, Spot::On(w.q.seat, Vec3::new(0.05, 0.05, -0.9)));
    // and now and then it is jerked, to hurry her
    let mut u = open + s.dice.range(1.2, 2.2);
    let mut jerks = 0;
    while u < end - 2.0 && jerks < 4 {
        s.go(w.drawer, Dof::Z, u, 0.07, -0.29, Ease::Out);
        s.go(w.drawer, Dof::Z, u + 0.08, 0.09, -0.345, Ease::Hit);
        s.go(w.q.seat, Dof::RX, u + 0.02, 0.07, 1.0, Ease::Out);
        s.go(w.q.seat, Dof::RX, u + 0.12, 0.10, 9.0, Ease::Hit);
        s.go(w.q.seat, Dof::RX, u + 0.30, 0.4, 6.5, Ease::Soft);
        s.sound(u + 0.15, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 1.1);
        s.cue(u + 0.16, What::Hurt(0.05));
        jerks += 1;
        u += s.dice.range(1.4, 3.6);
    }
    // ---- a dip, a pile of five, a sweep; again; each quicker than the last, unless one falls
    p.h.t = open + 0.1;
    let slips = if s.dice.chance(0.45) { s.dice.below(2) } else { 9 };
    let base = Vec3::new(0.10, TOP + 0.0045, -0.330);
    let mut quick = 1.0;
    let mut said = 0.0;
    let mut pile = 0;
    while p.h.t < end - 1.9 && pile < 4 {
        let well = Vec3::new([0.163f32, 0.275, 0.387][pile % 3], 0.795, -0.545);
        p.goes(s, aim(well, PINCH, Vec3::new(-0.10, -0.90, -0.42), Vec3::new(0.0, 0.42, -0.90)), w.secs(0.34 * quick), w.e(Ease::Soft), [0.0, 0.04, 0.0]);
        w.shapes(s, p, &PINCHES, 0.09, Ease::Hit);
        s.sound(p.h.t + 0.04, "arm.mill.head.coin", Spot::At(well), 0.35, 0.95);
        p.waits(s, 0.09);
        w.is_there(s, w.coin, p.h.t, true);
        let mut lying = vec![];
        for i in 0..5 {
            let at = base + Vec3::Y * 0.0068 * i as f32;
            let up = at + Vec3::Y * 0.024;
            let a = aim(up, PINCH, Vec3::new(-0.30, -0.78, -0.55), Vec3::new(-0.10, 0.52, -0.85));
            p.goes(s, a, w.secs(if i == 0 { 0.32 } else { 0.105 } * quick), if i == 0 { w.e(Ease::Soft) } else { Ease::Snap }, [0.0, if i == 0 { 0.07 } else { 0.010 }, 0.0]);
            let b = w.fingers[7];
            s.go(b, Dof::RX, p.h.t - 0.02, 0.04, PINCHES[12] + 16.0, Ease::Out);
            s.go(b, Dof::RX, p.h.t + 0.03, 0.04, PINCHES[12], Ease::Hit);
            w.falls(s, i, p.h.t, up, at, 0.30);
            s.go(w.drums[3], Dof::RX, p.h.t, 0.07, ((pile * 5 + i + 1) as f32) * 36.0, Ease::Hit);
            lying.push((i, at));
            p.waits(s, 0.02);
        }
        w.is_there(s, w.coin, p.h.t, false);
        if pile == slips {
            // the uppermost slides off, runs away on its edge, and is caught under a finger just before the edge
            let (i, at) = lying.pop().expect("there are five");
            let b = w.loose[i];
            let to = Vec3::new(-0.10, TOP + 0.021, -0.400);
            let t = p.h.t + 0.03;
            s.go(b, Dof::RX, t, 0.10, 90.0, Ease::Soft);
            w.puts(s, i, t, 0.10, Vec3::new(at.x - 0.02, TOP + 0.021, at.z), Ease::Soft);
            w.puts(s, i, t + 0.10, 0.62, to, Ease::Out);
            s.hum(t + 0.1, 0.6, "arm.on.mill.head.paper", Spot::On(b, Vec3::ZERO), 0.25, 1.6);
            w.sees(s, t + 0.15, Spot::On(b, Vec3::ZERO));
            w.shapes(s, p, &COVERS, 0.16, Ease::Snap);
            p.waits(s, 0.22);
            let flat = Vec3::new(to.x, TOP + 0.0045, to.z);
            p.goes(s, aim(flat + Vec3::Y * 0.010, FORE, Vec3::new(-0.80, -0.30, -0.52), Vec3::new(-0.1, 0.95, -0.3)), 0.38, Ease::Snap, [0.0, 0.05, 0.0]);
            s.go(b, Dof::RX, p.h.t - 0.04, 0.06, 0.0, Ease::Hit);
            w.puts(s, i, p.h.t - 0.04, 0.06, flat, Ease::Hit);
            s.sound(p.h.t, "arm.mill.head.knuckle", Spot::At(flat), 0.4, 1.2);
            let hold = s.dice.range(0.3, 0.7);
            p.waits(s, hold);
            w.sees(s, p.h.t, Spot::On(w.q.seat, Vec3::new(0.05, 0.05, -0.9)));
            let t = p.h.t;
            p.goes(s, aim(base + Vec3::new(-0.05, 0.006, 0.0), FORE, Vec3::new(-0.80, -0.30, -0.52), Vec3::new(-0.1, 0.95, -0.3)), 0.26, Ease::Soft, [0.0; 3]);
            let back = base + Vec3::new(-0.05, 0.0, 0.0);
            w.puts(s, i, t, 0.26, back, Ease::Soft);
            lying.push((i, back));
        }
        // ---- swept over the edge, into the drawer
        let secs = w.secs(0.42 * quick);
        w.pushes(s, p, &lying, secs);
        said = p.h.t;
        quick *= 0.88;
        pile += 1;
    }
    // ---- and it is right; or it is not, and then nobody moves for a while
    let short = j.much > 0.0 && s.dice.chance(0.99);
    let t = said.max(p.h.t) + 0.1;
    s.deed(t, Deed::Serve(0));
    if short {
        s.go(w.drums[4], Dof::RX, t, 0.5, -36.0 * (j.much.min(9.0)).max(1.0).round(), Ease::Notch(4));
        w.shapes(s, p, &FLAT, 0.3, Ease::Soft);
        let a = aim(Vec3::new(0.16, TOP + 0.003, -0.26), PALM, Vec3::new(-0.5, 0.0, -0.86), Vec3::Y);
        p.goes(s, a, 0.35, Ease::Soft, [0.0, 0.03, 0.0]);
        for e in 0..2 { s.lid(0, e, t + 0.3, 0.02, Some(1.0)); s.lid(0, e, t + 0.35, 0.35, Some(0.0)); s.lid(0, e, t + 1.6, 0.3, Some(1.0)); s.lid(0, e, t + 1.95, 0.02, None); }
        // what comes of it is another jerk
        s.go(w.drawer, Dof::Z, t + 0.9, 0.07, -0.25, Ease::Out);
        s.go(w.drawer, Dof::Z, t + 1.0, 0.10, -0.35, Ease::Hit);
        s.go(w.q.seat, Dof::RX, t + 0.93, 0.07, -2.0, Ease::Out);
        s.go(w.q.seat, Dof::RX, t + 1.05, 0.10, 11.0, Ease::Hit);
        s.sound(t + 1.08, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.8, 0.9);
        s.cue(t + 1.08, What::Hurt(0.10));
        p.waits(s, 0.9);
        if throat::awake(j) { s.say(t + 0.2, Voice::Head, "till.wrong"); }
    } else if throat::awake(j) { s.say(t, Voice::Head, "till.right"); }
    // the keeper lets go of it: it is she who draws it in
    let t = p.h.t.max(t + 0.2);
    let e = s.go(w.drawer, Dof::Z, t, 0.45, 0.0, Ease::Hit);
    s.go(w.q.seat, Dof::RX, t, 0.45, -7.0, Ease::Soft);
    s.go(w.q.seat, Dof::RX, t + 0.5, 0.6, 0.0, Ease::Soft);
    s.go(w.q.seat, Dof::Z, t, 0.6, 0.0, Ease::Soft);
    s.sound(e, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.8, 0.8);
    w.goes_home(s, p, w.secs(0.7));
    w.naughts(s, e + 0.1);
    s.end(p.h.t.max(e + 0.7));
}

/// There is nobody in it. The drawer comes out, and goes in again; the rods clack; a coin rolls.
fn empty(s: &mut Score, w: &Work) {
    let far = s.dice.range(0.35, 1.0);
    for b in w.loose { s.mine(b); s.set(b, Dof::Size, -1.0); }
    let t = s.dice.range(0.08, 0.3);
    let e = s.go(w.drawer, Dof::Z, t, 0.16, -0.34 * far, Ease::Snap);
    s.sound(t, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.7, 1.0);
    for (i, r) in ["tip.rod0.rod", "tip.rod1.rod"].into_iter().enumerate() { s.sound(e + 0.05 * i as f32, "arm.mill.head.port", Spot::On(w.rig.bone(r), Vec3::ZERO), 0.4, 0.9 + 0.1 * i as f32); }
    s.go(w.q.seat, Dof::RX, t + 0.03, 0.08, 7.0 * far, Ease::Out);
    s.go(w.q.seat, Dof::RX, t + 0.15, 0.4, 0.0, Ease::Soft);
    s.deed(e + 0.1, Deed::Serve(0));
    // ---- the figures begin, and there is nobody to tell them how far
    let d = w.drums[s.dice.below(5)];
    let v = s.dice.range(40.0, 160.0);
    s.go(d, Dof::RX, e, 0.5, v, Ease::Notch(4));
    s.go(d, Dof::RX, e + 0.75, 0.25, 0.0, Ease::Hit);
    if s.dice.chance(0.5) {
        let from = Vec3::new(-0.02, TOP + 0.021, -0.30);
        w.lies(s, 1, t + 0.1, from);
        s.set(w.loose[1], Dof::RZ, 90.0);
        let u = w.puts(s, 1, t + 0.11, 0.55, Vec3::new(0.12, TOP + 0.021, -0.405), Ease::Line);
        s.go(w.loose[1], Dof::RX, t + 0.11, 0.55, 420.0, Ease::Line);
        let u = w.puts(s, 1, u, 0.14, Vec3::new(0.15, 0.78, -0.50), Ease::Drop);
        w.is_there(s, w.loose[1], u, false);
        s.sound(u, "arm.mill.head.coin", Spot::at([0.15, 0.78, -0.5]), 0.4, 0.9);
    }
    let hang = s.dice.range(0.35, 0.9);
    let t = e + hang;
    if s.dice.chance(0.35) { s.go(w.drawer, Dof::Z, t, 0.3, -0.34 * far * 0.5, Ease::Notch(2)); s.go(w.drawer, Dof::Z, t + 0.45, 0.2, 0.0, Ease::Hit); s.sound(t + 0.62, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 0.85); s.end(t + 0.8); }
    else { let e = s.go(w.drawer, Dof::Z, t, 0.34, 0.0, Ease::Hit); s.sound(e - 0.05, "arm.mill.head.drawer", Spot::On(w.drawer, Vec3::NEG_Z * 0.3), 0.6, 0.85); s.end(e + 0.25); }
}
