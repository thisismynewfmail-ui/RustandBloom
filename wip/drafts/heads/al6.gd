func go() -> void:
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/heads/godot/scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	d.bad = 0
	game.get_window().size = Vector2i(1280, 720)
	for i in 4:
		await game.get_tree().process_frame
	print("window ", game.get_window().size, ", picture ", game.get_viewport().get_texture().get_size())
	for v in [["2", "lamp"], ["3", "lamp"]]:
		game.args["make"] = v[1]
		w.live(false, 1.0)
		await a._by_night(w.heads_about(int(v[0])), "/tmp/claude-0/s/988394540130/scratchpad/mill/heads/album/big_%s_" % ("metro" if v[0] == "2" else "kuro"))
	print("bad ", d.bad)
