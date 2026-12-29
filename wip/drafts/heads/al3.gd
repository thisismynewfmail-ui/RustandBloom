func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	game.args["out"] = "/tmp/claude-0/s/988394540130/scratchpad/mill/heads/album"
	d.bad = 0
	for v in [["3", "lamp,signal,bell,fortune,rack,heap"], ["2", "frame,terminal,post,till,niche"]]:
		game.args["culture"] = v[0]
		game.args["make"] = v[1]
		var t := Time.get_ticks_msec()
		await a._attended_album()
		print("people %s took %.0f s" % [v[0], (Time.get_ticks_msec() - t) * 0.001])
	print("bad ", d.bad)
