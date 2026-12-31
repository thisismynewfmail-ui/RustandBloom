use super::*;

/// Every place that people go by is one that somebody can stand in, and every one of them can be got to from the gate.
#[test]
fn one_can_stand_wherever_one_goes_by() {
    for seed in [1, 77] {
        let c = faults::drawn(seed);
        let v = faults::standing(&c);
        assert!(v.is_empty(), "seed {seed}: {v:#?}");
    }
    let n = walk::net();
    let mut seen = vec![false; n.at.len()];
    let mut open = vec![0usize];
    seen[0] = true;
    while let Some(i) = open.pop() { for (j, _) in &n.to[i] { if !seen[*j as usize] { seen[*j as usize] = true; open.push(*j as usize); } } }
    assert!(seen.iter().all(|s| *s), "there are places in a nest that nobody gets to: {:?}", seen.iter().enumerate().filter(|s| !s.1).map(|s| n.at[s.0]).collect::<Vec<_>>());
}
/// And between two of them that are tied to one another there is no wall, and no hole.
#[test]
fn there_is_a_floor_all_the_way() {
    let v = faults::walking(&faults::drawn(3));
    assert!(v.is_empty(), "{} ways that cannot be walked: {:#?}", v.len(), v.iter().take(12).collect::<Vec<_>>());
}
/// The way from the gate to the lowest cell goes down by stairs, and is not much longer than it has to be; and from a room to the same room there is none.
#[test]
fn one_finds_ones_way() {
    let l = plan();
    let from = Vec3::new(48.0, 1.0, 5.0);
    for (f, v) in &l.seats { for s in v {
        let q = Vec3::from(s.translation);
        let r = walk::route(from, q);
        if q.y > 0.0 { continue }
        assert!(r.len() > 3, "{f:?} at {q}: {r:?}");
        assert!(r.windows(2).all(|w| w[0].distance(w[1]) < 60.0));
        assert!(walk::far(from, q) < 420.0, "{f:?} at {q} is {} m off", walk::far(from, q));
    } }
    assert!(walk::route(Vec3::new(27.4, -37.0, 45.0), Vec3::new(27.4, -37.0, 49.6)).is_empty());
    // (but nobody walks through a machine)
    let (a, b) = (Vec3::new(27.4, -37.0, 45.0), Vec3::new(14.6, -37.0, 45.0));
    assert!(walk::across(a, b) && !walk::route(a, b).is_empty() && walk::far(a, b) < 34.0, "{}", walk::far(a, b));
    let half = walk::on_the_way(from, Vec3::new(48.0, -37.0, 45.0), 0.5);
    assert!(half.y < 0.0 && half.y > -37.0);
}
/// The rail goes round once, evenly, and nothing hangs in a wall on it.
#[test]
fn the_rail_goes_round() {
    let l = plan();
    assert!(l.long > 250.0 && l.long < 420.0, "{} m", l.long);
    let step = l.long / l.round.len() as f32;
    assert!((0..l.round.len()).all(|i| (l.round[i].distance(l.round[(i + 1) % l.round.len()]) - step).abs() < 0.06));
    let v = faults::hanging(&faults::drawn(3));
    assert!(v.is_empty(), "{} places where something on the rail goes through a wall: {:#?}", v.len(), v.iter().step_by((v.len() / 10).max(1)).collect::<Vec<_>>());
}
/// There is room for some hundreds of them, nobody's place is anybody else's, and nobody is kept in the rock.
#[test]
fn there_is_a_place_for_each() {
    let l = plan();
    assert!((330..640).contains(&l.room()), "{}", l.room());
    let all: Vec<(Form, Vec3)> = l.seats.iter().flat_map(|(f, v)| v.iter().map(|s| (*f, Vec3::from(s.translation)))).collect();
    for (i, a) in all.iter().enumerate() { assert!(all[..i].iter().all(|b| b.1.distance(a.1) > 0.55), "{:?} at {} is where somebody else is", a.0, a.1); }
    assert!(Form::ALL.iter().all(|f| !l.seats(*f).is_empty()) && Works::ALL.iter().all(|w| l.stand(*w).is_some()));
    let v = faults::kept(&faults::drawn(3));
    assert!(v.is_empty(), "{v:#?}");
}
/// Whoever makes the blocks of the land does not have to wait for it long.
#[test]
fn it_does_not_take_long_to_draw() {
    plan();
    let t = (0..3u64).map(|s| { let t = std::time::Instant::now(); std::hint::black_box(faults::drawn(s)); t.elapsed().as_secs_f32() * 1e3 }).fold(f32::MAX, f32::min);
    eprintln!("a nest takes {t:.0} ms to draw");
    assert!(t < 2500.0, "{t}");
}
