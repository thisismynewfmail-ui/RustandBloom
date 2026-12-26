class_name Brass
extends RefCounted
## Brass, soot and lamplight: what the talk window is made of. The plates themselves are
## painted in Rust (`world/plate.rs`); here they are cut to size, screwed down and written on.

const CREAM := Color("f3e6c8")
const GOLD := Color("f8dba3")
const TAN := Color("a39a86")
const DIM := Color("7d7564")
const CYAN := Color("77cfd6")
const TEAL := Color("57d6ea")
const LEAF := Color("93c489")
const RED := Color("e8845e")
const INK := Color("0c0904")

static var _plates := {}
static var _fonts := {}


static func font(kind := "body") -> Font:
	if not _fonts.has(kind):
		var q: Array = {
			"body": ["Carlito-Regular", 0], "strong": ["Carlito-Bold", 0], "slant": ["Carlito-Italic", 0], "caps": ["Carlito-Bold", 1], "serif": ["Caladea-Bold", 2], "type": ["JetBrainsMono-Regular", 0],
		}[kind]
		var f := FontVariation.new()
		f.base_font = load("res://assets/fonts/%s.ttf" % q[0])
		f.spacing_glyph = q[1]
		_fonts[kind] = f
	return _fonts[kind]


static func plate(c: CanvasItem, kind: String, r: Rect2, tint := Color.WHITE) -> void:
	var w := maxf(roundf(r.size.x), 4.0)
	var h := maxf(roundf(r.size.y), 4.0)
	var k := "%s %d %d" % [kind, int(w), int(h)]
	if not _plates.has(k):
		# drawn once at the size it will be looked at, or twice that when it is small
		_plates[k] = BloomArt.plate(kind, w, h, 1.0 if w * h > 90000.0 else 2.0)
	c.draw_texture_rect(_plates[k], Rect2(r.position.round() - Vector2.ONE, Vector2(w + 2.0, h + 2.0)), false, tint)


static func width(s: String, px: int, kind := "body") -> float:
	return font(kind).get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x


## Written, with the shadow lamplight gives raised letters.
static func text(c: CanvasItem, p: Vector2, s: String, px := 15, col := CREAM, kind := "body", align := 0, wide := -1.0) -> void:
	var f := font(kind)
	if wide > 0.0 and width(s, px, kind) > wide:
		while s.length() > 1 and width(s + "...", px, kind) > wide:
			s = s.substr(0, s.length() - 1)
		s = s.strip_edges() + "..."
	var q := p
	if align != 0:
		q.x -= width(s, px, kind) * (0.5 if align == 1 else 1.0)
	c.draw_string(f, q + Vector2(0, 1.2), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color(0, 0, 0, 0.75 * col.a))
	c.draw_string(f, q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)


## A slotted screw.
static func screw(c: CanvasItem, p: Vector2, turn := -0.6, r := 5.0) -> void:
	c.draw_circle(p + Vector2(0, 1), r + 1.2, Color(0, 0, 0, 0.6), true, -1, true)
	c.draw_circle(p, r, Color("6b5128"), true, -1, true)
	c.draw_circle(p, r - 0.9, Color("c69a52"), true, -1, true)
	c.draw_circle(p + Vector2(-r, -r) * 0.22, r * 0.5, Color(1.0, 0.92, 0.70, 0.55), true, -1, true)
	var d := Vector2.from_angle(turn) * (r - 1.1)
	c.draw_line(p - d, p + d, Color("3a2a12"), 1.7, true)


## The line under a title: brass at the ends, going green in the middle, and gone at both.
static func rule(c: CanvasItem, a: Vector2, w: float) -> void:
	var n := 24
	var brass := Color("b09255")
	var green := Color("6a9a5c")
	for i in n:
		var t0 := float(i) / n
		var t1 := float(i + 1) / n
		var col := func(t: float) -> Color:
			var k := 1.0 - absf(t - 0.5) * 2.0
			return Color(brass.lerp(green, smoothstep(0.25, 0.95, k)), smoothstep(0.0, 0.16, k))
		var p := [a + Vector2(w * t0, -0.9), a + Vector2(w * t1, -0.9), a + Vector2(w * t1, 0.9), a + Vector2(w * t0, 0.9)]
		c.draw_polygon(PackedVector2Array(p), PackedColorArray([col.call(t0), col.call(t1), col.call(t1), col.call(t0)]))


## A thin bar with what is in it. `mid`: it can be less than nothing, and starts from the middle.
static func bar(c: CanvasItem, r: Rect2, v: float, col: Color, mid := false) -> void:
	plate(c, "track", r)
	var q := r.grow(-1.6)
	if mid:
		var x := q.get_center().x
		c.draw_line(Vector2(x, q.position.y), Vector2(x, q.end.y), Color("8d8260"), 1.0)
		var w := v * q.size.x * 0.5
		if absf(w) > 1.0:
			c.draw_style_box(UI.box(col, col.lightened(0.25), 1, 4), Rect2(minf(x, x + w), q.position.y, absf(w), q.size.y))
	elif v > 0.005:
		c.draw_style_box(UI.box(col, col.lightened(0.25), 1, 4), Rect2(q.position, Vector2(maxf(q.size.x * minf(v, 1.0), 3.0), q.size.y)))


## The frame of a window, with its name on it. Returns where the rest may be drawn.
static func window(c: CanvasItem, r: Rect2, icon: String, title: String) -> void:
	c.draw_style_box(UI.box(Color(0, 0, 0, 0.35), Color.TRANSPARENT, 0, 24, 14), r.grow(1))
	plate(c, "window", r)
	for p in [[Vector2(15, 15), -0.7], [Vector2(r.size.x - 15, 15), -0.3], [Vector2(15, r.size.y - 15), -0.75], [Vector2(r.size.x - 15, r.size.y - 15), -0.5]]:
		screw(c, r.position + p[0], p[1])
	UI.icon(c, r.position + Vector2(41, 27), icon, 22, Color("f6ead0"))
	text(c, r.position + Vector2(63, 33), title.to_upper(), 19, GOLD, "serif", 0, r.size.x - 130.0)
	rule(c, r.position + Vector2(24, 50), r.size.x - 48.0)
