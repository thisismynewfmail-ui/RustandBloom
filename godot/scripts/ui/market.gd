extends Screen
## Prices, businesses and houses: where money goes to work.

const TABS := [["Prices", "coin"], ["Businesses", "toolbox"], ["Houses", "homestead"], ["Yours", "jar3"]]
const FEW := 3  # how many goods are named as cheap, and as dear

var tab := 0
var d := {}
var cheap := []
var dear := []
var stake := 20.0
var word := ""
var _t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	tab = int(o.get("tab", 0))
	_look()


func _look() -> void:
	d = world.market()
	# what can be had, by how far it is from what it usually costs
	var v: Array = d.get("goods", []).filter(func(x: Dictionary): return x["stock"] >= 1.0 and x["usual"] > 0.01)
	v.sort_custom(func(a: Dictionary, b: Dictionary): return a["price"] / a["usual"] < b["price"] / b["usual"])
	cheap = v.slice(0, FEW)
	v.reverse()
	dear = v.slice(0, FEW)


func _process(dt: float) -> void:
	super(dt)
	_t += dt
	if _t > 1.0:
		_t = 0.0
		_look()


func paint() -> void:
	dim(0.35)
	var r := middle(1190, 700)
	# (its name must not reach down to the keys that turn the lists)
	var q := sheet(r, UI.fit(UI.cut("Money in %s" % d.get("town", "")), 15, "title", 390.0), "coin")
	r.position = q.position - Vector2(23, 24)
	q = Rect2(r.position + Vector2(22, 22), Vector2(r.size.x - 92, r.size.y - 46))
	tabs("t", Rect2(q.position + Vector2(0, 5), Vector2(q.size.x - 178, 34)), TABS, tab, func(i): tab = i; word = "")
	# the purse, in the same jar as on the console
	var coins: float = d.get("coins", 0.0)
	var c := Rect2(q.end.x - 170, q.position.y + 3, 170, 36)
	UI.plate(self, "cell", c)
	UI.emblem(self, c.position + Vector2(22, 18), "jar%d" % (0 if coins < 1.0 else (1 if coins < 40.0 else (2 if coins < 250.0 else 3))), 26.0)
	UI.lit(self, Vector2(c.end.x - 12, c.position.y + 24.5), _coins(coins), 18, UI.AMBER, "label", 2, 122)
	var foot := 46.0 if word != "" else 0.0
	var z := Rect2(q.position + Vector2(0, 50), q.size - Vector2(0, 50 + foot))
	match tab:
		0: _prices(z, r)
		1: _firms(z, r)
		2: _homes(z, r)
		3: _own(z, r)
	if word != "":
		var b := Rect2(q.position.x, q.end.y - 36, q.size.x, 36)
		UI.plate(self, "card_amber", b)
		UI.emblem(self, b.position + Vector2(20, 18), "warn", 19.0)
		UI.text(self, b.position + Vector2(38, 23.5), word, 16, Color("ffe2b0"), "text", 0, b.size.x - 48)


static func _coins(v: float) -> String:
	return ("¤%.2f" if absf(v) < 100000.0 else "¤%.0f") % v


## What a day brings in, or costs.
static func _daily(v: float) -> String:
	return "nothing" if absf(v) < 0.005 else "%s¤%.2f a day" % ["-" if v < 0.0 else "+", absf(v)]


## A line of green glass, as the recipes in the pack are: bright when something can be done with
## it, dark when not. Returns where it lies.
func _glass(b: Rect2, live := true, lit := false) -> Rect2:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 4.0)))
	draw_rect(b, (Color("005c46") if lit else Color("002e24")) if live else (Color("00281f") if lit else Color("001711")))
	return b


## The black square at the left of such a line.
func _well(b: Rect2, live := true) -> Rect2:
	var q := UI.snap(Rect2(b.position + Vector2(4, 4), Vector2(b.size.y - 8, b.size.y - 8)))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a") if live else Color("05281f"), 1.0)
	return q


## What stands in a column, over it: `p` is where it begins, or ends.
func _head(p: Vector2, s: String, sign_name: String, right := false) -> void:
	s = s.to_upper()
	var x := p.x - UI.width(s, 12, "label") - 20.0 if right else p.x
	UI.emblem(self, Vector2(x + 7, p.y - 4), sign_name, 14.0, 0.85)
	UI.text(self, Vector2(x + 20, p.y), s, 12, UI.DIM, "label")


## A strip over a list, with something worth knowing about it.
func _strip(c: Rect2, sign_name: String, s := "") -> Rect2:
	c = UI.snap(c)
	draw_rect(c, Color("00231b"))
	UI.emblem(self, c.position + Vector2(20, c.size.y * 0.5), sign_name, 20.0)
	if s != "":
		UI.text(self, c.position + Vector2(38, c.size.y * 0.5 + 5.0), s, 14, Color("5fa892"), "text", 0, c.size.x - 48)
	return c


func _prices(r: Rect2, whole: Rect2) -> void:
	var v: Array = d.get("goods", [])
	if v.is_empty():
		nothing(r, "coin", "There is no market out here.")
		return
	const SIDE := 336.0
	const ROW := 38.0
	var x0 := r.end.x - SIDE
	# (both columns end on the same line)
	var last := r.position.y + 21.0 + floorf((r.size.y - 21.0) / ROW) * ROW - 4.0
	var h := 34.0 + FEW * 34.0
	var low := last - h * 2.0 - 10.0
	_few(Rect2(x0, low, SIDE, h), "Cheap here", cheap)
	_few(Rect2(x0, last - h, SIDE, h), "Dear here", dear)
	var note := UI.flow("Prices follow what people used up yesterday and what was left on the shelves. Carry what is cheap here to wherever it is dear.", 14, SIDE - 34.0)
	low -= note.size() * 19.0 + 10.0
	UI.emblem(self, Vector2(x0 + 13, low + 10), "bulb", 19.0)
	for i in note.size():
		UI.text(self, Vector2(x0 + 30, low + 13 + i * 19), note[i], 14, UI.DIM)
	_index(Rect2(x0, r.position.y, SIDE, low - r.position.y - 12.0))
	var w := r.size.x - SIDE - 12.0
	_head(r.position + Vector2(44, 13), "Goods", "box")
	_head(r.position + Vector2(410, 13), "Price", "coin", true)
	_head(r.position + Vector2(428, 13), "Than usual", "sort")
	_head(r.position + Vector2(w - 124, 13), "In store", "town", true)
	_head(r.position + Vector2(w - 12, 13), "Wanted", "palm", true)
	rows("goods", Rect2(r.position + Vector2(0, 21), Vector2(w, r.size.y - 21)), v.size(), ROW, func(i: int, b: Rect2):
		var x: Dictionary = v[i]
		var live: bool = x["stock"] >= 1.0
		b = _glass(b, live, b.has_point(mouse))
		var q := _well(b, live)
		var t: Texture2D = world.icon(x["id"], 0)
		if t:
			draw_texture_rect(t, q.grow(-1.0), false, Color(1, 1, 1, 1.0 if live else 0.5))
		UI.text(self, b.position + Vector2(44, 22.5), UI.titled(x["name"]), 15, Color("2fe0ae") if live else Color("4b8674"), "label", 0, 270)
		var k: float = x["price"] / maxf(x["usual"], 0.01)
		UI.text(self, b.position + Vector2(410, 22.5), _coins(x["price"]), 15, Color("e8a33c") if live else Color("8a6424"), "label", 2)
		UI.text(self, b.position + Vector2(428, 22.5), "%+d%%" % int((k - 1.0) * 100.0), 14, _dear(k), "label")
		UI.text(self, b.position + Vector2(w - 124, 22.5), "%d" % int(x["stock"]) if live else "none", 15, UI.TEXT if live else Color("e8687e"), "label", 2)
		UI.text(self, b.position + Vector2(w - 12, 22.5), "%.0f" % x["want"], 15, UI.TEXT if live else Color("4b8674"), "label", 2), false)
	pager("goods", whole, 12)


static func _dear(k: float) -> Color:
	return Color("ff6a82") if k > 1.12 else (UI.GLOW if k < 0.9 else UI.DIM)


## How dear life has been, day by day.
func _index(r: Rect2) -> void:
	var ix: PackedFloat32Array = d.get("index", PackedFloat32Array())
	var f := UI.panel(self, r, "Cost of living")
	draw_rect(f, UI.BLACK)
	for i in 7:
		UI.hair(self, Rect2(f.position.x + i * f.size.x / 6.0, f.position.y, 1, f.size.y), Color(UI.GLOW, 0.08))
	for i in 5:
		UI.hair(self, Rect2(f.position.x, f.position.y + i * f.size.y / 4.0, f.size.x, 1), Color(UI.GLOW, 0.08))
	if ix.size() < 2:
		para(f.position + Vector2(12, 30), "Come back tomorrow for something to compare.", f.size.x - 24, 15, UI.DIM)
		return
	var lo := 10.0
	var hi := 0.0
	for x in ix:
		lo = minf(lo, x)
		hi = maxf(hi, x)
	var pts := PackedVector2Array()
	for i in ix.size():
		pts.append(f.position + Vector2(12 + i * (f.size.x - 70) / (ix.size() - 1), f.size.y - 22 - (f.size.y - 48) * (ix[i] - lo) / maxf(hi - lo, 0.05)))
	# (lit from under the line down)
	for i in pts.size() - 1:
		draw_polygon(PackedVector2Array([pts[i], pts[i + 1], Vector2(pts[i + 1].x, f.end.y), Vector2(pts[i].x, f.end.y)]), PackedColorArray([Color(UI.GLOW, 0.20), Color(UI.GLOW, 0.20), Color(UI.GLOW, 0.0), Color(UI.GLOW, 0.0)]))
	draw_polyline(pts, Color(UI.GLOW, 0.18), 7.0, true)
	draw_polyline(pts, UI.GLOW, 2.0, true)
	UI.aura(self, Rect2(pts[-1] - Vector2(11, 11), Vector2(22, 22)), UI.AMBER)
	draw_rect(Rect2(pts[-1] - Vector2(3, 3), Vector2(6, 6)), UI.AMBER)
	UI.text(self, Vector2(pts[-1].x + 10, pts[-1].y + 5), "%.2f" % ix[-1], 14, UI.AMBER, "label")
	UI.text(self, f.position + Vector2(6, 14), "%.2f" % hi, 11, UI.DIM, "label")
	UI.text(self, Vector2(f.position.x + 6, f.end.y - 5), "%.2f" % lo, 11, UI.DIM, "label")
	UI.text(self, f.end - Vector2(6, 5), "%d days" % ix.size(), 11, UI.DIM, "label", 2)


## The few goods furthest below what they usually cost, or above it.
func _few(r: Rect2, s: String, v: Array) -> void:
	var g := UI.panel(self, r, s)
	draw_rect(g, UI.BLACK)
	for i in v.size():
		var x: Dictionary = v[i]
		var b := _glass(Rect2(g.position + Vector2(3, 3 + i * 34), Vector2(g.size.x - 6, 34)))
		var q := _well(b)
		var t: Texture2D = world.icon(x["id"], 0)
		if t:
			draw_texture_rect(t, q, false)
		var k: float = x["price"] / x["usual"]
		UI.text(self, b.position + Vector2(38, 20.5), UI.titled(x["name"]), 14, Color("2fe0ae"), "label", 0, 144)
		UI.text(self, Vector2(b.end.x - 62, b.position.y + 20.5), _coins(x["price"]), 14, Color("e8a33c"), "label", 2)
		UI.text(self, Vector2(b.end.x - 6, b.position.y + 20.5), "%+d%%" % int((k - 1.0) * 100.0), 13, _dear(k), "label", 2)


func _firms(r: Rect2, whole: Rect2) -> void:
	var v: Array = d.get("firms", [])
	if v.is_empty():
		nothing(r, "hammer", "Nobody here keeps a business.")
		return
	var c := _strip(Rect2(r.position, Vector2(r.size.x, 42)), "coin")
	UI.text(self, c.position + Vector2(38, 26.5), "Put in", 15, UI.TEXT, "label")
	slider("stake", Rect2(c.position + Vector2(100, 6), Vector2(400, 30)), stake, 5.0, maxf(d.get("coins", 5.0), 6.0), func(v): stake = v, _coins(stake), 1.0)
	UI.text(self, Vector2(c.end.x - 12, c.position.y + 26), "Whoever puts money in has a part of what every day brings.", 14, UI.DIM, "text", 2)
	_head(r.position + Vector2(54, 62), "Business, and who keeps it", "toolbox")
	_head(r.position + Vector2(484, 62), "Worth", "coin", true)
	_head(r.position + Vector2(504, 62), "It brings", "clear")
	_head(r.position + Vector2(660, 62), "Your part", "jar2")
	rows("firms", Rect2(r.position + Vector2(0, 70), r.size - Vector2(0, 70)), v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		var open: bool = f["open"]
		b = _glass(b, open or f["mine"], b.has_point(mouse))
		if f["mine"]:
			UI.frame(self, b, UI.GLOW, 1.0)
		UI.emblem(self, _well(b).get_center(), "crown" if f["mine"] else "toolbox", 27.0, 1.0 if open else 0.5)
		UI.text(self, b.position + Vector2(54, 20.5), UI.titled(f["name"]), 16, Color("2fe0ae") if open or f["mine"] else Color("4b8674"), "label", 0, 330)
		UI.text(self, b.position + Vector2(54, 38), sentence("%s, %d at work%s" % [("yours" if f["mine"] else ("kept by %s" % f["owner"] if f["owner"] != "" else "nobody's")), f["staff"], "" if open else ", shut"]), 13, Color("5fa892"), "text", 0, 330)
		var m := b.get_center().y + 5.5
		UI.text(self, Vector2(b.position.x + 484, m), _coins(f["value"]), 15, Color("e8a33c"), "label", 2)
		UI.text(self, Vector2(b.position.x + 504, m), _daily(f["earn"]), 14, _tone(f["earn"]), "label")
		UI.text(self, Vector2(b.position.x + 660, m), "all of it" if f["mine"] else ("%.1f%%" % (f["part"] * 100.0) if f["part"] > 0.0 else "none"), 14, UI.ICE if f["part"] > 0.0 or f["mine"] else Color("35705f"), "label")
		if not f["mine"]:
			var y := b.get_center().y - 18.0
			button("in%d" % i, Rect2(b.end.x - 290, y, 132, 36), "Invest", _deed.bind("invest", f["lot"], stake), {"off": d["coins"] < stake, "emblem": "coin", "size": 15})
			button("buy%d" % i, Rect2(b.end.x - 150, y, 142, 36), "Buy it out", _deed.bind("firm", f["lot"], 0.0), {"tone": "amber", "size": 15, "tip": "They will say what they want for it"}), false)
	pager("firms", whole, 8)


func _homes(r: Rect2, whole: Rect2) -> void:
	var v: Array = d.get("homes", [])
	if v.is_empty():
		nothing(r, "house", "Nothing stands empty here.")
		return
	_strip(Rect2(r.position, Vector2(r.size.x, 42)), "bulb", "These stand empty. Pay for one, and it is home from then on, for you and for whoever belongs to you.")
	_head(r.position + Vector2(54, 62), "House", "homestead")
	_head(r.position + Vector2(440, 62), "It sleeps", "comfort")
	_head(r.position + Vector2(590, 62), "How far", "pin")
	_head(r.position + Vector2(r.size.x - 196, 62), "Price", "coin", true)
	var here: Vector3 = world.player_spot()
	rows("homes", Rect2(r.position + Vector2(0, 70), r.size - Vector2(0, 70)), v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		var can: bool = d["coins"] >= f["price"]
		b = _glass(b, can, b.has_point(mouse))
		UI.emblem(self, _well(b, can).get_center(), "homestead", 27.0, 1.0 if can else 0.6)
		UI.text(self, b.position + Vector2(54, 20.5), UI.titled(f["name"]), 16, Color("2fe0ae") if can else Color("4b8674"), "label", 0, 360)
		UI.text(self, b.position + Vector2(54, 38), sentence(["a hovel", "plain", "decent", "handsome", "grand"][clampi(f["tier"], 0, 4)]), 13, Color("5fa892"), "text", 0, 360)
		var m := b.get_center().y + 5.5
		var beds: int = f["beds"]
		UI.text(self, Vector2(b.position.x + 440, m), "%d people" % beds if beds != 1 else "one person", 14, UI.TEXT)
		UI.text(self, Vector2(b.position.x + 590, m), "%d m" % int(Vector2(f["at"].x - here.x, f["at"].z - here.z).length()), 14, UI.TEXT)
		UI.text(self, Vector2(b.end.x - 196, m), _coins(f["price"]), 16, Color("e8a33c") if can else Color("e8687e"), "label", 2)
		button("h%d" % i, Rect2(b.end.x - 166, b.get_center().y - 18, 158, 36), "Move in", _deed.bind("home", f["lot"], 0.0), {"emblem": "homestead", "size": 15, "off": not can}), false)
	pager("homes", whole, 8)


func _own(r: Rect2, whole: Rect2) -> void:
	var v: Array = d.get("own", [])
	if v.is_empty():
		nothing(r, "bag", "Nothing but what you stand up in.")
		return
	var sum := 0.0
	for f: Dictionary in v:
		sum += f["value"] * (1.0 if f["own"] else f["part"])
	_strip(Rect2(r.position, Vector2(r.size.x, 42)), "jar3", "All of it together is worth about %s." % _coins(sum))
	_head(r.position + Vector2(54, 62), "What, and where", "pin")
	_head(r.position + Vector2(600, 62), "Your part of it", "jar2", true)
	_head(r.position + Vector2(630, 62), "It brings", "clear")
	rows("own", Rect2(r.position + Vector2(0, 70), r.size - Vector2(0, 70)), v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		b = _glass(b, true, b.has_point(mouse))
		UI.emblem(self, _well(b).get_center(), "crown" if f["own"] else "coin", 27.0)
		UI.text(self, b.position + Vector2(54, 20.5), UI.titled(f["name"]), 16, Color("2fe0ae"), "label", 0, 340)
		UI.text(self, b.position + Vector2(54, 38), f["town"], 13, Color("5fa892"), "text", 0, 340)
		var m := b.get_center().y + 5.5
		UI.text(self, Vector2(b.position.x + 600, m), "all of it" if f["own"] else "%.1f%% of %s" % [f["part"] * 100.0, _coins(f["value"])], 15, Color("e8a33c"), "label", 2)
		UI.text(self, Vector2(b.position.x + 630, m), _daily(f["earn"]), 15, _tone(f["earn"]), "label")
		if f["part"] > 0.0:
			button("out%d" % i, Rect2(b.end.x - 186, b.get_center().y - 18, 178, 36), "Take it out", _deed.bind("divest", f["lot"], 0.0), {"emblem": "jar2", "size": 15}), false)
	pager("own", whole, 8)


func _deed(what: String, lot: Vector2i, n: float) -> void:
	word = world.deed(what, lot, n)
	game.sound("coin" if word == "" else "click", 0.6)
	_look()


## Good days green, bad days red, and nothing much either way in between.
func _tone(v: float) -> Color:
	return UI.DIM if absf(v) < 0.05 else (UI.GLOW if v > 0.0 else UI.RED)
