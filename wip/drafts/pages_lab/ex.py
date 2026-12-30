p='/tmp/claude-0/s/988394540130/scratchpad/pages_lab/examples/wares.rs'; t=open(p).read()
if 'fn bare_hand' not in t:
    t=t.replace('''fn thing(kind''','''/// Only a hand, as it is bent in some thing: to see what there is to work with.
fn bare_hand(d: &Drawn, bend: [i16; 4]) -> Shaped {
    let l = d.parts.iter().find(|l| l.seat == Seat::ArmR).unwrap();
    let q = bit(l, bend, Share::Hand(0.9));
    let (lo, hi) = q.s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    let mid = (lo + hi) * 0.5;
    let mut s = q.s.clone();
    // (upright, and the palm to whoever looks)
    s.pos.iter_mut().for_each(|p| *p = (glam::Quat::from_rotation_z(std::f32::consts::PI) * (Vec3::from(*p) - mid)).into());
    s.nrm.iter_mut().for_each(|p| *p = (glam::Quat::from_rotation_z(std::f32::consts::PI) * Vec3::from(*p)).into());
    let l = bloom_core::droid::form::Loose { body: s, face: Default::default(), atlas: q.atlas, mien: Canvas::filled(1, 1, Rgb::BLACK), lo: lo - mid, hi: hi - mid, mid, root: glam::Affine3A::IDENTITY };
    Shaped { loose: l, grip: glam::Affine3A::IDENTITY, lamp: None }
}

fn thing(kind''',1)
    t=t.replace('''        let (mut yaw, mut pitch) = (28.0, 14.0);''','''        let (mut yaw, mut pitch) = (28.0, 14.0);
        let mut bend = [0i16, 20, 35, 20];''',1)
    t=t.replace('''"steel" => d.steel = true,''','''"wrist" => bend[1] = x.parse().unwrap(), "fingers" => bend[2] = x.parse().unwrap(), "thumb" => bend[3] = x.parse().unwrap(), "steel" => d.steel = true,''',1)
    t=t.replace('''        let q = shaped(&d);
''','''        let q = if kind == "hand" { bare_hand(&thing("shellback", d.head.unwrap().class, d.head.unwrap().model, i as u32 + 3), bend) } else { shaped(&d) };
''',1)
    open(p,'w').write(t)
