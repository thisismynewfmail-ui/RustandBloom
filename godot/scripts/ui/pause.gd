extends Screen
## Everything stands still.


func begin(_o: Dictionary) -> void:
	stops = true


func paint() -> void:
	dim(0.55)
	var v := [["Carry on", "play", close], ["Save", "disk", _save], ["Settings", "gear", func(): game.open("settings")], ["Keys", "grid", func(): game.open("settings", {"tab": 4})], ["Leave this world", "exit", _leave]]
	var r := Rect2(size.x * 0.5 - 220, size.y * 0.5 - 220, 440, 440)
	var q := sheet(r, "Rust & Bloom", "bloom")
	var me: Dictionary = game.hud.me
	UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 38)), "%s, %s" % [me.get("time", ""), me.get("date", "")])
	for i in v.size():
		button("p%d" % i, Rect2(q.position + Vector2(0, 54 + i * 66), Vector2(q.size.x, 56)), v[i][0], v[i][2], {"icon": v[i][1], "tone": "red" if i == 4 else "green", "size": 19})


func _save() -> void:
	game.keep()
	close()


func _leave() -> void:
	if not await game.put_away():
		return
	game.shut_all()
	game.drop_world()
	game.open("title")
