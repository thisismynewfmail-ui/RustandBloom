extends "res://scripts/ui/works_page.gd"
## The master desk of a great works, in the cabin over the middle of its hall. Paper on the left, on which everything is typed that is done from here; the great tube in the middle, with the whole house on it and everybody who is in it as a point;
## on the right whatever one has picked out, and what can be done with it; and under the tube the wheel of the beat, and the red one.
##
## A station can be looked at, held, set going with whichever of its levers one likes, and stopped with its row or its storey; a row, a road, a wheel, a ring, a way or a main by itself; everybody can be taken by their point and put somewhere
## else. Through whoever runs a station one can look at it (`works_eye.gd`): then the page folds away on the left, and what one has asked for one sees.
##
## Nothing is decided here (`life/mill/control.rs`). What is asked for over and over never waits for the world: what was there before is good enough.

const Eye := preload("res://scripts/ui/works_eye.gd")
const Tube := preload("res://scripts/ui/works_tube.gd")
const RIGHT := 516.0
const LEFT := 328.0
const FACE := Vector2(190, 190)
const LINE_ := 24.0
const WORDS := ["", "It is at work", "It is held", "It has stuck", "There is no current in it"]
const TABS := [["Stations", "cog"], ["Everybody", "droid"], ["All at once", "press"]]
const HOWS := ["As fast as it goes", "Quickly", "As it comes", "Slowly", "Taking one's time"]
const LOADS := ["A little at a time", "Not much", "As it comes", "A good deal", "As much as goes in"]
const SURE_ := 4.0  # so long the lid stays up over the red one

var plan := {}
var b := {}  # everything that moves, as it was said last
var tube := Tube.new()
var eye := Eye.new()
var st := -1  # the station that has been picked out, by its place in the plan
var tok := 0  # or somebody, by their docket
var whom := {}  # and what there is to be said of them
var desk := {}  # and of the station
var option := ""
var slow := 0.5
var much := 0.5
var tab := 0
var gang := ""  # or something that goes all at once: `row1`, `great`, `river`, or the name of a way
var away := false  # does one look out of somebody else's eyes?
var _order := []  # the stations, whatever is the matter first
var _people := []
var _people_t := 0.0
var _ask_t := 0.0
var _typed := 0
var _paper := []  # [hour, whose hand, words, sort]
var _coming := []
var _n := 0.0
var _tick := 0.0
var _beat := 0.5  # where the wheel is, and where somebody turns it to
var _to := -1.0
var _lid := 0.0
var _lid_t := 0.0
var _shut := 0.0  # the lids of the tube
var _then := Callable()
var _grabbed := 0
var _was_down := false
var _hover := -1
var _under := 0
var _seen_at := Vector2.INF
var _knives := {}
var _along := 0.0
var _said_him := ["", 0.0]


func begin(o: Dictionary) -> void:
	lot = o.get("lot", Vector2i.ZERO)
	plan = world.works_drawing(lot)
	house = int(plan.get("house", 0))
	_glass_for(FACE)
	_close = true
	# (it lies behind the page, which leaves it a window: so what the page says about it stands before it)
	tube.show_behind_parent = true
	add_child(tube)
	eye.begin(game)
	world.works_sits(lot, true)
	_ask()
	# (what has been typed before one came is there already)
	for l: Dictionary in _coming:
		_paper.append([l["hour"], l["who"], l["words"], l["sort"]])
	_coming.clear()
	_beat = float(b.get("wheel", 0.5))
	if o.has("st"):
		_picks(_place_of(String(o["st"])))
	if o.has("tok"):
		_picks_whom(int(o["tok"]))


## Whoever looks out of somebody else's eyes comes back into their own first.
func close() -> void:
	if away:
		_back()
		return
	super()


## However it is shut: the eye comes home, and nobody's hand is on any lever.
func finish() -> void:
	super()
	eye.home(true)
	eye.queue_free()
	world.works_sits(lot, false)
	if st >= 0:
		world.works_let_go(lot, _id(st))


func _place_of(id: String) -> int:
	var v: Array = plan.get("boxes", [])
	for i in v.size():
		if v[i]["id"] == id:
			return i
	return -1


func _id(i: int) -> String:
	return plan["boxes"][i]["id"] if i >= 0 and i < plan.get("boxes", []).size() else ""


## How the house stands. If the world is busy just now nothing comes back, and what there is stays as it is.
func _ask() -> void:
	var q: Dictionary = world.works_board(lot, _typed)
	if q.is_empty():
		return
	b = q
	_typed = int(q["typed"])
	for l: Dictionary in q["lines"]:
		_coming.append(l)
	tube.seen(q)
	if _to < 0.0:
		_beat = lerpf(_beat, float(q["wheel"]), 0.6)
	# ---- whatever is the matter stands at the head of the list; then whoever is awake in something
	if tab == 0 and st < 0 and tok == 0:
		var s: PackedInt32Array = q["stands"]
		var v := []
		for i in plan["boxes"].size():
			if plan["boxes"][i]["works"]:
				var k := s[i * 7]
				v.append([{3: 0, 2: 1, 4: 2, 1: 3, 0: 5}[k] - (1 if k == 1 and s[i * 7 + 2] > 0 else 0) * 0.5 + i * 0.0001, i])
		v.sort_custom(func(x: Array, y: Array) -> bool: return x[0] < y[0])
		_order = v.map(func(x: Array) -> int: return x[1])


func _look() -> void:
	if tok != 0:
		var q: Dictionary = world.works_point(lot, tok)
		if q.get("gone", false):
			tok = 0
			whom = {}
			bad = true
			said = "They are not in the house any more."
			_said_t = 0.0
			return
		if q.is_empty():
			# (the world is busy just now: in a moment)
			_t = 0.04
			return
		whom = q
		_sit(int(whom.get("id", 0)) if whom.get("in_sight", false) else 0, float(whom.get("tall", 1.65)))
	elif st >= 0:
		var n: Dictionary = world.works_station(lot, _id(st))
		if n.is_empty():
			_t = 0.04
			return
		desk = n
		var v: Array = desk.get("levers", [])
		if desk.get("option", "") != "":
			option = desk["option"]
		elif not v.any(func(l): return l["id"] == option and l["why"] == ""):
			var can := v.filter(func(l): return l["why"] == "")
			option = can[0]["id"] if not can.is_empty() else (option if v.any(func(l): return l["id"] == option) else "")
		var w := _in_it()
		_sit(int(w.get("id", 0)) if w.get("in_sight", false) else int(desk.get("hands", {}).get("id", 0)), float(w.get("tall", 1.65)))
	else:
		_sit(int(b.get("him", {}).get("id", 0)), 0.3)


## Whoever is in the station that has been picked out, or stands before it.
func _in_it() -> Dictionary:
	for v: Array in [desk.get("in_it", []), desk.get("waits", [])]:
		for q: Dictionary in v:
			if int(q["id"]) > 0:
				return q
	return {}


func _process(dt: float) -> void:
	super(dt)
	_ask_t -= dt
	if _ask_t <= 0.0:
		_ask_t = Tube.OFTEN
		_ask()
	if tab == 1 and st < 0 and tok == 0 and gang == "":
		_people_t -= dt
		if _people_t <= 0.0:
			_people_t = 1.2
			var v: Array = world.works_everybody(lot)
			if not v.is_empty():
				_people = v
	_types(dt)
	# ---- the lids of the tube: they meet, and in the dark whatever was asked for happens
	if _then.is_valid():
		_shut = move_toward(_shut, 1.0, dt * 7.0)
		if _shut >= 1.0:
			var f := _then
			_then = Callable()
			f.call()
	else:
		_shut = move_toward(_shut, 0.0, dt * 4.0)
	_lid_t -= dt
	_lid = move_toward(_lid, 1.0 if _lid_t > 0.0 or _stands() else 0.0, dt * 5.0)
	# ---- into their face, and along with them
	if away and tok != 0:
		_along -= dt
		if _along <= 0.0:
			_along = 0.1
			var f: Dictionary = world.works_along(lot, int(whom.get("lot", 0)))
			if not f.is_empty():
				eye.along(f["from"], f["to"])
	# ---- somebody is taken by their point
	var down := _down == "tube"
	if down and not _was_down:
		_grabbed = tube.who_at(_down_at - tube.position, 9.0)
	_was_down = down
	if not down and _down == "":
		_grabbed = 0 if _grabbed != 0 and not Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT) else _grabbed


## Does everything stand?
func _stands() -> bool:
	return b.get("brake", false) and int(b.get("power", 255)) != 255


# ------------------------------------------------------------- the paper

## A letter at a time, with a word between them now and then; and if there is a great deal she is quicker.
func _types(dt: float) -> void:
	if _coming.is_empty():
		return
	var l: Dictionary = _coming[0]
	if _n == 0.0:
		_paper.append([l["hour"], l["who"], "", l["sort"]])
		if _paper.size() > 160:
			_paper.pop_front()
	_n += dt * (26.0 + 18.0 * _coming.size())
	_tick -= dt
	if _tick <= 0.0:
		_tick = 0.085
		game.sound("tick", 0.22)
	var s: String = l["words"]
	_paper[-1][2] = s.left(int(_n))
	if _n >= s.length() + 6.0:
		_paper[-1][2] = s
		_coming.pop_front()
		_n = 0.0
		game.sound("page", 0.12)


func _paint_paper(r: Rect2) -> void:
	Iron.slab(self, r, house)
	var m := _iron()
	var q := r.grow(-11.0)
	# ---- she who types
	var her: Dictionary = b.get("her", {})
	var top := UI.snap(Rect2(q.position, Vector2(q.size.x, 46.0)))
	Iron.well(self, top, house)
	UI.over(self, top.position + Vector2(10, 19), String(her.get("name", "Nobody")), 16, UI.GLOW if her.get("on", false) else UI.DIM, "head", 0, 120.0)
	UI.text(self, Vector2(top.end.x - 9.0, top.position.y + 18.0), String(b.get("clock", "")), 14, UI.TEXT, "mono", 2)
	UI.text(self, top.position + Vector2(10, 37), "types it down" if her.get("on", false) else "nobody types it down", 13, UI.DIM, "text")
	UI.text(self, Vector2(top.end.x - 9.0, top.position.y + 37.0), "%d in this shift" % int(b.get("count", 0)), 13, UI.DIM, "text", 2)
	# ---- the paper: it comes up out of the roller, so what is newest is at the foot of it
	var p := UI.snap(Rect2(q.position.x + 4.0, top.end.y + 8.0, q.size.x - 8.0, q.end.y - top.end.y - 62.0))
	Iron.well(self, p, house)
	draw_rect(p, m["paper"])
	draw_texture_rect(Leaf.grain(), p, true, Color(0.30, 0.22, 0.10, 0.10))
	UI.ramp(self, Rect2(p.position, Vector2(p.size.x, 26)), Color(0, 0, 0, 0.42), Color(0, 0, 0, 0))
	UI.ramp(self, Rect2(p.position.x, p.end.y - 14.0, p.size.x, 14.0), Color(0, 0, 0, 0), Color(0, 0, 0, 0.35))
	var y := fmod(p.size.y - 6.0, 13.0) + p.position.y
	while y < p.end.y:
		for x: float in [p.position.x + 6.0, p.end.x - 6.0]:
			draw_circle(Vector2(x, y), 2.1, Color(0, 0, 0, 0.62), true, -1.0, true)
		y += 13.0
	var ink: Color = m["print"]
	var first: int = clampi(_rolls.get("paper", 0), 0, maxi(_paper.size() - 4, 0))
	_rolls["paper"] = first
	_ends["paper"] = [first, maxi(_paper.size() - 4, 0)]
	_hot.append([p, "roll:paper", Callable(), Callable(), ""])
	y = p.end.y - 14.0
	for i in range(_paper.size() - 1 - first, -1, -1):
		var l: Array = _paper[i]
		var v := UI.flow(String(l[2]) + ("_" if i == _paper.size() - 1 and not _coming.is_empty() and fmod(age, 0.3) < 0.2 else ""), 12, p.size.x - 104.0, "mono")
		var h := maxf(v.size(), 1.0) * 14.5 + 3.0
		if y - h < p.position.y + 16.0:
			break
		var a := 1.0 if i > _paper.size() - 4 else 0.86
		var red: bool = l[3] in ["stop", "no", "dark"]
		var tone := Color(Iron.SEALING if red else ink, a)
		for k in v.size():
			UI.text(self, Vector2(p.position.x + 92.0, y - h + 14.0 + k * 14.5), v[k], 12, tone, "mono")
		UI.text(self, Vector2(p.position.x + 14.0, y - h + 14.0), l[0], 12, Color(ink, 0.6 * a), "mono")
		UI.text(self, Vector2(p.position.x + 88.0, y - h + 14.0), String(l[1]).left(5), 12, Color(ink, 0.72 * a), "mono", 2)
		y -= h
	# (the roller, and the rail that holds the paper)
	UI.ramp(self, Rect2(p.position.x - 5.0, p.end.y - 4.0, p.size.x + 10.0, 5.0), Color("17171b"), Color("3c3d45"))
	UI.ramp(self, Rect2(p.position.x - 5.0, p.end.y + 1.0, p.size.x + 10.0, 8.0), Color("3c3d45"), Color("0b0b0e"))
	button("tear", Rect2(q.position.x, q.end.y - 38.0, q.size.x, 36.0), "Tear it off", _tear, {"icon": "letter", "tone": "metal", "size": 15, "tip": "What has been done from here, line by line, and how many of each. It goes into your bag"})


func _tear() -> void:
	if _came(world.works_tear(lot), "page", "Torn off. It is in your bag."):
		_paper.clear()


# ------------------------------------------------------------- the tube

func _glass_rect() -> Rect2:
	var foot := 104.0
	var x := LEFT + 20.0
	var w := size.x - RIGHT - 30.0 - x
	var h := size.y - 24.0 - foot
	var k := minf(w / 716.0, h / 776.0)
	return Rect2(x + (w - 716.0 * k) * 0.5, 12.0, 716.0 * k, 776.0 * k)


func _paint_tube(r: Rect2, small := false) -> void:
	var m := _iron()
	# ---- what it sits in: brass in the one house, steel in the other
	var c := StyleBoxFlat.new()
	c.draw_center = false
	c.border_color = m["arm"].darkened(0.42)
	c.set_border_width_all(3 if small else 8)
	c.set_corner_radius_all(4 if small else 11)
	draw_style_box(c, r)
	c.border_color = m["arm"].darkened(0.05)
	c.set_border_width_all(1)
	draw_style_box(c, r)
	draw_style_box(c, r.grow(-2.0 if small else -7.0))
	var q := r.grow(-3.0 if small else -8.0)
	tube.visible = true
	tube.arrange(plan, q)
	tube.chosen = st
	tube.mark = tok
	if small:
		tube.over = -1
		tube.under = 0
		hot("back", r, _back, "Back to the tube")
		return
	if not small:
		for i in 10:
			var a := i / 10.0
			var p := Vector2(r.position.x + r.size.x * (0.06 + 0.88 * a), r.position.y + 4.0)
			Iron.rivet(self, p, 1.8, house)
			Iron.rivet(self, Vector2(p.x, r.end.y - 4.0), 1.8, house)
	if tube.dead:
		UI.lit(self, q.get_center(), "There is no current in it", 22, UI.AMBER, "head", 1)
		UI.text(self, q.get_center() + Vector2(0, 28), "The knife for that is on the right: %s" % plan["mains"][6], 15, UI.TEXT, "text", 1)
	# ---- what is under the hand
	if mouse != _seen_at or Engine.get_process_frames() % 12 == 0:
		_seen_at = mouse
		var on := q.has_point(mouse) and _dropped == ""
		_hover = tube.box_at(mouse - q.position) if on else -1
		_under = tube.who_at(mouse - q.position, 7.0) if on and _hover < 0 else 0
	tube.over = _hover
	tube.under = _under
	var tip := ""
	if _hover >= 0:
		tip = _of_a_box(_hover)
	hot("tube", q, _press_tube, tip)
	# (whoever has no mouse goes from box to box)
	if _by_keys:
		for i in plan["boxes"].size():
			var x: Rect2 = plan["boxes"][i]["rect"]
			if plan["boxes"][i]["works"]:
				hot("box%d" % i, Rect2(tube.there(x.position), x.size * tube._scale), _picks.bind(i), _of_a_box(i))


## What a box has to say for itself, in a line.
func _of_a_box(i: int) -> String:
	var q: Dictionary = plan["boxes"][i]
	var s: PackedInt32Array = b.get("stands", PackedInt32Array())
	if s.size() <= i * 7 + 6:
		return q["name"]
	var how: String = WORDS[s[i * 7]] if s[i * 7] != 1 else "%s, %d s" % [_option(q, s[i * 7 + 3]), s[i * 7 + 4] / 10]
	return "%s, %s%s%s" % [sentence(q["name"]), q["address"], ". " + how if how != "" else "", ". %d on the way" % s[i * 7 + 5] if s[i * 7 + 5] > 0 else ""]


func _option(q: Dictionary, k: int) -> String:
	var v: PackedStringArray = q["options"]
	return v[k] if k >= 0 and k < v.size() else "at work"


func _press_tube() -> void:
	var at := mouse - tube.position
	var i := tube.box_at(at)
	# ---- taken by their point, and put down somewhere else
	if _grabbed != 0 and _down_at.distance_to(mouse) > 16.0:
		var t := _grabbed
		_grabbed = 0
		if i < 0:
			_came("Let go of them over the box they are to go to.", "", "")
			return
		_picks_whom(t)
		_sends(_id(i))
		return
	_grabbed = 0
	if i >= 0:
		_picks(i)
		return
	var t := tube.who_at(at, 9.0)
	if t != 0:
		_picks_whom(t)
		return
	var w := tube.way_at(at)
	if w >= 0:
		_picks_way(w)
		return
	_nobody()


func _nobody() -> void:
	if st >= 0:
		world.works_let_go(lot, _id(st))
	st = -1
	tok = 0
	gang = ""
	world.works_watch(lot, "", 0)
	whom = {}
	desk = {}
	tube.ring = -1
	tube.way = -1
	_look()


func _picks(i: int) -> void:
	if i < 0 or not plan["boxes"][i]["works"]:
		return
	_nobody()
	st = i
	option = ""
	# (and a lamp on the roof of the cabin finds it down there)
	world.works_watch(lot, _id(i), 0)
	game.sound("clunk", 0.4)
	_look()
	if away:
		_through()


func _picks_whom(t: int) -> void:
	_nobody()
	tok = t
	world.works_watch(lot, "", t)
	game.sound("tick", 0.6)
	_look()
	if away and tok != 0:
		_into_their_face()


func _picks_way(w: int) -> void:
	_nobody()
	tab = 2
	var l: Dictionary = plan["lines"][w]
	var r := int(l["ring"])
	if r >= 0:
		gang = b["rings"][r]["id"]
		tube.ring = r
	else:
		gang = l["id"]
		tube.way = w
	game.sound("tick", 0.6)


## Somebody is sent there: to that box, or to the first of the row that it stands in.
func _sends(id: String) -> void:
	var v: Array = whom.get("goals", [])
	var to := ""
	for g: Dictionary in v:
		if g["id"] == id:
			to = id
	if to == "":
		var k := _place_of(id)
		var row: int = plan["boxes"][k]["gang"] if k >= 0 else -1
		for g: Dictionary in v:
			var q := _place_of(g["id"])
			if row >= 0 and q >= 0 and int(plan["boxes"][q]["gang"]) == row:
				to = g["id"]
	if to == "":
		_came("There is no way for them to that.", "")
		return
	var a: Dictionary = world.works_send(lot, tok, to)
	_came(a.get("word", ""), "clunk", a.get("said", ""))


# ------------------------------------------------------------- out of somebody else's eyes

func _through() -> void:
	var q: Dictionary = world.works_lens(lot, _id(st))
	if q.is_empty():
		_came("Nothing there has eyes.", "")
		return
	world.works_look(lot, _id(st))
	eye.leaves((RIGHT + 14.0) / size.x)
	eye.through(q)
	if not away:
		_then = func() -> void: away = true


func _into_their_face() -> void:
	var f: Dictionary = world.works_follow(lot, int(whom.get("lot", 0)))
	if f.is_empty() or not f.get("there", false):
		_came("They are not to be seen from anywhere just now.", "")
		return
	eye.leaves((RIGHT + 14.0) / size.x)
	eye.onto(f["from"], f["to"])
	if not away:
		_then = func() -> void: away = true


func _back() -> void:
	eye.home()
	_then = func() -> void: away = false


## The lids of the tube, as long as they are not open: two plates of whatever it is set in, and they meet.
func _lids(r: Rect2) -> void:
	if _shut <= 0.0:
		return
	var m := _iron()
	var q := r.grow(-6.0)
	var k := _shut * _shut
	var up := UI.snap(Rect2(q.position, Vector2(q.size.x, q.size.y * 0.60 * k)))
	var low := UI.snap(Rect2(q.position.x, q.end.y - q.size.y * 0.40 * k, q.size.x, q.size.y * 0.40 * k))
	for v: Array in [[up, true], [low, false]]:
		var p: Rect2 = v[0]
		if p.size.y < 2.0:
			continue
		UI.ramp(self, p, m["arm"].darkened(0.62), m["arm"].darkened(0.40) if v[1] else m["arm"].darkened(0.70))
		draw_texture_rect(Leaf.grain(), p, true, Color(0, 0, 0, 0.22))
		UI.ramp(self, Rect2(p.position.x, p.end.y - 9.0 if v[1] else p.position.y, p.size.x, 9.0), m["arm"].lightened(0.10), m["arm"].darkened(0.35))


## What is under the picture while one looks through somebody: whose eyes they are, what they say to it, and the way on from there.
func _paint_eye() -> void:
	var w := size.x - RIGHT - 24.0
	var r := UI.snap(Rect2(268.0, size.y - 104.0, w - 280.0, 92.0))
	_paint_tube(Rect2(12.0, size.y - 262.0, 230.0, 250.0), true)
	Iron.slab(self, r, house)
	var m := _iron()
	var q := r.grow(-10.0)
	var ink: Color = m["enamel"] if house == 0 else m["ink"]
	var l: Dictionary = eye.lens
	var title := ""
	if tok != 0:
		title = String(whom.get("name", ""))
	elif st >= 0:
		title = "%s, %s" % [sentence(plan["boxes"][st]["name"]), plan["boxes"][st]["address"]]
	UI.emboss(self, q.position + Vector2(2, 18), title, 17, 0, q.size.x - 330.0, ink, "head")
	var who: String = l.get("name", "")
	var words := ""
	if tok != 0:
		words = String(whom.get("words", ""))
	elif who != "":
		words = "Out of %s's eyes. %s" % [who, "\u201c%s\u201d" % eye.asks if eye.asks != "" else ""]
	elif st >= 0:
		words = "Nobody runs it who is awake. This is the lamp over the desk."
	var v := UI.flow(words, 15, q.size.x - 330.0)
	for i in mini(v.size(), 3):
		UI.text(self, q.position + Vector2(2, 39 + i * 18), v[i], 15, UI.ICE if who != "" else UI.TEXT)
	var x := q.end.x - 318.0
	button("eye<", Rect2(x, q.position.y, 44, 34), "", _leaf_by.bind(-1), {"icon": "back", "tone": "metal", "tip": "The one before that"})
	button("eye>", Rect2(x + 50.0, q.position.y, 44, 34), "", _leaf_by.bind(1), {"icon": "arrow", "tone": "metal", "tip": "And the next"})
	button("eye home", Rect2(x + 100.0, q.position.y, 218, 34), "Back to the tube", _back, {"tone": "amber", "size": 15})
	if l.get("looks_away", false):
		button("eye look", Rect2(x, q.position.y + 39.0, 318, 33), "Look at it" if not eye.looks() else "%s looks" % who, _tells, {"tone": "metal", "size": 15, "off": eye.looks(), "tip": "%s would rather not" % who})
	elif tok != 0:
		button("eye st", Rect2(x, q.position.y + 39.0, 318, 33), "Whoever they are before now", _to_where_they_are, {"tone": "metal", "size": 15, "off": String(whom.get("at", "")) == ""})
	elif not _in_it().is_empty():
		button("eye who", Rect2(x, q.position.y + 39.0, 318, 33), "Into %s's face" % String(_in_it()["name"]), _to_whoever_is_in_it, {"tone": "metal", "size": 15})


func _tells() -> void:
	if eye.told():
		game.sound("tick", 0.5)
		said = "%s looks." % String(eye.lens.get("name", ""))
		bad = false
		_said_t = 0.0


func _to_where_they_are() -> void:
	_picks(_place_of(String(whom.get("at", ""))))


func _to_whoever_is_in_it() -> void:
	var s: PackedInt32Array = b["stands"]
	if s[st * 7 + 1] != 0:
		_picks_whom(s[st * 7 + 1])


## The station before this one, or the one after it, along its storey and on to the next.
func _leaf_by(i: int) -> void:
	if tok != 0 or gang != "":
		return
	var n: int = plan["boxes"].size()
	var k := st if st >= 0 else (0 if i > 0 else n - 1)
	for _j in n:
		k = posmod(k + i, n)
		if plan["boxes"][k]["works"]:
			break
	_picks(k)


# ------------------------------------------------------------- what has been picked out

func _paint_right(r: Rect2) -> void:
	Iron.slab(self, r, house)
	var q := r.grow(-12.0)
	var foot := q.end.y - 236.0
	_paint_card(Rect2(q.position, Vector2(q.size.x, FACE.y)))
	var y := q.position.y + FACE.y + 8.0
	_paint_keys(Rect2(q.position.x, y, q.size.x, 72.0))
	y += 80.0
	_paint_list(Rect2(q.position.x, y, q.size.x, foot - y - 8.0))
	_paint_gangs(Rect2(q.position.x, foot, q.size.x, 84.0))
	_paint_mains(Rect2(q.position.x, foot + 90.0, q.size.x, 98.0))
	_foot(Rect2(q.position.x + 4.0, q.end.y - 42.0, q.size.x - 8.0, 42.0))


func _paint_card(r: Rect2) -> void:
	var f := UI.snap(Rect2(r.position + Vector2(2, 2), FACE - Vector2(4, 4)))
	Iron.well(self, f, house)
	var x := f.end.x + 14.0
	var w := r.end.x - x
	if tok != 0 and not whom.is_empty():
		_paint_whom(f, x, w, whom, String(whom.get("words", "")))
	elif st >= 0 and not desk.is_empty():
		_paint_station(f, x, w)
	elif gang != "":
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.emblem(self, f.get_center(), "cog", 96.0, 0.8)
		UI.over(self, Vector2(x, r.position.y + 24), sentence(_gang_name(gang)), 20, UI.GLOW, "head", 0, w)
		para(Vector2(x, r.position.y + 34), "Whatever hangs or lies on it stands as long as somebody holds it; and whoever comes up behind waits.", w, 14, UI.DIM, 6)
	else:
		_paint_him(f, x, w)


## The one who hangs over the desk.
func _paint_him(f: Rect2, x: float, w: float) -> void:
	var him: Dictionary = b.get("him", {})
	if him.is_empty():
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.icon(self, f.get_center(), "hook", 58.0, Color(UI.DIM, 0.35))
		UI.over(self, Vector2(x, f.position.y + 22), "Nobody hangs over it", 18, UI.TEXT, "head", 0, w)
		para(Vector2(x, f.position.y + 32), "There is an empty collar at the end of a rail. Nobody asks what one does here.", w, 14, UI.DIM, 6)
		return
	_behind_glass(f, "Not to be seen from here")
	UI.over(self, Vector2(x, f.position.y + 22), String(him["name"]), 21, UI.GLOW if him["on"] else Color("d8c0b0"), "head", 0, w)
	UI.text(self, Vector2(x, f.position.y + 42), "the Foreman: he hangs over this desk" if him["on"] else "the Foreman. He is off", 14, UI.DIM, "text", 0, w)
	if String(him["say"]) != "":
		_said_him = [him["say"], age]
	var words := String(_said_him[0]) if age - float(_said_him[1]) < 9.0 else ""
	_says(Rect2(x, f.position.y + 56.0, w, 74.0), words, him["on"], "He looks where you look.")
	var y := f.position.y + 142.0
	UI.emboss(self, Vector2(x, y + 14), "Done in this shift", 13, 0, -1.0, _iron()["edge"].lightened(0.25), "label")
	UI.text(self, Vector2(x + w, y + 14), "%d of %d kg" % [int(b.get("done", 0.0)), int(b.get("due", 0.0))], 13, UI.TEXT, "mono", 2)
	UI.bar(self, Rect2(x, y + 21.0, w, 12.0), clampf(float(b.get("done", 0.0)) / maxf(float(b.get("due", 1.0)), 1.0), 0.0, 1.0), "amber")


func _says(r: Rect2, words: String, on: bool, otherwise: String) -> void:
	r = UI.snap(r)
	draw_rect(r, Color(0.0, 0.06, 0.09, 0.92) if on else Color(0.02, 0.03, 0.03, 0.85))
	UI.hair(self, Rect2(r.position, Vector2(3, r.size.y)), UI.CYAN if on else UI.FAINT)
	var v := UI.flow("\u201c%s\u201d" % words if words != "" else otherwise, 15, r.size.x - 22.0).slice(0, maxi(int(r.size.y / 19.0), 1))
	for i in v.size():
		UI.text(self, Vector2(r.position.x + 12.0, r.get_center().y + 5.0 + (i - (v.size() - 1) * 0.5) * 19.0), v[i], 15, UI.CYAN if words != "" and on else UI.DIM)


func _paint_whom(f: Rect2, x: float, w: float, q: Dictionary, where: String) -> void:
	var on: bool = q["on"]
	if int(q["id"]) > 0:
		_behind_glass(f, "" if q.has("lump") else "Not to be seen from here")
	else:
		UI.ramp(self, f, Color("11161a"), Color("07090a"))
	if (not _there or int(q["id"]) == 0) and q.has("lump"):
		DroidCard.picture(self, f.grow(-18.0), q, world, 1.0 if on or int(q["id"]) == 0 else 0.5)
	UI.over(self, Vector2(x, f.position.y + 20), sentence(q["name"]), 20, UI.GLOW if on else Color("d8c0b0"), "head", 0, w)
	var y := f.position.y + 30.0
	var k := x + Iron.wheels(self, Vector2(x, y), float(q["lot"]), 6, 24.0, house) + 10.0
	Iron.wheels(self, Vector2(k, y), float(q["kg"]), 3, 24.0, house)
	UI.emboss(self, Vector2(k + 58.0, y + 19), "kg", 13, 0, -1.0, _iron()["edge"].lightened(0.2), "label")
	var l := UI.snap(Rect2(k + 80.0, y, 27.0, 27.0))
	draw_rect(l.grow(1.5), Color(0, 0, 0, 0.6))
	draw_rect(l, Iron.ROUTE)
	UI.text(self, Vector2(l.get_center().x, l.end.y - 5.5), q["letter"], 21, Color("120e04"), "head", 1)
	hot("letter", l.grow(3.0), Callable(), sentence(q["means"]))
	y += 46.0
	UI.over(self, Vector2(x, y), sentence(q["state"]), 14, UI.TEXT, "text", 0, w)
	UI.over(self, Vector2(x, y + 18), sentence(where), 14, UI.AMBER, "text", 0, w)
	var s: String = q.get("say", "")
	_says(Rect2(x, y + 28.0, w, f.end.y - y - 29.0), s, on, ("Says nothing." if on else ("There is nobody in to ask." if int(q["id"]) > 0 else "It is only a thing.")))


func _paint_station(f: Rect2, x: float, w: float) -> void:
	var q: Dictionary = plan["boxes"][st]
	var who := _in_it()
	var hand: Dictionary = desk.get("hands", {})
	if not who.is_empty() or int(hand.get("id", 0)) > 0:
		_behind_glass(f, "Not to be seen from here")
	else:
		UI.ramp(self, f, Color("0b0f12"), Color("050607"))
		UI.emblem(self, f.get_center(), "cog", 80.0, 0.6)
	if not who.is_empty():
		var tag := UI.snap(Rect2(f.position, Vector2(f.size.x, 20)))
		draw_rect(tag, Color(0.02, 0.02, 0.03, 0.82))
		var inside: bool = not desk.get("in_it", []).is_empty()
		UI.text(self, tag.position + Vector2(8, 14.5), ("%s is in it" if inside else "%s is next") % String(who["name"]), 13, UI.AMBER if inside else UI.ICE, "label", 0, f.size.x - 12.0)
	UI.over(self, Vector2(x, f.position.y + 20), sentence(q["name"]), 20, UI.GLOW, "head", 0, w)
	UI.text(self, Vector2(x, f.position.y + 39), "%s, %s" % [q["address"], q["floor_name"]], 14, UI.AMBER, "text", 0, w)
	var y := f.position.y + 47.0
	y += para(Vector2(x, y), String(desk.get("words", "")), w, 14, UI.TEXT, 3)
	y = f.position.y + 112.0
	UI.text(self, Vector2(x, y), String(hand.get("words", "")), 13, UI.DIM, "text", 0, w)
	if desk.get("option", "") != "":
		var long := maxf(float(desk["long"]), 0.01)
		var name_ := ""
		for l: Dictionary in desk["levers"]:
			if l["id"] == desk["option"]:
				name_ = l["name"]
		UI.text(self, Vector2(x, y + 24), name_, 15, UI.GLOW, "label", 0, w - 90.0)
		UI.text(self, Vector2(x + w, y + 24), "%d s to go" % maxi(int(long - float(desk["t"])), 0), 13, UI.DIM, "mono", 2)
		UI.bar(self, Rect2(x, y + 30.0, w, 13.0), float(desk["t"]) / long, "ice" if desk["state"] == "held" else ("red" if desk["state"] != "work" else "amber"))
	else:
		UI.bar(self, Rect2(x, y + 30.0, w, 13.0), 0.0, "amber")
	var n: int = desk.get("waits", []).size()
	UI.text(self, Vector2(x, y + 64), "Nobody is on the way here" if n == 0 else ("One is on the way here" if n == 1 else "%d are on the way here" % n), 13, UI.DIM, "text", 0, w)


## What can be done with it.
func _paint_keys(r: Rect2) -> void:
	var w := (r.size.x - 12.0) / 3.0
	var at := func(i: int) -> Rect2: return Rect2(r.position.x + (i % 3) * (w + 6.0), r.position.y + (i / 3) * 38.0, w, 34.0)
	if tok != 0 and not whom.is_empty():
		var one := int(whom["id"]) > 0
		button("face", at.call(0), "Into their face", _into_their_face, {"icon": "eye", "size": 14, "off": not one, "tip": "The eye goes there, and along with them"})
		_twice_over("free", at.call(1), "Let them go", "Sure? One goes instead", _frees, {"tone": "amber", "size": 14, "off": not one or not whom.get("somebody", false), "tip": "Up by the express, and out by the door. It has to balance: somebody else goes down instead"})
		button("none", at.call(2), "Somebody else", _nobody, {"tone": "metal", "size": 14})
		var to: String = whom.get("called", "")
		var k := _place_of(to)
		button("there", Rect2(r.position.x, r.position.y + 38.0, r.size.x, 34.0), "Has been called to %s, %s" % [plan["boxes"][k]["name"], plan["boxes"][k]["address"]] if k >= 0 else "Has not been called anywhere yet", _picks.bind(k), {"tone": "metal", "size": 14, "off": k < 0})
	elif st >= 0 and not desk.is_empty():
		var state: String = desk.get("state", "")
		var held_ := state == "held"
		var g: int = plan["boxes"][st]["gang"]
		button("eyes", at.call(0), "Look at it", _through, {"icon": "eye", "size": 14, "tip": "Out of the eyes of whoever runs it"})
		button("hold", at.call(1), "Let it go on" if held_ else "Hold it", _holds.bind(not held_), {"icon": "pause", "tone": "amber" if held_ else "metal", "size": 14, "off": not held_ and state != "work"})
		var l := _lever()
		var why := String(l.get("why", "")) if state in ["idle", "waits"] else String(desk.get("words", ""))
		button("go", at.call(2), "Set it going", _pulls, {"emblem": "press", "tone": "amber", "size": 14, "off": l.is_empty() or why != "" or not state in ["idle", "waits"], "tip": why})
		if g >= 0:
			var on: bool = b["goes"][g * 6] > 0.5
			button("row", at.call(3), ("Let %s go" if on else "Hold %s") % plan["gang_names"][g], _gang_holds.bind(plan["gangs"][g], not on), {"tone": "metal", "size": 14, "on": on})
		else:
			button("row", at.call(3), "In no row", Callable(), {"tone": "metal", "size": 14, "off": true})
		var still: bool = desk.get("struck", false)
		_twice_over("red", at.call(4), "Let the storey go on" if still else "Stop the storey", "All of it?", _strikes.bind(not still), {"tone": "red", "size": 14, "tip": "Everything on that storey stands, whoever is in it"})
		button("own", at.call(5), "Its own desk", _its_desk, {"tone": "metal", "size": 14, "tip": "With all its levers, and whoever comes next"})
		if state == "stuck":
			button("jam", at.call(2), "Turn it back", _turns_back, {"icon": "warn", "tone": "red", "size": 14, "tip": "It lets go of them as they are"})
	elif gang != "":
		var on := _is_held(gang)
		button("ganghold", Rect2(r.position.x, r.position.y, r.size.x * 0.66, 34.0), "Let it go on" if on else "Hold it", _gang_holds.bind(gang, not on), {"icon": "pause", "tone": "amber" if on else "metal", "size": 15})
		button("none", Rect2(r.position.x + r.size.x * 0.66 + 6.0, r.position.y, r.size.x * 0.34 - 6.0, 34.0), "Back", _nobody, {"tone": "metal", "size": 14})
	else:
		# ---- the Pointsman's two dials
		var m := _iron()
		var pale: Color = m["edge"].lightened(0.25)
		var hang := int(b.get("dial", 68))
		var anew := int(b.get("anew", 3))
		for v: Array in [[0, "Hang there before anybody is called", hang, "hang", 4, 84], [1, "Times made anew, if nobody buys them", anew, "anew", 1, 6]]:
			var y: float = r.position.y + int(v[0]) * 38.0
			UI.emboss(self, Vector2(r.position.x + 2.0, y + 22.0), v[1], 14, 0, r.size.x - 160.0, pale, "label")
			Iron.wheels(self, Vector2(r.end.x - 104.0, y + 2.0), float(v[2]), 2, 26.0, house)
			button("%s-" % v[3], Rect2(r.end.x - 146.0, y + 1.0, 34, 32), "\u2212", _dials.bind(v[3], int(v[2]) - int(v[4]), int(v[5])), {"tone": "metal", "size": 18})
			button("%s+" % v[3], Rect2(r.end.x - 36.0, y + 1.0, 34, 32), "+", _dials.bind(v[3], int(v[2]) + int(v[4]), int(v[5])), {"tone": "metal", "size": 18})


func _dials(what: String, n: int, most: int) -> void:
	n = clampi(n, 0 if what == "hang" else 1, most)
	_came(world.works_pointsman(lot, n if what == "hang" else -1, n if what == "anew" else -1), "clunk")


func _lever() -> Dictionary:
	for l: Dictionary in desk.get("levers", []):
		if l["id"] == option:
			return l
	return {}


func _frees() -> void:
	var a: Dictionary = world.works_free(lot, tok)
	_came(a.get("word", ""), "clunk", a.get("said", ""))


func _holds(on: bool) -> void:
	_came(world.works_halt(lot, _id(st), on), "servo", "It stands. So does whoever is in it." if on else "It goes on.")


func _pulls() -> void:
	# (how much at once: unless somebody has said so it comes as it comes)
	var load := much if plan["boxes"][st]["by_weight"] and roundi(much * 4.0) != 2 else -1.0
	_came(world.works_pulls(lot, _id(st), option, slow, load), "clunk", "It is on its way down the pipe.")


func _strikes(down: bool) -> void:
	_came(world.works_strike(lot, _id(st), down), "clang", "The whole storey stands." if down else "It takes up its slack, with a jerk.")


func _turns_back() -> void:
	var a: Dictionary = world.works_unjam(lot, _id(st), "back")
	_came(a.get("word", ""), "servo", a.get("said", ""))


## The page of its own desk, over this one; and the eye stays there meanwhile.
func _its_desk() -> void:
	var o := {"lot": lot, "st": _id(st), "option": option, "slow": slow}
	if not away:
		_through()
		await get_tree().create_timer(0.3).timeout
		if not is_inside_tree() or st < 0:
			return
	game.open("works_desk", o)


func _is_held(what: String) -> bool:
	if b.is_empty():
		return false
	if what == "brake":
		return b["brake"]
	var g: int = (plan["gangs"] as PackedStringArray).find(what)
	if g >= 0:
		return b["goes"][g * 6] > 0.5
	if what in ["great", "small"]:
		return b["wheels"][0 if what == "great" else 1]["held"]
	for r: Dictionary in b["rings"]:
		if r["id"] == what:
			return r["held"]
	for i in b["held"]:
		if plan["lines"][i]["id"] == what:
			return true
	return false


func _gang_name(what: String) -> String:
	var g: int = (plan["gangs"] as PackedStringArray).find(what)
	if g >= 0:
		return plan["gang_names"][g]
	if what in ["great", "small"]:
		return "the %s wheel" % what
	if what == "brake":
		return "the brake of the beam"
	for r: Dictionary in b.get("rings", []):
		if r["id"] == what:
			return r["name"]
	return "the way %s" % what


func _gang_holds(what: String, on: bool) -> void:
	_came(world.works_gang(lot, what, on), "clunk" if on else "servo", "%s stands." % sentence(_gang_name(what)) if on else "%s goes on." % sentence(_gang_name(what)))


# ------------------------------------------------------------- the lists

func _paint_list(r: Rect2) -> void:
	if tok != 0 and not whom.is_empty():
		_paint_goals(r)
		return
	if st >= 0 and not desk.is_empty():
		_paint_levers(r)
		return
	tabs("tab", Rect2(r.position, Vector2(r.size.x, 27.0)), TABS, tab, func(i: int) -> void: tab = i; _people_t = 0.0; _ask())
	var q := UI.snap(Rect2(r.position.x, r.position.y + 31.0, r.size.x, r.size.y - 31.0))
	Iron.well(self, q, house)
	q = q.grow(-3.0)
	match tab:
		0: rows("stations", q, _order.size(), LINE_, _row_station)
		1: rows("people", q, _people.size(), LINE_, _row_whom)
		2:
			var v := _all_at_once()
			rows("gangs", q, v.size(), LINE_, _row_gang.bind(v))


func _row_station(i: int, r: Rect2) -> void:
	var k: int = _order[i]
	var q: Dictionary = plan["boxes"][k]
	var s: PackedInt32Array = b["stands"]
	var id := "s%d" % k
	UI.row(self, r, i, k == _hover, warm(id) > 0.4)
	var how := s[k * 7]
	var tone: Color = [Color("2c6a56"), Color("7dffc0"), Color("8fd0ff"), Color("ff4a4a"), Color("5a5e66")][how]
	draw_circle(Vector2(r.position.x + 11.0, r.get_center().y), 4.0, tone, true, -1.0, true)
	UI.text(self, Vector2(r.position.x + 24.0, r.get_center().y + 5.0), String(q["address"]).get_slice(" ", 0), 13, UI.DIM, "mono")
	UI.text(self, Vector2(r.position.x + 70.0, r.get_center().y + 5.0), sentence(q["name"]), 14, UI.TEXT, "text", 0, 158.0)
	var words: String = WORDS[how] if how != 1 else "%s, %d s" % [_option(q, s[k * 7 + 3]), s[k * 7 + 4] / 10]
	UI.text(self, Vector2(r.end.x - 8.0, r.get_center().y + 5.0), words, 13, tone.lightened(0.2) if how > 1 else (UI.GLOW if s[k * 7 + 2] > 0 else UI.DIM), "text", 2, r.size.x - 244.0)
	hot(id, r, _picks.bind(k))


func _row_whom(i: int, r: Rect2) -> void:
	var q: Dictionary = _people[i]
	var id := "p%d" % int(q["tok"])
	UI.row(self, r, i, false, warm(id) > 0.4)
	var on: bool = q["on"]
	draw_circle(Vector2(r.position.x + 11.0, r.get_center().y), 3.6, UI.GLOW if on else Color("3a5a60"), true, -1.0, true)
	UI.text(self, Vector2(r.position.x + 24.0, r.get_center().y + 5.0), "%06d" % int(q["lot"]), 13, UI.DIM, "mono")
	UI.text(self, Vector2(r.position.x + 88.0, r.get_center().y + 5.0), q["name"], 14, UI.TEXT if on else UI.DIM, "text", 0, 130.0)
	UI.text(self, Vector2(r.end.x - 8.0, r.get_center().y + 5.0), q["words"], 13, UI.DIM, "text", 2, r.size.x - 230.0)
	hot(id, r, _picks_whom.bind(int(q["tok"])))


## Everything that goes all at once, and can be held so.
func _all_at_once() -> Array:
	var v := ["brake", "great", "small"]
	v.append_array(Array(plan["gangs"]))
	for r: Dictionary in b.get("rings", []):
		v.append(r["id"])
	for i in b.get("held", []):
		if int(plan["lines"][i]["ring"]) < 0:
			v.append(plan["lines"][i]["id"])
	return v


func _row_gang(i: int, r: Rect2, v: Array) -> void:
	var what: String = v[i]
	var on := _is_held(what)
	var id := "g%s" % what
	UI.row(self, r, i, gang == what, warm(id) > 0.4)
	draw_circle(Vector2(r.position.x + 11.0, r.get_center().y), 4.0, Color("8fd0ff") if on else Color("2c6a56"), true, -1.0, true)
	UI.text(self, Vector2(r.position.x + 24.0, r.get_center().y + 5.0), sentence(_gang_name(what)), 14, UI.TEXT, "text", 0, 240.0)
	var g: int = (plan["gangs"] as PackedStringArray).find(what)
	UI.text(self, Vector2(r.end.x - 8.0, r.get_center().y + 5.0), _why_late(g) if g >= 0 else ("It is held" if on else ""), 13, UI.AMBER if on or g >= 0 and b["goes"][g * 6 + 3] > 0.0 else UI.DIM, "text", 2, r.size.x - 276.0)
	hot(id, r, _gang_holds.bind(what, not on), "Let it go on" if on else "Hold it")


## When a row goes next; and if it should have gone, what it waits for.
func _why_late(g: int) -> String:
	var v: PackedFloat32Array = b["goes"]
	if v[g * 6] > 0.5:
		return "It is held"
	if v[g * 6 + 1] > 0.5:
		return "It goes"
	if v[g * 6 + 3] <= 0.0:
		return "in %d s" % int(v[g * 6 + 2])
	match int(v[g * 6 + 4]):
		1:
			var q: Dictionary = plan["boxes"][int(v[g * 6 + 5])]
			return "waits for %s" % q["name"]
		2, 3: return "waits until there is room"
		4: return "somebody holds it"
	return "late"


## Where somebody could be sent; and why not to the others.
func _paint_goals(r: Rect2) -> void:
	UI.emboss(self, r.position + Vector2(2, 15), "Send them elsewhere", 14, 0, -1.0, _iron()["edge"].lightened(0.25), "label")
	UI.text(self, Vector2(r.end.x, r.position.y + 15), "or drag their point to a box", 13, UI.DIM, "text", 2)
	var q := UI.snap(Rect2(r.position.x, r.position.y + 21.0, r.size.x, r.size.y - 21.0))
	Iron.well(self, q, house)
	var v: Array = whom.get("goals", [])
	if v.is_empty():
		para(q.position + Vector2(12, 8), "Nothing of that sort is sent anywhere by itself.", q.size.x - 24.0, 14, UI.DIM)
		return
	rows("goals", q.grow(-3.0), v.size(), 26.0, func(i: int, p: Rect2) -> void:
		var g: Dictionary = v[i]
		var id := "to%s" % g["id"]
		var no: bool = g["why"] != ""
		UI.row(self, p, i, g["id"] == whom.get("called", "-"), warm(id) > 0.4 and not no)
		UI.icon(self, Vector2(p.position.x + 13.0, p.get_center().y), "arrow", 13.0, UI.FAINT if no else UI.GLOW)
		UI.text(self, Vector2(p.position.x + 28.0, p.get_center().y + 5.0), g["name"], 14, UI.DIM if no else UI.TEXT, "text", 0, p.size.x - 40.0)
		hot(id, p, Callable() if no else _sends.bind(String(g["id"])), g["why"] if no else g["about"]))


## The levers of a station, one under the other; the one that is chosen; and how one goes about it.
func _paint_levers(r: Rect2) -> void:
	var v: Array = desk.get("levers", [])
	var w := r.size.x - 118.0
	var q := UI.snap(Rect2(r.position.x, r.position.y, w, r.size.y))
	Iron.well(self, q, house)
	rows("levers", q.grow(-3.0), v.size(), 38.0, func(i: int, p: Rect2) -> void:
		var l: Dictionary = v[i]
		var id := "o%s" % l["id"]
		var no: bool = l["why"] != "" and desk.get("option", "") != l["id"]
		var on: bool = l["id"] == option
		UI.row(self, p, i, on, warm(id) > 0.4)
		UI.text(self, Vector2(p.position.x + 10.0, p.position.y + 16.0), l["name"], 15, UI.GLOW if on and not no else (UI.DIM if no else UI.TEXT), "label", 0, p.size.x - 18.0)
		UI.text(self, Vector2(p.position.x + 10.0, p.position.y + 31.0), l["why"] if no else l["about"], 13, Color("9a6a3a") if no else UI.DIM, "text", 0, p.size.x - 18.0)
		hot(id, p, _chooses.bind(l), l["why"] if no else l["about"]))
	slow = _dial("dial", Vector2(r.end.x - 54.0, r.position.y + 50.0), slow, HOWS, "how it is done", "How they go about it. Drag it, or roll it")
	if plan["boxes"][st]["by_weight"]:
		much = _dial("load", Vector2(r.end.x - 54.0, r.position.y + 196.0), much, LOADS, "at once", "How much goes in at once. Drag it, or roll it")


## One of the two dials beside the levers: where it stands, and what that is called.
func _dial(id: String, k: Vector2, v: float, names: Array, under: String, tip: String) -> float:
	var m := _iron()
	Iron.dial(self, k, 40.0, v, house, warm(id))
	hot(id, Rect2(k - Vector2(46, 46), Vector2(92, 92)), _notch.bind(id) if _by_keys else Callable(), tip)
	if _down == id:
		var to: float = Iron.turned(k, mouse)
		if roundi(to * 4.0) != roundi(v * 4.0):
			game.sound("tick", 0.4)
		v = to
	UI.emboss(self, Vector2(k.x, k.y + 63.0), names[clampi(roundi(v * 4.0), 0, 4)], 13, 1, 114.0, m["enamel"] if house == 0 else m["ink"], "label")
	UI.emboss(self, Vector2(k.x, k.y + 81.0), under, 12, 1, 112.0, (m["edge"] as Color).lightened(0.25), "label")
	return v


func _chooses(l: Dictionary) -> void:
	if l["why"] != "":
		_came(l["why"], "")
		return
	option = l["id"]
	game.sound("clunk", 0.5)


func _notch(id: String) -> void:
	if id == "dial":
		slow = posmod(roundi(slow * 4.0) + 1, 5) / 4.0
	else:
		much = posmod(roundi(much * 4.0) + 1, 5) / 4.0
	game.sound("tick", 0.4)


# ------------------------------------------------------------- rows, roads and mains

## A wheel for each row and each road, as on the machine: when the red slice is uppermost they fall. A press puts the shoe down on it.
func _paint_gangs(r: Rect2) -> void:
	var m := _iron()
	var pale: Color = m["edge"].lightened(0.25)
	UI.emboss(self, r.position + Vector2(2, 13), "Rows, down the left wall", 12, 0, -1.0, pale, "label")
	UI.emboss(self, Vector2(r.position.x + 4.0 * 44.0 + 18.0, r.position.y + 13.0), "Roads, up the right one", 12, 0, -1.0, pale, "label")
	var v: PackedFloat32Array = b.get("goes", PackedFloat32Array())
	if v.size() < 66:
		return
	var whole := 128.0 * float(b["beat"]) / 1000.0
	for i in 11:
		var p := Vector2(r.position.x + 23.0 + i * 44.0 + (14.0 if i > 3 else 0.0), r.position.y + 38.0)
		var id := "disc%d" % i
		var on := v[i * 6] > 0.5
		var late := v[i * 6 + 3] > 0.0
		draw_circle(p + Vector2(0.8, 2.0), 20.0, Color(0, 0, 0, 0.55), true, -1.0, true)
		draw_circle(p, 19.0, Color("0a0a0c"), true, -1.0, true)
		draw_circle(p, 17.6, m["enamel"].darkened(0.06), true, -1.0, true)
		# (a slice of red, and it is on top when they go)
		var a := -PI * 0.5 - TAU * clampf(v[i * 6 + 2] / whole, 0.0, 1.0)
		if v[i * 6 + 1] > 0.5 or late:
			a = -PI * 0.5
		var cake := PackedVector2Array([p])
		for k in 7:
			cake.append(p + Vector2.from_angle(a - 0.24 + 0.08 * k) * 16.8)
		draw_colored_polygon(cake, Iron.SEALING if house == 0 else Color("ff3a4a"))
		for k in 8:
			var d := Vector2.from_angle(a + TAU * k / 8.0)
			draw_line(p + d * 13.0, p + d * 16.6, Color(m["ink"], 0.6), 1.0, true)
		draw_circle(p, 3.4, m["arm"].darkened(0.2), true, -1.0, true)
		if on:
			# (the shoe)
			draw_colored_polygon(PackedVector2Array([p + Vector2(-9, -23), p + Vector2(9, -23), p + Vector2(7, -13), p + Vector2(-7, -13)]), Color("1a1a1e"))
			UI.hair(self, Rect2(p.x - 9.0, p.y - 23.0, 18.0, 2.0), UI.ICE)
		elif late:
			draw_arc(p, 20.5, 0.0, TAU, 32, Color(UI.AMBER, 0.45 + 0.45 * sin(age * 6.0)), 1.6, true)
		elif v[i * 6 + 1] > 0.5:
			draw_arc(p, 20.5, 0.0, TAU, 32, Color(UI.GLOW, 0.8), 1.6, true)
		if warm(id) > 0.02:
			draw_arc(p, 22.0, 0.0, TAU, 32, Color(UI.ICE, 0.9 * warm(id)), 1.4, true)
		UI.emboss(self, Vector2(p.x, r.position.y + 74.0), "%d" % (i + 1 if i < 4 else i - 3), 13, 1, -1.0, pale, "label")
		var name_: String = plan["gangs"][i]
		hot(id, Rect2(p - Vector2(21, 23), Vector2(42, 50)), _gang_holds.bind(name_, not on), "%s: %s. %s" % [sentence(plan["gang_names"][i]), _why_late(i), "Let it go on" if on else "Hold it"])


## Eight knives. What falls, falls: there is no knife for that.
func _paint_mains(r: Rect2) -> void:
	var m := _iron()
	var pale: Color = m["edge"].lightened(0.25)
	var on := int(b.get("power", 255))
	var w := r.size.x / 8.0
	for i in 8:
		var id := "main%d" % i
		var p := Rect2(r.position.x + i * w + 3.0, r.position.y, w - 6.0, 62.0)
		var is_: bool = on >> i & 1 == 1
		_knives[i] = move_toward(_knives.get(i, 0.0 if is_ else 1.0), 0.0 if is_ else 1.0, get_process_delta_time() * 7.0)
		_knife(p, _knives[i], is_, warm(id), i == 2)
		var v := UI.flow(String(plan["mains"][i]), 12, w - 2.0, "label")
		for k in mini(v.size(), 2):
			UI.emboss(self, Vector2(p.get_center().x, p.end.y + 13.0 + k * 13.0), v[k], 12, 1, w, pale if is_ else UI.AMBER, "label")
		hot(id, Rect2(p.position, Vector2(p.size.x, 94.0)), _throws.bind(i, is_), "What falls, falls. There is no switch for that" if i == 2 else ("%s: %s" % [sentence(plan["mains"][i]), "on. Throw it" if is_ else "off. Put it back"]))


## A blade with a wooden handle, between two clips. `v` 0: it is in both of them; 1: it hangs open.
func _knife(r: Rect2, v: float, on: bool, hot_: float, fixed: bool) -> void:
	var m := _iron()
	r = UI.snap(r)
	draw_rect(r, Color("14151a") if house == 0 else Color("0b0b0e"))
	UI.hair(self, Rect2(r.position, Vector2(r.size.x, 1.2)), Color(m["edge"], 0.5))
	var foot := Vector2(r.get_center().x, r.end.y - 12.0)
	var top := Vector2(foot.x, r.position.y + 15.0)
	for p: Vector2 in [foot, top]:
		draw_rect(Rect2(p - Vector2(8, 5), Vector2(16, 10)), m["arm"].darkened(0.35))
		UI.hair(self, Rect2(p - Vector2(8, 5), Vector2(16, 1.4)), m["arm"].lightened(0.2))
	var a := -PI * 0.5 + 0.85 * v
	var end := foot + Vector2.from_angle(a) * (foot.y - top.y + 3.0)
	draw_line(foot, end, Color("08080a"), 7.0, true)
	draw_line(foot, end, m["arm"].lightened(0.15), 4.4, true)
	draw_line(end, end + Vector2.from_angle(a) * 9.0, Color("08080a"), 9.0, true)
	draw_line(end, end + Vector2.from_angle(a) * 8.0, Color("5a2d16") if house == 0 else Color("7a1420"), 6.4, true)
	Iron.lamp(self, Vector2(r.end.x - 8.0, r.position.y + 8.0), 2.6, m["lamp"] if on else UI.RED, 1.0 if on else 0.6 + 0.4 * sin(age * 5.0))
	if fixed:
		draw_line(top + Vector2(-11, 4), top + Vector2(11, 4), Color("8a8e99"), 2.4, true)
	if hot_ > 0.02:
		UI.frame(self, r, Color(UI.ICE, 0.8 * hot_), 1.2)


func _throws(i: int, off: bool) -> void:
	_came(world.works_current(lot, i, off), "clang", "%s: %s." % [sentence(plan["mains"][i]), "off" if off else "on"])


# ------------------------------------------------------------- the beat, the lamps, and the red one

func _paint_foot(r: Rect2) -> void:
	Iron.slab(self, r, house)
	var m := _iron()
	var pale: Color = m["edge"].lightened(0.25)
	var ink: Color = m["enamel"] if house == 0 else m["ink"]
	var q := r.grow(-8.0)
	# ---- the wheel, as tall as a man where it stands
	var p := Vector2(q.position.x + 42.0, q.get_center().y)
	var at := _to if _to >= 0.0 else _beat
	_wheel_of_the_beat(p, 37.0, at, warm("beat"))
	hot("beat", Rect2(p - Vector2(41, 41), Vector2(82, 82)), _turns_a_notch if _by_keys else Callable(), "The beat of the whole house. Drag it, or roll it: to the left it goes faster, to the right it goes more slowly")
	if _down == "beat":
		var was := at
		_to = clampf((_to if _to >= 0.0 else _beat) + (mouse.x - _down_at.x) * 0.0032, 0.0, 1.0)
		_down_at = mouse
		if int(was * 20.0) != int(_to * 20.0):
			game.sound("tick", 0.5)
	elif _to >= 0.0:
		_turns()
	var ms := 900.0 + 500.0 * at
	Iron.wheels(self, Vector2(p.x + 52.0, q.position.y + 8.0), ms, 4, 30.0, house)
	UI.emboss(self, Vector2(p.x + 52.0, q.position.y + 57.0), "thousandths to a beat", 12, 0, -1.0, pale, "label")
	UI.emboss(self, Vector2(p.x + 52.0, q.position.y + 73.0), "%d in a minute" % roundi(60000.0 / ms), 13, 0, -1.0, ink, "label")
	# ---- the seven levers of the lamps, and the brake
	var x := p.x + 208.0
	var w := q.end.x - 112.0 - x
	var dark: bool = b.get("dark", false)
	_seven(Rect2(x, q.position.y, w, 30.0), dark)
	button("dark", Rect2(x, q.position.y + 34.0, w * 0.5 - 3.0, 40.0), "Light" if dark else "Blackout", _dims.bind(not dark), {"icon": "sun" if dark else "moon", "tone": "amber" if dark else "metal", "size": 15, "tip": "The lamps of the hall go out, bay by bay. It goes on in the dark"})
	var brake: bool = b.get("brake", false)
	button("brake", Rect2(x + w * 0.5 + 3.0, q.position.y + 34.0, w * 0.5 - 3.0, 40.0), "Off the brake" if brake else "The brake", _gang_holds.bind("brake", not brake), {"icon": "pause", "tone": "amber" if brake else "metal", "size": 15, "tip": "Both wheels stand, and all rows and roads. What is being done in the boxes is done to its end"})
	# ---- and all of it: under glass
	var c := Vector2(q.end.x - 46.0, q.get_center().y - 6.0)
	var stands := _stands()
	Iron.mushroom(self, c, 28.0, 1.0 if stands else 0.0, warm("all"))
	if _lid < 0.98:
		var h := 82.0 * (1.0 - _lid)
		var g := UI.snap(Rect2(c.x - 41.0, c.y - 41.0, 82.0, h))
		draw_rect(g, Color(0.75, 0.95, 1.0, 0.16))
		UI.frame(self, g, Color(0.85, 0.97, 1.0, 0.55), 1.2)
		draw_line(g.position + Vector2(8, h * 0.75), g.position + Vector2(38, 6), Color(1, 1, 1, 0.25), 5.0, true)
	hot("all", Rect2(c - Vector2(42, 42), Vector2(84, 84)), _all, "Let everything go on" if stands else ("Everything stands, whoever is in anything" if _lid > 0.5 else "Under glass: the first press lifts it"))
	UI.emboss(self, Vector2(c.x, q.end.y + 1.0), "everything", 12, 1, 100.0, pale, "label")


## With eight handles; each of them has been held by a great many people.
func _wheel_of_the_beat(p: Vector2, r: float, v: float, hot_: float) -> void:
	var m := _iron()
	var a := v * TAU * 1.5
	draw_circle(p + Vector2(1.0, 2.6), r + 2.0, Color(0, 0, 0, 0.45), true, -1.0, true)
	for i in 8:
		var d := Vector2.from_angle(a + TAU * i / 8.0)
		draw_line(p, p + d * (r + 4.0), Color("08080a"), 5.4, true)
		draw_line(p, p + d * (r + 4.0), m["arm"], 3.0, true)
		draw_circle(p + d * (r + 3.0), 4.0, (m["knob"] as Color).darkened(0.1) if i != 0 else Iron.SEALING, true, -1.0, true)
	draw_arc(p, r - 5.0, 0.0, TAU, 56, Color("08080a"), 8.0, true)
	draw_arc(p, r - 5.0, 0.0, TAU, 56, m["arm"].darkened(0.10), 5.4, true)
	draw_arc(p, r - 3.6, 0.0, TAU, 56, m["arm"].lightened(0.30), 1.2, true)
	draw_circle(p, 8.5, Color("08080a"), true, -1.0, true)
	draw_circle(p, 7.0, m["arm"].darkened(0.2), true, -1.0, true)
	# (the beat itself, on the nave of it)
	draw_circle(p, 3.4, Color(m["lamp"], 0.25 + 0.75 * pow(1.0 - fmod(float(b.get("into", 0.0)), 1.0), 3.0)), true, -1.0, true)
	if hot_ > 0.02:
		draw_arc(p, r + 9.0, 0.0, TAU, 48, Color(UI.ICE, 0.8 * hot_), 1.6, true)


func _turns_a_notch() -> void:
	_to = fposmod((roundf(_beat * 10.0) + 1.0) / 10.0, 1.0001)
	_turns()


## It is let go of, and the house goes by it from the next beat on.
func _turns() -> void:
	var v := _to
	_to = -1.0
	if absf(v - float(b.get("wheel", v))) < 0.012:
		return
	if _came(world.works_beat(lot, v), "clang", "From the next beat on."):
		_beat = v
		b["wheel"] = v


## Seven small ones, one for each bay, from the street to the fires.
func _seven(r: Rect2, dark: bool) -> void:
	var m := _iron()
	for i in 7:
		var p := Vector2(r.position.x + r.size.x * (i + 0.5) / 7.0, r.get_center().y)
		Iron.lamp(self, p, 5.0, m["lamp"], 0.0 if dark else 0.85)


func _dims(on: bool) -> void:
	_came(world.works_dark(lot, on), "clunk", "It goes dark, bay by bay." if on else "And there they all are again.")


func _all() -> void:
	if _stands():
		_came(world.works_all(lot, false), "servo", "It takes up its slack. All of it.")
		return
	if _lid < 0.5:
		_lid_t = SURE_
		game.sound("tick", 0.6)
		return
	if _came(world.works_all(lot, true), "clang", "Everything stands."):
		_lid_t = 0.0
	else:
		_lid_t = SURE_


func wheel(i: int) -> void:
	if over == "dial":
		slow = clampf((roundf(slow * 4.0) - i) / 4.0, 0.0, 1.0)
		game.sound("tick", 0.4)
	elif over == "load":
		much = clampf((roundf(much * 4.0) - i) / 4.0, 0.0, 1.0)
		game.sound("tick", 0.4)
	elif over == "beat":
		_to = clampf((roundf(_beat * 20.0) + i) / 20.0, 0.0, 1.0)
		_turns()


# ------------------------------------------------------------- and all of it

func paint() -> void:
	modulate.a = clampf(age / 0.14, 0.0, 1.0)
	if plan.is_empty():
		var q := sheet(middle(520, 200), "The master desk", "press")
		nothing(q, "press", "There is no such desk in this house. Everything here has a lever of its own.")
		tube.visible = false
		return
	if away:
		_paint_eye()
	else:
		var g := _glass_rect()
		var i := g.grow(-7.0)
		for v: Rect2 in [Rect2(0, 0, size.x, i.position.y), Rect2(0, i.end.y, size.x, size.y - i.end.y), Rect2(0, i.position.y, i.position.x, i.size.y), Rect2(i.end.x, i.position.y, size.x - i.end.x, i.size.y)]:
			draw_rect(v, Color(0.0, 0.0, 0.0, 0.82))
		_paint_paper(Rect2(10.0, 10.0, LEFT, size.y - 20.0))
		_paint_tube(g)
		_lids(g)
		_paint_foot(Rect2(LEFT + 20.0, size.y - 102.0, size.x - RIGHT - 50.0 - LEFT, 92.0))
		if _grabbed != 0 and _down == "tube" and _down_at.distance_to(mouse) > 10.0:
			# (somebody is a plug on a cord)
			var from := tube.where(_grabbed)
			if from.is_finite():
				UI.cable(self, UI.curve(from, Vector2(0, 60), mouse, Vector2(0, 30), 18), 3.0, _iron()["lamp"])
				draw_circle(mouse, 5.0, _iron()["lamp"], true, -1.0, true)
	_paint_right(Rect2(size.x - RIGHT - 10.0, 10.0, RIGHT, size.y - 20.0))
	shut_key("close", Rect2(size.x - RIGHT - 10.0, 10.0, RIGHT, size.y - 20.0), close, "Leave the desk")


func key(e: InputEventKey) -> bool:
	if e.pressed and not e.echo:
		if e.keycode == KEY_ESCAPE:
			# (first out of whoever's eyes one is in, then away from whatever one has picked out, and then from the desk)
			if away:
				_back()
				return true
			if st >= 0 or tok != 0 or gang != "":
				_nobody()
				return true
			return false
		if e.keycode == KEY_TAB and st < 0 and tok == 0:
			tab = posmod(tab + 1, TABS.size())
			return true
	return super(e)
