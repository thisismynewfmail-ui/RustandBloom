import sys
root = sys.argv[1]; bad = 0
p = root + '/src/phrases.rs'; s = open(p).read()
if 'pub fn tool_at(' not in s:
    s = s.rstrip('\n') + '''

// ---- how something lies in a hand

/// Where the foot of an arm is as long as nothing has moved.
fn foot_of(rig: &Rig, arm: usize) -> Affine3A {
    let mut b = rig.arms[arm].foot;
    let mut x = Affine3A::IDENTITY;
    while b != crate::kit::BASE { x = rig.bones[b as usize].rest * x; b = rig.bones[b as usize].on; }
    x
}
/// How the tool of an arm stands in the room when its business end is at `tip` and it points along `way`, turned about that by `roll` degrees: for whoever has to know
/// beforehand how a limb will lie in it. (The arm's foot has to be where it was made.)
pub fn tool_at(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, roll: f32) -> Affine3A {
    let a = &rig.arms[arm];
    let (d, foot) = (way.normalize_or(Vec3::NEG_Y), foot_of(rig, arm));
    let w = tip - d * a.l3;
    let front = if a.free { (w - Vec3::from(foot.translation)).normalize_or(Vec3::NEG_Z) } else {
        let l = foot.inverse().transform_point3(w);
        (foot * Affine3A::from_rotation_y((-l.x).atan2(-l.z))).transform_vector3(Vec3::NEG_Z)
    };
    let y = -d;
    let z = -(front - d * front.dot(d)).normalize_or(across(d).1);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_cols(y.cross(z), y, z), w)
}
/// How far a hand ([`crate::arm::Tool::Hand`], tongs) has to be turned about the way it points, so that whatever runs along `along` lies across its palm. Of the two ways there are
/// it says the shorter.
pub fn across_palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, along: Vec3) -> f32 {
    let x = tool_at(rig, arm, tip, way, 0.0);
    let d = way.normalize_or(Vec3::NEG_Y);
    let (a, b) = (x.transform_vector3(Vec3::X), (along - d * along.dot(d)).normalize_or(x.transform_vector3(Vec3::X)));
    let deg = a.cross(b).dot(d).atan2(a.dot(b)).to_degrees();
    if deg > 90.0 { deg - 180.0 } else if deg < -90.0 { deg + 180.0 } else { deg }
}
/// How a tool has to stand for a thing that lies in it like that (`lies`, measured from the tool) to come to be at `at`: where its business end goes, which way it points, how far it
/// is turned. The thing may be turned about its own length (y): it is, until the hand comes as nearly as it can from `from`. Says how the thing will be, too.
pub fn hand_for(rig: &Rig, arm: usize, lies: Affine3A, at: Affine3A, from: Vec3) -> (Vec3, Vec3, f32, Affine3A) {
    let a = &rig.arms[arm];
    let (mut best, mut out) = (f32::MIN, None);
    for i in 0..36 {
        let thing = at * Affine3A::from_rotation_y(i as f32 / 36.0 * std::f32::consts::TAU);
        let tool = thing * lies.inverse();
        let d = tool.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y);
        let k = -d.dot(from.normalize_or(Vec3::Y));
        if k > best { best = k; out = Some((tool, d, thing)); }
    }
    let (tool, d, thing) = out.expect("there are always thirty-six ways");
    let tip = Vec3::from(tool.translation) + d * a.l3;
    let x = tool_at(rig, arm, tip, d, 0.0);
    let (p, q) = (x.transform_vector3(Vec3::X), tool.transform_vector3(Vec3::X));
    (tip, d, p.cross(q).dot(d).atan2(p.dot(q)).to_degrees(), thing)
}
'''
    s = s.replace('use glam::{Quat, Vec3};', 'use glam::{Affine3A, Mat3, Quat, Vec3};', 1)
    if 'use glam::{Affine3A, Mat3, Quat, Vec3};' not in s: print('NOT FOUND: use glam'); bad += 1
    open(p, 'w').write(s)
p = root + '/src/score.rs'; s = open(p).read()
if 'pub fn takes_as_it_is(' not in s:
    a = '''    /// It lets go of it: from now on it lies there.
    pub fn give('''
    if a not in s: print('NOT FOUND: give'); bad += 1
    s = s.replace(a, '''    /// The same, but the thing keeps the place and the turn it has to the tool. `lies` is how it stands, measured from the tool (`phrases::tool_at(..).inverse() * thing`). It is not
    /// drawn up to the grip, as with [`Score::take`]: a limb that was taken hold of by its middle is held by its middle.
    pub fn takes_as_it_is(&mut self, rig: &Rig, h: &mut Hand, i: u8, lies: glam::Affine3A) {
        let (_, q, at) = lies.to_scale_rotation_translation();
        self.lay(i, h.t, 0.10, Spot::On(rig.arms[h.arm].tool, at), q, Ease::Soft, [0.0; 3]);
        if let Some((k, _)) = self.arms[h.arm].tip.last_mut() {
            if let Spot::Thing(j, o) = k.v { if j == i { k.v = Spot::Was(j, o); } }
        }
        h.t += 0.10;
    }
''' + a, 1)
    open(p, 'w').write(s)
print('phrases:', 'all in' if not bad else f'{bad} not found')
