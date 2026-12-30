func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	w.live(false, 1.0)
	print("==== how the heaps lie")
	for c in [3, 2]:
		for q in w.heads_about(c).filter(func(q): return q["make"] == "heap" and q["place"] == 0 and q["lot"].x < 0):
			await a._before(q, 1.35)
			var o: Dictionary = a._one(q["prop"])
			if o.is_empty():
				print("  no heap there: ", q["at"])
				continue
			var f: Vector3 = o["at"]
			var v := []
			for dx in [-0.95, -0.45, 0.0, 0.45, 0.95]:
				for dz in [-0.95, -0.4, 0.0, 0.4, 0.95]:
					v.append(snappedf(w.clear_to(f + Vector3(dx, 1.2, dz), Vector3.DOWN, 3.0) - 1.2, 0.05))
			print("  heap of people %d, foot %s: the ground is so far under it at 25 points: %s" % [c, f, v])
	print("==== somebody else goes up to those")
	game.args["culture"] = "3"
	game.args["make"] = "till,terminal,frame,rack,heap"
	await a._attended_by()
	print("==== the others, with nobody in one's hands: ", w.droids_carried())
	game.args.erase("make")
	game.args["most"] = "4"
	await a._attended_far()
	print("bad ", d.bad)
