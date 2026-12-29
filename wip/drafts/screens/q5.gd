func go() -> void:
	for st in ["weigh", "header", "hang"]:
		var k: Dictionary = w.works_desk(Vector2i(2, 40), st)
		w.player_at(k["stand"] + Vector3(0, 0.06, 0))
		for i in 3:
			await game.get_tree().process_frame
		for go in 4:
			var way: Vector3 = [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT][go]
			for i in 4:
				game.player.look_at_point(w.player_spot() + way * 0.8 + Vector3(0, 1.25, 0))
				await game.get_tree().process_frame
			var a: Dictionary = game.player.aimed
			print(st, " ", go, " spot ", w.works_spot(w.player_spot(), true).snapped(Vector3.ONE * 0.01), " eye ", (game.player.cam.global_position - w.player_spot()).snapped(Vector3.ONE * 0.01), " yaw ", snappedf(game.player.yaw, 0.01), " pitch ", snappedf(game.player.pitch, 0.01), ": ", a.get("kind"), " ", a.get("name"), " ", a.get("dist"), " ", a.get("verbs"))
