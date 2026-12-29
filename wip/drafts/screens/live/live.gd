extends RefCounted
## The running game does what somebody writes into a file, one thing after the other, for as long as they like. (`stop` in the same folder: whatever it is at is left off.)

static func run(d: Node, game: Node) -> void:
	var dir: String = game.args["by_file"]
	var eye: Viewport = game.get_viewport()
	eye.disable_3d = true
	print("== ready after %d s" % (Time.get_ticks_msec() / 1000))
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
		if not game.has_meta("kept_scripts"):
			game.set_meta("kept_scripts", [])
		game.get_meta("kept_scripts").append(s)
		var o = s.new()
		var t := Time.get_ticks_msec()
		var over := [false]
		DirAccess.remove_absolute(dir + "/stop")
		_does(o, d, game, over)
		while not over[0]:
			await game.get_tree().process_frame
			if FileAccess.file_exists(dir + "/stop"):
				DirAccess.remove_absolute(dir + "/stop")
				print("== left off")
				break
		o = null
		eye.disable_3d = true
		print("== done in %.1f s" % ((Time.get_ticks_msec() - t) * 0.001))
		_mark(dir + "/done")


static func _does(o, d: Node, game: Node, over: Array) -> void:
	await o.run(d, game)
	over[0] = true


static func _mark(f: String) -> void:
	FileAccess.open(f, FileAccess.WRITE).store_string("x")
