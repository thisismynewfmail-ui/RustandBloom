extends Screen
## The desk of a machine in a nest (`life/nest/desk.rs`). It was not made for hands like ours, but it can be learnt: on the left what this one does, and
## to whom; on the right the whole house, for every desk hangs on the same cords as all the others: what is set, how many are to be made into what, and
## everybody it has, by name, each with a key that has her taken down, or undone, and let go.

const WIDE := 980.0
const HIGH := 640.0
const PAGES := [["Settings", "cog"], ["What of", "sort"], ["Whom it has", "company"]]
const DOORS := ["for those they know", "for everybody", "for nobody"]
const VIOLET := Color("be66f6")

var nest := 0
var at := ""
var d := {}
var tab := 0
var find := ""
var said := ""
var _said_t := 9.0
var _t := 0.0


func begin(o: Dictionary) -> void:
	keeps = "desk"
	bubbles = true
	nest = int(o.get("nest", 0))
	at = String(o.get("at", ""))
	tab = int(o.get("tab", 0))
	_look()
	if d.is_empty():
		close.call_deferred()


func _look() -> void:
	d = world.nest_desk(nest, at)
	_t = 0.25


func _process(dt: float) -> void:
	super(dt)
	_said_t += dt
	_t -= dt
	if _t <= 0.0:
		_look()
		if d.is_empty():
			close()


func _dial(key: String, v: float, noise := "") -> void:
	var no: String = world.nest_set(nest, key, v)
	if no != "":
		said = no
		_said_t = 0.0
		game.sound("click", 0.6)
	elif noise != "":
		game.sound(noise, 0.7)
	for q: Dictionary in d.get("dials", []):
		if q["id"] == key:
			q["v"] = v
	for q: Dictionary in d.get("forms", []):
		if "want." + String(q["id"]) == key:
			q["want"] = v
	# (a key says what it would do now, and not what it did a moment ago: whoever is quick presses it twice)
	if key.begins_with("run.") or key.begins_with("back."):
		_look()
	_t = minf(_t, 0.06)


func paint() -> void:
	if d.is_empty():
		return
	var r := Rect2(((size - Vector2(WIDE, HIGH)) * 0.5).round(), Vector2(WIDE, HIGH))
	var h: Dictionary = d["here"]
	var q := pane("desk", r, UI.titled(h["id"]), "cuckoo", Callable(), "", "lamp_ice" if h["on"] else "lamp_red")
	var left := Rect2(q.position, Vector2(330.0, q.size.y))
	_machine(left, h)
	var right := Rect2(q.position.x + 350.0, q.position.y, q.size.x - 350.0, q.size.y)
	tabs("pages", Rect2(right.position, Vector2(right.size.x, 32)), PAGES, tab, func(i): tab = i)
	var b := Rect2(right.position + Vector2(0, 44), right.size - Vector2(0, 44))
	match tab:
		0: _house(b)
		1: _forms(b)
		2: _people(b)


## This one: what it does, whom it has, how far it is; and what one can do about it.
func _machine(b: Rect2, h: Dictionary) -> void:
	var x := b.position.x
	var y := b.position.y
	var w := b.size.x
	y += para(Vector2(x, y), h["does"], w, 14, UI.TEXT, 5) + 14.0
	var busy: bool = int(h["who"]) != 0
	var c := Rect2(x, y, w, 92)
	UI.card(self, c)
	if busy:
		UI.lit(self, c.position + Vector2(12, 26), h["name"], 19, UI.GLOW, "label", 0, w - 24)
		var t: float = h["t"]
		var word := "it is taking off again what it put on her" if h["back"] else ("not closed yet" if t < 0.24 else ("closing" if t < 0.86 else "done with her"))
		UI.text(self, c.position + Vector2(12, 47), word if h["on"] else "it stands still, %s" % word, 14, UI.TEXT if h["on"] else UI.AMBER, "text", 0, w - 24)
		UI.bar(self, Rect2(c.position + Vector2(12, 62), Vector2(w - 24, 15)), t, "red" if not h["back"] else "green")
	else:
		UI.text(self, c.position + Vector2(12, 28), "Nobody is in it", 17, UI.DIM, "label")
		UI.text(self, c.position + Vector2(12, 50), "It waits for whoever comes by next.", 14, UI.DIM, "text", 0, w - 24)
	y += 104.0
	button("run", Rect2(x, y, w, 46), "Stop it" if h["on"] else "Set it going", _dial.bind("run." + h["id"], 0.0 if h["on"] else 1.0), {"tone": "red" if h["on"] else "green", "size": 18, "icon": "pause" if h["on"] else "play"})
	y += 54.0
	button("back", Rect2(x, y, w, 40), "Run it backwards, and let her go", _dial.bind("back." + h["id"], 1.0, "servo"), {"off": not busy or h["one_way"] or h["back"], "tone": "amber", "size": 15, "icon": "swap",
		"tip": "What it has put on her comes off again, and it opens. She is free then" if not h["one_way"] else "This one only goes one way"})
	y += 50.0
	UI.text(self, Vector2(x, y + 20), "Its own pace", 14, UI.TEXT, "bold")
	slider("turn", Rect2(x + 96, y, w - 176, 30), h["pace"], 0.2, 2.0, func(v): _dial("turn." + h["id"], v), "%d%%" % roundi(float(h["pace"]) * 100.0))
	y += 40.0
	UI.text(self, Vector2(x, y + 14), "%s stands here, when it works." % ("One of them" if h["manned"] else "Nobody"), 13, UI.DIM)
	UI.text(self, Vector2(x, y + 33), "It has done this %d times." % int(h["runs"]), 13, UI.DIM)
	# ---- how it is with the house
	y = b.end.y - 150.0
	y += UI.heading(self, Vector2(x, y), String(d["name"]), w)
	var v := [["Air", d["air"], "green"], ["Heat", d["heat"], "amber"], ["Light", d["light"], "green"], ["Count", d["count"], "green"]]
	for i in v.size():
		var p := Vector2(x + (i % 2) * (w * 0.5 + 4), y + (i / 2) * 26)
		UI.text(self, p + Vector2(0, 15), v[i][0], 13, UI.TEXT)
		UI.bar(self, Rect2(p + Vector2(44, 4), Vector2(w * 0.5 - 56, 12)), v[i][1], v[i][2] if v[i][1] > 0.45 else "red")
	y += 58.0
	UI.text(self, Vector2(x, y + 12), "%d stones, %d m of cord. Everything goes at %d%%." % [d["stones"], int(d["cord"]), roundi(float(d["quick"]) * 100.0)], 13, UI.DIM, "text", 0, w)
	var a: float = d["alarm"]
	UI.text(self, Vector2(x, y + 32), "It has not noticed anybody." if a < 0.12 else ("It feels that somebody is there." if a < 0.55 else "It knows, and they are looking."), 13, UI.DIM if a < 0.12 else (UI.AMBER if a < 0.55 else UI.RED), "bold", 0, w)
	if said != "" and _said_t < 6.0:
		UI.text(self, Vector2(x, b.end.y), said, 14, UI.AMBER, "text", 0, WIDE - 60.0)


func _house(b: Rect2) -> void:
	var y := b.position.y
	for v: Dictionary in d["dials"]:
		var id: String = v["id"]
		var x: float = v["v"]
		var c := Rect2(b.position.x, y, b.size.x, 62)
		UI.text(self, c.position + Vector2(0, 16), UI.titled(id), 16, VIOLET.lightened(0.35), "label")
		UI.text(self, c.position + Vector2(74, 16), v["about"], 13, UI.DIM, "text", 0, c.size.x - 78)
		if id == "doors":
			for i in 3:
				button("door%d" % i, Rect2(c.position.x + i * (c.size.x + 6) / 3.0, y + 24, (c.size.x - 12) / 3.0, 30), "Open " + DOORS[i], _dial.bind("doors", float(i), "servo"), {"on": roundi(x) == i, "size": 14})
		else:
			var says := "%d%%" % roundi(x * 100.0)
			if id == "rail":
				says = "stands" if absf(x) < 0.05 else ("%d%% %s" % [roundi(absf(x) * 100.0), "back" if x < 0.0 else "on"])
			slider("d" + id, Rect2(c.position.x, y + 24, c.size.x - 110, 30), x, v["lo"], v["hi"], func(q): _dial(id, 0.0 if id == "rail" and absf(q) < 0.08 else q), says)
		y += 70.0


func _forms(b: Rect2) -> void:
	UI.text(self, b.position + Vector2(0, 14), "How many it is to have of each, of as many as there is room for. Whoever is too many is undone.", 14, UI.DIM, "text", 0, b.size.x)
	var v: Array = d["forms"]
	var y := b.position.y + 26.0
	for i in v.size():
		var f: Dictionary = v[i]
		var c := Rect2(b.position.x, y + i * 37.0, b.size.x, 34)
		UI.row(self, c, i)
		UI.text(self, c.position + Vector2(10, 22), UI.titled(f["id"]), 15, UI.TEXT, "label", 0, 150)
		UI.text(self, c.position + Vector2(232, 22), "%d of %d" % [f["have"], f["room"]], 14, UI.GLOW if f["have"] > 0 else UI.DIM, "mono", 2)
		slider("w%d" % i, Rect2(c.position.x + 250, c.position.y + 2, c.size.x - 330, 30), f["want"], 0.0, 1.0, func(q): _dial("want." + f["id"], q), "%d%%" % roundi(float(f["want"]) * 100.0))


func _people(b: Rect2) -> void:
	field("find", Rect2(b.position, Vector2(b.size.x - 190, 32)), find, func(t): find = t, "look for somebody")
	var v: Array = d["held"].filter(func(p): return find == "" or find.to_lower() in String(p["name"]).to_lower() or find.to_lower() in String(p["from"]).to_lower() or find.to_lower() in String(p["sort"]))
	# (whoever one knows stands at the top)
	v.sort_custom(func(p, q): return int(p["known"]) * 1000 - p["days"] > int(q["known"]) * 1000 - q["days"])
	UI.text(self, Vector2(b.end.x, b.position.y + 21), "%d of %d" % [v.size(), d["held"].size()], 14, UI.DIM, "mono", 2)
	rows("held", Rect2(b.position.x, b.position.y + 40, b.size.x, b.size.y - 44), v.size(), 50.0, func(i: int, r: Rect2):
		var p: Dictionary = v[i]
		UI.row(self, r, i, false, warm("h%d" % i) > 0.3)
		if p["known"]:
			UI.icon(self, r.position + Vector2(12, 16), "heart", 12.0, UI.AMBER)
		UI.text(self, r.position + Vector2(24, 20), p["name"], 15, UI.GLOW if p["known"] else UI.TEXT, "label", 0, r.size.x - 250)
		UI.text(self, r.position + Vector2(24, 39), "%s. From %s, %s" % [sentence(p["is"]), p["from"], "today" if p["days"] < 1.0 else ("a day ago" if p["days"] < 2.0 else "%d days ago" % int(p["days"]))], 12, UI.DIM, "text", 0, r.size.x - 190)
		var gone: bool = p["loose"]
		var word := "Loose" if gone else ("On her way" if p["out"] else ("Take her down" if p["rail"] else "Have her undone"))
		var tip := "At the arch under the stair, and let go there"
		if p["rail"] and p["wait"] >= 0.0:
			tip += ": in about %d seconds" % int(p["wait"])
		elif p["rail"]:
			tip = "The rail stands still. It has to go for that"
		elif not gone:
			tip = "Somebody carries her to the one with the leaves; when she comes out of it nothing holds her any more. Be there"
		button("o%d" % i, Rect2(r.end.x - 158, r.position.y + 9, 150, 32), word, _out.bind(int(p["id"])), {"off": gone or p["out"], "size": 13, "tone": "amber" if p["out"] else "green", "tip": tip}))


func _out(id: int) -> void:
	if world.nest_takes_down(nest, id):
		game.sound("servo", 0.7)
		said = "It has been told."
	else:
		game.sound("click", 0.6)
		said = "Not where she is now."
	_said_t = 0.0
	_t = 0.0
