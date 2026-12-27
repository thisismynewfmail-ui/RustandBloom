extends Screen
## The end of somebody, though not of the world.


func begin(_o: Dictionary) -> void:
	stops = false


func paint() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.10, 0.0, 0.015, 0.78 * clampf(age / 2.0, 0.0, 1.0)))
	modulate.a = 1.0
	UI.scan(self, Rect2(Vector2.ZERO, size), clampf(age / 2.0, 0.0, 1.0))
	var r := middle(820, 428)
	var m := r.get_center()
	# the tube comes on: a line first, and then it opens
	if age < 1.0:
		var w := r.size.x * clampf((age - 0.4) / 0.4, 0.0, 1.0)
		var h := maxf(r.size.y * clampf((age - 0.8) / 0.2, 0.0, 1.0), 2.0)
		if w > 0.0:
			draw_rect(Rect2(m - Vector2(w, h) * 0.5, Vector2(w, h)), Color("12000a"))
			UI.frame(self, Rect2(m - Vector2(w, h) * 0.5, Vector2(w, h)), UI.RED, 2.0)
		return
	var q := pane("sheet", r, "The end", "bounty", Callable(), "", "lamp_red")
	var a := clampf((age - 1.0) / 0.9, 0.0, 1.0)
	m = q.get_center()
	UI.lit(self, Vector2(m.x, q.position.y + 58), "YOU ARE DEAD", 50, Color(UI.RED, a), "head", 1, q.size.x)
	_line(Rect2(q.position.x, q.position.y + 82, q.size.x, 138), a)
	var me: Dictionary = game.hud.me
	var why: String = me.get("cause", "")
	var c := Rect2(q.position.x, q.position.y + 232, q.size.x, 62)
	UI.plate(self, "card_red", c, 0.0, Color(1, 1, 1, a))
	UI.emblem(self, c.position + Vector2(33, 31), "heartbreak", 30.0, a)
	UI.text(self, c.position + Vector2(62, 27), "%s, of %s." % [me.get("name", "Nobody"), why if why != "" else "something nobody wrote down"], 17, Color(Color("ffd0d8"), a), "label", 0, c.size.x - 76)
	UI.text(self, c.position + Vector2(62, 48), "The world has already moved on.", 15, Color(Color("e08a9a"), a))
	if age < 2.2:
		return
	var w := (q.size.x - 10.0) * 0.5
	button("child", Rect2(q.position.x, q.end.y - 60, w, 54), "Carry on as somebody else", _again, {"emblem": "newcomer", "size": 18})
	button("title", Rect2(q.end.x - w, q.end.y - 60, w, 54), "Leave", func(): game.shut_all(); game.drop_world(); game.open("title"), {"emblem": "leave", "tone": "red", "size": 18})


## A line on a screen, that has stopped going up and down.
func _line(r: Rect2, a: float) -> void:
	r = UI.snap(r)
	UI.inset(self, r)
	for i in range(1, 24):
		UI.hair(self, Rect2(r.position.x + i * r.size.x / 24.0, r.position.y, 1, r.size.y), Color(UI.RED, 0.10 * a))
	for i in range(1, 6):
		UI.hair(self, Rect2(r.position.x, r.position.y + i * r.size.y / 6.0, r.size.x, 1), Color(UI.RED, 0.10 * a))
	var pts := PackedVector2Array()
	var at := fposmod(age * 0.35, 1.4) - 0.2
	for i in 161:
		var x := i / 160.0
		var t := x - at
		var y := -52.0 * exp(-pow(t * 60.0, 2.0)) + 30.0 * exp(-pow((t - 0.025) * 60.0, 2.0)) if age < 3.6 else 0.0
		pts.append(Vector2(r.position.x + x * r.size.x, r.get_center().y + 8.0 + y))
	draw_polyline(pts, Color(UI.RED, a * 0.20), 8.0, true)
	draw_polyline(pts, Color(UI.RED, a * 0.95), 2.0, true)
	if at > 0.0 and at < 1.0:
		UI.ramp(self, Rect2(r.position.x + maxf(at - 0.12, 0.0) * r.size.x, r.position.y, minf(at, 0.12) * r.size.x, r.size.y), Color(UI.RED, 0.0), Color(UI.RED, 0.14 * a), true)
	UI.text(self, r.position + Vector2(10, 20), "PULSE", 13, Color(UI.RED, a * 0.8), "label")
	UI.text(self, Vector2(r.end.x - 10, r.position.y + 20), "NONE", 13, Color(UI.RED, a), "label", 2)
	UI.scan(self, r, a)


## Death is not a loading screen: someone else in the same world takes up the story.
func _again() -> void:
	var g := game
	var spot: Vector3 = world.player_next()
	g.shut_all()
	g.hud.me = {}
	world.player_at(world.settle(spot))
	g.hud.toast("You are %s now." % world.person(1).get("name", "somebody"), "word", "suit")
