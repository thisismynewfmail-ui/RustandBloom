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
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.015, 0.02, a))
		return
	dim(0.55)
	var r := Rect2((size - Vector2(620, 300)) * 0.5, Vector2(620, 300))
	var q := sheet(r, "A bed for the night" if rent else "Rest", "moon", "lamp_ice")
	UI.prompt(self, Rect2(q.position, Vector2(q.size.x, 40)), "It is %s. Sleep for how long?" % game.hud.me.get("time", ""), UI.GLOW, 18)
	slider("h", Rect2(q.position + Vector2(4, 64), Vector2(q.size.x - 134, 34)), hours, 1.0, 14.0, func(v): hours = v, "%d hours" % int(hours), 1.0)
	var wake := fposmod(float(game.hud.me.get("hour", 22.0)) + hours, 24.0)
	UI.text(self, q.position + Vector2(4, 128), "You would get up at %02d:%02d." % [int(wake), int(fposmod(wake, 1.0) * 60.0)], 16, UI.DIM)
	button("go", Rect2(q.position + Vector2(0, 160), Vector2(q.size.x * 0.58, 56)), "Close your eyes", func(): going = 0.0, {"icon": "moon", "size": 18})
	button("no", Rect2(q.position + Vector2(q.size.x * 0.58 + 10, 160), Vector2(q.size.x * 0.42 - 10, 56)), "Get up", close, {"tone": "metal", "size": 18})
