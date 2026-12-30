func go() -> void:
	for x in w.get_children():
		if x is Node3D and not (x as Node3D).transform.is_finite():
			print("bad: ", x.name, " ", x.visible, " kids ", x.get_child_count(), " ", x.get_children().map(func(k): return [k.get_class(), k.visible, k.mesh.get_surface_count() if k is MeshInstance3D and k.mesh else 0, k.get_aabb() if k is MeshInstance3D else 0]))
			for m in x.get_method_list():
				if m["name"] in ["who", "state", "tells", "whose"]:
					print("   ", m["name"], ": ", x.call(m["name"]))
	var rigs := w.get_children().filter(func(x): return x.get_class() == "NpcRig")
	print(rigs.size(), " rigs, ", rigs.filter(func(x): return x.visible).size(), " to be seen")
	await game.get_tree().process_frame
