func see(st: String) -> String:
	var k: Dictionary = w.works_desk(Vector2i(2, 40), st)
	w.player_at(k["stand"] + Vector3(0, 0.06, 0))
	for i in 5:
		await game.get_tree().process_frame
	var out := ""
	for n in 4:
		var way: Vector3 = [Vector3.FORWARD, Vector3.RIGHT, Vector3.BACK, Vector3.LEFT][n]
		for i in 3:
			game.player.look_at_point(k["stand"] + way * 0.8 + Vector3(0, 1.25, 0))
			await game.get_tree().process_frame
		var a: Dictionary = w.aim(4.6)
		out += " %s %.1f;" % [a.get("name", "-"), a.get("dist", 0.0)]
	return out
func go() -> void:
	for st in ["weigh", "header", "hang", "tally", "pull", "weigh"]:
		print(st, ": ", await see(st))
