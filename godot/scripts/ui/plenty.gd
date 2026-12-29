class_name Plenty
extends RefCounted
## Everything there is, sorted: the first page of the bag in creative mode. Along the top somewhere to write what one is looking
## for, under that a key for every sort of thing, and then a rack with whatever there is of it: a press for a stack, the other button
## for one, or dragged to wherever it is wanted.
##
## What comes in many ways has one place there and a corner folded over: a rifle, somebody's left arm, a hat, a chair. Behind it is a
## drawer, where one says whose, how good and what like, as at the overseer's bench (`arms_bench.gd`), or leaves it to chance.
## What is sorted where is said in `life/plenty.rs`, and handed over by `plenty_laid` in `bloom_godot/src/plenty.rs`. It keeps its own
## things and paints on the window it is given (`bag.gd`).

const GoodCard := preload("res://scripts/ui/good_card.gd")  # of what somebody has been made into
const COLS := 7
const GAP := 2.0
const LIST := "plenty"  # what the rack is called, for the keys that turn it
const BOX := "plenty"  # and as a box one carries something out of
const KEY := 18.5  # how high the key of a sort is
const PAD := 22.0  # and how much wider than the word on it
const THREAD := Color("0b4b3a")  # round each place

# one finds it as one has left it
static var at := 0  # which sort
static var row := -1  # whose drawer is open, if any is
static var ask := PackedInt32Array([0, 0, 0, 0])
static var find := ""

var page: Screen
var sorts := []
var things := []  # what lies there
var lists := []  # and what it can be asked for by
var name := ""  # of whatever the drawer is full of
var says := ""  # and how much of it there is
var alike := true  # they are the same ones however often one looks
var dice := 0
var _flown := []  # what is on its way into the bag: the thing, from where, to which place, and for how long


## Can the library that is there do this at all? (One that was built before these scripts would stop the whole window.)
static func there(world: Object) -> bool:
	return world.has_method("plenty_laid")


func begin(p: Screen) -> void:
	page = p
	sorts = BloomWorld.plenty_sorts()
	at = clampi(at, 0, maxi(sorts.size() - 1, 0))
	look()


## What lies there now.
func look() -> void:
	var o := {"sort": at}
	if find.strip_edges() != "":
		o = {"find": find}
	elif row >= 0:
		o.merge({"row": row, "ask": ask, "seed": dice})
	var d: Dictionary = page.world.plenty_laid(o)
	things = d.get("things", [])
	lists = d.get("lists", [])
	name = d.get("name", "")
	says = d.get("says", "")
	alike = d.get("alike", true)
	if row >= 0 and d.has("ask"):
		# (as much of it as can be had)
		ask = d["ask"]


## To a sort, from the top of it.
func turn(i: int) -> void:
	at = i
	row = -1
	find = ""
	page.roll_to(LIST, 0)
	look()


## Behind one of them, with as much asked for already as stands on it.
func open(s: Dictionary) -> void:
	at = s["sort"]
	row = s["row"]
	ask = s["ask"]
	find = ""
	page.roll_to(LIST, 0)
	look()


func seek(words: String) -> void:
	find = words
	row = -1
	page.roll_to(LIST, 0)
	look()


func want(i: int, l: Dictionary) -> void:
	ask[l["at"]] = l["of"][i - 1][0] if i > 0 else 0
	page.roll_to(LIST, 0)
	look()


## The same again, and others of them.
func deal() -> void:
	dice = randi() & 0xffffff
	page.game.sound("leaves", 0.4)
	look()


# ------------------------------------------------------------- having it

## Into the bag with it: `n` of them, or a whole stack with 0; to a certain place, or wherever there is room.
func take(s: Dictionary, n := 0, to := -1, from := Rect2()) -> int:
	var d: Dictionary = page.world.plenty_take(s["laid"], n, to)
	if d["word"] != "":
		page.game.hud.toast(d["word"], "warn", "box")
		page.game.sound("click", 0.4)
		return -1
	page.game.sound("coin" if d["at"] < 0 else "pop", 0.5)
	if from.has_area() and d["at"] >= 0:
		_flown.append([s, from, int(d["at"]), 0.0])
	page.stale()
	return d["at"]


func press(i: int) -> void:
	if i >= things.size():
		return
	if things[i].has("deep"):
		open(things[i])
	else:
		take(things[i], 0, -1, _seat(i))


## The other button: one of them. Of whatever there is a drawer of, any, as it comes.
func one(i: int) -> void:
	if i >= things.size():
		return
	var s: Dictionary = things[i]
	if s.has("deep"):
		var v: Array = page.world.plenty_laid({"sort": s["sort"], "row": s["row"], "ask": s["ask"], "seed": randi() & 0xffffff})["things"]
		if v.is_empty():
			return
		s = v.pick_random()
	take(s, 1, -1, _seat(i))


## Is that on the pointer which has come from here?
func carried() -> bool:
	return str(page.held.get("box", "")) == BOX


## It is let go over a place in the bag. With `few`, only one of them.
func put(i: int, few := false) -> void:
	take(page.held["item"], 1 if few else 0, i)
	page.held = {}


## Or over one's own body: then one has it on.
func put_on(slot: String) -> void:
	if page.held["item"]["kind"] == "clothing":
		var i := take(page.held["item"], 1)
		if i >= 0 and page.world.wear(1, slot, i):
			page.game.sound("leaves", 0.5)
	page.held = {}


## What one has carried here out of one's own bag goes back to where there is plenty of it.
func back() -> void:
	if page.world.plenty_back(page.held["i"], page.held["n"]):
		page.game.sound("swish", 0.5)
	else:
		page.game.hud.toast("That is not to be got rid of so easily.", "warn")
	page.held = {}
	page.stale()


## A number, while the pointer is on something: there it goes on the belt.
func key(e: InputEventKey) -> bool:
	if page.typing() or not page.over.begins_with("all:"):
		return false
	for i in 9:
		if e.is_action("slot%d" % (i + 1)):
			var k := int(page.over.get_slice(":", 1))
			if k < things.size():
				take(things[k], 0, i, _seat(k))
			return true
	return false


# ------------------------------------------------------------- what there is to see

var _rack := Rect2()  # where the things lie
var _px := 44.0
var _shown := []  # what the pointer is on, a word more about it, and how far down it lies


## Where the `i`th of them lies, as far as the rack has been turned.
func _seat(i: int) -> Rect2:
	var top: int = page._rolls.get(LIST, 0)
	return Rect2(_rack.position + Vector2(i % COLS, i / COLS - top) * (_px + GAP), Vector2(_px, _px))


## `r`: what there is of the glass for it. `whole`: the window, in whose side the keys are.
func paint(r: Rect2, whole: Rect2) -> void:
	var y := r.position.y
	_search(Rect2(r.position, Vector2(r.size.x, 32)))
	y = _keys(Rect2(r.position.x, y + 38.0, r.size.x, 0.0)) + 5.0
	if row >= 0 and find == "":
		y = _asks(Rect2(r.position.x, y, r.size.x, 0.0)) + 5.0
	var foot := r.end.y - 2.0
	_px = floorf((r.size.x - 16.0 - GAP * COLS) / COLS * UI.k) / UI.k
	var fit := maxi(int((foot - y) / (_px + GAP)), 1)
	_rack = Rect2(r.position.x + 1.0, y + 1.0, (_px + GAP) * COLS, fit * (_px + GAP))
	var lines := ceili(things.size() / float(COLS))
	_carry()
	_shown = []
	page.draw_rect(_rack.grow(1.0), Color("00120d"))
	page.rows(LIST, _rack, lines, _px + GAP, _line, false)
	if things.is_empty():
		page.para(_rack.position + Vector2(6, 4), "Nothing goes by that name." if find != "" else "There is nothing like that.", _rack.size.x - 12.0, 15, UI.DIM)
	_bar(Rect2(r.end.x - 12.0, _rack.position.y - 1.0, 12.0, _rack.size.y + 1.0), lines, fit)
	page.pager(LIST, whole, fit)
	if str(page.held.get("box", "")) == "me":
		# (whatever one brings along can stay)
		page.draw_rect(_rack.grow(1.0), Color(0.0, 0.03, 0.02, 0.72))
		var on := _rack.has_point(page.mouse)
		UI.brackets(page, _rack.grow(-8.0), UI.AMBER if on else UI.DIM, 22.0, 2.0)
		UI.emblem(page, _rack.get_center() - Vector2(0, 14), "bin", 54.0, 1.0 if on else 0.6)
		UI.text(page, _rack.get_center() + Vector2(0, 34), "Let go of it here, and it is gone", 15, UI.AMBER if on else UI.TEXT, "label", 1)
		page.hot("back/plenty", _rack, back)
	if not _shown.is_empty() and page._dropped == "":
		_beside(r.position.x - 14.0)


## What there is to say of whatever the pointer is on: to the left of the rack, where it covers none of the others.
func _beside(x: float) -> void:
	var s: Dictionary = _shown[0]
	var y: float = _shown[2] - 46.0
	if s.has("tone"):
		var mine: Variant = page._in_hand()
		var h := ArmsCard.card(null, Vector2.ZERO, s, page.world, mine, _shown[1])
		ArmsCard.card(page, Vector2(x - ArmsCard.WIDE, clampf(y, 10.0, maxf(page.size.y - h - 10.0, 10.0))), s, page.world, mine, _shown[1])
	elif DroidCard.is_part(s):
		var h := DroidCard.card(null, Vector2.ZERO, s, page.world, _shown[1])
		DroidCard.card(page, Vector2(x - DroidCard.WIDE, clampf(y, 10.0, maxf(page.size.y - h - 10.0, 10.0))), s, page.world, _shown[1])
	elif GoodCard.is_one(s):
		var h := GoodCard.card(null, Vector2.ZERO, s, _shown[1])
		GoodCard.card(page, Vector2(x - GoodCard.WIDE, clampf(y, 10.0, maxf(page.size.y - h - 10.0, 10.0))), s, _shown[1])
	else:
		# (it is as wide as its name wants it, and hangs to the right of a point)
		var wide := clampf(UI.width(String(s["name"]).to_upper(), 14, "head") + 90.0, 250.0, 420.0)
		UI.explain(page, Vector2(x - wide - 18.0, y), s, _shown[1])


func _search(f: Rect2) -> void:
	var on: bool = page.typing()
	page.draw_rect(f, UI.BLACK)
	UI.frame(page, f, UI.EDGE if on else Color("4a5557"), 1.0)
	var room := f
	if find != "":
		room.size.x -= 34.0
		var x := Rect2(f.end.x - 30.0, f.position.y + 3.0, 27.0, 26.0)
		UI.text(page, Vector2(x.position.x - 4.0, f.position.y + 21.0), str(things.size()), 13, UI.DIM, "label", 2)
		UI.icon(page, x.get_center(), "cross", 13.0, UI.ICE if page.warm("plenty clear") > 0.4 else UI.DIM)
		page.hot("plenty clear", x, seek.bind(""), "Clear")
		room.size.x -= UI.width(str(things.size()), 13, "label") + 4.0
	page.field("plenty find", room, find, seek, "Search everything...", false, Callable(), {"bare": true, "size": 15})


## A key for each sort, as many in a line as go there. Returns where they end.
func _keys(r: Rect2) -> float:
	var y := r.position.y
	for v: Array in _lines_of(r.size.x):
		var x := r.position.x
		for i: int in v[0]:
			var s: Dictionary = sorts[i]
			var word: String = String(s["name"]).to_upper()
			var b := UI.snap(Rect2(x, y, UI.width(word, 11, "label") + PAD + v[1], KEY))
			var k := "sort%d" % i
			var on: bool = i == at and find == ""
			var warm := page.warm(k) > 0.4
			page.draw_rect(b.grow(0.8), Color("04110d"))
			if on:
				UI.ramp(page, b, Color("1b8376"), Color("0b5a50"))
				UI.frame(page, b, Color("8fd8f2"), 1.2)
				_corner(b, 7.0, Color("8fd8f2"))
			else:
				UI.ramp(page, b, Color("005a45") if warm else Color("004a38"), Color("003f31") if warm else Color("003528"))
				UI.frame(page, b, Color("8fd8f2") if warm else Color("0f7459"), 1.0)
			UI.emblem(page, Vector2(b.position.x + 10.0, b.get_center().y), s["sign"], 15.0)
			UI.text(page, Vector2(b.position.x + 18.6, b.get_center().y + 4.0), word, 11, Color("e2fff6") if on else (Color("9ff5dc") if warm else Color("2fd3a4")), "label")
			page.hot(k, b, turn.bind(i), "%s: %s" % [s["name"], s["says"]])
			x += b.size.x + 2.5
		y += KEY + 2.5
	return y - 2.5


## Which of them stand in one line, and how much wider each is for the line to be full.
func _lines_of(wide: float) -> Array:
	var out := []
	var cur := []
	var x := 0.0
	for i in sorts.size():
		var w := UI.width(String(sorts[i]["name"]).to_upper(), 11, "label") + PAD
		if x + w > wide + 0.5:
			out.append([cur, (wide - x + 2.5) / cur.size()])
			cur = []
			x = 0.0
		cur.append(i)
		x += w + 2.5
	# (the last of them is not drawn out to the end)
	out.append([cur, minf((wide - x + 2.5) / maxi(cur.size(), 1), 6.0)])
	return out


## What the drawer is called, the way out of it, and what one can ask for. Returns where that ends.
func _asks(r: Rect2) -> float:
	var y := r.position.y
	page.button("plenty up", Rect2(r.position.x, y, 28, 23), "", turn.bind(at), {"icon": "back", "tip": "Back to %s" % sorts[at]["name"]})
	UI.lit(page, Vector2(r.position.x + 37.0, y + 16.6), UI.titled(name), 15, UI.GLOW, "label", 0, r.size.x - 130.0)
	var x := UI.width(UI.titled(name), 15, "label") + 47.0
	UI.text(page, Vector2(r.position.x + x, y + 16.4), says, 13, UI.DIM, "text", 0, r.size.x - x - (92.0 if not alike else 4.0))
	if not alike:
		page.button("plenty deal", Rect2(r.end.x - 84.0, y, 84, 23), "Others", deal, {"icon": "swap", "size": 13, "tip": "More of the same, and no two of them alike"})
	y += 27.0
	var n := lists.size()
	var cols := 2 if n in [2, 4] else 3
	var w := (r.size.x - (cols - 1) * 4.0) / cols
	for i in n:
		var l: Dictionary = lists[i]
		var words := [l["any"]] + Array(l["of"]).map(func(o): return UI.titled(o[1]))
		var is_at: int = Array(l["of"]).find_custom(func(o): return o[0] == ask[l["at"]]) + 1
		page.drop("plenty ask%d" % l["at"], Rect2(r.position.x + (i % cols) * (w + 4.0), y + (i / cols) * 27.0, w, 23), words, is_at, want.bind(l))
	return y + ceilf(n / float(cols)) * 27.0 - (4.0 if n > 0 else 0.0)


## One line of the rack.
func _line(i: int, b: Rect2) -> void:
	for c in COLS:
		var k := i * COLS + c
		var q := Rect2(b.position + Vector2(c * (_px + GAP), 0.0), Vector2(_px, _px))
		if k >= things.size():
			UI.frame(page, q, Color(THREAD, 0.35), 1.0)
			continue
		var s: Dictionary = things[k]
		var id := "all:%d" % k
		var warm := page.warm(id) > 0.3
		page.draw_rect(q, UI.CARD_LOW if warm else UI.BLACK)
		UI.stack(page, q, s, page.world)
		UI.frame(page, q, Color("8fd8f2") if warm else THREAD, 1.0)
		var tip := ""
		if s.has("deep"):
			_corner(q, 10.0, Color("8fd8f2") if warm else Color("2f9c7e"))
			tip = "%s: %s.\nClick to choose, right-click for one as it comes." % [UI.titled(s["called"]), s["deep"]]
		page.hot(id, q, press.bind(k), tip, one.bind(k))
		if page.over == id and tip == "" and page.held.is_empty():
			_shown = [s, "Click for %d of them, right-click for one." % s["max"] if s["max"] > 1 and s["max"] < 1000 else "", q.position.y]


## A corner folded over.
func _corner(b: Rect2, w: float, tone: Color) -> void:
	page.draw_colored_polygon(PackedVector2Array([b.end - Vector2(w, 0.6), b.end - Vector2(0.6, w), b.end - Vector2(0.6, 0.6)]), tone)


## How far down one is: arrows, and a grip that can be pulled.
func _bar(t: Rect2, lines: int, fit: int) -> void:
	var most := maxi(lines - fit, 0)
	var top: int = clampi(page._rolls.get(LIST, 0), 0, most)
	page.draw_rect(t, Color("00140f"))
	for v: Array in [["up", t.position.y, -1, top > 0], ["down", t.end.y - 12.0, 1, top < most]]:
		var b := Rect2(t.position.x, v[1], 12, 12)
		var id := "plenty " + String(v[0])
		page.draw_rect(b, Color("00513f") if v[3] and page.warm(id) > 0.4 else Color("00281f"))
		UI.icon(page, b.get_center(), v[0], 8.0, UI.GLOW if v[3] else Color("1f6f59"))
		if v[3]:
			page.hot(id, b, func(): page._rolls[LIST] = top + v[2])
	var way := Rect2(t.position.x, t.position.y + 13.0, 12, t.size.y - 26.0)
	var h := way.size.y if most == 0 else maxf(way.size.y * fit / lines, 22.0)
	var g := Rect2(way.position.x, way.position.y + ((way.size.y - h) * top / most if most > 0 else 0.0), 12, h)
	var held := page._down == "plenty bar"
	UI.ramp(page, g, Color("00745a") if held or page.warm("plenty bar") > 0.4 else Color("00583f"), Color("003a2c"))
	UI.frame(page, g, Color("0f7459") if most > 0 else Color("073f31"), 1.0)
	if most == 0:
		return
	page.hot("plenty bar", way, Callable())
	if held:
		page._rolls[LIST] = clampi(roundi((page.mouse.y - way.position.y - h * 0.5) / maxf(way.size.y - h, 1.0) * most), 0, most)


## Whatever a finger went down on goes along with it, once it has moved a little; and is where it was if it is let go over nothing.
func _carry() -> void:
	if carried():
		if page._down == "":
			# (the belt under the window is a rack like any other)
			var on: String = page.game.hud.under(page.mouse)
			if on.begins_with("belt"):
				put(int(on.substr(4)))
			page.held = {}
		return
	if page._down.begins_with("all:") and page.held.is_empty() and page.mouse.distance_to(page._down_at) > 9.0:
		var k := int(page._down.get_slice(":", 1))
		if k < things.size():
			var s: Dictionary = things[k].duplicate()
			page.held = {"box": BOX, "i": s["laid"], "n": s["max"] if s["max"] < 1000 else 100, "item": s, "new": true}
			page._down = "carried"
			page.game.sound("tick", 0.4)


## What is on its way, over everything else. `seat`: where a place in the bag is to be seen.
func fly(dt: float, seat: Callable) -> void:
	for f: Array in _flown:
		f[3] += dt / 0.22
		var to: Rect2 = seat.call(f[2])
		var t: float = clampf(f[3], 0.0, 1.0)
		if t < 1.0:
			var from: Rect2 = f[1]
			var e := t * t * (3.0 - 2.0 * t)
			UI.stack(page, Rect2(from.position.lerp(to.position, e) - Vector2(0, sin(t * PI) * 26.0), from.size.lerp(to.size, e)), f[0], page.world)
		else:
			# (there it is)
			UI.halo(page, to, Color(UI.GLOW, 0.5 * clampf(2.6 - f[3], 0.0, 1.0)), 7)
			UI.frame(page, to, Color(UI.GLOW, clampf(2.6 - f[3], 0.0, 1.0)), 1.5)
	_flown = _flown.filter(func(f): return f[3] < 2.6)
