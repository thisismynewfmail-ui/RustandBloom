D='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/rust/crates/bloom_core/src/'
def edit(f,subs):
    t=open(D+f).read()
    for x,y,*n in subs:
        n=n[0] if n else 1
        assert t.count(x)==n,(f,t.count(x),x[:110]); t=t.replace(x,y)
    open(D+f,"w").write(t)
edit("droid/pressed.rs",[
('''    /// (nought: as is usual); `much`: how far up it has run. It is still whoever it was. A cube can still be rolled out, and a plate can run: then it is that. False, if that is
    /// what it is already.''','''    /// (nought: as is usual); `much`: how far up it has run. It is still whoever it was. A cube can still be rolled out, a plate can be rolled again if that makes it thinner, and a
    /// plate can run: then it is that. False, if that is what it is already.'''),
('''        if how == How::Strips || self.pressed.as_ref().is_some_and(|q| q.how == how) {
            return false;
        }''','''        let thin = room.min_element();
        let thinner = |q: &Pressed| how == How::Plate && thin > 0.0 && thin + 0.002 < q.size.into_iter().fold(f32::MAX, f32::min);
        if how == How::Strips || self.pressed.as_ref().is_some_and(|q| q.how == how && !thinner(q)) {
            return false;
        }'''),
('''    /// What becomes of somebody follows from how the machine will stand when it is over:''','''    /// A bar is rolled into a plate, and that goes through the next pair of rolls as well: thinner each time, and never thicker again; and what is in it is what was in it before.
    #[test]
    fn a_plate_can_be_made_a_thinner_one() {
        let mut d = one(Class::Nandroid, 0, 3);
        assert!(d.press(How::Cube, Vec3::new(0.30, 1.20, 0.30), 0.0, 1, 1.0, 0));
        let was = d.pressed.clone().expect("just now");
        for (i, thick) in [0.16f32, 0.11, 0.075, 0.05, 0.03].into_iter().enumerate() {
            assert!(d.press(How::Plate, Vec3::splat(thick), 0.0, 2, 2.0 + i as f64, 0), "{thick}");
            let q = d.pressed.clone().expect("just now");
            assert!(q.how == How::Plate && (q.size.into_iter().fold(f32::MAX, f32::min) - thick).abs() < 1e-3, "{:?}", q.size);
            assert!(q.torso == was.torso && q.limbs == was.limbs);
            for no in [Vec3::splat(thick), Vec3::splat(0.2), Vec3::ZERO] { assert!(!d.press(How::Plate, no, 0.0, 2, 9.0, 0) && d.pressed.as_deref() == Some(&*q)); }
        }
    }

    /// What becomes of somebody follows from how the machine will stand when it is over:'''),
])
print("laid in")
# ------------------------------------------------------------------------------------------------ how far they are heard, and that the band waits for them
R='/tmp/claude-0/s/988394540130/scratchpad/copy/giants/'
def one(f,x,y):
    t=open(R+f).read(); assert t.count(x)==1,(f,t.count(x)); open(R+f,"w").write(t.replace(x,y))
one("rust/crates/bloom_godot/src/mill_band.rs",'''        "press_home" | "stroke" | "blow" | "stampdown" | "dropload" | "platen" => 1.0,
''','''        "press_home" | "stroke" | "blow" | "stampdown" | "dropload" | "platen" => 1.0,
        "monday" | "tuesday" => 1.0,
''')
one("godot/scripts/mill_noise.gd",'''	"far": 26.0, "still": 6.0,
''','''	"far": 26.0, "still": 6.0,
	"monday": 36.0, "tuesday": 36.0, "teeth": 14.0, "tock": 9.0, "gulp": 9.0,
''')
print("and heard")
