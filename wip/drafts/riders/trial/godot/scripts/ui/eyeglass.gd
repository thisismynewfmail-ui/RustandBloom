class_name Eyeglass
extends RefCounted
## What one sees with one's eye to the glass on top of a gun: a round hole in the dark, and in it whatever its maker
## thought one should aim by. Union's marksmen count dots, Verrier's customers get a single hair in a gold ring, and
## what the Visitors look through looks back.

## (the makers, as `bloom_arms::Maker` numbers them)
enum { HOB, VERRIER, UNION, QUIETLINE, RAIJIN, EISENBART, SHIRAKAWA, CINDERLOCK, WRACKHAM, SETHAR, GUTTER, TARNISH, VISITOR, HUSBANDRY, ELDER, NOBODY, WORKS }

## [ring, tint of the glass, what is drawn on it]
const LOOK := {
	UNION: ["23262b", "0a2a1c", "0b0d0b"], EISENBART: ["15161a", "101820", "08090b"], CINDERLOCK: ["6a4a2a", "2c1a08", "140c05"],
	VERRIER: ["b88a35", "16161c", "120e06"], HOB: ["7a5a2c", "1c1408", "120d05"], WRACKHAM: ["94703a", "0c1820", "100c06"],
	QUIETLINE: ["2c2f36", "0c1622", "ff4a4a"], RAIJIN: ["2a2140", "120a2a", "ff5ad8"], TARNISH: ["8a5a34", "0c241c", "120c06"],
	GUTTER: ["5a4636", "1c2a10", "16120a"], VISITOR: ["122a34", "04202a", "6ff0e0"], HUSBANDRY: ["3a2420", "240606", "ff5040"], ELDER: ["17131f", "0a0614", "f0c050"],
	WORKS: ["6a5226", "0a1216", "0c0b0a"],
}


static var _dark: GradientTexture2D


## Clear in the middle, and hardly anything at the edge.
static func _rim() -> Texture2D:
	if _dark == null:
		var g := Gradient.new()
		g.offsets = PackedFloat32Array([0.0, 0.70, 0.86, 0.96, 1.0])
		g.colors = PackedColorArray([Color(1, 1, 1, 0.0), Color(1, 1, 1, 0.0), Color(1, 1, 1, 0.16), Color(1, 1, 1, 0.55), Color(1, 1, 1, 0.9)])
		_dark = GradientTexture2D.new()
		_dark.gradient = g
		_dark.width = 256
		_dark.height = 256
		_dark.fill = GradientTexture2D.FILL_RADIAL
		_dark.fill_from = Vector2(0.5, 0.5)
		_dark.fill_to = Vector2(1.0, 0.5)
	return _dark


## `near`: how much nearer things look. `t`: any clock. `sway`: how the hand trembles, pixels.
## Of whoever has been made into one: `lid`, how far it is down, and `mist`, how far she has breathed on it.
static func paint(on: CanvasItem, size: Vector2, near: float, maker: int, t: float, sway := Vector2.ZERO, charge := 0.0, lid := 0.0, mist := 0.0) -> void:
	var l: Array = LOOK.get(maker, LOOK[UNION])
	var ring := Color(l[0])
	var tint := Color(l[1])
	var ink := Color(l[2])
	var c := size * 0.5 + sway
	var r := size.y * 0.455
	# ---- the glass itself: a little colour, darker toward the rim
	on.draw_circle(c, r, Color(tint, 0.10))
	on.draw_texture_rect(_rim(), Rect2(c - Vector2(r, r), Vector2(r, r) * 2.0), false, tint.darkened(0.6))
	# a light somewhere behind one's shoulder, twice
	on.draw_arc(c, r * 0.93, -2.55, -1.95, 24, Color(1, 1, 1, 0.10), r * 0.022, true)
	on.draw_arc(c, r * 0.88, 0.55, 0.85, 16, Color(1, 1, 1, 0.05), r * 0.016, true)
	_mark(on, c, r, near, maker, ink, t, charge)
	if mist > 0.0 and maker == WORKS:
		on.draw_circle(c, r, Color(0.62, 0.66, 0.68, 0.30 * mist * mist))
		on.draw_texture_rect(_rim(), Rect2(c - Vector2(r, r), Vector2(r, r) * 2.0), false, Color(0.62, 0.66, 0.68, minf(1.4 * mist, 1.0)))
	if lid > 0.0:
		_shut(on, c, r, lid, ring)
	# ---- and the dark round it
	var pts := PackedVector2Array()
	var far := size.length()
	for i in 97:
		var d := Vector2.from_angle(i * TAU / 96.0)
		pts.append(c + d * r)
		pts.append(c + d * far)
	for i in 96:
		on.draw_colored_polygon(PackedVector2Array([pts[i * 2], pts[i * 2 + 1], pts[i * 2 + 3], pts[i * 2 + 2]]), Color.BLACK)
	on.draw_arc(c, r * 1.010, 0.0, TAU, 128, ring, r * 0.022, true)
	on.draw_arc(c, r * 1.024, 0.0, TAU, 128, ring.darkened(0.45), r * 0.010, true)
	on.draw_arc(c, r * 1.004, -2.7, -1.7, 32, ring.lightened(0.45), r * 0.006, true)


## A lid of brass before it, that comes down from above.
static func _shut(on: CanvasItem, c: Vector2, r: float, lid: float, ring: Color) -> void:
	var low := -1.0 + 2.04 * minf(lid, 1.0)
	var pts := PackedVector2Array()
	for i in 33:
		var x := -1.0 + i / 16.0
		pts.append(c + Vector2(x, -sqrt(maxf(1.0 - x * x, 0.0))) * r)
	for i in 33:
		var x := 1.0 - i / 16.0
		var y := minf(low + 0.16 * (1.0 - x * x), sqrt(maxf(1.0 - x * x, 0.0)))
		pts.append(c + Vector2(x, maxf(y, -sqrt(maxf(1.0 - x * x, 0.0)))) * r)
	on.draw_colored_polygon(pts, Color("080706"))
	on.draw_polyline(pts.slice(33), ring.darkened(0.25), r * 0.014, true)


static func _mark(on: CanvasItem, c: Vector2, r: float, near: float, maker: int, ink: Color, t: float, charge: float) -> void:
	var w := maxf(r * 0.0045, 1.0)
	var bar := func(a: Vector2, b: Vector2, wide: float, col: Color) -> void: on.draw_line(c + a * r, c + b * r, col, wide, true)
	match maker:
		EISENBART:
			# a post and two bars, thick, with nothing in between
			bar.call(Vector2(0, 0.98), Vector2(0, 0.03), w * 5.0, ink)
			bar.call(Vector2(-0.98, 0), Vector2(-0.16, 0), w * 5.0, ink)
			bar.call(Vector2(0.16, 0), Vector2(0.98, 0), w * 5.0, ink)
			on.draw_colored_polygon(PackedVector2Array([c, c + Vector2(-w * 2.5, r * 0.035), c + Vector2(w * 2.5, r * 0.035)]), ink)
		CINDERLOCK:
			# an iron cross with a gap, and rungs down it for how far a hot barrel drops them
			for d: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.DOWN, Vector2.UP]:
				bar.call(d * 0.10, d * 0.98, w * 1.6, ink)
				bar.call(d * 0.62, d * 0.98, w * 5.5, ink)
			for i in 4:
				var y := 0.16 + i * 0.09
				bar.call(Vector2(-0.06 + i * 0.010, y), Vector2(0.06 - i * 0.010, y), w * 1.6, ink)
			on.draw_arc(c, r * 0.10, 0.0, TAU, 6, Color("d08a30"), w * 1.6, true)
		VERRIER, HOB:
			# one hair across, one down, and a ring about where they meet
			bar.call(Vector2(-0.98, 0), Vector2(0.98, 0), w * 0.8, ink)
			bar.call(Vector2(0, -0.98), Vector2(0, 0.98), w * 0.8, ink)
			on.draw_arc(c, r * 0.07, 0.0, TAU, 40, Color("d8a840"), w * 1.4, true)
		WRACKHAM:
			# a horizon to keep level, and degrees along it
			bar.call(Vector2(-0.98, 0), Vector2(0.98, 0), w, ink)
			for i in range(-9, 10):
				bar.call(Vector2(i * 0.1, -0.012 if i % 3 else -0.03), Vector2(i * 0.1, 0.012 if i % 3 else 0.03), w, ink)
			bar.call(Vector2(0, 0.02), Vector2(0, 0.22), w * 1.4, ink)
			on.draw_arc(c + Vector2(0, r * 0.22), r * 0.03, 0.0, PI, 14, ink, w * 1.4, true)
		QUIETLINE:
			on.draw_circle(c, r * 0.010, ink, true, -1, true)
			on.draw_arc(c, r * 0.16, 0.25, PI - 0.25, 30, Color(ink, 0.55), w * 1.2, true)
		RAIJIN:
			# chevrons that close as the coil winds up
			for i in 3:
				var y := 0.03 + i * (0.075 - 0.03 * charge)
				var half := 0.035 + i * 0.012
				bar.call(Vector2(-half, y + half), Vector2(0, y), w * 1.8, Color(ink, 0.95 - i * 0.2))
				bar.call(Vector2(0, y), Vector2(half, y + half), w * 1.8, Color(ink, 0.95 - i * 0.2))
			for s: float in [-1.0, 1.0]:
				bar.call(Vector2(s * 0.42, -0.12), Vector2(s * 0.42, 0.12), w * 1.4, Color("5fe0ff", 0.7))
			on.draw_arc(c, r * 0.42, -0.9 * charge, 0.9 * charge, 24, Color("5fe0ff", 0.8), w * 2.2, true)
		TARNISH, GUTTER:
			# scratched in with a nail, and not quite straight
			bar.call(Vector2(-0.80, 0.022), Vector2(-0.045, -0.002), w * 1.7, ink)
			bar.call(Vector2(0.050, 0.004), Vector2(0.86, -0.030), w * 1.7, ink)
			bar.call(Vector2(0.012, 0.92), Vector2(-0.002, 0.050), w * 1.7, ink)
			bar.call(Vector2(-0.006, -0.050), Vector2(0.020, -0.80), w * 1.7, ink)
			if maker == GUTTER:
				# (it was the bottom of a bottle)
				for i in 4:
					on.draw_arc(c + Vector2(r * 0.03, r * 0.02), r * (0.5 + i * 0.13), i * 1.3, i * 1.3 + 2.4, 48, Color("9ad070", 0.07), w * 6.0, true)
				bar.call(Vector2(0.34, -0.98), Vector2(0.52, -0.40), w, Color(1, 1, 1, 0.22))
				bar.call(Vector2(0.52, -0.40), Vector2(0.44, -0.10), w, Color(1, 1, 1, 0.16))
				bar.call(Vector2(0.52, -0.40), Vector2(0.90, -0.24), w, Color(1, 1, 1, 0.16))
		VISITOR:
			# it narrows as an eye does
			var wide := 0.055 + 0.02 * sin(t * 1.7) - 0.03 * charge
			var slit := PackedVector2Array()
			for i in 33:
				var a := i / 32.0 * TAU
				slit.append(c + Vector2(sin(a) * wide * absf(cos(a * 0.5)) * 1.2, -cos(a) * 0.30) * r)
			on.draw_polyline(slit, Color(ink, 0.85), w * 1.6, true)
			for i in 3:
				var q := t * (0.3 + 0.17 * i) * (1 if i % 2 else -1)
				for j in 3:
					on.draw_arc(c, r * (0.40 + i * 0.11), q + j * TAU / 3.0, q + j * TAU / 3.0 + 1.1 - i * 0.25, 20, Color(ink, 0.42 - i * 0.1), w * 1.6, true)
			on.draw_circle(c, r * 0.007, Color.WHITE, true, -1, true)
		WORKS:
			# (it is what somebody sees with. There is nothing drawn on it: one looks at whatever she looks at, and round the rim is the colour of her eye)
			for i in 72:
				var d := Vector2.from_angle(i * TAU / 72.0 + 0.03 * sin(i * 7.0))
				bar.call(d * (0.93 + 0.03 * sin(i * 3.7)), d * 0.995, w * 0.9, Color("3a5560", 0.30))
			on.draw_circle(c, r * 0.006, Color(ink, 0.75), true, -1, true)
		HUSBANDRY, ELDER, SETHAR:
			for i in 4:
				var a := i * PI / 2 + PI / 4
				var d := Vector2.from_angle(a)
				bar.call(d * 0.10, d * 0.26, w * 2.4, ink)
			on.draw_circle(c, r * 0.008, ink, true, -1, true)
		_:
			# a thin cross, dots every tenth of the way to the rim, a scale to lay a man's height against
			for d: Vector2 in [Vector2.LEFT, Vector2.RIGHT, Vector2.DOWN, Vector2.UP]:
				bar.call(d * 0.02, d * 0.98, w * 0.9, ink)
				bar.call(d * 0.70, d * 0.98, w * 4.0, ink)
				for i in range(1, 7):
					on.draw_circle(c + d * r * i * 0.10, w * (2.1 if i == 5 else 1.5), ink, true, -1, true)
			for i in 5:
				var h := 0.30 / (i + 1.0)
				bar.call(Vector2(-0.52 + i * 0.075, 0.46), Vector2(-0.52 + i * 0.075, 0.46 - h), w * 1.2, ink)
			bar.call(Vector2(-0.56, 0.46), Vector2(-0.18, 0.46), w * 1.2, ink)
	if near >= 3.4 and maker != VISITOR:
		# breath on the glass, now and then
		on.draw_circle(c + Vector2(0, r * 0.7), r * 0.5, Color(1, 1, 1, 0.012 + 0.012 * sin(t * 0.9)))
