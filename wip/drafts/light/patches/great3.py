P=[
("""/// The floor something in its room belongs to:""","""/// So many machines are worked out in one picture at the most, in a great hall; and how many of those that count most are worked out in every picture, and how many after them in every other.
const MOST: usize = 14;
const FIRST: usize = 10;
const NEXT: usize = 14;
/// Which of them are worked out in this picture. Of each: how much it counts (the less the more: metres), every how many pictures it has to be at the least if there is time, and in how many pictures it has not been.
/// A hundred of them are in the picture at once, and all of them move. The ten that count most have a turn in every picture, the next in every other, the rest in every sixth; and if that is too many, whoever has
/// waited longest goes first. (What stays a picture longer as it was is far off: there a hand's breadth is a dot.)
pub fn dues(all: &[(f32, u32, u32)]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..all.len()).filter(|i| all[*i].1 > 0).collect();
    v.sort_by(|a, b| all[*a].0.total_cmp(&all[*b].0));
    let mut due: Vec<(f32, usize)> = v.iter().enumerate().filter_map(|(n, i)| {
        let every = all[*i].1.max(if n < FIRST { 1 } else if n < FIRST + NEXT { 2 } else { 6 });
        let late = all[*i].2 as f32 / every as f32;
        (late >= 1.0).then_some((late, *i))
    }).collect();
    due.sort_by(|a, b| b.0.total_cmp(&a.0));
    due.into_iter().take(MOST).map(|d| d.1).collect()
}
/// The floor something in its room belongs to:"""),
]
