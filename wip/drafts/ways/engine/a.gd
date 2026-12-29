extends SceneTree
func _init() -> void:
	go()
func go() -> void:
	await process_frame
	var how := "loop"
	for a in OS.get_cmdline_user_args(): how = a
	var t := Time.get_ticks_msec()
	var n := 0
	while Time.get_ticks_msec() - t < 40000:
		if how == "loop":
			for k in 5:
				var m = load("res://m.gd").new()
				n += await m.all(self)
		elif how == "keep":
			var m = load("res://m.gd").new()
			for k in 5:
				n += await m.all(self)
			await process_frame
		if n % 1000 == 0: await process_frame
	print("done ", how, " ", n)
	quit()
