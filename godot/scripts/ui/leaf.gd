class_name Leaf
## What it looks like that something is written on: a letter, a stone, a wall, a child's crayons. What it says is the world's
## business (`life/pen.rs`); how the words lie on it is decided here. Books and whatever else has many pages are read
## in the window that `pages.gd` has for them.

## how large it is, what it is written on, in which hand, how tall the letters are, in which ink, and whether the words stand in the middle
const KINDS := {
	"Letter": [Vector2(580, 730), "paper", "hand", 25, "2a2746", 0],
	"Note": [Vector2(430, 340), "pinned", "hand", 32, "23222e", 1],
	"Recipe": [Vector2(600, 460), "card", "hand", 27, "3a2a20", 0],
	"Poster": [Vector2(500, 690), "bill", "text", 21, "2a221e", 1],
	"Orders": [Vector2(610, 730), "paper", "text", 18, "26222a", 0],
	"On the wall": [Vector2(880, 420), "wall", "scrawl", 54, "efe8da", 1],
	"Gravestone": [Vector2(480, 640), "stone", "carved", 26, "343438", 1],
	"Inscription": [Vector2(720, 470), "brass", "carved", 24, "35260e", 1],
	"Drawing": [Vector2(760, 640), "crayon", "child", 32, "3a5ac0", 1],
	"Drawn map": [Vector2(840, 660), "map", "hand", 25, "4a3426", 0],
	"Sign": [Vector2(600, 430), "board", "text", 21, "f0e4c4", 1],
	"Prices": [Vector2(480, 640), "slate", "child", 25, "eef0ec", 0],
	"On the board": [Vector2(780, 500), "chalk", "child", 36, "eef0ec", 0],
	"Signpost": [Vector2(660, 380), "board", "text", 23, "f0e4c4", 0],
	# what the scrap works prints is drawn by whoever draws its desks (`works_iron.gd`)
	"Ticket": [Vector2(420, 600), "works", "text", 17, "2a251f", 0], "Docket": [Vector2(360, 600), "works", "text", 17, "2a251f", 0], "Form": [Vector2(560, 700), "works", "text", 18, "2a251f", 0],
	"Dues": [Vector2(520, 700), "works", "text", 18, "2a251f", 0], "Slip": [Vector2(340, 600), "works", "text", 16, "2a251f", 0],
}

static var _grain: Texture2D


## White, and as thick as the noise is there: for whatever is not quite even.
static func grain() -> Texture2D:
	if _grain == null:
		var n := FastNoiseLite.new()
		n.frequency = 0.11
		n.fractal_octaves = 6
		n.fractal_gain = 0.62
		var d := n.get_seamless_image(256, 256).get_data()
		var o := PackedByteArray()
		o.resize(d.size() * 4)
		o.fill(255)
		for i in d.size():
			o[i * 4 + 3] = clampi((d[i] - 70) * 3 / 2, 0, 255)
		_grain = ImageTexture.create_from_image(Image.create_from_data(256, 256, false, Image.FORMAT_RGBA8, o))
	return _grain


static func _step(px: int, kind: String) -> float:
	return px * (1.1 if kind in ["hand", "child"] else (1.0 if kind == "scrawl" else 1.42))


## Where the words may stand: from the edge, from the top, to the bottom.
static func _room(ground: String, s: Vector2) -> Rect2:
	match ground:
		"pinned": return Rect2(34, 52, s.x - 68, s.y - 82)
		"bill": return Rect2(44, 124, s.x - 88, s.y - 168)
		"wall": return Rect2(60, 70, s.x - 120, s.y - 130)
		"stone": return Rect2(56, 128, s.x - 112, s.y - 200)
		"brass": return Rect2(64, 112, s.x - 128, s.y - 160)
		"crayon": return Rect2(40, s.y - 138, s.x - 80, 112)
		"map": return Rect2(48, s.y * 0.56, s.x - 96, s.y * 0.44 - 34)
		"board": return Rect2(56, 118, s.x - 112, s.y - 160)
		"slate", "chalk": return Rect2(52, 112, s.x - 104, s.y - 160)
	return Rect2(54, 58, s.x - 108, s.y - 104)


## What of the sheet the words may have: whoever is wanted has their picture under them.
static func _space(kind: String, title: String) -> Rect2:
	var q: Array = KINDS[kind]
	var r := _room(q[1], q[0])
	if q[1] == "bill" and title.to_upper() in ["WANTED", "MISSING"]:
		r.size.y -= 176.0
	return r


## How tall the letters are: whoever has little to say on a large sheet says it large.
static func _tall(kind: String, title: String, words: String) -> int:
	var q: Array = KINDS[kind]
	if not q[1] in ["bill", "stone", "brass", "board", "wall", "map", "pinned", "slate"]:
		return q[3]
	var r := _space(kind, title)
	var px := int(q[3] * (1.35 if q[1] in ["wall", "pinned", "map", "slate"] else 1.75))
	while px > q[3] and UI.flow(words, px, r.size.x, q[2]).size() * _step(px, q[2]) > r.size.y * 0.86:
		px -= 1
	return px


static func _fits(kind: String, title: String, px: int) -> int:
	return maxi(int(_space(kind, title).size.y / _step(px, KINDS[kind][2])), 1)


## How many sheets of it there are.
static func sheets(kind: String, title: String, words: String) -> int:
	if KINDS[kind][1] == "works":
		return 1
	var px := _tall(kind, title, words)
	return maxi(ceili(UI.flow(words, px, _space(kind, title).size.x, KINDS[kind][2]).size() / float(_fits(kind, title, px))), 1)


## Lay it on the table in front of whoever reads. Returns where it lies.
static func show(c: Screen, kind: String, title: String, words: String, leaf: int) -> Rect2:
	var q: Array = KINDS[kind]
	if q[1] == "works":
		return load("res://scripts/ui/works_iron.gd").leaf(c, kind, words)
	var ground: String = q[1]
	var font: String = q[2]
	var px := _tall(kind, title, words)
	var ink := Color(q[4] as String)
	var r := RandomNumberGenerator.new()
	r.seed = hash(title + words.left(40))
	var full: Vector2 = q[0]
	var room := _space(kind, title)
	var lines := UI.flow(words, px, room.size.x, font)
	var fit := _fits(kind, title, px)
	lines = lines.slice(leaf * fit, (leaf + 1) * fit)
	# a short letter is on a short sheet
	var step := _step(px, font)
	var s := full
	if ground in ["paper", "card", "slate"]:
		s.y = clampf(room.position.y + lines.size() * step + 62.0, full.y * 0.45, full.y)
	var k := minf(1.0, (c.size.y - 110.0) / s.y)
	var turn := r.randf_range(-0.018, 0.018) if ground in ["paper", "pinned", "card", "crayon", "map", "bill"] else 0.0
	var mid := Vector2(c.size.x * 0.5, (c.size.y - 66.0) * 0.5 + 22.0 * pow(1.0 - clampf(c.age / 0.22, 0.0, 1.0), 3.0))
	c.draw_set_transform_matrix(Transform2D(turn, Vector2(k, k), 0.0, mid) * Transform2D(0.0, -s * 0.5))
	_ground(c, ground, s, r, title)
	# ---- the words
	var top := room.position.y + px
	if ground in ["bill", "brass", "board", "slate", "chalk"]:
		_head(c, ground, title, s, ink)
	if q[5] == 1:
		# in the middle of the room there is
		var spare := room.size.y - lines.size() * step
		top += maxf(spare * (0.5 if ground in ["wall", "pinned", "crayon", "brass", "board"] else 0.30), 0.0)
	for i in lines.size():
		var p := Vector2(s.x * 0.5 if q[5] == 1 else room.position.x, top + i * step)
		if font in ["hand", "child", "scrawl"]:
			# nobody writes along a ruler
			p += Vector2(r.randf_range(-1.6, 1.6), r.randf_range(-1.2, 1.2)) * (px / 26.0)
		_line(c, ground, lines[i], p, font, int(px * 1.36) if ground == "stone" and i == 0 and leaf == 0 else px, ink, q[5], r)
	c.draw_set_transform_matrix(Transform2D.IDENTITY)
	return Rect2(mid - s * 0.5 * k, s * k)


static func _line(c: Screen, ground: String, t: String, p: Vector2, font: String, px: int, ink: Color, mid: int, r: RandomNumberGenerator) -> void:
	match ground:
		"stone", "brass":
			# cut into it: the light catches the lower edge
			UI.text(c, p + Vector2(0.8, 1.6), t, px, Color(1, 1, 1, 0.34), font, mid)
			UI.text(c, p, t, px, Color(ink, 0.92), font, mid)
		"wall":
			for i in 3:
				UI.text(c, p + Vector2(r.randf_range(-1.8, 1.8), r.randf_range(-1.8, 1.8)), t, px, Color(ink, 0.42), font, mid)
		"slate", "chalk":
			UI.text(c, p, t, px, Color(ink, 0.86), font, mid)
			UI.text(c, p + Vector2(0.9, 0.5), t, px, Color(ink, 0.22), font, mid)
		_:
			UI.text(c, p, t, px, ink, font, mid)


static func _head(c: Screen, ground: String, title: String, s: Vector2, ink: Color) -> void:
	var font := "carved" if ground in ["brass", "board"] else ("child" if ground in ["slate", "chalk"] else "head")
	var px := 46 if font != "head" else 30
	var t := title.to_upper() if ground == "bill" else Screen.sentence(title)
	while px > 15 and UI.width(t, px, font) > s.x - 84.0:
		px -= 1
	var y := 84.0
	if ground == "brass":
		UI.text(c, Vector2(s.x * 0.5 + 0.8, y + 1.6), t, px, Color(1, 1, 1, 0.4), font, 1)
	UI.text(c, Vector2(s.x * 0.5, y), t, px, ink, font, 1)
	if ground == "bill":
		c.draw_rect(Rect2(44, y + 14, s.x - 88, 3), Color(ink, 0.8))
		c.draw_rect(Rect2(44, y + 20, s.x - 88, 1), Color(ink, 0.6))


# ------------------------------------------------------------- what it is written on

static func _shape(c: Screen, pts: PackedVector2Array, tone: Color, dirt: Color) -> void:
	c.draw_colored_polygon(pts, tone)
	var uv := PackedVector2Array()
	for p in pts:
		uv.append(p / 256.0)
	c.draw_colored_polygon(pts, dirt, uv, grain())


## A sheet whose edges were cut by hand, or torn.
static func _sheet(s: Vector2, rough: float, r: RandomNumberGenerator) -> PackedVector2Array:
	var v := PackedVector2Array()
	var side := func(a: Vector2, b: Vector2) -> void:
		var n := int(a.distance_to(b) / 26.0)
		for i in n:
			var p := a.lerp(b, i / float(n))
			v.append(p + Vector2(r.randf_range(-rough, rough), r.randf_range(-rough, rough)))
	side.call(Vector2.ZERO, Vector2(s.x, 0))
	side.call(Vector2(s.x, 0), s)
	side.call(s, Vector2(0, s.y))
	side.call(Vector2(0, s.y), Vector2.ZERO)
	return v


static func _shade(c: Screen, pts: PackedVector2Array, far := 10.0) -> void:
	for i in 4:
		var o := PackedVector2Array()
		for p in pts:
			o.append(p + Vector2(far * 0.4, far) * (0.4 + i * 0.32))
		c.draw_colored_polygon(o, Color(0, 0, 0, 0.13))


static func _ground(c: Screen, ground: String, s: Vector2, r: RandomNumberGenerator, title: String) -> void:
	match ground:
		"paper", "pinned", "card", "crayon", "map":
			var tone := Color({"paper": "efe4cb", "pinned": "f2ead2", "card": "f4ecd8", "crayon": "f5efe0", "map": "e3d3a8"}[ground] as String).darkened(r.randf() * 0.05)
			var pts := _sheet(s, 2.6 if ground == "map" else 1.1, r)
			_shade(c, pts)
			_shape(c, pts, tone, Color(0.42, 0.28, 0.10, 0.17 if ground == "map" else 0.09))
			if ground in ["paper", "map"]:
				# it has been folded
				for y in ([0.34, 0.67] if ground == "paper" else [0.5]):
					c.draw_line(Vector2(2, s.y * y), Vector2(s.x - 2, s.y * y), Color(0.3, 0.2, 0.1, 0.15), 1.6)
					c.draw_line(Vector2(2, s.y * y + 2), Vector2(s.x - 2, s.y * y + 2), Color(1, 1, 1, 0.35), 1.4)
			if ground == "map":
				c.draw_line(Vector2(s.x * 0.5, 2), Vector2(s.x * 0.5, s.y - 2), Color(0.3, 0.2, 0.1, 0.15), 1.6)
			if r.randf() < 0.4:
				# somebody put a cup on it
				var p := Vector2(r.randf_range(0.6, 0.86) * s.x, r.randf_range(0.7, 0.88) * s.y)
				c.draw_arc(p, 38.0, 0.3, 5.8, 40, Color(0.42, 0.24, 0.08, 0.16), 4.0, true)
			if ground == "pinned":
				_nail(c, Vector2(s.x * 0.5, 20))
			if ground == "card":
				c.draw_line(Vector2(26, 40), Vector2(s.x - 26, 40), Color("b05a4a", 0.6), 1.5)
			if ground == "crayon":
				_crayon(c, s, r)
			if ground == "map":
				_map(c, s, r)
		"bill":
			var pts := _sheet(s, 1.6, r)
			_shade(c, pts, 5.0)
			_shape(c, pts, Color(["e6d2a0", "ead9b8", "dcc49a", "e2c8b4", "cfd2bc"][r.randi() % 5] as String), Color(0.35, 0.22, 0.1, 0.15))
			for x in [16.0, s.x - 16.0]:
				for y in [16.0, s.y - 16.0]:
					_nail(c, Vector2(x, y))
			if title.to_upper() in ["WANTED", "MISSING"]:
				_face(c, Vector2(s.x * 0.5, s.y - 150), r)
		"wall":
			var pts := PackedVector2Array([Vector2.ZERO, Vector2(s.x, 0), s, Vector2(0, s.y)])
			_shade(c, pts, 6.0)
			_shape(c, pts, Color("5c4a44"), Color(0, 0, 0, 0.30))
			var h := 30.0
			for j in ceili(s.y / h):
				c.draw_line(Vector2(0, j * h), Vector2(s.x, j * h), Color("2e2422", 0.75), 2.5)
				for i in ceili(s.x / 74.0) + 1:
					var x := i * 74.0 - (37.0 if j % 2 == 1 else 0.0)
					if x > 0.0 and x < s.x:
						c.draw_line(Vector2(x, j * h), Vector2(x, minf((j + 1) * h, s.y)), Color("2e2422", 0.75), 2.5)
					if r.randf() < 0.22:
						c.draw_rect(Rect2(maxf(x, 0.0) + 2, j * h + 2, clampf(s.x - x, 0.0, 74.0) - 4, minf(h, s.y - j * h) - 3).abs(), Color(1.0, 0.72, 0.6, 0.05 + r.randf() * 0.05))
		"stone":
			var pts := PackedVector2Array()
			for i in 25:
				var a := PI + PI * i / 24.0
				pts.append(Vector2(s.x * 0.5 + cos(a) * s.x * 0.5, s.y * 0.26 + sin(a) * s.y * 0.26))
			pts.append_array(PackedVector2Array([Vector2(s.x, s.y), Vector2(0, s.y)]))
			_shade(c, pts, 8.0)
			_shape(c, pts, Color("9c9a94"), Color(0.12, 0.14, 0.12, 0.26))
			var inner := PackedVector2Array()
			for p in pts:
				inner.append(p.lerp(s * 0.5, 0.055))
			inner.append(inner[0])
			c.draw_polyline(inner, Color(0.16, 0.16, 0.17, 0.42), 2.0, true)
			# moss, from the ground up
			for i in 46:
				c.draw_circle(Vector2(r.randf() * s.x, s.y - pow(r.randf(), 2.4) * 88.0), r.randf_range(3.0, 11.0), Color("5e7038", 0.20))
		"brass":
			var pts := PackedVector2Array([Vector2.ZERO, Vector2(s.x, 0), s, Vector2(0, s.y)])
			_shade(c, pts, 7.0)
			_shape(c, pts, Color("b8924a"), Color(0.25, 0.14, 0.02, 0.15))
			for i in 7:
				c.draw_rect(Rect2(0, i * s.y / 7.0, s.x, s.y / 14.0), Color(1.0, 0.95, 0.7, 0.05))
			UI.frame(c, Rect2(Vector2(20, 20), s - Vector2(40, 40)), Color("4a3410", 0.7), 2.0)
			for x in [30.0, s.x - 30.0]:
				for y in [30.0, s.y - 30.0]:
					c.draw_circle(Vector2(x, y), 7.0, Color("7a5a20"))
					c.draw_line(Vector2(x - 4, y - 3), Vector2(x + 4, y + 3), Color("2e2008"), 2.0)
		"board", "slate", "chalk":
			var pts := PackedVector2Array([Vector2.ZERO, Vector2(s.x, 0), s, Vector2(0, s.y)])
			_shade(c, pts, 8.0)
			_shape(c, pts, Color({"board": "3e4a34", "slate": "2a2c30", "chalk": "22382e"}[ground] as String), Color(1, 1, 1, 0.045))
			for w in [Rect2(0, 0, s.x, 20), Rect2(0, s.y - 20, s.x, 20), Rect2(0, 20, 20, s.y - 40), Rect2(s.x - 20, 20, 20, s.y - 40)]:
				c.draw_rect(w, Color("7a5230"))
				c.draw_texture_rect(grain(), w, true, Color(0.2, 0.1, 0.0, 0.42))
				UI.frame(c, w, Color("3a2412", 0.7), 1.0)


static func _nail(c: Screen, p: Vector2) -> void:
	c.draw_circle(p + Vector2(2, 3), 6.0, Color(0, 0, 0, 0.3))
	c.draw_circle(p, 5.5, Color("4a4a50"))
	c.draw_circle(p - Vector2(1.6, 1.8), 1.8, Color("b4b8c0"))


## Somebody's face, as far as whoever drew it can remember.
static func _face(c: Screen, p: Vector2, r: RandomNumberGenerator) -> void:
	var ink := Color("2a221e")
	c.draw_rect(Rect2(p - Vector2(66, 78), Vector2(132, 156)), Color(ink, 0.14))
	UI.frame(c, Rect2(p - Vector2(66, 78), Vector2(132, 156)), ink, 2.0)
	var pts := PackedVector2Array()
	for i in 29:
		var a := TAU * i / 28.0
		pts.append(p + Vector2(cos(a) * (32.0 + r.randf() * 1.5), sin(a) * 40.0 - 12.0))
	c.draw_colored_polygon(PackedVector2Array([p + Vector2(-58, 76), p + Vector2(-40, 36), p + Vector2(40, 36), p + Vector2(58, 76)]), Color(ink, 0.75))
	c.draw_colored_polygon(pts, Color("d8c4a0"))
	c.draw_polyline(pts, ink, 2.0, true)
	for x in [-12.0, 12.0]:
		c.draw_circle(p + Vector2(x, -16), 2.6, ink)
		c.draw_line(p + Vector2(x - 7, -25 - r.randf() * 3.0), p + Vector2(x + 6, -25 - r.randf() * 3.0), ink, 2.4)
	c.draw_line(p + Vector2(0, -12), p + Vector2(-3.0 + r.randf() * 6.0, 0), ink, 1.8)
	c.draw_line(p + Vector2(-9, 11), p + Vector2(10, 9 + r.randf() * 5.0), ink, 2.2)
	for i in 18:
		var a := PI + PI * (i + 0.5) / 18.0
		var e := p + Vector2(cos(a) * 33.0, sin(a) * 41.0 - 12.0)
		c.draw_line(e, e + Vector2(r.randf_range(-7, 7), 6.0 + r.randf() * 14.0), ink, 2.0)


# ------------------------------------------------------------- drawn by hand

static func _wax(c: Screen, a: Array, col: Color, w: float, r: RandomNumberGenerator) -> void:
	for i in 3:
		var v := PackedVector2Array()
		for p in a:
			v.append(p + Vector2(r.randf_range(-1.7, 1.7), r.randf_range(-1.7, 1.7)))
		c.draw_polyline(v, Color(col, 0.46), w * r.randf_range(0.6, 1.0), true)


## Filled in from side to side, and over the edge.
static func _scribble(c: Screen, q: Rect2, col: Color, r: RandomNumberGenerator) -> void:
	var v := []
	var n := int(q.size.y / 5.5)
	for i in n:
		v.append(Vector2(q.position.x + r.randf_range(-3, 4) if i % 2 == 0 else q.end.x + r.randf_range(-4, 3), q.position.y + i * q.size.y / n))
	_wax(c, v, col, 5.0, r)


static func _somebody(c: Screen, foot: Vector2, h: float, col: Color, r: RandomNumberGenerator, glad := true) -> void:
	var head := foot - Vector2(0, h)
	var k := h / 100.0
	var ring := []
	for i in 15:
		ring.append(head + Vector2(cos(TAU * i / 14.0), sin(TAU * i / 14.0)) * 15.0 * k)
	_wax(c, ring, Color("2e2622"), 3.0, r)
	for x in [-5.0, 5.0]:
		c.draw_circle(head + Vector2(x, -3) * k, 1.8, Color("2e2622"))
	c.draw_arc(head + Vector2(0, 2 if glad else 9) * k, 6.0 * k, 0.4 if glad else PI + 0.4, PI - 0.4 if glad else TAU - 0.4, 8, Color("c03a38"), 2.0, true)
	var hip := head + Vector2(0, 58) * k
	_scribble(c, Rect2(head + Vector2(-9, 17) * k, Vector2(18, 38) * k), col, r)
	for x in [-1.0, 1.0]:
		_wax(c, [head + Vector2(0, 26) * k, head + Vector2(27 * x, 16 + r.randf() * 22.0) * k], Color("2e2622"), 3.0, r)
		_wax(c, [hip, foot + Vector2(11 * x, 0) * k], Color("2e2622"), 3.0, r)


static func _crayon(c: Screen, s: Vector2, r: RandomNumberGenerator) -> void:
	var g := s.y - 150.0
	var green := []
	for i in 13:
		green.append(Vector2(26 + i * (s.x - 52) / 12.0, g + r.randf_range(-3, 5)))
	for i in 3:
		_wax(c, green, Color("4e9a3e"), 7.0, r)
	# the sun, in the corner where it lives
	var sun := Vector2(74, 72) if r.randf() < 0.5 else Vector2(s.x - 74, 72)
	for i in 4:
		var ring := []
		for j in 13:
			ring.append(sun + Vector2(cos(TAU * j / 12.0), sin(TAU * j / 12.0)) * (8.0 + i * 8.0))
		_wax(c, ring, Color("f0b42a"), 6.0, r)
	for i in 9:
		var a := TAU * i / 9.0
		_wax(c, [sun + Vector2(cos(a), sin(a)) * 42.0, sun + Vector2(cos(a), sin(a)) * 62.0], Color("f0b42a"), 4.0, r)
	# where we live
	var h := Rect2(s.x * r.randf_range(0.50, 0.58), g - 150, 170, 150)
	_scribble(c, h, Color(["d8604a", "e0a050", "7a9ad0", "c878a0"][r.randi() % 4] as String), r)
	_wax(c, [h.position, h.position + Vector2(170, 0), h.end, h.position + Vector2(0, 150), h.position], Color("5a2e22"), 4.0, r)
	_wax(c, [h.position + Vector2(-14, 0), h.position + Vector2(85, -78), h.position + Vector2(184, 0), h.position + Vector2(-14, 0)], Color("8a3a6a"), 6.0, r)
	_scribble(c, Rect2(h.position + Vector2(66, 82), Vector2(38, 66)), Color("6e4426"), r)
	for x in [16.0, 118.0]:
		var w := Rect2(h.position + Vector2(x, 26), Vector2(36, 34))
		c.draw_rect(w, Color("f8f0b0", 0.9))
		_wax(c, [w.position, Vector2(w.end.x, w.position.y), w.end, Vector2(w.position.x, w.end.y), w.position], Color("3a5a90"), 3.0, r)
		_wax(c, [Vector2(w.get_center().x, w.position.y), Vector2(w.get_center().x, w.end.y)], Color("3a5a90"), 2.0, r)
	var smoke := []
	for i in 16:
		smoke.append(h.position + Vector2(134 + sin(i * 0.9) * 9.0 + i * 2.6, -66 - i * 5.0))
	_wax(c, smoke, Color("8a8a92"), 3.0, r)
	# us
	var n := r.randi_range(2, 4)
	for i in n:
		var tall := [104.0, 96.0, 62.0, 48.0][i] as float
		_somebody(c, Vector2(s.x * 0.12 + i * 66.0, g), tall, Color(["3a5ac0", "c03a78", "3a9a6a", "e08a2a"][(i + r.randi() % 2) % 4] as String), r)
	# and the other one
	if r.randf() < 0.45:
		var p := Vector2(s.x - 44, g)
		var k := Color("241c26")
		_wax(c, [p, p + Vector2(-6, -120), p + Vector2(-20, -236)], k, 7.0, r)
		_wax(c, [p + Vector2(-6, -120), p + Vector2(18, 0)], k, 6.0, r)
		for i in 3:
			for x in [-1.0, 1.0]:
				var a := p + Vector2(-16 + i * 3.0, -210 + i * 26.0)
				_wax(c, [a, a + Vector2(38 * x, 20 + i * 5), a + Vector2(30 * x, 62 + i * 9)], k, 4.0, r)
		c.draw_circle(p + Vector2(-20, -250), 17.0, Color(k, 0.9))
		for x in [-6.0, 6.0]:
			c.draw_circle(p + Vector2(-20 + x, -252), 3.2, Color("e03a2a"))


static func _map(c: Screen, s: Vector2, r: RandomNumberGenerator) -> void:
	var ink := Color("4a3426")
	var q := Rect2(44, 40, s.x - 88, s.y * 0.5 - 44)
	# hills
	for i in 9:
		var p := q.position + Vector2(r.randf_range(0.05, 0.92) * q.size.x, r.randf_range(0.08, 0.62) * q.size.y)
		var w := r.randf_range(18, 34)
		c.draw_polyline(PackedVector2Array([p + Vector2(-w, w * 0.8), p + Vector2(-w * 0.2, 0), p + Vector2(w * 0.1, 3), p + Vector2(w, w * 0.8)]), Color(ink, 0.8), 2.0, true)
		for j in 3:
			c.draw_line(p + Vector2(w * (0.2 + j * 0.2), 4 + w * 0.18 * j), p + Vector2(w * (0.1 + j * 0.2), w * 0.45 + 5 * j), Color(ink, 0.45), 1.2)
	# water
	for o in [0.0, 6.0]:
		var v := PackedVector2Array()
		for i in 32:
			v.append(q.position + Vector2(q.size.x * i / 31.0, q.size.y * 0.80 + sin(i * 0.42 + r.seed % 7) * 15.0 + o))
		c.draw_polyline(v, Color("3e7290", 0.75), 1.8, true)
	# trees, for as long as one had the patience
	for i in 12:
		var p := q.position + Vector2(r.randf_range(0.62, 0.98) * q.size.x, r.randf_range(0.5, 0.74) * q.size.y)
		c.draw_line(p, p + Vector2(0, 9), ink, 1.6)
		c.draw_arc(p - Vector2(0, 5), 7.0, 0, TAU, 10, Color("4a6a3a"), 1.8, true)
	# the way, and where it stops
	var a := q.position + Vector2(18, q.size.y - 14)
	var b := q.position + Vector2(r.randf_range(0.62, 0.86) * q.size.x, r.randf_range(0.14, 0.34) * q.size.y)
	var bend := q.position + Vector2(q.size.x * 0.42, r.randf_range(0.5, 1.0) * q.size.y * 0.7)
	var red := Color("a52c22")
	for i in 26:
		var t := i / 26.0
		c.draw_line(a.lerp(bend, t).lerp(bend.lerp(b, t), t), a.lerp(bend, t + 0.021).lerp(bend.lerp(b, t + 0.021), t + 0.021), red, 3.0, true)
	for d in [Vector2(11, 11), Vector2(11, -11)]:
		c.draw_line(b - d, b + d, red, 4.0, true)
	c.draw_rect(Rect2(a - Vector2(9, 5), Vector2(14, 11)), ink)
	c.draw_colored_polygon(PackedVector2Array([a + Vector2(-13, -5), a + Vector2(-2, -15), a + Vector2(9, -5)]), ink)
	# north, more or less
	var n := Vector2(s.x - 74, 80)
	c.draw_line(n + Vector2(0, 26), n + Vector2(0, -24), ink, 2.0, true)
	c.draw_colored_polygon(PackedVector2Array([n + Vector2(-7, -12), n + Vector2(0, -32), n + Vector2(7, -12)]), ink)
	c.draw_line(n + Vector2(-16, 4), n + Vector2(16, 4), ink, 1.6, true)
	UI.text(c, n + Vector2(0, -36), "N", 24, ink, "hand", 1)
