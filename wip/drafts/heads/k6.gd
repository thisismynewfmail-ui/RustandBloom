func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	game.args["culture"] = "3"
	print("==== with everybody else")
	await a._attended_by()
	print("==== what it costs")
	await a._attended_cost()
	print("==== far")
	game.args["most"] = "4"
	await a._attended_far()
	print("bad ", d.bad)
