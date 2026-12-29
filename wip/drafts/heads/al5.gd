func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	w.live(false, 1.0)
	for c in [3, 2]:
		for q in w.heads_about(c).filter(func(q): return q["make"] == "heap" and q["place"] == 0):
			await a._before(q, 1.35)
			var o: Dictionary = a._one(q["prop"])
			if o.is_empty():
				print("  no heap there: ", q["at"])
				continue
			var f: Vector3 = o["at"]
			var v := []
			for dx in [-0.9, -0.45, 0.0, 0.45, 0.9]:
				for dz in [-0.8, -0.4, 0.0, 0.4, 0.8]:
					v.append(snappedf(w.clear_to(f + Vector3(dx, 1.2, dz), Vector3.DOWN, 3.0) - 1.2, 0.05))
			print("  heap of people %d, lot %s, foot %s: the ground is so far under it at 25 points: %s" % [c, q["lot"], f, v])
