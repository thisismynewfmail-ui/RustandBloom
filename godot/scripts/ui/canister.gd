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
	# a cylinder of glass between two caps, and what little light there is in it
	var whole := r.grow_individual(6, 16, 6, 16)
	c.draw_rect(Rect2(whole.position + Vector2(4, 8), whole.size), Color(0, 0, 0, 0.30))
	UI.plate(c, "tube", whole)
	c.draw_rect(r.grow(-2.0), Color(0.0, 0.36, 0.28, 0.30))
	for i in 9:
		var f := fposmod(clock * (0.05 + 0.017 * (i % 4)) + i * 0.37, 1.0)
		var p := Vector2(r.position.x + w * (0.2 + 0.6 * fposmod(i * 0.618, 1.0)) + sin(clock * 1.3 + i) * 3.0, r.end.y - 8.0 - f * (h - 16.0))
		c.draw_circle(p, 1.4 + (i % 3) * 0.8, Color(0.6, 1.0, 0.9, 0.28 * sin(f * PI)), true, -1, true)
	var t := get_texture()
	for i in _room:
		var q := Rect2(r.position + Vector2(10, i * PX), Vector2(PX, PX))
		if i < inside.size():
			var e: Dictionary = inside[i]
			var grow := 1.0
			if i == inside.size() - 1 and pulse > 0.0:
				grow = 1.0 - pulse * pulse * 0.7
				c.draw_circle(q.get_center(), PX * (0.35 + 0.5 * (1.0 - pulse)), Color(0.4, 1.0, 0.85, 0.35 * pulse), true, -1, true)
			var b := Rect2(q.get_center() - q.size * grow * 0.5, q.size * grow)
			c.draw_texture_rect_region(t, b, Rect2(0, i * 120, 120, 120))
			if e["next"]:
				UI.brackets(c, q.grow(1), UI.AMBER, 10.0, 2.0)
		else:
			UI.icon(c, q.get_center(), "person", 26, Color(UI.GLOW, 0.13))
		if i > 0:
			# a hoop between one and the next
			c.draw_rect(Rect2(r.position.x - 4, q.position.y - 2.5, w + 8, 5), Color("2c2e35"))
			UI.hair(c, Rect2(r.position.x - 4, q.position.y - 2.5, w + 8, 1.2), Color("8d90a0"))
	# where the light catches it
	c.draw_rect(Rect2(r.position + Vector2(5, 6), Vector2(4, h - 12)), Color(0.8, 1, 0.95, 0.16))
	c.draw_rect(Rect2(r.position + Vector2(w - 9, 6), Vector2(2, h - 12)), Color(0.8, 1, 0.95, 0.09))
	UI.scan(c, r.grow(-1.0))
	var lid := Rect2(r.position.x - 9, r.position.y - 17, w + 18, 17)
	var foot := Rect2(r.position.x - 9, r.end.y, w + 18, 17)
	for q in [lid, foot]:
		UI.plate(c, "slab", q)
	UI.plate(c, "lamp_green" if creative else "lamp", Rect2(lid.position + Vector2(16, 7), Vector2(lid.size.x - 32, 3)))
	UI.beacon(c, Vector2(r.get_center().x, lid.position.y - 15), "bloom", 22, UI.ROSE if creative else Color(UI.ROSE, 0.5), 0.6 if creative else 0.2)
	for i in inside.size():
		if inside[i]["next"]:
			UI.over(c, Vector2(r.position.x - 17, r.position.y + (i + 0.5) * PX + 5), inside[i]["name"], 15, UI.GLOW, "label", 2)
	if creative:
		var s := "take in" if aim_kind == "person" else ("set down" if inside.size() > 0 else "")
		if s != "":
			Hud.cap(c, Rect2(r.position.x - 4, r.end.y + 26, 24, 23), Prefs.hint("capsule"), 13)
			UI.over(c, Vector2(r.position.x + 27, r.end.y + 43), s, 14, UI.TEXT, "label")
