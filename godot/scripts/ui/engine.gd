extends DroidPage
## What a machine with a collar in it can be asked for. Whoever is in the collar is behind the glass, and hears what is read out. What one
## presses here is paid for and begins; and then the window is in the way, and shuts itself, for it is worth seeing.

const GLASS := Vector2(360, 360)
## What cannot be undone is asked for twice.
const FINAL := ["Build a second", "Wipe", "Two into one", "Take one day", "Change voices", "Tighten the screw"]

var prop := 0
var d := {}
var said := ""
var _t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	prop = int(o.get("prop", 0))
	_glass_for(GLASS)
	_look()


func _look() -> void:
	d = world.engine(prop)
	var v: Array = d.get("who", [])
	_sit(int(v[0]["id"]) if not v.is_empty() else 0, 0.4)


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.5
		_look()
		if d.is_empty() and age > 0.6:
			close()


func paint() -> void:
	dim(0.30)
	var r := middle(1010, 610)
	var q := sheet(r, UI.titled(String(d.get("name", ""))), "part_head", "lamp")
	_purse(Rect2(q.end.x - 170, q.position.y + 2, 170, 36), d.get("coins", 0.0))
	para(Vector2(q.position.x + 6, q.position.y + 2), String(d.get("says", "")), q.size.x - 200.0, 15, SUB, 2)
	var z := Rect2(q.position + Vector2(0, 48), q.size - Vector2(0, 48))
	# ---- who is in it
	var f := UI.snap(Rect2(z.position, GLASS))
	_behind_glass(f, "There is nobody in it. A head goes in with the right button, face outwards.")
	var v: Array = d.get("who", [])
	var y := f.end.y + 6.0
	for i in mini(v.size(), 2):
		var b := UI.snap(Rect2(z.position.x, y, GLASS.x, 50))
		draw_rect(b, Color("001a22") if v[i]["on"] else LINE_DEAD)
		UI.hair(self, Rect2(b.position, Vector2(3, b.size.y)), UI.CYAN if v[i]["on"] else UI.FAINT)
		UI.stack(self, Rect2(b.position + Vector2(8, 5), Vector2(40, 40)), v[i], world)
		UI.text(self, b.position + Vector2(58, 21), v[i]["called"], 16, UI.GLOW if v[i]["on"] else UI.DIM, "label", 0, b.size.x - 144.0)
		UI.text(self, b.position + Vector2(58, 40), sentence(v[i]["body"]), 13, PALE, "text", 0, b.size.x - 144.0)
		y += 54.0
		button("out%d" % i, Rect2(b.end.x - 78, b.position.y + 10, 70, 30), "Out", _seat.bind(int(v[i]["id"]), false), {"size": 14, "tone": "metal"})
	# ---- and whoever is with one, and could go in
	for w: Dictionary in d.get("with", []):
		if y + 38.0 > z.end.y:
			break
		button("in%d" % int(w["id"]), Rect2(z.position.x, y + 2.0, GLASS.x, 34), "%s, in there, please" % w["given"], _seat.bind(int(w["id"]), true), {"size": 15, "tone": "metal", "emblem": "droid"})
		y += 38.0
	# ---- what there is on the form
	var x := f.end.x + 18.0
	var w := z.end.x - x
	y = z.position.y
	var busy: float = d.get("busy", -1.0)
	if busy >= 0.0:
		para(Vector2(x, y + 8), "It is at it. %d seconds more, if nobody takes them out of it." % roundi(busy), w, 17, UI.AMBER, 3)
		return
	var ops: Array = d.get("ops", [])
	var high := minf((z.size.y - 34.0) / maxf(ops.size(), 1.0), 112.0)
	for i in ops.size():
		var o: Dictionary = ops[i]
		var b := UI.snap(Rect2(x, y, w, high - 8.0))
		var off: bool = o["word"] != ""
		draw_rect(b, LINE_DEAD if off else LINE_LOW)
		UI.frame(self, b, Color("0a4a3a") if not off else Color("062a20"), 1.0)
		UI.text(self, b.position + Vector2(14, 26), o["name"], 18, UI.FAINT if off else UI.GLOW, "head", 0, w - 230.0)
		para(b.position + Vector2(14, 34), String(o["word"]) if off else String(o["says"]), w - 236.0, 14, LACK.darkened(0.2) if off else SUB, 3)
		var c := Rect2(b.end.x - 206, b.get_center().y - 22, 194, 44)
		var word := "Do it" if o["coins"] <= 0.0 else "Pay %s" % _coins(o["coins"])
		if o["name"] in FINAL and not off:
			_twice_over("op%d" % i, c, word, "Begin", _do.bind(o), {"tone": "red", "size": 17})
		else:
			button("op%d" % i, c, word, _do.bind(o), {"tone": "amber", "size": 17, "off": off})
		y += high
	if said != "":
		UI.text(self, Vector2(x + 2, z.end.y - 8), said, 15, UI.AMBER, "text", 0, w - 4.0)


func _seat(id: int, there: bool) -> void:
	said = world.engine_seat(prop, id, there)
	game.sound("click" if said != "" else "clamp", 0.6)
	_look()


func _do(o: Dictionary) -> void:
	said = world.engine_do(prop, int(o["op"]))
	if said != "":
		game.sound("click", 0.6)
		return
	game.sound("coin" if o["coins"] > 0.0 else "clamp", 0.8)
	# (it takes a minute, and one had better look at it)
	close()
