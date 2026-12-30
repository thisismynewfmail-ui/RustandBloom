extends SceneTree
# how: ignore_kept (CACHE_MODE_IGNORE, and every one of them kept), new_kept (GDScript.new() with the source, kept), new_lost (the same, and let go of)
var kept := []
func _init() -> void:
	go()
func go() -> void:
	await process_frame
	var how := "new_kept"
	for a in OS.get_cmdline_user_args(): how = a
	var n := 0
	var src := FileAccess.get_file_as_string("res://m.gd")
	for k in 1500:
		var s: GDScript
		if how == "ignore_kept":
			s = ResourceLoader.load("res://m.gd", "", ResourceLoader.CACHE_MODE_IGNORE)
		else:
			s = GDScript.new()
			s.source_code = src
			s.reload()
		if how != "new_lost": kept.append(s)
		if k == 1 and kept.size() > 1: print("the same one twice: ", kept[0] == kept[1])
		var m = s.new()
		s = null
		n += await m.all(self)
	print("done ", how, " ", n)
	quit()
