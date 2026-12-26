extends Screen
## The end of somebody, though not of the world.


func begin(_o: Dictionary) -> void:
	stops = false


func paint() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.10, 0.0, 0.015, 0.78 * clampf(age / 2.0, 0.0, 1.0)))
	modulate.a = 1.0
	UI.scan(self, Rect2(Vector2.ZERO, size), clampf(age / 2.0, 0.0, 1.0))
	var a := clampf((age - 0.8) / 1.5, 0.0, 1.0)
	var m := Vector2(size.x * 0.5, size.y * 0.34)
	UI.beacon(self, m - Vector2(0, 116), "skull", 74, Color(UI.RED, a))
	UI.lit(self, m, "YOU ARE DEAD", 58, Color(UI.RED, a), "head", 1)
	# a line that has stopped going up and down
	var pts := PackedVector2Array()
	for i in 101:
		var x := i / 100.0
		var t := x - fposmod(age * 0.35, 1.4) + 0.2
		var y := -46.0 * exp(-pow((t - 0.0) * 60.0, 2.0)) + 26.0 * exp(-pow((t - 0.025) * 60.0, 2.0)) if age < 3.2 else 0.0
		pts.append(m + Vector2((x - 0.5) * 760.0, 44.0 + y))
	draw_polyline(pts, Color(UI.RED, a * 0.9), 2.0, true)
	var me: Dictionary = game.hud.me
	var why: String = me.get("cause", "")
	UI.over(self, m + Vector2(0, 92), "%s, of %s. The world has already moved on." % [me.get("name", ""), why if why != "" else "something nobody wrote down"], 20, Color(Color("ffc2cc"), a), "label", 1)
	if age < 2.2:
		return
	var c := Vector2(size.x * 0.5 - 190, size.y * 0.52)
	button("child", Rect2(c, Vector2(380, 56)), "Carry on as somebody else", _again, {"icon": "person", "size": 18})
	button("title", Rect2(c + Vector2(0, 68), Vector2(380, 56)), "Leave", func(): game.shut_all(); game.drop_world(); game.open("title"), {"icon": "exit", "tone": "red", "size": 18})


## Death is not a loading screen: someone else in the same world takes up the story.
func _again() -> void:
	var g := game
	var spot: Vector3 = world.player_next()
	g.shut_all()
	g.hud.me = {}
	world.player_at(world.settle(spot))
	g.hud.toast("You are %s now." % world.person(1).get("name", "somebody"), "person")
