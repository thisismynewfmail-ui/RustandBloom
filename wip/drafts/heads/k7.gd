func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	game.args["culture"] = "3"
	print("==== a day in the black town")
	game.args["hours"] = "17"
	game.args["from"] = "7"
	await a._attended_day()
	print("bad ", d.bad)
