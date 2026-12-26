extends Screen
## Everything a careful observer could write down about somebody (F2).

const TABS := [["Pockets", "bag"], ["Life", "book"], ["Mind", "mind"], ["Body", "body"], ["Ties", "people"], ["Skills", "star"], ["Memory", "eye"], ["Places", "map"], ["Journal", "pen"]]

var id := 0
var tab := 0
var who := {}
var face: Mirror
var turn := 0.0
var _t := 0.0


func begin(o: Dictionary) -> void:
	id = o["id"]
	tab = clampi(int(o.get("tab", 0)), 0, TABS.size() - 1)
	face = Mirror.new(Vector2i(300, 470), false)
	add_child(face)
	world.sitter(id)
	who = world.person(id)
	if who.is_empty():
		close.call_deferred()


func finish() -> void:
	world.sitter(0)


func _process(dt: float) -> void:
	super(dt)
	_t -= dt
	if _t <= 0.0:
		_t = 0.35
		var w: Dictionary = world.person(id)
		if not w.is_empty():
			who = w
	var h: Vector3 = world.face_of(id)
	if h != Vector3.ZERO:
		var tall: float = maxf(who.get("height", 165.0) * 0.01, 0.6)
		face.face(h - Vector3(0, tall * 0.37, 0), world.yaw_of(id), 1.95 * tall + 0.2, 0.0, 0.4 + turn, 32.0, dt)


func paint() -> void:
	dim(0.25)
	if who.is_empty():
		return
	var r := Rect2((size - Vector2(1160, 640)) * 0.5, Vector2(1160, 640))
	var q := sheet(r, who["name"], "eye")
	var p := Rect2(q.position, Vector2(300, 470))
	draw_style_box(UI.box(UI.DEEP, UI.INK, 3, 14), p.grow(3))
	draw_texture_rect(face.get_texture(), p, false)
	draw_style_box(UI.box(Color.TRANSPARENT, UI.BRASS, 3, 10), p.grow(2))
	hot("spin", p, Callable(), "Drag to turn")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	var y := p.end.y + 6
	UI.text(self, Vector2(p.position.x, y + 18), "%s, %d, of %s" % [String(who["role"]).capitalize(), int(who["age"]), who["town"]], 17, UI.PAPER, "round")
	y += 22
	y += para(Vector2(p.position.x, y), who["status"], 300, 14, UI.PALE, 3)
	para(Vector2(p.position.x, y + 2), ", ".join(who["tags"]), 300, 14, UI.SUN, 2)
	# tabs down the side
	for i in TABS.size():
		var b := Rect2(q.position.x + 322, q.position.y + i * 50, 132, 42)
		button("t%d" % i, b, TABS[i][0], func(): tab = i, {"icon": TABS[i][1], "on": i == tab})
	var z := Rect2(q.position.x + 474, q.position.y, q.size.x - 474, q.size.y)
	UI.well(self, z, 14, UI.DEEP)
	z = z.grow(-16)
	match tab:
		0: _pockets(z)
		1: _life(z)
		2: _mind(z)
		3: _flesh(z)
		4: _ties(z)
		5: _skills(z)
		6: _memory(z)
		7: _places(z)
		8: _journal(z)


func _pockets(r: Rect2) -> void:
	UI.text(self, r.position + Vector2(0, 14), "Carries, with %.0f coins" % who["coins"], 16, UI.PALE, "bold")
	# those who trust you, or cannot stop you, let you help yourself
	var open: bool = who["follows"] or not who["alive"] or game.args.has("god") or world.gardening()
	if open:
		grid(id, r.position + Vector2(0, 24), 0, 24, 8, 62.0, "me")
	else:
		var v: Array = who["bag"]
		for i in mini(v.size(), 24):
			var b := Rect2(r.position + Vector2((i % 8) * 67, 24 + (i / 8) * 67), Vector2(62, 62))
			UI.slot(self, b)
			UI.stack(self, b, v[i], world)
			if v[i] is Dictionary and b.has_point(mouse):
				_card = [v[i], "belongs to %s" % who["given"]]
	var y := r.position.y + 246
	UI.text(self, Vector2(r.position.x, y), "Wears", 16, UI.PALE, "bold")
	var n := 0
	for w in who["wear"]:
		if not w.has("item"):
			continue
		var b := Rect2(r.position.x + (n % 8) * 67, y + 10 + (n / 8) * 84, 62, 62)
		n += 1
		UI.slot(self, b)
		UI.stack(self, b, w["item"], world, w["off"])
		UI.text(self, Vector2(b.get_center().x, b.end.y + 13), String(w["slot"]).to_lower(), 11, UI.PALE, "text", 1)
		if b.has_point(mouse):
			_card = [w["item"], ""]
	if open:
		UI.text(self, Vector2(r.position.x, r.end.y - 4), "Shift-click to pass things across.", 14, UI.PALE)
		grid("me", Vector2(r.position.x, r.end.y - 70), 0, 9, 9, 44.0, id)


func _life(r: Rect2) -> void:
	var y := r.position.y
	y += para(r.position, who["story"], r.size.x, 17) + 12
	UI.text(self, Vector2(r.position.x, y + 14), "Hopes to", 15, UI.PALE, "bold")
	y += 18
	y += para(Vector2(r.position.x, y), who["dream"], r.size.x, 17, UI.BLOOM) + 12
	if who["partner"] != "":
		y += para(Vector2(r.position.x, y), "Married to %s." % who["partner"], r.size.x, 16)
	if who["expecting"]:
		y += para(Vector2(r.position.x, y), "Expecting a child.", r.size.x, 16, UI.BLOOM)
	if who["wanted"] > 0.5:
		para(Vector2(r.position.x, y), "Wanted, for %.0f coins." % who["wanted"], r.size.x, 16, UI.SUN)


func _mind(r: Rect2) -> void:
	var fate: Dictionary = who["fate"]
	var held := "" if not (fate["paused"] or fate["sated"] or fate["god"]) else "   (%s)" % ", ".join([["god", "in God Mode"], ["paused", "meters paused"], ["sated", "never hungry or thirsty"]].filter(func(q): return fate[q[0]]).map(func(q): return q[1]))
	UI.text(self, r.position + Vector2(0, 14), "Needs" + held, 16, UI.PALE, "bold")
	var h := meters(r.position + Vector2(0, 22), who["needs"], r.size.x * 0.5 - 14)
	var y := r.position.y + 22 + h + 8
	UI.text(self, Vector2(r.position.x, y + 14), "Feelings, now mostly %s" % who["mood"], 16, UI.PALE, "bold")
	var v: Array = who["moods"].duplicate()
	for m in v:
		m["tone"] = UI.BLOOM if m["name"] in ["joy", "love", "calm", "pride"] else UI.SUN
	y += 26 + meters(Vector2(r.position.x, y + 26), v, r.size.x * 0.5 - 14) + 12
	# company, both ways
	UI.text(self, Vector2(r.position.x, y + 14), "Company", 16, UI.PALE, "bold")
	meters(Vector2(r.position.x, y + 24), [{"name": "had enough", "v": who["crowded"], "tone": UI.SUN.lerp(UI.BLOOD, who["crowded"])}, {"name": "sociable", "v": who["warm"], "tone": UI.BLOOM}], r.size.x * 0.5 - 14)
	y += 24 + 40
	var p: Dictionary = who["plight"]
	if p.is_empty() or p["sure"] < 0.05:
		return
	UI.text(self, Vector2(r.position.x, y + 14), "Thinks they are being held", 16, UI.SUN, "bold")
	UI.tube(self, Rect2(r.position.x + 210, y + 3, 150, 14), p["sure"], UI.BLOOD)
	UI.text(self, Vector2(r.position.x + 376, y + 14), "hope", 14, UI.PALE)
	UI.tube(self, Rect2(r.position.x + 416, y + 3, 100, 14), p["hope"], UI.LEAF)
	var why := []
	for q in p["signs"]:
		if absf(q["v"]) > 0.12:
			why.append("%s%s (%+.1f)" % ["" if q["v"] > 0.0 else "but ", q["text"], q["v"]])
	para(Vector2(r.position.x, y + 18), "; ".join(why) + (". They blame %s." % p["by"] if p["by"] != "" else "."), r.size.x, 14, UI.PAPER, 3)


## What they could find again: where, what for, how well they know it, and who told them.
func _places(r: Rect2) -> void:
	var v: Array = who["places"] + who["seen"]
	for q in who["dreads"]:
		q["dread"] = true
		v.push_front(q)
	if v.is_empty():
		para(r.position, "They could not find their way to anything.", r.size.x, 16, UI.PALE)
	UI.text(self, r.position + Vector2(0, 14), "What they know of where things are. Going over it again makes it firmer; leaving it wears it away.", 13, UI.PALE)
	rows("places", Rect2(r.position + Vector2(0, 24), r.size - Vector2(0, 24)), v.size(), 46.0, func(i: int, b: Rect2):
		var q: Dictionary = v[i]
		var bad: bool = q.has("dread")
		draw_style_box(UI.box(UI.NIGHT if not bad else UI.NIGHT.lerp(UI.BLOOD, 0.18), UI.INK, 1, 8), b.grow_individual(0, 0, -4, -5))
		UI.icon(self, b.position + Vector2(18, 20), "warn" if bad else ("people" if String(q["what"]).begins_with("last seen") else "house"), 22, UI.BLOOD.lightened(0.2) if bad else Color.WHITE)
		UI.text(self, b.position + Vector2(38, 17), q["name"], 15, UI.PAPER, "round", 0, 250)
		UI.text(self, b.position + Vector2(38, 34), "%s, %s" % [q["what"], q["way"]] if q["what"] != "" else q["way"], 12, UI.PALE, "text", 0, 300)
		UI.tube(self, Rect2(b.position.x + 350, b.position.y + 14, 90, 12), q["firm"], UI.SKY)
		UI.text(self, b.position + Vector2(450, 25), "%s%s" % ["%d times" % q["times"] if q["times"] > 1 else "once", ", from %s" % q["from"] if q["from"] != "" else ""], 12, UI.PALE, "text", 0, 160)
		if Rect2(b.position.x + 350, b.position.y + 8, 90, 24).has_point(mouse):
			_tip = "how sure they are of it: %d%%" % int(q["firm"] * 100))


func _flesh(r: Rect2) -> void:
	var v := [{"name": "blood", "v": who["blood"], "tone": UI.BLOOD}, {"name": "breath", "v": who["wind"], "tone": UI.SKY}, {"name": "wits", "v": who["wits"], "tone": UI.PALE}, {"name": "pain", "v": who["pain"], "tone": UI.SUN},
		{"name": "poison", "v": who["toxin"], "tone": UI.LEAF}, {"name": "drink", "v": who["drunk"], "tone": UI.BRASS}, {"name": "illness", "v": who["ill"], "tone": UI.LEAF}, {"name": "warmth", "v": clampf((who["heat"] - 30.0) / 10.0, 0, 1), "tone": UI.BLOOM}]
	var h := meters(r.position, v, r.size.x * 0.5 - 14)
	var y := r.position.y + h + 24
	UI.text(self, Vector2(r.position.x, y), "%.0f cm tall, %.1f degrees" % [who["height"], who["heat"]], 15, UI.PALE)
	y += 10
	var hurts: PackedStringArray = who["hurts"]
	if hurts.is_empty():
		para(Vector2(r.position.x, y), "Not a mark on them.", r.size.x, 17)
	for i in hurts.size():
		UI.icon(self, Vector2(r.position.x + 12, y + 18 + i * 28), "bandage", 22)
		UI.text(self, Vector2(r.position.x + 32, y + 24 + i * 28), hurts[i], 16, UI.SUN)


func _ties(r: Rect2) -> void:
	var v: Array = who["ties"]
	rows("ties", r, v.size(), 44.0, func(i: int, b: Rect2):
		var t: Dictionary = v[i]
		var k := "tie%d" % i
		draw_style_box(UI.box(UI.NIGHT.lerp(UI.ENAMEL, 0.3 * snappedf(warm(k), 0.25)), UI.INK, 1, 8), b.grow_individual(0, 0, -4, -5))
		UI.text(self, b.position + Vector2(12, 25), t["name"], 16, UI.PAPER if t["alive"] else Color(UI.PALE, 0.5), "round")
		UI.text(self, b.position + Vector2(210, 25), "" if t["kin"] == "None" else String(t["kin"]).to_lower(), 14, UI.PALE)
		for j in 4:
			var c: float = t[["like", "trust", "love", "fear"][j]]
			var q := Rect2(b.position.x + 300 + j * 68, b.position.y + 13, 58, 12)
			UI.tube(self, q, (c + 1.0) * 0.5 if j < 2 else c, [UI.mood((c + 1.0) * 0.5), UI.SKY, UI.BLOOM, UI.SUN][j])
			if q.has_point(mouse):
				_tip = ["likes", "trusts", "loves", "fears"][j]
		hot(k, b, func(): id = t["id"]; who = world.person(id); world.sitter(id)))


func _skills(r: Rect2) -> void:
	meters(r.position, who["skills"].map(func(s): return {"name": s["name"], "v": s["v"], "tone": UI.SKY}), r.size.x * 0.5 - 14)


func _memory(r: Rect2) -> void:
	var v: Array = who["memory"]
	if v.is_empty():
		para(r.position, "Nothing worth keeping, or nothing they will admit to.", r.size.x, 16, UI.PALE)
	rows("mem", r, v.size(), 50.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		UI.icon(self, b.position + Vector2(14, 20), "joy" if m["feel"] > 0.2 else ("sad" if m["feel"] < -0.2 else "mind"), 24)
		para(b.position + Vector2(34, -2), m["text"], b.size.x - 40, 14, UI.PAPER.darkened(0.4 * (1.0 - m["sure"])), 2)
		var when := "today" if m["days"] < 1.0 else ("%d days ago" % int(m["days"]) if m["days"] < 60.0 else "%d years ago" % maxi(int(m["days"] / 48.0), 1))
		UI.text(self, b.position + Vector2(b.size.x - 8, 44), when + (", from %s" % m["from"] if m["from"] != "" else ""), 12, UI.PALE, "text", 2))


## Only what they have told themselves: a mind of their own writes here.
func _journal(r: Rect2) -> void:
	var j: Dictionary = world.journal(id)
	var y := r.position.y
	var plan: Array = j.get("plan", [])
	if plan.size() > 0:
		UI.text(self, Vector2(r.position.x, y + 14), "Means to", 16, UI.PALE, "bold")
		y += 20
		for i in mini(plan.size(), 5):
			UI.icon(self, Vector2(r.position.x + 12, y + 12), "arrow", 18)
			y += maxf(para(Vector2(r.position.x + 28, y), plan[i], r.size.x - 34, 15, UI.BLOOM, 2), 20) + 4
		y += 8
	var v: Array = j.get("notes", [])
	if v.is_empty():
		para(Vector2(r.position.x, y), "An empty book. People write in it when a language model does their thinking, or when somebody says something worth keeping.", r.size.x, 16, UI.PALE)
	rows("jot", Rect2(r.position.x, y, r.size.x, r.end.y - y), v.size(), 58.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		draw_rect(Rect2(b.position + Vector2(0, 5), Vector2(4, 44)), UI.SUN.lerp(UI.PALE, 1.0 - m["weight"]))
		para(b.position + Vector2(14, -2), m["text"], b.size.x - 22, 14, UI.PAPER, 2)
		UI.text(self, b.position + Vector2(b.size.x - 8, 50), "today" if m["days"] < 1.0 else "%d days ago" % int(m["days"]), 12, UI.PALE, "text", 2))
