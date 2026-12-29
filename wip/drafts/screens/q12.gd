func go() -> void:
	print("time ", game.hud.me["time"], " me ", w.player_spot(), " cam ", game.player.cam.global_transform)
	var n := 0
	for q in w.faces(80.0):
		var f: Vector3 = w.feet_of(q["id"])
		if not f.is_finite():
			print("  nowhere: ", q, f)
		n += 1
	print(n, " faces")
	var todo: Array = [game.get_tree().root]
	var bad := 0
	var all := 0
	while not todo.is_empty():
		var x: Node = todo.pop_back()
		todo.append_array(x.get_children())
		if x is Node3D:
			all += 1
			if not (x as Node3D).global_transform.is_finite():
				bad += 1
				if bad < 12:
					print("  bad node: ", x.get_path(), " ", x.get_class(), " ", (x as Node3D).transform)
	print(all, " nodes, ", bad, " bad")
