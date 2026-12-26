extends Screen
## Lying down. The world goes on without you.

var hours := 8.0
var going := -1.0
var rent := false
var works := -1


func begin(o: Dictionary) -> void:
	rent = o.has("rent")
	stops = true
	var h: float = game.hud.me.get("hour", 22.0)
	hours = clampf(7.0 - h if h < 7.0 else 31.0 - h, 1.0, 12.0)
	if o.has("taken"):
		works = o["taken"]
		hours = 5.0
		going = 0.0


func _process(dt: float) -> void:
	super(dt)
	if going >= 0.0:
		going += dt
		if going > 1.4 and going - dt <= 1.4:
			if works >= 0:
				var at: Vector3 = world.pen_of(works)
				world.player_at(at)
				world.tagged()
			world.sleep(hours)
		if going > 2.6:
			game.hud.toast("You wake at %s." % world.me().get("time", "") if works < 0 else "You wake on straw, with a number in your ear.", "moon" if works < 0 else "warn")
			close()


func paint() -> void:
	if going >= 0.0:
		var a := clampf(going / 1.2, 0.0, 1.0) * clampf((2.6 - going) / 0.8, 0.0, 1.0)
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.02, 0.01, 0.04, a))
		return
	dim(0.55)
	var r := Rect2((size - Vector2(520, 250)) * 0.5, Vector2(520, 250))
	var q := sheet(r, "A bed for the night" if rent else "Rest", "moon")
	UI.text(self, q.position + Vector2(0, 30), "It is %s. Sleep for how long?" % game.hud.me.get("time", ""), 19)
	slider("h", Rect2(q.position + Vector2(0, 52), Vector2(330, 34)), hours, 1.0, 14.0, func(v): hours = v, "%d hours" % int(hours), 1.0)
	button("go", Rect2(q.position + Vector2(0, 116), Vector2(220, 46)), "Close your eyes", func(): going = 0.0, {"icon": "moon"})
	button("no", Rect2(q.position + Vector2(240, 116), Vector2(160, 46)), "Get up", close)
