class_name DroidCard
extends RefCounted
## A part of an android as the interface shows it: small in a slot, with how good it still is as a letter in a corner, and
## large on the card that says whose it was, what it can do, what has been done to it and what mending it would cost. Whatever
## has been part of somebody has `part` in its slot, and nothing else has: `UI.stack` and `Screen` ask here for those. What
## there is to say comes from `part_card` in `bloom_godot/src/droids.rs`.

const WIDE := 366.0  # how wide a card is
const STEP := 30.0  # and by how much one may be higher than another: each size of plate is milled once, and kept
const TAB := 196.0  # the piece of metal with what sort of part it is on it
const HEAD := 47.0  # what it is called, and whose work it is
const HIGH := 122.0  # its picture, at least
const ROW := 20.0
const LINE := 18.0
const PX := 14
## How good it still is, as it stands in the corner of a slot: broken, bare, failing, worn, sound, pristine. (`droid::GRADES`)
const LETTER := ["X", "E", "D", "C", "B", "A"]
## The flat signs of the places, for one that is empty and for a part whose picture is not dry yet.
const SIGN := {"head": "part_head", "torso": "part_torso", "left_arm": "part_arm", "right_arm": "part_arm", "left_leg": "part_leg", "right_leg": "part_leg"}
## The painted pictures for what a line is about; any other is flat.
const PAINTED := {"gear": "cog", "warn": "warn", "hand": "palm", "star": "spark"}

static var _known := {}  # what was said of each: that, and when


## Is it a piece of somebody?
static func is_part(s: Variant) -> bool:
	return s is Dictionary and s.has("part")


## Where it was made to go, by the name the library has for it.
static func seat(s: Dictionary) -> String:
	return String(s["seat"]).replace(" ", "_")


## And as one says it.
static func called(at: String) -> String:
	return at.replace("_", " ")


## Will it go in there, whatever is there now? (An arm goes in at either shoulder.)
static func goes(s: Variant, at: String) -> bool:
	return is_part(s) and at != "head" and Array(s["goes"]).any(func(g): return String(g).replace(" ", "_") == at)


## What there is to say of one: asked for once, and again now and then, for the books say whose it was and they may be busy.
static func about(s: Variant, world: Object) -> Dictionary:
	if not is_part(s):
		return {}
	var at: int = s["lump"]
	var had: Array = _known.get(at, [])
	var now := Time.get_ticks_msec()
	if had.is_empty() or now - had[1] > 2500:
		var d: Dictionary = world.part_card(at)
		if d.is_empty():
			return {} if had.is_empty() else had[0]
		if _known.size() > 300:
			_known.clear()
		_known[at] = [d, now]
	return _known[at][0]


# ------------------------------------------------------------- in a slot

## A square picture of it, so many units across, or nothing while it is being drawn. (Slots come in a dozen sizes and share a
## few pictures.)
static func icon(s: Dictionary, world: Object, px: float) -> Texture2D:
	var n := clampi(ceili(px * UI.k / 16.0) * 16, 32, 320)
	return ArmsCard._dry(world.part_picture(s["lump"], n, n))


## The light it stands in says how good it still is. `bare`: there is no picture of it yet; until then, what sort of part it is.
static func glow(c: CanvasItem, r: Rect2, s: Dictionary, bare := false, dim := false) -> void:
	var tone: Color = s["hue"]
	UI.aura(c, r, tone.darkened(0.55))
	UI.hair(c, Rect2(r.position.x, r.end.y - 2.0, r.size.x, 2.0), Color(tone, 0.35 if dim else 0.9))
	if bare:
		UI.icon(c, r.get_center(), SIGN.get(seat(s), "gear"), minf(r.size.x, r.size.y) * 0.44, Color(tone, 0.30))


## And its letter, in the corner.
static func mark(c: CanvasItem, r: Rect2, s: Dictionary, dim := false) -> void:
	if s.get("somebody", false):
		# (that is no part, but somebody one is carrying)
		UI.icon(c, r.position + Vector2(9, r.size.y - 10), "eye", 14, Color(UI.CYAN, 0.4 if dim else 1.0))
		return
	var px := clampi(int(r.size.y * 0.25), 11, 20)
	UI.over(c, Vector2(r.position.x + 4.0, r.end.y - 5.0), LETTER[clampi(s["grade"], 0, 5)], px, Color(s["hue"], 0.45 if dim else 1.0), "head")


## Five lozenges, the last of them ending at `p`: as many of them lit as it is worth.
static func pips(c: CanvasItem, p: Vector2, grade: int, tone: Color, size := 3.6) -> void:
	for i in 5:
		var m := p + Vector2((i - 4) * size * 2.5 - size, 0)
		var q := PackedVector2Array([m + Vector2(0, -size), m + Vector2(size, 0), m + Vector2(0, size), m + Vector2(-size, 0)])
		c.draw_colored_polygon(q, tone if i < grade else Color(0, 0, 0, 0.45))
		q.append(q[0])
		c.draw_polyline(q, tone if i < grade else Color(tone, 0.35), 0.8, true)


# ------------------------------------------------------------- the card

## Its picture, lying in `r`; and as long as that is being drawn, what sort of part it is.
static func picture(c: CanvasItem, r: Rect2, s: Dictionary, world: Object, a := 1.0) -> void:
	var tone: Color = s["hue"]
	UI.aura(c, r.grow_individual(-r.size.x * 0.08, 4.0, -r.size.x * 0.08, 4.0), Color(tone.darkened(0.55), a))
	var t := ArmsCard._dry(world.part_picture(s["lump"], roundi(r.size.x * UI.k), roundi(r.size.y * UI.k)))
	if t:
		c.draw_texture_rect(t, r, false, Color(1, 1, 1, a))
	else:
		UI.icon(c, r.get_center(), SIGN.get(seat(s), "gear"), minf(r.size.y * 0.6, 64.0), Color(tone, 0.16 + 0.06 * sin(Time.get_ticks_msec() * 0.006)))


## One thing it can do: how far along a thread of light that goes, and a notch where somebody of flesh and blood comes to.
static func ability(c: CanvasItem, r: Rect2, i: int, name: String, v: float, words: String, person: float, was := -1.0) -> void:
	c.draw_rect(r, UI.ROW if i % 2 == 0 else UI.ROW_LOW)
	var y := r.get_center().y
	UI.text(c, Vector2(r.position.x + 11.0, y + 5.0), name, PX, UI.DIM)
	var g := UI.snap(Rect2(r.position.x + 92.0, y - 3.0, r.size.x - 186.0, 6.0))
	var tone := UI.GLOW if v > 0.0 else UI.RED
	UI.thread(c, g, v, tone.darkened(0.2))
	if was >= 0.0 and absf(was - v) > 0.01:
		# (what it would be, held against what it is)
		var better := v > was
		c.draw_rect(UI.snap(Rect2(g.position.x + g.size.x * minf(v, was), g.position.y, g.size.x * absf(v - was), g.size.y)), Color(UI.GLOW if better else UI.RED, 0.75))
		UI.icon(c, Vector2(r.end.x - 13.0, y), "up" if better else "down", 10, UI.GLOW if better else UI.RED)
	UI.hair(c, Rect2(g.position.x + g.size.x * person - 0.7, g.position.y - 2.5, 1.4, g.size.y + 5.0), UI.SILVER)
	UI.text(c, Vector2(r.end.x - 24.0, y + 5.0), words, PX, tone if v > 0.0 else Color("ff9db2"), "label", 2, 70.0)


## What each grade it could be brought to would cost, side by side: a letter, and the coins.
static func ladder(c: CanvasItem, r: Rect2, a: Dictionary) -> void:
	var v: Array = a["mend"]
	var w := (r.size.x - 4.0 * 4.0) / 5.0
	for g in range(1, 6):
		var b := UI.snap(Rect2(r.position + Vector2((g - 1) * (w + 4.0), 0), Vector2(w, r.size.y)))
		var at := v.find_custom(func(m): return m["to"] == g)
		var now: bool = g == a["grade"]
		c.draw_rect(b, UI.CARD_LOW if at >= 0 or now else UI.ROW_LOW)
		var tone: Color = a["hue"] if now else (v[at]["hue"] if at >= 0 else UI.FAINT)
		if now:
			UI.frame(c, b, tone, 1.0)
		UI.text(c, b.position + Vector2(8, 15), LETTER[g], 13, tone, "head")
		UI.text(c, Vector2(b.end.x - 6, b.position.y + 15), "now" if now and at < 0 else ("¤%.0f" % ceilf(v[at]["coins"]) if at >= 0 else ""), 12, UI.COIN if at >= 0 else UI.DIM, "label", 2)


## The card, its upper left corner at `at`. Returns how high it is; with no `c` it only measures.
static func card(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, extra := "") -> float:
	var a := about(s, world)
	if a.is_empty():
		return 0.0
	var tone: Color = a["hue"]
	var wide := WIDE - 22.0
	var notes := []
	var add := func(sign_name: String, col: Color, t: String, ink: Color) -> void: notes.append([sign_name, col, UI.flow(t, PX, wide - 38.0), ink])
	for l: Array in a["lines"]:
		add.call(l[0], UI.AMBER if l[2] else UI.DIM, l[1], UI.AMBER if l[2] else UI.TEXT)
	if extra != "":
		add.call("hand", UI.AMBER, extra, UI.AMBER)
	var says := UI.flow(a["words"], PX, wide - 22.0) if a["words"] != "" else PackedStringArray()
	var lines := says.size()
	for l: Array in notes:
		lines += l[2].size()
	var mends: bool = not a["mend"].is_empty()
	var h: float = 37.0 + HEAD + HIGH + a["does"].size() * ROW + lines * LINE + 6.0 + (5.0 if says.size() > 0 else 0.0) + (46.0 if mends else 0.0) + 24.0
	var high := ceilf(h / STEP) * STEP
	if c == null:
		return high
	# ---- metal, with what sort of part it is on the tab
	var r := UI.snap(Rect2(at, Vector2(WIDE, high)))
	UI.shadow(c, r.grow_individual(0, -12, 0, 0), 12)
	UI.plate(c, "help", r, TAB)
	UI.emboss(c, r.position + Vector2(13, 17), String(a["seat"]).to_upper(), PX, 0, TAB - 20.0)
	var q := Rect2(r.position + Vector2(11, 26), r.size - Vector2(22, 37))
	var x := q.position.x + 11.0
	# ---- what it is called, how good it is, and whose work
	var g := UI.snap(Rect2(q.position, Vector2(wide, HEAD)))
	UI.ramp(c, g, tone.darkened(0.80), tone.darkened(0.70))
	UI.hair(c, Rect2(g.position, Vector2(3, HEAD)), tone)
	UI.hair(c, Rect2(g.position.x, g.end.y - 1.0, wide, 1.0), Color(tone, 0.30))
	UI.lit(c, Vector2(x, g.position.y + 21.0), UI.titled(a["plain"]), 17, tone.lightened(0.15), "label", 0, wide - 92.0)
	pips(c, Vector2(g.end.x - 8.0, g.position.y + 15.0), a["grade"], tone)
	UI.text(c, Vector2(x, g.position.y + 39.0), "%s. A %s's, by %s" % [Screen.sentence(a["grade_name"]), a["sort"], a["maker"]], PX, tone.lerp(Color("d8efe6"), 0.72), "text", 0, wide - 20.0)
	# ---- its picture, and what it would fetch
	var p := UI.snap(Rect2(g.position.x, g.end.y, wide, HIGH + high - h))
	c.draw_rect(p, UI.BLACK)
	picture(c, p.grow(-6.0), s, world)
	UI.scan(c, p, 0.6)
	var cost: float = s.get("price", a["worth"])
	UI.over(c, Vector2(p.end.x - 9.0, p.position.y + 20.0), ("¤%.2f" if cost < 100.0 else "¤%.0f") % cost, 15, UI.COIN, "label", 2)
	# ---- what it can do
	var y := p.end.y
	for i in a["does"].size():
		var o: Dictionary = a["does"][i]
		ability(c, Rect2(q.position.x, y, wide, ROW), i, o["name"], o["v"], o["text"], a["person"])
		y += ROW
	y += 6.0
	# ---- what has been done to it
	for l: Array in notes:
		UI.sign_at(c, Vector2(x + 6.0, y + LINE * 0.5), PAINTED.get(l[0], l[0]), 14.0, l[1])
		for w: String in l[2]:
			UI.text(c, Vector2(x + 19.0, y + 14.0), w, PX, l[3])
			y += LINE
	y += 5.0 if says.size() > 0 else 0.0
	for l in says:
		UI.text(c, Vector2(x, y + 14.0), l, PX, tone.lerp(UI.TEXT, 0.35))
		y += LINE
	# ---- and what mending it would cost
	if mends:
		y = q.end.y - 24.0 - 44.0
		UI.text(c, Vector2(x, y + 13.0), "At a works, made as good as", 13, UI.DIM)
		ladder(c, Rect2(q.position.x + 8.0, y + 18.0, wide - 16.0, 21.0), a)
	y = q.end.y - 24.0
	UI.hair(c, Rect2(x, y + 2.0, wide - 22.0, 1.0), UI.FAINT)
	UI.text(c, Vector2(x, y + 18.0), "%.1f kg" % a["mass"], 13, UI.DIM)
	if a["grade"] > 0 and a["wear"] > 0:
		UI.text(c, Vector2(q.end.x - 11.0, y + 18.0), "%d%% of the way to being worth less" % a["wear"], 13, UI.DIM, "text", 2, 240.0)
	return high


## The same beside the pointer, wherever there is room for all of it.
static func tip(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, extra := "") -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var h := card(null, at, s, world, extra)
	if h <= 0.0:
		return
	var x := at.x + 20.0 if at.x + 20.0 + WIDE < view.x - 10.0 else maxf(at.x - 20.0 - WIDE, 10.0)
	card(c, Vector2(x, clampf(at.y + 14.0, 10.0, maxf(view.y - h - 10.0, 10.0))), s, world, extra)
