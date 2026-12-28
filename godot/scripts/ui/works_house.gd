extends Control
## The drawing of the house on the wall of the counting-house, and in the hand of whoever has been there: every rail, every belt and every machine of it from the street down to the fire, seen
## through the walls, and everybody who is in it as a point that moves.
##
## It is laid out once (`BloomWorld.works_house`) and stays; what moves on it is asked for a few times a second (`works_dots`) and glides from the one place to the next. One can put one's
## hand on a floor of it (`floor_at`) and on a machine (`post_at`).

const Iron := preload("res://scripts/ui/works_iron.gd")
const TILT := [Vector2(0.86, 0.20), Vector2(-0.52, 0.28)]  # where the two sides of the ground plan go
const OFTEN := 0.25
## What is drawn how: rails, cups, belts, chutes, lifts, wires, lines.
const KINDS := {
	"rail": [Color("3fd8a4"), 1.5], "cups": [Color("2f9a86"), 1.1], "belt": [Color("6a8f62"), 1.1], "chute": [Color("55606a"), 0.9], "lift": [Color("4f7f9a"), 0.9], "wire": [Color("39505a"), 0.7], "line": [Color("4f6a74"), 0.8],
}
## An empty frame, somebody awake, somebody who is not, a part, a cube, metal.
const DOTS := [Color(0.35, 0.50, 0.46, 0.45), Color("ffd79a"), Color("7fb5c9"), Color("8a9a92"), Color("c9a27a"), Color("ff8a3a")]
const LAMPS := [Color("2c6a56"), Color("7dffc0"), Color("8fd0ff"), Color("ff4a4a"), Color("30343a")]

var lot := Vector2i.ZERO
var house := -1
var live := true  # is there anybody to be seen on it? (not on a map)
var known := {}  # the floors one has been on; none: all of them
var mark := 0  # under which docket somebody is who is being looked for
var over := 99  # the floor under the hand
var plan := {}
var now := {}
var _lines := []  # each way: colour, how thick, the points, the floor
var _scale := 7.0
var _mid := Vector2.ZERO
var _at := {}  # where each point is just now, by its docket: from, to
var _k := 0.0
var _t := 0.0
var _clock := 0.0
var _base := Control.new()
var _move := Control.new()


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	for c: Control in [_base, _move]:
		c.set_anchors_preset(Control.PRESET_FULL_RECT)
		c.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(c)
	_base.draw.connect(_draw_house)
	_move.draw.connect(_draw_life)


## It is about that house, and as large as there is room for it.
func arrange(world: Object, n: int, r: Rect2) -> void:
	if plan.is_empty() or n != house or not size.is_equal_approx(r.size):
		house = n
		plan = world.works_house(n)
		position = r.position
		size = r.size
		_lay()
		_base.queue_redraw()
	position = r.position


func _lay() -> void:
	# (as large as it goes in: the walls of it, the street above and the pit below)
	var lo := Vector2.INF
	var hi := -Vector2.INF
	_scale = 1.0
	_mid = Vector2.ZERO
	for w: Dictionary in plan["ways"]:
		for p: Vector3 in w["line"]:
			var q := put(p)
			lo = lo.min(q)
			hi = hi.max(q)
	for y: float in [6.0, -48.5]:
		for x: float in [0.0, 33.0]:
			for z: float in [0.0, 37.0]:
				var q := put(Vector3(x, y, z))
				lo = lo.min(q)
				hi = hi.max(q)
	var room := size - Vector2(16, 14)
	_scale = minf(room.x / (hi.x - lo.x), room.y / (hi.y - lo.y))
	_mid = size * 0.5 - (lo + hi) * 0.5 * _scale
	_lines.clear()
	for w: Dictionary in plan["ways"]:
		var v := PackedVector2Array()
		for p: Vector3 in w["line"]:
			v.append(put(p))
		var k: Array = KINDS.get(w["kind"], KINDS["belt"])
		if v.size() > 1:
			_lines.append([k[0], k[1], v, int(w["floor"])])


## From the house's own room on to the drawing.
func put(p: Vector3) -> Vector2:
	var a := Vector2(p.x - 16.0, p.z - 18.0)
	return _mid + (TILT[0] * a.x + TILT[1] * a.y + Vector2(0, -p.y * 1.02)) * _scale


func _process(dt: float) -> void:
	_clock += dt
	_k = minf(_k + dt / OFTEN, 1.0)
	_move.queue_redraw()


## What moves on it, as it is now.
func seen(q: Dictionary) -> void:
	now = q
	var v: PackedFloat32Array = q.get("dots", PackedFloat32Array())
	var next := {}
	for i in v.size() / 5:
		var j := i * 5
		var to := Vector3(v[j], v[j + 1], v[j + 2])
		var id := int(v[j + 4])
		var was: Array = _at.get(id, [])
		var from: Vector3 = to if was.is_empty() else (was[0] as Vector3).lerp(was[1], _k)
		# (whoever has gone all the way round has not come back across the shaft)
		if from.distance_to(to) > 6.0:
			from = to
		next[id] = [from, to, int(v[j + 3])]
	_at = next
	_k = 0.0


## Where somebody is on it who wears such a docket: nowhere, if they are not in it.
func where(tok: int) -> Vector2:
	var q: Array = _at.get(tok, [])
	return put((q[0] as Vector3).lerp(q[1], _k)) if not q.is_empty() else Vector2.INF


## Which floor lies under a point of the drawing; 99: none.
func floor_at(p: Vector2) -> int:
	if not Rect2(Vector2.ZERO, size).has_point(p):
		return 99
	var best := 99
	var far := 34.0 * _scale / 7.0
	for f: Dictionary in plan.get("floors", []):
		var y := absf(put(Vector3(16, float(f["floor"]) + 2.5, 18)).y - p.y)
		if y < far:
			far = y
			best = int(f["floor"])
	return best


## And which machine: its place in the list, or -1.
func post_at(p: Vector2, r := 9.0) -> int:
	var v: Array = plan.get("posts", [])
	for i in v.size():
		if put(v[i]["at"]).distance_to(p) < r:
			return i
	return -1


func _is_known(f: int) -> bool:
	return known.is_empty() or known.has(f)


func _draw_house() -> void:
	if plan.is_empty():
		return
	var c := _base
	# ---- the walls of it, as far as they are to be seen through, and each floor
	var red := house == 1
	var edge := Color("7a3040") if red else Color("2f7f6a")
	for f: Dictionary in plan["floors"]:
		var y := float(f["floor"])
		var ok := _is_known(int(y))
		var v := PackedVector2Array([put(Vector3(1, y, 1)), put(Vector3(32, y, 1)), put(Vector3(32, y, 36)), put(Vector3(1, y, 36)), put(Vector3(1, y, 1))])
		c.draw_colored_polygon(v.slice(0, 4), Color(edge, 0.055 if ok else 0.02))
		c.draw_polyline(v, Color(edge, 0.50 if ok else 0.14), 1.0, true)
		# (and the hole in the middle of it)
		var s := PackedVector2Array([put(Vector3(11, y, 12)), put(Vector3(22, y, 12)), put(Vector3(22, y, 25)), put(Vector3(11, y, 25)), put(Vector3(11, y, 12))])
		if y < -0.5 and y > -46.0:
			c.draw_colored_polygon(s.slice(0, 4), Color(0, 0, 0, 0.35))
		if y > -46.0:
			c.draw_polyline(s, Color(edge, 0.34 if ok else 0.10), 1.0, true)
	for x: Vector2 in [Vector2(1, 1), Vector2(32, 1), Vector2(32, 36), Vector2(1, 36)]:
		c.draw_line(put(Vector3(x.x, 5.0, x.y)), put(Vector3(x.x, -47.0, x.y)), Color(edge, 0.26), 1.0, true)
	# ---- the fire
	var glow := put(Vector3(16, -45.0, 18))
	for i in 5:
		c.draw_circle(glow, (7.0 - i) * 1.5 * _scale, Color(1.0, 0.38, 0.10, 0.030 + 0.012 * i), true, -1.0, true)
	# ---- every way through it
	for l: Array in _lines:
		if _is_known(l[3]):
			c.draw_polyline(l[2], Color(l[0], 0.62), l[1], true)


func _draw_life() -> void:
	if plan.is_empty():
		return
	var c := _move
	var posts: Array = plan["posts"]
	var lamps: PackedByteArray = now.get("lamps", PackedByteArray())
	var still: PackedInt32Array = now.get("still", PackedInt32Array())
	for f in still:
		var v := PackedVector2Array([put(Vector3(1, f, 1)), put(Vector3(32, f, 1)), put(Vector3(32, f, 36)), put(Vector3(1, f, 36))])
		c.draw_colored_polygon(v, Color(0.9, 0.12, 0.16, 0.13 + 0.05 * sin(_clock * 3.0)))
	if over != 99:
		var v := PackedVector2Array([put(Vector3(1, over, 1)), put(Vector3(32, over, 1)), put(Vector3(32, over, 36)), put(Vector3(1, over, 36)), put(Vector3(1, over, 1))])
		c.draw_polyline(v, Color(UI.ICE, 0.75), 1.4, true)
	# ---- a lamp for each machine
	for i in posts.size():
		var p: Dictionary = posts[i]
		if String(p["make"]) == "" or not _is_known(int(p["floor"])):
			continue
		var s := lamps[i] if i < lamps.size() else 0
		var q := put(p["at"])
		var tone: Color = LAMPS[s]
		var a := 1.0 if s != 3 else 0.55 + 0.45 * sin(_clock * 9.0)
		var r := Rect2(q - Vector2(3.4, 3.4), Vector2(6.8, 6.8))
		c.draw_rect(r.grow(1.6), Color(0, 0, 0, 0.8))
		c.draw_rect(r, Color(tone, a))
		if s == 1:
			c.draw_circle(q, 7.0 + 1.5 * sin(_clock * 4.0 + i), Color(tone, 0.14), true, -1.0, true)
	if not live:
		return
	# ---- and whoever is in it
	for id: int in _at:
		var q: Array = _at[id]
		var p := put((q[0] as Vector3).lerp(q[1], _k))
		var s: int = q[2]
		match s:
			0: c.draw_circle(p, 0.9, DOTS[0], true, -1.0, true)
			1:
				c.draw_circle(p, 3.6, Color(DOTS[1], 0.20), true, -1.0, true)
				c.draw_circle(p, 1.8, DOTS[1], true, -1.0, true)
			4: c.draw_rect(Rect2(p - Vector2(1.7, 1.7), Vector2(3.4, 3.4)), DOTS[4])
			_: c.draw_circle(p, 1.5, DOTS[clampi(s, 0, 5)], true, -1.0, true)
	if mark > 0:
		var p := where(mark)
		if p.is_finite():
			var k := fmod(_clock * 0.9, 1.0)
			c.draw_arc(p, 5.0 + 17.0 * k, 0.0, TAU, 32, Color(1.0, 0.30, 0.34, 1.0 - k), 1.8, true)
			c.draw_arc(p, 6.0, 0.0, TAU, 24, Color("ff5a60"), 1.8, true)
