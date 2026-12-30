extends SceneTree
# the house by itself, without a picture: which pieces of its walls are there, and which are shown
func _initialize() -> void:
	_go()
func _go() -> void:
	await process_frame
	var w: Node3D = ClassDB.instantiate("BloomWorld")
	w.time_scale = 0.0
	w.budget_ms = 400.0
	get_root().add_child(w)
	var t := Time.get_ticks_msec()
	w.open({"seed": 5, "view": int(OS.get_environment("VIEW")) if OS.has_environment("VIEW") else 2, "wild": 1, "beasts": 1, "mill": OS.get_environment("HOUSE") if OS.has_environment("HOUSE") else "metro"})
	print("open after %d ms" % (Time.get_ticks_msec() - t))
	var o := Vector3(16384, 72, 16384)
	for n in 3:
		var at: Vector3 = o + [Vector3(29.2, 3.0, 20.0), Vector3(9.0, 3.0, 16.5), Vector3(22.0, 3.0, 28.0)][n]
		var calm := 0
		var left := 0
		var t1 := Time.get_ticks_msec()
		while calm < 6 and Time.get_ticks_msec() - t1 < 400000:
			left = w.frame(0.0, at)
			calm = calm + 1 if left == 0 else 0
			await process_frame
		print("from %s: %d left after %d ms" % [at - o, left, Time.get_ticks_msec() - t1])
		for cz in range(510, 516):
			var row := ""
			for cx in range(510, 516):
				var v := ""
				for s in 6:
					v += "#" if w.terrain.shows(Vector3i(cx, s, cz)) else "."
				row += " " + v
			print("   z %d:%s" % [cz, row])
	for y in range(64, 92, 3):
		var row := ""
		for z in range(16412, 16424):
			var b: int = w.terrain.get_block(16416, y, z)
			row += "." if b == 0 else "#"
		print("   the wall at 32, height %d, from 28 on: %s" % [y, row])
	quit()
