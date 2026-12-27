class_name Notes
extends RefCounted
## The left edge of the picture: what has just happened, above; what is being said, below it; and
## under that, in a row of small plates, the state one is in. It only keeps and draws lines: what
## there is to say comes from whoever says it.
##
## Each of the three is painted on a piece of the page of its own (`Hud.Pane`). `rows_now`,
## `said_now` and `chips_now` say what stands on it, so that it is painted again only when that is
## something else.

## Each sort of line: its picture, the light down its left edge, what is behind it at the left and
## at the right, and its letters. (`Tone` in `life/tidings.rs`, and a few of the interface's own.)
const KINDS := {
	"word": ["cog", Color("2fe0b4"), Color("00443a"), Color("012b22"), Color("b4f6e6")],
	"gift": ["gift", Color("ffb04a"), Color("00493c"), Color("012b22"), Color("b4f6e6")],
	"news": ["news", Color("84d8f4"), Color("00493c"), Color("012b22"), Color("b4f6e6")],
	"harm": ["pistol", Color("ff4668"), Color("5a0a22"), Color("33020f"), Color("ffcbd8")],
	"omen": ["omen", Color("52e87e"), Color("0b2412"), Color("060d09"), Color("e2faee")],
	"warn": ["warn", Color("ffb04a"), Color("55300a"), Color("2a1b12"), Color("ffe6c2")],
}
const WIDE := 300.0
const LONG := 9.0  # seconds a line stays
const HEARD := 16.0  # and what somebody said
const MOST := 7  # so many things said, at one time
const PX := 12  # how large the letters of the first are,
const SAY := 13  # and of what is said

var rows := []  # text, kind, icon, since when, how often
var said := []  # name, text, tone, since when
var deep := 0.0  # how far down the first reach,
var tall := 0.0  # how far up the plates do,
var high := 0.0  # and what is said, and how far across
var wide := 0.0

var _t := 0.0
var _new := 0  # goes up whenever there is another line, or one less
var _heard := 0
var _room := 0.0  # how much of it there is for what is said
var _all := false  # also what was said some time ago?
var _state := []  # how one is, as it was told
var _wide := 430.0
var _chips := []  # and where each of the plates for it goes: from where, how far up, how wide
var _since := {}
var _last := -1.0


## Something has happened. `icon`: another picture (`emblem.rs`) than that sort of line has.
func add(s: String, kind := "word", icon := "") -> void:
	if not KINDS.has(kind):
		push_error("no line is called %s" % kind)
		kind = "word"
	_new += 1
	for i in rows.size():
		var r: Dictionary = rows[i]
		if r["text"] == s and r["kind"] == kind:
			# the same again: say how often, and do not fill the page with it
			r["n"] += 1
			r["at"] = maxf(r["at"], _t - 0.35)
			r.erase("lines")
			rows.remove_at(i)
			rows.append(r)
			return
	rows.append({"text": s, "kind": kind, "icon": icon if icon != "" else KINDS[kind][0], "at": _t, "n": 1})
	if rows.size() > 6:
		rows.pop_front()


## Somebody has said something. `tone`: 0 to anybody, 1 to the player, 2 the player themselves.
func hear(name: String, s: String, tone := 0) -> void:
	_heard += 1
	said.append({"name": Screen.sentence(name), "text": s, "tone": tone, "at": _t})
	if said.size() > 40:
		said.pop_front()


## The page is another size: the lines have to be cut anew.
func forget() -> void:
	for l: Dictionary in rows + said:
		l.erase("lines")
	if not _state.is_empty():
		var v := _state
		_state = []
		state(v, _wide)


func step(dt: float) -> void:
	_t += dt
	for i in range(rows.size() - 1, -1, -1):
		if _t - rows[i]["at"] >= LONG:
			rows.remove_at(i)
			_new += 1


# ------------------------------------------------------------- what has happened

func rows_now() -> Array:
	for r: Dictionary in rows:
		var age: float = _t - r["at"]
		if age < 0.2 or age > LONG - 0.75:
			return [_new, _t]
	return [_new, 0.0]


## From the top down, the last of it first.
func paint_rows(c: Hud.Pane) -> void:
	var y := 0.0
	var px := Hud.px(PX)
	for i in range(rows.size() - 1, -1, -1):
		var r: Dictionary = rows[i]
		var k: Array = KINDS[r["kind"]]
		var age: float = _t - r["at"]
		var here := clampf(age * 6.0, 0.0, 1.0)
		var a := here * clampf((LONG - age) * 1.4, 0.0, 1.0)
		var more: float = 34.0 if r["n"] > 1 else 0.0
		if not r.has("lines"):
			r["lines"] = UI.flow(r["text"], px, WIDE - 46.0 - more)
			r["w"] = widest(r["lines"], px)
		var v: PackedStringArray = r["lines"]
		var h := maxf(v.size() * px * 1.275 + 6.2, 25.0)
		var b := UI.snap(Rect2((here - 1.0) * 24.0, y, r["w"] + 46.0 + more, h))
		strip(c, b, k[1], k[2], k[3], a)
		UI.emblem(c, Vector2(b.position.x + 15.5, b.get_center().y), r["icon"], 16.0, a)
		for j in v.size():
			UI.text(c, Vector2(b.position.x + 36.0, b.get_center().y + px * (0.36 + 1.275 * (j - (v.size() - 1) * 0.5))), v[j], px, Color(k[4], a))
		if more > 0.0:
			var q := UI.snap(Rect2(b.end.x - 34.0, b.get_center().y - 7.0, 24.0, 14.0))
			c.draw_rect(q, Color(k[1], a))
			UI.text(c, Vector2(q.get_center().x, q.end.y - 3.6), "×%d" % r["n"], 11, Color(0.14, 0.07, 0.02, a), "label", 1)
		y += (b.size.y + 3.0) * a
	deep = y


static func widest(v: PackedStringArray, px: int, kind := "text") -> float:
	var w := 0.0
	for s in v:
		w = maxf(w, UI.width(s, px, kind))
	return w


## A bar with a bright left edge, a black cell for a picture, and its upper right corner cut off.
static func strip(c: CanvasItem, r: Rect2, edge: Color, left: Color, right: Color, a := 1.0, cell := 28.0) -> void:
	var cut := minf(8.0, r.size.y * 0.4)
	var pts := PackedVector2Array([r.position, Vector2(r.end.x - cut, r.position.y), Vector2(r.end.x, r.position.y + cut), r.end, Vector2(r.position.x, r.end.y)])
	var l := Color(left, 0.95 * a)
	var q := Color(right, 0.92 * a)
	c.draw_polygon(pts, PackedColorArray([l, q, q, q, l]))
	if cell > 0.0:
		c.draw_rect(UI.snap(Rect2(r.position, Vector2(cell, r.size.y))), Color(0, 0, 0, a))
	UI.hair(c, Rect2(r.position, Vector2(3.0, r.size.y)), Color(edge, a))


# ------------------------------------------------------------- what is said

## `room`: how far up there is any. `all`: also what was said some time ago.
func said_now(room: float, all: bool) -> Array:
	_room = room
	_all = all
	var n := 0
	var moves := false
	for i in range(said.size() - 1, maxi(said.size() - 1 - MOST, -1), -1):
		var age: float = _t - said[i]["at"]
		if age >= HEARD:
			break
		n += 1
		moves = moves or age < 0.25 or not all and age > HEARD - 1.5
	return [_heard, n, all, roundi(room * 0.25), _t if moves else 0.0]


## Upwards from the foot of it, the last of it lowest.
func paint_said(c: Hud.Pane) -> void:
	var y := 0.0
	var px := Hud.px(SAY)
	var step_ := px * 1.36
	wide = 0.0
	for i in range(said.size() - 1, maxi(said.size() - 1 - (24 if _all else MOST), -1), -1):
		var l: Dictionary = said[i]
		var age: float = _t - l["at"]
		var a := clampf(age * 5.0, 0.0, 1.0) * (1.0 if _all else clampf((HEARD - age) * 0.7, 0.0, 1.0))
		if a <= 0.0 and age > 1.0:
			break
		var who := String(l["name"]) + ": "
		if not l.has("lines"):
			l["lines"] = UI.flow(who + String(l["text"]), px, 418.0, "mono")
			l["w"] = widest(l["lines"], px, "mono")
		var v: PackedStringArray = l["lines"]
		var h := v.size() * step_ + 4.8
		if y - h < -_room:
			break
		y -= h
		var tone: int = l["tone"]
		var b := UI.snap(Rect2(0.0, y, l["w"] + 21.0, h))
		c.draw_rect(b, Color(0.02, 0.065, 0.095, 0.78 * a))
		UI.hair(c, Rect2(b.position, Vector2(2.0, b.size.y)), Color(Color("62a3bb") if tone == 2 else UI.GLOW, (0.62 if tone == 0 else 0.95) * a))
		var ink := Color(Color("dcf6fa") if tone == 1 else Color("c9e6ec"), a)
		for j in v.size():
			var at := Vector2(b.position.x + 10.0, b.position.y + 2.4 + px + j * step_)
			if j == 0 and v[0].begins_with(who):
				UI.text(c, at, who, px, Color(Color("f2bd6c") if tone == 2 else Color("7fe0ea"), a), "mono")
				UI.text(c, at + Vector2(UI.width(who, px, "mono"), 0), v[0].substr(who.length()), px, ink, "mono")
			else:
				UI.text(c, at, v[j], px, ink, "mono")
		wide = maxf(wide, b.size.x)
		y -= 2.4
	high = -y


# ------------------------------------------------------------- how one is

## What state one is in: [picture, word, how bad from 0 to 1] each. Small plates side by side, and
## another row above when one is full.
func state(v: Array, wide_: float) -> void:
	if v == _state:
		return
	_state = v
	_wide = wide_
	_chips.clear()
	var since := {}
	var x := 0.0
	var y := 0.0
	for e: Array in v:
		var key: String = e[0]
		since[key] = _since.get(key, _t)
		_last = maxf(_last, since[key])
		var w := ceilf(UI.width(e[1], Hud.px(12), "label")) + 42.0
		if x > 0.0 and x + w > wide_:
			x = 0.0
			y += 29.0
		_chips.append([x, y, w])
		x += w + 4.0
	_since = since
	tall = y + 25.4 if v.size() > 0 else 0.0


func chips_now() -> Array:
	var beat := 0
	for e: Array in _state:
		if e[2] > 0.6:
			beat = roundi(4.0 + 4.0 * sin(_t * 6.0))
	return [_state, _t if _t - _last < 0.25 else 0.0, beat]


## Upwards from the foot of them.
func paint_chips(c: Hud.Pane) -> void:
	for i in _state.size():
		var e: Array = _state[i]
		var at: Array = _chips[i]
		var t := clampf((_t - _since[e[0]]) * 5.0, 0.0, 1.0)
		var bad: float = e[2]
		var edge: Color = Color("ffe3a8").lerp(UI.AMBER, clampf(bad * 2.0, 0.0, 1.0)).lerp(UI.RED, clampf(bad * 2.0 - 1.0, 0.0, 1.0))
		var r := UI.snap(Rect2(at[0] - (1.0 - t) * 20.0, -at[1] - 25.4, at[2], 25.4))
		c.draw_rect(r, Color(0.045, 0.055, 0.06, 0.90 * t))
		if bad > 0.6:
			c.draw_rect(r, Color(UI.RED, 0.02 * roundi(4.0 + 4.0 * sin(_t * 6.0))))
		UI.frame(c, r, Color(edge, 0.12 * t))
		UI.hair(c, Rect2(r.position, Vector2(3.0, r.size.y)), Color(edge, t))
		UI.emblem(c, r.position + Vector2(17.0, 12.7), e[0], 17.0, t)
		UI.text(c, r.position + Vector2(32.4, 16.8), e[1], Hud.px(12), Color(Color("f4ecd8").lerp(edge.lightened(0.5), 0.4), t), "label")
