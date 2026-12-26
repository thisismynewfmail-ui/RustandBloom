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
	var r := Rect2((size - Vector2(1080, 660)) * 0.5, Vector2(1080, 660))
	var q := sheet(r, "Money in %s" % d.get("town", ""), "coin")
	for i in TABS.size():
		button("t%d" % i, Rect2(q.position.x + i * 164, q.position.y, 154, 38), TABS[i][0], func(): tab = i, {"icon": TABS[i][1], "on": i == tab})
	UI.text(self, Vector2(q.end.x, q.position.y + 26), "%.1f coins" % d.get("coins", 0.0), 22, UI.SUN, "round", 2)
	var z := Rect2(q.position + Vector2(0, 52), q.size - Vector2(0, 84))
	match tab:
		0: _prices(z)
		1: _firms(z)
		2: _homes(z)
		3: _own(z)
	UI.text(self, Vector2(q.position.x, q.end.y - 4), word, 15, UI.SUN)


func _prices(r: Rect2) -> void:
	var v: Array = d.get("goods", [])
	if v.is_empty():
		para(r.position, "There is no market out here.", r.size.x, 17, UI.PALE)
		return
	# how dear life has been, day by day
	var ix: PackedFloat32Array = d.get("index", PackedFloat32Array())
	var g := Rect2(r.end.x - 330, r.position.y, 330, 170)
	UI.well(self, g, 12)
	UI.text(self, g.position + Vector2(14, 24), "Cost of living, day by day", 14, UI.PALE, "bold")
	if ix.size() > 1:
		var lo := 10.0
		var hi := 0.0
		for x in ix:
			lo = minf(lo, x)
			hi = maxf(hi, x)
		var pts := PackedVector2Array()
		for i in ix.size():
			pts.append(g.position + Vector2(16 + i * (g.size.x - 32) / (ix.size() - 1), 150 - 105.0 * (ix[i] - lo) / maxf(hi - lo, 0.05)))
		draw_polyline(pts, UI.INK, 6.0, true)
		draw_polyline(pts, UI.BRASS, 3.0, true)
	else:
		para(g.position + Vector2(14, 60), "Come back tomorrow for something to compare.", g.size.x - 28, 14, UI.PALE)
	para(Vector2(g.position.x, g.end.y + 10), "Prices follow what people used up yesterday and what was left on the shelves. Carry what is cheap here to wherever it is dear.", g.size.x, 14, UI.PALE)
	rows("goods", Rect2(r.position, Vector2(r.size.x - 350, r.size.y)), v.size(), 38.0, func(i: int, b: Rect2):
		var x: Dictionary = v[i]
		draw_style_box(UI.box(UI.DEEP if i % 2 == 0 else UI.DEEP.darkened(0.12), UI.INK, 1, 7), b.grow_individual(0, 0, -6, -3))
		var t: Texture2D = world.icon(x["id"], 0)
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(6, 2), Vector2(31, 31)), false)
		UI.text(self, b.position + Vector2(46, 23), String(x["name"]).capitalize(), 16)
		var k: float = x["price"] / maxf(x["usual"], 0.01)
		UI.text(self, b.position + Vector2(330, 23), "%.2f" % x["price"], 16, UI.SUN, "bold", 2)
		UI.text(self, b.position + Vector2(350, 23), "%+d%%" % int((k - 1.0) * 100.0), 14, UI.BLOOD.lightened(0.3) if k > 1.12 else (UI.LEAF.lightened(0.2) if k < 0.9 else UI.PALE), "bold")
		UI.text(self, b.position + Vector2(430, 23), "%d in store" % int(x["stock"]), 14, UI.PALE)
		UI.text(self, b.position + Vector2(560, 23), "%.0f wanted" % x["want"], 14, UI.PALE))


func _firms(r: Rect2) -> void:
	slider("stake", Rect2(r.position + Vector2(0, 2), Vector2(300, 26)), stake, 5.0, maxf(d.get("coins", 5.0), 6.0), func(v): stake = v, "put in %.0f coins" % stake, 1.0)
	var v: Array = d.get("firms", [])
	rows("firms", Rect2(r.position + Vector2(0, 38), r.size - Vector2(0, 38)), v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		draw_style_box(UI.box(UI.DEEP, UI.INK, 2, 9), b.grow_individual(0, 0, -6, -5))
		UI.text(self, b.position + Vector2(14, 20), String(f["name"]).capitalize(), 17, UI.PAPER, "round", 0, 330)
		UI.text(self, b.position + Vector2(14, 39), "%s, %d at work%s" % [("yours" if f["mine"] else ("kept by %s" % f["owner"] if f["owner"] != "" else "nobody's")), f["staff"], "" if f["open"] else ", shut"], 13, UI.PALE, "text", 0, 330)
		UI.text(self, b.position + Vector2(470, 28), "worth %.0f" % f["value"], 15, UI.SUN, "bold", 2)
		UI.text(self, b.position + Vector2(490, 28), "%+.1f a day" % f["earn"], 15, _tone(f["earn"]), "bold")
		if f["part"] > 0.0:
			UI.text(self, b.position + Vector2(640, 28), "%.1f%% yours" % (f["part"] * 100.0), 14, UI.BLOOM, "bold")
		if not f["mine"]:
			button("in%d" % i, Rect2(b.end.x - 268, b.position.y + 8, 120, 31), "Invest", _deed.bind("invest", f["lot"], stake), {"off": d["coins"] < stake})
			button("buy%d" % i, Rect2(b.end.x - 138, b.position.y + 8, 124, 31), "Buy it out", _deed.bind("firm", f["lot"], 0.0), {"tone": UI.RUST}))


func _homes(r: Rect2) -> void:
	var v: Array = d.get("homes", [])
	if v.is_empty():
		para(r.position, "Nothing stands empty here.", r.size.x, 17, UI.PALE)
	rows("homes", r, v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		draw_style_box(UI.box(UI.DEEP, UI.INK, 2, 9), b.grow_individual(0, 0, -6, -5))
		UI.icon(self, b.position + Vector2(24, 23), "house", 30)
		UI.text(self, b.position + Vector2(50, 20), String(f["name"]).capitalize(), 17, UI.PAPER, "round")
		var off := Vector2(f["at"].x, f["at"].z) - Vector2(world.player_spot().x, world.player_spot().z)
		UI.text(self, b.position + Vector2(50, 39), "%s, sleeps %d, %d m away" % [["a hovel", "plain", "decent", "handsome", "grand"][clampi(f["tier"], 0, 4)], f["beds"], int(off.length())], 13, UI.PALE)
		UI.text(self, b.position + Vector2(640, 28), "%.0f coins" % f["price"], 17, UI.SUN, "bold", 2)
		button("h%d" % i, Rect2(b.end.x - 150, b.position.y + 8, 136, 31), "Move in", _deed.bind("home", f["lot"], 0.0), {"icon": "door", "off": d["coins"] < f["price"]}))


func _own(r: Rect2) -> void:
	var v: Array = d.get("own", [])
	if v.is_empty():
		para(r.position, "Nothing but what you stand up in.", r.size.x, 17, UI.PALE)
	rows("own", r, v.size(), 52.0, func(i: int, b: Rect2):
		var f: Dictionary = v[i]
		draw_style_box(UI.box(UI.DEEP, UI.INK, 2, 9), b.grow_individual(0, 0, -6, -5))
		UI.text(self, b.position + Vector2(14, 20), String(f["name"]).capitalize(), 17, UI.PAPER, "round")
		UI.text(self, b.position + Vector2(14, 39), f["town"], 13, UI.PALE)
		UI.text(self, b.position + Vector2(520, 28), "all of it" if f["own"] else "%.1f%% of %.0f" % [f["part"] * 100.0, f["value"]], 15, UI.SUN, "bold", 2)
		UI.text(self, b.position + Vector2(540, 28), "%+.1f a day" % f["earn"], 15, _tone(f["earn"]), "bold")
		if f["part"] > 0.0:
			button("out%d" % i, Rect2(b.end.x - 170, b.position.y + 8, 156, 31), "Take it out", _deed.bind("divest", f["lot"], 0.0)))


func _deed(what: String, lot: Vector2i, n: float) -> void:
	word = world.deed(what, lot, n)
	game.sound("coin" if word == "" else "click", 0.6)
	d = world.market()


## Good days green, bad days red, and nothing much either way in between.
func _tone(v: float) -> Color:
	return UI.PALE if absf(v) < 0.05 else (UI.LEAF.lightened(0.2) if v > 0.0 else UI.BLOOD.lightened(0.3))
