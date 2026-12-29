func go() -> void:
	var k: Dictionary = w.works_desk(Vector2i(2, 40), "weigh")
	w.player_at(k["stand"] + Vector3(0, 0.06, 0))
	for i in 6:
		game.player.look_at_point(k["stand"] + Vector3.FORWARD * 0.8 + Vector3(0, 1.25, 0))
		await game.get_tree().process_frame
		var a: Dictionary = w.aim(4.6)
		print(i, " own ", w.works_spot(w.player_spot(), true).snapped(Vector3.ONE * 0.01), " cam ", w.works_spot(game.player.cam.global_position, true).snapped(Vector3.ONE * 0.01), " yaw ", snappedf(game.player.yaw, 0.01), " pitch ", snappedf(game.player.pitch, 0.01), ": ", a.get("kind"), " ", a.get("name"), " ", a.get("dist"), " | ", game.player.aimed.get("name"), " busy ", game.busy())
	var me: Dictionary = game.hud.me
	print("alive ", me.get("alive"), " wits ", me.get("wits"), " mode ", game.hud.mode, " third ", game.player.third, " ride ", game.player.ride, " move ", game.player.move.get("held"), " bears ", game.player.bears())
	for q in w.faces(6.0):
		print("  near: ", q)
