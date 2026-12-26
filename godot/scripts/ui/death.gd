extends Screen
## The end of somebody, though not of the world.


func begin(_o: Dictionary) -> void:
	stops = false


func paint() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.10, 0.0, 0.01, 0.75 * clampf(age / 2.0, 0.0, 1.0)))
	modulate.a = 1.0
	var a := clampf((age - 0.8) / 1.5, 0.0, 1.0)
	UI.text(self, Vector2(size.x * 0.5, size.y * 0.36), "You are dead", 84, Color(UI.PAPER, a), "title", 1)
	var me: Dictionary = game.hud.me
	var why: String = me.get("cause", "")
	UI.text(self, Vector2(size.x * 0.5, size.y * 0.36 + 44), "%s, of %s. The world has already moved on." % [me.get("name", ""), why if why != "" else "something nobody wrote down"], 20, Color(UI.PALE, a), "text", 1)
	if age < 2.2:
		return
	var c := Vector2(size.x * 0.5 - 170, size.y * 0.52)
	button("child", Rect2(c, Vector2(340, 48)), "Carry on as somebody else", _again, {"icon": "person"})
	button("title", Rect2(c + Vector2(0, 62), Vector2(340, 48)), "Leave", func(): game.shut_all(); game.drop_world(); game.open("title"), {"icon": "door"})


## Death is not a loading screen: someone else in the same world takes up the story.
func _again() -> void:
	var g := game
	var spot: Vector3 = world.player_next()
	g.shut_all()
	g.hud.me = {}
	world.player_at(world.settle(spot))
	g.hud.toast("You are %s now." % world.person(1).get("name", "somebody"), "person")
