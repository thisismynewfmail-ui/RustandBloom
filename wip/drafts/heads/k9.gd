func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	print("==== somebody else goes up to those")
	game.args["culture"] = "3"
	game.args["make"] = "till,terminal,frame,rack,heap"
	await a._attended_by()
	print("==== the others, with nobody in one's hands")
	game.args.erase("make")
	game.args["most"] = "5"
	await a._attended_far()
	print("bad ", d.bad)
