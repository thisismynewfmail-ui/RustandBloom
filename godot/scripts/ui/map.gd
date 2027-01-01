extends Screen
## The world on black glass. The chart itself is drawn by `chart.rs` for exactly the piece of glass it is seen
## through, on a thread of its own; everything that can be pointed at is laid over it here. On the left the book of
## addresses and the key, which is also how one says what one wants to see; on the right whatever has been pointed at,
## and the way there.

## What one sees of a world at a zoom of one, in metres: the measure of everything on the glass, however large the world is that lies under it.
const WORLD := 32768.0
const CLOSEST := 72.0
const SIDE := 280.0

## The pages of the key, and what can be found on each: [word, pictogram, colour].
const PAGES := [["towns", "Towns", "at_village"], ["places", "Places", "wonder"], ["routes", "Routes", "road"], ["life", "Life", "people"], ["realms", "Realms", "crown"]]
const PLACES := {
	"wonder": ["Landmark", "wonder", Color("ffd98a")], "cave": ["Cave", "cave", Color("b8c4d8")], "ore": ["Ore", "pick", Color("ff9a52")], "gem": ["Gems", "gem", Color("9fd8ff")],
	"wood": ["Timber", "pine", Color("7fe0a0")], "herb": ["Herbs", "leaf", Color("b8f07a")], "fish": ["Fish", "fish", Color("66dcec")], "room": ["Good earth", "sprout", Color("d8e07a")],
	"camp": ["Camp", "tent", Color("ffb45e")], "home": ["Home", "house", Color("fff0b0")], "work": ["Work", "hammer", Color("c8d0ff")], "shop": ["Yours", "bag", Color("a8ffd8")],
	"reclaim": ["Reclamation", "crush", Color("c8603a")],
}
const ROUTES := {
	"roads": ["Road", "road", Color("cee4e2")], "paths": ["Worn path", "path", Color("ecc468")], "rivers": ["River", "river", Color("58c4e8")], "trade": ["Trade", "swap", Color("ff9ad0")], "trail": ["Your way", "boots", Color("ff8db4")],
}
const LIFE := {
	"party": ["Explorers", "party", Color("d8fff2")], "cart": ["Carts, coaches", "cart", Color("ffd9a0")], "with": ["With you", "person", Color("9ef59e")], "dear": ["Dear to you", "heart", Color("ff8fb8")],
	"tame": ["Your animals", "paw", Color("e6d49a")], "herd": ["Wild herds", "paw", Color("c8b478")], "machine": ["Machines", "claw", Color("ff5a5a")], "mine": ["Your wheels", "boat", Color("9adcf2")],
}
const MARKS := [["been", "Visited: travel there", "boots", Color("ffd34e")], ["hidden", "A hidden people's town", "eye", Color("c79aff")], ["gone", "Ruined, or empty", "ringgone", Color("a8b8b4")]]

# kept while the game runs, so that the map is as one left it
static var page := 0
static var only := {"towns": {}, "places": {}, "routes": {}, "life": {}, "realms": {}, "marks": {}}
static var shut := {}
static var _whole := {}  # the chart of all of it, once for each world
static var _signs := {}

var places := []
var finds := []
var life := []
var lines := {}
var books := []
var pins := []
var realms := []
var sorts := PackedStringArray()

var zoom := 1.0
var want := 1.0  # where the zoom is going
var hold_at := Vector2.ZERO  # and about which point of the glass
var mid := Vector2(0.5, 0.5)
var glide := Vector2(-1, -1)  # a place the map is sliding to
var pick := {}  # what has been pointed at, and what of: `of` is place, find, life or spot
var story := {}
var quote := {}
var plan := {}
var plan_of := -1
var going := {}  # a journey, while there is one
var _arrive := -1.0

var wide := WORLD  # how far this world goes
var _near: Texture2D
var _near_at := Rect2()
var _asked := []
var _still := 0.0
var _board: Texture2D
var _v := Rect2()
var _t := 0.0
var _click := ["", -9.0]
var _moved := false
var _drawn := []  # the settlements whose signs were drawn last: where in the world, how large the sign is, and where beside it the name
var _set_down: Array[Rect2] = []  # and where the things stand that no name is written over


func begin(o: Dictionary) -> void:
	var k := str(world.get_instance_id())
	wide = world.map_wide()
	if not _whole.has(k):
		_whole = {k: world.map_chart(0, 0, wide / 1024.0, 1024, 1024)}
	_board = BloomArt.circuit(256)
	sorts = BloomWorld.map_sorts()
	realms = BloomWorld.map_realms()
	_look()
	_home()
	var z: float = world.map_zoom(0.0)
	zoom = maxf(float(o.get("zoom", z if z > 0.5 else 5.0)), _least())
	want = zoom
	if o.has("page"):
		page = int(o["page"])
	for p in places:
		if p["name"] == o.get("pick", "") or p["id"] == o.get("place", -1):
			_choose(p, "place")
			_go(Vector2(p["at"].x, p["at"].z))


func finish() -> void:
	world.map_zoom(want)


## Ask again what there is. (People walk, towns are founded.)
func _look() -> void:
	places = world.map_places()
	# the large ones first: they keep their room on the glass
	places.sort_custom(func(a, b): return _weight(a) > _weight(b))
	finds = world.map_finds()
	life = world.map_life()
	lines = world.map_lines()
	books = world.map_books()
	pins = world.map_pins()
	if not pick.is_empty():
		var v: Array = {"place": places, "life": life, "find": finds}.get(pick["of"], [])
		for p in v:
			# (what has no number is known by where it is: more than one town has a recycling centre)
			if p.get("id", p["at"]) == pick.get("id", pick["at"]) and p.get("kind", "") == pick.get("kind", ""):
				var of: String = pick["of"]
				pick = p
				pick["of"] = of
				break


## What the cuckoos have grown is on every map, however little of the country one sees of it at a time, and nothing else is ever laid over its sign.
static func _nest(p: Dictionary) -> bool:
	return p["what"] == "alien nest"


static func _weight(p: Dictionary) -> float:
	return (500.0 if _nest(p) else 0.0) + p["size"] * 10.0 + (60.0 if p["mine"] else 0.0) + (4.0 if p["ken"] == 3 else 0.0) + minf(p["folk"], 900.0) * 0.01 - (12.0 if p["gone"] else 0.0)


func _me() -> Vector3:
	return world.player_spot()


func _home() -> void:
	var p := _me()
	mid = Vector2(p.x, p.z) / WORLD
	glide = Vector2(-1, -1)


func _go(at: Vector2) -> void:
	glide = at / WORLD


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 1.0
		_look()
	var typing_now := typing()
	if going.is_empty() and not typing_now:
		var d := Vector2(Input.get_axis("ui_left", "ui_right"), Input.get_axis("ui_up", "ui_down"))
		d += Vector2(float(Input.is_key_pressed(KEY_D)) - float(Input.is_key_pressed(KEY_A)), float(Input.is_key_pressed(KEY_S)) - float(Input.is_key_pressed(KEY_W)))
		if d.length() > 0.1:
			mid += d.limit_length(1.0) * dt * 0.75 / zoom
			glide = Vector2(-1, -1)
	if glide.x >= 0.0:
		mid = mid.lerp(glide, 1.0 - exp(-dt * 9.0))
		if mid.distance_to(glide) * zoom < 0.0008:
			mid = glide
			glide = Vector2(-1, -1)
	if absf(want - zoom) > 0.001 * zoom:
		var was := zoom
		zoom = lerpf(zoom, want, 1.0 - exp(-dt * 14.0))
		if absf(want - zoom) < 0.004 * zoom:
			zoom = want
		# the point under the pointer stays under it
		if hold_at != Vector2.ZERO and _v.size.y > 0.0:
			mid += (hold_at - _v.get_center()) / _v.size.y * (1.0 / was - 1.0 / zoom)
	if not going.is_empty():
		_travel_on(dt)


# ------------------------------------------------------------- hands

func wheel(d: int) -> void:
	if _v.has_point(mouse) and not _panels().any(func(r): return r.has_point(mouse)):
		_zoom(0.80 if d > 0 else 1.25, mouse)


func _zoom(k: float, about := Vector2.ZERO) -> void:
	want = clampf(want * k, _least(), CLOSEST)
	hold_at = about
	glide = Vector2(-1, -1)
	world.map_zoom(want)


func key(e: InputEventKey) -> bool:
	if not going.is_empty():
		return true
	if typing():
		return false
	var k := e.physical_keycode if e.physical_keycode != 0 else e.keycode
	if k in [KEY_EQUAL, KEY_KP_ADD, KEY_PAGEUP, KEY_E]:
		_zoom(1.5)
	elif k in [KEY_MINUS, KEY_KP_SUBTRACT, KEY_PAGEDOWN, KEY_Q]:
		_zoom(1.0 / 1.5)
	elif k in [KEY_C, KEY_HOME]:
		_home()
	elif k == KEY_X:
		_everything()
	elif k == KEY_TAB:
		page = (page + (PAGES.size() - 1 if e.shift_pressed else 1)) % PAGES.size()
	elif k == KEY_B:
		if not pick.is_empty():
			_bookmark()
	elif k == KEY_P:
		_pin(mid * WORLD)
	elif k == KEY_BACKSPACE:
		only = {"towns": {}, "places": {}, "routes": {}, "life": {}, "realms": {}, "marks": {}}
	elif k in [KEY_ENTER, KEY_KP_ENTER]:
		if pick.get("of", "") == "place" and quote.get("why", "x") == "":
			_set_off(false)
	else:
		return k in [KEY_W, KEY_A, KEY_S, KEY_D, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT]
	return true


func _everything() -> void:
	want = _least()
	hold_at = Vector2.ZERO
	glide = Vector2.ONE * 0.5 * wide / WORLD


## From how far off all of it fits on the glass.
func _least() -> float:
	return WORLD / wide


func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		if e.button_index == MOUSE_BUTTON_LEFT and e.double_click and over == "map" and going.is_empty():
			_home()
		if e.button_index == MOUSE_BUTTON_LEFT and e.pressed:
			_moved = false
	elif e is InputEventMouseMotion and _down == "map" and e.position.distance_to(_down_at) > 3.0:
		_moved = true
	super(e)


# ------------------------------------------------------------- the whole of it

func paint() -> void:
	dim(0.4)
	var full := size - Vector2(56, 44)
	var r := Rect2((size - full) * 0.5, full)
	var q := sheet(r, "World map", "map", "lamp_green")
	q = q.grow_individual(8, 8, 6, 6)
	var v := UI.snap(Rect2(q.position, Vector2(q.size.x, q.size.y - 27.0)))
	_v = v
	hot("map", v, Callable(), "", func(): _pin_here())
	if _down == "map" and going.is_empty():
		if _moved:
			mid -= (mouse - _down_at) / (v.size.y * zoom)
			glide = Vector2(-1, -1)
		_down_at = mouse
	var half := v.size / (v.size.y * zoom) * 0.5
	# (a little of the dark round the edge may be seen, so that nothing at the edge is under a panel)
	var slack := Vector2(minf(half.x * 0.72, 0.42), minf(half.y * 0.5, 0.2))
	var all := Vector2.ONE * wide / WORLD
	mid = mid.clamp((half - slack).min(all * 0.5), (all - half + slack).max(all * 0.5))
	_chart(v, half)
	var to := func(x: float, z: float) -> Vector2: return v.get_center() + (Vector2(x, z) / WORLD - mid) * v.size.y * zoom
	draw_set_transform(Vector2.ZERO)
	_town(v, to)
	_routes(v, to)
	_things(v, to)
	_folk(v, to)
	_places(v, to)
	_marks(v, to)
	UI.frame(self, v, Color(UI.EDGE, 1.0), 1.5)
	_scale(v)
	if going.is_empty():
		_left(v)
		_keys(v)
		if not pick.is_empty():
			_told(v)
		_below_it(v)
	else:
		_road(v)
		if _below:
			_below.visible = false
	_foot(Rect2(q.position.x, v.end.y + 5.0, q.size.x, 22.0))


## Where the panels lie, so that the wheel does not turn the map under them.
func _panels() -> Array:
	var v: Array = [Rect2(_v.position, Vector2(SIDE + 14.0, _left_h))]
	if not pick.is_empty():
		v.append(Rect2(_v.end.x - 312.0, _v.position.y, 312.0, _told_h + 14.0))
	if _below_h > 0.0:
		v.append(_below_at)
	return v


## The chart itself. While it is being moved about it is the last one there was, pushed and stretched; as soon as it lies
## still, one drawn for exactly these pixels.
func _chart(v: Rect2, half: Vector2) -> void:
	draw_rect(v, UI.BLACK)
	draw_texture_rect(_board, v, true)
	var got: Dictionary = world.map_got(0)
	if not got.is_empty():
		_near = got["image"]
		_near_at = got["at"]
	var what := 8
	for i in 3:
		var k: String = ["rivers", "roads", "paths"][i]
		if _shown("routes", k):
			what |= 1 << i
	var seen := Rect2((mid - half) * WORLD, half * 2.0 * WORLD)
	var now := [mid, zoom, v.size, UI.k, what, lines.get("roads", 0), lines.get("paths", 0)]
	if now != _asked:
		_asked = now
		_still = age
	elif _still >= 0.0 and age - _still > 0.06:
		_still = -1.0
		world.map_ask(0, seen.position.x, seen.position.y, WORLD / (v.size.y * zoom * UI.k), roundi(v.size.x * UI.k), roundi(v.size.y * UI.k), what)
	# the picture of the whole underneath, and the last good one over it, both where they belong
	var place := func(at: Rect2) -> Rect2: return Rect2(v.position + (at.position - seen.position) / seen.size * v.size, at.size / seen.size * v.size)
	_lay(_whole.values()[0], place.call(Rect2(0, 0, wide, wide)), v)
	if _near != null:
		_lay(_near, place.call(_near_at), v)
	UI.scan(self, v, 0.45)


## A picture that may hang out over the edge of the glass, cut off at it.
func _lay(t: Texture2D, r: Rect2, v: Rect2) -> void:
	var c := r.intersection(v)
	if c.size.x < 1.0 or c.size.y < 1.0:
		return
	var s := t.get_size() / r.size
	draw_texture_rect_region(t, c, Rect2((c.position - r.position) * s, c.size * s))


# ------------------------------------------------------------- what is shown

## Is a kind of thing to be shown? If nothing has been asked for, everything is.
func _shown(p: String, k: Variant) -> bool:
	return only[p].is_empty() or only[p].has(k)


func _ask(p: String, k: Variant) -> void:
	var id := "%s:%s" % [p, k]
	if _click[0] == id and age - _click[1] < 0.35:
		# twice: that and nothing else
		only[p] = {k: true}
		_click = ["", -9.0]
		return
	_click = [id, age]
	if only[p].has(k):
		only[p].erase(k)
	else:
		only[p][k] = true


func _place_shown(p: Dictionary) -> bool:
	if not _shown("towns", p["sort"]) or not _shown("realms", p["culture"]):
		return false
	var m: Dictionary = only["marks"]
	if m.is_empty():
		return true
	return m.has("been") and p["ken"] == 3 or m.has("hidden") and p["hidden"] or m.has("gone") and p["gone"]


func _life_of(k: String) -> int:
	return life.reduce(func(a, f): return a + int(f["kind"] == k), 0)


## The sign of a settlement, `px` across.
func _sign(p: Dictionary, c: Vector2, px: float, a := 1.0) -> void:
	var n := maxi(roundi(px * UI.k), 9)
	var k := "%d %d %d %d %s %d" % [p["sort"], p["size"], p["culture"], p["ken"], p["gone"], n]
	if not _signs.has(k):
		_signs[k] = BloomArt.seal(p["sort"], p["size"], p["culture"], p["ken"], p["gone"], n)
	var s := n / UI.k
	draw_texture_rect(_signs[k], Rect2(((c - Vector2(s, s) * 0.5) * UI.k).round() / UI.k, Vector2(s, s)), false, Color(1, 1, 1, a))


const SPAN := [0.74, 0.78, 0.88, 1.0, 1.18, 1.36]


func _span(p: Dictionary) -> float:
	return clampf(20.0 + 5.0 * log(maxf(zoom, 1.0)), 20.0, 34.0) * SPAN[p["size"]]


# ------------------------------------------------------------- towns

## Streets and houses, once one is close enough to tell them apart.
func _town(v: Rect2, to: Callable) -> void:
	if zoom < 14.0:
		return
	var best := {}
	var far := 420.0
	for p in places:
		var d := Vector2(p["at"].x, p["at"].z).distance_to(mid * WORLD)
		if d < far and not p["gone"] and p["ken"] >= 2:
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
	# what lies open: gardens, water, squares, the wall round it
	var ground: Texture2D = plan.get("ground")
	if ground:
		var all := Rect2(to.call(plan["at"].x, plan["at"].y), Vector2.ONE * float(plan["wide"]) * scale)
		var see := all.intersection(v.grow(-2))
		if see.has_area():
			var k := ground.get_size() / all.size
			draw_texture_rect_region(ground, see, Rect2((see.position - all.position) * k, see.size * k), Color(1, 1, 1, a))
	var s: PackedFloat32Array = plan["streets"]
	for i in s.size() / 5:
		var p: Vector2 = to.call(s[i * 5], s[i * 5 + 1])
		var q: Vector2 = to.call(s[i * 5 + 2], s[i * 5 + 3])
		if v.grow(-3).intersects(Rect2(p, q - p).abs().grow(1.0)):
			_clip_line(v.grow(-2), p, q, Color("0c3a36", 0.9 * a), maxf(s[i * 5 + 4] * scale, 1.0))
	# what goes over them on legs, and over the water
	var o: PackedFloat32Array = plan.get("over", PackedFloat32Array())
	for i in o.size() / 5:
		var p: Vector2 = to.call(o[i * 5], o[i * 5 + 1])
		var q: Vector2 = to.call(o[i * 5 + 2], o[i * 5 + 3])
		if v.grow(-3).intersects(Rect2(p, q - p).abs().grow(1.0)):
			_clip_line(v.grow(-2), p, q, Color(UI.AMBER if int(o[i * 5 + 4]) != 10 else UI.ICE, 0.7 * a), maxf(1.6 * scale, 1.0))
	var h: PackedFloat32Array = plan["houses"]
	for i in h.size() / 4:
		var p: Vector2 = to.call(h[i * 4], h[i * 4 + 1])
		var b := Rect2(p, Vector2(h[i * 4 + 2], h[i * 4 + 3]) * scale)
		if not v.grow(-2).encloses(b):
			continue
		var sign_name: String = plan["signs"][i]
		var id := "house%d" % i
		var on := warm(id) > 0.4
		draw_rect(b, Color(UI.CARD_HIGH if on or sign_name != "" else UI.CARD_LOW, 0.94 * a))
		UI.frame(self, b, Color(UI.ICE if on else UI.GLOW, (0.95 if sign_name != "" else 0.55) * a), 1.0)
		if sign_name != "" and minf(b.size.x, b.size.y) > 11.0:
			UI.icon(self, b.get_center(), sign_name, clampf(minf(b.size.x, b.size.y) * 0.62, 9.0, 26.0), Color(UI.GLOW, a))
		if a > 0.5:
			hot(id, b, Callable(), String(plan["names"][i]).capitalize())
	_quarters(v, to, a)


## What the parts of a town are called: quarters first, and the streets once one is near enough to walk them with a finger.
func _quarters(v: Rect2, to: Callable, a: float) -> void:
	if a < 0.3:
		return
	var scale := v.size.y * zoom / WORLD
	var taken: Array[Rect2] = []
	for w: Dictionary in plan["wards"]:
		var at: Vector2 = to.call(w["at"].x, w["at"].y)
		var s := String(w["name"]).to_upper()
		var px := clampi(int(sqrt(float(w["size"])) * scale * 0.17), 10, 19)
		var wide := UI.width(s, px, "head")
		var b := Rect2(at - Vector2(wide * 0.5 + 5, px * 0.5 + 4), Vector2(wide + 10, px + 8))
		if not v.grow(-4).encloses(b) or taken.any(func(t): return t.intersects(b)):
			continue
		taken.append(b)
		draw_rect(b, Color(0, 0.03, 0.03, 0.5 * a))
		UI.over(self, at + Vector2(0, px * 0.36), s, px, Color(_tone(w["kind"]), 0.95 * a), "head", 1)
		if a > 0.5:
			hot("ward" + s, b, Callable(), "%s\n%s" % [w["name"], sentence(w["says"])])
	# streets, along themselves
	if scale < 2.0:
		return
	for w: Dictionary in plan["ways"]:
		var p: Vector2 = to.call(w["a"].x, w["a"].y)
		var q: Vector2 = to.call(w["b"].x, w["b"].y)
		if p.x > q.x:
			var t := p
			p = q
			q = t
		var px := clampi(int(scale * 3.2), 9, 15)
		var wide := UI.width(w["name"], px, "label")
		var mid := (p + q) * 0.5
		if (q - p).length() < wide + 8.0 or not v.grow(-wide * 0.5).has_point(mid):
			continue
		var b := Rect2(mid - Vector2.ONE * wide * 0.4, Vector2.ONE * wide * 0.8)
		if taken.any(func(t): return t.has_point(mid)):
			continue
		taken.append(Rect2(mid - Vector2(12, 12), Vector2(24, 24)))
		draw_set_transform(mid, (q - p).angle(), Vector2.ONE)
		UI.text(self, Vector2(-wide * 0.5, px * 0.36), w["name"], px, Color(UI.AMBER, 0.95 * a), "label")
		draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


## The colour a quarter is written in.
func _tone(kind: String) -> Color:
	match kind:
		"Night": return Color("ff9ad0")
		"Harbour": return Color("7cc8ff")
		"Works", "Slum": return Color("c9a27c")
		"Villas", "Heart": return Color("f2d48a")
		"Faith", "College": return Color("c4b5ff")
		"Foreign": return Color("9ff0b4")
		"Garrison": return Color("ff9c8a")
	return Color("d6efe9")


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


## The same in dashes, which may walk along it.
func _dashes(v: Rect2, p: Vector2, q: Vector2, col: Color, w: float, each := 9.0, walk := 0.0) -> void:
	var l := p.distance_to(q)
	if l < 1.0 or l > 9000.0 or not v.intersects(Rect2(p, q - p).abs().grow(1.0)):
		return
	var d := (q - p) / l
	var x := fposmod(walk, each) - each
	while x < l:
		var a := p + d * maxf(x, 0.0)
		var b := p + d * minf(x + each * 0.55, l)
		if x + each * 0.55 > 0.0 and v.has_point(a) and v.has_point(b):
			draw_line(a, b, col, w)
		x += each


# ------------------------------------------------------------- lines

func _routes(v: Rect2, to: Callable) -> void:
	var g := v.grow(-2.0)
	if _shown("routes", "trade"):
		var t: PackedVector2Array = lines.get("trade", PackedVector2Array())
		var a := 0.75 if only["routes"].has("trade") else 0.16
		for i in t.size() / 2:
			var p: Vector2 = to.call(t[i * 2].x, t[i * 2].y)
			var q: Vector2 = to.call(t[i * 2 + 1].x, t[i * 2 + 1].y)
			_dashes(g, p, q, Color(ROUTES["trade"][2], a), 1.2, 11.0, age * 12.0)
	if _shown("routes", "trail"):
		var t: PackedVector2Array = lines.get("trail", PackedVector2Array())
		var a := 0.9 if only["routes"].has("trail") else 0.45
		for i in range(1, t.size()):
			var p: Vector2 = to.call(t[i - 1].x, t[i - 1].y)
			var q: Vector2 = to.call(t[i].x, t[i].y)
			if t[i].distance_to(t[i - 1]) < 200.0 and g.has_point(q) and p.distance_to(q) > 0.4:
				draw_rect(Rect2(q - Vector2(1.1, 1.1), Vector2(2.2, 2.2)), Color(ROUTES["trail"][2], a))
	# the way to whatever has been chosen
	if going.is_empty() and pick.get("of", "") == "place" and not quote.is_empty():
		_line(g, to, quote["line"], UI.AMBER, 1.0)


func _line(v: Rect2, to: Callable, l: PackedVector2Array, col: Color, upto: float) -> void:
	var walk := age * 16.0
	for i in range(1, l.size()):
		if float(i) / l.size() > upto:
			break
		var p: Vector2 = to.call(l[i - 1].x, l[i - 1].y)
		var q: Vector2 = to.call(l[i].x, l[i].y)
		_dashes(v, p, q, col, 2.0, 8.0, walk)
		walk -= p.distance_to(q)


# ------------------------------------------------------------- things and people

func _spot(c: Vector2, icon: String, px: float, tone: Color, on: bool) -> void:
	var b := Rect2(c - Vector2(px, px) * 0.5, Vector2(px, px)).grow(3.0)
	draw_rect(b, Color(0.0, 0.05, 0.05, 0.86))
	UI.frame(self, b, Color(UI.AMBER if on else tone, 1.0 if on else 0.75), 1.0)
	UI.icon(self, c, icon, px, tone)


## From far up the sign of a town covers whatever stands in it. The town comes first, with its name, and the other stands beside its sign: on the
## side where it is, or as near to that as there is room. `towns`: where each of them is on the glass, how far it is from there to the edge of its
## sign, and the plate its name was last written on.
func _beside(c: Vector2, half: float, towns: Array) -> Vector2:
	var far := Vector2(half, half)
	var under := func(t: Array, p: Vector2) -> bool: return t[0].clamp(p - far, p + far).distance_to(t[0]) < t[1]
	for t: Array in towns:
		if not under.call(t, c):
			continue
		var side: float = (c - t[0]).angle()
		for k in 12:
			var d := Vector2.from_angle(side + ceilf(k * 0.5) * (1 if k % 2 == 0 else -1) * TAU / 12.0)
			var p: Vector2 = t[0] + d * (t[1] + 0.5 + half * (absf(d.x) + absf(d.y)))
			var b := Rect2(p - far, far * 2.0)
			if _v.grow(-10).has_point(p) and not towns.any(func(q): return under.call(q, p) or q[2].has_area() and q[2].intersects(b)) and not _set_down.any(func(q): return q.intersects(b)):
				return p
		break
	return c


func _things(v: Rect2, to: Callable) -> void:
	var taken: Array[Rect2] = []
	var towns := _drawn.map(func(t): var c: Vector2 = to.call(t[0].x, t[0].z); return [c, t[1] * 0.5, Rect2(t[2].position + c, t[2].size)])
	_set_down.clear()
	for i in finds.size():
		var f: Dictionary = finds[i]
		var k: String = f["kind"]
		if not _shown("places", k):
			continue
		var asked: bool = only["places"].has(k)
		var own := k in ["home", "work", "shop"]
		var chosen: bool = pick.get("of", "") == "find" and pick["name"] == f["name"] and pick["at"] == f["at"]
		if not asked and not own and not chosen and zoom < (3.0 if k == "wonder" else 7.0):
			continue
		var c: Vector2 = to.call(f["at"].x, f["at"].z)
		if not v.grow(-10).has_point(c):
			continue
		var px := clampf(8.0 + 3.0 * log(zoom), 9.0, 17.0)
		# (one's own four walls lie under the sign of the town, as one knows where they are; unless one asks for them)
		var beside := not own or asked or chosen
		if beside:
			c = _beside(c, px * 0.5 + 3.0, towns)
		var b := Rect2(c - Vector2(px, px) * 0.5, Vector2(px, px)).grow(2.0)
		if not own and not chosen and taken.any(func(t): return t.intersects(b)):
			continue
		taken.append(b)
		if beside:
			_set_down.append(b.grow(2.0))
		var id := "find%d" % i
		_spot(c, PLACES[k][1], px, PLACES[k][2], chosen or warm(id) > 0.4)
		hot(id, b.grow(3.0), _choose.bind(f, "find"), "%s\n%s" % [f["name"], f["note"]])


func _folk(v: Rect2, to: Callable) -> void:
	var taken: Array[Rect2] = []
	for i in life.size():
		var f: Dictionary = life[i]
		var k: String = f["kind"]
		if not _shown("life", k) or f.has("culture") and not _shown("realms", f["culture"]):
			continue
		var asked: bool = only["life"].has(k)
		var chosen: bool = pick.get("of", "") == "life" and pick["kind"] == k and pick["id"] == f["id"]
		var from: float = {"party": 2.2, "cart": 8.0, "herd": 30.0, "machine": 14.0}.get(k, 0.0)
		if zoom < from and not asked and not chosen:
			continue
		var c: Vector2 = to.call(f["at"].x, f["at"].z)
		if not v.grow(-10).has_point(c):
			continue
		var id := "life%s%d" % [k, f["id"]]
		var on := chosen or warm(id) > 0.4
		var px := clampf(8.0 + 2.6 * log(zoom), 9.0, 16.0)
		if k == "party":
			# the way they have come, in little steps
			var l: PackedVector2Array = f["path"]
			if zoom > 4.0 or on:
				for j in range(maxi(l.size() - (26 if on else 7), 1), l.size()):
					var p: Vector2 = to.call(l[j].x, l[j].y)
					if v.grow(-4).has_point(p):
						draw_rect(Rect2(p - Vector2(1, 1), Vector2(2, 2)), Color(f["tone"], 0.8 if on else 0.45))
		var b := Rect2(c - Vector2(px, px) * 0.5, Vector2(px, px)).grow(2.0)
		if not on and k in ["party", "cart", "herd"] and taken.any(func(t): return t.intersects(b)):
			continue
		taken.append(b)
		UI.icon(self, c, "ringback", px + 7.0, Color(0, 0.05, 0.05, 0.8))
		if on:
			UI.icon(self, c, "ring1", px + 9.0, UI.AMBER)
		UI.icon(self, c, LIFE[k][1], px, f["tone"])
		if k in ["party", "with", "dear"] and (zoom > 5.0 or on or asked):
			var s: String = f["name"] + (" +%d" % f["more"] if f["more"] > 0 else "")
			UI.over(self, c + Vector2(px * 0.5 + 6.0, 4.5), s, 12, Color("d8fff2") if not on else UI.AMBER, "text")
		hot(id, b.grow(4.0), _choose.bind(f, "life"), f["note"])


# ------------------------------------------------------------- settlements

## Everywhere one knows of. The large ones come first; a sign that would lie on a larger one waits until one looks closer, and
## a name is only written where there is still room for it.
func _places(v: Rect2, to: Callable) -> void:
	var taken: Array[Rect2] = []
	for r in _panels():
		taken.append(r)
	taken.append(Rect2(v.end.x - 176, v.end.y - 230, 176, 230))
	taken.append(Rect2(v.get_center().x - 130, v.end.y - 44, 260, 44))
	taken.append_array(_set_down)
	_drawn.clear()
	var named := []
	var signs: Array[Rect2] = []
	var close := v.size.y * zoom / WORLD
	for p in places:
		var chosen: bool = pick.get("of", "") == "place" and pick["id"] == p["id"]
		if not chosen and not _nest(p) and not _place_shown(p):
			continue
		var asked: bool = only["towns"].has(p["sort"]) or not only["realms"].is_empty() or not only["marks"].is_empty()
		if not chosen and not asked and not p["mine"] and not _nest(p) and zoom < [6.0, 4.5, 2.6, 1.4, 0.0, 0.0][p["size"]] * (1.3 if p["gone"] else 1.0):
			continue
		var c: Vector2 = to.call(p["at"].x, p["at"].z)
		if not v.grow(-12).has_point(c):
			continue
		# close to one sees the houses, and the sign stands aside
		var a := clampf(1.0 - (zoom - 22.0) / 14.0, 0.0, 1.0) if p["ken"] >= 2 and not p["gone"] else 1.0
		var px := _span(p)
		var b := Rect2(c - Vector2(px, px) * 0.5, Vector2(px, px))
		var on := chosen
		if not chosen and signs.any(func(t): return t.grow(-px * 0.22).intersects(b)):
			continue
		signs.append(b)
		var id := "at%d" % p["id"]
		on = on or warm(id) > 0.4
		_drawn.append([p["at"], px if a > 0.02 else 0.0, Rect2()])
		if a > 0.02:
			if on:
				UI.icon(self, c, "ringback", px + 12.0, Color(UI.AMBER, 0.30 * a))
			_sign(p, c, px * (1.10 if on else 1.0), a)
			if p["ken"] == 3 and not p["gone"]:
				# been there: one can go again
				var d := c + Vector2(px * 0.36, -px * 0.36)
				draw_colored_polygon([d + Vector2(0, -4.6), d + Vector2(4.6, 0), d + Vector2(0, 4.6), d + Vector2(-4.6, 0)], Color(0, 0.04, 0.04, a))
				draw_colored_polygon([d + Vector2(0, -3.1), d + Vector2(3.1, 0), d + Vector2(0, 3.1), d + Vector2(-3.1, 0)], Color(Color("ffd34e"), a))
			if chosen:
				UI.icon(self, c, "target", px + 16.0 + 3.0 * sin(age * 4.0), UI.AMBER)
			taken.append(b)
			hot(id, b.grow(2.0), _choose.bind(p, "place"), "" if zoom > 4.0 and p["size"] > 1 else "%s\n%s of %s" % [p["name"], sentence(p["what"]), p["people_name"]])
		if p["size"] >= 4 or _nest(p) or zoom >= [16.0, 11.0, 6.5, 2.6, 0.0, 0.0][p["size"]] or on or p["mine"] or asked and zoom > 3.0:
			named.append([p, c, on, id, px, _drawn.back()])
	for n in named:
		_name(v, n, taken)


## The plate a name is written on.
func _name(v: Rect2, n: Array, taken: Array[Rect2]) -> void:
	var p: Dictionary = n[0]
	var c: Vector2 = n[1]
	var tone := Color("52e0cc")
	if p["hidden"]:
		tone = Color("b98cff")
	elif _nest(p):
		tone = Color("d58cff")
	elif p["what"] == "works":
		tone = Color("ff6464")
	elif p["gone"]:
		tone = Color("8fa8a2")
	if n[2]:
		tone = UI.AMBER
	elif p["ken"] == 1:
		tone = Color(tone, 0.72)
	var px: int = [10, 10, 11, 12, 13, 14][p["size"]]
	var s := String(p["name"]).to_upper()
	var w := UI.width(s, px, "head") + 12.0
	var h := px + 7.0
	var o: float = n[4] * 0.5 + 3.0
	var plate := Rect2()
	for d: Vector2 in [Vector2(o, -h * 0.5), Vector2(-w - o, -h * 0.5), Vector2(-w * 0.5, -h - o), Vector2(-w * 0.5, o), Vector2(o - 4, -h - 9), Vector2(-w - o + 4, -h - 9), Vector2(o - 4, 9), Vector2(-w - o + 4, 9)]:
		var b := Rect2(c + d, Vector2(w, h))
		if v.grow(-4).encloses(b) and not taken.any(func(t): return t.intersects(b)):
			plate = b
			break
	if plate.size.x < 1.0:
		return
	taken.append(plate.grow(2.0))
	n[5][2] = Rect2(plate.position - c, plate.size).grow(3.0)
	draw_rect(plate.grow(2.5), Color(0, 0.05, 0.05, 0.85))
	UI.frame(self, plate.grow(2.5), Color(tone, 0.75), 1.0)
	draw_rect(plate, Color(tone, 0.92 if p["size"] > 2 or n[2] else 0.72))
	draw_string(UI.font("head"), Vector2(plate.position.x + 6, plate.position.y + px + 2), s, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color("00201c"))
	hot(n[3], plate, _choose.bind(p, "place"))


# ------------------------------------------------------------- oneself, and one's pins

func _marks(v: Rect2, to: Callable) -> void:
	for p in pins:
		var c: Vector2 = to.call(p["at"].x, p["at"].y)
		if v.grow(-10).has_point(c):
			var id := "pin%d" % p["id"]
			UI.icon(self, c + Vector2(0, -9), "pin", 23.0, Color(0, 0.04, 0.04, 0.9))
			UI.icon(self, c + Vector2(0, -9), "pin", 18.0, UI.AMBER if warm(id) < 0.4 else UI.ICE)
			hot(id, Rect2(c - Vector2(9, 20), Vector2(18, 22)), _unpin.bind(p["at"]), "%s: press to take it out" % p["name"], _unpin.bind(p["at"]))
	if not going.is_empty():
		return
	var me := _me()
	var c: Vector2 = to.call(me.x, me.z)
	if v.grow(-10).has_point(c):
		_arrow(c, game.player.yaw, 1.0)
		if v.grow(-34).has_point(c):
			var ping := fmod(age * 0.7, 1.0)
			draw_arc(c, 8.0 + ping * 24.0, 0, TAU, 32, Color(UI.ROSE, 0.7 * (1.0 - ping)), 1.6, true)
		if zoom > 2.0:
			UI.over(self, c + Vector2(0, 30), "you are here", 12, UI.ROSE, "label", 1)
	else:
		# which way one is, if one has pushed oneself off the glass
		var d := (c - v.get_center())
		var g := v.grow(-26)
		var k := minf(g.size.x * 0.5 / maxf(absf(d.x), 0.01), g.size.y * 0.5 / maxf(absf(d.y), 0.01))
		var e := v.get_center() + d * k
		UI.icon(self, e, "ringback", 24.0, Color(0, 0.05, 0.05, 0.85))
		_arrow(e, atan2(-d.x, -d.y), 0.7)
		hot("lost", Rect2(e - Vector2(13, 13), Vector2(26, 26)), _home, "You are this way")


func _arrow(c: Vector2, yaw: float, k: float) -> void:
	var d := Vector2(-sin(yaw), -cos(yaw)) * k
	var n := Vector2(-d.y, d.x)
	draw_colored_polygon([c + d * 17, c - d * 11 + n * 11, c - d * 5, c - d * 11 - n * 11], Color("200410"))
	draw_colored_polygon([c + d * 13, c - d * 7.5 + n * 7.5, c - d * 3, c - d * 7.5 - n * 7.5], UI.ROSE)


func _at(p: Vector2) -> Vector2:
	return (mid + (p - _v.get_center()) / (_v.size.y * zoom)) * WORLD


func _pin_here() -> void:
	if going.is_empty():
		_pin(_at(mouse))


func _unpin(at: Vector2) -> void:
	world.map_pin(at, 5.0)
	game.sound("pop", 0.5)
	_look()


func _pin(at: Vector2) -> void:
	var on: bool = world.map_pin(at, 16.0 * WORLD / (_v.size.y * zoom))
	game.sound("tick" if on else "pop", 0.5)
	_look()


# ------------------------------------------------------------- the left: addresses and the key

static var _left_h := 200.0
static var _told_h := 0.0


func _head(id: String, r: Rect2, title: String, icon: String) -> bool:
	var open: bool = not shut.get(id, false)
	draw_rect(r, Color("52e0cc") if warm(id) < 0.4 else Color("8ff2e4"))
	UI.icon(self, r.position + Vector2(17, r.size.y * 0.5), icon, 16.0, Color("00201c"))
	draw_string(UI.font("head"), r.position + Vector2(34, 17), title, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color("00201c"))
	UI.icon(self, Vector2(r.end.x - 15, r.get_center().y), "up" if open else "down", 11.0, Color("00201c"))
	hot(id, r, func(): shut[id] = open, "Fold it up" if open else "Unfold it")
	return open


func _left(v: Rect2) -> void:
	var x := v.position.x + 8.0
	var y := v.position.y + 8.0
	var top := y
	var room := v.size.y - 16.0
	# the key first says how much room it wants; the addresses have the rest
	var key_h := 25.0 + (0.0 if shut.get("key", false) else _key_h())
	# ---- addresses
	var n := books.size()
	var fit := clampi(int((room - key_h - 25.0 - 14.0) / 23.0), 2, 8)
	var h := 0.0
	if not shut.get("books", false):
		h = minf(n, fit) * 23.0 + 8.0 if n > 0 else 62.0
	var r := Rect2(x, y, SIDE, 25.0 + h)
	_glass(r, "booksheet")
	if _head("books", Rect2(x, y, SIDE, 25), "BOOKMARKS", "ribbon"):
		if n == 0:
			UI.icon(self, Vector2(x + 20, y + 50), "ribbon", 18.0, UI.DIM)
			para(Vector2(x + 38, y + 28), "No addresses yet. Choose a place on the map and press Bookmark under its name.", SIDE - 46.0, 13, UI.TEXT)
		else:
			rows("books", Rect2(x + 4, y + 29, SIDE - 8, minf(n, fit) * 23.0), n, 23.0, func(i: int, b: Rect2): _address(i, b))
	y = r.end.y + 7.0
	# ---- the key
	r = Rect2(x, y, SIDE, minf(key_h, v.end.y - 8.0 - y))
	_glass(r, "keysheet")
	if _head("key", Rect2(x, y, SIDE, 25), "MAP KEY", "map"):
		_key(Rect2(x, y + 25, SIDE, r.size.y - 25))
	_left_h = r.end.y - top + 10.0


func _glass(r: Rect2, id: String) -> void:
	draw_rect(r.grow(3.0), Color(0, 0.05, 0.05, 0.90))
	UI.frame(self, r.grow(3.0), Color("52e0cc", 0.8), 1.0)
	hot(id, r.grow(3.0), Callable())


func _address(i: int, b: Rect2) -> void:
	var a: Dictionary = books[i]
	var id := "book%d" % i
	var on := warm(id) > 0.3
	if on:
		draw_rect(b, UI.CARD)
	var p := _by_id(a["place"])
	if not p.is_empty():
		_sign(p, Vector2(b.position.x + 13, b.get_center().y), 19.0)
	else:
		UI.icon(self, Vector2(b.position.x + 13, b.get_center().y), "pin", 14.0, UI.AMBER)
	var far := Vector2(a["at"]).distance_to(Vector2(_me().x, _me().z)) / 1000.0
	UI.text(self, Vector2(b.position.x + 27, b.get_center().y + 5), a["name"], 14, UI.GLOW if on else UI.TEXT, "text", 0, b.size.x - 92)
	UI.text(self, Vector2(b.end.x - 24, b.get_center().y + 5), "%.1f km" % far, 12, UI.DIM, "label", 2)
	hot(id, b, _open_at.bind(a), "Go there on the map")
	var k := Rect2(b.end.x - 19, b.position.y + 3, 16, 17)
	UI.icon(self, k.get_center(), "cross", 10.0, UI.RED if warm(id + "x") > 0.3 else UI.DIM)
	hot(id + "x", k, func(): world.map_book(a["place"], a["at"], a["name"]); _look(), "Strike it out")


# ------------------------------------------------------------- below the street

## A scrap works goes down as far as a church goes up, and one has been on some of its floors. Those are on the map: the drawing is the one that hangs in its own counting-house
## (`works_house.gd`), without anybody on it. (Nobody on a map can be seen to move.)
const Below := preload("res://scripts/ui/works_house.gd")
var _below: Control
var _below_h := 0.0
var _below_at := Rect2()
var _mill := {}


func _below_it(v: Rect2) -> void:
	_mill = world.works_known(int(pick["id"]) if pick.get("of", "") == "place" else -1)
	_below_h = 0.0
	if _mill.is_empty():
		if _below:
			_below.visible = false
		return
	if not shut.has("works"):
		shut["works"] = not _mill.has("here")
	var w := 296.0
	var x := v.end.x - w - 8.0 - (312.0 if not pick.is_empty() else 0.0)
	var h := 25.0 if shut["works"] else minf(v.size.y - 250.0, 500.0)
	var r := Rect2(x, v.position.y + 8.0, w, h)
	_below_h = h
	_below_at = r.grow(6.0)
	_glass(r, "millsheet")
	var open := _head("works", Rect2(r.position, Vector2(w, 25)), UI.fit(String(_mill["name"]).to_upper(), 13, "head", w - 66.0), "gear")
	if _below == null:
		_below = Below.new()
		_below.live = false
		add_child(_below)
	_below.visible = open
	if not open:
		return
	var g := Rect2(x + 4.0, r.position.y + 29.0, w - 8.0, h - 52.0)
	var known := {}
	for f in _mill["floors"]:
		known[int(f)] = true
	if known != _below.known:
		_below.known = known
		_below.plan = {}
	_below.arrange(world, int(_mill["house"]), g)
	for f: Dictionary in _below.plan["floors"]:
		if known.has(int(f["floor"])):
			var p: Vector2 = g.position + _below.put(Vector3(1.0, float(f["floor"]), 36.0))
			var on: bool = int(_mill.get("floor", 99)) == int(f["floor"])
			UI.text(self, Vector2(g.position.x + 4.0, p.y - 2.0), sentence(f["name"]), 12, UI.GLOW if on else UI.DIM, "label")
	if _mill.has("here"):
		var p: Vector2 = g.position + _below.put(_mill["here"])
		var to: Vector2 = g.position + _below.put(_mill["here"] + _mill["way"] * 3.0)
		draw_circle(p, 5.0 + 2.0 * sin(age * 4.0), Color(UI.AMBER, 0.25), true, -1.0, true)
		draw_circle(p, 3.2, UI.AMBER, true, -1.0, true)
		draw_line(p, p + (to - p).limit_length(13.0), UI.AMBER, 1.6, true)
	var n: int = known.size()
	UI.text(self, Vector2(x + 8.0, r.end.y - 7.0), "One has been on %s of its floors" % ("one" if n == 1 else str(n)) if n < _below.plan["floors"].size() else "One has been on all of its floors", 12, UI.DIM, "text", 0, w - 16.0)


func _open_at(a: Dictionary) -> void:
	_go(a["at"])
	want = maxf(want, 5.0)
	hold_at = Vector2.ZERO
	var p := _by_id(a["place"])
	if not p.is_empty():
		_choose(p, "place")
		return
	for f in finds:
		if f["name"] == a["name"] and Vector2(f["at"].x, f["at"].z).distance_to(a["at"]) < 24.0:
			_choose(f, "find")


func _by_id(id: int) -> Dictionary:
	for p in places:
		if p["id"] == id:
			return p
	return {}


## What the page of the key that is open has to say: [kind, word, pictogram, colour, how many].
func _entries() -> Array:
	var v := []
	match PAGES[page][0]:
		"towns":
			var n := {}
			for p in places:
				n[p["sort"]] = n.get(p["sort"], 0) + 1
			for i in sorts.size():
				v.append([i, sentence(sorts[i]), "", UI.GLOW, n.get(i, 0)])
		"places":
			for k in PLACES:
				v.append([k, PLACES[k][0], PLACES[k][1], PLACES[k][2], finds.reduce(func(a, f): return a + int(f["kind"] == k), 0)])
		"routes":
			for k in ROUTES:
				var n: int = {"trade": lines.get("trade", PackedVector2Array()).size() / 2, "trail": lines.get("trail", PackedVector2Array()).size()}.get(k, lines.get(k, 0))
				v.append([k, ROUTES[k][0], ROUTES[k][1], ROUTES[k][2], n])
		"life":
			for k in LIFE:
				v.append([k, LIFE[k][0], LIFE[k][1], LIFE[k][2], life.reduce(func(a, f): return a + int(f["kind"] == k), 0)])
		"realms":
			for i in realms.size():
				v.append([i, realms[i]["name"].trim_prefix("the ").capitalize(), "crest%d" % i, realms[i]["tone"], places.reduce(func(a, p): return a + int(p["culture"] == i), 0)])
	return v


const HELP := {
	"towns": "Only the settlements you have been to, seen or been told of are on your map. The ring says how large one is, and its colour whose it is (Realms).",
	"places": "What you have stood in front of, and what others have told you is there. Ask explorers what they have seen. You know the reclamation areas of every town you have heard of.",
	"routes": "Paths are worn by those who walk them. Where enough have gone, somebody lays a road.",
	"life": "Who is abroad, from the places you know of. Point at anybody to hear where they are going.",
	"realms": "Each people has a colour and a sign. Choose some to see only what is theirs.",
}


func _key_h() -> float:
	var p: String = PAGES[page][0]
	var n := ceili(_entries().size() / 2.0) * 23.0
	var h := 46.0 + 8.0 + n
	if p == "towns":
		h += 24.0 + MARKS.size() * 22.0 + 22.0
	return h + (UI.flow(HELP[p], 12, SIDE - 20.0).size() + 2) * 14.5 + 16.0


func _key(r: Rect2) -> void:
	# the tabs
	var each := r.size.x / PAGES.size()
	for i in PAGES.size():
		var b := Rect2(r.position.x + i * each, r.position.y, each, 44)
		var id := "page%d" % i
		var on := i == page
		draw_rect(b, UI.CARD if on else Color(0, 0.03, 0.03, 0.6))
		if on:
			UI.hair(self, Rect2(b.position, Vector2(b.size.x, 2)), UI.GLOW)
		UI.hair(self, Rect2(b.end.x - 1, b.position.y + 4, 1, 36), Color(UI.EDGE, 0.5))
		var tone := UI.GLOW if on else (UI.ICE if warm(id) > 0.4 else UI.DIM)
		UI.icon(self, b.position + Vector2(each * 0.5, 16), PAGES[i][2], 18.0, tone)
		UI.text(self, b.position + Vector2(each * 0.5, 38), PAGES[i][1].to_upper(), 11, tone, "label", 1)
		if not only[PAGES[i][0]].is_empty() or i == 0 and not only["marks"].is_empty():
			UI.icon(self, b.position + Vector2(each - 8, 9), "party", 8.0, UI.AMBER)
		hot(id, b, func(): page = i)
	var p: String = PAGES[page][0]
	var y := r.position.y + 50.0
	var v := _entries()
	var half := (r.size.x - 10.0) * 0.5
	for i in v.size():
		_entry(p, v[i], Rect2(r.position.x + 5.0 + (i % 2) * half, y + (i / 2) * 23.0, half, 22.0))
	y += ceili(v.size() / 2.0) * 23.0 + 5.0
	if p == "towns":
		UI.text(self, Vector2(r.position.x + 10, y + 13), "MARKS ON A SETTLEMENT", 11, UI.GLOW, "head")
		UI.hair(self, Rect2(r.position.x + 8, y + 18, r.size.x - 16, 1), UI.EDGE)
		y += 21.0
		for m in MARKS:
			var n: int = places.reduce(func(a, q): return a + int(q["ken"] == 3 if m[0] == "been" else q[m[0]]), 0)
			_entry("marks", [m[0], m[1], m[2], m[3], n], Rect2(r.position.x + 5.0, y, r.size.x - 10.0, 21.0))
			y += 22.0
		var chosen := Rect2(r.position.x + 5.0, y, r.size.x - 10.0, 21.0)
		UI.icon(self, Vector2(chosen.position.x + 13, chosen.get_center().y), "target", 16.0, UI.AMBER)
		UI.text(self, Vector2(chosen.position.x + 27, chosen.get_center().y + 5), "Chosen to travel to", 13, UI.TEXT if pick.get("of", "") == "place" else UI.DIM)
		y += 24.0
	for l in UI.flow(HELP[p], 12, r.size.x - 20.0) + PackedStringArray(["Click to show only that kind (more clicks add", "more), double-click: that kind alone."]):
		UI.text(self, Vector2(r.position.x + 10, y + 11), l, 12, UI.DIM)
		y += 14.5


func _entry(p: String, e: Array, b: Rect2) -> void:
	var id := "key:%s:%s" % [p, e[0]]
	var on: bool = only[p].has(e[0])
	var hover := warm(id) > 0.3
	var there: bool = e[4] > 0
	var a := 1.0 if there or on else 0.42
	if on or hover:
		draw_rect(b, UI.CARD_HIGH if on else UI.CARD)
	if on:
		UI.hair(self, Rect2(b.position, Vector2(2, b.size.y)), UI.AMBER)
	var c := Vector2(b.position.x + 13, b.get_center().y)
	if p == "towns":
		# (the works and the nest are the last of them, and nobody's)
		var z: int = [5, 4, 3, 2, 1, 2, 2, 2, 2, 2, 2, 0, 2, 3, 3][e[0]]
		_sign({"sort": e[0], "size": z, "culture": 9 if e[0] >= 13 else 7, "ken": 2, "gone": e[0] == 12}, c, 21.0, a)
	else:
		UI.icon(self, c, e[2], 16.0, Color(e[3], a))
	var box := Rect2(b.end.x - 27, b.position.y + 3, 23, b.size.y - 6)
	var fs := 13
	while UI.width(e[1], fs) > b.size.x - 57 and fs > 10:
		fs -= 1
	UI.text(self, Vector2(b.position.x + 27, b.get_center().y + 5), e[1], fs, Color(UI.GLOW if on or hover else UI.TEXT, a), "text", 0, b.size.x - 57)
	draw_rect(box, Color(0, 0.03, 0.03, 0.8))
	UI.frame(self, box, Color(UI.EDGE, a), 1.0)
	UI.text(self, Vector2(box.get_center().x, box.get_center().y + 4), str(e[4]) if e[4] < 10000 else "%dk" % (e[4] / 1000), 11, Color(UI.GLOW, a), "label", 1)
	hot(id, b, _ask.bind(p, e[0]))


# ------------------------------------------------------------- the lower edge

## How long is that? Right at any distance.
func _scale(v: Rect2) -> void:
	var metre := v.size.y * zoom / WORLD
	var each := 8000.0
	for s in [5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0]:
		if s * metre > 62.0:
			each = s
			break
	var px := each * metre
	var b := Rect2(v.get_center().x - px, v.end.y - 24.0, px * 2.0, 5.0)
	draw_rect(b.grow_individual(22, 20, 34, 9), Color(0, 0.05, 0.05, 0.80))
	draw_polyline([b.position + Vector2(0, -2), b.position + Vector2(0, 5), b.end, Vector2(b.end.x, b.position.y - 2)], UI.GLOW, 1.4)
	UI.hair(self, Rect2(b.get_center().x - 0.7, b.position.y - 2, 1.4, 7), UI.GLOW)
	for i in 3:
		var m := each * i
		UI.text(self, Vector2(b.position.x + px * i, b.position.y - 6), "0" if i == 0 else ("%d m" % int(m) if m < 1000.0 else ("%.1f km" % (m / 1000.0)).replace(".0 ", " ")), 12, UI.GLOW, "label", 1)


func _keys(v: Rect2) -> void:
	var x := v.end.x - 25.0
	var y := v.end.y - 206.0
	for k: Array in [["in", "zoomin", _zoom.bind(1.6), "Closer (+)"], ["out", "zoomout", _zoom.bind(1.0 / 1.6), "Further off (-)"], ["centre", "target", _home, "Where you are (C)"], ["all", "globe", _everything, "The whole world (X)"]]:
		knob(k[0], Vector2(x, y), 17.0, k[1], k[2], false, k[3])
		y += 39.0
	var on: bool = Prefs.v["minimap"]
	button("mini", Rect2(v.end.x - 142, v.end.y - 40, 134, 32), "MINIMAP", func(): Prefs.v["minimap"] = not on; Prefs.save(); Prefs.changed.emit(), {"icon": "check" if on else "radar", "on": on, "size": 14, "tip": "The small map in the corner, while one walks (%s)" % Prefs.hint("minimap")})


## What is going on in the world, and what one can do with one's hands.
func _foot(r: Rect2) -> void:
	var y := r.get_center().y + 5.0
	var x := r.position.x + 4.0
	var out := _life_of("party")
	var towns: int = places.reduce(func(a, p): return a + int(p["what"] != "works" and not _nest(p) and not p["gone"]), 0)
	var been: int = places.reduce(func(a, p): return a + int(p["ken"] == 3), 0)
	var works: int = places.reduce(func(a, p): return a + int(p["what"] == "works"), 0)
	var nests: int = places.reduce(func(a, p): return a + int(_nest(p)), 0)
	var w: String = lines.get("sky", "")
	for s: Array in [["party", "%d parties of explorers away from home" % out], ["at_village", "%d places on your map, %d visited" % [towns, been]], ["at_works", "%d works of the Husbandry known" % works if works != 1 else "one works of the Husbandry known"], ["at_nest", "" if nests == 0 else ("one alien nest" if nests == 1 else "%d alien nests" % nests)], ["cloud", w]]:
		if s[1] == "":
			continue
		UI.icon(self, Vector2(x + 7, y - 5), s[0], 13.0, UI.GLOW)
		UI.text(self, Vector2(x + 19, y), s[1], 13, UI.TEXT)
		x += 19.0 + UI.width(s[1], 13) + 18.0
	var t := "Drag to pan · wheel to zoom · double-click to centre on you · right-click: set a marker · click a town you have visited to travel there"
	if x + UI.width(t, 12) > r.end.x:
		t = "Drag · wheel · double-click: you · right-click: marker · click a town to travel"
	if x + UI.width(t, 12) < r.end.x:
		UI.text(self, Vector2(r.end.x - 4, y), t, 12, UI.DIM, "text", 2)


# ------------------------------------------------------------- what has been pointed at

func _choose(p: Dictionary, of: String) -> void:
	if p.is_empty():
		return
	pick = p
	pick["of"] = of
	story = {}
	quote = {}
	if of == "place":
		quote = world.travel_quote(p["id"])
		if p["ken"] >= 1:
			story = world.place_story(p["id"])
		roll_to("story", 0)


func _bookmark() -> void:
	var on: bool = world.map_book(pick["id"] if pick["of"] == "place" else -1, Vector2(pick["at"].x, pick["at"].z), pick["name"])
	game.sound("open" if on else "close", 0.5)
	_look()


func _booked() -> bool:
	return books.any(func(b): return b["place"] == pick["id"] if pick["of"] == "place" else b["place"] < 0 and Vector2(b["at"]).distance_to(Vector2(pick["at"].x, pick["at"].z)) < 24.0)


func _told(v: Rect2) -> void:
	var w := 296.0
	var at := Vector2(v.end.x - w - 8.0, v.position.y + 8.0)
	var h := minf(v.size.y - 240.0, 560.0) if pick["of"] == "place" else 168.0
	if pick["of"] != "place":
		# (as long as what is written on it)
		h += clampi(UI.flow(pick["note"], 14, w - 18.0).size() - 2, 0, 3) * 21.0
	var r := Rect2(at, Vector2(w, h))
	_glass(r, "toldsheet")
	_told_h = h
	var town: bool = pick["of"] == "place"
	var c := Rect2(at, Vector2(w, 82.0))
	draw_rect(c, UI.CARD_LOW)
	var x := at.x + 74.0
	var far := Vector2(pick["at"].x, pick["at"].z).distance_to(Vector2(_me().x, _me().z)) / 1000.0
	if town:
		_sign(pick, at + Vector2(38, 41), 46.0)
		UI.lit(self, Vector2(x, at.y + 27), pick["name"], 19, UI.GLOW, "label", 0, w - 100)
		UI.text(self, Vector2(x, at.y + 46), "%s of %s" % [sentence(pick["what"]), pick["people_name"]], 14, UI.TEXT, "text", 0, w - 80)
		var folk := "Nobody lives here" if pick["gone"] or pick["folk"] == 0 else "%d people" % pick["folk"]
		UI.text(self, Vector2(x, at.y + 63), "%s, %.1f km away" % [folk, far], 13, UI.AMBER, "text", 0, w - 80)
		UI.icon(self, Vector2(r.end.x - 18, at.y + 66), "crest%d" % clampi(pick["culture"], 0, 9), 22.0, pick["tone"])
		UI.text(self, Vector2(x, at.y + 78), ["", "You have only been told of it", "You have seen it from a way off", "You have been there"][pick["ken"]], 12, UI.DIM)
	else:
		var d: Array = PLACES.get(pick["kind"], LIFE.get(pick["kind"], ["", "pin", UI.GLOW]))
		UI.beacon(self, at + Vector2(38, 41), d[1], 38.0, pick.get("tone", d[2]), 0.5)
		var v2 := UI.flow(pick["name"], 17, w - 104.0, "label")
		for i in mini(v2.size(), 2):
			UI.lit(self, Vector2(x, at.y + 25 + i * 20), v2[i], 17, UI.GLOW, "label")
		UI.text(self, Vector2(x, at.y + 72), "%s, %.1f km away" % [d[0], far], 13, UI.AMBER, "text", 0, w - 80)
	shut_key("unpick", Rect2(r.position + Vector2(8, -2), Vector2(w - 1, 40)), func(): pick = {}, "Put it away")
	var y := c.end.y + 7.0
	var half := (w - 21.0) * 0.5
	var on := _booked()
	button("bookmark", Rect2(at.x + 7, y, half, 30), "BOOKMARKED" if on else "BOOKMARK", _bookmark, {"icon": "ribbon", "size": 13, "on": on, "tip": "Strike it out of the book" if on else "Write it into the book, on the left"})
	button("pinit", Rect2(at.x + 14 + half, y, half, 30), "MARKER", func(): _pin(Vector2(pick["at"].x, pick["at"].z)), {"icon": "pin", "size": 13, "tone": "metal", "tip": "Put a pin in, or take it out. It shows on the compass."})
	y += 37.0
	if not town:
		para(Vector2(at.x + 9, y), pick["note"], w - 18.0, 14, UI.TEXT, 5)
		return
	y = _way(at.x + 7, y, w - 14.0)
	_story(Rect2(at.x + 9, y, w - 18, r.end.y - y - 8))


## Going there: how far, how long, how, and why not.
func _way(x: float, y: float, w: float) -> float:
	if quote.is_empty():
		return y
	var why: String = quote["why"]
	var ok := why == ""
	var hours := func(h: float) -> String: return "%d min" % int(h * 60.0) if h < 1.0 else ("%.0f h" % h if h < 48.0 else "%.1f days" % (h / 24.0))
	UI.hair(self, Rect2(x, y, w, 1), UI.EDGE)
	UI.text(self, Vector2(x + 2, y + 17), "%.1f km by road" % (quote["far"] / 1000.0) if quote["line"].size() > 2 else "%.1f km across country" % (quote["far"] / 1000.0), 13, UI.DIM)
	y += 23.0
	button("walk", Rect2(x, y, w, 36), ("TRAVEL THERE, RIDING: " if quote["wheels"] else "TRAVEL THERE ON FOOT: ") + hours.call(quote["foot"]).to_upper(), _set_off.bind(false), {"icon": "boots", "size": 14, "off": not ok, "tip": why if not ok else "The world goes on in the meantime. Whoever is with you comes too."})
	y += 40.0
	var no: String = quote["no_coach"]
	var coach: bool = ok and quote["coach"] > 0.0 and no == ""
	button("ride", Rect2(x, y, w, 32), "BY COACH: %s, %d COINS" % [hours.call(quote["coach"]).to_upper(), int(quote["fare"])] if quote["coach"] > 0.0 else "BY COACH", _set_off.bind(true), {"icon": "cart", "size": 13, "tone": "amber", "off": not coach, "tip": why if not ok else (no if no != "" else "Paid when one gets in.")})
	y += 37.0
	if not ok:
		y += para(Vector2(x + 2, y - 4), why, w - 4.0, 14, UI.ROSE, 3) + 4.0
	return y + 3.0


var _telling := []  # what is told of the place that is picked, line by line, and for how wide a column it was cut
var _told_of := ""


## Everything that is told of a place, cut into lines: how it began, whom it owes, who came of it, and what is only said.
func _story(s: Rect2) -> void:
	var wide := s.size.x - 16.0
	var key := "%s %d %d" % [pick["name"], int(wide), story.hash()]
	if key != _told_of:
		_told_of = key
		_telling = [["dim", "Founded in the year %s" % pick["founded"]]]
		for part in [["What became of it", "secret", "rose"], ["Lately", "news", "text"], ["How it began", "began", "text"], ["Its neighbours", "bonds", "text"], ["Whom they speak of", "souls", "text"], ["They say", "said", "amber"], ["The people", "folk", "text"], ["What is remembered", "past", "dim"]]:
			var v: PackedStringArray = story.get(part[1], PackedStringArray())
			# (what is new in a place one has only been told of has not reached one)
			if v.is_empty() or part[1] == "news" and pick["ken"] < 2:
				continue
			_telling.append(["gap", ""])
			_telling.append(["head", part[0]])
			for e in v:
				var first := true
				for l in UI.flow(e, 14, wide - 12.0):
					_telling.append([part[2] + ("*" if first else ""), l])
					first = false
		if _telling.size() == 1:
			_telling.append(["dim", "Nobody has written anything down about it."])
	rows("story", s, _telling.size(), 18.0, _story_row)


func _story_row(i: int, b: Rect2) -> void:
	var l: Array = _telling[i]
	var kind: String = l[0]
	if kind == "head":
		UI.heading(self, b.position + Vector2(0, -1), l[1], b.size.x - 4.0)
		return
	var tone: Color = {"rose": UI.ROSE, "amber": UI.AMBER, "dim": UI.DIM}.get(kind.trim_suffix("*"), UI.TEXT)
	if kind.ends_with("*"):
		draw_rect(Rect2(b.position.x, b.position.y + 7, 3, 3), tone)
	UI.text(self, b.position + Vector2(0 if i == 0 else 10, 13), l[1], 14, tone)


# ------------------------------------------------------------- the road

func _set_off(coach: bool) -> void:
	var e: String = world.travel(pick["id"], coach)
	if e != "":
		game.hud.toast(e, "warn")
		game.sound("click", 0.6)
		quote = world.travel_quote(pick["id"])
		return
	going = {"name": pick["name"], "done": 0.0, "line": quote["line"], "where": quote["line"][0], "time": "", "notes": PackedStringArray(), "coach": coach, "left": 0.0, "hours": 1.0, "with": 0}
	_arrive = -1.0
	game.sound("door_shut" if coach else "soil_step", 0.7)
	world.life(true)


func _travel_on(dt: float) -> void:
	if _arrive >= 0.0:
		_arrive += dt
		if _arrive < 90.0 and (_arrive < 0.8 or not world.player_ready()):
			world.budget_ms = 30.0
			return
		world.budget_ms = 3.0
		var at: Vector3 = world.settle(going["at"])
		var d: Dictionary = world.travel_end(at)
		var notes: PackedStringArray = d.get("notes", PackedStringArray())
		going = {}
		game.hud.toast("%s. %s" % [d.get("name", ""), sentence(", then ".join(notes)) + "." if not notes.is_empty() else "It is %s." % game.hud.me.get("time", "")], "news", "atlas")
		game.sound("door_open", 0.6)
		close()
		# (so many hours, and nothing of them would be left if anything went wrong now)
		game.keep()
		return
	var t: Dictionary = world.travelling()
	if not t.get("on", false):
		if not t.is_empty():
			going = {}
		return
	for k in t:
		going[k] = t[k]
	# the map goes along
	mid = mid.lerp(Vector2(t["where"]) / WORLD, 1.0 - exp(-dt * 5.0))
	if t.has("at"):
		# there. The ground has still to come.
		_arrive = 0.0
		world.player_at(t["at"])


## The strip that is shown instead of everything else while one is on the way.
func _road(v: Rect2) -> void:
	var to := func(x: float, z: float) -> Vector2: return v.get_center() + (Vector2(x, z) / WORLD - mid) * v.size.y * zoom
	_line(v.grow(-3), to, going["line"], UI.AMBER, 1.0)
	var c: Vector2 = to.call(going["where"].x, going["where"].y)
	if v.grow(-12).has_point(c):
		UI.icon(self, c, "ringback", 34.0, Color(0, 0.05, 0.05, 0.9))
		UI.icon(self, c, "ring2", 34.0, UI.AMBER)
		UI.icon(self, c, "cart" if going["coach"] else "boots", 19.0, UI.GLOW)
	var r := Rect2(v.get_center().x - 300, v.position.y + 14, 600, 92)
	_glass(r, "roadsheet")
	UI.lit(self, Vector2(r.position.x + 16, r.position.y + 26), "On the road to %s" % going["name"], 19, UI.GLOW, "label", 0, 380)
	UI.text(self, Vector2(r.end.x - 16, r.position.y + 26), going["time"], 15, UI.AMBER, "label", 2)
	UI.bar(self, Rect2(r.position + Vector2(16, 38), Vector2(r.size.x - 32, 16)), 1.0 if _arrive >= 0.0 else float(going["done"]), "green")
	var n: PackedStringArray = going["notes"]
	var s: String = "There it is." if _arrive >= 0.0 else (sentence(n[n.size() - 1]) + "." if not n.is_empty() else ("The horses know the way." if going["coach"] else "One foot, and then the other."))
	if going["with"] > 0:
		s += " %d with you." % going["with"]
	UI.text(self, Vector2(r.position.x + 16, r.position.y + 76), s, 14, UI.TEXT, "text", 0, 330)
	if _arrive < 0.0:
		UI.text(self, Vector2(r.end.x - 138, r.position.y + 76), "%.0f hours to go" % ceilf(going["left"]), 14, UI.DIM, "text", 2)
		button("turn", Rect2(r.end.x - 126, r.position.y + 60, 114, 25), "TURN BACK", _turn_back, {"tone": "metal", "size": 12, "tip": "You stand where you set out from, some hours later"})
	if _arrive >= 0.0:
		draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.015, 0.02, clampf(_arrive * 1.6, 0.0, 1.0)))


func _turn_back() -> void:
	if _arrive < 0.0 and world.travel_off():
		going = {}
		game.sound("soil_step", 0.6)
		game.hud.toast("You think better of it, and turn round.", "word", "atlas")
		_home()


func close() -> void:
	if going.is_empty():
		super()
