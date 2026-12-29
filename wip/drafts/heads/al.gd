func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/mill/heads/drill_new.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	game.args["out"] = "/tmp/claude-0/s/988394540130/scratchpad/mill/heads/album"
	d.bad = 0
	for c in ["2", "3"]:
		game.args["culture"] = c
		await a._attended_album()
	print("bad ", d.bad)
