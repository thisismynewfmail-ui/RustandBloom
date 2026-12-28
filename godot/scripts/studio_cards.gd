extends RefCounted
## Weapons as the interface shows them, with no world to go with them: cards, slots, and what is on the screen of whoever
## has one in hand. A few seconds a picture.
##   tools/shot.sh /abs/out.png 1600x900 -- mode=cards class=rifle maker=cinderlock grade=3 seed=1
##   tools/shot.sh /abs/out.png 1600x900 -- mode=cards ticket=some_sort_of_lamp know=0.9
##   tools/shot.sh /abs/out.png 1600x900 -- mode=hud class=shotgun charge=0.6 heat=0.3 jam lying=pistol named ui=0.8
##   tools/shot.sh /abs/out.png 1600x900 -- mode=hud class=long aim glass=2 near=4


## A page that paints whatever it is told to.
class Sheet:
	extends Control
	var what: Callable

	func _init() -> void:
		set_anchors_preset(Control.PRESET_FULL_RECT)
		texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
		texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED

	func _draw() -> void:
		UI.tune(self)
		what.call(self)


## As much of a game as the screen of somebody standing about needs.
class Idle:
	extends Node
	var player := Body.new()
	var screen = null
	var args := {}

	func busy() -> bool:
		return false

	func marks() -> Array:
		return []

	func sound(_n: String, _v := 1.0) -> void:
		pass

	func vitals() -> void:
		pass


class Body:
	extends Node3D
	var ride := {}
	var third := 0
	var fly := false
	var aloft := false
	var _ways := 0.0

	func reload() -> void:
		pass


## A weapon by what it is asked to be: words of `arm_lists`, or the beginnings of them.
static func piece(w: BloomWorld, o: Dictionary, seed_value: int) -> Dictionary:
	var l: Dictionary = w.arm_lists()
	var q := {}
	for k: String in ["class", "maker", "grade", "load"]:
		var n := String(o.get(k, "")).to_lower().replace("_", " ")
		q[k] = 0
		if k == "grade" and n.is_valid_int():
			q[k] = int(n) + 1
		elif n != "":
			for j in l[k].size():
				if String(l[k][j]).to_lower().begins_with(n) and q[k] == 0:
					q[k] = j
	return w.arm_roll(q, seed_value)


static func _page(st: Node3D, what: Callable) -> Control:
	var l := CanvasLayer.new()
	st.add_child(l)
	var s := Sheet.new()
	s.what = what
	l.add_child(s)
	return s


## Draw, and draw again until every picture on the page is there: that is, until nobody has asked for one in vain for a while.
static func _dry(st: Node3D, c: Control) -> void:
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < 90000 and (ArmsCard.wet() > 0 or Time.get_ticks_msec() - t < 1000):
		c.queue_redraw()
		await st.get_tree().process_frame
	print("pictures after %d ms" % (Time.get_ticks_msec() - t))


## A wall of cards, each held against the one before it, and all of them again as small as they are in a bag.
static func fill(st: Node3D, args: Dictionary) -> void:
	var w := BloomWorld.new()
	st.add_child(w)
	var v := []
	var n := int(args.get("seed", "1"))
	for i in 26:
		var o := args.duplicate()
		for k in ["class", "maker", "grade", "load"]:
			# (a list goes round)
			var some := String(args.get(k, "")).split(",", false)
			if not some.is_empty():
				o[k] = some[i % some.size()]
		var p := piece(w, o, n + i)
		if p.is_empty():
			continue
		if args.has("ticket"):
			# second hand, from somebody who had no idea; and how much one knows of such things oneself
			p.merge({"ticket": String(args["ticket"]).replace("_", " "), "name": String(args["ticket"]).replace("_", " "), "tone": Color("d8d4cc")}, true)
			ArmsCard.about(p, w)["know"] = float(args.get("know", "0"))
		v.append(p)
	var c := _page(st, func(q: Control) -> void:
		q.draw_rect(Rect2(Vector2.ZERO, q.size), Color("2a3a36"))
		var across := int((q.size.x - 80.0) / (ArmsCard.WIDE + 14.0))
		var y := [12.0]
		y.resize(across)
		y.fill(12.0)
		for i in v.size():
			var k := i % across
			var h := ArmsCard.card(null, Vector2.ZERO, v[i], w, v[i - 1] if i > 0 else null)
			if y[k] + h < q.size.y:
				y[k] += ArmsCard.card(q, Vector2(14.0 + k * (ArmsCard.WIDE + 14.0), y[k]), v[i], w, v[i - 1] if i > 0 else null) + 16.0
		for i in v.size():
			var r := Rect2(q.size.x - 70.0, 12.0 + i * 61.0, 58.0, 58.0)
			UI.slot(q, r, i == 0, false)
			UI.stack(q, r, v[i], w))
	st._camera(Vector3(0, 1, -4), Vector3(0, 1, 0), 30.0)
	await _dry(st, c)


## The whole screen, with a weapon in the hand that the picture itself does not show.
static func hud(st: Node3D, args: Dictionary) -> void:
	var w := BloomWorld.new()
	st.add_child(w)
	Prefs.quiet = true
	Prefs.v["minimap"] = args.has("minimap")
	if args.has("ui"):
		Prefs.v["ui"] = float(args["ui"])
		Prefs.apply()
	var n := int(args.get("seed", "1"))
	var it := piece(w, args, n)
	var g := Idle.new()
	st.add_child(g)
	g.add_child(g.player)
	var h := Hud.new()
	h.game = g
	h.world = w
	var belt := [null, null, null, it, null, null, null, null, null]
	for i in [0, 1, 6]:
		belt[i] = piece(w, {"class": ["knife", "pistol", "", "", "", "", "shock stick"][i]}, n + i)
	var left := int(args.get("left", str(it["room"])))
	it["load"] = left
	h.me = {
		"belt": belt, "slot": 3, "time": "14:05", "hour": 14.1, "season": 0.2, "coins": 214.0, "date": "Marketday, 4 Blossom of 612", "town": "x", "ward": "", "street": "", "name": "Ash", "form": "block", "chain": "", "illness": "", "crouch": false, "creative": args.has("creative"), "god": false,
		"needs": PackedFloat32Array([0.8, 0.9, 0.7, 0.8, 0.5, 0.8, 0.6, 0.8, 0.9, 0.8]), "health": 1.0, "blood": 1.0, "wind": 0.8, "heat": 37.0, "feels": 18.0, "wits": 1.0,
	}
	for k in ["bleeding", "pain", "toxin", "ill", "drunk", "wanted", "foes", "alarm", "lit", "seen", "kept"]:
		h.me[k] = 0.0
	h.hold = w.arm_held(it["look"], 1.0 if args.has("aim") else 0.0, float(args.get("speed", "0")))
	h.hold.merge({"arm": true, "gun": it["sign"] in ["gun", "bow"], "raised": args.has("aim") or args.has("charge"), "load": left, "charge": float(args.get("charge", "0")), "heat": float(args.get("heat", "0")), "jammed": args.has("jam"), "loading": args.has("loading"), "done": float(args.get("loading", "0"))}, true)
	if args.has("heat"):
		h.hold["hot"] = true
	h.scoped = args.has("aim")
	if args.has("glass"):
		# (looking through one of theirs, as the gunsmiths are numbered)
		h.arms.eye({"weapon": {"maker": int(args["glass"])}, "glass": float(args.get("near", "4")), "charge": float(args.get("charge", "0"))})
	if args.has("lying"):
		var b := piece(w, {"class": args["lying"]}, n + 40)
		h.aim = {"kind": "thing", "name": b["name"], "sub": "", "verbs": PackedStringArray(["Pick up"]), "item": b, "dist": 1.6}
	elif args.has("who"):
		h.aim = {"kind": "person", "name": "Marta Ilves", "sub": "baker", "verbs": PackedStringArray(["Talk", "Trade"]), "dist": 1.4}
	var l := CanvasLayer.new()
	st.add_child(l)
	l.add_child(h)
	h.set_process(false)
	st._camera(Vector3(0, 1.5, -6), Vector3(0, 1.2, 0), 60.0)
	# (as if one had just taken it in hand)
	h._slot = 0
	h.arms.step(0.0)
	h._slot = 3
	var t := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t < 4000 or ArmsCard.wet() > 0 and Time.get_ticks_msec() - t < 90000:
		h._load = (h.me["belt"] as Array).hash()
		h._follow(0.05)
		h.arms.step(0.05)
		if not args.has("named"):
			h.arms._named = 0.0
		else:
			h.arms._named = 2.0
			h.arms._taught = 5.0
		h._seen_t = 1.0 if h.aim.has("kind") else 0.0
		h._seen = Rect2(700, 400, 210, 120) if args.has("lying") else Rect2(720, 250, 150, 420)
		if h.aim.has("kind"):
			h._read(h.aim)
		h._settle()
		h._arrange()
		await st.get_tree().process_frame
