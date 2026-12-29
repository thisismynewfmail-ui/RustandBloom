func go() -> void:
	var some := false
	for x in w.get_children():
		if x is Node3D and not (x as Node3D).transform.is_finite():
			print("bad: ", x.name, " index ", x.get_index(), " of ", w.get_child_count())
			if not some:
				some = true
				var v := []
				for m in x.get_method_list():
					if int(m["id"]) == 0 or true:
						v.append(m["name"])
				print(v.slice(-60))
	for m in w.get_method_list():
		if "rig" in m["name"] or "doll" in m["name"] or "people" in m["name"] or "tells" in m["name"]:
			print("  ", m["name"])
