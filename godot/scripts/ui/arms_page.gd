class_name ArmsPage
extends RefCounted
## What there is to tell of somebody and weapons, on the page about them (`person.gd`, whose brushes it uses): what they could
## work if somebody gave it to them, what they carry, what they cannot get out of their head, and what they have not got over.
## None of it is said of a child.

const LEAVES := [["What they are good at", "medal"], ["With a weapon", "pistol"]]
const WELL := 0.55  # who knows so much of a sort of weapon can work it; below the second, they pull at things
const SOME := 0.30

static var _minds := {}  # what somebody makes of this one and that


## The page about skills. Whoever is grown has another leaf to it.
static func skills(p: Screen, r: Rect2) -> void:
	if not p.who["adult"]:
		p._skills(r)
		return
	p.tabs("with", Rect2(r.position, Vector2(r.size.x, 32)), LEAVES, p.leaf, func(i): p.leaf = i; p._turned = p.age)
	var q := Rect2(r.position + Vector2(0, 42), r.size - Vector2(0, 42))
	if p.leaf == 1:
		_arms(p, q)
	else:
		p._skills(q)


static func _arms(p: Screen, r: Rect2) -> void:
	var who: Dictionary = p.who
	# those they would manage best first
	var v: Array = who["knows"].duplicate()
	v.sort_custom(func(a, b): return a["v"] > b["v"])
	var h := UI.heading(p, r.position, "What they could work, if somebody gave it to them" if who["alive"] else "What they could work", r.size.x)
	var half := (r.size.x - 16.0) * 0.5
	var per := ceili(v.size() * 0.5)
	for i in v.size():
		var n: float = v[i]["v"]
		var b := Rect2(r.position + Vector2((i / per) * (half + 16.0), h + (i % per) * 28.0), Vector2(half, 28))
		p._gauge(b, i % per, "", UI.titled(v[i]["name"]), n, "green" if n > WELL else ("amber" if n >= SOME else "red"), n < 0.08)
		var t: Texture2D = p.world.icon(v[i]["id"], 0) if v[i].has("id") else null
		if t:
			p.draw_texture_rect(t, Rect2(b.position + Vector2(5, 1), Vector2(24, 24)), false, Color(1, 1, 1, 1.0 if n >= SOME else 0.45))
	var y := r.position.y + h + per * 28.0 + 12.0
	# ---- what they have on them
	var own: Array = who["bag"].filter(func(s): return s is Dictionary and s.has("tone"))
	var top := y + UI.heading(p, Vector2(r.position.x, y), "What they carry", half)
	if own.is_empty():
		UI.text(p, Vector2(r.position.x + 2, top + 14), "Nothing that would frighten anybody.", 15, UI.DIM)
	for i in mini(own.size(), int((r.end.y - top) / 43.4)):
		var s: Dictionary = own[i]
		var k := "arm%d" % i
		var c: Rect2 = p._line(Rect2(r.position.x, top + i * 43.4, half, 43.4), 1, p.warm(k) > 0.3)
		var q: Rect2 = p._cell(c)
		UI.stack(p, q, s, p.world)
		UI.text(p, c.position + Vector2(43, 16.4), UI.titled(s["name"]), 15, s["tone"], "label", 0, half - 130.0)
		UI.text(p, c.position + Vector2(43, 32.6), Screen.sentence(ArmsCard.about(s, p.world).get("about", "")), 13, p.SUB, "text", 0, half - 130.0)
		if s["room"] > 0:
			UI.text(p, Vector2(c.end.x - 9, c.get_center().y + 5), "%d of %d" % [s["load"], s["room"]], 14, UI.TEXT if s["load"] > 0 else p.LACK, "label", 2)
		p.hot(k, c, Callable())
		if p.over == k:
			p._card = [s, mind_of(p, s)]
	# ---- what they want, and what they have not got over
	var x := r.position.x + half + 16.0
	var wish: String = who["arms"]["wish"]
	if wish != "":
		y += UI.heading(p, Vector2(x, y), "Would give a good deal for", half, UI.AMBER)
		y += p.para(Vector2(x + 2, y - 5), Screen.sentence(wish) + ".", half - 4, 15, Color("ffd9a0"), 2) + 10.0
	sore(p, Rect2(x, y, half, r.end.y - y), wish == "")


## What was done to them with a weapon, and how much of it is still there; as many lines as there is room for.
static func sore(p: Screen, r: Rect2, always := false) -> void:
	var v: Array = p.who["arms"]["sore"]
	var most := int((r.size.y - 22.0) / 28.0)
	if most < 1 or v.is_empty() and not always:
		return
	var y := r.position.y + UI.heading(p, r.position, "Has not got over being" if not v.is_empty() else "Has not got over", r.size.x, UI.RED if not v.is_empty() else UI.GLOW)
	if v.is_empty():
		UI.text(p, Vector2(r.position.x + 2, y + 14), "Nothing that was ever done to them.", 15, UI.DIM)
	for i in mini(v.size(), most):
		var b := UI.snap(Rect2(r.position.x, y + i * 28.0, r.size.x, 26))
		p.draw_rect(b, Color("3a0616"))
		UI.hair(p, Rect2(b.position, Vector2(3, b.size.y)), UI.RED)
		var g := minf(b.size.x * 0.22, 130.0)
		var s: String = v[i]["text"]
		UI.text(p, b.position + Vector2(12, 18), s, 14, Color("ffc2cc"), "text", 0, b.size.x - g - 30.0)
		UI.bar(p, Rect2(b.end.x - g - 8.0, b.position.y + 6, g, 14), v[i]["v"], "red")
		if b.has_point(p.mouse):
			p._tip = Screen.sentence(s) + "."


## What they make of one in particular, in a sentence or two; nothing of whatever is no weapon.
static func mind_of(p: Screen, s: Variant) -> String:
	if not s is Dictionary or not s.has("tone") or p.id < 2:
		return ""
	var k := "%d %d" % [p.id, s["look"]]
	var d: Dictionary = p.world.arm_mind(p.id, s["look"])
	if not d.is_empty() or not _minds.has(k):
		if _minds.size() > 300:
			_minds.clear()
		_minds[k] = " ".join(d.get("mind", []).map(func(m): return m[0]))
	return _minds[k]
