extends Control
## The great tube of the master desk: the whole of a great works on one glass (`BloomWorld.works_drawing`), folded out as one stands there: the right wall on the left hand, the left wall on the right one, the two wheels between
## them, the rooms by the street above, the floor and the fires below. What never moves is drawn once; whoever is in the house is one heap of points in one call (`works_board`), and glides from where they were to where they are.
##
## Nothing is asked here and nothing is done: that is the page's (`works_control.gd`). It says what lies under a point of it (`box_at`, `who_at`, `way_at`, `hook_at`).

const OFTEN := 0.2  # so often there is something new, seconds
const GLOWS := [Color(0.42, 1.0, 0.64), Color(1.0, 0.36, 0.24)]  # green in the municipal house, red in the black one
const WARNS := [Color(1.0, 0.74, 0.28), Color(1.0, 0.92, 0.82)]  # and what is the matter
const IDLE := 0
const WORKS := 1
const HELD := 2
const STUCK := 3
const DARK := 4

var plan := {}
var now := {}
var house := 0
var chosen := -1  # which box
var over := -1
var mark := 0  # and whom, by their docket
var under := 0
var ring := -1  # which ring is meant, and which way
var way := -1
var still := false
var dead := false  # there is no current in it
var _scale := 1.0
var _k := 1.0
var _t := 0.0
var _slow := 0.0
var _back := Control.new()
var _base := Control.new()
var _live := Control.new()
var _glass := ColorRect.new()
var _heap := MultiMeshInstance2D.new()
var _mesh := MultiMesh.new()
var _mat := ShaderMaterial.new()
var _mono: Font


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	clip_contents = true
	var q := QuadMesh.new()
	q.size = Vector2(2, 2)
	_mesh.transform_format = MultiMesh.TRANSFORM_2D
	_mesh.use_colors = true
	_mesh.use_custom_data = true
	_mesh.mesh = q
	_heap.multimesh = _mesh
	_mat.shader = load("res://shaders/works_heap.gdshader")
	_heap.material = _mat
	var g := ShaderMaterial.new()
	g.shader = load("res://shaders/works_tube.gdshader")
	_glass.material = g
	for c: CanvasItem in [_back, _base, _heap, _live, _glass]:
		if c is Control:
			(c as Control).mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(c)
	_base.draw.connect(_draw_house)
	_live.draw.connect(_draw_life)


## It is about that house, and lies there.
func arrange(q: Dictionary, r: Rect2) -> void:
	var fresh := plan.is_empty() and not q.is_empty()
	if fresh:
		plan = q
		house = int(q["house"])
		_mat.set_shader_parameter("glow", GLOWS[house])
		_glass.material.set_shader_parameter("glow", GLOWS[house])
	position = r.position
	if not size.is_equal_approx(r.size) or fresh:
		size = r.size
		_glass.size = r.size
		if not plan.is_empty():
			_scale = minf(r.size.x / plan["size"].x, r.size.y / plan["size"].y)
			var off: Vector2 = (r.size - plan["size"] * _scale) * 0.5
			for c in [_base, _heap, _live]:
				c.position = off
				c.scale = Vector2(_scale, _scale)
		_base.queue_redraw()


## How things are now.
func seen(q: Dictionary) -> void:
	if q.is_empty():
		return
	now = q
	var h: PackedFloat32Array = q["heap"]
	var n := h.size() / 16
	if _mesh.instance_count < n or _mesh.instance_count > n + 400:
		_mesh.instance_count = n + 60
	h.resize(_mesh.instance_count * 16)
	_mesh.visible_instance_count = n
	_mesh.buffer = h
	_k = 0.0
	still = q["brake"] and int(q["power"]) != 255
	# (it hangs on the same main as the heads: whoever throws that sits in the dark)
	dead = int(q["power"]) >> 6 & 1 == 0
	_heap.visible = not dead
	_live.visible = not dead
	_glass.material.set_shader_parameter("lit", 0.0 if dead else (0.55 if still else 1.0))


func _process(dt: float) -> void:
	_t += dt
	_k = minf(_k + dt / OFTEN, 1.0)
	_mat.set_shader_parameter("k", _k)
	_slow -= dt
	if _slow <= 0.0:
		_slow = 0.04
		_live.queue_redraw()


# ------------------------------------------------------------- what lies under a point of it

func _on(p: Vector2) -> Vector2:
	return (p - _base.position) / maxf(_scale, 0.01)


## Where something is on the page that is there on the drawing.
func there(p: Vector2) -> Vector2:
	return position + _base.position + p * _scale


func box_at(p: Vector2) -> int:
	var q := _on(p)
	var v: Array = plan.get("boxes", [])
	for i in v.size():
		if (v[i]["rect"] as Rect2).grow(2.5).has_point(q):
			return i
	return -1


## Whoever is nearest, by their docket; nobody, if nobody is.
func who_at(p: Vector2, r := 8.0) -> int:
	var q := _on(p)
	var v: PackedVector2Array = now.get("spots", PackedVector2Array())
	var t: PackedInt32Array = now.get("toks", PackedInt32Array())
	var s: PackedByteArray = now.get("sorts", PackedByteArray())
	var best := 0
	var far := r * r
	for i in v.size():
		var d := v[i].distance_squared_to(q)
		# (an empty frame is nobody, and whoever is awake is meant before anybody else)
		if s[i] == 0:
			continue
		if s[i] != 1:
			d = d * 1.6 + 6.0
		if d < far:
			far = d
			best = t[i]
	return best


## And which way: its place in the list.
func way_at(p: Vector2, r := 4.0) -> int:
	var q := _on(p)
	var best := -1
	var far := r
	var v: Array = plan.get("lines", [])
	for i in v.size():
		for bit: PackedVector2Array in v[i]["bits"]:
			for j in bit.size() - 1:
				var d := Geometry2D.get_closest_point_to_segment(q, bit[j], bit[j + 1]).distance_to(q)
				if d < far:
					far = d
					best = i
	return best


## Where somebody is on it, on the page; nowhere, if they are not in the house any more.
func where(tok: int) -> Vector2:
	var t: PackedInt32Array = now.get("toks", PackedInt32Array())
	var i := t.find(tok)
	return there((now["spots"] as PackedVector2Array)[i]) if i >= 0 else Vector2.INF


# ------------------------------------------------------------- and how it is drawn

func _draw_house() -> void:
	if plan.is_empty():
		return
	var c := _base
	var g: Color = GLOWS[house]
	if _mono == null:
		_mono = UI.font("mono")
	c.draw_rect(Rect2(-c.position / _scale, size / _scale), Color(g.r * 0.022, g.g * 0.030, g.b * 0.024))
	# ---- the storeys, very faintly, right through
	for s: Dictionary in plan["storeys"]:
		var y: float = s["y"]
		c.draw_line(Vector2(38, y + 24.0), Vector2(262, y + 24.0), Color(g, 0.05), 1.0)
		c.draw_line(Vector2(438, y + 24.0), Vector2(662, y + 24.0), Color(g, 0.05), 1.0)
		UI.text(c, Vector2(36.0, y + 1.0), "%d" % int(s["floor"]) if int(s["floor"]) != 0 else "0", 9, Color(g, 0.62), "mono", 2)
		UI.text(c, Vector2(664.0, y + 1.0), "%d" % int(s["floor"]) if int(s["floor"]) != 0 else "0", 9, Color(g, 0.62), "mono", 0)
	# ---- every way
	const HOW := {"rail": [0.40, 1.2], "cups": [0.26, 1.0], "belt": [0.22, 1.0], "chute": [0.16, 0.8], "lift": [0.20, 0.8], "wire": [0.12, 0.7], "line": [0.16, 0.8], "plate": [0.26, 1.0]}
	for w: Dictionary in plan["lines"]:
		var h: Array = HOW.get(w["kind"], [0.2, 1.0])
		for bit: PackedVector2Array in w["bits"]:
			c.draw_polyline(bit, Color(g, h[0]), h[1], true)
	# ---- the hub: the beam, and the mast it hangs from
	var hub: Vector2 = plan["hub"]
	var rim: Vector2 = plan["rim"]
	for r in [rim.x + 9.0, rim.x - 9.0, rim.y - 8.0]:
		c.draw_arc(hub, r, 0.0, TAU, 72, Color(g, 0.12), 1.0, true)
	c.draw_line(hub - Vector2(rim.x + 9.0, 0), hub + Vector2(rim.x + 9.0, 0), Color(g, 0.14), 3.0)
	c.draw_circle(hub, 9.0, Color(g, 0.10), true, -1.0, true)
	# ---- the boxes, and what is written on them
	var v: Array = plan["boxes"]
	for i in v.size():
		var b: Dictionary = v[i]
		if not b["works"]:
			continue
		var r: Rect2 = b["rect"]
		c.draw_rect(r, Color(g.r * 0.05, g.g * 0.07, g.b * 0.055), true)
		c.draw_rect(r, Color(g, 0.55), false, 1.0)
		if int(b["wall"]) >= 0:
			UI.text(c, r.position + Vector2(r.size.x * 0.5, r.size.y - 3.0), String(b["address"]).get_slice(" ", 0), 7, Color(g, 0.55), "mono", 1)
	# ---- what is what
	for s in [["THE STREET", Vector2(350, 11), 1], ["RIGHT WALL", Vector2(148, 119), 1], ["LEFT WALL", Vector2(552, 119), 1], ["THE FLOOR", Vector2(18, 556), 0], ["THE FIRES", Vector2(18, 744), 0]]:
		UI.text(c, s[1], s[0], 9, Color(g, 0.70), "mono", s[2])


func _draw_life() -> void:
	if plan.is_empty() or now.is_empty():
		return
	var c := _live
	var g: Color = GLOWS[house]
	var warn: Color = WARNS[house]
	var v: Array = plan["boxes"]
	var s: PackedInt32Array = now["stands"]
	var beat := 0.5 + 0.5 * cos(float(now["into"]) * TAU)
	# ---- how each of them stands
	for i in v.size():
		var b: Dictionary = v[i]
		if not b["works"] or i * 7 + 6 >= s.size():
			continue
		var r: Rect2 = b["rect"]
		var top := Rect2(r.position + Vector2(2, 2), Vector2(r.size.x - 4.0, 8.0))
		match s[i * 7]:
			WORKS:
				var on := s[i * 7 + 2] > 0
				c.draw_rect(r.grow(-1.0), Color(g, 0.14 + 0.05 * sin(_t * 3.0 + i)), true)
				c.draw_rect(top, Color(g, 0.95 if on else 0.55), true)
				# (whoever is in it looks out of it)
				if on and fmod(_t + i * 1.7, 4.3) > 0.13:
					var e := top.get_center()
					c.draw_circle(e - Vector2(3.4, 0), 1.7, Color(0.02, 0.04, 0.03), true, -1.0, true)
					c.draw_circle(e + Vector2(3.4, 0), 1.7, Color(0.02, 0.04, 0.03), true, -1.0, true)
			HELD:
				c.draw_rect(r, Color(warn, 0.85), false, 1.6)
				for x in 3:
					c.draw_line(top.position + Vector2(4 + x * 7, 8), top.position + Vector2(10 + x * 7, 0), Color(warn, 0.75), 1.5)
			STUCK:
				var on := fmod(_t, 0.5) < 0.28
				c.draw_rect(r.grow(1.0), Color(warn, 1.0 if on else 0.3), false, 2.0)
				c.draw_rect(top, Color(warn, 0.9 if on else 0.2), true)
			DARK:
				c.draw_rect(r, Color(0, 0, 0, 0.55), true)
				c.draw_line(r.position + Vector2(3, 3), r.end - Vector2(3, 3), Color(g, 0.30), 1.0)
				c.draw_line(Vector2(r.end.x - 3, r.position.y + 3), Vector2(r.position.x + 3, r.end.y - 3), Color(g, 0.30), 1.0)
		# (how many wait before it: a stroke each)
		for k in mini(s[i * 7 + 5], 6):
			c.draw_line(Vector2(r.position.x + 3.0 + k * 3.4, r.end.y + 2.0), Vector2(r.position.x + 3.0 + k * 3.4, r.end.y + 5.5), Color(g, 0.75), 1.3)
	# ---- rows and roads that do not go; and those that are just going
	var go: PackedFloat32Array = now["goes"]
	for i in v.size():
		var k := int(v[i]["gang"])
		if k < 0 or k * 6 + 5 >= go.size():
			continue
		var r: Rect2 = v[i]["rect"]
		if go[k * 6] > 0.5:
			c.draw_line(Vector2(r.position.x, r.position.y - 2.0), Vector2(r.end.x, r.position.y - 2.0), Color(warn, 0.9), 2.0)
		elif go[k * 6 + 1] > 0.5:
			c.draw_line(Vector2(r.position.x, r.position.y - 2.0), Vector2(r.end.x, r.position.y - 2.0), Color(g, 0.35 + 0.65 * beat), 2.0)
	# ---- the two wheels, hook by hook
	var hub: Vector2 = plan["hub"]
	var w: Array = now["wheels"]
	for n in w.size():
		var h: PackedInt32Array = w[n]["hooks"]
		var rim: float = plan["rim"][n]
		c.draw_arc(hub, rim, 0.0, TAU, 80, Color(warn if w[n]["held"] else g, 0.42), 1.2, true)
		if w[n]["held"]:
			c.draw_arc(hub, rim + 5.0, 0.0, TAU, 80, Color(warn, 0.7), 1.4, true)
	UI.text(c, hub + Vector2(0, 26.0), "%d" % int(now["beat"]), 9, Color(g, 0.75), "mono", 1)
	c.draw_line(hub, hub + Vector2.UP.rotated(float(now["into"]) * TAU) * 15.0, Color(g, 0.9), 1.6, true)
	# ---- floors that somebody has stopped
	for f in now["still"]:
		for q: Dictionary in plan["storeys"]:
			if int(q["floor"]) == int(f):
				for x: float in [38.0, 438.0]:
					c.draw_rect(Rect2(x, q["y"] - 12.0, 224.0, 49.0), Color(warn, 0.10 + 0.05 * sin(_t * 3.0)), true)
	# ---- ways that somebody holds, and the one that is meant
	var lines: Array = plan["lines"]
	for i in now["held"]:
		for bit: PackedVector2Array in lines[i]["bits"]:
			c.draw_polyline(bit, Color(warn, 0.85), 1.6, true)
	if ring >= 0:
		for l: Dictionary in lines:
			if int(l["ring"]) == ring:
				for bit: PackedVector2Array in l["bits"]:
					c.draw_polyline(bit, Color(g, 0.6 + 0.4 * beat), 1.8, true)
	if way >= 0 and way < lines.size():
		for bit: PackedVector2Array in lines[way]["bits"]:
			c.draw_polyline(bit, Color(g, 1.0), 2.0, true)
	# ---- what is under the hand, and what has been chosen
	if over >= 0 and over < v.size():
		UI.frame(c, (v[over]["rect"] as Rect2).grow(3.0), Color(g, 0.9), 1.0)
	if chosen >= 0 and chosen < v.size():
		var r: Rect2 = (v[chosen]["rect"] as Rect2).grow(5.0 + 1.5 * sin(_t * 4.0))
		UI.brackets(c, r, Color(1.0, 1.0, 1.0).lerp(g, 0.35), 7.0, 1.8)
	for q in [[mark, 1.0], [under, 0.55]]:
		var p := _here(q[0])
		if p.is_finite():
			var k := fmod(_t * 0.9, 1.0)
			if q[1] > 0.9:
				c.draw_arc(p, 6.0 + 15.0 * k, 0.0, TAU, 32, Color(g, 1.0 - k), 1.4, true)
			c.draw_arc(p, 7.0, 0.0, TAU, 24, Color(1, 1, 1, q[1]), 1.4, true)


## Where somebody is just now, on the drawing.
func _here(tok: int) -> Vector2:
	if tok == 0:
		return Vector2.INF
	var i := (now["toks"] as PackedInt32Array).find(tok)
	if i < 0:
		return Vector2.INF
	var h: PackedFloat32Array = now["heap"]
	var r := h[i * 16]
	return (now["spots"] as PackedVector2Array)[i] + Vector2(h[i * 16 + 12], h[i * 16 + 13]) * r * (1.0 - _k)
