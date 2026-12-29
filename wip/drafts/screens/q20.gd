func go() -> void:
	var t := Time.get_ticks_msec()
	for i in 20:
		await game.get_tree().process_frame
	print("twenty frames: ", Time.get_ticks_msec() - t, " ms; me ", w.works_spot(w.player_spot(), true), " looking at ", game.player.aimed.get("name"), " screen ", game.screen, " ready ", w.player_ready(), " time ", game.hud.me.get("time"))
	var k: Dictionary = w.works_desk(Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"]), "weigh")
	print(k.get("stand"), " ", k.get("eye"), " ", w.works_spot(k["stand"], true), " ", w.works_spot(k["eye"], true))
	print(Performance.get_monitor(Performance.TIME_PROCESS), " ", Performance.get_monitor(Performance.TIME_PHYSICS_PROCESS))
