R='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/'
p=R+'godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert a in s, a[:90]
    s=s.replace(a,b,1)
sub('''	for who: int in [on, id]:
		_look(w.head_of(who))
		await d._wait(0.3)
		await _press("use")
''','''	for who: int in [on, id]:
		# (into the middle of the block: the crown of whoever is in it is its upper edge)
		await d._until(func(): _look(w.feet_of(who) + Vector3(0, 0.26, 0)); return int(p.aimed.get("id", 0)) == who, 3.0)
		await _press("use")
''')
sub('''				var back: Dictionary = w.works_buy(lot, t["key"])
				d._check("one can have them back, for %.2f" % t["asks"], back.get("word", "x") == "" and await d._until(func(): return p.bears() == id, 3.0))
''','''				d._check("nobody gets rich with that", t["asks"] > r["coins"])
				var lies: Vector3 = w.works_spot(w.feet_of(id), true)
				d._check("they stand on the floor of the shop, at %s" % lies, lies.y > 0.5 and lies.y < 2.0)
				var back: Dictionary = w.works_buy(lot, t["key"])
				d._check("one can have them back, for %.2f: %s" % [t["asks"], back.get("said", "")], back.get("word", "x") == "" and await d._until(func(): return p.bears() == id, 3.0))
''')
# a belt: as long as it takes
sub('''		w.player_at(w.settle(q["at"] + side + Vector3(0, 0.6, 0)))
		if await _on(q["tok"], 0, 1.2) and p.aimed.get("dist", 9.0) < 3.2:
''','''		w.player_at(w.settle(q["at"] + side + Vector3(0, 0.6, 0)))
		if await _on(q["tok"], 0, 2.5) and p.aimed.get("dist", 9.0) < 3.2:
''')
open(p,'w').write(s)
p=R+'rust/crates/bloom_core/src/life/mill/run.rs'; s=open(p).read()
sub("    fn the_house_there(&self, l: Place) -> Option<Affine3A> {","    pub(super) fn the_house_there(&self, l: Place) -> Option<Affine3A> {")
open(p,'w').write(s)
# the test: where they lie
p=R+'rust/crates/bloom_core/src/life/mill/touched.rs'; s=open(p).read()
sub('''    in_order(&st, l, &g);
    // ---- and back
    st.me().coins = 500.0;
''','''    in_order(&st, l, &g);
    // (on the floor of the shop, and not at the bottom of a well)
    let q = st.soc.the_house_there(l).expect("a house").inverse().transform_point3(st.soc.p(who).at.into());
    let (x0, z0, x1, z1) = crate::civ::own::mill::numbers::house(mill(&st, l).house).store;
    assert!(q.x > x0 as f32 && q.x < x1 as f32 + 1.0 && q.z > z0 as f32 && q.z < z1 as f32 + 1.0 && (q.y - 1.0).abs() < 0.5, "they stand at {q}, and the shop is {:?}", (x0, z0, x1, z1));
    // ---- and back
    st.me().coins = 500.0;
''')
open(p,'w').write(s)
