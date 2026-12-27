class_name UI
extends RefCounted
## Gunmetal, black glass and green light: the palette and the brushes everything is painted with.
## The metal is worked out in Rust (`world/plate.rs`), and so are the pictograms
## (`world/glyph.rs`); here they are cut to size, laid down and lit.

# light on a screen: what matters, what is read, what is said quietly, what is hardly there
const GLOW := Color("04fac0")
const TEXT := Color("6fe9c2")
const DIM := Color("35a485")
const FAINT := Color("1a5c4b")
# green glass
const CARD := Color("00402f")
const CARD_LOW := Color("00271d")
const CARD_HIGH := Color("005c44")
const EDGE := Color("0a7f5d")
# metal, and the letters on it
const SILVER := Color("d3dae2")
const STEEL := Color("9396a5")
const IRON := Color("4a4d58")
const BLACK := Color("000000")
const ROW := Color("1a1b27")
const ROW_LOW := Color("12131c")
# signals: look here, trouble, chosen, fondness
const AMBER := Color("ffa42e")
const EMBER := Color("7c4310")
const RED := Color("ff3a5e")
const WINE := Color("4a0416")
const ICE := Color("9adcf2")
const ROSE := Color("ff8db4")
# an old terminal
const CYAN := Color("8ceaff")
const WIRE := Color("3aa8ff")

## How thick a window's frame is: left, above, right beside the title, below, right under it.
## (`FRAME` in `plate.rs`)
const FRAME := [20.0, 16.0, 44.0, 14.0, 20.0]
const GAP := 3.0  # between two slots

static var k := 1.0  # pixels to the unit

static var _fonts := {}
static var _glyphs := {}
static var _plates := {}
static var _frames := {}
static var _shadows := {}
static var _scan: Texture2D
static var _wide := {}
static var _aura: Texture2D
static var _cards := {}


## To be called before anything is drawn: what is drawn next will be looked at in this many
## pixels.
static func tune(c: CanvasItem) -> void:
	var s: float = clampf(c.get_viewport().get_final_transform().get_scale().x, 0.5, 4.0)
	if absf(s - k) > 0.001 or _plates.size() > 900 or _glyphs.size() > 1200:
		k = s
		_plates.clear()
		_glyphs.clear()
		_frames.clear()


## The same rectangle with its edges between two pixels.
static func snap(r: Rect2) -> Rect2:
	var a := (r.position * k).round() / k
	return Rect2(a, ((r.end * k).round() / k) - a)


# ------------------------------------------------------------- letters

## `text` to read, `bold` for what stands out in it, `label` for names of things, keys and
## numbers, `head` for titles, `mono` for what a machine says.
static func font(kind := "text") -> Font:
	if not _fonts.has(kind):
		var q: Array = {
			"text": ["BarlowSemiCondensed-Medium", 0, 0.0], "bold": ["BarlowSemiCondensed-SemiBold", 0, 0.0], "label": ["Signal", 0, 0.35], "head": ["Michroma", 0, 1.35], "mono": ["Terminal", 0, 0.0],
		}[kind]
		var f := FontVariation.new()
		f.base_font = load("res://assets/fonts/%s.ttf" % q[0])
		f.spacing_glyph = q[1]
		f.variation_embolden = q[2]
		_fonts[kind] = f
	return _fonts[kind]


static func width(s: String, px: int, kind := "text") -> float:
	return font(kind).get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x


## As much of it as there is room for.
static func fit(s: String, px: int, kind: String, wide: float) -> String:
	if wide <= 0.0 or width(s, px, kind) <= wide:
		return s
	var key := "%s|%d|%s|%d" % [s, px, kind, int(wide)]
	if not _wide.has(key):
		if _wide.size() > 800:
			_wide.clear()
		var t := s
		while t.length() > 1 and width(t + "...", px, kind) > wide:
			t = t.left(-1)
		_wide[key] = t.strip_edges() + "..."
	return _wide[key]


static func _from(p: Vector2, s: String, px: int, kind: String, align: int) -> Vector2:
	return p if align == 0 else Vector2(p.x - width(s, px, kind) * (0.5 if align == 1 else 1.0), p.y)


## Written on a screen. `align`: from `p` on (0), round it (1), up to it (2).
static func text(c: CanvasItem, p: Vector2, s: String, px := 16, col := TEXT, kind := "text", align := 0, wide := -1.0) -> void:
	s = fit(s, px, kind, wide)
	c.draw_string(font(kind), _from(p, s, px, kind, align), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)


## Written on a screen and bright enough to shine a little.
static func lit(c: CanvasItem, p: Vector2, s: String, px := 18, col := GLOW, kind := "label", align := 0, wide := -1.0) -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 8, Color(col, col.a * 0.10))
	c.draw_string_outline(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 4, Color(col, col.a * 0.14))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)


## Written over the world, where anything may be behind it.
static func over(c: CanvasItem, p: Vector2, s: String, px := 16, col := TEXT, kind := "text", align := 0, wide := -1.0) -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q + Vector2(0, 1), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, maxi(px / 4, 4), Color(0.0, 0.03, 0.03, 0.82 * col.a))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)


## Pale letters standing up out of metal.
static func emboss(c: CanvasItem, p: Vector2, s: String, px := 15, align := 0, wide := -1.0, col := SILVER, kind := "head") -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q + Vector2(0.6, 1.2), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 4, Color(0.05, 0.05, 0.08, 0.85 * col.a))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)


## The same, reading upwards from `p`.
static func upright(c: CanvasItem, p: Vector2, s: String, px := 15) -> void:
	c.draw_set_transform(p, -PI * 0.5)
	emboss(c, Vector2.ZERO, s, px)
	c.draw_set_transform(Vector2.ZERO)


static func flow(s: String, px: int, wide: float, kind := "text") -> PackedStringArray:
	var f := font(kind)
	var out := PackedStringArray()
	for para in s.split("\n"):
		var line := ""
		for w in para.split(" "):
			var t := w if line == "" else line + " " + w
			if f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x > wide and line != "":
				out.append(line)
				line = w
			else:
				line = t
		out.append(line)
	return out


# ------------------------------------------------------------- pictograms

static func glyph(n: String, px: int, how := 0) -> Texture2D:
	var key := "%s %d %d" % [n, px, how]
	if not _glyphs.has(key):
		_glyphs[key] = BloomArt.glyph(n, px, how)
	return _glyphs[key]


static func _glyph_at(c: CanvasItem, p: Vector2, n: String, px: float, how: int, tint: Color) -> void:
	# (`back` is the arrow, turned round)
	var q := clampi(roundi(px * k), 6, 512)
	var s := q / k
	var r := Rect2(((p - Vector2(s, s) * 0.5) * k).round() / k, Vector2(s, s))
	if n == "back":
		r.size.x = -s
	c.draw_texture_rect(glyph("arrow" if n == "back" else n, q, how), r, false, tint)


## Flat, on glass.
static func icon(c: CanvasItem, p: Vector2, n: String, px: float, tint := GLOW) -> void:
	_glyph_at(c, p, n, px, 0, tint)


## Flat, and shining.
static func beacon(c: CanvasItem, p: Vector2, n: String, px: float, tint := GLOW, glow := 0.7) -> void:
	_glyph_at(c, p, n, px * 1.5, 2, Color(tint, tint.a * glow))
	_glyph_at(c, p, n, px, 0, tint)


## Milled out of metal.
static func stamp(c: CanvasItem, p: Vector2, n: String, px: float, tint := Color.WHITE) -> void:
	_glyph_at(c, p, n, px * 1.2, 1, tint)


# ------------------------------------------------------------- metal and glass

## A plate by its name in `plate.rs`. `cast`: the size it is made at, when it is shown larger or
## smaller than that for a moment.
static func plate(c: CanvasItem, kind: String, r: Rect2, t := 0.0, tint := Color.WHITE, cast := Vector2.ZERO) -> void:
	var q := snap(r)
	if q.size.x < 1.0 or q.size.y < 1.0:
		return
	c.draw_texture_rect(_made(kind, cast if cast != Vector2.ZERO else q.size, t), q, false, tint)


static func _made(kind: String, s: Vector2, t: float) -> Texture2D:
	var key := "%s %d %d %d" % [kind, roundi(s.x * k), roundi(s.y * k), roundi(t)]
	if not _plates.has(key):
		_plates[key] = BloomArt.plate(kind, s.x, s.y, t, k)
	return _plates[key]


## What something throws on whatever is behind it, `far` across.
static func shadow(c: CanvasItem, r: Rect2, far := 12, a := 0.55) -> void:
	var key := "%d %.2f" % [far, a]
	if not _shadows.has(key):
		var b := StyleBoxFlat.new()
		b.bg_color = Color(0, 0, 0, a)
		b.shadow_color = Color(0, 0, 0, a)
		b.shadow_size = far
		b.shadow_offset = Vector2(far * 0.12, far * 0.36)
		_shadows[key] = b
	c.draw_style_box(_shadows[key], r.grow(-2.0))


## The black glass of a screen.
static func glass(c: CanvasItem, r: Rect2, tone := BLACK) -> void:
	c.draw_rect(r, tone)
	scan(c, r)


## The lines a picture tube draws in.
static func scan(c: CanvasItem, r: Rect2, a := 1.0) -> void:
	if _scan == null:
		var i := Image.create(1, 3, false, Image.FORMAT_RGBA8)
		i.set_pixel(0, 0, Color(0.0, 1.0, 0.75, 0.020))
		i.set_pixel(0, 1, Color(0.0, 1.0, 0.75, 0.030))
		i.set_pixel(0, 2, Color(0.0, 0.0, 0.0, 0.22))
		_scan = ImageTexture.create_from_image(i)
	c.draw_texture_rect(_scan, r, true, Color(1, 1, 1, a))


## A card of green glass: where something is written.
static func card(c: CanvasItem, r: Rect2, tone := CARD, edge := Color.TRANSPARENT) -> void:
	r = snap(r)
	c.draw_rect(r, tone)
	# the glass is a little thicker towards the upper left
	hair(c, Rect2(r.position, Vector2(r.size.x, 1.5)), Color(0, 0, 0, 0.28))
	hair(c, Rect2(r.position, Vector2(1.5, r.size.y)), Color(0, 0, 0, 0.28))
	hair(c, Rect2(r.position.x, r.end.y - 1.0, r.size.x, 1.0), Color(0.0, 1.0, 0.7, 0.10))
	if edge.a > 0.0:
		frame(c, r, edge, 1.0)


## The strip along the top of a screen that says what is going on.
static func prompt(c: CanvasItem, r: Rect2, s: String, col := GLOW, px := 16) -> void:
	card(c, r)
	var y := r.get_center().y + px * 0.36
	c.draw_polyline(PackedVector2Array([Vector2(r.position.x + 10, y - px * 0.62), Vector2(r.position.x + 15, y - px * 0.34), Vector2(r.position.x + 10, y - px * 0.06)]), col, 2.0)
	lit(c, Vector2(r.position.x + 22, y), s, px, col, "label", 0, r.size.x - 32)


## A thin line, never thinner than a pixel and never between two of them.
static func hair(c: CanvasItem, r: Rect2, col: Color) -> void:
	var a := (r.position * k).round()
	c.draw_rect(Rect2(a / k, ((r.end * k).round() - a).max(Vector2.ONE) / k), col)


## Only an outline, drawn inside the edge.
static func frame(c: CanvasItem, r: Rect2, col: Color, w := 1.0) -> void:
	r = snap(r)
	w = maxf(roundf(w * k), 1.0) / k
	c.draw_rect(Rect2(r.position, Vector2(r.size.x, w)), col)
	c.draw_rect(Rect2(r.position.x, r.end.y - w, r.size.x, w), col)
	c.draw_rect(Rect2(r.position.x, r.position.y + w, w, r.size.y - 2.0 * w), col)
	c.draw_rect(Rect2(r.end.x - w, r.position.y + w, w, r.size.y - 2.0 * w), col)


## A corner at each corner: what is being looked at.
static func brackets(c: CanvasItem, r: Rect2, col := GLOW, arm := 10.0, w := 2.0) -> void:
	r = snap(r)
	w = maxf(roundf(w * k), 1.0) / k
	arm = roundf(minf(arm, minf(r.size.x, r.size.y) * 0.4) * k) / k
	for x in 2:
		for y in 2:
			var p := r.position + r.size * Vector2(x, y)
			var d := Vector2(1 - 2 * x, 1 - 2 * y)
			c.draw_rect(Rect2(p, Vector2(arm * d.x, w * d.y)).abs(), col)
			c.draw_rect(Rect2(p + Vector2(0, w * d.y), Vector2(w * d.x, (arm - w) * d.y)).abs(), col)


## Black glass let into metal, for a number or somewhere to write.
static func inset(c: CanvasItem, r: Rect2, edge := Color("4a4d58")) -> void:
	r = snap(r)
	c.draw_rect(r.grow(1.2), Color(edge.darkened(0.55), 1.0))
	hair(c, Rect2(r.position.x, r.end.y, r.size.x + 1.2, 1.2), edge)
	hair(c, Rect2(r.end.x, r.position.y, 1.2, r.size.y + 1.2), edge)
	c.draw_rect(r, BLACK)


## The frame of a window over its black glass. Its title reads upwards on the right; the key that
## closes it goes above that. Returns the glass one may draw on.
static func window(c: CanvasItem, r: Rect2, title: String, icon_name := "", lamp := "lamp", bright := 1.0) -> Rect2:
	r = snap(r)
	title = title.to_upper()
	var px := 15
	var reach := minf(width(title, px, "head") + (84.0 if icon_name != "" else 70.0) + 14.0, r.size.y - 60.0)
	shadow(c, r, 22)
	glass(c, Rect2(r.position + Vector2(FRAME[0] - 2.0, FRAME[1] - 2.0), r.size - Vector2(FRAME[0] + FRAME[4] - 4.0, FRAME[1] + FRAME[3] - 4.0)))
	var key := "%d %d %d" % [roundi(r.size.x * k), roundi(r.size.y * k), roundi(reach)]
	if not _frames.has(key):
		_frames[key] = BloomArt.frame(r.size.x, r.size.y, reach, k)
	var f: Array = _frames[key]
	for i in 4:
		c.draw_texture_rect(f[i][1], Rect2(r.position + f[i][0].position, f[i][0].size), false)
	var x := r.end.x - FRAME[2] + 6.0 + 12.2
	var foot := r.position.y + reach - 13.0
	if icon_name != "":
		stamp(c, Vector2(x, foot - 7.0), icon_name, 17.0)
		foot -= 23.0
	upright(c, Vector2(x + px * 0.36, foot), fit(title, px, "head", foot - r.position.y - 60.0), px)
	if f[4] != null:
		var q := Rect2(r.end.x - 5.6, r.position.y + f[4].x, 4.0, f[4].y - f[4].x)
		plate(c, lamp, q, 0.0, Color(bright, bright, bright))
		c.draw_rect(q.grow_individual(7, 0, 0, 0), Color(1.0, 0.6, 0.15, 0.05 * bright) if lamp == "lamp" else Color(1, 1, 1, 0.03))
	return inside(r)


## Where one may draw in a window of this size, with a finger's width to spare.
static func inside(r: Rect2) -> Rect2:
	return Rect2(r.position + Vector2(FRAME[0] + 10.0, FRAME[1] + 10.0), r.size - Vector2(FRAME[0] + FRAME[2] + 20.0, FRAME[1] + FRAME[3] + 20.0))


## A small window with its name on a tab. Returns the glass.
static func popup(c: CanvasItem, r: Rect2, title := "") -> Rect2:
	r = snap(r)
	shadow(c, r.grow_individual(0, -12, 0, 0), 12)
	plate(c, "help", r, width(title, 14, "head") + 26.0 if title != "" else 40.0)
	if title != "":
		emboss(c, r.position + Vector2(13, 17), title.to_upper(), 14)
	return Rect2(r.position + Vector2(11, 26), r.size - Vector2(22, 37))


## Lines of a list: every second one is darker.
static func row(c: CanvasItem, r: Rect2, i: int, on := false, hot := false) -> void:
	c.draw_rect(r, CARD if on else (CARD_LOW if hot else (ROW if i % 2 == 0 else ROW_LOW)))
	if on:
		c.draw_rect(Rect2(r.position, Vector2(3, r.size.y)), GLOW)
	elif hot:
		c.draw_rect(Rect2(r.position, Vector2(3, r.size.y)), DIM)


## A heading on a screen, with a line running on from it. Returns how much room it took.
static func heading(c: CanvasItem, p: Vector2, s: String, wide: float, col := GLOW, px := 14) -> float:
	lit(c, p + Vector2(0, px), s.to_upper(), px, col, "label", 0, wide)
	var w := width(s.to_upper(), px, "label") + 10.0
	if wide - w > 8.0:
		hair(c, Rect2(p.x + w, p.y + px * 0.62, wide - w, 1.0), Color(col, col.a * 0.35))
		c.draw_rect(Rect2(p.x + wide - 5.0, p.y + px * 0.62 - 1.0, 5.0, 3.0), Color(col, col.a * 0.6))
	return px + 10.0


## From trouble to all well.
static func mood(v: float) -> Color:
	return RED.lerp(AMBER, clampf(v / 0.40, 0, 1)) if v < 0.40 else AMBER.lerp(GLOW, clampf((v - 0.40) / 0.30, 0, 1))


static func tone(v: float) -> String:
	return "red" if v < 0.25 else ("amber" if v < 0.5 else "green")


## A gauge: a bar of light held in metal. `kind`: green, red, amber or ice.
static func bar(c: CanvasItem, r: Rect2, v: float, kind := "green", sign_name := "") -> void:
	r = snap(r)
	plate(c, "bar", r)
	v = clampf(v, 0.0, 1.0)
	if v > 0.004:
		var t := _made("bar_" + kind, r.size, 0.0)
		var w := r.size.x * v
		c.draw_texture_rect_region(t, Rect2(r.position, Vector2(w, r.size.y)), Rect2(0, 0, t.get_width() * v, t.get_height()))
		if v < 0.995:
			c.draw_rect(Rect2(r.position.x + w - 1.0, r.position.y + r.size.y * 0.28, 1.5, r.size.y * 0.44), Color(1, 1, 1, 0.75))
	if sign_name != "":
		icon(c, r.position + Vector2(r.size.y * 0.72, r.size.y * 0.5), sign_name, r.size.y * 0.82, Color(0, 0.02, 0.02, 0.92))


## The same thing standing up, filled from below.
static func column(c: CanvasItem, r: Rect2, v: float, col: Color) -> void:
	v = clampf(v, 0.0, 1.0)
	var dark := Color(col.darkened(0.82), 1.0)
	c.draw_rect(r, dark)
	var q := Rect2(r.position.x, r.end.y - r.size.y * v, r.size.x, r.size.y * v)
	if v > 0.004:
		var m := q.get_center().x
		var e := col.darkened(0.62)
		var b := col.lightened(0.10)
		for s: Array in [[q.position.x, e, m, b], [m, b, q.end.x, e]]:
			c.draw_polygon(PackedVector2Array([Vector2(s[0], q.position.y), Vector2(s[2], q.position.y), Vector2(s[2], q.end.y), Vector2(s[0], q.end.y)]), PackedColorArray([s[1], s[3], s[3], s[1]]))
		c.draw_rect(Rect2(m - 0.7, q.position.y, 1.4, q.size.y), col.lightened(0.62))
		c.draw_rect(Rect2(q.position, Vector2(q.size.x, 1.5)), col.lightened(0.7))


## Part of a ring.
static func arc(c: CanvasItem, p: Vector2, r: float, from: float, to: float, w: float, col: Color) -> void:
	c.draw_arc(p, r, from, to, maxi(6, int(absf(to - from) * r / 5.0)), col, w, true)


## A square key of metal with a pictogram on it. `state`: 0 as it is, 1 under the finger, 2 on,
## 3 dead.
static func key(c: CanvasItem, r: Rect2, name: String, state := 0, light := GLOW, px := 0.0) -> void:
	plate(c, ["mkey", "mkey_hot", "mkey_on", "mkey_off"][state], r)
	var s := px if px > 0.0 else minf(r.size.x, r.size.y) * 0.62
	if state == 2:
		beacon(c, r.get_center(), name, s, light)
	else:
		stamp(c, r.get_center(), name, s, Color(1, 1, 1, 0.35) if state == 3 else Color.WHITE)


## A place for one thing: black, in a thin frame of metal. Side by side they make a rack.
static func slot(c: CanvasItem, r: Rect2, on := false, hot := false) -> void:
	c.draw_rect(r.grow(GAP * 0.5), Color("6d707e"))
	hair(c, Rect2(r.position - Vector2(GAP, GAP) * 0.5, Vector2(r.size.x + GAP, 0.8)), Color("a9acb8"))
	c.draw_rect(r, CARD_LOW if hot else BLACK)
	if hot and not on:
		frame(c, r, Color(ICE, 0.8), 1.0)
	if on:
		c.draw_rect(r, Color(CARD, 0.55))
		brackets(c, r.grow(-2.0), GLOW, 9.0, 2.0)


## A place that is not to be had.
static func stud(c: CanvasItem, r: Rect2) -> void:
	plate(c, "stud", r.grow(GAP * 0.5))


const GRADES := [Color("04fac0"), Color("8fe85a"), Color("ffd23e"), Color("ff8a2e"), Color("ff3a5e")]

## A little light behind something, so that what is black is not lost on black.
static func aura(c: CanvasItem, r: Rect2, tone := Color("1f7a68")) -> void:
	if _aura == null:
		var i := Image.create(48, 48, false, Image.FORMAT_RGBA8)
		for y in 48:
			for x in 48:
				var d := clampf(1.0 - Vector2(x - 23.5, y - 23.5).length() / 24.0, 0.0, 1.0)
				i.set_pixel(x, y, Color(1, 1, 1, d * d * (3.0 - 2.0 * d)))
		_aura = ImageTexture.create_from_image(i)
	c.draw_texture_rect(_aura, r, false, Color(tone, 0.62))


## What is in a slot: its picture, how many, and what state it is in. A weapon stands in the light of how good it is.
static func stack(c: CanvasItem, r: Rect2, s: Variant, world: Object, dim := false) -> void:
	if not s is Dictionary:
		return
	var q := minf(r.size.x, r.size.y) * 0.86
	var t: Texture2D
	if s.has("tone"):
		t = world.arm_icon(s["look"], roundi(q * k))
		aura(c, r, s["tone"].darkened(0.42))
		c.draw_rect(Rect2(r.position.x, r.end.y - 2.0, r.size.x, 2.0), Color(s["tone"], 0.35 if dim else 0.9))
		if t == null:
			# (it is being drawn: until then, what sort of thing it is)
			icon(c, r.get_center(), s["sign"], q * 0.56, Color(s["tone"], 0.30))
	else:
		t = world.icon(s["id"], s.get("look", 0))
		if t:
			aura(c, r)
	if t:
		c.draw_texture_rect(t, Rect2(r.get_center() - Vector2(q, q) * 0.5, Vector2(q, q)), false, Color(1, 1, 1, 0.35 if dim else 1.0))
	if s["max"] == 1:
		# how much wear there is left in it
		var n := 5 - clampi(s["q"] - 1, 0, 4)
		var h := minf(r.size.y * 0.09, 6.0)
		for i in 5:
			c.draw_rect(Rect2(r.end.x - 5.0, r.end.y - 4.0 - (i + 1) * h, 2.6, h - 1.2), GRADES[5 - n] if i < n else Color(1, 1, 1, 0.13))
	elif s["n"] > 1:
		over(c, Vector2(r.end.x - 4, r.end.y - 4), str(s["n"]), clampi(int(r.size.y * 0.29), 11, 17), GLOW, "label", 2)
	if s.get("stolen", false):
		icon(c, r.position + Vector2(9, 10), "hand", 13, RED)


## The card that explains a thing.
static func explain(c: CanvasItem, at: Vector2, s: Dictionary, extra := "") -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var name: String = s["name"]
	var wide := clampf(width(name.to_upper(), 14, "head") + 90.0, 250.0, 420.0)
	var lines := []
	for l in [s.get("info", ""), extra]:
		if l != "":
			lines.append_array(flow(l, 15, wide - 44.0))
	var facts := [["Kind", s["kind"]], ["Worth", "%.1f" % s["value"]], ["Weight", "%.1f kg" % s["weight"]]]
	var h := lines.size() * 20.0 + (8.0 if lines.size() > 0 else 0.0) + facts.size() * 20.0
	var r := Rect2(at + Vector2(18, 14), Vector2(wide, h + 45.0))
	r.position = r.position.min(view - r.size - Vector2(12, 12)).max(Vector2(10, 10))
	var q := popup(c, r, name)
	for i in lines.size():
		text(c, q.position + Vector2(9, 16 + i * 20), lines[i], 15, TEXT)
	var y := q.position.y + lines.size() * 20.0 + (8.0 if lines.size() > 0 else 0.0)
	for i in facts.size():
		c.draw_rect(Rect2(q.position.x, y + i * 20.0, q.size.x, 20.0), ROW if i % 2 == 0 else ROW_LOW)
		text(c, Vector2(q.position.x + 9, y + 15 + i * 20), facts[i][0], 14, DIM)
		text(c, Vector2(q.end.x - 9, y + 15 + i * 20), String(facts[i][1]), 14, GLOW, "label", 2)


## A word or two beside the pointer.
static func hint(c: CanvasItem, at: Vector2, s: String) -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var v: PackedStringArray = flow(s, 15, 380.0)
	var w := 0.0
	for l: String in v:
		w = maxf(w, width(l, 15))
	var r := Rect2(at + Vector2(16, 18), Vector2(w + 24, v.size() * 19.0 + 12))
	r.position = r.position.min(view - r.size - Vector2(8, 8)).max(Vector2(8, 8))
	c.draw_rect(r.grow(3.0), Color(0, 0, 0, 0.5))
	c.draw_rect(r.grow(1.5), Color("7a7d8b"))
	c.draw_rect(r.grow(0.5), Color("26272e"))
	c.draw_rect(r, ROW_LOW)
	c.draw_rect(Rect2(r.position, Vector2(3, r.size.y)), GLOW)
	for i in v.size():
		text(c, r.position + Vector2(13, 18 + i * 19), v[i], 15, TEXT)


## Something growing out of the metal.
static func vine(c: CanvasItem, p: Vector2, flip := 1.0, size := 1.0, bloom := true) -> void:
	var last := p
	var prev := p
	var n := 9
	for i in n:
		var t := (i + 1.0) / n
		var q := p + Vector2(flip * t * 62.0, -sin(t * 2.7) * 20.0 - t * 4.0) * size
		c.draw_line(last, q, Color("021410"), (6.4 - 2.6 * t) * size, true)
		last = q
	last = p
	for i in n:
		var t := (i + 1.0) / n
		var q := p + Vector2(flip * t * 62.0, -sin(t * 2.7) * 20.0 - t * 4.0) * size
		c.draw_line(last, q, Color("0f6b50").lerp(Color("2fae7c"), t), (3.8 - 1.8 * t) * size, true)
		if i % 3 == 1:
			var d := (q - last).normalized().orthogonal() * (7.0 if i % 2 == 0 else -7.0) * size
			c.draw_colored_polygon([q, q + d + (q - last) * 0.5, q + (q - last) * 1.2], Color("1c8f66"))
		prev = last
		last = q
	if bloom:
		icon(c, last + (last - prev) * 0.6, "bloom", 19.0 * size, Color("2a0818"))
		icon(c, last + (last - prev) * 0.6, "bloom", 15.5 * size, ROSE)


## A wire as thick as an arm, along a curve through some points.
static func cable(c: CanvasItem, pts: PackedVector2Array, w: float, col: Color) -> void:
	c.draw_polyline(pts, Color(0.0, 0.02, 0.02, 0.75), w + 5.0, true)
	c.draw_polyline(pts, col.darkened(0.35), w, true)
	var up := PackedVector2Array()
	for i in pts.size():
		var d := (pts[mini(i + 1, pts.size() - 1)] - pts[maxi(i - 1, 0)]).normalized().orthogonal()
		up.append(pts[i] + (d if d.y < 0.0 else -d) * w * 0.20)
	c.draw_polyline(up, col, w * 0.42, true)
	c.draw_polyline(up, Color(col.lightened(0.35), 0.55), maxf(w * 0.10, 1.0), true)


## The points of a curve from `a` to `b` that leaves them the ways `u` and `v`.
static func curve(a: Vector2, u: Vector2, b: Vector2, v: Vector2, n := 26) -> PackedVector2Array:
	var out := PackedVector2Array()
	for i in n + 1:
		out.append(a.bezier_interpolate(a + u, b + v, b, i / float(n)))
	return out


# ------------------------------------------------------------- weapons

const LEAF := 356.0  # how wide a weapon's card is


## What there is to say of a weapon (`arm_card` in `bloom_godot/src/cards.rs`): asked for once, and again every so often, for
## what one makes of it may change while one looks. Nothing, for whatever did not come off a gunsmith's bench.
static func arm(s: Variant, world: Object) -> Dictionary:
	if not s is Dictionary or not s.has("tone"):
		return {}
	var at: int = s["look"]
	var had: Array = _cards.get(at, [])
	var now := Time.get_ticks_msec()
	if had.is_empty() or now - had[1] > 1500:
		var d: Dictionary = world.arm_card(at)
		if d.is_empty():
			return {} if had.is_empty() else had[0]
		if not d.has("mind") and not had.is_empty():
			# (nobody had a moment to say)
			for w in ["mind", "know", "feed"]:
				if had[0].has(w):
					d[w] = had[0][w]
		if _cards.size() > 300:
			_cards.clear()
		_cards[at] = [d, now]
	return _cards[at][0]


## With a capital where a name begins, and otherwise as whoever gave it to it wrote it.
static func title(n: String) -> String:
	return n.left(1).to_upper() + n.substr(1)


## Its picture, lying in `r`; and as long as that is being drawn, what sort of thing it is.
static func arm_picture(c: CanvasItem, r: Rect2, s: Dictionary, world: Object) -> void:
	aura(c, r.grow_individual(-r.size.x * 0.10, 0, -r.size.x * 0.10, 0), s["tone"].darkened(0.5))
	var t: Texture2D = world.arm_picture(s["look"], roundi(r.size.x * k), roundi(r.size.y * k))
	if t:
		c.draw_texture_rect(t, r, false)
	else:
		icon(c, r.get_center(), s["sign"], minf(r.size.y * 0.7, 60.0), Color(s["tone"], 0.16 + 0.06 * sin(Time.get_ticks_msec() * 0.006)))


## How good it is, as so many lozenges in a row, the last of them ending at `p`.
static func pips(c: CanvasItem, p: Vector2, grade: int, tone: Color) -> void:
	for i in 6:
		var m := p + Vector2((i - 5) * 10.0 - 4.0, 0)
		var q := PackedVector2Array([m + Vector2(0, -4), m + Vector2(4, 0), m + Vector2(0, 4), m + Vector2(-4, 0)])
		c.draw_colored_polygon(q, tone if i <= grade else Color(0, 0, 0, 0.45))
		if i > grade:
			q.append(q[0])
			c.draw_polyline(q, Color(tone, 0.28), 1.0, true)


## The card of a weapon, its upper left corner at `at`, held against `other`. Returns how tall it is; with no `c` it
## only measures. (Plain rectangles and no plate: a new size of plate takes 10 ms to mill, and 60 on a large screen.)
static func arm_card(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, other: Variant = null, extra := "") -> float:
	var a := arm(s, world)
	if a.is_empty():
		return 0.0
	var b := arm(other, world) if not (other is Dictionary and other.get("look", 0) == s["look"]) else {}
	var tone: Color = s["tone"]
	var wide := LEAF - 24.0
	var called: String = s["name"]
	# (lines that do not fit are folded, and hang under their pictogram)
	var notes := []
	if s.has("ticket"):
		# sold for something else, by somebody who had no idea. One either sees through that, or one does not
		var sees: bool = a.get("know", 0.0) >= 0.3
		if not sees:
			a = a.merged({"about": "whatever it is", "stats": [], "lines": [], "words": "", "signs": [], "worn": "second hand", "grade": 1}, true)
			a.erase("feed")
			b = {}
		else:
			called = a["name"]
			tone = a["tone"]
			notes.append(["book", AMBER, flow("The ticket says: %s" % s["ticket"], 14, wide - 18.0), AMBER])
	var says := flow(a["words"], 14, wide - 4.0) if a["words"] != "" else PackedStringArray()
	for l: Array in a["lines"]:
		notes.append([l[0], DIM, flow(l[1], 14, wide - 18.0), TEXT])
	if a.has("feed"):
		notes.append(["rounds", DIM, flow(a["feed"], 14, wide - 18.0), RED if a["feed"].ends_with(" none") else TEXT])
	for m: Array in a.get("mind", []):
		notes.append(["mind", AMBER if m[1] else GLOW, flow(m[0], 14, wide - 18.0), AMBER if m[1] else GLOW])
	if extra != "":
		notes.append(["hand", AMBER, flow(extra, 14, wide - 18.0), AMBER])
	var rows := says.size()
	for l in notes:
		rows += l[2].size()
	var h: float = 48.0 + 112.0 + 6.0 + a["stats"].size() * 20.0 + 5.0 + rows * 18.0 + (8.0 if says.size() > 0 else 0.0) + 32.0
	if c == null:
		return h
	var r := snap(Rect2(at, Vector2(LEAF, h)))
	c.draw_rect(r.grow(4.0), Color(0, 0, 0, 0.45))
	c.draw_rect(r.grow(1.6), Color("7c7f8d"))
	c.draw_rect(r.grow(0.6), Color("24252c"))
	c.draw_rect(r, ROW_LOW)
	# what it is called, and whose work it is
	var x := r.position.x + 12.0
	c.draw_rect(Rect2(r.position, Vector2(LEAF, 48)), tone.darkened(0.74))
	c.draw_rect(Rect2(r.position, Vector2(4, 48)), tone)
	lit(c, Vector2(x, r.position.y + 21), title(called), 18, tone, "label", 0, wide - 72.0)
	pips(c, Vector2(r.end.x - 10.0, r.position.y + 15.0), a["grade"], tone)
	text(c, Vector2(x, r.position.y + 40), a["about"], 14, TEXT, "text", 0, wide)
	# its picture, what it hurts with, and what it costs
	var p := Rect2(r.position + Vector2(0, 48), Vector2(LEAF, 112))
	c.draw_rect(p, BLACK)
	arm_picture(c, p.grow(-6.0), s, world)
	scan(c, p, 0.6)
	for i in a["signs"].size():
		var g: Dictionary = a["signs"][i]
		var row: float = p.position.y + 18.0 + i * 24.0
		beacon(c, Vector2(p.position.x + 20, row), g["glyph"], 21 if i == 0 else 18, g["hue"], 0.5)
		over(c, Vector2(p.position.x + 37, row + 5), g["word"], 14, g["hue"], "bold")
	var cost: float = s.get("price", s["value"])
	var price := ("%.1f" if cost < 9.95 else "%.0f") % cost
	icon(c, Vector2(p.end.x - 16, p.position.y + 18), "coin", 15, AMBER)
	over(c, Vector2(p.end.x - 28, p.position.y + 24), price, 16, AMBER, "label", 2)
	# what it does, and what the other does
	var y := p.end.y + 6.0
	for i in a["stats"].size():
		var q: Dictionary = a["stats"][i]
		c.draw_rect(Rect2(r.position.x, y, LEAF, 20.0), ROW if i % 2 == 0 else ROW_LOW)
		text(c, Vector2(x, y + 15), q["name"], 14, DIM)
		var g := Rect2(x + 78.0, y + 6.0, 142.0, 8.0)
		c.draw_rect(g, Color(0, 0, 0, 0.8))
		c.draw_rect(Rect2(g.position, Vector2(g.size.x * q["v"], g.size.y)), GLOW.darkened(0.25))
		var col := GLOW
		for o: Dictionary in b.get("stats", []):
			var d: float = q["v"] - o["v"]
			if o["k"] == q["k"] and absf(d) > 0.01:
				col = GLOW if (d > 0.0) == q["more"] else RED
				c.draw_rect(Rect2(g.position.x + g.size.x * minf(q["v"], o["v"]), g.position.y, g.size.x * absf(d), g.size.y), Color(col, 0.6))
				hair(c, Rect2(g.position.x + g.size.x * o["v"] - 0.7, g.position.y - 2.0, 1.4, g.size.y + 4.0), SILVER)
				icon(c, Vector2(r.end.x - 15.0, y + 10.0), "up" if d > 0.0 else "down", 10, col)
		var says_so: String = q["text"]
		if q["k"] == "load" and s.has("load") and str(s["load"]) != says_so:
			says_so = "%d of %s" % [s["load"], says_so]
		text(c, Vector2(r.end.x - 27.0, y + 15), says_so, 14, col, "label", 2, 100.0)
		y += 20.0
	y += 3.0
	# what its parts and its maker have done for it, what goes into it, and what one makes of it
	for l: Array in notes:
		icon(c, Vector2(x + 5.0, y + 11.0), l[0], 12, l[1])
		for w: String in l[2]:
			text(c, Vector2(x + 18.0, y + 15), w, 14, l[3])
			y += 18.0
	# and what is said of it
	y += 6.0 if says.size() > 0 else 0.0
	for l in says:
		text(c, Vector2(x, y + 13), l, 14, tone.lerp(TEXT, 0.35))
		y += 18.0
	y += 8.0
	hair(c, Rect2(x, y, wide, 1.0), FAINT)
	text(c, Vector2(x, y + 17), "%s, %.1f kg" % [a["worn"], s["weight"]], 14, DIM)
	if not b.is_empty():
		text(c, Vector2(r.end.x - 12.0, y + 17), "beside: %s" % title(other["name"]), 13, SILVER.darkened(0.2), "text", 2, 200.0)
	return h


## The same beside the pointer, wherever there is room for all of it.
static func arm_tip(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, other: Variant = null, extra := "") -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var h := arm_card(null, at, s, world, other, extra)
	var x := at.x + 20.0 if at.x + 20.0 + LEAF < view.x - 10.0 else maxf(at.x - 20.0 - LEAF, 10.0)
	arm_card(c, Vector2(x, clampf(at.y + 14.0, 10.0, maxf(view.y - h - 10.0, 10.0))), s, world, other, extra)
