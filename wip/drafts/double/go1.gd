func go() -> void:
	var s := GDScript.new()
	s.source_code = FileAccess.get_file_as_string("/tmp/claude-0/s/988394540130/scratchpad/copy/copyist/godot/scripts/drill_double.gd")
	if s.reload() != OK:
		print("it does not read")
		return
	preload("res://scripts/live.gd").keep(game, s)
	var x = s.new(d)
	game.set_meta("film", x)
	game.args["into"] = "/tmp/claude-0/s/988394540130/scratchpad/double/film2"
	game.args["each"] = "4"
	game.args["fast"] = "8"
	game.get_window().size = Vector2i(960, 540)
	if not await x._to_the_works():
		return
	w.tweak(1, "coins", 200000.0)
	var t := Time.get_ticks_msec()
	var pics: Array = await x._pictures("true", "nandroid")
	print("== %d pictures in %.0f s" % [pics.size(), (Time.get_ticks_msec() - t) * 0.001])
	if not pics.is_empty():
		preload("res://scripts/studio_works.gd").sheet_of(pics, 1, 4).save_png("/tmp/claude-0/s/988394540130/scratchpad/double/film2_true.png")
