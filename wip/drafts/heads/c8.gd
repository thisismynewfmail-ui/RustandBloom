func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	game.args["culture"] = "2"
	game.args["make"] = "bell,niche,fortune,heap,frame,post"
	d.bad = 0
	await a._attended()
	print("bad ", d.bad)
