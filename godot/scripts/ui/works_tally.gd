extends "res://scripts/ui/works_page.gd"
## The counting-house. One says a name, or a number, or what they looked like, or whose they were; and the wall of drums turns, out there in the room and here on the page, for as long as
## it takes to run through everybody who has ever come over the scales. Until then nobody knows anything.
##
## In the middle is the drawing of the house, with everybody who is in it. Whoever has been found has a ring round them. On the right is their page: what has been done, what comes next
## and in how many minutes, where the rest of them is, what they cost; and form nine, on which one objects. Under all that are the things that somebody pulls here who has the say, and that nobody
## keeps anybody else from pulling: more kilograms, or fewer; the hooter; a floor; the mains.

const Drawing := preload("res://scripts/ui/works_house.gd")
const FACE := Vector2(112, 112)
const LEFT := 352.0
const RIGHT := 418.0
## The three dials behind the glass, for whoever has the say in that house: what is written over each, what it does, and what its five notches mean. Nobody can say of the price that it is
## nought; and in the middle of that one everything is as usual.
const DIALS := [
	["mercy", "Mercy", "How readily whatever hurts less is chosen, and how many are put to sleep before it begins", ["None", "Little", "Some", "A good deal", "All there is"]],
	["haste", "Haste", "How much of a hurry there is. What is done in a hurry goes wrong more often", ["All the time there is", "No hurry", "As they go", "In a hurry", "At a run"]],
	["price", "Price", "What is given for whoever is brought, against what is usual", ["Next to nothing", "Not much", "As usual", "Twice as much", "Three times"]],
]

var words := ""
var by := "name"
var no := 0  # whose page lies open
var page := {}
var grounds := ""
var form := false  # is form nine on the page?
var heard := -1  # what has been stamped on it: 1 granted, 0 noted
var _heard_t := 0.0
var _map: Control
var _run := 0.0
var _dots := 0.0
var _pull := 0.0  # how far down the chain of the hooter is
var _asked := false
var _under := {}  # where a dial is that somebody has hold of, until they let go of it
var _loose := {}  # those that go by themselves again


func begin(o: Dictionary) -> void:
	keeps = "desk"
	lot = o.get("lot", Vector2i.ZERO)
	_glass_for(FACE)
	_close = true
	_map = Drawing.new()
	add_child(_map)
	_look()
	if int(o.get("no", 0)) > 0:
		_open(int(o["no"]))
	if o.has("words"):
		words = String(o["words"])
		by = String(o.get("by", "name"))
		if o.get("turn", false):
			_ask()


func _look() -> void:
	d = world.works_tally(lot)
	house = int(d.get("house", 0))
	var s := _search()
	if s.get("done", false) and _asked:
		_asked = false
		var v: Array = s["found"]
		game.sound("ding" if not v.is_empty() else "thud", 0.6)
		if v.size() == 1:
			_open(int(v[0]["lot"]))
	if no > 0:
		page = world.works_card(lot, no)
	var id := int(page.get("id", 0))
	_sit(id if id > 0 and page.get("still", "") not in ["ended", "went"] else 0, 0.3)
	if _map:
		_map.lot = lot
		_map.mark = int(page.get("tok", 0))


func _search() -> Dictionary:
	return d.get("search", {})


func _open(n: int) -> void:
	no = n
	form = false
	heard = -1
	grounds = ""
	page = world.works_card(lot, no)
	game.sound("page", 0.4)
	if page.is_empty():
		_came("There is no page any more that has that number on it.", "")
		no = 0


func key(e: InputEventKey) -> bool:
	if e.pressed and typing() and e.keycode in [KEY_TAB, KEY_UP, KEY_DOWN]:
		_done_writing()
		return super(e) if e.keycode != KEY_TAB else true
	return super(e)


## The pen is put down, and lies where one has written.
func _done_writing() -> void:
	if not typing():
		return
	var f: LineEdit = _fields["who"]
	f.release_focus()
	_by_keys = true
	pointer = f.position + f.size * 0.5


func _ask() -> void:
	_done_writing()
	if _came(world.works_search(lot, words, by), "rattle", ""):
		_asked = true
		_run = 0.0
		no = 0
		page = {}


func _process(dt: float) -> void:
	super(dt)
	_run += dt
	_heard_t += dt
	_pull = move_toward(_pull, 0.0, dt * 1.2)
	_dots -= dt
	if _dots <= 0.0 and _map:
		_dots = 0.25
		_map.seen(world.works_dots(lot))


func paint() -> void:
	dim(0.40)
	var r := middle(1260, 740)
	var q := sheet(r, UI.fit(UI.cut(d.get("name", "The counting-house")), 15, "title", 420.0), "atlas", "lamp_ice" if _asked else "lamp")
	if d.is_empty() or not d.has("floors"):
		_map.visible = false
		nothing(q, "door", "There is no works here.")
		return
	_map.visible = true
	_purse(Rect2(q.end.x - 170, q.position.y + 3, 170, 36), d.get("coins", 0.0))
	var c: Dictionary = d.get("clerk", {})
	UI.text(self, Vector2(q.position.x + 2, q.position.y + 27), ("%s runs the wall, and has no choice." % c["name"]) if not c.is_empty() else "Nobody runs the wall just now.", 15, SUB, "text", 0, 520.0)
	var b := Rect2(q.position + Vector2(-6, 46), q.size - Vector2(-12, 50))
	Iron.slab(self, b, house)
	b = b.grow(-13.0)
	_wall(Rect2(b.position, Vector2(LEFT, b.size.y)))
	_drawing(Rect2(b.position.x + LEFT + 14.0, b.position.y, b.size.x - LEFT - RIGHT - 28.0, b.size.y))
	var z := Rect2(b.end.x - RIGHT, b.position.y, RIGHT, b.size.y)
	if form:
		_nine(z)
	else:
		_page(z)


# ------------------------------------------------------------- the wall of drums

func _wall(r: Rect2) -> void:
	var s := _search()
	var busy: bool = _asked or not s.is_empty() and not s.get("done", true)
	# ---- by what it is turned
	var v: Array = d.get("by", [])
	var w := (r.size.x - 6.0) * 0.5
	for i in v.size():
		var id: String = v[i]["id"]
		var b := Rect2(r.position.x + (i % 2) * (w + 6.0), r.position.y + (i / 2) * 32.0, w, 27.0)
		Iron.label(self, b, v[i]["text"], house, by == id, busy, 13, 1)
		hot("by" + id, b, func(): by = id; game.sound("tick", 0.4))
	var y := r.position.y + 70.0
	# (whoever has only keys goes to it like to anything else, writes, and goes on from there with the arrows)
	hot("line", Rect2(r.position.x, y, r.size.x - 98.0, 36.0), func(): write_in("who"))
	field("who", Rect2(r.position.x, y, r.size.x - 98.0, 36.0), words, func(t: String): words = t, {"name": "A name, or half of one", "number": "The number on the ticket", "looks": "Red, no left arm, a nursemaid", "whose": "Whoever signed for them"}.get(by, ""), false, _ask)
	button("turn", Rect2(r.end.x - 92.0, y, 92.0, 36.0), "Turn", _ask, {"tone": "amber", "off": busy, "tip": "It is turning. One question after the other." if busy else ""})
	y += 43.0
	# (whoever one might be looking for: for whoever has no letters under their hand)
	var after: PackedStringArray = d.get("after", PackedStringArray())
	if words == "" and not after.is_empty() and not busy:
		var ax := r.position.x
		for i in after.size():
			var wide := UI.width(after[i], 14, "label") + 22.0
			if ax + wide > r.end.x:
				break
			button("after%d" % i, Rect2(ax, y, wide, 25.0), after[i], func(): by = "name"; words = after[i]; _ask(), {"size": 14, "tone": "metal"})
			ax += wide + 5.0
		y += 31.0
	# ---- the drums
	var n := 13
	var px := (r.size.x - 4.0) / n / 0.70
	var k := 0.0 if busy else 1.0
	var show_ := String(s.get("words", "")) if busy or not s.is_empty() else ""
	var found: Array = s.get("found", [])
	if s.get("done", false):
		show_ = String(found[0]["name"]) if not found.is_empty() else "nobody"
	for i in 2:
		var t := show_.substr(i * n, n) if i == 0 else (Iron.spaced(int(found[0]["lot"])) if s.get("done", false) and not found.is_empty() else "")
		Iron.drums(self, Vector2(r.position.x, y + i * (px + 6.0)), t, n, px, house, k, _run, i * 5 + 1)
	y += 2.0 * (px + 6.0) + 3.0
	var why: String = s.get("why", "")
	if busy:
		var long := float(s.get("long", 0.0))
		UI.thread(self, Rect2(r.position.x, y, r.size.x, 7.0), clampf(float(s.get("t", 0.0)) / maxf(long * 0.75, 0.1), 0.0, 1.0) if long > 0.0 else 0.0, UI.AMBER)
		UI.text(self, Vector2(r.position.x + 1, y + 26), why if why != "" else ("It runs through all of them." if long > 0.0 else "It has something else to finish first."), 14, UI.AMBER if why != "" else UI.DIM, "text", 0, r.size.x)
	y += 34.0 if busy else 4.0
	# ---- whom it has come to
	var low := r.end.y - 176.0
	var g := UI.panel(self, Rect2(r.position.x, y, r.size.x, low - y - 8.0), "Whom it has come to" if s.get("done", false) else "The clerk")
	if s.get("done", false) and not found.is_empty():
		rows("found", g.grow(-2.0), found.size(), 50.0, func(i: int, b: Rect2):
			var f: Dictionary = found[i]
			var kk := "found%d" % i
			var on: bool = int(f["lot"]) == no
			var gone: bool = f["still"] in ["ended", "went"]
			var l := _line(b, not gone, warm(kk) > 0.3 or on)
			if on:
				draw_rect(Rect2(l.position, Vector2(3, l.size.y)), UI.AMBER)
			var e := _cell(l)
			DroidCard.picture(self, e.grow(-2.0), f, world, 0.28 if gone else (1.0 if f["on"] else 0.55))
			UI.text(self, Vector2(e.end.x + 9, l.position.y + 18), f["name"], 15, NAME if not gone else PALE, "label", 0, l.end.x - e.end.x - 84.0)
			UI.text(self, Vector2(l.end.x - 7.0, l.position.y + 18), Iron.spaced(int(f["lot"])), 13, SUB, "mono", 2)
			UI.text(self, Vector2(e.end.x + 9, l.position.y + 36), sentence(f["state"]), 13, SUB if not gone else PALE, "text", 0, l.end.x - e.end.x - 16.0)
			var full := UI.width(sentence(f["state"]), 13) > l.end.x - e.end.x - 16.0
			hot(kk, l, func(): _open(int(f["lot"])); _look(), sentence(f["state"]) + "." if full else ""))
	else:
		_clerk(g, s.get("done", false))
	_pulls(Rect2(r.position.x, low, r.size.x, r.end.y - low))


## The head in the collar, and what it has to say.
func _clerk(g: Rect2, none: bool) -> void:
	var c: Dictionary = d.get("clerk", {})
	var e := Rect2(g.position + Vector2(8, 8), Vector2(64, 64))
	if not c.is_empty():
		draw_rect(e, LINE_LOW)
		DroidCard.picture(self, e.grow(-3.0), c, world, 1.0 if c["on"] else 0.5)
	var say := String(c.get("say", ""))
	var t := "\u201c%s\u201d" % say if say != "" else ("Nobody of that sort has come over these scales." if none else "Whoever has come over the scales is somewhere in this wall.")
	para(Vector2(e.end.x + 12.0, g.position.y + 6.0), t, g.end.x - e.end.x - 22.0, 15, UI.CYAN if say != "" else UI.DIM, 6)
	_foot(Rect2(g.position.x + 8.0, e.end.y + 8.0, g.size.x - 16.0, 40.0))


## What there is to be pulled here: the wheel under the board, the hooter, the books, and the mains.
func _pulls(r: Rect2) -> void:
	var m := _iron()
	var due := float(d.get("due", 0.0))
	var done := float(d.get("done", 0.0))
	UI.emboss(self, r.position + Vector2(2, 14), "This shift, in kilos", 14, 0, -1.0, m["edge"].lightened(0.25), "label")
	var x := r.position.x + Iron.wheels(self, r.position + Vector2(0, 21), done, 4, 24.0, house, UI.GLOW if done >= due else Color.TRANSPARENT) + 7.0
	UI.emboss(self, Vector2(x, r.position.y + 42), "of", 14, 0, -1.0, m["edge"].lightened(0.2), "label")
	x += 20.0 + Iron.wheels(self, Vector2(x + 20.0, r.position.y + 21), due, 4, 24.0, house)
	var more := int(d.get("more", 0))
	knob("less", Vector2(x + 22.0, r.position.y + 35), 12.0, "minus", func(): _came(world.works_quota(lot, more - 1), "clunk"), false, "Less is due")
	knob("more", Vector2(x + 50.0, r.position.y + 35), 12.0, "plus", func(): _came(world.works_quota(lot, more + 1), "clunk"), false, "More is due")
	for i in 5:
		draw_circle(Vector2(x + 72.0 + i * 9.0, r.position.y + 35), 3.0, UI.AMBER if (i - 2 == more) else Color(0, 0, 0, 0.6), true, -1.0, true)
	var y := r.position.y + 58.0
	button("hooter", Rect2(r.position.x, y, 112, 30), "The hooter", func():
		_pull = 1.0
		_came(world.works_hooter(lot), "steam", "Whoever chews has their dinner. Whoever is in the jaws waits until they have had it."), {"size": 14, "tip": "They are at their dinner." if d.get("dinner", false) else ""})
	button("books", Rect2(r.position.x + 118, y, 118, 30), "Close the books", func(): _came(world.works_books(lot), "page", "One has them on a sheet of paper."), {"size": 14})
	var all: bool = d.get("all_still", false)
	button("all", Rect2(r.position.x + 242, y, r.size.x - 242, 30), "All of it on" if all else "All of it off", func(): _came(world.works_floor(lot, 99, not all), "thud" if not all else "servo", "It goes on, all of it." if all else "All of it stands still, and whoever is in it hangs there."), {"size": 14, "tone": "red"})
	# ---- the mains
	y += 40.0
	var v: Array = d.get("mains", [])
	var w := (r.size.x + 4.0) / maxf(v.size(), 1.0)
	for i in v.size():
		var q: Dictionary = v[i]
		var b := Rect2(r.position.x + i * w, y, w - 4.0, 34.0)
		var on: bool = q["on"]
		var k := "main%d" % i
		Iron.well(self, b.grow(-1.0), house)
		_knife(b, on, q["fixed"], warm(k))
		var t := UI.flow(q["name"], 11, w + 2.0, "label")
		for j in mini(t.size(), 3):
			UI.text(self, Vector2(b.get_center().x, y + 46.0 + j * 11.0), t[j], 11, m["edge"].lightened(0.3 if on else 0.0), "label", 1)
		hot(k, b, func(): _came(world.works_main(lot, i, on), "clunk", "%s: %s" % [sentence(q["name"]), "there is no current any more." if on else "there is current again."]), sentence(q["name"]) + (": on" if on else ": off"))


## A switch with a blade.
func _knife(b: Rect2, on: bool, fixed: bool, h: float) -> void:
	var p := Vector2(b.get_center().x, b.end.y - 9.0)
	for y: float in [b.position.y + 9.0, b.end.y - 9.0]:
		draw_circle(Vector2(p.x, y), 3.4, Color("b5914c") if house == 0 else Color("8a8f9c"), true, -1.0, true)
	var way := Vector2(0, -1) if on else Vector2(0.86, -0.42)
	var e := p + way * 17.0
	draw_line(p, e, Color("c98d4a") if not fixed else Color("55585e"), 4.0, true)
	draw_circle(e + way * 3.0, 4.2 + h, Color("191a1e") if not on else (Color("d23a30") if house == 1 else Color("2a2620")), true, -1.0, true)
	if on and not fixed:
		draw_circle(Vector2(p.x, b.position.y + 9.0), 2.0, Color(0.7, 0.95, 1.0, 0.8), true, -1.0, true)


# ------------------------------------------------------------- the drawing

func _drawing(r: Rect2) -> void:
	_dials(Rect2(r.position.x, r.end.y - 72.0, r.size.x, 72.0))
	r.size.y -= 79.0
	UI.glass(self, r)
	var g := r.grow(-4.0)
	_map.arrange(world, house, g)
	var at := mouse - g.position
	_map.over = _map.floor_at(at) if _down != "field" else 99
	for f: Dictionary in d.get("floors", []):
		var n := int(f["floor"])
		var p: Vector2 = g.position + _map.put(Vector3(1.0, n, 36.0))
		var still: bool = f["still"]
		var k := "floor%d" % n
		var t := sentence(f["name"])
		var w := UI.width(t, 13, "label") + 16.0
		var b := UI.snap(Rect2(g.position.x + 3.0, p.y - 15.0, w, 19.0))
		draw_rect(b, Color("3a0c12") if still else Color(0.0, 0.11, 0.09, 0.86))
		UI.frame(self, b, Color(UI.RED if still else UI.ICE, 0.35 + 0.6 * warm(k)), 1.0)
		UI.text(self, b.position + Vector2(8, 14), t, 13, Color("ff9aa0") if still else (UI.GLOW if warm(k) > 0.3 else UI.TEXT), "label")
		hot(k, b, func(): _came(world.works_floor(lot, n, not still), "thud" if not still else "servo", ("%s goes on." if still else "%s stands still.") % t), ("Let %s go on" if still else "Stop %s") % f["name"])
	# ---- what one has one's hand on
	var i: int = _map.post_at(at)
	if i >= 0:
		var q: Dictionary = _map.plan["posts"][i]
		var kept: PackedInt32Array = _map.now.get("kept", PackedInt32Array())
		var t := sentence(q["name"])
		if i < kept.size() and kept[i] > 0:
			t += ": %d" % kept[i]
		var p: Vector2 = g.position + _map.put(q["at"]) + Vector2(10, -8)
		var w := UI.width(t, 13) + 14.0
		p.x = minf(p.x, g.end.x - w - 3.0)
		draw_rect(Rect2(p, Vector2(w, 19)), Color(0, 0, 0, 0.88))
		UI.text(self, p + Vector2(7, 14), t, 13, UI.ICE)
	# ---- how many of them there are, by what they are
	var v: PackedFloat32Array = _map.now.get("dots", PackedFloat32Array())
	var n := [0, 0, 0, 0, 0, 0]
	for j in v.size() / 5:
		n[clampi(int(v[j * 5 + 3]), 0, 5)] += 1
	var y := g.end.y - 7.0
	var x := g.end.x - 8.0
	for q: Array in [[5, "metal"], [4, "cubes"], [3, "parts"], [2, "off"], [1, "awake"]]:
		var t := "%d %s" % [n[q[0]], q[1]]
		UI.text(self, Vector2(x, y), t, 12, Color(Drawing.DOTS[q[0]], 0.95), "label", 2)
		x -= UI.width(t, 12, "label") + 12.0


# ------------------------------------------------------------- the dials

## Behind a pane, and the pane is locked for everybody but whoever has the say there. (Who that is, and what they are told who is not, is the library's business: `works_dial`.)
func _dials(r: Rect2) -> void:
	var m := _iron()
	Iron.well(self, r, house, Color("0b0b0e"))
	var mine: bool = d.get("mine", false)
	var w := r.size.x / DIALS.size()
	for i in DIALS.size():
		var id := "dial%d" % i
		var q: Array = DIALS[i]
		var p := Vector2(r.position.x + w * i + 33.0, r.get_center().y)
		if _down == id and not _by_keys and mouse.distance_to(_down_at) > 2.0:
			var to := Iron.turned(p, mouse)
			if roundi(to * 4.0) != roundi(float(_under.get(i, _stands(i))) * 4.0):
				game.sound("tick", 0.4)
			_under[i] = to
		elif _under.has(i):
			var to: float = _under[i]
			_under.erase(i)
			_turns(i, to)
		var v: float = _under.get(i, _stands(i))
		Iron.dial(self, p, 24.0, v, house, warm(id) if mine else 0.0)
		var x := p.x + 33.0
		var long := r.position.x + w * (i + 1) - x - 3.0
		UI.emboss(self, Vector2(x, r.position.y + 25.0), q[1], 14, 0, long, m["edge"].lightened(0.35 if mine else 0.1), "label")
		var says: PackedStringArray = UI.flow("By itself" if _loose.get(i, false) and not _under.has(i) else q[3][clampi(roundi(v * 4.0), 0, 4)], 12, long)
		for j in mini(says.size(), 2):
			UI.text(self, Vector2(x, r.position.y + 42.0 + j * 14.0), says[j], 12, UI.GLOW if mine else UI.DIM)
		hot(id, Rect2(r.position.x + w * i, r.position.y, w, r.size.y), _notch.bind(i) if _by_keys or not mine else Callable(),
			("%s. Drag it, or roll it; the other button lets go of it" % q[2]) if mine else "The glass is locked. That is for whoever has the say here", _lets_go.bind(i))
	if not mine:
		# (a pane, a light on it, and a keyhole)
		draw_rect(r, Color(0.62, 0.80, 0.86, 0.10))
		for k in 3:
			var x := r.position.x + r.size.x * (0.30 + 0.05 * k)
			draw_line(Vector2(x + 26.0, r.position.y + 1.0), Vector2(x, r.end.y - 1.0), Color(1, 1, 1, 0.07), 5.0 - k, true)
		var h := Vector2(r.end.x - 10.0, r.position.y + 11.0)
		draw_circle(h, 6.0, m["edge"].darkened(0.2), true, -1.0, true)
		draw_circle(h - Vector2(0, 1.2), 1.7, Color.BLACK, true, -1.0, true)
		draw_line(h, h + Vector2(0, 3.4), Color.BLACK, 1.6, true)


## Where the hand of one of them stands, from the left foot (0) round to the right (1).
func _stands(i: int) -> float:
	var v := float(d.get(DIALS[i][0], 0.0))
	if DIALS[i][0] == "price":
		v = (v - 0.2) / 1.6 if v < 1.0 else 0.5 + (v - 1.0) / 4.0
	return clampf(v, 0.0, 1.0)


func _turns(i: int, to: float) -> void:
	var v := to
	if DIALS[i][0] == "price":
		v = 0.2 + 1.6 * to if to < 0.5 else 1.0 + 4.0 * (to - 0.5)
	if _came(world.works_dial(lot, DIALS[i][0], v), "tick", "%s: %s." % [DIALS[i][1], String(DIALS[i][3][clampi(roundi(to * 4.0), 0, 4)]).to_lower()]):
		_loose.erase(i)


## Whoever has no mouse turns it a notch further every time; and past the last one it goes by the town and by the hour again.
func _notch(i: int) -> void:
	var to := 0 if _loose.get(i, false) else roundi(_stands(i) * 4.0) + 1
	if to > 4:
		_lets_go(i)
	else:
		_turns(i, to / 4.0)


func _lets_go(i: int) -> void:
	_under.erase(i)
	if _came(world.works_dial(lot, DIALS[i][0], -1.0), "tick", "%s goes by itself again." % DIALS[i][1]):
		_loose[i] = true


## A notch for each click of the wheel over it.
func wheel(i: int) -> void:
	if over.begins_with("dial"):
		var n := int(over.substr(4))
		_turns(n, clampf((roundf(_stands(n) * 4.0) - i) / 4.0, 0.0, 1.0))


# ------------------------------------------------------------- somebody's page

func _page(r: Rect2) -> void:
	Iron.sheet(self, r, house, 0)
	var ink: Color = _iron()["print"]
	var x := r.position.x + 20.0
	var w := r.size.x - 40.0
	if page.is_empty():
		UI.text(self, r.position + Vector2(20, 40), "No page lies open", 18, ink, "title")
		var y := r.position.y + 54.0
		for s in ["Everybody who comes over the scales has one: a number, a name, a weight, and what has been done.", "It is kept for the house's own good, and not for theirs."]:
			for l in UI.flow(s, 15, w):
				y += 20.0
				UI.text(self, Vector2(x, y), l, 15, Color(ink, 0.8))
			y += 8.0
		return
	# ---- who
	var gone: bool = page["still"] in ["ended", "went"]
	var f := UI.snap(Rect2(r.position + Vector2(18, 18), FACE))
	Iron.well(self, f, house)
	if _there and not gone:
		_behind_glass(f, "")
	else:
		UI.ramp(self, f, Color("1b1f22"), Color("0a0b0d"))
		DroidCard.picture(self, f.grow(-8.0), page, world, 0.35 if gone else (1.0 if page["on"] else 0.55))
	var tx := f.end.x + 14.0
	UI.text(self, Vector2(tx, f.position.y + 22), page["name"], 24, ink, "title", 0, r.end.x - tx - 18.0)
	Iron.wheels(self, Vector2(tx, f.position.y + 32), float(no), 6, 23.0, house)
	var k := UI.snap(Rect2(tx + 106.0, f.position.y + 32.0, 27.0, 27.0))
	draw_rect(k, Iron.ROUTE)
	UI.text(self, Vector2(k.get_center().x, k.end.y - 6.0), page["letter"], 20, Color("120e04"), "head", 1)
	UI.text(self, Vector2(k.end.x + 8.0, k.position.y + 18), page["means"], 14, ink, "text", 0, r.end.x - k.end.x - 24.0)
	var sy := f.position.y + 66.0
	for l in UI.flow(sentence(page["state"]) + ".", 14, r.end.x - tx - 18.0).slice(0, 3):
		sy += 17.0
		UI.text(self, Vector2(tx, sy), l, 14, Iron.SEALING if gone else ink)
	var y := f.end.y + 10.0
	# ---- how they came, and what has been done
	var by_ := String(page["by"])
	UI.text(self, Vector2(x, y + 13), "Signed for by %s: %s" % [by_ if by_ != "" else "nobody", String(page["why"]) if page["why"] != "" else "no reason given"], 14, Color(ink, 0.85), "text", 0, w)
	y += 20.0
	UI.hair(self, Rect2(x, y, w, 1.2), Color(ink, 0.55))
	y += 3.0
	var steps: Array = page["steps"]
	for s: Dictionary in steps.slice(maxi(steps.size() - 6, 0)):
		UI.text(self, Vector2(x, y + 15), _ago(s["days"]), 13, Color(ink, 0.6), "text", 0, 94.0)
		UI.text(self, Vector2(x + 98, y + 15), sentence(s["text"]), 14, ink, "text", 0, w - 98.0)
		y += 18.5
	y += 6.0
	# ---- what comes next
	var next: Array = page["next"]
	if not gone:
		UI.text(self, Vector2(x, y + 14), "What comes next", 14, ink, "title")
		y += 18.0
		if next.is_empty():
			UI.text(self, Vector2(x, y + 14), "Nothing, until somebody asks for them.", 14, Color(ink, 0.8), "text", 0, w)
			y += 19.0
		for s: Dictionary in next.slice(0, 5):
			UI.text(self, Vector2(x, y + 14), _in(s["secs"]), 13, Color(ink, 0.6), "text", 0, 94.0)
			UI.text(self, Vector2(x + 98, y + 14), sentence(s["name"]), 14, Iron.SEALING if s["last"] and int(s["floor"]) < 0 else ink, "text", 0, w - 98.0)
			y += 18.5
	# ---- and where the rest of them is
	var rest: Array = page["rest"]
	if not rest.is_empty():
		y += 6.0
		UI.text(self, Vector2(x, y + 14), "The rest of %s" % page["name"], 14, ink, "title", 0, w)
		y += 18.0
		for s: Dictionary in rest.slice(0, 4):
			UI.text(self, Vector2(x, y + 14), sentence(s["part"]), 13, Color(ink, 0.7), "text", 0, 94.0)
			UI.text(self, Vector2(x + 98, y + 14), s["where"], 14, ink, "text", 0, w - 98.0)
			y += 18.5
	_what_to_do(Rect2(x, r.end.y - 122.0, w, 108.0), gone)


func _what_to_do(r: Rect2, gone: bool) -> void:
	var ink: Color = _iron()["print"]
	UI.hair(self, Rect2(r.position.x, r.position.y - 4.0, r.size.x, 1.2), Color(ink, 0.55))
	var words_ := said
	if words_ != "":
		var v := UI.flow(words_, 14, r.size.x)
		for i in mini(v.size(), 2):
			UI.text(self, r.position + Vector2(0, 13.0 + i * 16.0), v[i], 14, Iron.SEALING if bad else PEN)
	elif not gone:
		var kept := float(page["kept"])
		UI.text(self, r.position + Vector2(0, 14), "Kept for %s yet." % ("a day" if kept < 1.5 else "%d days" % roundi(kept)) if kept > 0.05 else "Nobody is keeping them.", 14, Color(ink, 0.8), "text", 0, r.size.x)
	var y := r.position.y + 34.0
	var costs: float = page["costs"]
	var whole: float = page["whole"]
	var coins: float = d.get("coins", 0.0)
	var half := (r.size.x - 8.0) * 0.5
	button("back", Rect2(r.position.x, y, half if whole > 0.0 else r.size.x, 34), "Have them back, %s" % _coins(costs) if costs >= 0.0 else "Not to be had", func(): _back(false), {"size": 14, "tone": "amber", "off": costs < 0.0 or coins < costs, "tip": "You have not got that." if costs >= 0.0 and coins < costs else ""})
	if whole > 0.0:
		button("whole", Rect2(r.position.x + half + 8.0, y, half, 34), "Put together, %s" % _coins(whole), func(): _back(true), {"size": 14, "off": coins < whole, "tip": "On whatever there is on the pegs that would do. It is not all theirs." if coins >= whole else "You have not got that."})
	y += 40.0
	button("nine", Rect2(r.position.x, y, half, 32), "Form 9", func(): form = true; heard = -1; grounds = ""; said = ""; game.sound("page", 0.5), {"size": 14, "emblem": "letter", "off": int(page["tok"]) == 0, "tip": "There is nothing to object to any more." if int(page["tok"]) == 0 else "An objection, in triplicate"})
	button("tip", Rect2(r.position.x + half + 8.0, y, half, 32), "An envelope, %s" % _coins(5.0), func(): _came(world.works_tip(lot, no, 5.0), "page", "It has been taken. Nobody has said what for."), {"size": 14, "off": not page["on"] or int(page["tok"]) == 0 or coins < 5.0, "tip": "For whoever sees to it that they are off first. It is not on the board."})


func _back(whole: bool) -> void:
	var a: Dictionary = world.works_have_back(lot, no, whole)
	_came(a.get("word", ""), "coin", a.get("said", ""))


# ------------------------------------------------------------- form nine

func _nine(r: Rect2) -> void:
	Iron.sheet(self, r, house, 2)
	var ink: Color = _iron()["print"]
	var x := r.position.x + 24.0
	var w := r.size.x - 48.0
	UI.text(self, Vector2(x, r.position.y + 36), "FORM 9", 24, ink, "title")
	UI.text(self, Vector2(r.end.x - 24.0, r.position.y + 36), "in triplicate", 13, Color(ink, 0.75), "text", 2)
	UI.text(self, Vector2(x, r.position.y + 57), "Objection to what is being done, or is to be done", 14, Color(ink, 0.85), "text", 0, w)
	UI.hair(self, Rect2(x, r.position.y + 66, w, 1.6), Color(ink, 0.7))
	var y := r.position.y + 78.0
	for q: Array in [["Name", page.get("name", "")], ["Number", Iron.spaced(no)]]:
		UI.text(self, Vector2(x, y + 20), q[0], 14, Color(ink, 0.8), "label")
		UI.text(self, Vector2(x + 84, y + 21), q[1], 23, PEN, "hand", 0, w - 88.0)
		UI.hair(self, Rect2(x + 84, y + 27, w - 84, 1.0), Color(ink, 0.45))
		y += 36.0
	UI.text(self, Vector2(x, y + 20), "Grounds. One only", 14, Color(ink, 0.8), "label")
	y += 28.0
	for q: Dictionary in d.get("grounds", []):
		var id: String = q["id"]
		var b := Rect2(x + 4.0, y, w - 8.0, 27.0)
		Iron.box(self, Rect2(b.position + Vector2(1, 5), Vector2(17, 17)), grounds == id, house, warm("ground" + id))
		UI.text(self, b.position + Vector2(30, 19), q["text"], 16, Color(ink, 1.0 if grounds == id else 0.85), "text", 0, b.size.x - 34.0)
		if heard < 0:
			hot("ground" + id, b, func(): grounds = id; game.sound("page", 0.25))
		y += 28.0
	y += 10.0
	var v := UI.flow("It is read out to them, by wire, where they hang. They may say something. The third copy is for whoever asks; nobody has ever asked for it.", 14, w)
	for i in v.size():
		UI.text(self, Vector2(x, y + 14.0 + i * 18.0), v[i], 14, Color(ink, 0.75))
	if heard >= 0:
		Iron.stamp(self, Vector2(r.get_center().x + 10.0, y + 104.0), "GRANTED" if heard == 1 else "NOTED", 46, Iron.SEALING if heard == 1 else Color("4a3a6a"), -0.13, clampf(_heard_t / 0.35, 0.0, 1.0))
		var t := "It is stopped for three days. After that it is as it was." if heard == 1 else "It has been noted that somebody objects. That is a no."
		var u := UI.flow(t, 15, w)
		for i in u.size():
			UI.text(self, Vector2(x, r.end.y - 92.0 + i * 19.0), u[i], 15, ink)
	elif said != "":
		var u := UI.flow(said, 15, w)
		for i in mini(u.size(), 3):
			UI.text(self, Vector2(x, r.end.y - 92.0 + i * 19.0), u[i], 15, Iron.SEALING if bad else PEN)
	button("away", Rect2(x, r.end.y - 48.0, 130, 34), "Back to the page", func(): form = false; said = "", {"size": 14})
	button("sign", Rect2(r.end.x - 24.0 - 170.0, r.end.y - 48.0, 170, 34), "Hand it in", _hand_in, {"size": 15, "emblem": "tick", "tone": "amber", "off": grounds == "" or heard >= 0, "tip": "It wants grounds. 'No grounds' is allowed." if grounds == "" else ""})


func _hand_in() -> void:
	var a: Dictionary = world.works_form9(lot, no, grounds)
	if not _came(a.get("word", ""), "thud"):
		return
	heard = 1 if a["granted"] else 0
	_heard_t = 0.0


# ------------------------------------------------------------- when

func _in(s: float) -> String:
	if s < 4.0:
		return "now"
	if s < 55.0:
		return "in %d seconds" % int(roundf(s / 5.0) * 5.0)
	if s < 90.0:
		return "in a minute"
	return "in %d minutes" % roundi(s / 60.0)


func _ago(days_: float) -> String:
	if days_ < 0.02:
		return "just now"
	if days_ < 0.5:
		return "%d hours ago" % maxi(roundi(days_ * 24.0), 1) if days_ * 24.0 >= 1.5 else "an hour ago"
	if days_ < 1.5:
		return "yesterday" if days_ > 0.8 else "today"
	return "%d days ago" % roundi(days_)


func _leaf_by(i: int) -> void:
	var v: Array = _search().get("found", [])
	if v.is_empty():
		return
	var at := v.find_custom(func(f): return int(f["lot"]) == no)
	_open(int(v[posmod(at + i, v.size())]["lot"]))
	_look()
