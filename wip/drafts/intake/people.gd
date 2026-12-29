extends RefCounted
# somebody before each of the five, with what they have with them, now (`what=porter:one,magpie:eye`)
func go(_game: Node, w: BloomWorld, a: Dictionary, what: String) -> void:
	var l := {}
	for n in ["recycling centre", "reclamation yard"]:
		if l.is_empty():
			l = w.lot_near(n, int(a.get("of", a.get("culture", "-1"))))
	var lot := Vector2i(l["town"], l["lot"])
	for q in what.split(",", false):
		var r: Dictionary = w.works_try_out(lot, q.get_slice(":", 0), q.get_slice(":", 1))
		print("%s: %s" % [q, r])
