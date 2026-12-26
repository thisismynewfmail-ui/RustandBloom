extends Screen
## Prices, businesses and houses: where money goes to work.

const TABS := [["Prices", "coin"], ["Businesses", "hammer"], ["Houses", "house"], ["Yours", "star"]]

var tab := 0
var d := {}
var stake := 20.0
var word := ""
var _t := 0.0


func begin(o: Dictionary) -> void:
	tab = int(o.get("tab", 0))
	d = world.market()


func _process(dt: float) -> void:
	super(dt)
	_t += dt
	if _t > 1.0:
		_t = 0.0
		d = world.market()


func paint() -> void:
	dim(0.35)
	var r := Rect2((size - Vector2(1190, 700)) * 0.5, Vector2(1190, 700))
	var q := sheet(r, "Money in %s" % d.get("town", ""), "coin")
	tabs("t", Rect2(q.position, Vector2(700, 40)), TABS, tab, func(i): tab = i)
	var c := Rect2(q.end.x - 230, q.position.y, 230, 38)
	UI.card(self, c, UI.CARD_LOW, UI.EDGE)
	UI.beacon(self, c.position + Vector2(22, 19), "coin", 21, UI.AMBER, 0.4)
	UI.lit(self, Vector2(c.end.x - 12, c.position.y + 26), "%.1f" % d.get("coins", 0.0), 20, UI.AMBER, "label", 2)
	var z := Rect2(q.position + Vector2(0, 54), q.size - Vector2(0, 54 + (30 if word != "" else 0)))
	match tab:
		0: _prices(z)
		1: _firms(z)
		2: _homes(z)
		3: _own(z)
	if word != "":
		UI.text(self, Vector2(q.position.x + 2, q.end.y - 4), word, 16, UI.AMBER, "text", 0, q.size.x)


func _prices(r: Rect2) -> void:
	var v: Array = d.get("goods", [])
	if v.is_empty():
		nothing(r, "coin", "There is no market out here.")
		return
	# how dear life has been, day by day
	var ix: PackedFloat32Array = d.get("index", PackedFloat32Array())
	var g := Rect2(r.end.x - 336, r.position.y, 336, 214)
	UI.card(self, g)
	UI.lit(self, g.position + Vector2(12, 24), "COST OF LIVING", 14, UI.GLOW, "label")
	var f := Rect2(g.position + Vector2(12, 38), g.size - Vector2(24, 52))
	draw_rect(f, Color("001a13"))
	for i in 7:
		UI.hair(self, Rect2(f.position.x + i * f.size.x / 6.0, f.position.y, 1, f.size.y), Color(UI.GLOW, 0.10))
	for i in 5:
		UI.hair(self, Rect2(f.position.x, f.position.y + i * f.size.y / 4.0, f.size.x, 1), Color(UI.GLOW, 0.10))
	if ix.size() > 1:
		var lo := 10.0
		var hi := 0.0
		for x in ix:
			lo = minf(lo, x)
			hi = maxf(hi, x)
		var pts := PackedVector2Array()
		for i in ix.size():
			pts.append(f.position + Vector2(6 + i * (f.size.x - 12) / (ix.size() - 1), f.size.y - 14 - (f.size.y - 28) * (ix[i] - lo) / maxf(hi - lo, 0.05)))
		draw_polyline(pts, Color(UI.GLOW, 0.18), 8.0, true)
		draw_polyline(pts, UI.GLOW, 2.0, true)
		draw_rect(Rect2(pts[-1] - Vector2(3, 3), Vector2(6, 6)), UI.AMBER)
		UI.text(self, f.position + Vector2(5, 13), "%.2f" % hi, 11, UI.DIM, "label")
		UI.text(self, Vector2(f.position.x + 5, f.end.y - 3), "%.2f" % lo, 11, UI.DIM, "label")
	else:
		para(f.position + Vector2(10, 40), "Come back tomorrow for something to compare.", f.size.x - 20, 15, UI.DIM)
	para(Vector2(g.position.x + 2, g.end.y + 8), "Prices follow what people used up yesterday and what was left on the shelves. Carry what is cheap here to wherever it is dear.", g.size.x - 4, 15, UI.DIM)
	var w := r.size.x - 352.0
	for h in [["GOODS", 52.0, 0], ["PRICE", 356.0, 2], ["USUAL", 374.0, 0], ["IN STORE", 530.0, 2], ["WANTED", 640.0, 2]]:
		UI.text(self, r.position + Vector2(h[1], 14), h[0], 12, UI.DIM, "label", h[2])
	rows("goods", Rect2(r.position + Vector2(0, 21), Vector2(w, r.size.y - 21)), v.size(), 38.0, func(i: int, b: Rect2):
		var x: Dictionary = v[i]
		UI.row(self, b, i, false, b.has_point(mouse))
		var t: Texture2D = world.icon(x["id"], 0)
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(9, 2), Vector2(34, 34)), false)
		UI.text(self, b.position + Vector2(52, 25), String(x["name"]).capitalize(), 16, UI.TEXT, "text", 0, 230)
		var k: float = x["price"] / maxf(x["usual"], 0.01)
		UI.text(self, b.position + Vector2(356, 25), "%.2f" % x["price"], 16, UI.AMBER, "label", 2)
		UI.text(self, b.position + Vector2(374, 25), "%+d%%" % int((k - 1.0) * 100.0), 14, UI.RED if k > 1.12 else (UI.GLOW if k < 0.9 else UI.DIM), "label")
		UI.text(self, b.position + Vector2(530, 25), "%d" % int(x["stock"]), 15, UI.TEXT, "label", 2)
		UI.text(self, b.position + Vector2(640, 25), "%.0f" % x["want"], 15, UI.TEXT, "label", 2))


func _firms(r: Rect2) -> void:
	UI.text(self, r.position + Vector2(2, 21), "Put in", 16, UI.TEXT, "bold")
	slider("stake", Rect2(r.position + Vector2(64, 0), Vector2(360, 30)), stake, 5.0, maxf(d.get("coins", 5.0), 6.0), func(v): stake = v, "%.0f coins" % stake, 1.0)
	var v: Array = d.get("firms", [])
	rows("firms", Rect2(r.position + Vector2(0, 44), r.size - Vector2(0, 44)), v.size(), 56.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		UI.row(self, b, i, f["mine"], b.has_point(mouse))
		UI.text(self, b.position + Vector2(16, 24), String(f["name"]).capitalize(), 17, UI.GLOW, "label", 0, 380)
		UI.text(self, b.position + Vector2(16, 44), "%s, %d at work%s" % [("yours" if f["mine"] else ("kept by %s" % f["owner"] if f["owner"] != "" else "nobody's")), f["staff"], "" if f["open"] else ", shut"], 14, UI.DIM, "text", 0, 380)
		UI.text(self, b.position + Vector2(520, 34), "worth %.0f" % f["value"], 15, UI.AMBER, "label", 2)
		UI.text(self, b.position + Vector2(540, 34), "%+.1f a day" % f["earn"], 15, _tone(f["earn"]), "label")
		if f["part"] > 0.0:
			UI.text(self, b.position + Vector2(668, 34), "%.1f%% yours" % (f["part"] * 100.0), 14, UI.ICE, "label")
		if not f["mine"]:
			button("in%d" % i, Rect2(b.end.x - 276, b.position.y + 10, 126, 36), "Invest", _deed.bind("invest", f["lot"], stake), {"off": d["coins"] < stake})
			button("buy%d" % i, Rect2(b.end.x - 142, b.position.y + 10, 132, 36), "Buy it out", _deed.bind("firm", f["lot"], 0.0), {"tone": "amber"}))


func _homes(r: Rect2) -> void:
	var v: Array = d.get("homes", [])
	if v.is_empty():
		nothing(r, "house", "Nothing stands empty here.")
	rows("homes", r, v.size(), 56.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		UI.row(self, b, i, false, b.has_point(mouse))
		UI.icon(self, b.position + Vector2(30, 28), "house", 28)
		UI.text(self, b.position + Vector2(60, 24), String(f["name"]).capitalize(), 17, UI.GLOW, "label")
		var off := Vector2(f["at"].x, f["at"].z) - Vector2(world.player_spot().x, world.player_spot().z)
		UI.text(self, b.position + Vector2(60, 44), "%s, sleeps %d, %d m away" % [["a hovel", "plain", "decent", "handsome", "grand"][clampi(f["tier"], 0, 4)], f["beds"], int(off.length())], 14, UI.DIM)
		UI.text(self, Vector2(b.end.x - 180, b.position.y + 35), "%.0f coins" % f["price"], 17, UI.AMBER, "label", 2)
		button("h%d" % i, Rect2(b.end.x - 160, b.position.y + 10, 150, 36), "Move in", _deed.bind("home", f["lot"], 0.0), {"icon": "door", "off": d["coins"] < f["price"]}))


func _own(r: Rect2) -> void:
	var v: Array = d.get("own", [])
	if v.is_empty():
		nothing(r, "bag", "Nothing but what you stand up in.")
	rows("own", r, v.size(), 56.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		UI.row(self, b, i, false, b.has_point(mouse))
		UI.text(self, b.position + Vector2(16, 24), String(f["name"]).capitalize(), 17, UI.GLOW, "label")
		UI.text(self, b.position + Vector2(16, 44), f["town"], 14, UI.DIM)
		UI.text(self, b.position + Vector2(580, 34), "all of it" if f["own"] else "%.1f%% of %.0f" % [f["part"] * 100.0, f["value"]], 15, UI.AMBER, "label", 2)
		UI.text(self, b.position + Vector2(604, 34), "%+.1f a day" % f["earn"], 15, _tone(f["earn"]), "label")
		if f["part"] > 0.0:
			button("out%d" % i, Rect2(b.end.x - 180, b.position.y + 10, 170, 36), "Take it out", _deed.bind("divest", f["lot"], 0.0)))


func _deed(what: String, lot: Vector2i, n: float) -> void:
	word = world.deed(what, lot, n)
	game.sound("coin" if word == "" else "click", 0.6)
	d = world.market()


## Good days green, bad days red, and nothing much either way in between.
func _tone(v: float) -> Color:
	return UI.DIM if absf(v) < 0.05 else (UI.GLOW if v > 0.0 else UI.RED)
