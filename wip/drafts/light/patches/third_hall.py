P=[
("""/// The bells that light the hall hang in pairs, at a 36 and 56: so high, and so far from the street. (The beam they hang from goes from wall to wall, and passes between the places where the rows fall.)
const BELLS: [(i32, i32); 8] = [(-34, 31), (-34, 45), (-34, 61), (-34, 77), (-21, 62), (-7, 46), (0, 71), (26, 54)];""","""/// The bells that light the hall hang in pairs: so high, so far from the street, and how far either is from the left. (The beam they hang from goes from wall to wall, and passes between the places where the rows fall. Those over
/// the bridges hang at their ends: whoever stands on one to see the walls move does not stand in the light of a lamp, or there would be nothing beyond it.)
const BELLS: [(i32, i32, [f32; 2]); 8] = [(-34, 31, [36.0, 56.0]), (-34, 45, [36.0, 56.0]), (-34, 61, [36.0, 56.0]), (-34, 77, [36.0, 56.0]), (-21, 62, [30.5, 61.5]), (-7, 46, [30.5, 61.5]), (0, 71, [36.0, 56.0]), (26, 54, [36.0, 56.0])];"""),
("""    for (at, b0) in BELLS {""","""    for (at, b0, _) in BELLS {"""),
("""    for (y, b) in BELLS { for a in [36.0, 56.0] {""","""    for (y, b, a) in BELLS { for a in a {"""),
]
