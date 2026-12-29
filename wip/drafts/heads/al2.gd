func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	game.args["out"] = "/tmp/claude-0/s/988394540130/scratchpad/mill/heads/album"
	game.args["night"] = "1"
	d.bad = 0
	for c in ["3", "2"]:
		game.args["culture"] = c
		var t := Time.get_ticks_msec()
		await a._attended_album()
		print("people %s took %.0f s" % [c, (Time.get_ticks_msec() - t) * 0.001])
	print("bad ", d.bad)
