extends Control
## Under the skin (F7). Once for how the machine runs; twice to open the head of
## whoever is nearest the crosshair: their senses, their nerves, their plans; three times
## to take the lid off the place itself: what its council wants, what is going up and which
## block each builder has in mind, whom they are doing it with, and who is out exploring.

const HI := UI.GLOW
const LO := Color("03251c")
const NO := UI.RED  # what holds back, what is late, what hurts

var game: Node
var world: BloomWorld
var full := false
var town := false
var id := 0
var pin := 0

var _v := {}
var _d := {}
var _c := {}
var _hands := []
var _sites := []
var _scent := []
var _away := []
var _held: Array[Rect2] = []
var _slow := 0.0
var _w := {}  # everything about the nearest thing on wheels
var _t := 0.0
var _senses := PackedStringArray()
var _goals := PackedStringArray()
var _space := MeshInstance3D.new()
var _im := ImmediateMesh.new()
var _mat := StandardMaterial3D.new()
var _trace := []


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func _ready() -> void:
	_senses = BloomWorld.sense_names()
	_goals = BloomWorld.goal_names()
	_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_mat.vertex_color_use_as_albedo = true
	_mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	_mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	_mat.no_depth_test = false
	_space.mesh = _im
	_space.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	world.add_child(_space)


## One layer further in. False if there are no more.
func deeper() -> bool:
	if town:
		return false
	town = full
	full = not full
	return true


func _exit_tree() -> void:
	if is_instance_valid(_space):
		_space.queue_free()


func _process(dt: float) -> void:
	_t -= dt
	if _t <= 0.0:
		_t = 0.1
		var v: Dictionary = world.vitals()
		if not v.is_empty():
			_v = v
			_trace.append(v["ms"])
			if _trace.size() > 120:
				_trace.pop_front()
		_w = world.all_about(game.player.cam.global_position + game.player.look_dir() * 3.0)
		if full:
			var n: int = pin
			if game.screen and game.screen.get("chosen"):
				n = game.screen.chosen
			elif game.player.aimed.get("kind", "") == "person":
				n = game.player.aimed["id"]
			if n == 0:
				n = world.who_ahead(26.0)
			if n > 0:
				id = n
			elif id == 0:
				id = world.who_near(0)
			var d: Dictionary = world.inner(id)
			if not d.is_empty():
				_d = d
		if town:
			_hands = world.build_claims()
			_sites = world.building_sites()
			_scent = world.build_scent()
			_slow -= 0.1
			if _slow <= 0.0:
				_slow = 1.0
				var c: Dictionary = world.council()
				if not c.is_empty():
					_c = c
				_away = world.treks(0.0)
	_draw_space()
	queue_redraw()


func _say(p: Vector2, s: String, px := 15, col := UI.TEXT, align := 0, wide := -1.0) -> void:
	UI.text(self, p, s, px, col, "text", align, wide)


## A sheet of dark glass held up over the world, and what it is about. Returns the room under
## its heading.
func _pane(r: Rect2, title: String, icon: String, note := "") -> Rect2:
	draw_rect(r.grow(2.0), Color("17181e"))
	UI.frame(self, r.grow(2.0), UI.IRON, 1.5)
	draw_rect(r, Color(0.0, 0.035, 0.028, 0.90))
	UI.scan(self, r)
	var h := Rect2(r.position, Vector2(r.size.x, 26))
	UI.card(self, h)
	UI.icon(self, h.position + Vector2(15, 13), icon, 15)
	UI.lit(self, h.position + Vector2(29, 18), title.to_upper(), 14, UI.GLOW, "label", 0, r.size.x - 40)
	if note != "":
		_say(Vector2(h.end.x - 9, h.position.y + 18), note, 13, UI.TEXT, 2)
	return Rect2(r.position + Vector2(12, 32), r.size - Vector2(24, 40))


func _draw() -> void:
	UI.tune(self)
	var fps := Engine.get_frames_per_second()
	var q := _pane(Rect2(14, 56, 336, 268), "The machine", "chip", "F7")
	var seen := RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)
	var tris := RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000
	var y := q.position.y
	for l in [
		["Frames a second", "%d" % fps, "%.1f ms" % (1000.0 / maxf(fps, 1.0)), fps < 30],
		["Life, of every 50 ms", "%.2f" % _v.get("ms", 0.0), "ms", _v.get("ms", 0.0) > 30.0],
		["Bodies here, souls in all", "%d" % _v.get("bodies", 0), "%d" % _v.get("souls", 0), false],
		["Beasts, machines", "%d" % _v.get("beasts", 0), "%d" % _v.get("machines", 0), false],
		["Ways found, lost", "%d" % _v.get("found", 0), "%d" % _v.get("lost", 0), false],
		["Columns, on their way", "%d" % _v.get("columns", 0), "%d" % _v.get("waiting", 0), false],
		["Draws, triangles", "%d" % seen, "%dk" % tris, false],
		["Sites, ropes, things", "%d" % _v.get("sites", 0), "%d, %d" % [_v.get("ropes", 0), _v.get("things", 0)], false],
	]:
		_say(Vector2(q.position.x, y + 13), l[0])
		UI.text(self, Vector2(q.end.x - 92, y + 13), l[1], 14, NO if l[3] else HI, "label", 2)
		UI.text(self, Vector2(q.end.x, y + 13), l[2], 14, UI.DIM, "label", 2)
		y += 20.5
	# the pulse of the simulation
	var g := Rect2(q.position.x, y + 4, q.size.x, 50)
	draw_rect(g, Color("001a13"))
	for i in 13:
		UI.hair(self, Rect2(g.position.x + i * g.size.x / 12.0, g.position.y, 1, g.size.y), Color(HI, 0.09))
	for i in 3:
		UI.hair(self, Rect2(g.position.x, g.position.y + i * g.size.y * 0.5, g.size.x, 1), Color(HI, 0.09))
	if _trace.size() > 1:
		var pts := PackedVector2Array()
		for i in _trace.size():
			pts.append(Vector2(g.position.x + i * g.size.x / 119.0, g.end.y - 2.0 - clampf(_trace[i] / 20.0, 0.0, 1.0) * (g.size.y - 4.0)))
		draw_polyline(pts, Color(HI, 0.16), 6.0, true)
		draw_polyline(pts, HI, 1.5, true)
	_say(g.position + Vector2(5, 13), "%d MB" % int(Performance.get_monitor(Performance.MEMORY_STATIC) / 1048576.0), 12, UI.DIM)
	if town and not _c.is_empty():
		_held = [Rect2(size.x - 654, 56, 640, minf(size.y - 300, 520)), Rect2(14, 336, 520, minf(size.y - 520, 560)), Rect2(362, 56, minf(size.x - 1036, 420), 268), Rect2(14, 56, 340, 268), Rect2(0, size.y - 190, size.x, 190), Rect2(size.x * 0.5 - 240, 0, 480, 50)]
		_council(_held[0])
		_place(_held[1])
		_abroad(_held[2])
		_labels()
		return
	if not full:
		_chores(Rect2(362, 56, 330, 44 + 18 * _v.get("chores", []).size()))
		if not _w.is_empty():
			_cart(Rect2(size.x - 414, 56, 400, 44 + 19 * _w["lines"].size()))
	var own: Array = world.true_minds()
	var m: Dictionary = world.mind_state() if Prefs.v["llm_on"] or Prefs.v["llm_all"] or own.any(func(v): return v["on"]) else {}
	if not m.is_empty() and not full:
		var more := 17 * mini(own.size(), 6) + (8 if own.size() > 0 else 0)
		_model(m, Rect2(14, 336, 678, 62 + more + 38 * mini(m["log"].size(), 7)), own)
		var from: float = 56.0 if _w.is_empty() else 112.0 + 19.0 * _w["lines"].size()
		var much := 0
		for v in m.get("asked", []):
			much += 72 + 14 * mini((v["ways"] as Array).size(), 5)
		_advice(m, Rect2(size.x - 474, from, 460, clampf(64.0 + 17.0 * (m["open"] as PackedStringArray).size() + much, 74.0, maxf(size.y - from - 210.0, 74.0))))
	if full and not _d.is_empty():
		_mind(Rect2(size.x - 654, 56, 640, minf(size.y - 260, 640)))
		_plans(Rect2(14, 336, 376, minf(size.y - 556, 480)))


## What each step of the simulation goes on: now, and the worst lately.
func _chores(r: Rect2) -> void:
	var q := _pane(r, "Where the time goes", "clock", "ms now, at worst")
	var y := q.position.y + 12
	for c in _v.get("chores", []):
		var late: bool = c["worst"] > 12.0
		_say(Vector2(q.position.x, y), c["name"], 14, UI.TEXT, 0, 120)
		var k := clampf(log(1.0 + c["worst"] * 4.0) / log(80.0), 0.0, 1.0)
		draw_rect(Rect2(q.position.x + 128, y - 9, 80, 8), Color(0, 0, 0, 0.6))
		draw_rect(Rect2(q.position.x + 128, y - 9, 80 * k, 8), UI.AMBER if late else UI.CARD_HIGH.lightened(0.12))
		UI.text(self, Vector2(q.end.x - 44, y), "%.2f" % c["now"], 13, HI, "label", 2)
		UI.text(self, Vector2(q.end.x, y), "%.1f" % c["worst"], 13, UI.AMBER if late else UI.DIM, "label", 2)
		y += 18


## The nearest thing on wheels: whose, who has it, where to, and what is stopping them.
func _cart(r: Rect2) -> void:
	var q := _pane(r, _w["head"], "cart", str(_w["id"]))
	var y := q.position.y + 12
	for l in _w["lines"]:
		_say(Vector2(q.position.x, y), l[0], 14, UI.TEXT, 0, 116)
		UI.text(self, Vector2(q.position.x + 122, y), l[1], 14, UI.AMBER if l[0] == "held up by" and l[1] != "nothing" else HI, "label", 0, q.size.x - 122)
		y += 19


## What the language model has been asked, and what it said.
func _model(m: Dictionary, r: Rect2, own: Array) -> void:
	var how := "answering" if m["up"] else "silent, trying again in %ds" % int(m["quiet"])
	var q := _pane(r, "Language model: %s" % how, "terminal")
	_say(q.position + Vector2(0, 13), "%d thinking, %d waiting; %dk words in, %dk out" % [m["busy"], m["queued"], m["in"] / 1300, m["out"] / 1300], 15, UI.TEXT if m["up"] else UI.AMBER)
	var y := q.position.y + 34
	# (whoever has it for a mind, and what they are about in there)
	for o: Dictionary in own.slice(0, 6):
		_say(Vector2(q.position.x, y), o["name"], 14, HI if o["on"] else UI.DIM, 0, 190)
		_say(Vector2(q.position.x + 200, y), ("%s, %.0f s" % [MindCard.doing(o["asks"]), o["waits"]] if o["asks"] != "" else o["status"]) if o["on"] else "by their own wits", 13, UI.TEXT if o["on"] else UI.DIM, 0, q.size.x - 330)
		_say(Vector2(q.end.x, y), "%d memories, %dk" % [o["memories"], int(o["tokens"]) / 1000], 12, UI.DIM, 2)
		y += 17
	if own.size() > 0:
		y += 8
	for l in m["log"].slice(0, 7):
		UI.text(self, Vector2(q.position.x, y), "> %s (%.1fs)" % [l["what"], l["secs"]], 14, UI.AMBER, "mono", 0, q.size.x)
		UI.text(self, Vector2(q.position.x + 14, y + 17), String(l["came"]).replace("\n", " "), 14, UI.TEXT, "mono", 0, q.size.x - 14)
		y += 38


## What somebody was asked before it was done: what they said to it, and how far that moved each side of the scale.
func _advice(m: Dictionary, r: Rect2) -> void:
	var open: PackedStringArray = m.get("open", PackedStringArray())
	var q := _pane(r, "Asked, before it was done", "chat", "%d still thinking about it" % open.size() if open.size() > 0 else "")
	var y := q.position.y + 13
	for o in open.slice(0, 2):
		_say(Vector2(q.position.x, y), o + " ...", 13, UI.AMBER, 0, q.size.x)
		y += 17
	for v in m.get("asked", []):
		var ways: Array = v["ways"]
		var said := UI.flow("\"%s\"" % v["said"], 13, q.size.x - 12) if v["said"] != "" else PackedStringArray()
		if y + 34 + mini(said.size(), 2) * 15 + mini(ways.size(), 5) * 14 > q.end.y:
			break
		_say(Vector2(q.position.x, y), v["about"], 15, HI, 0, q.size.x - 78)
		_say(Vector2(q.end.x, y), "%d min ago" % int(v["ago"]), 12, UI.DIM, 2)
		y += 16
		for l in said.slice(0, 2):
			_say(Vector2(q.position.x + 12, y), l, 13, UI.TEXT)
			y += 15
		# what each way weighed, and how far it was moved: green toward it, red away
		for w in ways.slice(0, 5):
			var x := q.end.x - 128.0
			_say(Vector2(q.position.x + 12, y), w["text"], 12, UI.DIM, 0, q.size.x - 150)
			var a := x + clampf(w["own"], 0.0, 1.6) / 2.0 * 128.0
			var b := x + clampf(w["own"] + w["moved"], 0.0, 1.95) / 2.0 * 128.0
			draw_rect(Rect2(x, y - 8, 128, 8), LO)
			draw_rect(Rect2(x, y - 8, minf(a, b) - x, 8), UI.CARD_HIGH.lightened(0.12))
			draw_rect(Rect2(minf(a, b), y - 8, absf(b - a), 8), Color(HI if b >= a else NO, 0.8))
			y += 14
		if v["done"] != "":
			_say(Vector2(q.position.x + 12, y), "and so: " + v["done"], 13, UI.AMBER, 0, q.size.x - 12)
			y += 16
		y += 7
	if open.is_empty() and m.get("asked", []).is_empty():
		_say(Vector2(q.position.x, y), "Nobody has been asked anything yet." if m["all"] else "Nobody is asked: the model only speaks (Settings).", 14, UI.DIM)


## The network: every sense, what lies between, and a leaning to each goal.
func _mind(r: Rect2) -> void:
	var q := _pane(r, _d["name"], "mind", "learned from %d choices, surprise %.2f" % [_d.get("learned", 0), _d.get("surprise", 0.0)])
	if not _d.has("x"):
		return
	var x: PackedFloat32Array = _d["x"]
	var h: PackedFloat32Array = _d["h"]
	var o: PackedFloat32Array = _d["y"]
	var a: PackedFloat32Array = _d["a"]
	var b: PackedFloat32Array = _d["b"]
	var top := q.position.y
	var tall := q.size.y
	var left := q.position.x + 118.0
	var right := q.end.x - 116.0
	var px := func(i: int) -> Vector2: return Vector2(left, top + (i + 0.5) * tall / x.size())
	var ph := func(i: int) -> Vector2: return Vector2((left + right) * 0.5, top + (i + 0.5) * tall / h.size())
	var po := func(i: int) -> Vector2: return Vector2(right, top + (i + 0.5) * tall / o.size())
	var ni := x.size()
	var nh := h.size()
	# only the wires that carry something
	for j in nh:
		for i in ni:
			var w := x[i] * a[mini(j * (ni + 1) + i, a.size() - 1)]
			if absf(w) > 0.16:
				draw_line(px.call(i), ph.call(j), Color(HI if w > 0 else NO, clampf(absf(w) * 0.55, 0.05, 0.7)), 1.0)
	for k in o.size():
		for j in nh:
			var w := h[j] * b[mini(k * (nh + 1) + j, b.size() - 1)]
			if absf(w) > 0.13:
				draw_line(ph.call(j), po.call(k), Color(HI if w > 0 else NO, clampf(absf(w) * 0.7, 0.05, 0.8)), 1.0)
	var node := func(p: Vector2, v: float) -> void:
		draw_rect(Rect2(p - Vector2(5, 5), Vector2(10, 10)), Color("35a485"))
		draw_rect(Rect2(p - Vector2(4, 4), Vector2(8, 8)), LO)
		draw_rect(Rect2(p - Vector2(3, 3), Vector2(6, 6)), Color(HI if v >= 0.0 else NO, clampf(absf(v), 0.10, 1.0)))
	for i in ni:
		node.call(px.call(i), x[i])
		_say(px.call(i) + Vector2(-10, 4), _senses[i], 12, Color(UI.TEXT, 0.45 + 0.55 * clampf(absf(x[i]), 0.0, 1.0)), 2, 108)
	for j in nh:
		node.call(ph.call(j), h[j])
	for k in o.size():
		node.call(po.call(k), o[k])
		_say(po.call(k) + Vector2(11, 4), _goals[k].to_lower(), 12, Color(UI.TEXT, 0.45 + 0.55 * clampf(absf(o[k]), 0.0, 1.0)), 0, 104)


func _plans(r: Rect2) -> void:
	var q := _pane(r, "What they mean to do", "target")
	var x := q.position.x
	var y := q.position.y + 13
	for l in UI.flow(_d["status"], 15, q.size.x).slice(0, 3):
		_say(Vector2(x, y), l, 15, HI)
		y += 19
	y += 4
	for w in _d.get("weigh", []):
		_say(Vector2(x, y), w["goal"], 14)
		var k := clampf(w["v"] / 2.0, 0.0, 1.0)
		draw_rect(Rect2(q.end.x - 130, y - 10, 130, 10), Color(0, 0, 0, 0.6))
		draw_rect(Rect2(q.end.x - 130, y - 10, 130 * k, 10), UI.CARD_HIGH.lightened(0.12))
		y += 18
	y += 4
	for s in _d.get("plan", PackedStringArray()):
		UI.text(self, Vector2(x, y), "> " + s, 14, UI.AMBER, "mono", 0, q.size.x)
		y += 17
	y += 4
	if _d.has("eye"):
		_say(Vector2(x, y), "%s, %s, %s, light %.2f" % [_d["stance"], _d["act"], _d["react"], _d["lit"]], 14, UI.TEXT, 0, q.size.x)
		y += 18
		if _d.has("spotted"):
			_say(Vector2(x, y), "their eyes are on: " + _d["spotted"], 14, Color(1.0, 0.9, 0.3), 0, q.size.x)
			y += 18
		if _d.has("face"):
			_say(Vector2(x, y), "at work on: " + _d["face"], 14, UI.TEXT, 0, q.size.x)
			y += 18
	if _d.has("arm"):
		_say(Vector2(x, y), "armed: %s" % _d["arm"], 14, UI.ICE, 0, q.size.x)
		y += 17
	if _d.has("room"):
		var where := "free to go" if _d["free"] else "%d squares, %d doors shut to them" % [_d["room"], _d["doors"]]
		_say(Vector2(x, y), "%s; %d alike, %.0f%% had enough" % [where, _d["alike"], _d["crowded"] * 100.0], 14, UI.TEXT, 0, q.size.x)
		y += 17
		if _d["sure"] > 0.05:
			_say(Vector2(x, y), "held? %.0f%%, hope %.0f%%, trying: %s" % [_d["sure"] * 100.0, _d["hope"] * 100.0, _d["ploy"]], 14, NO, 0, q.size.x)
			y += 17
			for n in _d["signs"].slice(0, 4):
				_say(Vector2(x + 12, y), "%+.1f %s" % [n["v"], n["text"]], 13, UI.DIM, 0, q.size.x - 12)
				y += 15
		if _d["word"] != "":
			for l in UI.flow("must tell: " + _d["word"], 14, q.size.x).slice(0, 2):
				_say(Vector2(x, y), l, 14, UI.AMBER)
				y += 16
	for s in _d.get("seen", []):
		if y > q.end.y:
			break
		_say(Vector2(x, y), "sees %s" % s["name"], 14, UI.TEXT, 0, q.size.x - 120)
		draw_rect(Rect2(q.end.x - 110, y - 10, 110, 10), Color(0, 0, 0, 0.6))
		draw_rect(Rect2(q.end.x - 110, y - 10, 110 * clampf(s["sure"], 0, 1), 10), Color(UI.ICE, 0.75))
		y += 17
	for s in _d.get("felt", []):
		if y > q.end.y:
			break
		var much := float(s.get("minds", 0.0))
		_say(Vector2(x, y), "felt a %s" % s.get("who", "touch"), 14, UI.ROSE if much > 0.1 else UI.TEXT, 0, q.size.x - 120)
		draw_rect(Rect2(q.end.x - 110, y - 10, 110, 10), Color(0, 0, 0, 0.6))
		draw_rect(Rect2(q.end.x - 110, y - 10, 110 * clampf(much, 0, 1), 10), Color(UI.ROSE, 0.75))
		y += 17


# ------------------------------------------------------------- the place

func _meter(r: Rect2, k: float, col: Color) -> void:
	draw_rect(r, Color(0, 0, 0, 0.6))
	draw_rect(Rect2(r.position, Vector2(r.size.x * clampf(k, 0.0, 1.0), r.size.y)), col)


## What the council weighs, and how it comes out: the net itself for whatever is wanted most, and the
## rest of the list beside it.
func _council(r: Rect2) -> void:
	var q := _pane(r, "The council of %s" % _c["name"], "mind", "%s of %d, %d coins" % [_c["kind"], _c["people"], int(_c["purse"])])
	var layers: Array = _c["layers"]
	var names: PackedStringArray = _c["minds"]
	var left := q.position.x + 112.0
	var right := q.position.x + q.size.x * 0.56
	var tall := q.size.y - 8.0
	var spot := func(l: int, i: int) -> Vector2:
		return Vector2(lerpf(left, right, l / float(maxi(layers.size() - 1, 1))), q.position.y + (i + 0.5) * tall / layers[l].size())
	for l in layers.size() - 1:
		for i in layers[l].size():
			for j in layers[l + 1].size():
				var w: float = layers[l][i] * layers[l + 1][j]
				if absf(w) > 0.10:
					draw_line(spot.call(l, i), spot.call(l + 1, j), Color(HI if w > 0 else NO, clampf(absf(w) * 0.5, 0.04, 0.6)), 1.0)
	for l in layers.size():
		for i in layers[l].size():
			var p: Vector2 = spot.call(l, i)
			var v: float = layers[l][i]
			draw_rect(Rect2(p - Vector2(5, 5), Vector2(10, 10)), Color("35a485"))
			draw_rect(Rect2(p - Vector2(4, 4), Vector2(8, 8)), LO)
			draw_rect(Rect2(p - Vector2(3, 3), Vector2(6, 6)), Color(HI if v >= 0.0 else NO, clampf(absf(v), 0.10, 1.0)))
			if l == 0 and i < names.size():
				_say(p + Vector2(-10, 4), names[i], 12, Color(UI.TEXT, 0.45 + 0.55 * clampf(absf(v), 0.0, 1.0)), 2, 104)
	var x := right + 22.0
	var wide := q.end.x - x
	var y := q.position.y + 13
	for w in _c["wants"]:
		_say(Vector2(x, y), w["name"], 15, HI, 0, wide - 74)
		_meter(Rect2(q.end.x - 68, y - 10, 68, 10), w["v"] / 1.6, UI.CARD_HIGH.lightened(0.12))
		y += 16
		for l in UI.flow(w["why"], 13, wide).slice(0, 2):
			_say(Vector2(x, y), l, 13, UI.DIM)
			y += 14
		y += 6
		if y > q.end.y - 20:
			break


## What is going up, what there is to do it with, and what has been said about it.
func _place(r: Rect2) -> void:
	var q := _pane(r, "What %s is building" % _c["name"], "hammer", "call for hands %.0f%%, zeal %.0f%%" % [_c["call"] * 100.0, _c["zeal"] * 100.0])
	var x := q.position.x
	var y := q.position.y + 13
	if _c["sites"].is_empty() and _c["chosen"].is_empty():
		_say(Vector2(x, y), "Nothing, today.", 15, UI.DIM)
		y += 20
	for s in _c["chosen"]:
		_say(Vector2(x, y), "%s, as soon as the ground has been looked at: %s" % [s["name"], s["why"]], 14, UI.AMBER, 0, q.size.x)
		y += 18
	for s in _c["sites"]:
		_say(Vector2(x, y), s["name"], 15, HI, 0, 190)
		_meter(Rect2(x + 196, y - 10, 110, 10), s["done"], UI.CARD_HIGH.lightened(0.12))
		_say(Vector2(q.end.x, y), "%d%%, %d at it%s" % [int(s["done"] * 100.0), s["hands"], ", %s in charge" % s["foreman"] if s["foreman"] != "" else ""], 13, UI.TEXT, 2)
		y += 16
		for l in [["because ", s["why"]], ["wants ", s["need"]], ["none left of ", s["short"]], ["using ", s["instead"]]]:
			if l[1] != "":
				for f in UI.flow(l[0] + l[1], 13, q.size.x - 12).slice(0, 2):
					_say(Vector2(x + 12, y), f, 13, UI.AMBER if l[0] == "none left of " else UI.DIM)
					y += 14
		y += 6
		if y > q.end.y - 190:
			break
	if _c["road"] != "":
		_say(Vector2(x, y), _c["road"], 14, UI.TEXT, 0, q.size.x)
		y += 18
	_say(Vector2(x, y), "In the yard", 13, UI.GLOW)
	_say(Vector2(q.end.x, y), "%d beds free, %d benches idle" % [_c["beds"], _c["jobs"]], 13, UI.DIM, 2)
	y += 5
	var n := 0
	for s in _c["yard"]:
		var at := Vector2(x + (n % 2) * q.size.x * 0.52, y + 13 + (n / 2) * 15)
		_say(at, s["name"], 12, UI.TEXT, 0, 128)
		_meter(Rect2(at.x + 134, at.y - 8, 60, 8), s["have"] / 1500.0, UI.AMBER if s["want"] > 20.0 else UI.CARD_HIGH.lightened(0.12))
		_say(at + Vector2(q.size.x * 0.47, 0), "%d" % int(s["have"]), 12, HI, 2)
		n += 1
	y += 20 + ((n + 1) / 2) * 15
	for l in _c["news"]:
		if y > q.end.y:
			break
		_say(Vector2(x, y), "- " + l, 13, UI.DIM, 0, q.size.x)
		y += 15


## Whoever is a long way from their own door.
func _abroad(r: Rect2) -> void:
	if r.size.x < 200:
		return
	var q := _pane(r, "Out exploring", "map", "%d parties" % _away.size())
	var y := q.position.y + 12
	var me: Vector3 = game.player.cam.global_position
	var v := _away.duplicate()
	v.sort_custom(func(a, b): return Vector3(a["at"]).distance_squared_to(me) < Vector3(b["at"]).distance_squared_to(me))
	for t in v:
		if y > q.end.y - 12:
			break
		var more: int = t["who"].size() - 1
		_say(Vector2(q.position.x, y), "%s%s of %s" % [t["lead"], " +%d" % more if more > 0 else "", t["from"]], 13, HI, 0, q.size.x - 60)
		_say(Vector2(q.end.x, y), "%.1f km" % (Vector3(t["at"]).distance_to(me) / 1000.0), 13, UI.TEXT, 2)
		y += 14
		_say(Vector2(q.position.x + 10, y), "%s %s; food for %.0f days" % [t["leg"], t["aim"], maxf(t["food"], 0.0)], 12, UI.DIM, 0, q.size.x - 10)
		y += 17


## Beside each builder: what is in their hands, where it is to go, and why there. Nearest first, and
## none on top of another.
func _labels() -> void:
	var cam: Camera3D = game.player.cam
	var eye := cam.global_position
	var v := _hands.filter(func(h): return not cam.is_position_behind(h["from"]) and eye.distance_to(h["from"]) < 40.0)
	v.sort_custom(func(a, b): return eye.distance_squared_to(a["from"]) < eye.distance_squared_to(b["from"]))
	var taken: Array[Rect2] = _held.duplicate()
	var room := Rect2(Vector2.ZERO, size).grow(-8)
	for h in v.slice(0, 8):
		var head := cam.unproject_position(h["from"] + Vector3(0, 1.95, 0))
		var a := "%s, %s: %s" % [h["name"], h["phase"], h["what"]]
		var b := "because %s%s" % [h["why"], ", with %s" % h["with"] if h["with"] != "" else ""]
		var wide := maxf(UI.width(a, 14), UI.width(b, 13)) + 14.0
		var r := Rect2(head - Vector2(wide * 0.5, 46), Vector2(wide, 36))
		var ok := false
		for i in 14:
			if room.encloses(r) and not taken.any(func(q): return q.intersects(r)):
				ok = true
				break
			r.position.y = head.y - 46 - 40 * ((i + 2) / 2) * (1 if i % 2 == 0 else -1)
		if not ok:
			continue
		taken.append(r)
		var foot := Vector2(clampf(head.x, r.position.x, r.end.x), r.end.y if r.end.y < head.y else r.position.y)
		draw_line(foot, head, Color(HI, 0.5), 1.0)
		draw_rect(r, Color(LO, 0.72))
		draw_rect(r, Color(HI, 0.35), false, 1.0)
		_say(r.position + Vector2(7, 15), a, 14, HI)
		_say(r.position + Vector2(7, 30), b, 13, UI.TEXT)


# ------------------------------------------------------------- in the world itself

func _draw_space() -> void:
	_im.clear_surfaces()
	if town:
		_draw_works()
		return
	if not full or not _d.has("eye"):
		return
	var eye: Vector3 = _d["eye"]
	var look: Vector3 = _d["look"]
	var up := Vector3.UP if absf(look.y) < 0.95 else Vector3.RIGHT
	var right := look.cross(up).normalized()
	up = right.cross(look)
	var lit := 0.22 + 0.78 * float(_d["lit"])
	var eyes: Vector2 = _d["eyes"]
	_im.surface_begin(Mesh.PRIMITIVE_TRIANGLES, _mat)
	# a fan of sight: as wide as they see, as bright as they see it, cut short by walls
	# (standing inside it, one would see nothing else)
	var cam: Vector3 = game.player.cam.global_position
	var away := cam - eye
	var inside: bool = away.length() < 16.0 and away.normalized().dot(look) > -0.1
	var glow := 0.05 if inside else 0.20
	var n := 40
	var rays := []
	for i in n + 1:
		var a := lerpf(-1.75, 1.75, i / float(n))
		var f: Vector2 = BloomWorld.vision(absf(a))
		var k := f.x * (eyes.x if a < -0.3 else (eyes.y if a > 0.3 else maxf(eyes.x, eyes.y)))
		var d := (look * cos(a) + right * sin(a)).normalized()
		var far := minf(world.clear_to(eye, d, f.y * lit), 0.4 + f.y * lit * sqrt(maxf(k, 0.0)))
		rays.append([d, far, k])
	for i in n:
		var p: Array = rays[i]
		var q: Array = rays[i + 1]
		for ring in 6:
			var s := ring / 6.0
			var t := (ring + 1) / 6.0
			var c0 := Color(0.25, 1.0, 0.85, glow * ((1.0 - s) * p[2] + 0.07))
			var c1 := Color(0.25, 1.0, 0.85, glow * ((1.0 - t) * p[2] + 0.04))
			_tri(eye + p[0] * p[1] * s, eye + p[0] * p[1] * t, eye + q[0] * q[1] * t, c0, c1, c1)
			_tri(eye + p[0] * p[1] * s, eye + q[0] * q[1] * t, eye + q[0] * q[1] * s, c0, c1, c0)
	# hearing: a faint ring at their feet, as far as a voice carries
	var feet: Vector3 = _d["feet"]
	for i in 48:
		var a := i * TAU / 48.0
		var b := (i + 1) * TAU / 48.0
		for radius in [5.0, 12.0]:
			_bar(feet + Vector3(cos(a), 0.02, sin(a)) * radius, feet + Vector3(cos(b), 0.02, sin(b)) * radius, 0.02, Color(0.9, 0.8, 0.3, 0.35))
	# skin: every touch glows where it landed
	for s in _d.get("felt", []):
		_cube(s["at"], 0.10, Color(1.0, 0.35, 0.6, clampf(1.0 - s["t"] / 6.0, 0.1, 1.0)))
	for s in _d.get("seen", []):
		_bar(eye, s["at"], 0.012 + 0.02 * s["clear"], Color(0.45, 1.0, 0.4, 0.15 + 0.6 * s["sure"]))
	if _d["pull"] > 0.05:
		_bar(eye, _d["focus"], 0.03, Color(1.0, 0.9, 0.3, 0.8))
		_cube(_d["focus"], 0.09, Color(1.0, 0.9, 0.3, 0.9))
	_bar(eye, eye + look * 1.4, 0.02, Color(1, 1, 1, 0.9))
	var last := feet + Vector3(0, 0.1, 0)
	for w in _d.get("way", PackedVector3Array()):
		var p: Vector3 = w + Vector3(0, 0.1, 0)
		_bar(last, p, 0.05, Color(0.4, 0.6, 1.0, 0.7))
		_cube(p, 0.07, Color(0.4, 0.6, 1.0, 0.9))
		last = p
	for s in world.building_sites():
		for i in s["cells"].size():
			var c: Vector3 = Vector3(s["cells"][i]) + Vector3.ONE * 0.5
			_cube(c, 0.46, Color(1.0, 0.7, 0.3, 0.07))
	for c in world.build_claims():
		_bar(c["from"] + Vector3(0, 1.0, 0), c["to"], 0.03, Color(1.0, 0.6, 0.2, 0.8))
		_cube(c["to"], 0.5, Color(1.0, 0.6, 0.2, 0.25))
	_im.surface_end()


## Every block still to come, faint; the one each builder has in mind, bright, with the others they were
## tempted by as bright as they were tempted; a line to whoever they are doing it with; the scent of what has
## just been laid; and the outline of whatever has only been decided on.
func _draw_works() -> void:
	var cam: Vector3 = game.player.cam.global_position
	_im.surface_begin(Mesh.PRIMITIVE_TRIANGLES, _mat)
	_tri(Vector3.ZERO, Vector3.ZERO, Vector3.ZERO, Color(0, 0, 0, 0), Color(0, 0, 0, 0), Color(0, 0, 0, 0))
	# (light is added to light here: small seeds in the middle of each block, or a big site is a white wall)
	for s in _sites:
		for c in s["cells"]:
			_cube(Vector3(c) + Vector3.ONE * 0.5, 0.09, Color(1.0, 0.62, 0.2, 0.30))
		for c in s["dig"]:
			_cube(Vector3(c) + Vector3.ONE * 0.5, 0.09, Color(1.0, 0.16, 0.12, 0.30))
	for s in _scent:
		_cube(s["at"], 0.52, Color(0.7, 0.4, 1.0, 0.10 * s["v"]))
	for c in _hands:
		var chest: Vector3 = c["from"] + Vector3(0, 1.0, 0)
		_bar(chest, c["to"], 0.02, Color(1.0, 0.55, 0.15, 0.6))
		_cage(c["to"], 0.505, 0.022, Color(1.0, 0.55, 0.15, 0.95))
		for e in c["eyed"]:
			_cage(e["at"], 0.30, 0.010, Color(1.0, 0.9, 0.3, clampf(e["v"], 0.10, 0.9)))
			_bar(chest, e["at"], 0.006, Color(1.0, 0.9, 0.3, clampf(e["v"] * 0.4, 0.03, 0.4)))
		if c.has("mate"):
			_bar(chest, c["mate"], 0.022, Color(0.4, 1.0, 0.7, 0.7))
	for s in _c.get("sites", []) + _c.get("chosen", []):
		var lo: Vector3 = s["lo"]
		var hi: Vector3 = lo + s["size"]
		var col := Color(0.35, 1.0, 0.8, 0.55)
		for a in [[lo, Vector3(hi.x, lo.y, lo.z)], [lo, Vector3(lo.x, lo.y, hi.z)], [Vector3(hi.x, lo.y, hi.z), Vector3(hi.x, lo.y, lo.z)], [Vector3(hi.x, lo.y, hi.z), Vector3(lo.x, lo.y, hi.z)]]:
			var up := Vector3(0, hi.y - lo.y, 0)
			_bar(a[0] + Vector3(0, 1, 0), a[1] + Vector3(0, 1, 0), 0.05, col)
			_bar(a[0] + up, a[1] + up, 0.05, col)
			_bar(a[0], a[0] + up, 0.05, col)
	for t in _away:
		var at: Vector3 = t["at"]
		if at.distance_to(cam) < 400.0:
			_bar(at, at + Vector3(0, 40, 0), 0.12, Color(0.4, 0.8, 1.0, 0.35))
	_im.surface_end()


func _tri(a: Vector3, b: Vector3, c: Vector3, ca: Color, cb: Color, cc: Color) -> void:
	_im.surface_set_color(ca)
	_im.surface_add_vertex(a)
	_im.surface_set_color(cb)
	_im.surface_add_vertex(b)
	_im.surface_set_color(cc)
	_im.surface_add_vertex(c)


func _bar(a: Vector3, b: Vector3, w: float, c: Color) -> void:
	var d := b - a
	if d.length() < 0.01:
		return
	var cam := get_viewport().get_camera_3d()
	var s := d.cross((a + b) * 0.5 - cam.global_position).normalized() * w
	_tri(a - s, a + s, b + s, c, c, c)
	_tri(a - s, b + s, b - s, c, c, c)


## The twelve edges of a block.
func _cage(p: Vector3, h: float, w: float, c: Color) -> void:
	for a in 3:
		var along := Vector3.ZERO
		along[a] = h
		for i in 4:
			var o := Vector3.ZERO
			o[(a + 1) % 3] = h if i & 1 else -h
			o[(a + 2) % 3] = h if i & 2 else -h
			_bar(p + o - along, p + o + along, w, c)


func _cube(p: Vector3, h: float, c: Color) -> void:
	for f in [[Vector3.RIGHT, Vector3.UP], [Vector3.UP, Vector3.BACK], [Vector3.BACK, Vector3.RIGHT]]:
		var n: Vector3 = f[0].cross(f[1])
		for s in [-1.0, 1.0]:
			var o: Vector3 = p + n * h * s
			var u: Vector3 = f[0] * h
			var v: Vector3 = f[1] * h
			_tri(o - u - v, o + u - v, o + u + v, c, c, c)
			_tri(o - u - v, o + u + v, o - u + v, c, c, c)
