extends RefCounted
## A thing that somebody has been made into, on the card about it: the very one, large, what is on its plate, how well it does what it was bought for, what
## the great works write about it, and how it is with it just now. Whatever is one of them has `good` in its slot, and nothing else has. What there is to say
## comes with the slot (`goods.rs`, `tell`). A weapon out of the same house has the card of a weapon.

const WIDE := 366.0  # as wide as the card of a piece of somebody
const STEP := 30.0  # and by how much one may be higher than another: each size of plate is milled once, and kept
const TAB := 196.0
const HEAD := 47.0
const HIGH := 168.0
const LINE := 18.0
const PX := 14
const BRASS := Color("b89a58")


static func is_one(s: Variant) -> bool:
	return s is Dictionary and s.has("good") and not s.has("tone")


## The card, its upper left corner at `at`. Returns how high it is; with no `c` it only measures.
static func card(c: CanvasItem, at: Vector2, s: Dictionary, extra := "") -> float:
	var wide := WIDE - 22.0
	var notes := []
	for l: Array in [["star", s.get("does", ""), UI.GLOW], ["doc", s.get("card", ""), UI.TEXT], ["eye" if s.get("awake", false) else "warn", s.get("info", ""), UI.AMBER], ["hand", extra, UI.AMBER]]:
		if l[1] != "":
			notes.append([l[0], UI.flow(String(l[1]).left(1).to_upper() + String(l[1]).substr(1), PX, wide - 38.0), l[2]])
	var lines := 0
	for l: Array in notes:
		lines += l[1].size()
	var h := 37.0 + HEAD + HIGH + lines * LINE + 10.0 + 24.0
	var high := ceilf(h / STEP) * STEP
	if c == null:
		return high
	var r := UI.snap(Rect2(at, Vector2(WIDE, high)))
	UI.shadow(c, r.grow_individual(0, -12, 0, 0), 12)
	UI.plate(c, "help", r, TAB)
	UI.emboss(c, r.position + Vector2(13, 17), "OF THE GREAT WORKS", PX, 0, TAB - 20.0)
	var q := Rect2(r.position + Vector2(11, 26), r.size - Vector2(22, 37))
	var x := q.position.x + 11.0
	# ---- what it is called, and what is on its plate
	var g := UI.snap(Rect2(q.position, Vector2(wide, HEAD)))
	UI.ramp(c, g, BRASS.darkened(0.84), BRASS.darkened(0.74))
	UI.hair(c, Rect2(g.position, Vector2(3, HEAD)), BRASS)
	UI.hair(c, Rect2(g.position.x, g.end.y - 1.0, wide, 1.0), Color(BRASS, 0.30))
	UI.lit(c, Vector2(x, g.position.y + 21.0), UI.titled(s["name"]), 17, BRASS.lightened(0.25), "label", 0, wide - 92.0)
	DroidCard.pips(c, Vector2(g.end.x - 8.0, g.position.y + 15.0), int(s.get("grade", 0)), BRASS)
	var no: int = s.get("no", 0)
	var plate: String = s.get("plate", "")
	UI.text(c, Vector2(x, g.position.y + 39.0), ("%04d  %s" % [no, plate]).strip_edges() if no > 0 else "One like any other", PX, BRASS.lerp(Color("d8efe6"), 0.6), "text", 0, wide - 20.0)
	# ---- itself
	var p := UI.snap(Rect2(g.position.x, g.end.y, wide, HIGH + high - h))
	c.draw_rect(p, UI.BLACK)
	UI.aura(c, p.grow_individual(-40.0, 0, -40.0, 0), BRASS.darkened(0.62))
	var f := p.grow(-6.0)
	var t: Texture2D = ArmsCard._dry(BloomWorld.good_picture(s.get("look", 0), roundi(f.size.x * UI.k), roundi(f.size.y * UI.k)))
	if t:
		c.draw_texture_rect(t, f, false)
	UI.scan(c, p, 0.6)
	UI.over(c, Vector2(p.end.x - 9.0, p.position.y + 20.0), ("¤%.2f" if s["value"] < 100.0 else "¤%.0f") % s["value"], 15, UI.COIN, "label", 2)
	# ---- what there is to say
	var y := p.end.y + 6.0
	for l: Array in notes:
		UI.sign_at(c, Vector2(x + 6.0, y + LINE * 0.5), l[0], 14.0, l[2])
		for w: String in l[1]:
			UI.text(c, Vector2(x + 19.0, y + 14.0), w, PX, l[2])
			y += LINE
	y = q.end.y - 24.0
	UI.hair(c, Rect2(x, y + 2.0, wide - 22.0, 1.0), UI.FAINT)
	UI.text(c, Vector2(x, y + 18.0), "%.1f kg" % s["weight"], 13, UI.DIM)
	return high


## The same beside the pointer, wherever there is room for all of it.
static func tip(c: CanvasItem, at: Vector2, s: Dictionary, extra := "") -> void:
	var view: Vector2 = c.get_viewport_rect().size
	var h := card(null, at, s, extra)
	var x := at.x + 20.0 if at.x + 20.0 + WIDE < view.x - 10.0 else maxf(at.x - 20.0 - WIDE, 10.0)
	card(c, Vector2(x, clampf(at.y + 14.0, 10.0, maxf(view.y - h - 10.0, 10.0))), s, extra)
