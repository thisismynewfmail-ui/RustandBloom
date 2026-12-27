class_name Canister
extends SubViewport
## The tray of capsules at the right edge of the picture, while creative mode is on, and whoever
## is in them. The people themselves hang on a shelf far under the ground (`cast.rs`, `SHELF`);
## this is the only eye down there.

const SHELF := Vector3(0, -600, 0)
const GAP := 2.1
const CELL := 160  # pixels for each of them
const SIZE := Vector2(109, 263)
const FACE := 0.72  # how much of them is shown, in metres: the head and the shoulders

var world: BloomWorld
var inside := []
var pulse := 0.0
var panes: Array[Hud.Pane] = []  # the tray, and the faces on it
var _eye := Camera3D.new()
var _t := 0.0
var _open := 0.0
var _aimed := ""
var _dolls := []  # the figure of each of them
var _room: int = BloomWorld.canister_room()


func _init() -> void:
	size = Vector2i(CELL, CELL * _room)
	transparent_bg = true
	msaa_3d = Viewport.MSAA_4X
	positional_shadow_atlas_size = 0
	render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_eye)
	_eye.projection = Camera3D.PROJECTION_ORTHOGONAL
	_eye.keep_aspect = Camera3D.KEEP_HEIGHT
	_eye.size = GAP * _room
	_eye.near = 0.05
	_eye.far = 12.0
	_eye.cull_mask = 16
	_eye.position = SHELF + Vector3(0, -GAP * (_room - 1) * 0.5, 4.0)
	var env := Environment.new()
	env.background_mode = Environment.BG_CLEAR_COLOR
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	_eye.environment = env
	for paint: Callable in [_paint_tray, _paint_faces]:
		panes.append(Hud.Pane.new(paint))


## How far it has slid in, 0..1. It is there in creative mode and at no other time, whoever is
## still inside.
func shown() -> float:
	return _open


func step(dt: float, creative: bool) -> void:
	pulse = maxf(pulse - dt * 1.6, 0.0)
	var out := _open > 0.0
	_open = move_toward(_open, 1.0 if creative else 0.0, dt * 4.0)
	if _open > 0.0:
		_t -= dt
		if _t <= 0.0 or not out:
			_t = 0.2
			var v: Array = world.canister()
			if out and v.size() > inside.size():
				pulse = 1.0
			inside = v
			_find()
	var eye := SubViewport.UPDATE_ALWAYS if _open > 0.0 and inside.size() > 0 else SubViewport.UPDATE_DISABLED
	if eye != render_target_update_mode:
		render_target_update_mode = eye


## Whose figure is whose: down there they hang one under another, in the order they came.
func _find() -> void:
	_dolls.clear()
	_dolls.resize(inside.size())
	if inside.is_empty():
		return
	for n in world.get_children():
		if n is Node3D and n.position.y < SHELF.y and n.visible:
			var i := int((SHELF.y - n.position.y) / GAP)
			if i < _dolls.size():
				_dolls[i] = n


## Hang it with its upper left corner at `p`. `aimed`: what sort of thing is looked at. `there`: is
## there a page for it to be on?
func arrange(p: Vector2, aimed: String, there: bool) -> void:
	_aimed = aimed
	var k := 1.0 - pow(1.0 - _open, 3.0)
	for c in panes:
		c.visible = there and _open > 0.0
		c.hang(p + Vector2((1.0 - k) * 170.0, 0))
	if there and _open > 0.0:
		panes[0].keep([inside.map(func(e: Dictionary) -> Array: return [e["id"], e["next"]]), _what()])
		# (they turn about in there, and never hold still)
		if inside.size() > 0:
			panes[1].queue_redraw()
		else:
			panes[1].visible = false


func _cell(i: int) -> Rect2:
	return UI.snap(Rect2(Vector2(9.0, 29.0 + i * 33.0), Vector2(91, 30)))


func _paint_tray(c: Hud.Pane) -> void:
	var r := UI.snap(Rect2(Vector2.ZERO, SIZE))
	Hud.shade(c, r.grow(-2.0))
	UI.plate(c, "panel", r)
	UI.emblem(c, Vector2(15.4, 15.0), "capsule", 13.0)
	UI.emboss(c, Vector2(25.0, 18.6), "CAPSULES", 10, 0, 81.0)
	for i in _room:
		var q := _cell(i)
		if i >= inside.size():
			_empty(c, q)
			continue
		UI.plate(c, "cell", q)
		UI.text(c, q.position + Vector2(36.0, 19.2), inside[i]["name"], 11, UI.GLOW if inside[i]["next"] else UI.DIM, "label", 0, 52.0)
	# what the key would do just now
	var v := UI.flow(_what(), 11, SIZE.x - 14.0)
	for i in mini(v.size(), 2):
		UI.text(c, Vector2(r.get_center().x, r.end.y - 18.0 + i * 12.5 - (0.0 if v.size() > 1 else -5.0)), v[i], 11, UI.SILVER, "text", 1)


## A place with nobody in it: black glass, and a disc turned shut.
static func _empty(c: Hud.Pane, q: Rect2) -> void:
	c.draw_rect(q, Color("060709"))
	Hud.ramp(c, q.grow(-1.0), Color("0d0e12"), Color("121318"))
	UI.hair(c, Rect2(q.position.x, q.end.y - 1.0, q.size.x, 1.0), Color("3a3c44"))
	var m := q.get_center()
	c.draw_circle(m, 7.6, Color("08090b"), true, -1, true)
	c.draw_circle(m, 6.6, Color("202227"), true, -1, true)
	c.draw_line(m + Vector2(-4.6, 4.6), m + Vector2(4.6, -4.6), Color("0a0b0d"), 1.8, true)


## The head and shoulders of whoever it is, wherever they have floated to.
func _paint_faces(c: Hud.Pane) -> void:
	var t := get_texture()
	var dot := CELL / GAP
	for i in inside.size():
		var e: Dictionary = inside[i]
		var q := _cell(i)
		var f := Rect2(q.position + Vector2(1, 1), Vector2(30, 28))
		var head := SHELF + Vector3(0, -GAP * i + e["tall"] * 0.33, 0)
		if i < _dolls.size() and is_instance_valid(_dolls[i]):
			head = _dolls[i].transform * Vector3(0, e["tall"] * 0.82, 0)
		var at := Vector2(CELL * 0.5 + (head.x - SHELF.x) * dot, (SHELF.y + GAP * 0.5 - head.y) * dot)
		var span := Vector2(FACE * f.size.x / f.size.y, FACE) * dot
		at.y = clampf(at.y, i * CELL + span.y * 0.5, (i + 1) * CELL - span.y * 0.5)
		var grow := 1.0
		if i == inside.size() - 1 and pulse > 0.0:
			grow = 1.0 - pulse * pulse * 0.7
			UI.aura(c, q.grow(14.0 * pulse), Color(UI.GLOW, 0.9 * pulse))
		Hud.ramp(c, f, Color("0a5a4c"), Color("032a24"))
		c.draw_texture_rect_region(t, Rect2(f.get_center() - f.size * grow * 0.5, f.size * grow), Rect2(at - span * 0.5, span))
		UI.scan(c, f, 0.8)
		if e["next"]:
			UI.frame(c, q, UI.AMBER, 1.5)


func _what() -> String:
	var what := "look at someone to catch them"
	if _aimed == "person":
		what = "catch them" if inside.size() < _room else "they are all full"
	elif inside.size() > 0:
		what = "set %s down" % _next()
	return "%s  %s" % [Prefs.hint("capsule"), what]


func _next() -> String:
	for e: Dictionary in inside:
		if e["next"]:
			return e["name"]
	return ""
