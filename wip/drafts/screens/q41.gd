func go() -> void:
	d._late = 300.0
	var lot := Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"])
	game.shut_all()
	w.creative(true)
	w.player_at(w.works_desk(lot, "header")["stand"] + Vector3(0, 0.06, 0))
	await d._until(w.player_ready, 30.0)
	var r := {}
	for go in 40:
		r = w.works_try_out(lot, "header", "ring")
		if not String(r["word"]).begins_with("It is at something"):
			break
		await d._wait(0.3)
	print("try ", r, " pull ", w.works_pull(lot, "header", "ring", 0.0))
	var who := int(r["id"])
	for i in 3:
		w.live_on(2.0)
		await game.get_tree().process_frame
	var k: Dictionary = w.works_desk(lot, "header")
	print("at work: ", k["state"], " ", k["t"], " of ", k["long"], " in it ", k["within"].map(func(x): return x["name"]) if k.has("within") else "")
	w.tweak(who, "kill", 1.0)
	for i in 40:
		w.live_on(2.0)
		await game.get_tree().process_frame
		k = w.works_desk(lot, "header")
		if i % 4 == 0 or k["state"] != "work":
			print("  +", (i + 1) * 2, " s: ", k["state"], " ", k["option"], " ", snappedf(k["t"], 0.1), " of ", snappedf(k["long"], 0.1), " ", k["words"], " slip ", k.get("slip", {}).get("turn"))
		if k["state"] in ["idle", "waits"]:
			break
	w.creative(false)
