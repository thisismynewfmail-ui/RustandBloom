extends RefCounted
## The running game does what somebody writes into a file, one thing after the other, for as long as they like.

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
		var o = s.new()
		var t := Time.get_ticks_msec()
		await o.run(d, game)
		eye.disable_3d = true
		print("== done in %.1f s" % ((Time.get_ticks_msec() - t) * 0.001))
		_mark(dir + "/done")


static func _mark(f: String) -> void:
	FileAccess.open(f, FileAccess.WRITE).store_string("x")
