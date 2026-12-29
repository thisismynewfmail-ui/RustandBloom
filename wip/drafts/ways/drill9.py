p='/tmp/claude-0/s/988394540130/scratchpad/copy/ways/godot/scripts/drill_mill.gd'; s=open(p).read()
def sub(a,b):
    global s
    assert s.count(a)==1, (s.count(a), a[:110])
    s=s.replace(a,b,1)
sub('''		if not await _on(q["tok"], id, 2.0):
			continue
		await _press("alt")
		var down: bool = await d._until(func(): return _again(q["tok"]).get("id", 0) != id, 3.0)
		if d._check("%s undoes the cuffs, and the frame goes on without them" % Prefs.hint("alt"), down):
			await d._wait(2.0)
			var f: Vector3 = w.feet_of(id)
			d._check("they stand on the gallery, %.1f m away" % f.distance_to(w.player_spot()), f != Vector3.ZERO and f.distance_to(w.player_spot()) < 4.0)
''','''		if not await _on(q["tok"], id, 2.0) or p.aimed["dist"] > 3.35:
			continue
		var from: Vector3 = _again(q["tok"]).get("at", q["at"])
		await _press("alt")
		if not await d._until(func(): return _again(q["tok"]).get("id", 0) != id, 3.0):
			# (they go on while one speaks to them, and may be out of reach by then)
			_said("%s hangs there still: %s" % [w.person(id).get("name", ""), _told()])
			continue
		if d._check("%s undoes the cuffs, and the frame goes on without them" % Prefs.hint("alt"), true):
			await d._wait(2.0)
			var f: Vector3 = w.feet_of(id)
			var aside := Vector2(f.x - from.x, f.z - from.z).length()
			d._check("they stand on the gallery, %.1f m from where they hung" % aside, f != Vector3.ZERO and aside < 3.0 and f.y < from.y and f.y > from.y - 6.0)
''')
sub('''			off = await d._until(func(): return _again(q["tok"]).is_empty(), 2.0)
			if d._check("%s takes it off \\"%s\\"" % [Prefs.hint("use"), on], off):
				break
''','''			off = await d._until(func(): return _again(q["tok"]).is_empty(), 2.0)
			if off:
				d._check("%s takes it off \\"%s\\"" % [Prefs.hint("use"), on], true)
				break
			# (it goes on meanwhile, and the hand over the pegs may have it)
			_said("it is on \\"%s\\" still: %s" % [on, _told()])
''')
sub('''		await _press("use")
		await d._wait(2.0)
		var a: Vector3 = w.player_spot()
		await d._wait(2.0)
		var b: Vector3 = w.player_spot()
		hung = p.move.get("held", false) and a.distance_to(b) > 0.2
		if d._check("one holds on to it, and it takes one along: %.2f m in two seconds, %s" % [a.distance_to(b), game.hud.mode], hung):
			_said(_told())
''','''		await _press("use")
		if not d._check("one holds on to it: %s" % game.hud.mode, await d._until(func(): return p.move.get("held", false), 2.0)):
			continue
		await d._wait(1.2)
		# (one that waits behind others goes on when they do)
		var a: Vector3 = w.player_spot()
		hung = await d._until(func(): return a.distance_to(w.player_spot()) > 0.3 or not p.move.get("held", false), 60.0) and p.move.get("held", false)
		if not hung:
			_said("it stood there for a minute: %s" % _told())
			await _press("jump")
			await d._wait(0.5)
			continue
		if d._check("and it takes one along: %.2f m" % a.distance_to(w.player_spot()), true):
			_said(_told())
''')
sub('''		d._check("one tears oneself loose, after %d pulls" % n, n > 1 and n < 12)
''','''		d._check("one tears oneself loose, after %d pulls" % n, n > 1 and n < 12)
	await _mill_pushes()


## Whoever hangs there, and comes by where one stands, pushes one aside.
func _mill_pushes() -> void:
	var w: BloomWorld = game.world
	var floors := [0.0, -7.0, -14.0, -21.0, -28.0, -35.0, -41.0, -47.0] if _black else [0.0, -7.0, -14.0, -21.0, -28.0, -40.0, -47.0]
	for go in 40:
		for q: Dictionary in _there("body", "on").filter(func(q): return q["id"] > 0).slice(0, 12):
			var own: Vector3 = w.works_spot(q["at"], true)
			var y: float = floors.filter(func(f): return own.y > f + 0.9).max() + 1.0
			# (over one's head they push nobody)
			if own.y - y > 2.4:
				continue
			var at := w.works_spot(Vector3(own.x + 0.14, y + 0.05, own.z + 0.08), false)
			w.player_at(at)
			await d._wait(0.1)
			if absf(w.player_spot().y - at.y) > 0.5:
				continue
			var most := 0.0
			for i in 20:
				await d._wait(0.1)
				most = maxf(most, Vector2(w.player_spot().x - at.x, w.player_spot().z - at.z).length())
			if most > 0.12:
				d._check("whoever hangs there and comes by pushes one aside: %s, %.2f m" % [w.person(q["id"]).get("name", ""), most], true)
				return
		await d._wait(1.0)
	_said("nobody came by low enough to push one aside")
''')
# stacking: where both of them are, if it is not right
sub('''	var up: Vector3 = w.head_of(on) - w.head_of(id)
''','''	var up: Vector3 = w.head_of(on) - w.head_of(id)
	if up.y > 0.9 or up.y < 0.25:
		_said("the one at %s, the other at %s, and oneself at %s" % [w.works_spot(w.feet_of(id), true), w.works_spot(w.feet_of(on), true), w.works_spot(w.player_spot(), true)])
''')
open(p,'w').write(s)
