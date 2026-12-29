func go() -> void:
	var k: Dictionary = w.works_desk(Vector2i(2, 40), "weigh")
	w.player_at(k["stand"] + Vector3(0, 0.06, 0))
	for i in 6:
		game.player.look_at_point(w.player_spot() + Vector3.FORWARD * 0.8 + Vector3(0, 1.25, 0))
		await game.get_tree().process_frame
	print("aimed ", game.player.aimed.get("name"), " ", game.player.aimed.get("verbs"), " busy ", game.busy(), " mouse ", Input.mouse_mode)
	await d._press("use")
	for i in 8:
		await game.get_tree().process_frame
		print(i, " screen ", game.screen.name if game.screen else "none", " age ", game.screen.age if game.screen else 0.0, " hot ", game.screen._hot.size() if game.screen else 0, "; told: ", " / ".join(game.hud.notes.rows.map(func(r): return r["text"])))
