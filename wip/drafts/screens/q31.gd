func go() -> void:
	for q in [["recycling centre", 2, 9.5, 20.5], ["reclamation yard", 3, 6.5, 18.5]]:
		var house: Dictionary = w.lot_near(q[0], q[1])
		w.player_at(house["entry"] + Vector3(0, 0.6, 0))
		await d._until(w.player_ready, 60.0)
		for i in 5:
			await game.get_tree().process_frame
		var room := func(p: Vector3) -> Vector3: return p
		print(q[0], " entry ", w.works_spot(house["entry"], true))
		for zi in range(0, 11):
			var z := 3.3 + zi * 0.42
			var o := ""
			var x: float = q[2]
			while x <= q[3]:
				w.player_at(w.works_spot(Vector3(x, 1.03, z), false))
				await game.get_tree().process_frame
				var me: Vector3 = w.works_spot(w.player_spot(), true)
				o += "." if Vector2(me.x - x, me.z - z).length() < 0.06 and absf(me.y - 1.0) < 0.2 else ("^" if me.y > 1.3 else "#")
				x += 0.25
			print("z %.2f  %s" % [z, o])
		for st in ["weigh"]:
			var k: Dictionary = w.works_desk(Vector2i(house["town"], house["lot"]), st)
			print(st, " stand ", w.works_spot(k["stand"], true), " eye ", w.works_spot(k["eye"], true))
