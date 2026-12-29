# a third way to measure how a hand is turned, for arms that point anywhere (the signal's blades): the shortest way from straight ahead.
# and the links of a hose lie along the line itself, and not along the straight pieces it is reckoned in: or they turn with a jerk as they come past a corner of it
import sys
root = sys.argv[1]; n = 0
def edit(f, pairs, mark):
    global n
    p = f'{root}/src/{f}'; s = open(p).read()
    if mark in s: return
    for a, b in pairs:
        assert s.count(a) == 1, (f, s.count(a), a[:100]); s = s.replace(a, b)
    open(p, 'w').write(s); n += 1; print('changed', f)
edit('kit.rs', [
 ("    pub sideways: Vec<usize>,\n", "    pub sideways: Vec<usize>,\n    /// and which have a hand that has come to where it points the shortest way from straight ahead (`Rig::shortest`)\n    pub shortest: Vec<usize>,\n"),
 ("sideways: vec![],", "sideways: vec![], shortest: vec![],")], 'pub shortest')
edit('rig.rs', [
 ("    pub sideways: Vec<usize>,\n", "    pub sideways: Vec<usize>,\n    /// Arms whose hands point anywhere, and may not turn over on the way: how they are turned is measured from having come there the shortest way from straight ahead.\n    pub shortest: Vec<usize>,\n"),
 ("sideways: b.sideways,", "sideways: b.sideways, shortest: b.shortest,"),
 ("let tool = if self.sideways.contains(&k) {", "let tool = if self.shortest.contains(&k) { shortest(at, d, roll) } else if self.sideways.contains(&k) {"),
 ("/// From one direction to another, so much of the way.\nfn turned_to(", """/// How a hand stands that points along `d`, and has come there the shortest way from pointing straight ahead with its front down; and is turned by so many degrees. However it goes about,
/// nothing of it turns over on the way, unless it points straight back.
pub(crate) fn shortest(at: Vec3, d: Vec3, roll: f32) -> Affine3A {
    let ahead = Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_quat(Quat::from_rotation_arc(Vec3::NEG_Z, d)) * ahead, at)
}
/// From one direction to another, so much of the way.
fn turned_to("""),
 ("            let mut q = line[k] + d * (s - upto[k]);\n", """            let mut q = line[k] + d * (s - upto[k]);
            // (which way it lies goes over from one piece of the line to the next: or it would turn with a jerk as it comes past a corner)
            let u = ((s - upto[k]) / (upto[k + 1] - upto[k]).max(1e-5)).clamp(0.0, 1.0);
            let next = if u > 0.5 && k + 1 < M { line[k + 2] - line[k + 1] } else if u < 0.5 && k > 0 { line[k] - line[k - 1] } else { d };
            let d = d.lerp(next.normalize_or(d), (u - 0.5).abs()).normalize_or(d);
            let side = (side - d * side.dot(d)).normalize_or(side);
""")], 'pub(crate) fn shortest')
if not n: print('nothing to do')
