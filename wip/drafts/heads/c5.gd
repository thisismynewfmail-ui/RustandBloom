func go() -> void:
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	var q: Dictionary
	for o: Dictionary in w.heads_about(2):
		if o["make"] == "rack" and o["on"]:
			q = o
			break
	print(q)
	await a._before(q)
	await a._still(q["prop"])
	var id: int = q["who"]
	for what in ["none", "chosen", "passed"]:
		if what != "none":
			print(what, " ", w.head_tries("%s#%d" % [what, q["prop"]], 1))
			for i in 200:
				w.live_on(0.05)
				await game.get_tree().process_frame
				var o: Dictionary = a._one(q["prop"])
				if i % 6 == 0 or o.get("what", "") == "":
					print("   %.2f  %s t %.2f shown %.2f of %.2f  head %s" % [i * 0.05, o.get("what", ""), o.get("t", -1.0), o.get("shown", -1.0), o.get("long", -1.0), w.head_of(id) - o["at"]])
				if i > 10 and o.get("what", "") == "":
					break
		await a._go(1.0)
		var o: Dictionary = a._one(q["prop"])
		print(what, ": player ", w.player_spot() - o["at"], " head_of ", w.head_of(id) - o["at"], " face_of ", w.face_of(id) - o["at"], " is ", o["who"])
		for y in [0.3, 0.2, 0.1, 0.0, -0.1, -0.2, -0.3]:
			var line := ""
			for x in [-0.3, -0.15, 0.0, 0.15, 0.3]:
				game.player.look_at_point(w.head_of(id) + Vector3(0, y, 0) + q["look"].cross(Vector3.UP) * x)
				await d._wait(0.12)
				var m: Dictionary = game.player.aimed
				line += " %s" % (("P%.2f" % m["dist"]) if m.get("kind", "") == "person" and int(m.get("id", 0)) == id else ("p%.2f" % m["dist"]) if m.get("kind", "") == "person" else ("-%.2f" % m["dist"]) if m.get("kind", "") == "prop" else m.get("kind", "?"))
			print("  y %5.2f  %s" % [y, line])
