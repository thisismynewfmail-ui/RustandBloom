func go() -> void:
	for id in [17148, 17146, 17154, 15951, 17003]:
		var p: Dictionary = w.person(id)
		print(id, " ", p.get("name"), " feet ", w.feet_of(id), " ", p.get("doing"), " ", p.get("follows"), " alive ", p.get("alive"))
	print("faces: ", w.faces(12.0).size(), " ", w.faces(400.0).size())
	for q in w.faces(400.0):
		var f: Vector3 = w.feet_of(q["id"])
		if not f.is_finite():
			print("  nowhere: ", q, f)
