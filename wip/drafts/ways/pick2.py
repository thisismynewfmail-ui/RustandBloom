R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/rust/crates/'
p=R+'bloom_mill/src/station/picker.rs'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub('''Its
//! origin is the floor in the middle of its bay. Nobody pulls''','''Its
//! origin is the ceiling over the middle of its bay. Nobody pulls''')
sub('''/// So high over the floor its wheels run.
''','''/// So high over the floor of a bay that ceiling is.
''')
sub('''    let b = k.bone("box", [0.0, CEILING, 0.0]);
''','''    // (where what it lives on comes out of the ceiling)
    k.cube([0.0, 0.02, 0.0], [0.30, 0.06, 0.30], S::IRON);
    let b = k.bone("box", [0.0, 0.0, 0.0]);
''')
sub('''/// Where it has got to: its palm in the bay's own room, which way''','''/// Where it has got to: its palm, from the middle of the ceiling, which way''')
sub('''    let long = (CEILING - 0.30 - 0.17 - q.palm.y).max(0.12);
''','''    let long = (-q.palm.y - 0.30 - 0.17).max(0.12);
''')
sub('''    p.slide(h, Vec3::NEG_Y * (CEILING - 0.40 - q.palm.y));
''','''    p.slide(h, Vec3::Y * (q.palm.y + 0.40));
''')
sub('''palm: Vec3::new(stir(c * 0.13, s) * 0.8, 2.75 + stir(c * 0.21, s ^ 5) * 0.35, stir(c * 0.11, s ^ 9) * 0.8)''','''palm: Vec3::new(stir(c * 0.13, s) * 0.8, -2.2 + stir(c * 0.21, s ^ 5) * 0.35, stir(c * 0.11, s ^ 9) * 0.8)''')
sub('''        for (x, y, z) in [(0.0, 4.0, 0.0), (1.4, 2.2, -0.7), (-2.0, 0.6, 1.9)] {''','''        for (x, y, z) in [(0.0, -0.95, 0.0), (1.4, -2.75, -0.7), (-2.0, -4.35, 1.9)] {''')
sub('''spine[0] < CEILING - 0.28 &&''','''spine[0] < -0.28 &&''')
sub('''    view: [2.6, 30.0, 4.0, 6.0],''','''    view: [-1.7, 30.0, 4.0, 5.0],''')
open(p,'w').write(s)
p=R+'bloom_godot/src/works_ways.rs'; s=open(p).read()
sub('''        let (a, z) = (lo - mid, (hi - mid).with_y(picker::CEILING + 0.2));
        if !m.floor.put_in(key, kind, h.room * Affine3A::from_translation(mid), Some((a.with_y(0.0), z)), m.on, false) { return; }
''','''        let top = mid + Vec3::Y * picker::CEILING;
        if !m.floor.put_in(key, kind, h.room * Affine3A::from_translation(top), Some(((lo - top).with_y(-picker::CEILING), (hi - top).with_y(0.2))), m.on, false) { return; }
''')
sub('''palm: b.palm - mid, yaw''','''palm: b.palm - top, yaw''')
open(p,'w').write(s)
