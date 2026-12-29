import sys
root = sys.argv[1]; bad = 0
def edit(path, pairs):
    global bad
    p = root + '/' + path; s = open(p).read()
    for a, b in pairs:
        if b in s and (a not in s or a in b): continue
        if a not in s: print('NOT FOUND in', path, ':', a[:100].replace('\n', ' | ')); bad += 1; continue
        s = s.replace(a, b, 1)
    open(p, 'w').write(s)
edit('src/rig.rs', [
('''    /// 2 for something without an elbow that bends all along: the tool simply is where it ought to be, and a cord makes the arm
    pub free: bool,
}''','''    /// 2 for something without an elbow that bends all along: the tool simply is where it ought to be, and a cord makes the arm
    pub free: bool,
    /// its hand is turned by its own left and right, and not by where it looks: for one whose shoulder sits on somebody's side, and that reaches down past them
    pub sideways: bool,
}'''),
('''            let tool = hand(at, d, front);
            (bones[a.foot as usize], ''','''            let tool = if a.sideways { sideways(at, d, base.transform_vector3(Vec3::X), roll) } else { hand(at, d, front) };
            (bones[a.foot as usize], '''),
('''/// From one direction to another, so much of the way.
fn turned_to(''','''/// How a hand stands that points along `d`, with what lies across it as nearly as it can along `x`, and is turned by so many degrees.
pub(crate) fn sideways(at: Vec3, d: Vec3, x: Vec3, roll: f32) -> Affine3A {
    let y = -d;
    let x = (x - d * x.dot(d)).normalize_or(across(d).0);
    Affine3A::from_mat3_translation(Mat3::from_axis_angle(d, roll.to_radians()) * Mat3::from_cols(x, y, x.cross(y)), at)
}
/// From one direction to another, so much of the way.
fn turned_to('''),
])
edit('src/arm.rs', [('''home, free: make == Make::Spine });''','''home, free: make == Make::Spine, sideways: false });''')])
edit('src/phrases.rs', [
('''    let (d, foot) = (way.normalize_or(Vec3::NEG_Y), foot_of(rig, arm));
    let w = tip - d * a.l3;
''','''    let (d, foot) = (way.normalize_or(Vec3::NEG_Y), foot_of(rig, arm));
    let w = tip - d * a.l3;
    if a.sideways {
        let l = foot.inverse().transform_point3(w);
        return crate::rig::sideways(w, d, (foot * Affine3A::from_rotation_y((-l.x).atan2(-l.z))).transform_vector3(Vec3::X), roll);
    }
'''),
('''so that whatever runs along `along` lies across its palm. Of the two ways there are
/// it says the shorter.
pub fn across_palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, along: Vec3) -> f32 {''','''so that whatever runs along `along` lies across its palm. Of the two ways there are
/// it says the one in which the fingers come round from `fingers`; the shorter, if that says nothing.
pub fn across_palm(rig: &Rig, arm: usize, tip: Vec3, way: Vec3, along: Vec3, fingers: Vec3) -> f32 {'''),
('''    if deg > 90.0 { deg - 180.0 } else if deg < -90.0 { deg + 180.0 } else { deg }
}''','''    let other = if deg > 0.0 { deg - 180.0 } else { deg + 180.0 };
    let round = |deg: f32| -tool_at(rig, arm, tip, way, deg).transform_vector3(Vec3::Z).dot(fingers);
    if (round(deg) - round(other)).abs() > 0.02 { if round(deg) > round(other) { deg } else { other } } else if deg.abs() > 90.0 { other } else { deg }
}'''),
])
print('across:', 'all in' if not bad else f'{bad} not found')
