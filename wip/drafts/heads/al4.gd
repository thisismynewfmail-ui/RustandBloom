func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	DisplayServer.window_set_size(Vector2i(1280, 720))
	game.get_viewport().disable_3d = true
	for v in [["3", "lamp,fortune"], ["2", "lamp,post"]]:
		game.args["make"] = v[1]
		w.live(false, 1.0)
		await a._by_night(w.heads_about(int(v[0])), "/tmp/claude-0/s/988394540130/scratchpad/mill/heads/album/%s_" % ("metro" if v[0] == "2" else "kuro"))
	print("bad ", d.bad)
