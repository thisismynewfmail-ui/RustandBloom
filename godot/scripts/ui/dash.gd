class_name Dash
extends RefCounted
## What stands in front of whoever is driving: how fast, how much is left in the tank, and where
## it has been knocked. It takes the belt's place at the foot of the page.

const GLASS := 0.86  # (`CLOCK` in `plate.rs`)
const R := 78.0
const WIDE := 470.0
const HIGH := 84.0
const FROM := PI * 0.75  # the needle's round: from the lower left, over the top
const ROUND := PI * 1.5

var ride := {}
var _open := 0.0
var _shown := 0.0  # km/h, eased
var _revs := 0.0
var _fuel := 0.0
var _hurt := {}
var _flash := {}  # how lately each side was knocked
var _clock := 0.0


## 0 on foot .. 1 at the wheel.
func shown() -> float:
	return _open


func step(dt: float, now: Dictionary) -> void:
	_clock += dt
	var on: bool = not now.is_empty() and now["seat"] == 0
	if on:
		if ride.is_empty() or ride["id"] != now["id"]:
			_hurt = {}
			_fuel = 0.0
			_shown = 0.0
		ride = now
		# a needle has a weight
		_shown = lerpf(_shown, now["speed"], 1.0 - exp(-dt * 9.0))
		_revs = lerpf(_revs, now["revs"] if now["running"] else 0.0, 1.0 - exp(-dt * 12.0))
		_fuel = lerpf(_fuel, now["fuel"] if now["running"] or not now["sort"] in ["motor", "steam"] else 0.0 if _open < 0.1 else now["fuel"], 1.0 - exp(-dt * 3.0))
		for k in ["front", "rear", "left", "right", "works"]:
			if _hurt.has(k) and now[k] > _hurt[k] + 0.01:
				_flash[k] = 1.0
			_hurt[k] = now[k]
			_flash[k] = maxf(_flash.get(k, 0.0) - dt * 0.8, 0.0)
	_open = move_toward(_open, 1.0 if on else 0.0, dt * 4.0)
	if _open <= 0.0:
		ride = {}


## Draw it with the middle of its foot at `at`.
func paint(c: CanvasItem, at: Vector2) -> void:
	if ride.is_empty() or _open <= 0.0:
		return
	at.y += (1.0 - _open) * (1.0 - _open) * 210.0
	var fuels: bool = ride["sort"] in ["motor", "steam"]
	var wide := WIDE if fuels else 380.0
	var r := Rect2(at.x - wide * 0.5, at.y - HIGH, wide, HIGH)
	var free := R + 6.0
	UI.shadow(c, r.grow_individual(-6, -4, -6, -2), 12)
	UI.plate(c, "dash", r, free)
	var a := Rect2(r.position + Vector2(14, 9), Vector2(wide * 0.5 - free - 14, HIGH - 18))
	var b := Rect2(Vector2(r.end.x - 14 - a.size.x, a.position.y), a.size)
	for q in [a, b]:
		UI.scan(c, q.grow(-1.0))
	if fuels:
		_tank(c, a)
	else:
		_team(c, a)
	_knocks(c, b)
	_speed(c, Vector2(at.x, at.y - HIGH * 0.5 - 14.0))


## Fuel on top, and the little lights under it.
func _tank(c: CanvasItem, r: Rect2) -> void:
	var f: float = clampf(_fuel, 0.0, 1.0)
	var low: bool = ride["fuel"] < 0.13
	var throb := 0.5 + 0.5 * sin(_clock * 6.0)
	var col := UI.RED.lerp(UI.AMBER, throb) if low else UI.GLOW
	UI.beacon(c, r.position + Vector2(17, 20), "volt" if ride["electric"] else ("fire" if ride["sort"] == "steam" else "fuel"), 19, col, 0.5)
	UI.bar(c, Rect2(r.position + Vector2(32, 12), Vector2(r.size.x - 42, 15)), f, "red" if low else ("ice" if ride["electric"] else "green"))
	var lights := [["beam", ride["lit"], UI.ICE], ["brake", ride["hand"], UI.RED], ["engine", ride["works"] > 0.4 or not ride["running"], UI.RED if ride["works"] > 0.7 else UI.AMBER]]
	if ride["bells"]:
		lights.append(["siren", ride["beacon"], UI.ICE if fposmod(_clock * 2.6, 1.0) < 0.5 else UI.RED])
	for i in lights.size():
		var p := r.position + Vector2(17 + i * 29.0, r.size.y - 16)
		var l: Array = lights[i]
		if l[1]:
			UI.beacon(c, p, l[0], 18, l[2], 0.7)
		else:
			UI.icon(c, p, l[0], 18, Color(UI.FAINT, 0.75))


## What there is instead of an engine.
func _team(c: CanvasItem, r: Rect2) -> void:
	var how: String = {"beast": "in hand", "legs": "on the pedals", "hands": "between the shafts", "oars": "at the oars"}.get(ride["sort"], "")
	UI.lit(c, r.position + Vector2(9, 25), String(ride["name"]).capitalize(), 16, UI.GLOW, "label", 0, r.size.x - 14)
	UI.text(c, r.position + Vector2(9, 47), how, 14, UI.TEXT, "text", 0, r.size.x - 14)


## The thing itself from above, and where it has been struck.
func _knocks(c: CanvasItem, r: Rect2) -> void:
	var m := r.position + Vector2(r.size.x - 40, r.size.y * 0.5)
	var tone := func(k: String) -> Color:
		var v: float = _hurt.get(k, 0.0)
		var t := UI.mood(1.0 - v)
		return t.lerp(Color.WHITE, 0.8 * _flash.get(k, 0.0)) if v > 0.02 or _flash.get(k, 0.0) > 0.0 else Color(UI.DIM, 0.9)
	var w := 11.0
	var h := 25.0
	if ride["leans"]:
		w = 5.0
	# nose upwards: four sides, and the works in the middle
	var nose := PackedVector2Array([m + Vector2(-w + 3, -h), m + Vector2(w - 3, -h), m + Vector2(w, -h + 8), m + Vector2(-w, -h + 8)])
	var stern := PackedVector2Array([m + Vector2(-w, h - 7), m + Vector2(w, h - 7), m + Vector2(w - 2, h), m + Vector2(-w + 2, h)])
	c.draw_colored_polygon(nose, tone.call("front"))
	c.draw_colored_polygon(stern, tone.call("rear"))
	c.draw_rect(Rect2(m + Vector2(-w, -h + 10), Vector2(w * 0.36, h * 2.0 - 19)), tone.call("left"))
	c.draw_rect(Rect2(m + Vector2(w * 0.64, -h + 10), Vector2(w * 0.36, h * 2.0 - 19)), tone.call("right"))
	c.draw_rect(Rect2(m + Vector2(-w * 0.5, -h + 11), Vector2(w, 6)), tone.call("works"))
	c.draw_rect(Rect2(m + Vector2(-w * 0.5, -4), Vector2(w, 13)), Color(UI.DIM, 0.35))
	# its number, or its state in a word
	var worst: float = maxf(maxf(_hurt.get("front", 0.0), _hurt.get("rear", 0.0)), maxf(maxf(_hurt.get("left", 0.0), _hurt.get("right", 0.0)), _hurt.get("works", 0.0)))
	var word := "sound" if worst < 0.05 else ("scratched" if worst < 0.2 else ("dented" if worst < 0.45 else ("battered" if worst < 0.75 else ("failing" if worst < 0.95 else "a wreck"))))
	var wide := r.size.x - 66
	if ride["plate"] != "":
		UI.lit(c, r.position + Vector2(9, 27), ride["plate"], 15, UI.AMBER, "mono", 0, wide)
	UI.text(c, r.position + Vector2(9, 50 if ride["plate"] != "" else 38), word, 14, UI.mood(1.0 - worst), "text", 0, wide)


func _speed(c: CanvasItem, m: Vector2) -> void:
	c.draw_circle(m + Vector2(2, 5), R, Color(0, 0, 0, 0.34), true, -1, true)
	var g := R * GLASS
	c.draw_circle(m, g, Color("02120e"), true, -1, true)
	# numbers at round intervals, and no more of them than one can read
	var most: float = ride["top"]
	var gap := 1.0
	for s in [1.0, 2.0, 5.0, 10.0, 20.0, 25.0]:
		gap = s
		if most / s <= 8.0:
			break
	most = ceilf(most / gap) * gap
	var n := int(most / gap)
	for i in n * 2 + 1:
		var t := i / (n * 2.0)
		var d := Vector2.from_angle(FROM + ROUND * t)
		var main := i % 2 == 0
		var hot := t > 0.86
		c.draw_line(m + d * (g - 4.0), m + d * (g - (13.0 if main else 9.0)), UI.RED if hot else (UI.TEXT if main else UI.DIM), 2.0 if main else 1.2, true)
		if main:
			UI.text(c, m + d * (g - 23.0) + Vector2(0, 4), str(int(i * 0.5 * gap)), 11, UI.RED if hot else UI.TEXT, "label", 1)
	# how hard it is working, as a rim of light
	if ride["sort"] in ["motor", "steam"] and _revs > 0.01:
		var col := UI.GLOW.lerp(UI.AMBER, smoothstep(0.55, 0.8, _revs)).lerp(UI.RED, smoothstep(0.85, 1.0, _revs))
		UI.arc(c, m, g - 2.0, FROM, FROM + ROUND * clampf(_revs, 0.0, 1.0), 2.6, col)
	# blinkers
	var b: int = ride["blink"]
	if b != 0 and fposmod(_clock * 1.5, 1.0) < 0.5:
		for side in 2:
			if b & (side + 1):
				var p := m + Vector2(-15.0 + 30.0 * side, -20)
				var q := 1.0 if side == 1 else -1.0
				c.draw_colored_polygon(PackedVector2Array([p + Vector2(6 * q, 0), p + Vector2(-3 * q, -6), p + Vector2(-3 * q, 6)]), UI.GLOW)
	var back: bool = ride["back"]
	UI.lit(c, m + Vector2(0, 33), "%d" % roundi(_shown), 23, UI.AMBER if back else UI.GLOW, "label", 1)
	UI.text(c, m + Vector2(0, 47), "backwards" if back else "km/h", 10, UI.AMBER if back else UI.DIM, "label", 1)
	# the hand
	var d := Vector2.from_angle(FROM + ROUND * clampf(_shown / most, 0.0, 1.03))
	var side := Vector2(-d.y, d.x)
	for w: Array in [[5.0, Color(UI.AMBER, 0.20)], [2.4, UI.AMBER], [0.9, Color("fff0d0")]]:
		c.draw_colored_polygon(PackedVector2Array([m - d * 9.0 + side * w[0], m + d * (g - 9.0) + side * w[0] * 0.35, m + d * (g - 9.0) - side * w[0] * 0.35, m - d * 9.0 - side * w[0]]), w[1])
	c.draw_circle(m, 7.0, Color("1c1e24"), true, -1, true)
	c.draw_circle(m, 4.6, Color("6c6f7c"), true, -1, true)
	UI.plate(c, "clock", Rect2(m - Vector2(R, R), Vector2(R, R) * 2.0))
