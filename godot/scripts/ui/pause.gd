extends Screen
## Everything stands still.


func begin(_o: Dictionary) -> void:
	stops = true


func paint() -> void:
	dim(0.55)
	var v := [["Carry on", "play", close], ["Save", "check", _save], ["Settings", "gear", func(): game.open("settings")], ["Keys", "hand", func(): game.open("settings", {"tab": 4})], ["Leave this world", "door", _leave]]
	var r := Rect2(size.x * 0.5 - 190, size.y * 0.5 - 200, 380, 400)
	var q := sheet(r, "Rust & Bloom", "bloom")
	for i in v.size():
		button("p%d" % i, Rect2(q.position + Vector2(18, 14 + i * 62), Vector2(q.size.x - 36, 50)), v[i][0], v[i][2], {"icon": v[i][1]})


func _save() -> void:
	game.keep()
	close()


func _leave() -> void:
	await game.keep(true)
	game.shut_all()
	game.drop_world()
	game.open("title")
