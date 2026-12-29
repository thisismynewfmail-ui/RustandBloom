R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'rust/crates/bloom_mill/src/shown.rs'; s=open(p).read()
a='''    /// Whoever goes from one hand into another goes there, and does not jump; and nobody who was not there is taken from anywhere.
'''
assert a in s
s=s.replace(a,'''    /// Whoever has stood in the hall until now, on their own feet, is not on the scales in the next picture: they are taken there from where they stood.
    #[test]
    fn whoever_is_called_up_comes_from_where_they_stood() {
        let mut h = Hands::default();
        let hall = Vec3::new(2.1, 0.95, 0.4);
        assert!(!h.knows(7));
        h.stood(7, Affine3A::from_translation(hall));
        let mut was = hall;
        for i in 0..90 {
            h.turns();
            let mut q = Held { seat: Affine3A::from_translation(Vec3::new(0.0, 1.0, 0.0)), ..Default::default() };
            assert!(h.holds(7, 3, &Affine3A::IDENTITY, &mut q, None, 1.0 / 60.0));
            let at = Vec3::from(q.seat.translation);
            assert!(at.distance(was) < 0.09, "{i}: {} at once", at.distance(was));
            was = at;
        }
        assert!(h.knows(7) && was.distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-4, "{was}");
    }
'''+a,1)
open(p,'w').write(s)
# the drill: where the head was, and all about the peg
p=R+'godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub('''	var got := 0
	for go in 40:
		var v := _there("head", "on", "ring21")
''','''	var got := 0
	var came := Vector3.ZERO  # where the cup went by
	for go in 40:
		var v := _there("head", "on", "ring21")
''')
sub('''		await _press("alt")
		if d._check("%s takes them out of it" % Prefs.hint("alt"), await d._until(func(): return p.bears() == q["id"], 2.0)):
			got = q["id"]
			break
''','''		came = _again(q["tok"]).get("at", q["at"])
		await _press("alt")
		if d._check("%s takes them out of it" % Prefs.hint("alt"), await d._until(func(): return p.bears() == q["id"], 2.0)):
			got = q["id"]
			break
''')
sub('''		p.look_at_point(w.works_spot(Vector3(8.3 if _black else 9.5, -16.7, 15.0 + sin(go * 0.7) * 3.0), false))
''','''		p.look_at_point(came + Vector3(sin(go * 0.7) * 0.25, -0.12 * (go % 3), cos(go * 0.7) * 0.25))
''')
sub('''	_look(took["at"])
	d._check("the belt says that it could hang there again", await d._until(func(): return p.aimed.get("hand", "") == "Hang it up", 2.0))
''','''	# (what hangs beside it may be in the way: a little lower, a little higher)
	var says := false
	for go in 12:
		_look(took["at"] + Vector3(0, -0.06 * (go % 6), 0))
		says = await d._until(func(): return p.aimed.get("hand", "") == "Hang it up", 0.4)
		if says:
			break
	d._check("the belt says that it could hang there again", says)
''')
open(p,'w').write(s)
