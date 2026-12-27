extends Screen
## The road from one town to another, for whoever does not want to walk all of it. The picture
## goes dark, the hours go by, and it comes back once there is ground to stand on at the other
## end. Then the world is written down.

var place := -1
var how := {}  # what the world says it takes
var said := {}
var _step := 0  # 0 going dark, 1 on the way, 2 arrived
var _t := 0.0


func begin(o: Dictionary) -> void:
	stops = true
	place = int(o["place"])
	how = world.trip(place)


## There is no getting off half way: whoever did would stand on ground that is not there yet, in a
## world nobody has written down.
func key(_e: InputEventKey) -> bool:
	return true


func _process(dt: float) -> void:
	super(dt)
	_t += dt
	if _step == 0 and _t > 0.9:
		said = world.travel(place)
		if said.has("say") or said.is_empty():
			game.hud.toast(said.get("say", "Not now."), "warn")
			close()
			return
		_step = 1
		_t = 0.0
		world.budget_ms = 30.0
	elif _step == 1 and (_t > 1.4 and world.player_ready() or _t > 40.0):
		# there is ground there now; a street to stand in, and not somebody's roof
		world.player_at(world.settle(said["at"]))
		world.budget_ms = 3.0
		_step = 2
		_t = 0.0
		game.hud.toast("You reach %s%s." % [said["name"], " after %s on the road" % _long(said["hours"]) if said["hours"] > 0.0 else ""], "news", "atlas")
		game.keep()
	elif _step == 2 and _t > 0.8:
		close()


## Hours as people say them.
static func _long(h: float) -> String:
	if h < 0.75:
		return "half an hour"
	if h < 1.5:
		return "an hour"
	return "%d hours" % roundi(h)


func paint() -> void:
	modulate.a = 1.0
	var a := clampf(_t / 0.8, 0.0, 1.0) if _step == 0 else (1.0 if _step == 1 else 1.0 - clampf(_t / 0.8, 0.0, 1.0))
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.012, 0.014, a))
	if how.has("say") or how.is_empty():
		return
	# a plate like those at a crossroads: where to, how far, how long, and with whom
	var r := UI.snap(Rect2(size * 0.5 - Vector2(350, 128), Vector2(700, 236)))
	UI.plate(self, "panel", r, 0.0, Color(1, 1, 1, a))
	UI.flare(self, Rect2(r.position.x + 40, r.position.y - 3.0, r.size.x - 80, 6.0), a * (0.86 + 0.14 * sin(age * 2.1)))
	var c := UI.snap(Rect2(r.position + Vector2(12, 14), Vector2(116, 116)))
	draw_rect(c, Color(0, 0, 0, a))
	UI.frame(self, c, Color(Color("0a4a3a"), a), 1.0)
	UI.emblem(self, c.get_center(), "atlas", 82.0, a)
	var g := UI.snap(Rect2(r.position + Vector2(136, 14), Vector2(r.size.x - 148, 116)))
	draw_rect(g, Color(0, 0, 0, a))
	UI.scan(self, g, 0.5 * a)
	UI.text(self, g.position + Vector2(18, 27), "ON THE ROAD TO", 14, Color(UI.DIM, a), "label")
	var name: String = how.get("name", "")
	var px := 27
	while px > 15 and UI.width(name.to_upper(), px, "head") > g.size.x - 36.0:
		px -= 1
	UI.lit(self, g.position + Vector2(18, 61), name.to_upper(), px, Color(UI.GLOW, a), "head", 0, g.size.x - 36.0)
	var with: int = how.get("with", 0)
	var x := g.position.x + 18.0
	var facts := [["pin", "%.1f km" % (how.get("metres", 0.0) / 1000.0)]]
	if how.get("hours", 0.0) > 0.0:
		facts.append(["hourglass", _long(how["hours"])])
	if with > 0:
		facts.append(["company", "with %s" % ("one other" if with == 1 else "%d others" % with)])
	for f: Array in facts:
		UI.emblem(self, Vector2(x + 9, g.position.y + 92), f[0], 19.0, a)
		UI.text(self, Vector2(x + 25, g.position.y + 97.5), f[1], 15, Color(UI.TEXT, a), "label")
		x += UI.width(f[1], 15, "label") + 48.0
	# so many steps, from one end of it to the other
	var w := UI.snap(Rect2(r.position + Vector2(12, 142), Vector2(r.size.x - 24, 80)))
	draw_rect(w, Color(0, 0, 0, a))
	UI.scan(self, w, 0.5 * a)
	UI.emblem(self, Vector2(w.position.x + 32, w.get_center().y), "town", 32.0, a)
	UI.emblem(self, Vector2(w.end.x - 32, w.get_center().y), "town", 32.0, a * (1.0 if _step == 2 else 0.45))
	const STEPS := 42
	for i in STEPS:
		var on := _step == 2 or fposmod(age * 11.0, STEPS + 8.0) > i
		var p := Vector2(w.position.x + 66.0 + (w.size.x - 132.0) * (i + 0.5) / STEPS - 4.0, w.get_center().y - 2.0 + (7.0 if i % 2 == 0 else -7.0))
		if on:
			UI.aura(self, Rect2(p - Vector2(5, 7), Vector2(18, 18)), Color(UI.AMBER, 0.5 * a))
		draw_rect(Rect2(p, Vector2(8, 4)), Color(UI.AMBER if on else UI.EMBER.darkened(0.45), a))
