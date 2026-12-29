class_name UI
extends RefCounted
## Gunmetal, black glass and green light: the palette and the brushes everything is painted with.
## The metal is worked out in Rust (`world/plate.rs`), and so are the pictograms: flat ones that
## take any colour (`world/glyph.rs`) and painted ones (`world/emblem.rs`). Here they are cut to
## size, laid down and lit.

# light on a screen: what matters, what is read, what is said quietly, what is hardly there
const GLOW := Color("1ee8b4")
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
const COIN := Color("e8a33c")  # sums of money
const RED := Color("ff3a5e")
const WINE := Color("4a0416")
const ICE := Color("9adcf2")
const ROSE := Color("ff8db4")
# an old terminal
const CYAN := Color("8ceaff")
const WIRE := Color("3aa8ff")

## How thick a window's frame is: left, above, right beside the title, below, right under it.
## (`FRAME` in `plate.rs`)
const FRAME := [13.0, 14.0, 54.0, 11.0, 11.0]
const GAP := 2.0  # between two slots
## Where a window's title begins, and how much room its sign takes above it. (`plate.rs`)
const TITLE := 52.0
const SIGN := 34.0

static var k := 1.0  # pixels to the unit

static var _fonts := {}
static var noting := false
static var noted := []
static var cuts := []
static var _glyphs := {}
static var _emblems := {}
static var _halos := {}
static var _plates := {}
static var _frames := {}
static var _shadows := {}
static var _scan: Texture2D
static var _wide := {}
static var _aura: Texture2D


## To be called before anything is drawn: what is drawn next will be looked at in this many
## pixels.
static func tune(c: CanvasItem) -> void:
	var s: float = clampf(c.get_viewport().get_final_transform().get_scale().x, 0.5, 4.0)
	if absf(s - k) > 0.001 or _plates.size() > 900 or _glyphs.size() > 1200 or _emblems.size() > 900:
		k = s
		_plates.clear()
		_glyphs.clear()
		_emblems.clear()
		_frames.clear()


## The same rectangle with its edges between two pixels.
static func snap(r: Rect2) -> Rect2:
	var a := (r.position * k).round() / k
	return Rect2(a, ((r.end * k).round() / k) - a)


# ------------------------------------------------------------- letters

## `text` to read, `bold` for what stands out in it, `label` for names of things, keys and
## small numbers, `head` for large numbers and headings, `wide` for the largest, `title` for the
## names of windows, `mono` for what a machine says. And what people write themselves (`leaf.gd`):
## `hand` with a pen, `child` with a crayon, `scrawl` on a wall, `carved` into something.
static func font(kind := "text") -> Font:
	if not _fonts.has(kind):
		var q: Array = {
			"text": ["Text-Medium", 0, 0.0], "bold": ["Text-SemiBold", 0, 0.0], "label": ["Signal", 0, 0.35], "head": ["Michroma", 0, 0.0], "wide": ["Michroma", 0, 0.7], "title": ["Michroma", -1, 0.15], "mono": ["Terminal", 0, 0.0],
			"hand": ["Caveat-Medium", 0, 0.12], "child": ["GochiHand", 0, 0.0], "scrawl": ["CoveredByYourGrace", 1, 0.25], "carved": ["PirataOne", 1, 0.0],
		}[kind]
		var f := FontVariation.new()
		f.base_font = load("res://assets/fonts/%s.ttf" % q[0])
		f.spacing_glyph = q[1]
		if kind == "title":
			# (letters that stand so close would close up over a single space)
			f.spacing_space = 5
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
	if noting:
		cuts.append(s)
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
	if noting:
		noted.append([c, _from(p, s, px, kind, align), s, px, kind, col.a])


## Written on a screen and bright enough to shine a little.
static func lit(c: CanvasItem, p: Vector2, s: String, px := 18, col := GLOW, kind := "label", align := 0, wide := -1.0) -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 7, Color(col, col.a * 0.07))
	c.draw_string_outline(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 3, Color(col, col.a * 0.10))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)
	if noting:
		noted.append([c, q, s, px, kind, col.a])


## Written over the world, where anything may be behind it.
static func over(c: CanvasItem, p: Vector2, s: String, px := 16, col := TEXT, kind := "text", align := 0, wide := -1.0) -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q + Vector2(0, 1), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, maxi(px / 4, 4), Color(0.0, 0.03, 0.03, 0.82 * col.a))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)
	if noting:
		noted.append([c, q, s, px, kind, col.a])


## Pale letters standing up out of metal.
static func emboss(c: CanvasItem, p: Vector2, s: String, px := 15, align := 0, wide := -1.0, col := SILVER, kind := "head") -> void:
	s = fit(s, px, kind, wide)
	var q := _from(p, s, px, kind, align)
	c.draw_string_outline(font(kind), q + Vector2(0.6, 1.2), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, 4, Color(0.05, 0.05, 0.08, 0.85 * col.a))
	c.draw_string(font(kind), q, s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, col)
	if noting:
		noted.append([c, q, s, px, kind, col.a])


## The same, reading upwards from `p`.
static func upright(c: CanvasItem, p: Vector2, s: String, px := 15) -> void:
	c.draw_set_transform(p, -PI * 0.5)
	emboss(c, Vector2.ZERO, s, px, 0, -1.0, SILVER, "title")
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


## Painted, in its own colours. `tone` is for what comes in any colour: what is in a test tube.
static func emblem(c: CanvasItem, p: Vector2, n: String, px: float, a := 1.0, tone := GLOW) -> void:
	var q := clampi(roundi(px * k), 8, 512)
	var key := "%s %d %s" % [n, q, tone.to_html(false)]
	if not _emblems.has(key):
		_emblems[key] = BloomArt.emblem(n, q, tone)
	var s := q / k
	c.draw_texture_rect(_emblems[key], Rect2(((p - Vector2(s, s) * 0.5) * k).round() / k, Vector2(s, s)), false, Color(1, 1, 1, a))


# ------------------------------------------------------------- metal and glass

## A rectangle that goes from one colour above to another below; or, `across`, from left to right.
static func ramp(c: CanvasItem, r: Rect2, a: Color, b: Color, across := false) -> void:
	r = snap(r)
	c.draw_polygon(PackedVector2Array([r.position, Vector2(r.end.x, r.position.y), r.end, Vector2(r.position.x, r.end.y)]), PackedColorArray([a, b, b, a] if across else [a, a, b, b]))


## The light round something that shines, `far` across.
static func halo(c: CanvasItem, r: Rect2, col: Color, far := 6) -> void:
	var key := "%s %d" % [col.to_html(), far]
	if not _halos.has(key):
		if _halos.size() > 160:
			_halos.clear()
		var b := StyleBoxFlat.new()
		b.bg_color = Color(col, 0.0)
		b.draw_center = false
		b.shadow_color = col
		b.shadow_size = far
		_halos[key] = b
	c.draw_style_box(_halos[key], r)


## The light in a lamp: how far out, how broad it still is there, and its colour.
const FLARE := [
	[0.0, 0.62, Color("fffcca")], [0.19, 0.58, Color("ffe9ac")], [0.34, 0.52, Color("ffd589")], [0.50, 0.44, Color("e3a858")], [0.66, 0.34, Color("b5762f")], [0.80, 0.24, Color("8c4f19")], [0.92, 0.14, Color("6b3f1a80")], [1.0, 0.06, Color("4a352600")],
]

## The lamp in a hump or on a page that is open, and what it sheds on the metal round it.
static func flare(c: CanvasItem, r: Rect2, bright := 1.0) -> void:
	aura(c, r.grow_individual(4.0, r.size.y * 0.8, 4.0, r.size.y * 1.1), Color(1.0, 0.62, 0.20, 0.55 * bright))
	# a thread of light, broad in the middle and running out at both ends
	var m := r.get_center()
	for i in FLARE.size() - 1:
		var a: Array = FLARE[i]
		var b: Array = FLARE[i + 1]
		for side: float in [-1.0, 1.0]:
			var x0: float = m.x + side * a[0] * r.size.x * 0.5
			var x1: float = m.x + side * b[0] * r.size.x * 0.5
			var h0: float = r.size.y * 0.5 * a[1]
			var h1: float = r.size.y * 0.5 * b[1]
			var from := Color(a[2], bright)
			var to := Color(b[2], bright)
			c.draw_polygon([Vector2(x0, m.y - h0), Vector2(x1, m.y - h1), Vector2(x1, m.y + h1), Vector2(x0, m.y + h0)], [from, to, to, from])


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
		# (only the shadow: what throws it is drawn over it, and has corners of its own)
		b.bg_color = Color(0, 0, 0, 0)
		b.set_corner_radius_all(10)
		b.shadow_color = Color(0, 0, 0, a)
		b.shadow_size = far
		b.shadow_offset = Vector2(far * 0.12, far * 0.36)
		_shadows[key] = b
	c.draw_style_box(_shadows[key], r.grow(-2.0))


## The black glass of a screen.
static func glass(c: CanvasItem, r: Rect2, tone := BLACK) -> void:
	c.draw_rect(r, tone)
	scan(c, r, 0.35)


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


## The frame of a window over its black glass. Its title reads upwards on the right, under its sign
## (a painted one, if there is one by that name); the key that closes it goes above that. Returns
## the glass one may draw on.
static func window(c: CanvasItem, r: Rect2, title: String, icon_name := "", lamp := "lamp", bright := 1.0, below := 0.0) -> Rect2:
	r = snap(r)
	title = cut(title)
	var px := 15
	var head := TITLE + (SIGN if icon_name != "" else 0.0)
	var reach := minf(width(title, px, "title") + head + 18.0, r.size.y - maxf(below, 60.0))
	shadow(c, r, 22)
	glass(c, Rect2(r.position + Vector2(FRAME[0] - 2.0, FRAME[1] - 2.0), r.size - Vector2(FRAME[0] + FRAME[4] - 4.0, FRAME[1] + FRAME[3] - 4.0)))
	var key := "%d %d %d %s" % [roundi(r.size.x * k), roundi(r.size.y * k), roundi(reach), icon_name != ""]
	if not _frames.has(key):
		_frames[key] = BloomArt.frame(r.size.x, r.size.y, reach, k, icon_name != "")
	var f: Array = _frames[key]
	for i in 4:
		c.draw_texture_rect(f[i][1], Rect2(r.position + f[i][0].position, f[i][0].size), false)
	var x := r.end.x - FRAME[2] + 25.0
	if icon_name != "":
		badge(c, Vector2(x, r.position.y + TITLE + SIGN * 0.5 - 2.0), icon_name, 24.0)
	upright(c, Vector2(x + px * 0.38, r.position.y + reach - 9.0), fit(title, px, "title", reach - head - 10.0), px)
	if f[4] != null:
		var q := Rect2(r.end.x - FRAME[4] * 0.62 - 1.7, r.position.y + f[4].x, 3.4, f[4].y - f[4].x)
		var tone: Color = {"lamp": Color("ff9a2a"), "lamp_red": RED, "lamp_green": GLOW, "lamp_ice": ICE}.get(lamp, AMBER)
		aura(c, q.grow_individual(9, 0, 7, 0), Color(tone, 0.75 * bright))
		plate(c, lamp, q, 0.0, Color(bright, bright, bright))
	return inside(r)


## A sign on metal: painted, if there is a painted one by that name, and milled if there is not.
static func badge(c: CanvasItem, p: Vector2, n: String, px: float, a := 1.0) -> void:
	if BloomArt.has_emblem(n):
		emblem(c, p, n, px, a)
	else:
		stamp(c, p, n, px * 0.85, Color(1, 1, 1, a))


## Where one may draw in a window of this size, with a finger's width to spare.
static func inside(r: Rect2) -> Rect2:
	return Rect2(r.position + Vector2(FRAME[0] + 10.0, FRAME[1] + 10.0), r.size - Vector2(FRAME[0] + FRAME[2] + 20.0, FRAME[1] + FRAME[3] + 20.0))


## A small window with its name on a tab. Returns the glass.
static func popup(c: CanvasItem, r: Rect2, title := "") -> Rect2:
	r = snap(r)
	shadow(c, r.grow_individual(0, -12, 0, 0), 12)
	plate(c, "help", r, width(title.to_upper(), 14, "head") + 32.0 if title != "" else 40.0)
	if title != "":
		emboss(c, r.position + Vector2(13, 17), title.to_upper(), 14)
	return Rect2(r.position + Vector2(11, 26), r.size - Vector2(22, 37))


## The key that puts a window away.
static func shut(c: CanvasItem, r: Rect2, hot := false, down := false) -> void:
	var q := Rect2(r.position + Vector2(0, 1.0 if down else 0.0), r.size)
	plate(c, "lkey_hot" if hot else "lkey", q)
	emblem(c, q.get_center(), "shut", minf(r.size.x, r.size.y) * 0.74)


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


## A key of green glass with a painted picture on it, for the tools of whoever sees everything.
## `state`: 0 as it is, 1 under the finger, 2 chosen, 3 dead.
static func pane_key(c: CanvasItem, r: Rect2, name: String, state := 0, px := 0.0, light := Color.TRANSPARENT) -> void:
	r = snap(r)
	c.draw_rect(r.grow(1.0), Color("04110d"))
	if state == 2:
		ramp(c, r, Color("16c795"), Color("0a7d5e"))
		frame(c, r, Color("9ff5dc"), 1.5)
	else:
		ramp(c, r, Color("005a45") if state == 1 else Color("004535"), Color("003f31") if state == 1 else Color("002c22"))
		frame(c, r, Color("8fd8f2") if state == 1 else Color("0c7a5c"), 1.0)
	var s := px if px > 0.0 else minf(r.size.x, r.size.y) * 0.62
	if light.a > 0.0:
		icon(c, r.get_center(), name, s, light)
	else:
		badge(c, r.get_center(), name, s, 0.35 if state == 3 else 1.0)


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
	c.draw_rect(r.grow(GAP * 0.5), Color("666976"))
	hair(c, Rect2(r.position - Vector2(GAP, GAP) * 0.5, Vector2(r.size.x + GAP, 0.8)), Color("8f929f"))
	c.draw_rect(r, CARD_LOW if hot else BLACK)
	if hot and not on:
		frame(c, r, Color(ICE, 0.8), 1.0)
	if on:
		ramp(c, r, Color("1b8376"), Color("0b5a50"))
		frame(c, r, Color("8fd8f2"), 1.5)


## A piece of metal things are let into, with its name in the upper left. Returns what is left of
## it under the name.
static func panel(c: CanvasItem, r: Rect2, title := "", px := 13) -> Rect2:
	r = snap(r)
	plate(c, "panel", r)
	if title == "":
		return r.grow(-6.0)
	emboss(c, r.position + Vector2(12.0, 18.0), cut(title), px, 0, r.size.x - 20.0, SILVER, "title")
	return Rect2(r.position + Vector2(6.0, 26.0), r.size - Vector2(12.0, 32.0))


# ------------------------------------------------------------- racks, gauges and lines

## A picture by its name: painted if anybody has painted it, and otherwise flat, in `tone`.
static func sign_at(c: CanvasItem, p: Vector2, n: String, px: float, tone := GLOW, a := 1.0) -> void:
	if BloomArt.has_emblem(n):
		emblem(c, p, n, px, a)
	else:
		icon(c, p, n, px * 0.94, Color(tone, tone.a * a))


## The name of a thing as it stands on a label: "Loaf of Bread".
static func titled(s: String) -> String:
	var v := s.replace("_", " ").split(" ")
	for i in v.size():
		if i == 0 or not v[i] in ["of", "the", "a", "an", "in", "on", "with", "and", "for", "to", "or", "from", "at"]:
			v[i] = Screen.sentence(v[i])
	return " ".join(v)


## A name as it is cut into metal: in capitals, and with an apostrophe that is still there when the
## letters stand so close.
static func cut(s: String) -> String:
	return s.replace("'", "’").to_upper()


## The head of a rack: its name in the metal, a few words on a strip of glass, and the money.
static func rack(c: CanvasItem, r: Rect2, title: String, words: String, sum: String) -> void:
	panel(c, r)
	var m := width(sum, 14, "label")
	var name := fit(cut(title), 13, "title", r.size.x - m - 150.0)
	emboss(c, r.position + Vector2(12.0, 18.0), name, 13, 0, -1.0, SILVER, "title")
	text(c, Vector2(r.end.x - 9.0, r.position.y + 18.0), sum, 14, COIN, "label", 2)
	var x := r.position.x + 24.0 + width(name, 13, "title")
	var s := snap(Rect2(x, r.position.y + 4.0, r.end.x - 21.0 - m - x, 18.0))
	ramp(c, s, Color("00503c"), Color("003d2e"))
	hair(c, Rect2(s.position, Vector2(s.size.x, 1)), Color("001c15"))
	c.draw_polyline([s.position + Vector2(8, 5), s.position + Vector2(12, 9), s.position + Vector2(8, 13)], DIM, 1.6, true)
	text(c, s.position + Vector2(19, 13.6), words, 13, Color("2fae88"), "label", 0, s.size.x - 24.0)


## How many places are taken, and what it all weighs.
static func load_of(v: Array) -> String:
	var n := 0
	var kg := 0.0
	for s in v:
		if s is Dictionary:
			n += 1
			kg += s["weight"]
	return "%d of %d, %.1f kg" % [n, v.size(), kg]


## What somebody said or did, in the middle of a line that is `mid` down: in one row if there is room
## for it, and in no more than two, `step` apart, if there is not.
static func saying(c: CanvasItem, x: float, mid: float, s: String, px: int, step: float, wide: float, col: Color) -> void:
	var v := flow(s, px, wide)
	if v.size() == 1:
		text(c, Vector2(x, mid + px * 0.36), s, px, col)
		return
	text(c, Vector2(x, mid + px * 0.36 - step * 0.5), v[0], px, col)
	text(c, Vector2(x, mid + px * 0.36 + step * 0.5), " ".join(v.slice(1)), px, col, "text", 0, wide)


## A gauge that can go below nothing: two of the usual ones back to back, green to the right of the
## middle and red to the left of it.
static func either(c: CanvasItem, r: Rect2, v: float) -> void:
	r = snap(r)
	var half := Vector2(r.size.x * 0.5, r.size.y)
	bar(c, Rect2(r.position + Vector2(half.x, 0), half), v, "green")
	c.draw_set_transform(Vector2(r.position.x + half.x, 0), 0.0, Vector2(-1, 1))
	bar(c, Rect2(Vector2(0, r.position.y), half), -v, "red")
	c.draw_set_transform(Vector2.ZERO)
	hair(c, Rect2(r.get_center().x - 0.6, r.position.y - 1.0, 1.2, r.size.y + 2.0), SILVER)


## A thread of light, for how much there is of something. `mid`: it can be less than nothing, and
## begins in the middle.
static func thread(c: CanvasItem, r: Rect2, v: float, tone: Color, dark := Color("00251c"), mid := false) -> void:
	r = snap(r)
	c.draw_rect(r, dark)
	var q := Rect2(r.position, Vector2(r.size.x * clampf(v, 0.0, 1.0), r.size.y))
	if mid:
		var m := r.get_center().x
		var w := clampf(v, -1.0, 1.0) * r.size.x * 0.5
		q = Rect2(minf(m, m + w), r.position.y, absf(w), r.size.y)
	q = snap(q)
	if q.size.x > 0.5:
		halo(c, q, Color(tone, 0.16), 4)
		ramp(c, q, tone.lightened(0.30), tone.darkened(0.08))
	if mid:
		hair(c, Rect2(r.get_center().x - 0.6, r.position.y - 1.5, 1.2, r.size.y + 3.0), SILVER)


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


## How much wear is left in a thing, 1 fine to 5 ruined: a short bar for each grade. Of something
## with nothing wrong with it there is nothing to say.
static func wear(c: CanvasItem, r: Rect2, q: int) -> void:
	if q <= 1:
		return
	var n := 5 - clampi(q - 1, 0, 4)
	var h := clampf(r.size.y * 0.088, 3.0, 6.0)
	for i in 5:
		c.draw_rect(snap(Rect2(r.end.x - 5.0, r.end.y - 4.0 - (i + 1) * h, 2.6, h - 1.2)), GRADES[5 - n] if i < n else Color(1, 1, 1, 0.13))


## The picture of a thing, for so many units across: of a weapon, or of a piece of an android, that very one (nothing, while it
## is being drawn).
static func pic(s: Dictionary, world: Object, px: float) -> Texture2D:
	if DroidCard.is_part(s):
		return DroidCard.icon(s, world, px)
	return ArmsCard.icon(s, world, px) if s.has("tone") else world.icon(s["id"], s.get("look", 0))


## What is in a slot: its picture, how many, and what state it is in.
static func stack(c: CanvasItem, r: Rect2, s: Variant, world: Object, dim := false) -> void:
	if not s is Dictionary:
		return
	var q := minf(r.size.x, r.size.y) * 0.86
	var t := pic(s, world, q)
	var part := DroidCard.is_part(s)
	if s.has("tone"):
		ArmsCard.glow(c, r, s, t == null, dim)
	elif part:
		DroidCard.glow(c, r, s, t == null, dim)
	elif t:
		aura(c, r)
	if t:
		c.draw_texture_rect(t, Rect2(r.get_center() - Vector2(q, q) * 0.5, Vector2(q, q)), false, Color(1, 1, 1, 0.35 if dim else 1.0))
	if part:
		DroidCard.mark(c, r, s, dim)
	elif s["max"] == 1:
		wear(c, r, s["q"])
	elif s["n"] > 1:
		over(c, Vector2(r.end.x - 4, r.end.y - 5), str(s["n"]), clampi(int(r.size.y * 0.27), 11, 16), Color("f4fffb"), "label", 2)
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
