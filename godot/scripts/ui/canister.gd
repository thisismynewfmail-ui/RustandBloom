class_name Canister
extends SubViewport
## The glass jar at the edge of the picture, and whoever is in it. The people themselves
## hang on a shelf far under the ground (`cast.rs`, `SHELF`); this is the only eye down there.

const SHELF := Vector3(0, -600, 0)
const GAP := 2.1
const PX := 66.0

var world: BloomWorld
var game: Node
var inside := []
var pulse := 0.0
var _eye := Camera3D.new()
var _t := 0.0
var _open := 0.0
var _room: int = BloomWorld.canister_room()


func _init() -> void:
	size = Vector2i(120, 120 * _room)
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


## Is there anything to show, and how far has it slid in? 0..1
func shown() -> float:
	return _open


func step(dt: float, creative: bool) -> void:
	_t -= dt
	pulse = maxf(pulse - dt * 1.6, 0.0)
	if _t <= 0.0:
		_t = 0.2
		var v: Array = world.canister()
		if v.size() > inside.size():
			pulse = 1.0
		inside = v
	_open = move_toward(_open, 1.0 if creative or inside.size() > 0 else 0.0, dt * 4.0)
	render_target_update_mode = SubViewport.UPDATE_ALWAYS if _open > 0.0 and inside.size() > 0 else SubViewport.UPDATE_DISABLED


## Draw it on `c` with its right edge at `x` and its middle at `y`.
func paint(c: CanvasItem, x: float, y: float, clock: float, aim_kind: String, creative: bool) -> void:
	var k := 1.0 - pow(1.0 - _open, 3.0)
	var w := PX + 20.0
	var h := PX * _room
	var r := Rect2(x - w + (1.0 - k) * (w + 60.0), y - h * 0.5, w, h)
	# the glass, and what little light there is in it
	c.draw_style_box(UI.box(UI.INK, UI.INK, 0, 26, 9), r.grow(5))
	c.draw_style_box(UI.box(Color("16302f"), UI.RUST, 3, 24), r.grow(3))
	c.draw_style_box(UI.box(Color(0.35, 0.85, 0.75, 0.16), Color.TRANSPARENT, 0, 20), r.grow(-3))
	for i in 9:
		var f := fposmod(clock * (0.05 + 0.017 * (i % 4)) + i * 0.37, 1.0)
		var p := Vector2(r.position.x + w * (0.2 + 0.6 * fposmod(i * 0.618, 1.0)) + sin(clock * 1.3 + i) * 3.0, r.end.y - 8.0 - f * (h - 16.0))
		c.draw_circle(p, 1.4 + (i % 3) * 0.8, Color(0.7, 1.0, 0.93, 0.28 * sin(f * PI)), true, -1, true)
	var t := get_texture()
	for i in _room:
		var q := Rect2(r.position + Vector2(10, i * PX), Vector2(PX, PX))
		if i < inside.size():
			var e: Dictionary = inside[i]
			var grow := 1.0
			if i == inside.size() - 1 and pulse > 0.0:
				grow = 1.0 - pulse * pulse * 0.7
				c.draw_circle(q.get_center(), PX * (0.35 + 0.5 * (1.0 - pulse)), Color(0.7, 1.0, 0.9, 0.35 * pulse), true, -1, true)
			var b := Rect2(q.get_center() - q.size * grow * 0.5, q.size * grow)
			c.draw_texture_rect_region(t, b, Rect2(0, i * 120, 120, 120))
			if e["next"]:
				c.draw_style_box(UI.box(Color.TRANSPARENT, UI.BRASS, 2, 14), q.grow(2))
		if i > 0:
			# a brass ring between one and the next
			c.draw_rect(Rect2(r.position.x + 3, q.position.y - 1.5, w - 6, 3), Color(UI.BRASS.darkened(0.25), 0.7))
			UI.rivet(c, Vector2(r.position.x + 5, q.position.y), 1.8)
			UI.rivet(c, Vector2(r.end.x - 5, q.position.y), 1.8)
	# where the light catches it
	c.draw_style_box(UI.box(Color(1, 1, 1, 0.17), Color.TRANSPARENT, 0, 4), Rect2(r.position + Vector2(7, 18), Vector2(5, h - 60)))
	c.draw_style_box(UI.box(Color(1, 1, 1, 0.09), Color.TRANSPARENT, 0, 3), Rect2(r.position + Vector2(w - 12, 40), Vector2(3, h - 110)))
	for p in [r.position.y - 13, r.end.y - 5]:
		var cap := Rect2(r.position.x - 7, p, w + 14, 18)
		c.draw_style_box(UI.box(UI.BRASS.darkened(0.12), UI.INK, 2, 7, 3), cap)
		c.draw_style_box(UI.box(Color(1, 1, 1, 0.25), Color.TRANSPARENT, 0, 3), Rect2(cap.position + Vector2(5, 3), Vector2(cap.size.x - 10, 4)))
		UI.rivet(c, cap.position + Vector2(9, 9), 2.4)
		UI.rivet(c, cap.position + Vector2(cap.size.x - 9, 9), 2.4)
	UI.icon(c, Vector2(r.get_center().x, r.position.y - 24), "bloom", 30, Color.WHITE if creative else Color(1, 1, 1, 0.5))
	for i in inside.size():
		if inside[i]["next"]:
			UI.text(c, Vector2(r.position.x - 14, r.position.y + (i + 0.5) * PX + 5), inside[i]["name"], 16, UI.PAPER, "round", 2)
	if creative:
		var s := "take in" if aim_kind == "person" else ("set down" if inside.size() > 0 else "")
		if s != "":
			var key := Prefs.hint("capsule")
			var b := Rect2(r.position.x - 4, r.end.y + 20, 24, 22)
			c.draw_style_box(UI.box(UI.PAPER, UI.INK, 2, 6, 2), b)
			c.draw_string(UI.font("bold"), b.position + Vector2(0, 16), key, HORIZONTAL_ALIGNMENT_CENTER, b.size.x, 13, UI.INK)
			UI.text(c, Vector2(b.end.x + 6, b.position.y + 17), s, 14, UI.PAPER, "bold")
