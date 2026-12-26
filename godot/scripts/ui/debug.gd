extends Control
## Under the skin (F7). Once for how the machine runs; twice to open the head of
## whoever is nearest the crosshair: their senses, their nerves, their plans.

const HI := Color("7ff2e2")
const LO := Color("16323a")

var game: Node
var world: BloomWorld
var full := false
var id := 0
var pin := 0

var _v := {}
var _d := {}
var _t := 0.0
var _x := PackedFloat32Array()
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


func _exit_tree() -> void:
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
	_draw_space()
	queue_redraw()


func _say(p: Vector2, s: String, px := 14, col := HI, align := 0) -> void:
	UI.text(self, p, s, px, col, "text", align)


func _draw() -> void:
	var r := Rect2(12, 60, 296, 236)
	draw_style_box(UI.box(Color(0.03, 0.07, 0.09, 0.78), Color(HI, 0.4), 1, 8), r)
	var y := r.position.y + 22
	var ram := Performance.get_monitor(Performance.MEMORY_STATIC) / 1048576.0
	var lines := [
		"%d frames a second, %.1f ms" % [Engine.get_frames_per_second(), 1000.0 / maxf(Engine.get_frames_per_second(), 1.0)],
		"life takes %.2f of every 50 ms" % _v.get("ms", 0.0),
		"%d bodies here, %d souls in all" % [_v.get("bodies", 0), _v.get("souls", 0)],
		"%d beasts, %d machines" % [_v.get("beasts", 0), _v.get("machines", 0)],
		"%d ways found, %d lost" % [_v.get("found", 0), _v.get("lost", 0)],
		"%d columns, %d on their way" % [_v.get("columns", 0), _v.get("waiting", 0)],
		"%d draws, %dk triangles, %d MB" % [RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000, int(ram)],
		"%d building sites, %d ropes, %d loose things" % [_v.get("sites", 0), _v.get("ropes", 0), _v.get("things", 0)],
	]
	for l in lines:
		_say(Vector2(24, y), l, 14)
		y += 20
	# the pulse of the simulation
	var g := Rect2(24, y - 4, 272, 40)
	draw_rect(g, Color(HI, 0.07))
	if _trace.size() > 1:
		var pts := PackedVector2Array()
		for i in _trace.size():
			pts.append(Vector2(g.position.x + i * g.size.x / 119.0, g.end.y - clampf(_trace[i] / 20.0, 0.0, 1.0) * g.size.y))
		draw_polyline(pts, HI, 1.5, true)
	if not full:
		_chores(Rect2(316, 60, 256, 26 + 17 * _v.get("chores", []).size()))
	var m: Dictionary = world.mind_state() if Prefs.v["llm_on"] or Prefs.v["llm_all"] else {}
	if not m.is_empty() and not full:
		_model(m, Rect2(12, 306, 560, 40 + 34 * mini(m["log"].size(), 9)))
	if full and not _d.is_empty():
		_mind(Rect2(size.x - 606, 60, 594, minf(size.y - 260, 640)))
		_plans(Rect2(12, 306, 340, minf(size.y - 520, 460)))


## What each step of the simulation goes on: now, and the worst lately.
func _chores(r: Rect2) -> void:
	draw_style_box(UI.box(Color(0.03, 0.07, 0.09, 0.78), Color(HI, 0.4), 1, 8), r)
	_say(r.position + Vector2(r.size.x - 12, 18), "ms now, and at worst", 11, Color(HI, 0.6), 2)
	var y := r.position.y + 35
	for c in _v.get("chores", []):
		_say(Vector2(r.position.x + 12, y), c["name"], 12)
		var k := clampf(log(1.0 + c["worst"] * 4.0) / log(80.0), 0.0, 1.0)
		draw_rect(Rect2(r.position.x + 128, y - 8, 44 * k, 7), Color(UI.BLOOM if c["worst"] > 12.0 else HI, 0.5))
		_say(Vector2(r.end.x - 12, y), "%.2f  %.1f" % [c["now"], c["worst"]], 12, HI, 2)
		y += 17


## What the language model has been asked, and what it said.
func _model(m: Dictionary, r: Rect2) -> void:
	draw_style_box(UI.box(Color(0.03, 0.07, 0.09, 0.78), Color(HI, 0.4), 1, 8), r)
	var how := "answering" if m["up"] else "silent, trying again in %ds" % int(m["quiet"])
	_say(r.position + Vector2(12, 21), "Model: %s; %d thinking, %d waiting; %dk words in, %dk out" % [how, m["busy"], m["queued"], m["in"] / 1300, m["out"] / 1300], 13)
	var y := r.position.y + 42
	for l in m["log"].slice(0, 9):
		_say(Vector2(24, y), "%s (%.1fs)" % [l["what"], l["secs"]], 12, Color(UI.BLOOM, 0.9))
		_say(Vector2(24, y + 15), String(l["came"]).left(96), 12, Color(HI, 0.75))
		y += 34


## The network: every sense, what lies between, and a leaning to each goal.
func _mind(r: Rect2) -> void:
	draw_style_box(UI.box(Color(0.03, 0.07, 0.09, 0.80), Color(HI, 0.4), 1, 8), r)
	_say(r.position + Vector2(14, 22), "%s" % _d["name"], 17)
	_say(r.position + Vector2(r.size.x - 14, 22), "learned from %d choices, surprise %.2f" % [_d.get("learned", 0), _d.get("surprise", 0.0)], 12, Color(HI, 0.7), 2)
	if not _d.has("x"):
		return
	var x: PackedFloat32Array = _d["x"]
	var h: PackedFloat32Array = _d["h"]
	var o: PackedFloat32Array = _d["y"]
	var a: PackedFloat32Array = _d["a"]
	var b: PackedFloat32Array = _d["b"]
	var top := r.position.y + 40
	var tall := r.size.y - 54
	var px := func(i: int) -> Vector2: return Vector2(r.position.x + 108, top + (i + 0.5) * tall / x.size())
	var ph := func(i: int) -> Vector2: return Vector2(r.position.x + 300, top + (i + 0.5) * tall / h.size())
	var po := func(i: int) -> Vector2: return Vector2(r.position.x + 480, top + (i + 0.5) * tall / o.size())
	var ni := x.size()
	var nh := h.size()
	# only the wires that carry something
	for j in nh:
		for i in ni:
			var w := x[i] * a[mini(j * (ni + 1) + i, a.size() - 1)]
			if absf(w) > 0.16:
				draw_line(px.call(i), ph.call(j), Color(HI if w > 0 else UI.BLOOM, clampf(absf(w) * 0.55, 0.05, 0.7)), 1.0)
	for k in o.size():
		for j in nh:
			var w := h[j] * b[mini(k * (nh + 1) + j, b.size() - 1)]
			if absf(w) > 0.13:
				draw_line(ph.call(j), po.call(k), Color(HI if w > 0 else UI.BLOOM, clampf(absf(w) * 0.7, 0.05, 0.8)), 1.0)
	var node := func(p: Vector2, v: float) -> void:
		draw_circle(p, 5.0, LO)
		draw_circle(p, 4.0, (HI if v >= 0.0 else UI.BLOOM) * Color(1, 1, 1, clampf(absf(v), 0.12, 1.0)))
	for i in ni:
		node.call(px.call(i), x[i])
		draw_string(UI.font(), px.call(i) + Vector2(-98, 4), _senses[i], HORIZONTAL_ALIGNMENT_RIGHT, 88, 11, Color(HI, 0.4 + 0.6 * clampf(absf(x[i]), 0.0, 1.0)))
	for j in nh:
		node.call(ph.call(j), h[j])
	for k in o.size():
		node.call(po.call(k), o[k])
		draw_string(UI.font(), po.call(k) + Vector2(10, 4), _goals[k].to_lower(), HORIZONTAL_ALIGNMENT_LEFT, 100, 11, Color(HI, 0.4 + 0.6 * clampf(absf(o[k]), 0.0, 1.0)))


func _plans(r: Rect2) -> void:
	draw_style_box(UI.box(Color(0.03, 0.07, 0.09, 0.80), Color(HI, 0.4), 1, 8), r)
	var y := r.position.y + 20
	for l in UI.wrap(_d["status"], 13, r.size.x - 24).slice(0, 3):
		_say(Vector2(r.position.x + 12, y), l, 13, UI.PAPER)
		y += 17
	y += 6
	for w in _d.get("weigh", []):
		_say(Vector2(r.position.x + 12, y), w["goal"], 12)
		var k := clampf(w["v"] / 2.0, 0.0, 1.0)
		draw_rect(Rect2(r.end.x - 110, y - 9, 96 * k, 8), Color(HI, 0.8))
		_say(Vector2(r.end.x - 12, y), "", 12)
		y += 16
	y += 6
	for s in _d.get("plan", PackedStringArray()):
		_say(Vector2(r.position.x + 12, y), "> " + s, 12, UI.SUN)
		y += 15
	y += 6
	if _d.has("eye"):
		_say(Vector2(r.position.x + 12, y), "%s, %s, %s, light %.2f" % [_d["stance"], _d["act"], _d["react"], _d["lit"]], 12, Color(HI, 0.8))
		y += 17
	if _d.has("room"):
		var where := "free to go" if _d["free"] else "%d squares, %d doors shut to them" % [_d["room"], _d["doors"]]
		_say(Vector2(r.position.x + 12, y), "%s; %d alike, %.0f%% had enough" % [where, _d["alike"], _d["crowded"] * 100.0], 12, Color(HI, 0.8))
		y += 15
		if _d["sure"] > 0.05:
			_say(Vector2(r.position.x + 12, y), "held? %.0f%%, hope %.0f%%, trying: %s" % [_d["sure"] * 100.0, _d["hope"] * 100.0, _d["ploy"]], 12, UI.BLOOM)
			y += 15
			for q in _d["signs"].slice(0, 4):
				_say(Vector2(r.position.x + 22, y), "%+.1f %s" % [q["v"], q["text"]], 11, Color(HI, 0.7))
				y += 14
		if _d["word"] != "":
			for l in UI.wrap("must tell: " + _d["word"], 12, r.size.x - 24).slice(0, 2):
				_say(Vector2(r.position.x + 12, y), l, 12, UI.SUN)
				y += 14
	for s in _d.get("seen", []):
		if y > r.end.y - 12:
			break
		_say(Vector2(r.position.x + 12, y), "sees %s" % s["name"], 12)
		draw_rect(Rect2(r.end.x - 98, y - 9, 84 * clampf(s["sure"], 0, 1), 8), Color(UI.LEAF, 0.8))
		y += 15
	for s in _d.get("felt", []):
		if y > r.end.y - 12:
			break
		_say(Vector2(r.position.x + 12, y), "felt a %s on the %s" % [String(s["kind"]).to_lower(), s["part"]], 12, UI.BLOOM)
		y += 15


# ------------------------------------------------------------- in the world itself

func _draw_space() -> void:
	_im.clear_surfaces()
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


func _cube(p: Vector3, h: float, c: Color) -> void:
	for f in [[Vector3.RIGHT, Vector3.UP], [Vector3.UP, Vector3.BACK], [Vector3.BACK, Vector3.RIGHT]]:
		var n: Vector3 = f[0].cross(f[1])
		for s in [-1.0, 1.0]:
			var o: Vector3 = p + n * h * s
			var u: Vector3 = f[0] * h
			var v: Vector3 = f[1] * h
			_tri(o - u - v, o + u - v, o + u + v, c, c, c)
			_tri(o - u - v, o + u + v, o - u + v, c, c, c)
