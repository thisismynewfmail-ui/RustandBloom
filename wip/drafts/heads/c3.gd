func go() -> void:
	w.garden(false)
	w.god(true)
	w.live(false, 1.0)
	var s = GDScript.new()
	s.source_code = FileAccess.get_file_as_string("res://scripts/drill_attended.gd")
	s.reload()
	var a = s.new(d)
	a.parts()
	var q: Dictionary
	for o: Dictionary in w.heads_about(2):
		if o["make"] == "till" and o["on"]:
			q = o
			break
	print(q)
	for k in 6:
		await a._still(q["prop"])
		await a._before(q)
		print("face ", await a._on_the_face(q["who"]), " ", game.player.aimed.get("name", ""), " ", game.player.aimed.get("verbs", []), " dist ", game.player.aimed.get("dist", 0.0), " at ", w.player_spot())
		await d._press("use")
		var ok: bool = await d._until(d._shows.bind("meet"), 3.0)
		print("window ", ok, " ", game.screen.name if game.screen else "none", " told ", a._told())
		game.shut_all()
		await a._go(2.0)
