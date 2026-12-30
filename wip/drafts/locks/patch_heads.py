B='/tmp/claude-0/s/988394540130/scratchpad/copy/locks/rust/crates/bloom_mill/src/station/'
def edit(p,rs):
    t=open(B+p).read()
    for a,b,n in rs:
        c=t.count(a)
        assert c==n,(p,a[:110],c)
        t=t.replace(a,b)
    open(B+p,'w').write(t)
LAND=('''        sort::STUFF | sort::BAG => ("arm.mill.dropload", 0.7, 1.0),
''','''        sort::STUFF | sort::BAG => ("arm.mill.dropload", 0.7, 1.0),
        sort::SOMEBODY => ("arm.mill.felt", 0.8, 0.65),
''',1)
edit('rattle.rs',[
 LAND,
 ('''            let big = q.max_element() > 0.30 || half > 0.13;
''','''            // (somebody is not laid on her side, whatever is the flattest of her)
            let (lies, half, wide) = if t.sort == sort::SOMEBODY { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else { (lies, half, wide) };
            let big = q.max_element() > 0.30 || half > 0.13;
''',1),
 ('''        let on = |p: Vec3| Spot::On(self.p.plate, p * self.k);
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
''','''        let on = |p: Vec3| Spot::On(self.p.plate, p * self.k);
        // (a head is somebody: it is not thrown about, comes down slowly, and stands, with its back to whoever had it)
        let head = b.sort == sort::SOMEBODY;
        let calm = if head { 0.12 } else { 1.0 };
        s.size(b.i, from, 0.05, 1.0, Ease::Line);
''',1),
 ('''            let turn = Quat::from_rotation_z(s.dice.range(-0.35, 0.35)) * b.lies;
''','''            let turn = Quat::from_rotation_z(s.dice.range(-0.35, 0.35) * calm) * b.lies;
''',1),
 ('''        let tips = Quat::from_rotation_x(s.dice.range(-0.8, 0.8)) * b.lies;
''','''        let tips = Quat::from_rotation_x(s.dice.range(-0.8, 0.8) * calm) * b.lies;
''',1),
 ('''.sqrt() * if b.sort == sort::PAPER { 2.4 } else { 1.0 };
        let turn = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies;
''','''.sqrt() * if b.sort == sort::PAPER || head { 2.4 } else { 1.0 };
        let turn = if head { outward(deg) } else { Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies };
''',1),
 ('''self.on_fan(deg, r, b.half), turn, if b.sort == sort::PAPER { Ease::Soft } else { Ease::Drop }, arc);''','''self.on_fan(deg, r, b.half), turn, if b.sort == sort::PAPER || head { Ease::Soft } else { Ease::Drop }, arc);''',1),
 ('''                let turn = Quat::from_rotation_y(d.range(-3.0, 3.0)) * if over { Quat::from_rotation_x(PI) } else { Quat::IDENTITY } * f.b.lies;
''','''                let turn = Quat::from_rotation_y(d.range(-3.0, 3.0)) * if over { Quat::from_rotation_x(PI) } else { Quat::IDENTITY } * f.b.lies;
                let turn = if f.b.sort == sort::SOMEBODY { outward(f.deg) } else { turn };
''',1),
 ('''        let turn = Quat::from_euler(glam::EulerRot::XYZ, s.dice.range(-2.5, 2.5), s.dice.range(-3.0, 3.0), 0.0) * b.lies;
''','''        let turn = Quat::from_euler(glam::EulerRot::XYZ, s.dice.range(-2.5, 2.5), s.dice.range(-3.0, 3.0), 0.0) * b.lies;
        let head = b.sort == sort::SOMEBODY;
        let turn = if head { outward(deg) } else { turn };
''',1),
 ('''        let lies = Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies;
        let e = s.lay(b.i, q, half * if b.sort == sort::PAPER { 2.2 } else { 1.0 }, self.on_fan(deg, r, b.half), lies, if b.sort == sort::PAPER { Ease::Soft } else { Ease::Drop },''','''        let lies = if head { outward(deg) } else { Quat::from_rotation_y(s.dice.range(-3.0, 3.0)) * b.lies };
        let e = s.lay(b.i, q, half * if b.sort == sort::PAPER || head { 2.2 } else { 1.0 }, self.on_fan(deg, r, b.half), lies, if b.sort == sort::PAPER || head { Ease::Soft } else { Ease::Drop },''',1),
 ('''fn turned(deg: f32) -> f32 {''','''/// Upright on the fan at such a place of it, and looking away from the middle.
fn outward(deg: f32) -> Quat { Quat::from_rotation_y((deg + 180.0).to_radians()) }
fn turned(deg: f32) -> f32 {''',1),
])
edit('locks.rs',[
 LAND,
 ('''            let big = q.max_element() > 0.23 || half > 0.075;
''','''            // (somebody is not laid on her side, whatever is the flattest of her)
            let (lies, half, wide) = if t.sort == sort::SOMEBODY { (Quat::IDENTITY, q.y, q.x.max(q.z)) } else { (lies, half, wide) };
            let big = q.max_element() > 0.23 || half > 0.075;
''',1),
])
edit('broker.rs',[LAND])
