class_name UI
extends RefCounted
## Enamel, rust and brass: the palette and brushes every screen is painted with.

const ENAMEL := Color("8388d8")
const PALE := Color("b9bdf4")
const DEEP := Color("4b4d9c")
const INK := Color("1a1528")
const RUST := Color("9c4e2a")
const RUST_DARK := Color("5a2a1b")
const BRASS := Color("dca94f")
const BLOOM := Color("f285ac")
const LEAF := Color("6fd05c")
const SUN := Color("ecd04e")
const BLOOD := Color("dd4238")
const SKY := Color("7fd0ee")
const PAPER := Color("f3ead6")
const NIGHT := Color("231e38")

static var _fonts := {}
static var _glyphs := {}
static var _boxes := {}


static func font(kind := "text") -> Font:
	if not _fonts.has(kind):
		var p: String = {"text": "Nunito-600", "bold": "Nunito-800", "round": "Fredoka-600", "light": "Fredoka-400", "title": "PirataOne"}[kind]
		_fonts[kind] = load("res://assets/fonts/%s.ttf" % p)
	return _fonts[kind]


static func glyph(n: String, px := 64) -> Texture2D:
	var k := "%s%d" % [n, px]
	if not _glyphs.has(k):
		_glyphs[k] = BloomArt.glyph(n, px)
	return _glyphs[k]


static func box(fill: Color, rim: Color, width: int, radius: int, shadow := 0) -> StyleBoxFlat:
	var k := [fill, rim, width, radius, shadow]
	if _boxes.has(k):
		return _boxes[k]
	var b := StyleBoxFlat.new()
	b.bg_color = fill
	b.border_color = rim
	b.set_border_width_all(width)
	b.set_corner_radius_all(radius)
	b.corner_detail = 10
	b.anti_aliasing = true
	if shadow > 0:
		b.shadow_color = Color(0, 0, 0, 0.42)
		b.shadow_size = shadow
		b.shadow_offset = Vector2(0, shadow * 0.4)
	_boxes[k] = b
	return b


## A plate of enamel in a rusted frame, held by brass rivets.
static func panel(c: CanvasItem, r: Rect2, radius := 18, tone := ENAMEL, rivets := true) -> void:
	c.draw_style_box(box(INK, INK, 0, radius + 4, 10), r.grow(4))
	c.draw_style_box(box(RUST, RUST_DARK, 2, radius + 2), r.grow(2))
	c.draw_style_box(box(Color.TRANSPARENT, BRASS.darkened(0.12), 1, radius + 1), r.grow(0.5))
	var q := r.grow(-4)
	c.draw_style_box(box(tone, INK, 2, radius - 3), q)
	# light falls from above
	var top := Rect2(q.position + Vector2(3, 3), Vector2(q.size.x - 6, minf(q.size.y * 0.42, 60)))
	c.draw_style_box(box(Color(1, 1, 1, 0.13), Color.TRANSPARENT, 0, maxi(radius - 6, 2)), top)
	if rivets:
		for p in [Vector2(0, 0), Vector2(1, 0), Vector2(0, 1), Vector2(1, 1)]:
			rivet(c, r.position + r.size * p + (Vector2(0.5, 0.5) - p) * 2.0 * (radius * 0.42))


static func rivet(c: CanvasItem, p: Vector2, r := 3.6) -> void:
	c.draw_circle(p, r + 1.4, INK, true, -1, true)
	c.draw_circle(p, r, BRASS, true, -1, true)
	c.draw_circle(p + Vector2(-r, -r) * 0.28, r * 0.4, Color(1, 0.95, 0.8, 0.9), true, -1, true)


## A sunken field: where things are kept or written.
static func well(c: CanvasItem, r: Rect2, radius := 10, tone := DEEP) -> void:
	c.draw_style_box(box(tone.darkened(0.25), INK, 2, radius), r)
	c.draw_style_box(box(Color(0, 0, 0, 0.16), Color.TRANSPARENT, 0, radius - 2), Rect2(r.position + Vector2(2, 2), Vector2(r.size.x - 4, 7)))


static func pill(c: CanvasItem, r: Rect2, tone := DEEP) -> void:
	var k := int(r.size.y * 0.5)
	c.draw_style_box(box(INK, INK, 0, k + 3, 5), r.grow(3))
	c.draw_style_box(box(tone, RUST, 2, k), r)
	c.draw_style_box(box(Color(1, 1, 1, 0.14), Color.TRANSPARENT, 0, int(k * 0.6)), Rect2(r.position + Vector2(6, 3), Vector2(r.size.x - 12, r.size.y * 0.34)))


static func text(c: CanvasItem, p: Vector2, s: String, size := 16, col := PAPER, kind := "text", align := 0, width := -1.0) -> void:
	var f := font(kind)
	var a: HorizontalAlignment = [HORIZONTAL_ALIGNMENT_LEFT, HORIZONTAL_ALIGNMENT_CENTER, HORIZONTAL_ALIGNMENT_RIGHT][align]
	var q := p
	if align != 0 and width < 0.0:
		var w := f.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
		q.x -= w * (0.5 if align == 1 else 1.0)
		a = HORIZONTAL_ALIGNMENT_LEFT
	c.draw_string_outline(f, q, s, a, width, size, maxi(3, size / 5), Color(INK, col.a))
	c.draw_string(f, q, s, a, width, size, col)


## (`back` is the arrow, turned round.)
static func icon(c: CanvasItem, p: Vector2, n: String, px: float, tint := Color.WHITE) -> void:
	var r := Rect2(p - Vector2(px, px) * 0.5, Vector2(px, px))
	if n == "back":
		r.size.x = -px
	c.draw_texture_rect(glyph("arrow" if n == "back" else n), r, false, tint)


## Green when all is well, through yellow, to red.
static func mood(v: float) -> Color:
	return BLOOD.lerp(SUN, clampf(v / 0.45, 0, 1)) if v < 0.45 else SUN.lerp(LEAF, clampf((v - 0.45) / 0.35, 0, 1))


## A glass tube with something in it.
static func tube(c: CanvasItem, r: Rect2, v: float, col: Color) -> void:
	var k := int(r.size.y * 0.5)
	c.draw_style_box(box(NIGHT, INK, 2, k), r)
	var q := r.grow(-3)
	q.size.x = maxf(q.size.x * clampf(v, 0, 1), 0)
	if q.size.x > 2.0:
		c.draw_style_box(box(col, Color.TRANSPARENT, 0, maxi(k - 3, 1)), q)
		c.draw_style_box(box(Color(1, 1, 1, 0.3), Color.TRANSPARENT, 0, 2), Rect2(q.position + Vector2(2, 1), Vector2(maxf(q.size.x - 4, 0), q.size.y * 0.3)))


static func arc(c: CanvasItem, p: Vector2, r: float, from: float, to: float, w: float, col: Color) -> void:
	c.draw_arc(p, r, from, to, maxi(6, int(absf(to - from) * r / 5.0)), col, w, true)


## A round enamel button face.
static func button(c: CanvasItem, p: Vector2, r: float, glyph_name: String, on := false, hot := false, tone := ENAMEL) -> void:
	c.draw_circle(p + Vector2(0, 2), r + 5, Color(0, 0, 0, 0.35), true, -1, true)
	c.draw_circle(p, r + 4, INK, true, -1, true)
	c.draw_circle(p, r + 2.6, RUST, true, -1, true)
	c.draw_circle(p, r + 0.6, BRASS.darkened(0.1), true, -1, true)
	var face := LEAF if on else (PALE if hot else tone)
	c.draw_circle(p, r - 0.8, face.darkened(0.18), true, -1, true)
	c.draw_circle(p - Vector2(0, r * 0.08), r * 0.88, face, true, -1, true)
	c.draw_circle(p - Vector2(0, r * 0.42), r * 0.46, Color(1, 1, 1, 0.16), true, -1, true)
	icon(c, p, glyph_name, r * 1.45, Color("d8ffd0") if on else Color("dfe2ff"))


static func slot(c: CanvasItem, r: Rect2, on := false, hot := false) -> void:
	c.draw_style_box(box(NIGHT if not hot else DEEP, BRASS if on else INK, 3 if on else 2, 9), r)
	c.draw_style_box(box(Color(1, 1, 1, 0.05), Color.TRANSPARENT, 0, 6), Rect2(r.position + Vector2(4, 4), Vector2(r.size.x - 8, r.size.y * 0.4)))


const GRADES := [Color("8fe07a"), Color("cfe07a"), Color("e8c95a"), Color("e8925a"), Color("d85a4a")]

## What is in a slot: its picture, how many, and what state it is in.
static func stack(c: CanvasItem, r: Rect2, s: Variant, world: Object, dim := false) -> void:
	if not s is Dictionary:
		return
	var t: Texture2D = world.icon(s["id"], s.get("look", 0))
	if t:
		var k := minf(r.size.x, r.size.y) * 0.80
		c.draw_texture_rect(t, Rect2(r.get_center() - Vector2(k, k) * 0.5, Vector2(k, k)), false, Color(1, 1, 1, 0.4 if dim else 1.0))
	if s["n"] > 1:
		text(c, r.end - Vector2(5, 5), str(s["n"]), int(r.size.y * 0.30), PAPER, "bold", 2)
	if s["max"] == 1:
		c.draw_circle(r.position + Vector2(r.size.x - 9, 9), 4.4, INK, true, -1, true)
		c.draw_circle(r.position + Vector2(r.size.x - 9, 9), 3.0, GRADES[clampi(s["q"] - 1, 0, 4)], true, -1, true)
	if s.get("stolen", false):
		icon(c, r.position + Vector2(10, 11), "hand", 15, BLOOM)


## The card that explains a thing.
static func card(c: CanvasItem, at: Vector2, s: Dictionary, extra := "") -> void:
	var view := c.get_viewport_rect().size
	var lines := []
	if s.get("info", "") != "":
		lines.append(s["info"])
	if extra != "":
		lines.append(extra)
	lines.append("%s, worth %.1f, %.1f kg" % [s["kind"], s["value"], s["weight"]])
	var w := font("round").get_string_size(s["name"], HORIZONTAL_ALIGNMENT_LEFT, -1, 18).x
	for l in lines:
		w = maxf(w, font().get_string_size(l, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x)
	var r := Rect2(at + Vector2(18, 14), Vector2(w + 28, 38 + 19 * lines.size()))
	r.position = r.position.min(view - r.size - Vector2(12, 12)).max(Vector2(10, 10))
	panel(c, r, 10, NIGHT, false)
	text(c, r.position + Vector2(14, 25), String(s["name"]).capitalize(), 18, BRASS, "round")
	for i in lines.size():
		text(c, r.position + Vector2(14, 45 + 19 * i), lines[i], 14, PALE)


static func wrap(s: String, size: int, width: float, kind := "text") -> PackedStringArray:
	var f := font(kind)
	var out := PackedStringArray()
	for para in s.split("\n"):
		var line := ""
		for w in para.split(" "):
			var t := w if line == "" else line + " " + w
			if f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x > width and line != "":
				out.append(line)
				line = w
			else:
				line = t
		out.append(line)
	return out


## Flowers push through the metal at a corner.
static func sprig(c: CanvasItem, p: Vector2, flip := 1.0, scale := 1.0) -> void:
	var g := Color("4f8a4a")
	var last := p
	for i in 6:
		var q := p + Vector2(flip * (i + 1) * 9.0, -sin((i + 1) * 0.55) * 13.0) * scale
		c.draw_line(last, q, INK, 5.0 * scale, true)
		c.draw_line(last, q, g, 2.6 * scale, true)
		if i % 2 == 1:
			c.draw_circle(q + Vector2(0, 5) * scale, 3.4 * scale, g.lightened(0.15), true, -1, true)
		last = q
	for i in 5:
		var a := i * TAU / 5.0
		c.draw_circle(last + Vector2(cos(a), sin(a)) * 5.0 * scale, 4.0 * scale, BLOOM, true, -1, true)
	c.draw_circle(last, 3.0 * scale, SUN, true, -1, true)
