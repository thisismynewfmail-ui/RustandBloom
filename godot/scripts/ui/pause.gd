extends Screen
## Everything stands still.

const SEASONS := ["spring", "summer", "autumn", "winter"]


func begin(_o: Dictionary) -> void:
	stops = true


func paint() -> void:
	dim(0.55)
	# what it says, its picture, whether that is a painted one, and what it does
	var v := [["Resume", "play", false, close], ["Save game", "doc", true, _save], ["Settings", "cog", true, func(): game.open("settings")], ["Keys", "sort", true, func(): game.open("settings", {"tab": 4})], ["Leave this world", "leave", true, _leave]]
	var r := middle(440, 118.0 + v.size() * 58.0)
	var q := sheet(r, "Rust & Bloom", "spring")
	# where one has stopped
	var me: Dictionary = game.hud.me
	var c := Rect2(q.position, Vector2(q.size.x, 58))
	UI.plate(self, "cell", c)
	UI.emblem(self, c.position + Vector2(27, 29), SEASONS[int(floor(float(me.get("season", 0.0)) + 0.5)) % 4], 32.0)
	UI.lit(self, c.position + Vector2(52, 27), me.get("time", ""), 19, UI.GLOW, "head")
	UI.text(self, c.position + Vector2(52, 46), me.get("date", ""), 13, Color("7cc9b0"), "text", 0, 190)
	UI.text(self, Vector2(c.end.x - 12, c.position.y + 26), me.get("town", ""), 15, UI.TEXT, "label", 2, 190)
	UI.text(self, Vector2(c.end.x - 12, c.position.y + 46), me.get("name", ""), 13, Color("5fa892"), "text", 2, 100)
	for i in v.size():
		button("p%d" % i, Rect2(q.position + Vector2(0, 70 + i * 58), Vector2(q.size.x, 50)), v[i][0], v[i][3], {"emblem" if v[i][2] else "icon": v[i][1], "tone": "red" if i == 4 else "green", "left": true, "size": 18})


## Put the world away, and go on: it is written down while one walks off.
func _save() -> void:
	close()
	game.keep()


func _leave() -> void:
	if not await game.put_away():
		return
	game.shut_all()
	game.drop_world()
	game.open("title")
