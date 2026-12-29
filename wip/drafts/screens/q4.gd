func go() -> void:
	var t := Time.get_ticks_msec()
	for i in 10:
		await game.get_tree().process_frame
	print("ten frames took ", Time.get_ticks_msec() - t, " ms; at ", w.works_spot(w.player_spot(), true), " cast ", w.cast_size(), " left ", w.frame(0.0, game.player.cam.global_position))
	var v: Array = w.laps()
	v.sort_custom(func(a, b): return a[1] > b[1])
	for q in v.slice(0, 12):
		print("  %s: %.1f ms in all, longest %.1f, %s times" % [q[0], q[1], q[2], q[3] if q.size() > 3 else ""])
