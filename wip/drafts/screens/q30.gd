func go() -> void:
	var lot := Vector2i(w.lot_near("recycling centre", 2)["town"], w.lot_near("recycling centre", 2)["lot"])
	for id in range(17140, 17156):
		var p: Dictionary = w.person(id)
		if p.is_empty():
			continue
		var q: Dictionary = w.droid(id)
		print(id, " ", p.get("name"), " | ", q.get("where"), " | ", q.get("berth"), " | ", w.works_spot(w.feet_of(id), true).snapped(Vector3.ONE * 0.1) if w.feet_of(id) != Vector3.ZERO else "not about", " | alive ", p.get("alive"), " status ", p.get("status"))
		var there: Array = Array(w.works_there()).filter(func(x): return int(x["id"]) == id)
		print("     ", there)
