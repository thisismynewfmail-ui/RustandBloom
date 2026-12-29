extends SceneTree
# a script that is let go of while one of its own coroutines ends: how = fresh (loaded anew each time, held by nobody but its one instance), cached (held here)
func _init() -> void:
	go()
func go() -> void:
	await process_frame
	var how := "fresh"
	for a in OS.get_cmdline_user_args(): how = a
	var keep: GDScript = load("res://m.gd")
	var n := 0
	for k in 3000:
		var s: GDScript = ResourceLoader.load("res://m.gd", "", ResourceLoader.CACHE_MODE_IGNORE) if how == "fresh" else keep
		var m = s.new()
		s = null
		n += await m.all(self)
	print("done ", how, " ", n)
	quit()
