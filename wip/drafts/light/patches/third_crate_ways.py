P=[
("""/// What a place is called over whose switch one hangs:""","""/// The same in a great hall, where a floor goes round forty metres by sixty-four: floor by floor, wall by wall, and either wall in stretches of twenty metres. So whoever stands before one of them has not all the others before them
/// as if they were as near, and what is behind a corner is not drawn.
pub fn stretches(net: &Net) -> Vec<(String, Vec<Tr>)> {
    let mut out: Vec<(String, Vec<Tr>)> = vec![];
    for (i, w) in net.ways.iter().enumerate() {
        let (lo, hi) = w.track.points().iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let mid = (lo + hi) * 0.5;
        // (what goes from wall to wall, or all along the hall, belongs to neither)
        let side = if hi.x - lo.x > 24.0 || hi.z - lo.z > 34.0 { "all".to_string() } else { format!("{}.{}", (mid.x / 31.0).floor(), (mid.z / 20.0).floor()) };
        let name = format!("floor{}.{side}", w.floor);
        match out.iter_mut().find(|g| g.0 == name) { Some(g) => g.1.push(i as Tr), None => out.push((name, vec![i as Tr])) }
    }
    out
}

/// What a place is called over whose switch one hangs:"""),
]
