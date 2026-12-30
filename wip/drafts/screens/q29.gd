func go() -> void:
	var lot := Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"])
	game.shut_all()
	w.live(false, 1.0)
	for i in 3:
		await game.get_tree().process_frame
	BloomWorld.laps()
	var a: float = w.me().get("t", 0.0)
	var t := Time.get_ticks_msec()
	w.live_on(5.0)
	var ms := Time.get_ticks_msec() - t
	print("five seconds by hand: ", ms, " ms, world went on by ", w.me().get("t", 0.0) - a)
	var v: Array = BloomWorld.laps()
	v.sort_custom(func(a, b): return a[1] > b[1])
	for q in v.slice(0, 16):
		print("  %-40s %8.1f ms together, worst %7.1f, %d times" % q)
	w.live(true, 20.0)
	a = w.me().get("t", 0.0)
	t = Time.get_ticks_msec()
	for i in 10:
		await game.get_tree().process_frame
	print("ten frames, live 20: ", Time.get_ticks_msec() - t, " ms, world went on by ", w.me().get("t", 0.0) - a, " day ", Prefs.v["day"])
	w.live(true, 1.0)
