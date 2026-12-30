P=[
("""    if h == 0 && y > FLOOR { return Some(if t >= EDGE + i - 1 { s.edge }""","""    // (a lamp in the edge over every place where the row that falls hangs, and over every one where it comes home: they go from light to light, with seven metres of dark between)
    if h == 0 && y > FLOOR && left && t == EDGE + i - 1 && edges(y, b) { return Some(LAMP_WARM); }
    if h == 0 && y > FLOOR { return Some(if t >= EDGE + i - 1 { s.edge }"""),
("""/// What stands in the middle of the hall:""","""/// Does the row that falls in this hall hang, or come home, under the edge of the floor at this height, so far from the street?
fn edges(y: i32, b: i32) -> bool {
    let n = (-7 - y).div_euclid(7);
    (b == 41 || b == 42) && y >= -7 || (0..=4).contains(&n) && [48 + 8 * n, 40 + 8 * n].iter().any(|e| (b == e + 1 || b == e + 2) && (*e > 40 || n == 0)) && b < ROW.1 - 1
}
/// What stands in the middle of the hall:"""),
("""    let mut v: Vec<Lamp> = plan.machines.iter().enumerate().map(|(n, m)| {
        let known = town.iter()""","""    let mut v: Vec<Lamp> = plan.machines.iter().enumerate().filter(|(_, m)| !matches!(m.id, "lantern" | "regulator" | "points" | "old" | "ladle.a" | "two")).map(|(n, m)| {
        let known = town.iter()"""),
("""        lamp(is, m.at * hook, Some(n as u8))
    }).collect();""","""        // (on the left they are amber, and on the right white: so one knows where one is)
        let right = m.at.translation.x < LOT as f32 * 0.5 - 15.0 && m.floor > FLOOR as i8;
        lamp(if right && is == Fixture::Shade { Fixture::Carbide } else { is }, m.at * hook, Some(n as u8))
    }).collect();"""),
]
