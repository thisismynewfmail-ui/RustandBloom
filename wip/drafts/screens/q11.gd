func go() -> void:
	var me: Dictionary = game.hud.me
	print(me.keys())
	print(me.get("date"), " | ", me.get("day"), " | ", me.get("when"), " | ", me.get("hour"))
	var t := Time.get_ticks_msec()
	w.sleep(6.0)
	print("six hours took ", Time.get_ticks_msec() - t, " ms; ", game.hud.me["time"])
