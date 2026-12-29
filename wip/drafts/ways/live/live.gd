extends RefCounted
## The running game does what somebody writes into a file, one thing after the other, for as long as they like.

static func run(d: Node, game: Node) -> void:
	var dir: String = game.args["by_file"]
	var eye: Viewport = game.get_viewport()
	eye.disable_3d = true
	print("== ready after %d s" % (Time.get_ticks_msec() / 1000))
	# (for the lead: once a minute, how many of everything there are. It costs nothing)
	var m := Timer.new()
	m.wait_time = 60.0
	m.autostart = true
	m.ignore_time_scale = true
	m.process_mode = Node.PROCESS_MODE_ALWAYS
	m.timeout.connect(_counts.bind(game, dir))
	game.add_child(m)
	_mark(dir + "/ready")
	while true:
		await game.get_tree().create_timer(0.1, true, false, true).timeout
		var f := dir + "/cmd.gd"
		if not FileAccess.file_exists(f):
			continue
		var src := FileAccess.get_file_as_string(f)
		DirAccess.remove_absolute(f)
		if src.strip_edges() == "quit":
			break
		var s := GDScript.new()
		s.source_code = src
		if s.reload() != OK:
			print("== it does not compile")
			_mark(dir + "/done")
			continue
		# (a script that is let go of while one of its own coroutines ends takes the engine down with it: so none of them ever is)
		keep(game, s)
		var o = s.new()
		var t := Time.get_ticks_msec()
		await o.run(d, game)
		eye.disable_3d = true
		print("== done in %.1f s" % ((Time.get_ticks_msec() - t) * 0.001))
		_mark(dir + "/done")


static func keep(game: Node, s: Resource) -> void:
	if not game.has_meta("kept_scripts"):
		game.set_meta("kept_scripts", [])
	game.get_meta("kept_scripts").append(s)


static func _mark(f: String) -> void:
	FileAccess.open(f, FileAccess.WRITE).store_string("x")


static func _counts(game: Node, dir: String) -> void:
	var f := FileAccess.open(dir + "/counts.txt", FileAccess.READ_WRITE if FileAccess.file_exists(dir + "/counts.txt") else FileAccess.WRITE)
	if f == null:
		return
	f.seek_end()
	var by := {}
	var todo: Array[Node] = [game]
	while not todo.is_empty():
		var n: Node = todo.pop_back()
		var c := n.get_class()
		by[c] = by.get(c, 0) + 1
		todo.append_array(n.get_children(true))
	var most: Array = by.keys()
	most.sort_custom(func(a, b): return by[a] > by[b])
	f.store_line("%s  engine %.0f MB  objects %d  resources %d  nodes %d  orphans %d  | %s" % [Time.get_time_string_from_system(), Performance.get_monitor(Performance.MEMORY_STATIC) / 1e6, int(Performance.get_monitor(Performance.OBJECT_COUNT)),
		int(Performance.get_monitor(Performance.OBJECT_RESOURCE_COUNT)), int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)), int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT)),
		", ".join(most.slice(0, 7).map(func(c): return "%s %d" % [c, by[c]]))])
