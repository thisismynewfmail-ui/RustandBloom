var H := "metro"
var FROM := 0
var SECS := 240.0
var DIR := "/tmp/claude-0/s/988394540130/scratchpad/mill/house2/game/"

func own(at: Vector3) -> Vector3:
	return w.works_spot(at, true).snapped(Vector3.ONE * 0.1)

func frames(n: int) -> void:
	for k in n:
		await game.get_tree().process_frame

func go() -> void:
	var q: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(DIR + "walk_" + H + ".json"))
	var path: Array = q["path"]
	var there := func() -> bool: var o: Vector3 = own(w.player_spot()); return w.exhibits().size() > 1 and o.x > -5.0 and o.x < 40.0 and o.z > -8.0 and o.z < 45.0
	if not there.call() or H == "kuro":
		var h: Dictionary = w.lot_near("recycling centre" if H == "metro" else "reclamation yard", 2 if H == "metro" else 3)
		w.garden(false)
		w.god(true)
		for k in 900:
			w.player_at(h["entry"] + Vector3(0, 0.6, 0))
			await frames(4)
			if k > 60 and there.call() and w.frame(0.0, game.player.cam.global_position) == 0:
				break
		print("before ", h["name"], " of ", h["place"], ", in its own room at ", own(w.player_spot()))
	var c: Array = path[FROM]
	w.player_at(l.room(Vector3(c[0], c[1] + 0.1, c[2])))
	await d._until(func(): return w.frame(0.0, game.player.cam.global_position) == 0 and w.cast_size().y == 0, 60.0)
	print("begins at ", FROM, " ", c, ", I am at ", own(w.player_spot()), ", hour ", w.clock() if w.has_method("clock") else "")
	var n: int = await walk(path, q["goals"], FROM, SECS)
	print("== got to ", n, " of ", path.size(), ", I am at ", own(w.player_spot()))

func walk(path: Array, goals: Array, from: int, secs: float) -> int:
	var p = game.player
	var i := from
	var still := 0.0
	var t0 := Time.get_ticks_msec()
	var lived := 0.0
	Input.action_press("forward")
	while i < path.size() and Time.get_ticks_msec() - t0 < secs * 1000.0:
		var c: Array = path[i]
		var to: Vector3 = l.room(Vector3(c[0], c[1], c[2]))
		var me: Vector3 = w.player_spot()
		var off := Vector2(to.x - me.x, to.z - me.z)
		if off.length() < 0.32 and absf(to.y - me.y) < 1.2:
			for g in goals:
				if int(g[0]) == i:
					print("  %s after %.0f s, at %s" % [g[1], lived, own(me)])
			i += 1
			still = 0.0
			continue
		if p.move.get("held", false):
			print("HELD at %d %s: %s" % [i, c, game.hud.mode])
			for k in 12:
				if not p.move.get("held", false):
					break
				await d._press("jump")
			still = 0.0
			continue
		if absf(me.y - to.y) > 3.0:
			print("FELL at %d %s: I am at %s" % [i, c, own(me)])
			w.player_at(to + Vector3(0, 0.1, 0))
			await frames(6)
			still = 0.0
			continue
		p.yaw = atan2(-off.x, -off.y)
		p.pitch = -0.05
		await game.get_tree().process_frame
		still += 0.05
		lived += 0.05
		var k := int(round(still * 20.0))
		if k % 16 == 14:
			var a: Dictionary = p.aimed
			var v = a.get("verbs", [])
			if v.size() > 0 and ("Open" in String(v[0]) or "open" in String(v[0])):
				print("  a door at %d %s: %s" % [i, c, v])
				await d._press("use")
		if k % 40 == 39:
			# (round whoever stands there)
			var s := "left" if k % 80 == 39 else "right"
			Input.action_press(s)
			await frames(9)
			Input.action_release(s)
		if still > 9.0:
			print("STUCK at %d %s: I am at %s, before me %s %s %s" % [i, c, own(me), p.aimed.get("name", ""), p.aimed.get("verbs", []), p.move.get("wall", "")])
			w.player_at(to + Vector3(0, 0.1, 0))
			await frames(6)
			i += 1
			still = 0.0
	Input.action_release("forward")
	return i
