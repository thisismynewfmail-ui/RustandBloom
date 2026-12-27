extends Screen
## Everything a careful observer could write down about somebody (F2).

const TABS := [["Pockets", "pack"], ["Life", "book"], ["Mind", "mind"], ["Body", "body"], ["Ties", "people"], ["Skills", "chip"], ["Memory", "disk"], ["Places", "map"], ["Journal", "pen"]]

var id := 0
var tab := 0
var who := {}
var face: Mirror
var turn := 0.0
var _t := 0.0
var _minds := {}  # what they make of this weapon and that


func begin(o: Dictionary) -> void:
	id = o["id"]
	tab = clampi(int(o.get("tab", 0)), 0, TABS.size() - 1)
	face = Mirror.new(Vector2i(450, 705), false)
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
	var r := Rect2((size - Vector2(1270, 716)) * 0.5, Vector2(1270, 716))
	var q := sheet(r, who["name"], "search", "lamp_green" if who["alive"] else "lamp_red")
	var p := Rect2(q.position, Vector2(310, 486))
	draw_rect(p, Color("021712"))
	for i in 11:
		UI.hair(self, Rect2(p.position.x, p.position.y + 22 + i * 44.0, p.size.x, 1), Color(UI.GLOW, 0.06))
	for i in 7:
		UI.hair(self, Rect2(p.position.x + 22 + i * 44.0, p.position.y, 1, p.size.y), Color(UI.GLOW, 0.05))
	draw_texture_rect(face.get_texture(), Rect2(p.position + Vector2(0, 0), Vector2(310, 486)), false)
	UI.scan(self, p, 0.8)
	UI.frame(self, p, UI.EDGE)
	UI.brackets(self, p.grow(-7), UI.DIM, 16.0, 1.5)
	hot("spin", p, Callable(), "Drag to turn")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse
	# who it is
	var c := Rect2(p.position.x, p.end.y + 10, p.size.x, q.end.y - p.end.y - 10)
	UI.card(self, c)
	UI.lit(self, c.position + Vector2(12, 26), who["name"], 19, UI.GLOW, "label", 0, c.size.x - 24)
	UI.text(self, c.position + Vector2(12, 47), "%s, %d, of %s" % [String(who["role"]).capitalize(), int(who["age"]), who["town"]], 16, Color("b4ffe8"), "text", 0, c.size.x - 24)
	var y := c.position.y + 50
	y += para(Vector2(c.position.x + 12, y), sentence(who["status"]), c.size.x - 24, 15, UI.TEXT, 2)
	para(Vector2(c.position.x + 12, y + 1), ", ".join(who["tags"]), c.size.x - 24, 15, UI.AMBER, 2)
	# the pages, down the side
	for i in TABS.size():
		button("t%d" % i, Rect2(q.position.x + 326, q.position.y + i * 56, 150, 48), TABS[i][0], func(): tab = i, {"icon": TABS[i][1], "on": i == tab, "left": true, "size": 16})
	var z := Rect2(q.position.x + 490, q.position.y, q.size.x - 490, q.size.y)
	UI.card(self, z, UI.ROW_LOW, UI.EDGE)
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
	var y := r.position.y
	y += UI.heading(self, Vector2(r.position.x, y), "Carries, with %.0f coins" % who["coins"], r.size.x)
	# those who trust you, or cannot stop you, let you help yourself
	var open: bool = who["follows"] or not who["alive"] or game.args.has("god") or world.gardening()
	var px := (r.size.x - 4.0) / 9.0 - UI.GAP
	if open:
		grid(id, Vector2(r.position.x + 2, y + 2), 0, 24, 9, px, "me")
	else:
		var v: Array = who["bag"]
		for i in 24:
			var b := Rect2(Vector2(r.position.x + 2 + (i % 9) * (px + UI.GAP), y + 2 + (i / 9) * (px + UI.GAP)), Vector2(px, px))
			var it = v[i] if i < v.size() else null
			UI.slot(self, b, false, it is Dictionary and b.has_point(mouse))
			UI.stack(self, b, it, world)
			if it is Dictionary and b.has_point(mouse):
				_card = [it, ("It belongs to %s. %s" % [who["given"], _mind_of(it)]).strip_edges()]
	for i in 3:
		UI.stud(self, Rect2(Vector2(r.position.x + 2 + (6 + i) * (px + UI.GAP), y + 2 + 2 * (px + UI.GAP)), Vector2(px, px)))
	y += 3 * (px + UI.GAP) + 14
	y += UI.heading(self, Vector2(r.position.x, y), "Wears", r.size.x)
	var n := 0
	for w in who["wear"]:
		if not w.has("item"):
			continue
		var b := Rect2(r.position.x + 2 + (n % 9) * (px + UI.GAP), y + 2 + (n / 9) * (px + 20), px, px)
		n += 1
		UI.slot(self, b, false, b.has_point(mouse))
		UI.stack(self, b, w["item"], world, w["off"])
		var word: String = {"InnerTop": "vest", "OuterTop": "top", "InnerBottom": "pants", "OuterBottom": "legs", "FeetInner": "socks", "FeetOuter": "shoes"}.get(w["slot"], String(w["slot"]).to_lower())
		UI.text(self, Vector2(b.get_center().x, b.end.y + 14), word, 12, UI.DIM, "text", 1)
		if b.has_point(mouse):
			_card = [w["item"], ""]
	if open:
		var h := r.end.y - 88
		UI.heading(self, Vector2(r.position.x, h), "What you carry: shift-click to pass things across", r.size.x)
		grid("me", Vector2(r.position.x + 2, h + 27), 0, 9, 9, minf(px, 58.0), id)
	if _card is Array and _card[1] == "" and _card[0].has("tone") and id > 1:
		# their own, or one of yours: what they make of it
		_card[1] = _mind_of(_card[0])


## What they make of a weapon of theirs, in a sentence or two.
func _mind_of(it: Dictionary) -> String:
	if not it.has("tone"):
		return ""
	var k := "%d %d" % [id, it["look"]]
	var d: Dictionary = world.arm_mind(id, it["look"])
	if not d.is_empty() or not _minds.has(k):
		_minds[k] = " ".join(d.get("mind", []).map(func(m): return m[0]))
	return _minds[k]


func _life(r: Rect2) -> void:
	var y := r.position.y
	y += UI.heading(self, r.position, "What there is to tell", r.size.x)
	y += para(Vector2(r.position.x + 2, y - 4), who["story"], r.size.x - 4, 17) + 16
	y += UI.heading(self, Vector2(r.position.x, y), "Hopes to", r.size.x, UI.ROSE)
	y += para(Vector2(r.position.x + 2, y - 4), who["dream"], r.size.x - 4, 17, Color("ffc4d8")) + 14
	for l in [["heart", "Married to %s." % who["partner"], who["partner"] != "", UI.ROSE], ["baby", "Expecting a child.", who["expecting"], UI.ROSE], ["cuffs", "Wanted, for %.0f coins." % who["wanted"], who["wanted"] > 0.5, UI.AMBER]]:
		if l[2]:
			UI.icon(self, Vector2(r.position.x + 13, y + 14), l[0], 21, l[3])
			UI.text(self, Vector2(r.position.x + 34, y + 20), l[1], 17, l[3])
			y += 32


func _mind(r: Rect2) -> void:
	var fate: Dictionary = who["fate"]
	var held := "" if not (fate["paused"] or fate["sated"] or fate["god"]) else " (%s)" % ", ".join([["god", "in God Mode"], ["paused", "meters paused"], ["sated", "never hungry or thirsty"]].filter(func(q): return fate[q[0]]).map(func(q): return q[1]))
	var w := r.size.x * 0.5 - 12
	var y := r.position.y
	y += UI.heading(self, r.position, "Needs" + held, r.size.x)
	y += meters(Vector2(r.position.x, y - 4), who["needs"], w) + 8
	y += UI.heading(self, Vector2(r.position.x, y), "Feelings, now mostly %s" % who["mood"], r.size.x)
	var v: Array = who["moods"].duplicate()
	for m in v:
		m["tone"] = "green" if m["name"] in ["joy", "love", "calm", "pride"] else ("red" if m["name"] in ["anger", "fear", "pain", "grief"] else "amber")
	y += meters(Vector2(r.position.x, y - 4), v, w) + 8
	# company, both ways
	y += UI.heading(self, Vector2(r.position.x, y), "Company", r.size.x)
	y += meters(Vector2(r.position.x, y - 4), [{"name": "had enough", "v": who["crowded"], "tone": "red" if who["crowded"] > 0.6 else "amber"}, {"name": "sociable", "v": who["warm"], "tone": "ice"}], w) + 8
	# what was done to them with a weapon, and how much of it is still there
	var bad: Array = who["arms"]["sore"]
	if not bad.is_empty():
		y += UI.heading(self, Vector2(r.position.x, y), "Has not got over being", r.size.x, UI.RED)
		for i in mini(bad.size(), 4):
			var b := Rect2(r.position.x, y - 4, r.size.x, 24)
			UI.row(self, b, i)
			UI.icon(self, b.position + Vector2(13, 12), "warn", 13, UI.RED)
			UI.text(self, b.position + Vector2(28, 17), bad[i]["text"], 15, Color("ffc2cc"), "text", 0, r.size.x - 190.0)
			UI.bar(self, Rect2(b.end.x - 150, b.position.y + 5, 142, 14), bad[i]["v"], "red")
			y += 24.0
		y += 12.0
	var p: Dictionary = who["plight"]
	if p.is_empty() or p["sure"] < 0.05:
		return
	y += UI.heading(self, Vector2(r.position.x, y), "Thinks they are being held", r.size.x, UI.RED)
	y += meters(Vector2(r.position.x, y - 4), [{"name": "sure of it", "v": p["sure"], "tone": "red"}, {"name": "hope", "v": p["hope"], "tone": "green"}], w)
	var why := []
	for q in p["signs"]:
		if absf(q["v"]) > 0.12:
			why.append("%s%s (%+.1f)" % ["" if q["v"] > 0.0 else "but ", q["text"], q["v"]])
	para(Vector2(r.position.x + 2, y - 2), "; ".join(why) + (". They blame %s." % p["by"] if p["by"] != "" else "."), r.size.x - 4, 15, Color("ffc2cc"), 3)


## What they could find again: where, what for, how well they know it, and who told them.
func _places(r: Rect2) -> void:
	var v: Array = who["places"] + who["seen"]
	for q in who["dreads"]:
		q["dread"] = true
		v.push_front(q)
	if v.is_empty():
		nothing(r, "map", "They could not find their way to anything.")
		return
	UI.text(self, r.position + Vector2(2, 14), "What they know of where things are. Going over it again makes it firmer; leaving it wears it away.", 14, UI.DIM, "text", 0, r.size.x)
	rows("places", Rect2(r.position + Vector2(0, 26), r.size - Vector2(0, 26)), v.size(), 48.0, func(i: int, b: Rect2):
		var q: Dictionary = v[i]
		var bad: bool = q.has("dread")
		UI.row(self, b, i)
		if bad:
			draw_rect(b, Color(UI.WINE, 0.7))
		UI.icon(self, b.position + Vector2(22, 24), "warn" if bad else ("people" if String(q["what"]).begins_with("last seen") else "house"), 21, UI.RED if bad else UI.GLOW)
		UI.text(self, b.position + Vector2(44, 21), q["name"], 16, UI.GLOW if not bad else Color("ffb0bc"), "label", 0, 320)
		UI.text(self, b.position + Vector2(44, 40), "%s, %s" % [q["what"], q["way"]] if q["what"] != "" else q["way"], 14, UI.DIM, "text", 0, 320)
		var g := Rect2(b.position.x + 376, b.position.y + 16, 100, 15)
		UI.bar(self, g, q["firm"], "ice")
		UI.text(self, b.position + Vector2(488, 29), "%s%s" % ["%d times" % q["times"] if q["times"] > 1 else "once", ", from %s" % q["from"] if q["from"] != "" else ""], 14, UI.TEXT, "text", 0, b.size.x - 496)
		if g.grow(6).has_point(mouse):
			_tip = "how sure they are of it: %d%%" % int(q["firm"] * 100))


func _flesh(r: Rect2) -> void:
	var v := [{"name": "blood", "v": who["blood"], "tone": "red"}, {"name": "breath", "v": who["wind"], "tone": "ice"}, {"name": "wits", "v": who["wits"], "tone": "green"}, {"name": "pain", "v": who["pain"], "tone": "amber"},
		{"name": "poison", "v": who["toxin"], "tone": "amber"}, {"name": "drink", "v": who["drunk"], "tone": "amber"}, {"name": "illness", "v": who["ill"], "tone": "red"}, {"name": "warmth", "v": clampf((who["heat"] - 30.0) / 10.0, 0, 1), "tone": "green"}]
	var y := r.position.y
	y += UI.heading(self, r.position, "Signs of life", r.size.x)
	y += meters(Vector2(r.position.x, y - 4), v, r.size.x * 0.5 - 12) + 6
	UI.text(self, Vector2(r.position.x + 2, y + 14), "%.0f cm tall, %.1f degrees" % [who["height"], who["heat"]], 16, UI.TEXT)
	y += 32
	y += UI.heading(self, Vector2(r.position.x, y), "What is wrong with them", r.size.x, UI.AMBER)
	var hurts: PackedStringArray = who["hurts"]
	if hurts.is_empty():
		UI.text(self, Vector2(r.position.x + 2, y + 14), "Not a mark on them.", 17, UI.TEXT)
	for i in hurts.size():
		if y + i * 34 + 34 > r.end.y:
			break
		var b := Rect2(r.position.x, y + i * 34, r.size.x, 34)
		UI.row(self, b, i)
		UI.icon(self, b.position + Vector2(20, 17), "bandage", 20, UI.AMBER)
		UI.text(self, b.position + Vector2(42, 23), hurts[i], 16, Color("ffd9a0"), "text", 0, r.size.x - 50)


func _ties(r: Rect2) -> void:
	var v: Array = who["ties"]
	if v.is_empty():
		nothing(r, "people", "Nobody at all.")
		return
	for j in 4:
		UI.text(self, r.position + Vector2(322 + j * 88, 14), ["LIKES", "TRUSTS", "LOVES", "FEARS"][j], 12, UI.DIM, "label")
	rows("ties", Rect2(r.position + Vector2(0, 21), r.size - Vector2(0, 21)), v.size(), 42.0, func(i: int, b: Rect2):
		var t: Dictionary = v[i]
		var k := "tie%d" % i
		UI.row(self, b, i, false, warm(k) > 0.3)
		UI.text(self, b.position + Vector2(14, 27), t["name"], 16, UI.GLOW if t["alive"] else UI.DIM, "label", 0, 200)
		UI.text(self, b.position + Vector2(220, 27), "" if t["kin"] == "None" else String(t["kin"]).to_lower(), 15, UI.TEXT, "text", 0, 96)
		for j in 4:
			var c: float = t[["like", "trust", "love", "fear"][j]]
			var n := (c + 1.0) * 0.5 if j < 2 else c
			var q := Rect2(b.position.x + 322 + j * 88, b.position.y + 13, 78, 15)
			UI.bar(self, q, n, [UI.tone(n), "ice", "red", "amber"][j])
			if q.has_point(mouse):
				_tip = "%s: %d%%" % [["likes", "trusts", "loves", "fears"][j], int(c * 100.0)]
		hot(k, b, func(): id = t["id"]; who = world.person(id); world.sitter(id)))


func _skills(r: Rect2) -> void:
	var h := UI.heading(self, r.position, "What they are good at", r.size.x)
	h += meters(r.position + Vector2(0, h - 4), who["skills"].map(func(s): return {"name": s["name"], "v": s["v"], "tone": "ice"}), r.size.x * 0.5 - 12) + 8
	# what they could do with a weapon if somebody gave them one: those they would manage first
	var v: Array = who.get("knows", []).duplicate()
	v.sort_custom(func(a, b): return a["v"] > b["v"])
	h += UI.heading(self, r.position + Vector2(0, h), "Weapons they could work", r.size.x)
	h += meters(r.position + Vector2(0, h - 4), v.map(func(s): return {"name": s["name"], "v": s["v"], "tone": "green" if s["v"] > 0.55 else ("amber" if s["v"] >= 0.3 else "red")}), r.size.x * 0.5 - 12) + 6
	# the ones they have on them, and the one they cannot get out of their head
	var x := r.position.x
	for q in [["Carries", who["arms"]["own"], UI.TEXT], ["Would give a good deal for", who["arms"]["wish"], Color("ffd9a0")]]:
		if q[1] != "":
			UI.text(self, Vector2(x, r.position.y + h + 13), q[0].to_upper(), 12, UI.DIM, "label")
			para(Vector2(x, r.position.y + h + 14), q[1], r.size.x * 0.5 - 12, 15, q[2], 2)
		x += r.size.x * 0.5 + 8


func _memory(r: Rect2) -> void:
	var v: Array = who["memory"]
	if v.is_empty():
		nothing(r, "disk", "Nothing worth keeping, or nothing they will admit to.")
		return
	rows("mem", r, v.size(), 60.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		UI.row(self, b, i)
		var good: bool = m["feel"] > 0.2
		var bad: bool = m["feel"] < -0.2
		UI.icon(self, b.position + Vector2(24, 29), "joy" if good else ("sad" if bad else "mind"), 25, UI.GLOW if good else (UI.RED if bad else UI.DIM))
		para(b.position + Vector2(48, -1), m["text"], b.size.x - 60, 15, UI.TEXT.darkened(0.45 * (1.0 - m["sure"])), 2)
		var when := "today" if m["days"] < 1.0 else ("%d days ago" % int(m["days"]) if m["days"] < 60.0 else "%d years ago" % maxi(int(m["days"] / 48.0), 1))
		UI.text(self, b.position + Vector2(b.size.x - 10, 54), when + (", from %s" % m["from"] if m["from"] != "" else ""), 13, UI.DIM, "text", 2))


## Only what they have told themselves: a mind of their own writes here.
func _journal(r: Rect2) -> void:
	var j: Dictionary = world.journal(id)
	var y := r.position.y
	var plan: Array = j.get("plan", [])
	if plan.size() > 0:
		y += UI.heading(self, Vector2(r.position.x, y), "Means to", r.size.x)
		for i in mini(plan.size(), 5):
			UI.icon(self, Vector2(r.position.x + 13, y + 11), "arrow", 15, UI.AMBER)
			y += maxf(para(Vector2(r.position.x + 30, y - 2), plan[i], r.size.x - 34, 16, Color("ffd9a0"), 2), 20) + 5
		y += 8
	var v: Array = j.get("notes", [])
	if v.is_empty():
		nothing(Rect2(r.position.x, y, r.size.x, r.end.y - y), "pen", "An empty book. People write in it when a language model does their thinking, or when somebody says something worth keeping.")
		return
	rows("jot", Rect2(r.position.x, y, r.size.x, r.end.y - y), v.size(), 62.0, func(i: int, b: Rect2):
		var m: Dictionary = v[i]
		UI.row(self, b, i)
		draw_rect(Rect2(b.position, Vector2(4, b.size.y)), UI.AMBER.lerp(UI.FAINT, 1.0 - m["weight"]))
		para(b.position + Vector2(16, 0), m["text"], b.size.x - 28, 15, UI.TEXT, 2)
		UI.text(self, b.position + Vector2(b.size.x - 10, 56), "today" if m["days"] < 1.0 else "%d days ago" % int(m["days"]), 13, UI.DIM, "text", 2))
