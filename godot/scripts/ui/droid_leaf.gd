class_name DroidLeaf
extends RefCounted
## What there is to tell of an android on the pages about people in general: in place of blood and breath, the six parts of it,
## whose each was, how full its cell is and how it bears all that. (`person.gd`, whose brushes it uses.) Whoever wants to lay a
## hand on it goes on from here to its own page.

const SIX := ["head", "torso", "left_arm", "right_arm", "left_leg", "right_leg"]


static func parts(p: Screen, r: Rect2) -> void:
	var d: Dictionary = _of(p)
	if d.is_empty():
		p.nothing(r, "part_head", "There is nobody left in it.")
		return
	var w := 560.0
	var y := r.position.y + UI.heading(p, r.position, "What it is made of", w)
	var h := minf((r.end.y - y - 50.0) / 6.0, 74.0)
	for i in SIX.size():
		var at: String = SIX[i]
		var s = d["parts"].get(at)
		var k := "seat" + at
		var c: Rect2 = p._line(Rect2(r.position.x, y + i * h, w, h), 1 if s is Dictionary else 0, p.warm(k) > 0.3)
		var q: Rect2 = p._cell(c, s is Dictionary)
		var x := q.end.x + 12.0
		var mid := c.get_center().y
		if not s is Dictionary:
			var can: bool = d["sockets"].has(at)
			UI.icon(p, q.get_center(), DroidCard.SIGN[at], q.size.y * 0.66, Color(UI.RED, 0.6) if can else UI.FAINT)
			UI.text(p, Vector2(x, mid - 3), p.sentence(DroidCard.called(at)), 15, p.LACK if can else p.PALE, "label")
			UI.text(p, Vector2(x, mid + 15), "There is none." if can else ("That body has no socket for one." if d["parts"].has("torso") else "There is no body to fit one to."), 13, p.LACK if can else p.PALE)
			continue
		UI.stack(p, q, s, p.world)
		var a := DroidCard.about(s, p.world)
		UI.text(p, Vector2(x, mid - 3), UI.titled(a.get("plain", s["name"])), 15, p.NAME, "label", 0, 270.0)
		UI.text(p, Vector2(x, mid + 15), "It is who it is." if at == "head" else ("It came with this one." if s["mine"] else (a["lines"][0][1] if a.has("lines") else "")), 13, p.SUB, "text", 0, 300.0)
		DroidCard.pips(p, Vector2(c.end.x - 12.0, mid - 8.0), s["grade"], s["hue"])
		UI.text(p, Vector2(c.end.x - 12.0, mid + 15.0), s["grade_name"] if at == "head" else "%s, %s" % [s["grade_name"], "its own" if s["own"] > 0.8 or s["mine"] else ("used to it" if s["own"] > 0.4 else "a stranger's")], 13, s["hue"], "bold", 2)
		p.hot(k, c, func(): p.game.open("droid", {"id": p.id, "tab": 1}), "")
		if p.over == k:
			p._card = [s, "Press to look it over."]
	p.button("whole", Rect2(r.position.x, r.end.y - 42, w, 40), "Look it over, and see what will fit", func(): p.game.open("droid", {"id": p.id}), {"emblem": "droid", "size": 16, "tone": "amber"})
	# ---- and how it is
	var x := r.position.x + w + 24.0
	var z := r.end.x - x
	y = r.position.y + UI.heading(p, Vector2(x, r.position.y), "How it is", z)
	p._gauge(Rect2(x, y, z, 32), 0, "cell", "Cell", d["charge"], UI.tone(d["charge"]))
	p._gauge(Rect2(x, y + 32, z, 32), 1, "part", "Whole", d["health"], UI.tone(d["health"]))
	p._gauge(Rect2(x, y + 64, z, 32), 2, "comfort", "Bears it", 1.0 - d["dread"], UI.tone(1.0 - d["dread"]))
	p._gauge(Rect2(x, y + 96, z, 32), 3, "knot", "Governor", d["govern"], "ice")
	y += 140.0
	for l: Array in [["droid", d["whose"], "Whose"], ["toolbox", d["serves"] if d["serves"] != "" else "nothing", "Works as"], ["figure", d["goes"], "Goes"], ["coin", "¤%.0f" % d["worth"], "Worth"]]:
		var b := UI.snap(Rect2(x, y, z, 30))
		p.draw_rect(b, p.LINE_LOW)
		UI.sign_at(p, Vector2(b.position.x + 17, b.get_center().y), l[0], 17.0)
		UI.text(p, Vector2(b.position.x + 36, b.get_center().y + 5), l[2], 14, p.SUB)
		UI.text(p, Vector2(b.end.x - 10, b.get_center().y + 5), l[1], 14, p.NAME, "label", 2, z - 120.0)
		y += 33.0
	if d["say"] != "":
		y += 8.0
		y += UI.heading(p, Vector2(x, y), "In its own words", z, UI.CYAN)
		p.para(Vector2(x + 2, y - 6), "\"%s\"" % d["say"], z - 6.0, 16, UI.CYAN, 4)


## (Asked for twice a second, however often the page is painted.)
static var _had := [0, 0, {}]


static func _of(p: Screen) -> Dictionary:
	var now := Time.get_ticks_msec()
	if _had[0] != p.id or now - int(_had[1]) > 500:
		_had = [p.id, now, p.world.droid(p.id)]
	return _had[2]
