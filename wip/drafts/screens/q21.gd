func go() -> void:
	BloomWorld.laps()
	var t := Time.get_ticks_msec()
	for i in 10:
		await game.get_tree().process_frame
	var ms := Time.get_ticks_msec() - t
	var v: Array = BloomWorld.laps()
	v.sort_custom(func(a, b): return a[1] > b[1])
	print("ten frames: ", ms, " ms")
	for q in v.slice(0, 24):
		print("  %-34s %8.1f ms together, worst %7.1f, %d times" % q)
