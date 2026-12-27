extends Screen
## The world on black glass: a chart (`chart.rs`) that is drawn afresh for wherever one looks, names
## on plates, and close to, the ground plan of a town.

const WORLD := 16384.0
const CLOSEST := 64.0
## What stands for what, and how big it is written: the kinds of places there are.
const KINDS := {"Capital": 4, "Town": 3, "Works": 2, "Village": 2, "Ruin": 1, "Hamlet": 1, "Outpost": 1}

static var _whole := {}  # the chart of all of it, once for each world

var all := []
var zoom := 1.0
var mid := Vector2(0.5, 0.5)
var pick := {}
var story := {}
var plan := {}  # of the town one is looking at closely, and which that is
var plan_of := -1
var been := PackedInt32Array()  # where one has set foot, and can travel to
var way := {}  # what it would take to go to the place that was pointed at
var _way_t := 0.0

var _near: Texture2D  # the part one looks at, drawn for just these pixels
var _near_at := Rect2()
var _still := 0.0
var _was := []
var _board: Texture2D


func begin(o: Dictionary) -> void:
	keeps = "desk"
	var k := str(world.get_instance_id())
	if not _whole.has(k):
		_whole = {k: world.map_chart(0, 0, WORLD / 1024.0, 1024, 1024)}
	_board = BloomArt.circuit(256)
	all = world.places()
	been = world.been()
	all.sort_custom(func(a, b): return KINDS.get(a["kind"], 1) > KINDS.get(b["kind"], 1))
	for p in all:
		if p["name"] == o.get("pick", ""):
			_choose(p)
	_home()
	zoom = float(o.get("zoom", 3.2))


func _home() -> void:
	var p: Vector3 = world.player_spot()
	mid = Vector2(p.x, p.z) / WORLD


func _process(dt: float) -> void:
	super(dt)
	_way_t -= dt
	if _way_t <= 0.0 and not pick.is_empty():
		_way_t = 1.0
		way = world.trip(pick["id"])


func wheel(d: int) -> void:
	_zoom(0.82 if d > 0 else 1.22)


func _zoom(k: float) -> void:
	zoom = clampf(zoom * k, 1.0, CLOSEST)


func paint() -> void:
	dim(0.4)
	var r := middle(1320, 770)
	var q := sheet(r, "The known world", "atlas", "lamp_green")
	var v := UI.snap(Rect2(q.position, Vector2(q.size.x - 336, q.size.y)))
	hot("map", v, Callable())
	if _down == "map":
		mid -= (mouse - _down_at) / (v.size.y * zoom)
		_down_at = mouse
	var half := v.size / (v.size.y * zoom) * 0.5
	mid = mid.clamp(half.min(Vector2(0.5, 0.5)), (Vector2.ONE - half).max(Vector2(0.5, 0.5)))
	_chart(v, half)
	var to := func(x: float, z: float) -> Vector2: return v.get_center() + (Vector2(x, z) / WORLD - mid) * v.size.y * zoom
	_town(v, to)
	_places(v, to)
	var me: Vector3 = world.player_spot()
	_marks(v, to, me)
	_edge(v)
	_legend(v)
	_told(Rect2(v.end.x + 16, q.position.y, q.end.x - v.end.x - 16, q.size.y), me)


## The chart itself. While it is being moved about it is the picture of the whole, enlarged; as soon
## as it lies still, one drawn for exactly these pixels.
func _chart(v: Rect2, half: Vector2) -> void:
	draw_rect(v, UI.BLACK)
	draw_texture_rect(_board, v, true)
	var now := [mid, zoom, v.size, UI.k]
	if now != _was:
		_was = now
		_still = age
	var seen := Rect2(mid - half, half * 2.0)
	if (_near == null or _near_at != seen) and age - _still > 0.10:
		var step := WORLD / (v.size.y * zoom * UI.k)
		_near = world.map_chart(seen.position.x * WORLD, seen.position.y * WORLD, step, roundi(v.size.x * UI.k), roundi(v.size.y * UI.k))
		_near_at = seen
	if _near != null and _near_at == seen:
		draw_texture_rect(_near, v, false)
	else:
		var t: Texture2D = _whole.values()[0]
		var s := t.get_size()
		var part := Rect2(seen.position * s, seen.size * s)
		# (what lies past the edge of the world is simply not there)
		var cutp := part.intersection(Rect2(Vector2.ZERO, s))
		var k := v.size / part.size
		draw_texture_rect_region(t, Rect2(v.position + (cutp.position - part.position) * k, cutp.size * k), cutp)
	UI.scan(self, v, 0.6)


## Streets and houses, once one is close enough to tell them apart.
func _town(v: Rect2, to: Callable) -> void:
	if zoom < 14.0:
		return
	var best := {}
	var far := 420.0
	for p in all:
		var d := Vector2(p["at"].x, p["at"].z).distance_to(mid * WORLD)
		if d < far and not p["gone"]:
			far = d
			best = p
	if best.is_empty():
		return
	if plan_of != best["id"]:
		plan_of = best["id"]
		plan = world.town_plan(plan_of)
	if plan.is_empty():
		return
	var a := clampf((zoom - 14.0) / 8.0, 0.0, 1.0)
	var scale := v.size.y * zoom / WORLD
	var s: PackedFloat32Array = plan["streets"]
	for i in s.size() / 5:
		var p: Vector2 = to.call(s[i * 5], s[i * 5 + 1])
		var q: Vector2 = to.call(s[i * 5 + 2], s[i * 5 + 3])
		if v.grow(-3).intersects(Rect2(p, q - p).abs().grow(1.0)):
			_clip_line(v.grow(-2), p, q, Color(UI.EDGE, 0.35 * a), maxf(s[i * 5 + 4] * scale, 1.0))
	var h: PackedFloat32Array = plan["houses"]
	for i in h.size() / 4:
		var p: Vector2 = to.call(h[i * 4], h[i * 4 + 1])
		var b := Rect2(p, Vector2(h[i * 4 + 2], h[i * 4 + 3]) * scale)
		if not v.grow(-2).encloses(b):
			continue
		var sign_name: String = plan["signs"][i]
		var id := "house%d" % i
		var on := warm(id) > 0.4
		draw_rect(b, Color(UI.CARD_HIGH if on or sign_name != "" else UI.CARD_LOW, 0.9 * a))
		UI.frame(self, b, Color(UI.ICE if on else UI.GLOW, (0.95 if sign_name != "" else 0.55) * a), 1.0)
		if sign_name != "" and minf(b.size.x, b.size.y) > 11.0:
			UI.icon(self, b.get_center(), sign_name, clampf(minf(b.size.x, b.size.y) * 0.62, 9.0, 26.0), Color(UI.GLOW, a))
		if a > 0.5:
			hot(id, b, Callable(), String(plan["names"][i]).capitalize())


## A line, but only as much of it as lies on the glass.
func _clip_line(v: Rect2, p: Vector2, q: Vector2, col: Color, w: float) -> void:
	var t0 := 0.0
	var t1 := 1.0
	var d := q - p
	for e: Array in [[-d.x, p.x - v.position.x], [d.x, v.end.x - p.x], [-d.y, p.y - v.position.y], [d.y, v.end.y - p.y]]:
		if absf(e[0]) < 0.0001:
			if e[1] < 0.0:
				return
		elif e[0] < 0.0:
			t0 = maxf(t0, e[1] / e[0])
		else:
			t1 = minf(t1, e[1] / e[0])
	if t0 < t1:
		draw_line(p + d * t0, p + d * t1, col, w)


## Everywhere with a name. The large ones come first, and a name is only written where there is
## still room for it.
func _places(v: Rect2, to: Callable) -> void:
	# (what stands in the corners of the glass is in the way as well)
	var taken: Array[Rect2] = [_small(v).grow(6), Rect2(v.end.x - 300, v.end.y - 52, 300, 52), Rect2(v.end.x - 190, v.position.y, 190, 56)]
	var named := []
	for p in all:
		var rank: int = KINDS.get(p["kind"], 1)
		var chosen: bool = pick.get("id", -1) == p["id"]
		if zoom < [0.0, 5.0, 2.4, 1.0, 1.0][rank] and not chosen:
			continue
		var c: Vector2 = to.call(p["at"].x, p["at"].z)
		if not v.grow(-10).has_point(c):
			continue
		var id := "at%d" % p["id"]
		var on := chosen or warm(id) > 0.4
		var tone: Color = UI.AMBER if chosen else (UI.ICE if on else Color("52e0cc"))
		if p["gone"]:
			tone = Color(tone, 0.6)
		if zoom < 20.0:
			if p["kind"] == "Works":
				UI.icon(self, c, "hook", 17, UI.RED)
			elif p["gone"]:
				UI.icon(self, c, "skull", 13, tone)
			else:
				var b := 2.5 + rank * 1.4
				draw_rect(Rect2(c - Vector2(b + 2, b + 2), Vector2(b + 2, b + 2) * 2.0), Color(0, 0.05, 0.05, 0.9))
				UI.frame(self, Rect2(c - Vector2(b, b), Vector2(b, b) * 2.0), tone, 1.5)
				if rank > 2:
					draw_rect(Rect2(c - Vector2(2, 2), Vector2(4, 4)), tone)
				if been.has(p["id"]):
					UI.frame(self, Rect2(c - Vector2(b + 3, b + 3), Vector2(b + 3, b + 3) * 2.0), UI.AMBER, 1.0)
			taken.append(Rect2(c - Vector2(8, 8), Vector2(16, 16)))
		hot(id, Rect2(c - Vector2(9, 9), Vector2(18, 18)), _choose.bind(p), "" if rank > 2 or zoom > 4.0 else p["name"])
		if rank > 2 or zoom >= [0.0, 9.0, 4.2][mini(rank, 2)] or on:
			named.append([p, c, rank, tone, on, id])
	for n in named:
		# the plate it is written on
		var c: Vector2 = n[1]
		var tone: Color = n[3]
		var px := [0, 10, 11, 12, 14][n[2]] as int
		var s := String(n[0]["name"]).to_upper()
		var w := UI.width(s, px, "head") + 12.0
		var h := px + 7.0
		var plate := Rect2()
		for d: Vector2 in [Vector2(13, -h - 9), Vector2(-w - 13, -h - 9), Vector2(13, 9), Vector2(-w - 13, 9), Vector2(-w * 0.5, -h - 14), Vector2(-w * 0.5, 14)]:
			var b := Rect2(c + d, Vector2(w, h))
			if v.grow(-4).encloses(b) and not taken.any(func(t): return t.intersects(b)):
				plate = b
				break
		if plate.size.x < 1.0:
			continue
		taken.append(plate.grow(4.0))
		var from := Vector2(clampf(c.x, plate.position.x, plate.end.x), plate.end.y if plate.position.y < c.y else plate.position.y)
		draw_line(c + (from - c).normalized() * 7.0, from, Color(tone, 0.8), 1.0)
		draw_rect(plate.grow(2.5), Color(0, 0.05, 0.05, 0.85))
		UI.frame(self, plate.grow(2.5), Color(tone, 0.75), 1.0)
		draw_rect(plate, Color(tone, 0.92 if n[2] > 2 or n[4] else 0.72))
		draw_string(UI.font("head"), Vector2(plate.position.x + 6, plate.position.y + px + 2), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color("00201c"))
		hot(n[5], plate, _choose.bind(n[0]))


## Oneself, what one is looking for, and the way to the place one has chosen.
func _marks(v: Rect2, to: Callable, me: Vector3) -> void:
	var c: Vector2 = to.call(me.x, me.z)
	if not pick.is_empty():
		var q: Vector2 = to.call(pick["at"].x, pick["at"].z)
		var n := int(c.distance_to(q) / 12.0)
		for i in n:
			var p := c.lerp(q, (i + fmod(age * 1.4, 1.0)) / maxf(n, 1.0))
			if v.grow(-6).has_point(p):
				draw_rect(Rect2(p - Vector2(1.5, 1.5), Vector2(3, 3)), UI.AMBER)
	for m in game.marks():
		var p: Vector2 = to.call(m["at"].x, m["at"].z)
		if v.grow(-12).has_point(p):
			draw_rect(Rect2(p - Vector2(12, 12), Vector2(24, 24)), Color(0, 0.05, 0.05, 0.85))
			UI.frame(self, Rect2(p - Vector2(12, 12), Vector2(24, 24)), m.get("tone", UI.GLOW))
			UI.icon(self, p, m["icon"], 16, m.get("tone", UI.GLOW))
	if v.grow(-10).has_point(c):
		var d := Vector2(-sin(game.player.yaw), -cos(game.player.yaw))
		var n := Vector2(-d.y, d.x)
		var ping := fmod(age * 0.7, 1.0)
		if v.grow(-34).has_point(c):
			draw_arc(c, 8.0 + ping * 24.0, 0, TAU, 32, Color(UI.ROSE, 0.7 * (1.0 - ping)), 1.6, true)
		draw_colored_polygon([c + d * 17, c - d * 11 + n * 11, c - d * 5, c - d * 11 - n * 11], Color("200410"))
		draw_colored_polygon([c + d * 13, c - d * 7.5 + n * 7.5, c - d * 3, c - d * 7.5 - n * 7.5], UI.ROSE)


## A scale round the glass, and the keys that belong to it.
func _edge(v: Rect2) -> void:
	UI.frame(self, v, Color(UI.EDGE, 1.0), 1.5)
	var metres := v.size.y / (v.size.y * zoom) * WORLD
	var each := 8000.0
	for s in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 4000.0]:
		if metres / s < 9.0:
			each = s
			break
	var px := each / WORLD * v.size.y * zoom
	var x := fposmod(-(mid.x * WORLD / each) * px + v.size.x * 0.5, px)
	while x < v.size.x:
		UI.hair(self, Rect2(v.position.x + x, v.position.y, 1, 7), UI.GLOW)
		UI.hair(self, Rect2(v.position.x + x, v.end.y - 7, 1, 7), UI.GLOW)
		x += px
	var y := fposmod(-(mid.y * WORLD / each) * px + v.size.y * 0.5, px)
	while y < v.size.y:
		UI.hair(self, Rect2(v.position.x, v.position.y + y, 7, 1), UI.GLOW)
		UI.hair(self, Rect2(v.end.x - 7, v.position.y + y, 7, 1), UI.GLOW)
		y += px
	# how long that is
	var b := Rect2(v.end.x - px - 22, v.position.y + 16, px, 6)
	draw_rect(b.grow_individual(8, 6, 8, 22), Color(0, 0.05, 0.05, 0.72))
	draw_polyline([b.position, Vector2(b.position.x, b.end.y), b.end, Vector2(b.end.x, b.position.y)], UI.GLOW, 1.5)
	UI.text(self, Vector2(b.get_center().x, b.end.y + 15), "%d m" % int(each) if each < 1000.0 else "%d km" % int(each / 1000.0), 13, UI.GLOW, "label", 1)
	var k := Rect2(v.end.x - 176, v.end.y - 42, 164, 32)
	button("centre", k, "WHERE I AM", func(): _home(); zoom = maxf(zoom, 6.0), {"icon": "target", "size": 14})
	button("in", Rect2(k.position.x - 84, k.position.y, 36, 32), "", _zoom.bind(1.5), {"icon": "plus", "tip": "Closer"})
	button("out", Rect2(k.position.x - 44, k.position.y, 36, 32), "", _zoom.bind(1.0 / 1.5), {"icon": "minus", "tip": "Further off"})


## Where the small print goes.
static func _small(v: Rect2) -> Rect2:
	return Rect2(v.position.x + 12, v.end.y - 128, 212, 116)


## What the signs mean.
func _legend(v: Rect2) -> void:
	var b := _small(v)
	draw_rect(b.grow(3.0), Color(0, 0.05, 0.05, 0.86))
	UI.frame(self, b.grow(3.0), Color("52e0cc"), 1.0)
	draw_rect(Rect2(b.position, Vector2(b.size.x, 19)), Color("52e0cc"))
	draw_string(UI.font("head"), b.position + Vector2(7, 14), "SURVEY CHART", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color("00201c"))
	UI.icon(self, b.position + Vector2(b.size.x - 13, 9.5), "globe", 14, Color("00201c"))
	var n := 0
	for k in [["town or city", "box", Color("52e0cc")], ["ruin", "skull", Color("52e0cc")], ["Works", "hook", UI.RED], ["road", "road", UI.AMBER], ["water", "road", Color("58c4e8")], ["you", "play", UI.ROSE], ["been there", "box", UI.AMBER]]:
		var p := b.position + Vector2(8 + (n % 2) * 104, 34 + (n / 2) * 21)
		match k[1]:
			"box": UI.frame(self, Rect2(p + Vector2(1, -5), Vector2(11, 11)), k[2], 1.5)
			"road": draw_rect(Rect2(p + Vector2(0, -0.5), Vector2(14, 2)), k[2])
			_: UI.icon(self, p + Vector2(7, 0), k[1], 13, k[2])
		UI.text(self, p + Vector2(20, 5), k[0], 14, UI.TEXT)
		n += 1


## What is known of the place that was pointed at.
func _told(s: Rect2, me: Vector3) -> void:
	if pick.is_empty():
		UI.prompt(self, Rect2(s.position, Vector2(s.size.x, 40)), "No place selected")
		var y := s.position.y + 56.0
		for t in [["Drag", "to move about"], ["Wheel", "to look closer; close enough, and houses can be told apart"], ["Press a place", "to hear what is known of it"]]:
			UI.text(self, Vector2(s.position.x + 2, y + 14), t[0], 15, UI.GLOW, "label")
			y += 18.0 + para(Vector2(s.position.x + 2, y + 16), t[1], s.size.x - 4, 15, UI.DIM) + 8.0
		return
	var c := Rect2(s.position, Vector2(s.size.x, 126))
	UI.card(self, c)
	UI.beacon(self, c.position + Vector2(48, 62), "crest%d" % clampi(pick["culture"], 0, 9), 76, UI.GLOW if not pick["gone"] else UI.DIM, 0.5)
	var x := c.position.x + 98
	UI.lit(self, Vector2(x, c.position.y + 34), pick["name"], 22, UI.GLOW, "label", 0, c.end.x - x - 8)
	var what := String(pick["kind"]).to_lower() if pick["purpose"] == "" else String(pick["purpose"])
	UI.text(self, Vector2(x, c.position.y + 57), "%s of %s" % [what.capitalize(), pick["people_name"]], 15, UI.TEXT, "text", 0, c.end.x - x - 8)
	UI.text(self, Vector2(x, c.position.y + 77), "Founded in the year %d" % pick["founded"], 15, UI.TEXT, "text", 0, c.end.x - x - 8)
	UI.text(self, Vector2(x, c.position.y + 97), "Nobody lives here" if pick["gone"] else "%d people" % pick["folk"], 15, UI.TEXT, "text", 0, c.end.x - x - 8)
	var d := (Vector2(pick["at"].x, pick["at"].z) - Vector2(me.x, me.z)).length()
	UI.text(self, Vector2(x, c.position.y + 117), "%.1f km away" % (d / 1000.0), 15, UI.AMBER, "label")
	var y := c.end.y + 8.0
	# the way there
	var can: bool = way.has("hours")
	button("travel", Rect2(s.position.x, y, s.size.x, 40), "Travel there", _set_out, {"emblem": "atlas", "off": not can, "size": 16})
	var line: String = way.get("say", "")
	if can:
		line = "At once" if way["hours"] <= 0.0 else "%d hours on foot" % maxi(roundi(way["hours"]), 1) if way["hours"] >= 1.5 else "An hour on foot"
		line += ", with %d beside you" % way["with"] if way["with"] > 0 else ""
		line += ". The world is saved when you arrive."
	y += 42.0 + para(Vector2(s.position.x + 2, y + 40), line, s.size.x - 4, 14, UI.DIM) + 8.0
	if ["news", "said", "folk", "past"].all(func(k): return story.get(k, PackedStringArray()).is_empty()):
		para(Vector2(s.position.x + 2, y), "Nobody has written anything down about it.", s.size.x - 4, 15, UI.DIM)
	for part in [["Lately", "news", UI.TEXT], ["They say", "said", UI.AMBER], ["The people", "folk", UI.TEXT], ["What is remembered", "past", UI.DIM]]:
		var v: PackedStringArray = story.get(part[1], PackedStringArray())
		if v.is_empty() or y > s.end.y - 66.0:
			continue
		y += UI.heading(self, Vector2(s.position.x, y), part[0], s.size.x) - 3.0
		for e in v:
			var n := UI.flow(e, 15, s.size.x - 12.0).size()
			if y + n * 20.7 > s.end.y:
				break
			draw_rect(Rect2(s.position.x, y + 9, 3, 3), part[2])
			y += para(Vector2(s.position.x + 10, y - 2), e, s.size.x - 12.0, 15, part[2]) + 3.0
		y += 7.0


func _set_out() -> void:
	var id: int = pick["id"]
	game.shut_all()
	game.open("journey", {"place": id})


func _choose(p: Dictionary) -> void:
	pick = p
	way = world.trip(p["id"])
	_way_t = 1.0
	story = world.place_story(p["id"])
