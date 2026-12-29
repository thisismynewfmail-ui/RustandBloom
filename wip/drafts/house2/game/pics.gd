# WHAT is a list of [from, to] in the house's own room; NAME, COLS, HOUR (or -1), SETTLE seconds of life before each
func go() -> void:
	l.OUT = "/tmp/claude-0/s/988394540130/scratchpad/mill/house2/pics/"
	l.size = Vector2i(800, 450)
	if HOUR >= 0.0:
		w.set_time(HOUR, 0.8)
	for q in WHAT:
		var t := Time.get_ticks_msec()
		await l.ready_there(q[0], q[1], 60.0)
		if SETTLE > 0.0:
			await l.goes_on(SETTLE, q[0], q[1])
		await l.shot(q[0], q[1])
		print("%s > %s after %.1f s" % [q[0], q[1], (Time.get_ticks_msec() - t) * 0.001])
	l.save(NAME, COLS)
