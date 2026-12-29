func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	for i in w.droids_carried():
		w.show_over(PackedInt64Array([i]))
	game.args["culture"] = "2"
	game.args["hours"] = "14"
	game.args["from"] = "8"
	d.bad = 0
	await a._attended_day()
	print("bad ", d.bad)
