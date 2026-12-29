# third piece: the cage for whoever hangs on nothing
import sys, shutil
C='/tmp/claude-0/s/988394540130/scratchpad/copy/house/' if len(sys.argv)<2 else sys.argv[1]
N='/tmp/claude-0/s/988394540130/scratchpad/mill/house2/next/'
def edit(p, pairs):
    s=open(C+p).read()
    for a,b,*n in pairs:
        n=n[0] if n else 1
        assert s.count(a)==n, (p, s.count(a), a[:90])
        s=s.replace(a,b)
    open(C+p,'w').write(s)
R='rust/crates/bloom_core/src/civ/own/'
shutil.copy(N+'cage.rs', C+'rust/crates/bloom_mill/src/cage.rs')
edit('rust/crates/bloom_mill/src/lib.rs', [('pub mod body;\n','pub mod body;\npub mod cage;\n'),
  ("//! * `hall.rs`, `lights.rs`, `growth.rs`: the light and the air of a whole house, the lamps it hangs up, and what has grown in it;","//! * `hall.rs`, `lights.rs`, `growth.rs`, `cage.rs`: the light and the air of a whole house, the lamps it hangs up, what has grown in it, and the cage in which one goes up and down there;")])
edit(R+'mill/numbers.rs', [('''    /// The pit with the fire in it, under the shaft.
''','''    /// The well of the cage in which one goes up and down who hangs on nothing: two by two, toward which side one gets out of it, and at which floors it stops, from the top down. (The black house has
    /// none: whoever has any business down there comes down by the stair, or on the Line.)
    pub fn cage(&self) -> Option<(Rect, usize, &'static [i32])> {
        (!self.kuro).then_some(((27, 31, 28, 32), W, &[0, -7, -14, -21, -28, -47]))
    }
    /// Where the cage is at such a time, seconds: how high its floor is, how fast it goes, upward more than nought, and how far its gate stands open, 0 .. 1. It goes by itself, down through all the house and up
    /// again, and at every floor it stands for as long as it takes to count to nine.
    pub fn caged(&self, t: f64) -> (f32, f32, f32) {
        const STANDS: f64 = 9.0;
        let Some((_, _, stops)) = self.cage() else { return (0.0, 0.0, 0.0) };
        let n = stops.len();
        // (down, and then up: the last of either is the first of the other)
        let round: Vec<i32> = stops.iter().copied().chain(stops[1..n - 1].iter().rev().copied()).collect();
        let long = |a: i32, b: i32| 1.6 + (a - b).abs() as f64 / 1.7;
        let whole: f64 = (0..round.len()).map(|i| STANDS + long(round[i], round[(i + 1) % round.len()])).sum();
        let mut t = t.rem_euclid(whole);
        for i in 0..round.len() {
            let (a, b) = (round[i], round[(i + 1) % round.len()]);
            let from = a as f32 + 1.0;
            if t < STANDS { return (from, 0.0, (t / 1.1).min((STANDS - t) / 1.3).clamp(0.0, 1.0) as f32); }
            t -= STANDS;
            let l = long(a, b);
            if t < l {
                let q = (t / l) as f32;
                let far = (b - a) as f32;
                return (from + far * q * q * (3.0 - 2.0 * q), far * 6.0 * q * (1.0 - q) / l as f32, 0.0);
            }
            t -= l;
        }
        (stops[0] as f32 + 1.0, 0.0, 1.0)
    }
    /// The pit with the fire in it, under the shaft.
''')])
edit(R+'mill.rs', [('''/// The stack of the furnace through every floor: brick in iron, warm to the hand.
''','''/// The well of the cage ([`House::cage`]): open from top to bottom but for a grating at every floor where it stops, so that nobody who only looks for it falls after it; wire round it, and none where one gets
/// in. (The cage goes through the gratings: they are hinged. It is a thing by itself: `bloom_godot/src/works_cage.rs`.)
fn cage(k: &mut Work, h: &House) {
    let Some(((x0, z0, x1, z1), out, stops)) = h.cage() else { return };
    let (low, high) = (stops[stops.len() - 1], stops[0]);
    for y in low..=high + 5 { for z in z0..=z1 { for x in x0..=x1 {
        if y == low { continue; }
        if stops.contains(&y) { k.put(x, y, z, st(GRATE, shape::CEIL)); continue; }
        // (one gets in where it is three metres high)
        let door = stops.iter().any(|f| (1..=3).contains(&(y - f)));
        let sides: Vec<usize> = (0..4).filter(|d| match *d { N => z == z0, S => z == z1, E => x == x1, _ => x == x0 }).filter(|d| !(door && *d == out)).collect();
        let sheet = match sides[..] { [] => { k.put(x, y, z, AIR); continue } [d] => shape::PLATE + d as u16, [a, b] => shape::PLATE_L + if (a, b) == (0, 3) { 3 } else { a as u16 }, _ => unreachable!() };
        k.put(x, y, z, st(NETTING, sheet));
    } } }
    // (over the door of it one sees from far off where it is)
    for f in stops { for (x, z) in (z0..=z1).flat_map(|z| (x0..=x1).map(move |x| (x, z))).filter(|(x, z)| match out { N => *z == z0, S => *z == z1, E => *x == x1, _ => *x == x0 }) { let (a, b) = (x + DIR[out].0, z + DIR[out].1); k.soft(a, f + 4, b, st(WARNED, shape::PLATE + (out as u16 + 2) % 4)); } }
}
/// The stack of the furnace through every floor: brick in iron, warm to the hand.
'''),
  ("    wells(k, h);\n    stack(k, h, &q);\n","    wells(k, h);\n    stack(k, h, &q);\n    cage(k, h);\n"),
  ("    /// Wherever a floor ends over a drop there is a rail.","""    /// The cage stops where its well has a way in, one gets to that on foot on every floor, and there is always something to stand on there, whether the cage is there or not.
    #[test]
    fn one_gets_to_the_cage_on_every_floor_where_it_stops() {
        let mut bad = vec![];
        for (i, (h, p)) in both().iter().enumerate() {
            let on = walks(p, i as u8, 1.7);
            let Some(((x0, z0, x1, z1), out, stops)) = h.cage() else { continue };
            for f in stops {
                for (x, z) in [(x0, z0), (x1, z1)] {
                    if !on.near(x, f + 1, z) { bad.push(format!("on {f} in {} nobody gets to {x} {z}", name(h))); }
                    if stand_height(p.c.get(x, *f, z)).is_none_or(|v| v < 0.94) { bad.push(format!("on {f} in {} there is nothing to stand on at {x} {z}: {}", name(h), BLOCKS[id(p.c.get(x, *f, z)) as usize].name)); }
                    let (a, b) = (x + DIR[out].0 * 2, z + DIR[out].1 * 2);
                    if !on.near(a, f + 1, b) { bad.push(format!("on {f} in {} one gets out before a wall, at {a} {b}", name(h))); }
                }
            }
            // ---- and it is where it says: at every floor in turn, and never faster than somebody can stand
            let mut seen = vec![];
            for s in 0..4000 { let (y, v, open) = h.caged(s as f64 * 0.1); if open >= 1.0 && seen.last() != Some(&(y as i32 - 1)) { seen.push(y as i32 - 1); } assert!(v.abs() < 3.4 && (open == 0.0 || v == 0.0) && y >= *stops.last().unwrap() as f32 && y <= stops[0] as f32 + 1.0); }
            assert!(stops.iter().all(|f| seen.contains(f)), "{seen:?}");
        }
        held(bad);
    }
    /// Wherever a floor ends over a drop there is a rail.""")])
edit(R+'mill/course.rs', [("        for m in &l.machines {\n            let Some(k) = station::by_id(m.make) else { continue };\n            let r = k.bones(&m.spec);\n            let f = r.solve(&r.still(), &[]);\n            let mut put = ","        // (the well of the cage, and before its door on every floor)\n        if let Some(((x0, z0, x1, z1), out, stops)) = house(n).cage() {\n            let (dx, dz) = crate::world::block::DIR[out];\n            for y in stops[stops.len() - 1] + 1..=stops[0] + 7 { for z in z0..=z1 { for x in x0..=x1 { v.insert(IVec3::new(x, y, z)); if stops.iter().any(|f| (1..=3).contains(&(y - f))) { v.insert(IVec3::new(x + dx, y, z + dz)); } } } }\n        }\n        for m in &l.machines {\n            let Some(k) = station::by_id(m.make) else { continue };\n            let r = k.bones(&m.spec);\n            let f = r.solve(&r.still(), &[]);\n            let mut put = "),
  ("    let (cx, cz, r) = h.fire;\n    for i in 0..12 {","    // (the cage has a well of its own, and before its door there is room for somebody)\n    if let Some(((x0, z0, x1, z1), out, stops)) = h.cage() {\n        f.rock(Vec3::new(x0 as f32, low, z0 as f32), Vec3::new(x1 as f32 + 1.0, stops[0] as f32 + 8.0, z1 as f32 + 1.0));\n        let before = way(out) * 1.4;\n        for y in stops { f.bar(Vec3::new(x0 as f32, *y as f32 + 0.6, z0 as f32) + before, Vec3::new(x1 as f32 + 1.0, *y as f32 + 4.2, z1 as f32 + 1.0) + before); }\n    }\n    let (cx, cz, r) = h.fire;\n    for i in 0..12 {"),
  ("flat_map(|m| [m.hand(), m.watch()]).map(|p| (p.x.floor() as i32, p.z.floor() as i32))","flat_map(|m| [m.hand(), m.watch()]).map(|p| (p.x.floor() as i32, p.z.floor() as i32)).chain(h.cage().filter(|c| c.2.contains(f)).map(|((x0, z0, _, _), out, _)| (x0 + DIR[out].0, z0 + DIR[out].1)))")])
edit(R+'mill/growth.rs', [("        for q in &c.props { put(crate::life::space::prop_box(q)); }\n","        for q in &c.props { put(crate::life::space::prop_box(q)); }\n        // (nor in the well of the cage, nor before its door)\n        if let Some(((x0, z0, x1, z1), out, stops)) = h.cage() {\n            let d = way(out) * 1.5;\n            let (a, b) = (Vec3::new(x0 as f32, 0.0, z0 as f32), Vec3::new(x1 as f32 + 1.0, 0.0, z1 as f32 + 1.0));\n            let (lo, hi) = (a.min(a + d), b.max(b + d));\n            put([lo.x - 0.1, stops[stops.len() - 1] as f32, lo.z - 0.1, hi.x + 0.1, stops[0] as f32 + 7.0, hi.z + 0.1]);\n        }\n")])
edit(R+'mill.rs', [("    rails(k, h, &q, l);\n    grids(k, h);\n","    grids(k, h);\n    rails(k, h, &q, l);\n"),
  ("/// A small hole in a floor at whose edge there is no room for a rail, because of what goes down through it, has a grating round that instead: nobody puts a foot into it. (So has one with a ledge in it, for a\n/// ledge invites people.)\n","/// A small hole in a floor has a grating round whatever goes down through it: nobody puts a foot into it, and nobody has to go round it. (Rails are for the shaft, the wells, and where a deck ends.)\n"),
  ("            let steps = v.iter().any(|(x, z)| (0..4).any(|d| {\n                let (a, b) = (x + DIR[d].0, z + DIR[d].1);\n                stand_height(k.c.get(a, *f, b)).is_some_and(|v| v >= 0.94) && k.c.get(a, *f, b) != KEEP && !shut(k.c.get(*x, f + 1, *z), d) && !shut(k.c.get(a, f + 1, b), (d + 2) % 4) && (1..=2).all(|y| { let s = k.c.get(a, f + y, b); s != KEEP && passable(s) })\n            }));\n            if steps { for (a, b) in v { k.put(a, *f, b, st(GRATE, shape::CEIL)); } }\n","            for (a, b) in v { k.put(a, *f, b, st(GRATE, shape::CEIL)); }\n"),
  ("    let shut = |s: State, d: usize| s != KEEP && matches!(meta(s) & 31, m if m == shape::PLATE + d as u16 || m >= shape::PLATE_L && m <= 31 && { let c = (m - shape::PLATE_L) as usize; c == d || (c + 1) % 4 == d });\n    for f in h.decks[1..]","    for f in h.decks[1..]")])
shutil.copy(N+'works_cage.rs', C+'rust/crates/bloom_godot/src/works_cage.rs')
B='rust/crates/bloom_godot/src/'
edit(B+'lib.rs', [("mod works;\n","mod works;\nmod works_cage;\n")])
edit(B+'mill.rs', [("    if k.make == crate::mill_growth::MAKE { return crate::mill_growth::model(k); }\n","    if k.make == crate::mill_growth::MAKE { return crate::mill_growth::model(k); }\n    if crate::works_cage::ours(k.make) { return crate::works_cage::model(k); }\n")])
edit(B+'works.rs', [("use crate::mill_lamps::{Lamps, LAMP};\n","use crate::mill_lamps::{Lamps, LAMP};\nuse crate::works_cage::Cage;\n"),
  ("    grown: Grown,\n    /// whose lattice","    grown: Grown,\n    /// the cage in which one goes up and down there\n    cage: Cage,\n    /// whose lattice"),
  ("grown: Grown::default(), turn: 0 }","grown: Grown::default(), cage: Cage::default(), turn: 0 }"),
  ("            h.grown = grown;\n","            h.grown = grown;\n            let mut cage = std::mem::take(&mut h.cage);\n            cage.show(&h.here(), &mut m);\n            h.cage = cage;\n")])
edit(B+'play.rs', [("        let mut r = Reader::new(&store);\n        let spans = q.space.spans(","        // ---- in the cage of a works, while its gate is shut: one walks about in it, and is where it is (`works_cage.rs`)\n        if let Some(c) = self.works.rides(q.pos).filter(|_| mode < 3) {\n            q.pos = c.holds(q.pos + along * if mode == 2 { 1.5 } else { 2.6 } * dt);\n            (q.vel, q.crouch, q.touch) = (Vec3::Y * c.goes, mode == 2, Touch { ground: true, ..Default::default() });\n            q.eye = q.pos + Vec3::Y * if q.crouch { (q.tall * 0.62).min(0.98) } else { q.tall } * 0.925;\n            return vdict! { \"pos\" => conv::v3(q.pos), \"eye\" => conv::v3(q.eye), \"speed\" => along.length() * 2.6, \"vel\" => Vector3::ZERO, \"ground\" => true, \"water\" => 0.0, \"ladder\" => false, \"fell\" => 0.0, \"step\" => false, \"floor\" => \"metal\", \"crouch\" => q.crouch, \"wall\" => Vector3::ZERO };\n        }\n        let mut r = Reader::new(&store);\n        let spans = q.space.spans("),
  ("        nudge(&mut self.play, &mut r, spans.as_ref(), shove, h);\n","        // (and a cage that comes down on one, or up under one, waits for nobody)\n        if !fly { shove += self.works.is_in_its_way(self.play.pos, h) * dt; }\n        nudge(&mut self.play, &mut r, spans.as_ref(), shove, h);\n")])
print('applied 3')
