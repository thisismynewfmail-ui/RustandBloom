extends RefCounted
## What the desks of a scrap works are made of. In the municipal house that is enamel, brass and bone, gone brown wherever hands have been; in the black one
## lacquer, steel, and a lamp that is red whatever it means. Levers, a dial, wheels with figures on them, the red one, plates of zinc, and the paper that comes
## out of a slot: how all that looks is decided here, and what it does on the pages that have it on them (`works_desk.gd`, `works_intake.gd`, `works_tally.gd`).

## The two houses: iron from above to below, its edge, enamel, what shows where that has gone, what is written on it, what one takes hold of, the arm it sits on,
## its lamp, and the paper.
const STUFF := [
	{"plate": [Color("57594f"), Color("2f312b")], "edge": Color("8d8c78"), "enamel": Color("d9d0b6"), "under": Color("7a5a34"), "ink": Color("2b251b"), "knob": Color("e8dcc0"), "arm": Color("b5914c"), "lamp": Color("ffa42e"), "paper": Color("efe7d1"), "print": Color("2a251f")},
	{"plate": [Color("272930"), Color("0f1014")], "edge": Color("4d505d"), "enamel": Color("16171d"), "under": Color("5a5e6c"), "ink": Color("cdd2dc"), "knob": Color("30323c"), "arm": Color("858b9b"), "lamp": Color("ff3a5e"), "paper": Color("e6e2da"), "print": Color("1d1b20")},
]
const RUST := Color("6b3a1c")
const ZINC := [Color("a3a9ad"), Color("71777c")]
const ROUTE := Color("e8b90c")  # the letter that says where somebody goes
const HAZARD := [Color("d6a413"), Color("17130a")]
const SEALING := Color("a51d2b")  # rubber, and what it leaves on paper


static func of(house: int) -> Dictionary:
	return STUFF[clampi(house, 0, 1)]


## The front of a desk: a plate of iron with a rivet in each corner and one every so often, rubbed bright along the edge and brown where something has run down.
static func slab(c: CanvasItem, r: Rect2, house: int, rivets := true) -> void:
	r = UI.snap(r)
	var m := of(house)
	UI.ramp(c, r, m["plate"][0], m["plate"][1])
	c.draw_texture_rect(Leaf.grain(), r, true, Color(RUST, 0.30 if house == 0 else 0.10))
	c.draw_texture_rect(Leaf.grain(), Rect2(r.position, r.size), true, Color(0, 0, 0, 0.18))
	UI.hair(c, Rect2(r.position, Vector2(r.size.x, 1.4)), Color(m["edge"], 0.85))
	UI.hair(c, Rect2(r.position, Vector2(1.4, r.size.y)), Color(m["edge"], 0.45))
	UI.hair(c, Rect2(r.position.x, r.end.y - 1.6, r.size.x, 1.6), Color(0, 0, 0, 0.7))
	UI.hair(c, Rect2(r.end.x - 1.6, r.position.y, 1.6, r.size.y), Color(0, 0, 0, 0.55))
	if not rivets:
		return
	for x in [r.position.x + 9.0, r.end.x - 9.0]:
		for y in [r.position.y + 9.0, r.end.y - 9.0]:
			rivet(c, Vector2(x, y), 3.4, house)


static func rivet(c: CanvasItem, p: Vector2, r: float, house: int) -> void:
	var m := of(house)
	c.draw_circle(p + Vector2(0.6, 1.2), r + 0.8, Color(0, 0, 0, 0.6), true, -1.0, true)
	c.draw_circle(p, r, m["plate"][0].lightened(0.10), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.28, r * 0.42, Color(m["edge"].lightened(0.35), 0.85), true, -1.0, true)


## A piece cut out of it, with something behind.
static func well(c: CanvasItem, r: Rect2, house: int, dark := Color("050506")) -> void:
	r = UI.snap(r)
	var m := of(house)
	c.draw_rect(r.grow(2.0), Color(0, 0, 0, 0.75))
	UI.hair(c, Rect2(r.position.x - 1.0, r.end.y + 1.0, r.size.x + 3.0, 1.2), Color(m["edge"], 0.8))
	UI.hair(c, Rect2(r.end.x + 1.0, r.position.y - 1.0, 1.2, r.size.y + 3.0), Color(m["edge"], 0.5))
	c.draw_rect(r, dark)


## A small plate of enamel with something on it that is meant for ever: in as many lines as it wants, and as small as it has to be. `lit`: that one is chosen.
static func label(c: CanvasItem, r: Rect2, words: String, house: int, lit := false, dead := false, px := 14, most := 2) -> void:
	r = UI.snap(r)
	var m := of(house)
	var face: Color = m["enamel"]
	c.draw_rect(r.grow(1.0), Color(0, 0, 0, 0.6))
	UI.ramp(c, r, face.lightened(0.06), face.darkened(0.10))
	# (it has gone at the corners, where the screws are)
	for x in [r.position.x, r.end.x]:
		c.draw_circle(Vector2(x + (4.5 if x == r.position.x else -4.5), r.get_center().y), 2.6, Color(m["under"], 0.8), true, -1.0, true)
	if lit:
		UI.frame(c, r, m["lamp"], 1.6)
	else:
		UI.frame(c, r, Color(m["under"], 0.55), 1.0)
	var wide := r.size.x - 17.0
	var v := UI.flow(words, px, wide, "label")
	while px > 11 and (v.size() > most or Array(v).any(func(l): return UI.width(l, px, "label") > wide)):
		px -= 1
		v = UI.flow(words, px, wide, "label")
	# (a word that is longer than the plate is wide goes over the edge of the line, as it does on any other sign)
	if Array(v).any(func(l): return UI.width(l, px, "label") > wide):
		v = UI.flow(" ".join(Array(words.split(" ")).map(func(w): return _broken(w, px, wide))), px, wide, "label")
		most = maxi(most, int(r.size.y / (px * 1.0)))
	var step := px * 1.12
	var y := r.get_center().y - (mini(v.size(), most) - 1) * step * 0.5 + px * 0.36
	for i in mini(v.size(), most):
		UI.text(c, Vector2(r.get_center().x, y + i * step), v[i], px, Color(m["ink"], 0.42 if dead else 1.0), "label", 1, wide + 3.0)


## A word in pieces that go on a plate, with a stroke at the end of each but the last.
static func _broken(w: String, px: int, wide: float) -> String:
	if UI.width(w, px, "label") <= wide or w.length() < 6:
		return w
	var n := w.length() - 1
	while n > 3 and UI.width(w.left(n) + "-", px, "label") > wide:
		n -= 1
	# (nobody breaks off two letters)
	if w.length() - n < 3:
		n = w.length() - 3
	return w.left(n) + "- " + _broken(w.substr(n), px, wide)


## A bead of glass with something behind it, or nothing.
static func lamp(c: CanvasItem, p: Vector2, r: float, col: Color, on: float) -> void:
	c.draw_circle(p, r + 2.2, Color("0a0a0c"), true, -1.0, true)
	c.draw_circle(p, r + 1.0, Color("6a6d78"), true, -1.0, true)
	c.draw_circle(p, r, col.darkened(0.78).lerp(col, on), true, -1.0, true)
	if on > 0.02:
		UI.aura(c, Rect2(p - Vector2(r, r) * 4.4, Vector2(r, r) * 8.8), Color(col, 0.9 * on))
		c.draw_circle(p, r * 0.5, Color(col.lightened(0.7), on), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.34, r * 0.22, Color(1, 1, 1, 0.55), true, -1.0, true)


# ------------------------------------------------------------- what one takes hold of

## A lever in its slot. `v`: 0 it stands up, 1 it has been pulled down as far as it goes. `dead`: there is a pin through it.
static func lever(c: CanvasItem, r: Rect2, v: float, house: int, on: bool, dead: bool, hot: float) -> void:
	r = UI.snap(r)
	var m := of(house)
	var x := r.get_center().x
	var slot := UI.snap(Rect2(x - 8.0, r.position.y + 22.0, 16.0, r.size.y - 34.0))
	well(c, slot, house)
	# (worn along both sides by the sleeve of whoever was there before)
	UI.hair(c, Rect2(slot.position.x - 5.0, slot.position.y + 6.0, 2.0, slot.size.y - 14.0), Color(m["edge"], 0.35))
	UI.hair(c, Rect2(slot.end.x + 3.0, slot.position.y + 6.0, 2.0, slot.size.y - 14.0), Color(m["edge"], 0.35))
	for i in 5:
		UI.hair(c, Rect2(slot.end.x + 8.0, slot.position.y + 9.0 + i * (slot.size.y - 18.0) / 4.0, 6.0 if i % 2 == 0 else 3.5, 1.2), Color(m["edge"], 0.6))
	lamp(c, Vector2(x, r.position.y + 9.0), 4.6, m["lamp"], 1.0 if on else 0.0)
	var foot := Vector2(x, slot.get_center().y + 5.0)
	var hand := Vector2(x, lerpf(slot.position.y + 5.0, slot.end.y - 7.0, v))
	# the nearer it is, the larger: half way down it comes straight at whoever pulls it
	var near := 1.0 + 0.34 * sin(clampf(v, 0.0, 1.0) * PI * 0.62)
	var tone: Color = m["arm"].darkened(0.35) if dead else m["arm"]
	var a := 4.2
	var b := 5.4 * near
	c.draw_circle(foot, 8.0, Color("08080a"), true, -1.0, true)
	c.draw_colored_polygon(PackedVector2Array([foot + Vector2(-a - 1.4, 0), hand + Vector2(-b - 1.4, 0), hand + Vector2(b + 1.4, 0), foot + Vector2(a + 1.4, 0)]), Color("08080a"))
	c.draw_polygon(PackedVector2Array([foot + Vector2(-a, 0), hand + Vector2(-b, 0), hand + Vector2(b, 0), foot + Vector2(a, 0)]), PackedColorArray([tone.darkened(0.25), tone.lightened(0.22), tone.darkened(0.28), tone.darkened(0.55)]))
	c.draw_circle(foot, 5.4, tone.darkened(0.3), true, -1.0, true)
	c.draw_circle(foot, 2.2, Color("0a0a0c"), true, -1.0, true)
	var k := 12.5 * near
	ball(c, hand, k, (m["knob"] as Color).darkened(0.45) if dead else m["knob"], hot if not dead else 0.0)
	if dead:
		# a pin through it, and a tag of lead on the pin
		c.draw_line(Vector2(x - 17.0, hand.y + k + 7.0), Vector2(x + 17.0, hand.y + k + 7.0), Color("0a0a0c"), 5.0, true)
		c.draw_line(Vector2(x - 17.0, hand.y + k + 6.4), Vector2(x + 17.0, hand.y + k + 6.4), Color("8a8e99"), 2.6, true)
		c.draw_circle(Vector2(x + 18.0, hand.y + k + 7.0), 4.4, Color("5c6068"), true, -1.0, true)


## What sits on the end of it, and has been held by a great many people.
static func ball(c: CanvasItem, p: Vector2, r: float, tone: Color, hot: float) -> void:
	c.draw_circle(p + Vector2(1.6, 3.4), r + 1.0, Color(0, 0, 0, 0.45), true, -1.0, true)
	c.draw_circle(p, r + 1.2, Color("0a0a0c"), true, -1.0, true)
	c.draw_circle(p, r, tone.darkened(0.42), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.10, r * 0.86, tone.darkened(0.16), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.22, r * 0.60, tone.lightened(0.05), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.36, r * 0.20, Color(1, 1, 1, 0.75), true, -1.0, true)
	if hot > 0.02:
		c.draw_arc(p, r + 2.6, 0.0, TAU, 32, Color(UI.ICE, 0.9 * hot), 1.6, true)


## From which corner to which a dial goes round, in radians: a quarter of it is left open at the foot.
const FROM := 0.75 * PI
const ROUND := 1.5 * PI


## A dial with a hand on it: how one goes about it. `v` 0 .. 1 from the left foot round to the right.
static func dial(c: CanvasItem, p: Vector2, r: float, v: float, house: int, hot: float, notches := 5) -> void:
	var m := of(house)
	c.draw_circle(p + Vector2(1.0, 2.6), r + 3.0, Color(0, 0, 0, 0.5), true, -1.0, true)
	c.draw_circle(p, r + 2.0, Color("0a0a0c"), true, -1.0, true)
	c.draw_circle(p, r, m["enamel"].darkened(0.08), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.05, r * 0.95, m["enamel"], true, -1.0, true)
	# from grey to red, for whoever wants to know what it means without being able to read
	var n := 28
	for i in n:
		var t := i / float(n - 1)
		var a := FROM + ROUND * t
		var d := Vector2(cos(a), sin(a))
		c.draw_line(p + d * r * 0.80, p + d * r * 0.93, Color(m["ink"], 0.30).lerp(SEALING, t * t), r * ROUND / n * 0.98, true)
	for i in notches:
		var a := FROM + ROUND * i / float(notches - 1)
		var d := Vector2(cos(a), sin(a))
		c.draw_line(p + d * r * 0.68, p + d * r * 0.95, m["ink"], 2.0, true)
	var a := FROM + ROUND * clampf(v, 0.0, 1.0)
	var way := Vector2(cos(a), sin(a))
	var side := way.orthogonal()
	# bakelite, with a grip all round it
	var rim := PackedVector2Array()
	for i in 48:
		var b := TAU * i / 48.0 + a
		rim.append(p + Vector2(cos(b), sin(b)) * r * (0.56 if i % 2 == 0 else 0.52))
	c.draw_colored_polygon(rim, Color("0b0b0d"))
	c.draw_circle(p, r * 0.48, Color("26262b"), true, -1.0, true)
	c.draw_circle(p - Vector2(r, r) * 0.08, r * 0.36, Color("35353c"), true, -1.0, true)
	c.draw_colored_polygon(PackedVector2Array([p + side * 3.4 - way * r * 0.22, p + way * r * 0.76, p - side * 3.4 - way * r * 0.22]), m["arm"].lightened(0.15))
	c.draw_circle(p, 4.2, m["arm"].darkened(0.3), true, -1.0, true)
	if hot > 0.02:
		c.draw_arc(p, r + 4.0, 0.0, TAU, 48, Color(UI.ICE, 0.8 * hot), 1.6, true)


## Where on that dial a point is.
static func turned(p: Vector2, at: Vector2) -> float:
	var a := fposmod((at - p).angle() - FROM, TAU)
	return a / ROUND if a <= ROUND else (0.0 if a > (TAU + ROUND) * 0.5 else 1.0)


## The red one. `v` 1: it has been struck, and stays in.
static func mushroom(c: CanvasItem, p: Vector2, r: float, v: float, hot: float) -> void:
	# a collar with stripes round it, so that nobody can say that they had not seen it
	c.draw_circle(p + Vector2(1.0, 2.6), r + 9.0, Color(0, 0, 0, 0.5), true, -1.0, true)
	c.draw_circle(p, r + 8.0, HAZARD[0], true, -1.0, true)
	for i in 14:
		var a := TAU * i / 14.0
		var b := a + TAU / 28.0
		var q := PackedVector2Array([p + Vector2(cos(a), sin(a)) * (r + 1.0), p + Vector2(cos(a + 0.16), sin(a + 0.16)) * (r + 8.0), p + Vector2(cos(b + 0.16), sin(b + 0.16)) * (r + 8.0), p + Vector2(cos(b), sin(b)) * (r + 1.0)])
		c.draw_colored_polygon(q, HAZARD[1])
	c.draw_circle(p, r + 1.6, Color("0a0508"), true, -1.0, true)
	var k := r * lerpf(1.0, 0.90, v)
	var tone := Color("c3142a").lerp(Color("7a0c1b"), v * 0.6)
	var at := p + Vector2(0, lerpf(-3.0, 0.0, v))
	c.draw_circle(at, k, tone.darkened(0.45), true, -1.0, true)
	c.draw_circle(at - Vector2(0, k * 0.07), k * 0.92, tone, true, -1.0, true)
	c.draw_circle(at - Vector2(k * 0.10, k * 0.18), k * 0.66, tone.lightened(0.10), true, -1.0, true)
	c.draw_circle(at - Vector2(k * 0.30, k * 0.38), k * 0.20, Color(1, 0.86, 0.86, 0.55), true, -1.0, true)
	if v > 0.5:
		UI.aura(c, Rect2(p - Vector2(r, r) * 2.4, Vector2(r, r) * 4.8), Color(1.0, 0.10, 0.18, 0.75))
	if hot > 0.02:
		c.draw_arc(p, r + 10.5, 0.0, TAU, 48, Color(1.0, 0.72, 0.76, hot), 1.8, true)


# ------------------------------------------------------------- figures

## A number on wheels: as many as there are places. It may stand between two figures, and then so do they. `px`: how high one of them is. Returns how wide it is.
static func wheels(c: CanvasItem, p: Vector2, n: float, places: int, px: float, house: int, tone := Color.TRANSPARENT) -> float:
	var m := of(house)
	var w := px * 0.70
	var all := Rect2(p, Vector2(w * places + 4.0, px + 4.0))
	well(c, all, house)
	var ink: Color = tone if tone.a > 0.0 else (Color("f2ead6") if house == 0 else Color("dfe4ec"))
	var f := UI.font("mono")
	var size := int(px * 0.86)
	var step := px * 1.02
	for i in places:
		var k := pow(10.0, places - 1 - i)
		var v := n / k
		var whole := floorf(v)
		# (a wheel only goes on when the one after it goes from nine to nought)
		var part := v - whole
		var turn := part if i == places - 1 else maxf(part * k - (k - 1.0), 0.0)
		var cell := Rect2(all.position + Vector2(2.0 + i * w, 2.0), Vector2(w - 1.0, px))
		UI.ramp(c, Rect2(cell.position, Vector2(cell.size.x, px * 0.5)), Color("08080a"), Color("2b2b30"))
		UI.ramp(c, Rect2(cell.position + Vector2(0, px * 0.5), Vector2(cell.size.x, px * 0.5)), Color("2b2b30"), Color("08080a"))
		for j in 2:
			var y := (j - turn) * step
			if absf(y) > px * 0.62:
				continue
			var s := str(int(fposmod(whole + j, 10.0)))
			var sx := f.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
			c.draw_string(f, Vector2(cell.get_center().x - sx * 0.5, cell.position.y + px * 0.79 + y), s, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(ink, clampf(1.0 - absf(y) / (px * 0.62), 0.0, 1.0)))
		UI.hair(c, Rect2(cell.end.x, cell.position.y, 1.0, px), Color(0, 0, 0, 0.9))
	return all.size.x


## The same with letters on them, or whatever else has been asked for: all of them run until `k` is 1, the last one longest.
static func drums(c: CanvasItem, p: Vector2, words: String, places: int, px: float, house: int, k: float, t: float, seed_ := 0) -> float:
	var w := px * 0.70
	var all := Rect2(p, Vector2(w * places + 4.0, px + 4.0))
	well(c, all, house)
	var f := UI.font("mono")
	var size := int(px * 0.80)
	const ON := "ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789-"
	for i in places:
		var cell := Rect2(all.position + Vector2(2.0 + i * w, 2.0), Vector2(w - 1.0, px))
		UI.ramp(c, Rect2(cell.position, Vector2(cell.size.x, px * 0.5)), Color("08080a"), Color("2b2b30"))
		UI.ramp(c, Rect2(cell.position + Vector2(0, px * 0.5), Vector2(cell.size.x, px * 0.5)), Color("2b2b30"), Color("08080a"))
		var there := k * (places + 3.0) > i + 1.0
		var s := words.substr(i, 1).to_upper() if there and i < words.length() else ""
		var y := 0.0
		if not there:
			var go := t * (17.0 + 3.0 * sin(i * 2.1 + seed_)) + i * 7.0 + seed_ * 3.0
			s = ON.substr(int(go) % ON.length(), 1)
			y = (0.5 - fposmod(go, 1.0)) * px * 0.7
		if s != "" and s != " ":
			var sx := f.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
			c.draw_string(f, Vector2(cell.get_center().x - sx * 0.5, cell.position.y + px * 0.77 + y), s, HORIZONTAL_ALIGNMENT_LEFT, -1, size, Color(Color("f2ead6") if house == 0 else Color("dfe4ec"), 1.0 if there else 0.55))
	return all.size.x


## The clock over the scales: so many kilograms, of so many. The needle is where `kg` says; whoever asks lets it swing.
static func clock(c: CanvasItem, p: Vector2, r: float, kg: float, most: float, house: int) -> void:
	var m := of(house)
	c.draw_circle(p + Vector2(2.0, 5.0), r + 9.0, Color(0, 0, 0, 0.5), true, -1.0, true)
	c.draw_circle(p, r + 8.0, m["arm"].darkened(0.45), true, -1.0, true)
	c.draw_arc(p, r + 5.0, PI, TAU * 0.95, 40, Color(m["arm"].lightened(0.4), 0.8), 1.6, true)
	c.draw_circle(p, r + 1.6, Color("0a0a0c"), true, -1.0, true)
	c.draw_circle(p, r, m["enamel"], true, -1.0, true)
	c.draw_texture_rect(Leaf.grain(), Rect2(p - Vector2(r, r) * 0.70, Vector2(r, r) * 1.4), false, Color(m["under"], 0.16))
	var n := 50
	for i in n + 1:
		var a := FROM + ROUND * i / float(n)
		var d := Vector2(cos(a), sin(a))
		var big := i % 5 == 0
		c.draw_line(p + d * r * (0.84 if big else 0.90), p + d * r * 0.96, Color(m["ink"], 0.95 if big else 0.6), 1.9 if big else 1.0, true)
		if i % 10 == 0:
			var s := str(int(most * i / n))
			UI.text(c, p + d * r * 0.68 + Vector2(0, r * 0.05), s, int(r * 0.14), m["ink"], "label", 1)
	UI.text(c, p + Vector2(0, r * 0.52), "KILOS", int(r * 0.12), Color(m["ink"], 0.8), "label", 1)
	var a := FROM + ROUND * clampf(kg / most, -0.02, 1.04)
	var way := Vector2(cos(a), sin(a))
	var side := way.orthogonal()
	c.draw_colored_polygon(PackedVector2Array([p + side * 4.0 - way * r * 0.24 + Vector2(1.5, 3.0), p + way * r * 0.88 + Vector2(1.5, 3.0), p - side * 4.0 - way * r * 0.24 + Vector2(1.5, 3.0)]), Color(0, 0, 0, 0.28))
	c.draw_colored_polygon(PackedVector2Array([p + side * 4.0 - way * r * 0.24, p + way * r * 0.88, p - side * 4.0 - way * r * 0.24]), Color("14110d") if house == 0 else SEALING)
	c.draw_circle(p, r * 0.075, m["arm"], true, -1.0, true)


# ------------------------------------------------------------- zinc

## The plate that hangs on everybody there: the lot punched into it, the kilograms, the letter, and along its foot the clips it has. `clips`: a bit for each. Returns
## the square at its left that is for a face.
static func docket(c: CanvasItem, r: Rect2, lot: int, kg: float, letter: String, clips := 0, hot := 0.0, dim := false) -> Rect2:
	r = UI.snap(r)
	var a := 0.62 if dim else 1.0
	c.draw_rect(Rect2(r.position + Vector2(1.5, 2.5), r.size), Color(0, 0, 0, 0.5))
	UI.ramp(c, r, ZINC[0].darkened(1.0 - a), ZINC[1].darkened(1.0 - a))
	c.draw_texture_rect(Leaf.grain(), r, true, Color(0.18, 0.20, 0.22, 0.30))
	UI.frame(c, r, Color(0.92, 0.95, 0.97, 0.35 * a), 1.0)
	# (it hangs by that)
	c.draw_circle(Vector2(r.get_center().x, r.position.y + 5.0), 2.6, Color(0.02, 0.02, 0.03), true, -1.0, true)
	var face := UI.snap(Rect2(r.position + Vector2(5.0, 10.0), Vector2(r.size.y - 19.0, r.size.y - 19.0)))
	c.draw_rect(face, Color(0.03, 0.035, 0.04))
	var px := clampi(int(r.size.y * 0.27), 12, 22)
	var x := face.end.x + 6.0
	var room := r.end.x - x - 3.0
	# (a number that is longer than the plate is wide is punched smaller)
	var no := str(lot) if lot > 0 else "----"
	var small := mini(px, int(room / maxf(no.length(), 1.0) / 0.56))
	punched(c, Vector2(x, r.position.y + 10.0 + px * 0.86), no, small, a)
	var q := clampf(r.size.y * 0.38, 17.0, 32.0)
	var b := UI.snap(Rect2(r.end.x - q - 4.0, r.end.y - q - 8.0, q, q))
	punched(c, Vector2(x, b.end.y - q * 0.24), "%d" % roundi(kg) if kg > 0.0 else "", int(px * 0.86), a * 0.92)
	c.draw_rect(b, ROUTE.darkened(1.0 - a * 0.95))
	c.draw_texture_rect(Leaf.grain(), b, false, Color(0.25, 0.16, 0.0, 0.35))
	UI.text(c, Vector2(b.get_center().x, b.end.y - q * 0.20), letter, int(q * 0.82), Color(0.06, 0.05, 0.02), "head", 1)
	# (one notch for each of the machines that can have had them, all along the foot)
	var n := 34
	var w := (r.size.x - 6.0) / n
	for i in n:
		if clips >> i & 1 == 1:
			c.draw_rect(Rect2(r.position.x + 3.0 + i * w, r.end.y - 5.0, maxf(w - 0.7, 1.4), 5.2), Color(0.03, 0.03, 0.04))
		elif i % 2 == 0:
			UI.hair(c, Rect2(r.position.x + 3.0 + i * w, r.end.y - 3.4, 0.8, 2.4), Color(0.05, 0.05, 0.06, 0.55))
	if hot > 0.02:
		UI.frame(c, r.grow(1.5), Color(UI.ICE, hot), 1.5)
	return face


## Letters beaten into metal: dark, and light along the lower edge.
static func punched(c: CanvasItem, p: Vector2, s: String, px: int, a := 1.0) -> void:
	UI.text(c, p + Vector2(0.8, 1.2), s, px, Color(1, 1, 1, 0.45 * a), "mono")
	UI.text(c, p, s, px, Color(0.07, 0.08, 0.10, a), "mono")


# ------------------------------------------------------------- paper

## A strip of it with something printed on it, that comes down out of a slot at the top of `r`: `k` of it is out. It is torn off where it ends. Returns the piece one sees.
static func strip(c: CanvasItem, r: Rect2, lines: Array, k: float, house: int, px := 13, sway := 0.0) -> Rect2:
	var m := of(house)
	var h := r.size.y * clampf(k, 0.0, 1.0)
	if h < 3.0:
		return Rect2(r.position, Vector2(r.size.x, 0))
	var q := Rect2(r.position, Vector2(r.size.x, h))
	c.draw_colored_polygon(PackedVector2Array([q.position + Vector2(3, 0), Vector2(q.end.x + 3, q.position.y), Vector2(q.end.x + 5 + sway, q.end.y + 4), Vector2(q.position.x + 5 + sway, q.end.y + 4)]), Color(0, 0, 0, 0.35))
	var edge := PackedVector2Array([q.position, Vector2(q.end.x, q.position.y)])
	var n := 16
	for i in n + 1:
		edge.append(Vector2(lerpf(q.end.x, q.position.x, i / float(n)) + sway, q.end.y - (2.6 if i % 2 == 0 else 0.0)))
	c.draw_colored_polygon(edge, m["paper"])
	c.draw_polygon(PackedVector2Array([q.position, Vector2(q.end.x, q.position.y), Vector2(q.end.x, q.position.y + minf(16.0, h)), Vector2(q.position.x, q.position.y + minf(16.0, h))]), PackedColorArray([Color(0, 0, 0, 0.42), Color(0, 0, 0, 0.42), Color(0, 0, 0, 0), Color(0, 0, 0, 0)]))
	# (what is printed first is furthest out)
	var step := px * 1.32
	var from := q.end.y - r.size.y
	for i in lines.size():
		var y := from + 14.0 + (i + 1) * step - px * 0.3
		if y < q.position.y + px or y > q.end.y - 4.0:
			continue
		var l := String(lines[i])
		var big := l.begins_with("#")
		if l.begins_with("--"):
			UI.hair(c, Rect2(q.position.x + 8.0, y - px * 0.35, q.size.x - 16.0, 1.0), Color(m["print"], 0.55))
			continue
		UI.text(c, Vector2(q.position.x + 9.0, y), l.trim_prefix("#").strip_edges(), px + (2 if big else 0), Color(m["print"], 1.0 if big else 0.88), "mono", 0, q.size.x - 16.0)
	return q


## The slot itself: two lips of metal with a bead of light between them.
static func slot(c: CanvasItem, r: Rect2, house: int, busy: float) -> void:
	var m := of(house)
	UI.ramp(c, r, m["edge"], m["plate"][1])
	c.draw_rect(UI.snap(Rect2(r.position.x + 3.0, r.get_center().y - 2.0, r.size.x - 6.0, 4.0)), Color("050506"))
	if busy > 0.01:
		UI.hair(c, Rect2(r.position.x + 5.0, r.get_center().y - 0.6, r.size.x - 10.0, 1.4), Color(m["lamp"], busy))


## A word in rubber: it has come down a little askew, and not evenly. `k`: 0 it is still in the air .. 1 it has been there for a while.
static func stamp(c: CanvasItem, p: Vector2, words: String, px: int, tone := SEALING, turn := -0.12, k := 1.0) -> void:
	if k <= 0.0:
		return
	var from := 1.0 + 1.4 * pow(1.0 - clampf(k, 0.0, 1.0), 3.0)
	var a := clampf(k * 3.0, 0.0, 1.0)
	var w := UI.width(words, px, "title") + px * 1.2
	var h := px * 1.75
	c.draw_set_transform(p, turn, Vector2(from, from))
	var r := Rect2(-w * 0.5, -h * 0.5, w, h)
	c.draw_rect(r, Color(tone, 0.85 * a), false, maxf(px * 0.13, 2.0))
	c.draw_rect(r.grow(-px * 0.22), Color(tone, 0.6 * a), false, 1.2)
	c.draw_string(UI.font("title"), Vector2(-w * 0.5 + px * 0.6, px * 0.36), words, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color(tone, 0.9 * a))
	c.draw_texture_rect(Leaf.grain(), r.grow(2.0), true, Color(0.93, 0.90, 0.82, 0.55 * a))
	c.draw_set_transform(Vector2.ZERO)


## A square to put one's mark in, on paper.
static func box(c: CanvasItem, r: Rect2, on: bool, house: int, hot := 0.0) -> void:
	r = UI.snap(r)
	var m := of(house)
	c.draw_rect(r, Color(1, 1, 1, 0.35 + 0.35 * hot))
	UI.frame(c, r, Color(m["print"], 0.85), 1.4)
	if on:
		# (with the pen that is on a chain)
		var a := r.position
		var b := r.end
		c.draw_polyline(PackedVector2Array([a + Vector2(2, 2), b - Vector2(1, 3), b + Vector2(3, -2)]), Color("22306e"), 2.4, true)
		c.draw_polyline(PackedVector2Array([Vector2(b.x + 1, a.y - 3), Vector2(a.x + 2, b.y - 1)]), Color("22306e"), 2.2, true)


## A sheet of paper that lies on something, with so many copies behind it that do not lie quite straight. (`tone`: it is not of the paper that everything else is written on.)
static func sheet(c: CanvasItem, r: Rect2, house: int, copies := 0, tone := Color.TRANSPARENT) -> void:
	r = UI.snap(r)
	var m := of(house)
	c.draw_rect(Rect2(r.position + Vector2(4, 7), r.size + Vector2(copies * 3.0, copies * 3.0)), Color(0, 0, 0, 0.45))
	var under := [Color("e4b4ac"), Color("e8d68a")] if house == 0 else [Color("a9adb6"), Color("8f939c")]
	for i in range(copies, 0, -1):
		c.draw_set_transform(r.get_center() + Vector2(2.6, 3.0) * i, 0.0035 * i)
		c.draw_rect(Rect2(-r.size * 0.5, r.size), under[(i - 1) % 2].darkened(0.06 * i))
		c.draw_set_transform(Vector2.ZERO)
	var paper: Color = tone if tone.a > 0.0 else m["paper"]
	UI.ramp(c, r, paper.lightened(0.05), paper.darkened(0.05))
	c.draw_texture_rect(Leaf.grain(), r, true, Color(m["print"], 0.055))
	# (it has been folded in three, and flattened out with the side of a hand)
	for k: float in [0.335, 0.668]:
		var y := r.position.y + r.size.y * k
		UI.hair(c, Rect2(r.position.x, y, r.size.x, 1.0), Color(0, 0, 0, 0.09))
		UI.hair(c, Rect2(r.position.x, y + 1.5, r.size.x, 1.0), Color(1, 1, 1, 0.28))
	UI.frame(c, r, Color(0, 0, 0, 0.22), 1.0)


## The half of a ticket that one keeps: torn down the left, with the number on a red ground. `dead`: it is not one of theirs.
static func half(c: CanvasItem, r: Rect2, lot: int, name: String, house: int, hot := 0.0, dead := false) -> void:
	r = UI.snap(r)
	var m := of(house)
	var v := PackedVector2Array([r.position + Vector2(3, 0), Vector2(r.end.x, r.position.y), r.end])
	var n := 9
	for i in n + 1:
		v.append(Vector2(r.position.x + (3.6 if i % 2 == 0 else 0.0), lerpf(r.end.y, r.position.y, i / float(n))))
	var low := PackedVector2Array()
	for p in v:
		low.append(p + Vector2(1.5, 3.0))
	c.draw_colored_polygon(low, Color(0, 0, 0, 0.45))
	c.draw_colored_polygon(v, m["paper"].darkened(0.30 if dead else 0.03 - 0.03 * hot))
	var b := Rect2(r.position + Vector2(7, 4), Vector2(r.size.x - 11.0, r.size.y * 0.50))
	c.draw_rect(b, Color(Color("7c7f86") if dead or house == 1 else Color("a8321f"), 0.92))
	c.draw_texture_rect(Leaf.grain(), b, true, Color(m["paper"], 0.22))
	UI.text(c, Vector2(b.get_center().x, b.end.y - b.size.y * 0.20), spaced(lot), int(b.size.y * 0.82), Color("f6efdd"), "mono", 1)
	UI.text(c, Vector2(r.position.x + 9, r.end.y - 6.0), name, 13, Color(m["print"], 0.95), "label", 0, r.size.x - 16.0)
	# (the hole where it hung)
	c.draw_circle(Vector2(r.end.x - 8.0, r.end.y - 9.0), 2.6, Color(0.05, 0.05, 0.06, 0.85), true, -1.0, true)
	if hot > 0.02:
		UI.frame(c, r.grow(2.0), Color(UI.ICE, hot), 1.5)


## A number in threes, as the works write it.
static func spaced(n: int) -> String:
	var s := str(n)
	var o := ""
	for i in s.length():
		if i > 0 and (s.length() - i) % 3 == 0:
			o += " "
		o += s[i]
	return o


## How high it is when it has been written out over such a width: see `written`.
static func high(lines: Array, px: int, wide: float) -> float:
	var y := 0.0
	for l: String in lines:
		y += _of_a_line(l, px, wide)[1]
	return y


## What a line on one of their papers begins with, and what of it is read: how large, in which hand, and how high it is when it has been folded into such a width.
static func _of_a_line(l: String, px: int, wide: float) -> Array:
	if l.begins_with("--"):
		return ["-", px * 0.95, PackedStringArray()]
	if l.begins_with("# "):
		return ["#", px * 2.05, PackedStringArray([l.substr(2)])]
	if l.begins_with("! "):
		return ["!", px * 3.1, PackedStringArray([l.substr(2)])]
	if l.begins_with("~ "):
		var h := UI.flow(l.substr(2), int(px * 1.45), wide - px, "hand")
		return ["~", px * 1.75 * h.size(), h]
	if l.begins_with("[x] ") or l.begins_with("[ ] "):
		return ["x" if l[1] == "x" else "o", px * 1.65, PackedStringArray([l.substr(4)])]
	var v := UI.flow(l, px, wide)
	return ["", px * 1.42 * maxi(v.size(), 1), v]


## A sheet as it has been printed there, line by line (`life/mill/slips.rs` says by which marks): figures, rules, squares with something in them, a pen, a stamp. Returns where it ends.
static func written(c: CanvasItem, r: Rect2, lines: Array, house: int, px := 15) -> float:
	var ink: Color = of(house)["print"]
	var y := r.position.y
	var x := r.position.x
	var w := r.size.x
	for l: String in lines:
		var q := _of_a_line(l, px, w)
		var v: PackedStringArray = q[2]
		match q[0]:
			"-":
				UI.hair(c, Rect2(x, y + px * 0.5, w, 1.4), Color(ink, 0.6))
			"#":
				UI.text(c, Vector2(x + w * 0.5, y + px * 1.55), UI.fit(v[0], int(px * 1.75), "title", w), int(px * 1.75), ink, "title", 1)
			"!":
				stamp(c, Vector2(x + w * 0.5, y + px * 1.55), v[0], int(px * 1.7), SEALING, -0.08)
			"~":
				for i in v.size():
					UI.text(c, Vector2(x + px, y + px * (1.35 + 1.75 * i)), v[i], int(px * 1.45), Color("22306e"), "hand")
			"x", "o":
				box(c, Rect2(x + 1.0, y + px * 0.28, px, px), q[0] == "x", house)
				UI.text(c, Vector2(x + px * 1.7, y + px * 1.15), v[0], px, Color(ink, 0.95 if q[0] == "x" else 0.6), "text", 0, w - px * 1.7)
			_:
				for i in v.size():
					UI.text(c, Vector2(x, y + px * (1.05 + 1.42 * i)), v[i], px, Color(ink, 0.94), "text")
		y += q[1]
	return y


# ------------------------------------------------------------- in somebody's hand

## The papers they print, by what the library calls them, and how wide each of them is, how large its letters, and what colour it is.
const PAPERS := {"Ticket": [420.0, 17, Color("efe3c6")], "Docket": [360.0, 17, Color("a3a9ad")], "Form": [560.0, 18, Color("ecc9c2")], "Dues": [520.0, 18, Color("efe7d1")], "Slip": [340.0, 16, Color("f1ecdc")]}


## One of them laid on the table before whoever reads it (`leaf.gd`). Returns where it lies.
static func leaf(c: Screen, kind: String, words: String) -> Rect2:
	var q: Array = PAPERS[kind]
	var lines := Array(words.strip_edges().split("\n"))
	var pad := Vector2(38, 40)
	var px: int = q[1]
	var s := Vector2(q[0], 0)
	s.y = high(lines, px, s.x - pad.x * 2.0) + pad.y * 2.0 + (22.0 if kind == "Docket" else 0.0)
	var k := minf(1.0, (c.size.y - 110.0) / s.y)
	var r := RandomNumberGenerator.new()
	r.seed = hash(words.left(60))
	var turn := r.randf_range(-0.03, 0.03)
	var mid := Vector2(c.size.x * 0.5, (c.size.y - 66.0) * 0.5 + 22.0 * pow(1.0 - clampf(c.age / 0.22, 0.0, 1.0), 3.0))
	var lay := Transform2D(turn, Vector2(k, k), 0.0, mid) * Transform2D(0.0, -s * 0.5)
	c.draw_set_transform_matrix(lay)
	var tone: Color = q[2]
	var v := _edge_of(kind, s, r)
	for i in 4:
		var low := PackedVector2Array()
		for p in v:
			low.append(p + Vector2(4.0, 10.0) * (0.4 + i * 0.32))
		c.draw_colored_polygon(low, Color(0, 0, 0, 0.13))
	if kind == "Docket":
		# (a wire that has been cut through)
		for n: float in [-1.0, 1.0]:
			c.draw_polyline(PackedVector2Array([Vector2(s.x * 0.5 + 7 * n, 14), Vector2(s.x * 0.5 + 34 * n, -22), Vector2(s.x * 0.5 + (62 + 14 * n) * n, -78), Vector2(s.x * 0.5 + (50 + 22 * n) * n, -104)]), Color("878d92"), 3.0, true)
	c.draw_colored_polygon(v, tone)
	var uv := PackedVector2Array()
	for p in v:
		uv.append(p / 256.0)
	c.draw_colored_polygon(v, Color(0.18, 0.13, 0.06, 0.12) if kind != "Docket" else Color(0.10, 0.12, 0.14, 0.42), uv, Leaf.grain())
	var top := pad.y
	match kind:
		"Docket":
			c.draw_circle(Vector2(s.x * 0.5, 20.0), 7.0, Color("0c0d0e"), true, -1.0, true)
			c.draw_arc(Vector2(s.x * 0.5, 20.0), 8.0, 0.4, PI, 20, Color(1, 1, 1, 0.5), 1.4, true)
			top += 20.0
		"Slip":
			for i in 5:
				UI.hair(c, Rect2(0, s.y * (i + 0.5) / 5.0, s.x, 1.0), Color(0, 0, 0, 0.05))
		_:
			# folded, and carried about in a pocket
			for f: float in [0.34, 0.67]:
				UI.hair(c, Rect2(4, s.y * f, s.x - 8, 1.4), Color(0, 0, 0, 0.12))
				UI.hair(c, Rect2(4, s.y * f + 1.8, s.x - 8, 1.0), Color(1, 1, 1, 0.35))
	var was := lay
	written_at(c, Rect2(pad.x, top, s.x - pad.x * 2.0, s.y), lines, 0, px, was)
	c.draw_set_transform_matrix(Transform2D.IDENTITY)
	return Rect2(mid - s * 0.5 * k, s * k)


## The same as `written`, on something that does not lie straight: a stamp has a place of its own, and puts things back as they were.
static func written_at(c: CanvasItem, r: Rect2, lines: Array, house: int, px: int, lay: Transform2D) -> float:
	var y := r.position.y
	for l: String in lines:
		var h: float = _of_a_line(l, px, r.size.x)[1]
		if l.begins_with("! "):
			var p := lay * Vector2(r.position.x + r.size.x * 0.5, y + px * 1.55)
			var k := lay.get_scale().x
			c.draw_set_transform_matrix(Transform2D.IDENTITY)
			stamp(c, p, l.substr(2), int(px * 1.9 * k), SEALING if not l.contains("NOTED") else Color("4a3a6a"), -0.08 + lay.get_rotation())
			c.draw_set_transform_matrix(lay)
		else:
			written(c, Rect2(r.position.x, y, r.size.x, h), [l], house, px)
		y += h
	return y


## Where such a sheet ends: a ticket is torn down its left side, a slip at its foot, a docket has its corners cut off.
static func _edge_of(kind: String, s: Vector2, r: RandomNumberGenerator) -> PackedVector2Array:
	var v := PackedVector2Array()
	match kind:
		"Docket":
			for p: Vector2 in [Vector2(26, 0), Vector2(s.x - 26, 0), Vector2(s.x, 26), Vector2(s.x, s.y - 26), Vector2(s.x - 26, s.y), Vector2(26, s.y), Vector2(0, s.y - 26), Vector2(0, 26)]:
				v.append(p)
		"Ticket":
			v.append_array([Vector2(6, 0), Vector2(s.x, 0), s, Vector2(6, s.y)])
			var n := int(s.y / 13.0)
			for i in range(1, n):
				v.append(Vector2(r.randf_range(0.0, 3.0) if i % 2 == 0 else r.randf_range(6.0, 9.0), s.y * (1.0 - i / float(n))))
		"Slip":
			v.append_array([Vector2.ZERO, Vector2(s.x, 0)])
			var n := int(s.x / 11.0)
			for i in n + 1:
				v.append(Vector2(s.x * (1.0 - i / float(n)), s.y - (0.0 if i % 2 == 0 else 6.0)))
		_:
			v.append_array([Vector2.ZERO, Vector2(s.x, r.randf_range(-1.5, 1.5)), s + Vector2(r.randf_range(-1.5, 1.5), 0), Vector2(0, s.y)])
	return v
