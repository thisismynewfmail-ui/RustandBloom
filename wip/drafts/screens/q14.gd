func go() -> void:
	var n := 0
	for id in range(1, 26000):
		var f: Vector3 = w.feet_of(id)
		if f != Vector3.ZERO:
			n += 1
		if not f.is_finite():
			var p: Dictionary = w.person(id)
			print("  nowhere: ", id, " ", p)
			print("     ", w.droid(id))
	print(n, " in the stage")
