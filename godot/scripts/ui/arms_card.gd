class_name ArmsCard
extends RefCounted
## A weapon as the interface shows it: small in a slot, and large on the card that says what it does, whose work it is and
## what one makes of it, held against the one in one's own hand. Whatever came off a gunsmith's bench has a `tone`, the
## colour of how good it is, and nothing else has: `UI.stack` and `Screen` ask here for those. What there is to say comes
## from `arm_card` in `bloom_godot/src/cards.rs`.

const WIDE := 366.0  # how wide a card is
const STEP := 30.0  # and by how much one may be higher than another: each size of plate is milled once, and kept
const TAB := 218.0  # the piece of metal with the sort of weapon on it
const HEAD := 47.0  # what it is called, and whose work it is
const HIGH := 110.0  # its picture, at least, and over it what it hurts with and what it costs
const ROW := 20.0
const LINE := 18.0
const PX := 14
## The painted pictures for what a line is about (`emblem.rs`); any other is flat (`glyph.rs`).
const PAINTED := {"gear": "cog", "star": "spark", "warn": "warn", "skull": "bounty", "mind": "bulb", "book": "doc", "hand": "palm"}

static var _known := {}  # what was said of each: that, since when, and a number that is another one when it changes
static var _asked := -99  # in which frame somebody last wanted a picture that was not dry


## What there is to say of one: asked for once, and again every so often, for what one makes of it may change while one looks.
## Nothing, for whatever did not come off a gunsmith's bench.
static func about(s: Variant, world: Object) -> Dictionary:
	if not s is Dictionary or not s.has("tone"):
		return {}
	var at: int = s["look"]
	var had: Array = _known.get(at, [])
	var now := Time.get_ticks_msec()
	if had.is_empty() or now - had[1] > 1500:
		var d: Dictionary = world.arm_card(at)
		if d.is_empty():
			return {} if had.is_empty() else had[0]
		if not d.has("mind") and not had.is_empty():
			# (nobody had a moment to say)
			for w in ["mind", "know", "feed"]:
				if had[0].has(w):
					d[w] = had[0][w]
		if _known.size() > 300:
			_known.clear()
		_known[at] = [d, now, had[2] if not had.is_empty() and had[0] == d else now]
	return _known[at][0]


## For whatever is painted once and then only when something on it is different (`Hud.Pane`): this is, as soon as there is
## something new to see of it.
static func stamp(s: Variant, world: Object) -> Array:
	if about(s, world).is_empty():
		return []
	return [s["look"], _known[s["look"]][2], wet()]


## A number that goes on changing for as long as somebody waits for a picture. (By frames, for on a slow machine one of them
## may take longer than any time one would name.)
static func wet() -> int:
	var now := Engine.get_process_frames()
	return 1 + now / 4 if now - _asked < 12 else 0


static func _dry(t: Texture2D) -> Texture2D:
	if t == null:
		_asked = Engine.get_process_frames()
	return t


# ------------------------------------------------------------- in a slot

## A small square picture of it, so many units across, or nothing while it is being drawn.
static func icon(s: Dictionary, world: Object, px: float) -> Texture2D:
	return _dry(world.arm_icon(s["look"], roundi(px * UI.k)))


## The light it stands in there says how good it is. `bare`: there is no picture of it yet; until then, what sort of thing it is.
static func glow(c: CanvasItem, r: Rect2, s: Dictionary, bare := false, dim := false) -> void:
	var tone: Color = s["tone"]
	UI.aura(c, r, tone.darkened(0.42))
	UI.hair(c, Rect2(r.position.x, r.end.y - 2.0, r.size.x, 2.0), Color(tone, 0.35 if dim else 0.9))
	if bare:
		UI.icon(c, r.get_center(), s["sign"], minf(r.size.x, r.size.y) * 0.48, Color(tone, 0.30))


## How good it is, as so many lozenges in a row, the last of them ending at `p`.
static func pips(c: CanvasItem, p: Vector2, grade: int, tone: Color) -> void:
	for i in 6:
		var m := p + Vector2((i - 5) * 9.0 - 3.6, 0)
		var q := PackedVector2Array([m + Vector2(0, -3.6), m + Vector2(3.6, 0), m + Vector2(0, 3.6), m + Vector2(-3.6, 0)])
		c.draw_colored_polygon(q, tone if i <= grade else Color(0, 0, 0, 0.45))
		q.append(q[0])
		c.draw_polyline(q, tone if i <= grade else Color(tone, 0.32), 0.8, true)


# ------------------------------------------------------------- the card

## Its picture, lying in `r`; and as long as that is being drawn, what sort of thing it is.
static func picture(c: CanvasItem, r: Rect2, s: Dictionary, world: Object) -> void:
	var tone: Color = s["tone"]
	UI.aura(c, r.grow_individual(-r.size.x * 0.08, 4.0, -r.size.x * 0.08, 4.0), tone.darkened(0.5))
	var t := _dry(world.arm_picture(s["look"], roundi(r.size.x * UI.k), roundi(r.size.y * UI.k)))
	if t:
		c.draw_texture_rect(t, r, false)
	else:
		UI.icon(c, r.get_center(), s["sign"], minf(r.size.y * 0.6, 60.0), Color(tone, 0.16 + 0.06 * sin(Time.get_ticks_msec() * 0.006)))


## Which sort of thing it is, out of what was said of it. (That begins with how good it is, in one word.)
static func sort(a: Dictionary) -> String:
	var s: String = String(a.get("about", "")).get_slice(", ", 0)
	return s.substr(s.find(" ") + 1)


## What stands under the numbers: [picture, its colour, the lines, their colour] each. Lines that do not fit are folded, and
## hang under their picture.
static func _notes(a: Dictionary, s: Dictionary, sees: bool, extra: String, wide: float) -> Array:
	var v := []
	var add := func(sign_name: String, tone: Color, t: String, ink: Color) -> void: v.append([sign_name, tone, UI.flow(t, PX, wide), ink])
	if s.has("ticket") and sees:
		add.call("book", UI.AMBER, "The ticket says: %s" % s["ticket"], UI.AMBER)
	for l: Array in a["lines"]:
		add.call(l[0], UI.DIM, l[1], UI.TEXT)
	if a.has("feed"):
		var feed: String = a["feed"]
		if s.has("laid") and feed.ends_with(" none"):
			# (out of the page that has everything one has them with it: `plenty.gd`)
			feed = feed.get_slice(":", 0) + ", and comes with some"
		add.call("rounds", UI.DIM, Screen.sentence(feed), UI.RED if feed.ends_with(" none") else UI.TEXT)
	for m: Array in a.get("mind", []):
		add.call("mind", UI.AMBER if m[1] else UI.GLOW, m[0], UI.AMBER if m[1] else UI.GLOW)
	if extra != "":
		add.call("hand", UI.AMBER, extra, UI.AMBER)
	return v


## The card, its upper left corner at `at`, held against `other`. Returns how high it is; with no `c` it only measures.
static func card(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, other: Variant = null, extra := "") -> float:
	var a := about(s, world)
	if a.is_empty():
		return 0.0
	var b := about(other, world) if not (other is Dictionary and other.get("look", 0) == s["look"]) else {}
	var tone: Color = s["tone"]
	var called: String = s["name"]
	var sees: bool = not s.has("ticket") or a.get("know", 0.0) >= 0.3
	if s.has("ticket"):
		# sold for something else, by somebody who had no idea. One either sees through that, or one does not
		if not sees:
			a = a.merged({"about": "whatever it is", "stats": [], "lines": [], "words": "", "signs": [], "worn": "second hand", "grade": 1}, true)
			a.erase("feed")
			b = {}
		else:
			called = a["name"]
			tone = a["tone"]
	var wide := WIDE - 22.0
	var notes := _notes(a, s, sees, extra, wide - 38.0)
	var says := UI.flow(a["words"], PX, wide - 22.0) if a["words"] != "" else PackedStringArray()
	var lines := says.size()
	for l: Array in notes:
		lines += l[2].size()
	var h: float = 37.0 + HEAD + HIGH + a["stats"].size() * ROW + lines * LINE + (6.0 if lines > 0 else 0.0) + (5.0 if says.size() > 0 else 0.0) + 24.0
	var high := ceilf(h / STEP) * STEP
	if c == null:
		return high
	# ---- metal, with the sort of thing it is on the tab
	var r := UI.snap(Rect2(at, Vector2(WIDE, high)))
	UI.shadow(c, r.grow_individual(0, -12, 0, 0), 12)
	UI.plate(c, "help", r, TAB)
	var what := (sort(a) if sees else "second hand").to_upper()
	UI.emboss(c, r.position + Vector2(13, 17), what, PX if UI.width(what, PX, "head") < TAB - 24.0 else PX - 3, 0, TAB - 20.0)
	var q := Rect2(r.position + Vector2(11, 26), r.size - Vector2(22, 37))
	var x := q.position.x + 11.0
	# ---- what it is called, whose work it is, and how good
	var g := UI.snap(Rect2(q.position, Vector2(wide, HEAD)))
	UI.ramp(c, g, tone.darkened(0.80), tone.darkened(0.70))
	UI.hair(c, Rect2(g.position, Vector2(3, HEAD)), tone)
	UI.hair(c, Rect2(g.position.x, g.end.y - 1.0, wide, 1.0), Color(tone, 0.30))
	UI.lit(c, Vector2(x, g.position.y + 21.0), UI.titled(called), 17, tone.lightened(0.12), "label", 0, wide - 78.0)
	if sees:
		pips(c, Vector2(g.end.x - 8.0, g.position.y + 15.0), a["grade"], tone)
	UI.text(c, Vector2(x, g.position.y + 39.0), Screen.sentence(a["about"]), PX, tone.lerp(Color("d8efe6"), 0.72), "text", 0, wide - 20.0)
	# ---- its picture, what it hurts with, and what it costs. (Whatever is left over of the height is room for it)
	var p := UI.snap(Rect2(g.position.x, g.end.y, wide, HIGH + high - h))
	c.draw_rect(p, UI.BLACK)
	picture(c, p.grow_individual(-6, -26, -6, -3), s, world)
	UI.scan(c, p, 0.6)
	var on := x
	for i in a["signs"].size():
		var n: Dictionary = a["signs"][i]
		UI.beacon(c, Vector2(on + 7.0, p.position.y + 16.0), n["glyph"], 18 if i == 0 else 16, n["hue"], 0.5)
		UI.over(c, Vector2(on + 21.0, p.position.y + 21.0), n["word"], PX, n["hue"], "bold")
		on += 21.0 + UI.width(n["word"], PX, "bold") + 14.0
	var cost: float = s.get("price", s["value"])
	UI.over(c, Vector2(p.end.x - 9.0, p.position.y + 21.0), ("¤%.2f" if cost < 100.0 else "¤%.0f") % cost, 15, UI.COIN, "label", 2)
	# ---- what it does, and what the other does
	var y := p.end.y
	for i in a["stats"].size():
		_stat(c, Rect2(q.position.x, y, wide, ROW), i, a["stats"][i], b.get("stats", []), s)
		y += ROW
	y += 6.0 if lines > 0 else 0.0
	# ---- what its parts and its maker have done for it, what goes into it, and what one makes of it
	for l: Array in notes:
		UI.sign_at(c, Vector2(x + 6.0, y + LINE * 0.5), PAINTED.get(l[0], l[0]), 14.0, l[1])
		for w: String in l[2]:
			UI.text(c, Vector2(x + 19.0, y + 14.0), w, PX, l[3])
			y += LINE
	# ---- and what is said of it
	y += 5.0 if says.size() > 0 else 0.0
	for l in says:
		UI.text(c, Vector2(x, y + 14.0), l, PX, tone.lerp(UI.TEXT, 0.35))
		y += LINE
	y = q.end.y - 24.0
	UI.hair(c, Rect2(x, y + 2.0, wide - 22.0, 1.0), UI.FAINT)
	UI.text(c, Vector2(x, y + 18.0), Screen.sentence("%s, %.1f kg" % [a["worn"], s["weight"]]), 13, UI.DIM)
	if not b.is_empty():
		UI.text(c, Vector2(q.end.x - 11.0, y + 18.0), "beside: %s" % UI.titled(other["name"]), 13, UI.ICE.darkened(0.25), "text", 2, 190.0)
	return high


## One of its numbers: how far along a thread of light it goes, and how much further than the other's, or how much less far.
static func _stat(c: CanvasItem, r: Rect2, i: int, q: Dictionary, others: Array, s: Dictionary) -> void:
	c.draw_rect(r, UI.ROW if i % 2 == 0 else UI.ROW_LOW)
	UI.text(c, Vector2(r.position.x + 11.0, r.position.y + 14.8), q["name"], PX, UI.DIM)
	var g := UI.snap(Rect2(r.position.x + 92.0, r.position.y + 7.0, 142.0, 6.0))
	var col := UI.GLOW
	UI.thread(c, g, q["v"], UI.GLOW.darkened(0.25))
	for o: Dictionary in others:
		var d: float = q["v"] - o["v"]
		if o["k"] != q["k"] or absf(d) < 0.01:
			continue
		col = UI.GLOW if (d > 0.0) == q["more"] else UI.RED
		c.draw_rect(UI.snap(Rect2(g.position.x + g.size.x * minf(q["v"], o["v"]), g.position.y, g.size.x * absf(d), g.size.y)), Color(col, 0.6))
		UI.hair(c, Rect2(g.position.x + g.size.x * o["v"] - 0.7, g.position.y - 2.0, 1.4, g.size.y + 4.0), UI.SILVER)
		UI.icon(c, Vector2(r.end.x - 13.0, r.position.y + 10.0), "up" if d > 0.0 else "down", 10, col)
	var t: String = q["text"]
	if q["k"] == "load" and s.has("load") and str(int(s["load"])) != t:
		t = "%d of %s" % [s["load"], t]
	UI.text(c, Vector2(r.end.x - 24.0, r.position.y + 14.8), t, PX, col, "label", 2, 82.0)


## The same beside the pointer, wherever there is room for all of it.
static func tip(c: CanvasItem, at: Vector2, s: Dictionary, world: Object, other: Variant = null, extra := "") -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var h := card(null, at, s, world, other, extra)
	var x := at.x + 20.0 if at.x + 20.0 + WIDE < view.x - 10.0 else maxf(at.x - 20.0 - WIDE, 10.0)
	card(c, Vector2(x, clampf(at.y + 14.0, 10.0, maxf(view.y - h - 10.0, 10.0))), s, world, other, extra)
