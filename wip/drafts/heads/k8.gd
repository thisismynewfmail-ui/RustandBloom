func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	for c in [3, 2]:
		var all: Array = w.heads_about(c).filter(func(q): return q["make"] == "till")
		print("==== people ", c, ": ", all.size(), " tills, ", all.filter(func(q): return q["on"]).size(), " with somebody awake")
		all.sort_custom(func(x, y): return int(x["on"]) > int(y["on"]))
		w.set_time(12.0, 0.8)
		for q in all.slice(0, 3):
			await a._before(q, 1.8)
			var last: int = a._one(q["prop"]).get("turn", -1)
			var n := {}
			var near := {}
			var t := 0.0
			while t < 45.0:
				await a._go(a.beat)
				t += a.beat
				var o: Dictionary = a._one(q["prop"])
				if o.get("turn", -1) >= 0 and o["turn"] != last:
					last = o["turn"]
					n[o["what"]] = n.get(o["what"], 0) + 1
				if int(t * 10.0) % 50 == 0:
					for k in 40:
						var id: int = w.who_near(k)
						if id < 2: break
						var f: Vector3 = w.feet_of(id)
						if f != Vector3.ZERO and absf(f.y - q["stand"].y) < 1.5 and f.distance_to(q["stand"]) < 18.0:
							var p: Dictionary = w.person(id)
							near[id] = [p["role"], snappedf(f.distance_to(q["stand"]), 0.1)]
			print("  till at %s, lot %s, on %s, tier %d: done %s" % [q["at"].snapped(Vector3.ONE * 0.1), q["lot"], q["on"], q["tier"], n])
			print("     near it (what they are, how far off at the last look): ", near.values())
