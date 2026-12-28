class_name Mini
extends Node2D
## The small map in the upper right corner: the chart and the ground plan the large one shows
## (`world/chart.rs`), a couple of streets of it, with north above and whoever wears this in the
## middle. Under it, where that is, and what they think of one there.
##
## The chart lies behind the glass and is moved about under it; it is drawn anew only when one
## comes near the edge of it.

const SIZE := Vector2(200, 154)
const GLASS := Rect2(5.2, 5.0, 190.0, 143.4)
const SCALE := 1.55  # units to the metre
## Who else is abroad, and the picture for it. (Whoever walks with one is a dot like everybody.)
const ABROAD := {"party": "party", "cart": "cart", "mine": "cart", "dear": "heart", "tame": "paw", "machine": "claw"}

var world: BloomWorld
var game: Node
var here := {}  # what `around` said last
var opens := Callable()  # what pressing it does
var panes: Array[Hud.Pane] = []

var _map := Node2D.new()
var _glass: Control
var _land: Hud.Pane
var _folk: Hud.Pane
var _goals: Hud.Pane
var _self: Hud.Pane
var _sweep: Hud.Pane
var _plates: Hud.Pane
var _tex: Texture2D
var _part := Rect2()  # the piece of the world it is a picture of, in metres
var _fine := 0.0  # and how many dots there are to a unit
var _asked := 0.0
var _around_t := 0.0
var _faces := []
var _faces_t := 0.0
var _life := []  # explorers, carts, animals and machines, as the large map has them
var _life_t := 0.0
var _folk_t := 0.0
var _plan := {}
var _plan_of := -1
var _signs := []  # where, and which pictogram
var _signs_at := Vector2.INF
var _board: Texture2D


func _init() -> void:
	add_child(_map)
	_pane(_paint_back, _map)
	_glass = Hud.glass(_map)
	_land = _pane(_paint_land, _glass)
	_folk = _pane(_paint_folk, _glass)
	_goals = _pane(_paint_goals, _glass)
	_self = _pane(_paint_self, _glass)
	_sweep = _pane(_paint_sweep, _glass)
	_pane(_paint_front, _map)
	_plates = _pane(_paint_plates, self)


func _pane(paint: Callable, on: Node) -> Hud.Pane:
	var c := Hud.Pane.new(paint)
	panes.append(c)
	on.add_child(c)
	return c


func step(dt: float, open: bool) -> void:
	_around_t -= dt
	if open:
		_faces_t -= dt
		_life_t -= dt
	# (none of this is worth a wait: not while the world is about something else, but for a second at most)
	var due := minf(_around_t, minf(_faces_t, _life_t)) if open else _around_t
	var ready := due <= 0.0 and (due < -1.0 or world.at_rest())
	if ready and _around_t <= 0.0:
		_around_t = 1.0
		var d: Dictionary = world.around()
		if not d.is_empty():
			here = d
	if not open:
		return
	var p3: Vector3 = world.player_spot()
	var p := Vector2(p3.x, p3.z)
	if ready and _faces_t <= 0.0:
		_faces_t = 0.35
		_faces = world.faces(60.0)
	if ready and _life_t <= 0.0:
		_life_t = 1.0
		_life = world.map_life().filter(func(m): return ABROAD.has(m["kind"]) and Vector2(m["at"].x, m["at"].z).distance_to(p) < 90.0)
	_folk_t -= dt
	if _folk_t <= 0.0:
		# (at this size nobody gets a dot further in less)
		_folk_t = 0.1
		_folk.queue_redraw()
	var d: Dictionary = world.mini_drawn()
	if not d.is_empty():
		_tex = d["picture"]
		_part = d["rect"]
		_asked = 0.0
		_folk.queue_redraw()
	# ahead of time, so that one never walks off the edge of it
	_asked -= dt
	var need := Rect2(p - GLASS.size / SCALE * 0.5, GLASS.size / SCALE).grow(12.0)
	if _asked <= 0.0 and not (_tex != null and _part.encloses(need) and _fine == UI.k):
		_asked = 4.0
		_fine = UI.k
		var step := 1.0 / (SCALE * UI.k)
		var whole := GLASS.size * 1.9 * UI.k
		var from := p - whole * step * 0.5
		world.mini_draw(from.x, from.y, step, roundi(whole.x), roundi(whole.y))
	var at: int = here.get("place", -1)
	if at != _plan_of:
		_plan_of = at
		_plan = world.town_plan(at) if at >= 0 else {}
		_signs_at = Vector2.INF
	if _signs_at.distance_to(p) > 6.0:
		_signs_at = p
		_signs.clear()
		if not _plan.is_empty():
			var h: PackedFloat32Array = _plan["houses"]
			var v: PackedStringArray = _plan["signs"]
			for i in v.size():
				if v[i] == "" or minf(h[i * 4 + 2], h[i * 4 + 3]) * SCALE < 11.0:
					continue
				var c := Vector2(h[i * 4] + h[i * 4 + 2] * 0.5, h[i * 4 + 1] + h[i * 4 + 3] * 0.5)
				if need.grow(8.0).has_point(c):
					_signs.append([c, v[i]])


## Everything where it belongs just now. `clock` runs; `open`: is the map itself to be seen, or
## only the plates?
func arrange(open: bool, yaw: float, clock: float, creative: bool) -> void:
	_map.visible = open
	if open:
		var g := UI.snap(GLASS)
		if g.position != _glass.position or g.size != _glass.size:
			_glass.position = g.position
			_glass.size = g.size
		var mid := (g.size * 0.5 * UI.k).round() / UI.k
		var p3: Vector3 = world.player_spot()
		var p := Vector2(p3.x, p3.z)
		_land.visible = _tex != null
		_land.keep([_tex, _signs_at])
		_land.hang(mid - (p - _part.position) * SCALE)
		_folk.hang(mid - (p - _part.position) * SCALE)
		_self.hang(mid)
		_self.rotation = -yaw
		var s := fposmod(clock * 0.24, 2.2)
		_sweep.visible = s < 1.0
		_sweep.hang(Vector2(0, g.size.y * s))
		# what one is looking for, held at the edge while it is further off
		var room := Rect2(Vector2.ZERO, g.size).grow(-9.0)
		var v := []
		for m: Dictionary in _life:
			var q: Vector2 = mid + (Vector2(m["at"].x, m["at"].z) - p) * SCALE
			if room.has_point(q):
				v.append([(q * UI.k).round() / UI.k, ABROAD[m["kind"]], m["tone"], false])
		for m: Dictionary in game.marks():
			if m["icon"] == "person" or m["icon"] == "sword":
				continue
			var q: Vector2 = mid + (Vector2(m["at"].x, m["at"].z) - p) * SCALE
			var far := not room.has_point(q)
			if far:
				q = _edge(room, mid, q)
			v.append([(q * UI.k).round() / UI.k, m["icon"], m.get("tone", UI.GLOW), far])
		_goals.keep(v)
	_plates.hang(Vector2(SIZE.x, SIZE.y + 5.0 if open else 0.0))
	_plates.keep([here.get("place", -1), here.get("name", ""), here.get("word", ""), here.get("rank", ""), roundi(here.get("bounty", 0.0) * 100.0), roundi(here.get("tithe", 0.0) * 100.0), creative])


# ------------------------------------------------------------- the map

func _paint_back(c: Hud.Pane) -> void:
	var g := UI.snap(GLASS)
	Hud.shade(c, Rect2(Vector2(4, 4), SIZE - Vector2(8, 8)), 12, 0.5)
	c.draw_rect(g, UI.BLACK)
	if _board == null:
		_board = BloomArt.circuit(256)
	c.draw_texture_rect_region(_board, g, Rect2(Vector2(20, 60), g.size))


func _paint_land(c: Hud.Pane) -> void:
	if _tex == null:
		return
	c.draw_texture_rect(_tex, Rect2(Vector2.ZERO, _part.size * SCALE), false)
	for v: Array in _signs:
		UI.icon(c, (v[0] - _part.position) * SCALE, v[1], 11.0, Color(UI.GLOW, 0.85))


func _paint_folk(c: Hud.Pane) -> void:
	for f: Dictionary in _faces:
		var h: Vector3 = world.head_of(f["id"])
		if h == Vector3.ZERO:
			continue
		var q := (Vector2(h.x, h.z) - _part.position) * SCALE
		c.draw_rect(Rect2(q - Vector2(2, 2), Vector2(4, 4)), Color(0, 0.04, 0.05, 0.9))
		c.draw_rect(Rect2(q - Vector2(1.2, 1.2), Vector2(2.4, 2.4)), UI.RED if f["foe"] else (UI.GLOW if f["known"] else Color("a8d8f0")))


func _paint_goals(c: Hud.Pane) -> void:
	for m: Array in c.shows:
		var far: bool = m[3]
		UI.icon(c, m[0], m[1], 13.0 if not far else 11.0, Color(0, 0.05, 0.05, 0.9))
		UI.icon(c, m[0], m[1], 11.0 if not far else 9.0, Color(m[2], 0.6 if far else 1.0))


## Oneself, and where one looks: straight up, and turned as one turns.
func _paint_self(c: Hud.Pane) -> void:
	var cone := PackedVector2Array([Vector2.ZERO])
	var tones := PackedColorArray([Color(UI.GLOW, 0.36)])
	for i in 9:
		cone.append(Vector2(0, -40.0).rotated((i / 8.0 - 0.5) * 1.35))
		tones.append(Color(UI.GLOW, 0.0))
	c.draw_polygon(cone, tones)
	var v := PackedVector2Array([Vector2(0, -6.6), Vector2(4.4, 4.6), Vector2(0, 2.0), Vector2(-4.4, 4.6)])
	c.draw_colored_polygon(v, Color("ff3f55"))
	v.append(v[0])
	c.draw_polyline(v, Color("ffe9ec"), 1.1, true)


## (A line that runs down it now and then.)
func _paint_sweep(c: Hud.Pane) -> void:
	Hud.ramp(c, Rect2(0.0, -16.0, GLASS.size.x + 1.0, 16.0), Color(UI.GLOW, 0.0), Color(UI.GLOW, 0.10))


func _paint_front(c: Hud.Pane) -> void:
	var g := UI.snap(GLASS)
	UI.text(c, Vector2(g.get_center().x, g.position.y + 14.0), "N", 10, Color("45b392"), "head", 1)
	UI.scan(c, g, 0.7)
	UI.plate(c, "bezel", Rect2(Vector2.ZERO, SIZE))
	c.spot("mini", Rect2(Vector2.ZERO, SIZE), opens, "The map (%s). %s puts this small one away" % [Prefs.hint("map"), Prefs.hint("minimap")])


## Where the line from the middle to a point leaves a rectangle.
static func _edge(r: Rect2, mid: Vector2, q: Vector2) -> Vector2:
	var d := q - mid
	var k := minf(r.size.x * 0.5 / maxf(absf(d.x), 0.001), r.size.y * 0.5 / maxf(absf(d.y), 0.001))
	return mid + d * minf(k, 1.0)


# ------------------------------------------------------------- the plates under it

## Where one is and how one stands there, each on a plate of its own. They end at the right, in a
## line with the map.
func _paint_plates(c: Hud.Pane) -> void:
	if here.is_empty():
		return
	var word := String(here.get("word", "")).to_upper()
	var small := Hud.px(10)
	var ww := UI.width(word, small, "label") + 12.0 if word != "" else 0.0
	var name := UI.fit(String(here.get("name", "")).to_upper(), 14, "label", 230.0)
	var w := maxf(UI.width(name, 14, "label") + ww + 44.0 + (7.0 if word != "" else 0.0), 120.0)
	var r := UI.snap(Rect2(-w, 0.0, w, 27.0))
	bright(c, r)
	UI.emblem(c, r.position + Vector2(17.0, 13.2), "wild" if here.get("place", -1) < 0 else "town", 18.0)
	UI.text(c, r.position + Vector2(33.0, 18.0), name, 14, Color("04302a"), "label")
	if word != "":
		var q := UI.snap(Rect2(r.end.x - ww - 10.0, r.position.y + 5.6, ww, 15.6))
		c.draw_rect(q, Color("02251c"))
		UI.text(c, Vector2(q.get_center().x, q.end.y - 4.2), word, small, Color("3cd0a8"), "label", 1)
	var y := 31.0
	var rank: String = here.get("rank", "")
	if rank != "":
		var rw := UI.width(rank, small + 1, "label") + 31.0
		var b := UI.snap(Rect2(-rw, y, rw, 19.6))
		c.draw_rect(b, Color("002c23"))
		UI.frame(c, b, Color("0a5a4a"))
		UI.emblem(c, b.position + Vector2(13.4, 9.8), "doc", 13.0)
		UI.text(c, b.position + Vector2(25.0, 13.8), rank, small + 1, Color("93e2c9"), "label")
		y += 24.0
	if here.get("bounty", 0.0) > 0.5:
		y = _due(c, y, "bounty", "Bounty ¤%.2f" % here["bounty"], Color("a8123c"), Color("620420"), Color("ff7a92"), Color("ffc4d0"))
	if here.get("tithe", 0.0) > 0.5:
		y = _due(c, y, "coin", "Tithe due ¤%.2f" % here["tithe"], Color("8a4d0c"), Color("4c2804"), Color("ffc46a"), Color("ffe6bc"))
	if c.shows.size() > 6 and c.shows[6]:
		var cw := UI.width("CREATIVE", 12, "head") + 45.0
		var b := UI.snap(Rect2(-cw, y, cw, 29.4))
		Hud.glow(c, b, Color(UI.CYAN, 0.22), 8)
		bright(c, b, Color("d4fbff"), Color("7be6ee"), Color("2a9fae"))
		UI.emblem(c, b.position + Vector2(18.0, 14.4), "cube", 19.0)
		UI.text(c, b.position + Vector2(33.0, 19.2), "CREATIVE", 12, Color("0a4450"), "head")


func _due(c: Hud.Pane, y: float, sign_name: String, s: String, top: Color, foot: Color, edge: Color, ink: Color) -> float:
	var w := UI.width(s, Hud.px(12), "label") + 44.0
	var r := UI.snap(Rect2(-w, y, w, 28.6))
	Hud.glow(c, r, Color(top.lightened(0.1), 0.42), 12)
	c.draw_rect(r.grow(1.0), Color(0.05, 0.0, 0.01, 0.9))
	Hud.ramp(c, r, top, foot)
	UI.hair(c, Rect2(r.position, Vector2(r.size.x, 1.5)), Color(edge, 0.7))
	UI.hair(c, Rect2(r.position, Vector2(1.5, r.size.y)), Color(edge, 0.45))
	UI.emblem(c, r.position + Vector2(16.0, 14.4), sign_name, 18.0)
	UI.text(c, r.position + Vector2(32.4, 18.4), s, Hud.px(12), ink, "label")
	return y + 33.0


## A plate of bright glass with dark letters on it.
static func bright(c: CanvasItem, r: Rect2, line := Color("c4fff2"), top := Color("7eeed6"), foot := Color("229c8b")) -> void:
	c.draw_rect(r.grow(1.0), Color(0.0, 0.07, 0.06, 0.95))
	Hud.ramp(c, r, top, foot)
	UI.hair(c, Rect2(r.position, Vector2(r.size.x, 1.5)), line)
	UI.hair(c, Rect2(r.position, Vector2(1.5, r.size.y)), Color(line, 0.7))
	UI.hair(c, Rect2(r.position.x, r.end.y - 1.0, r.size.x, 1.0), foot.darkened(0.45))
