class_name Hud
extends Control
## What one knows without asking: needs round the dial on the left, the body on the
## right, the belt between them, and whatever is under the crosshair.

const NEEDS := [["food", "food"], ["water", "drop"], ["sleep", "moon"], ["relief", "relief"], ["wash", "soap"], ["company", "chat"], ["fun", "joy"], ["comfort", "sofa"], ["safety", "shield"], ["purpose", "star"]]
const SEASONS := ["bloom", "sun", "leaf", "snow"]
const SEASON_TONES := [Color("f6a3c4"), Color("f2d95c"), Color("e39a4a"), Color("a9dcf2")]
const PLATES := {"head": Vector2(0, -40), "torso": Vector2(0, -12), "arm_l": Vector2(-17, -12), "arm_r": Vector2(17, -12), "leg_l": Vector2(-7, 22), "leg_r": Vector2(7, 22)}

var game: Node
var world: BloomWorld
var me := {}
var aim := {}
var hold := {}
var portrait: Texture2D
var toasts := []
var lines := []  # who, name, text, until, to
var dig := -1.0
var spread := 0.0
var compass := 0.0
var mode := ""  # small word under the crosshair
var scoped := false
var kept_t := 0.0
var jar := Canister.new()

var _flower := 0.0  # 1 in creative mode
var _shown := {}  # eased needs
var _belt := [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
var _name_t := 0.0
var _slot := 0
var _badges := {}
var _town := ""
var _town_t := 0.0
var _hurt := 0.0
var _beat := 0.0
var _clock := 0.0
var _quiet := 0.0  # 1 while a screen has the floor


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS


func _ready() -> void:
	jar.world = world
	jar.game = game
	add_child(jar)


func toast(s: String, icon := "") -> void:
	if toasts.size() > 0 and toasts[-1]["text"] == s and toasts[-1]["t"] < 2.0:
		toasts[-1]["t"] = 0.0
		return
	toasts.append({"text": s, "icon": icon, "t": 0.0})
	if toasts.size() > 6:
		toasts.pop_front()


func said(e: Dictionary) -> void:
	lines = lines.filter(func(l): return l["who"] != e["who"])
	lines.append({"who": e["who"], "to": e["to"], "name": e["name"], "text": e["text"], "secs": e["secs"], "t": 0.0, "at": e["at"], "loud": e["loud"]})
	if lines.size() > 14:
		lines.pop_front()


func hurt(v: float) -> void:
	_hurt = minf(_hurt + v, 1.0)


func _process(dt: float) -> void:
	_clock += dt
	var fresh: Dictionary = world.me() if Engine.get_process_frames() % 6 == 0 or me.is_empty() else {}
	if not fresh.is_empty():
		me = fresh
	for t in toasts:
		t["t"] += dt
	toasts = toasts.filter(func(t): return t["t"] < 5.0)
	for l in lines:
		l["t"] += dt
	lines = lines.filter(func(l): return l["t"] < l["secs"] + 0.6)
	_quiet = move_toward(_quiet, 1.0 if game.busy() and not game.screen.keeps_hud else 0.0, dt * 5.0)
	_hurt = move_toward(_hurt, 0.0, dt * 0.8)
	_name_t = maxf(_name_t - dt, 0.0)
	_town_t = maxf(_town_t - dt, 0.0)
	if me.is_empty():
		return
	var v: PackedFloat32Array = me["needs"]
	for i in NEEDS.size():
		var k: String = NEEDS[i][0]
		_shown[k] = lerpf(_shown.get(k, 0.0), v[i], 1.0 - exp(-dt * 4.0))
	if me["slot"] != _slot:
		_slot = me["slot"]
		_name_t = 2.2
	for i in 9:
		_belt[i] = lerpf(_belt[i], 1.0 if i == _slot else 0.0, 1.0 - exp(-dt * 14.0))
	if me["town"] != _town:
		_town = me["town"]
		_town_t = 5.0
	jar.step(dt, me["creative"])
	_flower = move_toward(_flower, 1.0 if me["creative"] else 0.0, dt * 4.0)
	_beat += dt * (1.1 + 1.6 * (1.0 - me["wind"]) + 1.2 * me["pain"] + (1.0 if me["foes"] > 0 else 0.0))
	queue_redraw()


func _draw() -> void:
	if me.is_empty():
		return
	_words()
	_notes()
	if _quiet > 0.98 and not (game.busy() and game.screen.keeps_dials):
		return
	if not scoped and _quiet < 0.1:
		_cross()
	# everything slides off its own edge when something else wants the room
	var off := _quiet * _quiet * 220.0
	var dials: float = 0.0 if game.busy() and game.screen.keeps_dials and size.x > 1500.0 else off
	draw_set_transform(Vector2(-dials * 1.6, 0))
	_dial(Vector2(116, size.y - 116), 1.0 if dials < off else 0.0)
	draw_set_transform(Vector2(dials, 0))
	_body(Vector2(size.x - 104, size.y - 108))
	if jar.shown() > 0.0:
		jar.paint(self, size.x - 26, size.y * 0.5 - 62, _clock, aim.get("kind", ""), me["creative"])
	draw_set_transform(Vector2(0, off))
	_belt_draw()
	draw_set_transform(Vector2.ZERO)
	_side()
	draw_set_transform(Vector2(0, -off))
	_bar()
	draw_set_transform(Vector2.ZERO)


# ------------------------------------------------------------- left: who, when, how one does

func _dial(c: Vector2, alone := 0.0) -> void:
	UI.sprig(self, c + Vector2(48, -78), 1.0, 1.1)
	# the clock lives in a pill that grows out of the dial
	if alone < 0.5:
		_time(c)
	draw_circle(c + Vector2(0, 3), 92, Color(0, 0, 0, 0.35), true, -1, true)
	draw_circle(c, 90, UI.INK, true, -1, true)
	draw_circle(c, 87.5, UI.RUST, true, -1, true)
	draw_circle(c, 84, UI.BRASS.darkened(0.15), true, -1, true)
	draw_circle(c, 82.5, UI.INK, true, -1, true)
	draw_circle(c, 80.5, UI.DEEP, true, -1, true)
	# a ring of ten needs, each its own piece of glass
	for i in NEEDS.size():
		var v: float = _shown.get(NEEDS[i][0], 0.0)
		var a := -PI * 0.5 + TAU * (i / 10.0) + 0.05
		var b := a + TAU / 10.0 - 0.10
		UI.arc(self, c, 71.5, a, b, 11.0, UI.INK)
		UI.arc(self, c, 71.5, a + 0.015, b - 0.015, 8.0, UI.NIGHT)
		if v > 0.02:
			UI.arc(self, c, 71.5, a + 0.015, a + 0.015 + (b - a - 0.03) * v, 8.0, UI.mood(v))
	# the portrait
	draw_circle(c, 62, UI.INK, true, -1, true)
	draw_circle(c, 60, UI.ENAMEL.darkened(0.12), true, -1, true)
	if portrait:
		var pts := PackedVector2Array()
		var uvs := PackedVector2Array()
		for i in 40:
			var d := Vector2.from_angle(i * TAU / 40.0)
			pts.append(c + d * 59.0)
			uvs.append(Vector2(0.5, 0.5) + d * 0.5)
		draw_colored_polygon(pts, Color.WHITE, uvs, portrait)
	draw_arc(c, 59.5, 0, TAU, 64, UI.INK, 2.0, true)
	draw_arc(c - Vector2(0, 1), 57, PI * 1.12, PI * 1.62, 20, Color(1, 1, 1, 0.35), 3.0, true)
	for i in NEEDS.size():
		var v: float = _shown.get(NEEDS[i][0], 0.0)
		var m := -PI * 0.5 + TAU * ((i + 0.5) / 10.0)
		var low := clampf((0.32 - v) / 0.25, 0.0, 1.0)
		var j := sin(_clock * 9.0) * 0.12 * low
		UI.button(self, c + Vector2.from_angle(m) * 87.0, 10.5 * (1.0 + 0.28 * low + j), NEEDS[i][1], false, false, UI.ENAMEL.lerp(UI.BLOOD, low))
	if _flower > 0.0:
		_flowered(c)


func _time(c: Vector2) -> void:
	var p := Rect2(c + Vector2(66, 34), Vector2(228, 36))
	UI.pill(self, p, UI.DEEP)
	UI.text(self, p.position + Vector2(48, 25), me["time"], 21, UI.PAPER, "round")
	var s: float = me["season"]
	var k := int(floor(s + 0.5)) % 4
	UI.icon(self, p.position + Vector2(122, 18), SEASONS[k], 24, SEASON_TONES[k])
	UI.text(self, p.position + Vector2(140, 24), "%.0f" % me["coins"], 17, UI.SUN, "bold")
	UI.icon(self, p.position + Vector2(208, 18), "coin", 24, UI.SUN)
	UI.text(self, p.position + Vector2(48, 56), me["date"], 14, UI.PALE)


## Creative mode: a flower where the face was, and the word for it.
func _flowered(c: Vector2) -> void:
	var a := _flower * _flower * (3.0 - 2.0 * _flower)
	draw_circle(c, 59.5, Color(UI.NIGHT, 0.62 * a), true, -1, true)
	for i in 28:
		# stitches round the rim, going slowly about
		var w := i * TAU / 28.0 + _clock * 0.12
		var d := Vector2.from_angle(w)
		draw_line(c + d * 52.0, c + d * 55.5, Color(UI.BLOOM, 0.75 * a), 2.0, true)
	UI.icon(self, c + Vector2(0, -7), "bloom", (58.0 + 2.0 * sin(_clock * 1.7)) * a)
	var f := UI.font("bold")
	var s := "CREATIVE"
	var w := 0.0
	for ch in s:
		w += f.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x + 2.0
	var x := c.x - w * 0.5 + 1.0
	for ch in s:
		UI.text(self, Vector2(x, c.y + 40), ch, 12, Color(UI.PAPER, a), "bold")
		x += f.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1, 12).x + 2.0
	var b := c + Vector2.from_angle(-PI * 0.30) * 112.0
	UI.button(self, b, 14.0 * a, "bloom", true)
	UI.text(self, b + Vector2(0, 31), Prefs.hint("creative"), 12, Color(UI.PAPER, a), "bold", 1)


# ------------------------------------------------------------- right: the state of the body

func _body(c: Vector2) -> void:
	var beat := pow(absf(sin(_beat * PI)), 6.0)
	draw_circle(c + Vector2(0, 3), 80, Color(0, 0, 0, 0.35), true, -1, true)
	draw_circle(c, 78, UI.INK, true, -1, true)
	draw_circle(c, 75.5, UI.RUST, true, -1, true)
	draw_circle(c, 72, UI.BRASS.darkened(0.15), true, -1, true)
	draw_circle(c, 70.5, UI.INK, true, -1, true)
	draw_circle(c, 68.5, UI.DEEP.lerp(UI.BLOOD.darkened(0.45), clampf(me["bleeding"] * 3.0 + _hurt * 0.6, 0.0, 0.9)), true, -1, true)
	# blood on the left of the ring, breath on the right
	var blood: float = clampf((me["blood"] - 0.35) / 0.65, 0.0, 1.0)
	_half(c, 60.0, blood, UI.BLOOD.lightened(0.10 * beat), true)
	_half(c, 60.0, me["wind"], UI.SKY, false)
	var h: Array = me.get("harm", [0, 0, 0, 0, 0, 0])
	var o := c + Vector2(0, 4)
	var tint := func(v: float) -> Color: return Color("e9e4ff").lerp(UI.SUN, clampf(v * 3.0, 0.0, 1.0)).lerp(UI.BLOOD, clampf(v * 1.7 - 0.25, 0.0, 1.0))
	var bits := [[Rect2(-9, -46, 18, 17), 0], [Rect2(-11, -27, 22, 30), 1], [Rect2(-20, -27, 7, 28), 2], [Rect2(13, -27, 7, 28), 3], [Rect2(-11, 5, 10, 32), 4], [Rect2(1, 5, 10, 32), 5]]
	var up := 1.0 if beat < 0.5 else 0.0
	for b in bits:
		var r: Rect2 = b[0]
		r.position += o - Vector2(0, up if b[1] < 4 else 0.0)
		draw_style_box(UI.box(UI.INK, UI.INK, 0, 4), r.grow(2.5))
	for b in bits:
		var r: Rect2 = b[0]
		r.position += o - Vector2(0, up if b[1] < 4 else 0.0)
		draw_rect(r, tint.call(float(h[b[1]])))
		draw_rect(Rect2(r.position, Vector2(r.size.x, 3)), Color(1, 1, 1, 0.35))
	UI.icon(self, c + Vector2(-50, -58), "blood", 26 + 4 * beat, UI.BLOOD.lightened(0.35))
	UI.icon(self, c + Vector2(50, -58), "wind", 26, UI.SKY)
	# what is wrong, as badges up the edge of the screen
	var y := c.y - 112.0
	var gone := (Canister.PX + 58.0) * jar.shown()
	for b in _wrongs():
		var t: float = _badges.get(b[0], 0.0)
		t = minf(t + 0.06, 1.0)
		_badges[b[0]] = t
		var e: float = 1.0 + 0.5 * sin(t * PI) + 0.05 * sin(_clock * 6.0 + y) * b[2]
		UI.button(self, Vector2(size.x - 34 - gone + (1.0 - t) * 60.0, y), 17.0 * e, b[0], false, false, UI.SUN.darkened(0.15).lerp(UI.BLOOD, b[2]))
		UI.text(self, Vector2(size.x - 62 - gone + (1.0 - t) * 60.0, y + 5), b[1], 14, UI.PAPER, "bold", 2)
		y -= 45.0


func _half(c: Vector2, r: float, v: float, col: Color, left: bool) -> void:
	var a := PI * 0.62
	var b := PI * 1.38
	if left:
		UI.arc(self, c, r, a, b, 11.0, UI.INK)
		UI.arc(self, c, r, a + 0.03, b - 0.03, 7.5, UI.NIGHT)
		if v > 0.01:
			UI.arc(self, c, r, a + 0.03, a + 0.03 + (b - a - 0.06) * v, 7.5, col)
	else:
		UI.arc(self, c, r, -PI * 0.38, PI * 0.38, 11.0, UI.INK)
		UI.arc(self, c, r, -PI * 0.38 + 0.03, PI * 0.38 - 0.03, 7.5, UI.NIGHT)
		if v > 0.01:
			UI.arc(self, c, r, PI * 0.38 - 0.03 - (PI * 0.76 - 0.06) * v, PI * 0.38 - 0.03, 7.5, col)


func _wrongs() -> Array:
	var v := []
	var add := func(icon: String, text: String, sev: float) -> void:
		if sev > 0.05:
			v.append([icon, text, clampf(sev, 0.0, 1.0)])
	add.call("blood", "bleeding", me["bleeding"] * 4.0)
	add.call("warn", "in pain", (me["pain"] - 0.15) * 1.6)
	add.call("skull", "poisoned", me["toxin"] * 1.6)
	add.call("eyedrop", "ill", (me["ill"] - 0.08) * 1.5)
	add.call("flask", "drunk", (me["drunk"] - 0.12) * 1.4)
	add.call("snow", "cold", (36.2 - me["heat"]) * 0.5)
	add.call("fire", "fever" if me["ill"] > 0.1 else "too hot", (me["heat"] - 37.9) * 0.6)
	add.call("moon", "worn out", (0.18 - me["needs"][2]) * 5.0)
	add.call("mind", "dazed", (0.75 - me["wits"]) * 1.8)
	add.call("cuffs", "wanted", me["wanted"] * 0.05)
	add.call("sword", "%d after you" % me["foes"], me["foes"] * 0.5)
	add.call("bell", "alarm", me["alarm"])
	for k in _badges.keys():
		if not v.any(func(b): return b[0] == k):
			_badges.erase(k)
	return v


# ------------------------------------------------------------- the belt

func _belt_draw() -> void:
	var px := 58.0
	var gap := 6.0
	var w := 9 * px + 8 * gap
	var at := Vector2((size.x - w) * 0.5, size.y - px - 22)
	var r := Rect2(at - Vector2(16, 12), Vector2(w + 32, px + 24))
	UI.panel(self, r, 18, UI.ENAMEL.darkened(0.08))
	UI.sprig(self, r.position + Vector2(r.size.x - 86, 0), 1.0, 0.8)
	UI.sprig(self, r.position + Vector2(86, 0), -1.0, 0.8)
	var v: Array = me["belt"]
	for i in 9:
		var t: float = _belt[i]
		var pop := t * (1.0 + 0.18 * sin(minf(_name_t, 0.35) / 0.35 * PI) if i == _slot else 1.0)
		var q := Rect2(at + Vector2(i * (px + gap), -12.0 * pop), Vector2(px, px)).grow(4.0 * pop)
		if t > 0.05:
			draw_style_box(UI.box(Color(0, 0, 0, 0.4), Color.TRANSPARENT, 0, 10), Rect2(q.position + Vector2(3, 8), q.size))
		UI.slot(self, q, i == _slot, false)
		UI.stack(self, q, v[i], world)
		UI.text(self, q.position + Vector2(7, 16), str(i + 1), 12, UI.PALE, "bold")
	var it = v[_slot]
	if it is Dictionary:
		if _name_t > 0.0:
			UI.text(self, Vector2(size.x * 0.5, r.position.y - 24), String(it["name"]).capitalize(), 21, Color(UI.PAPER, clampf(_name_t * 2.0, 0.0, 1.0)), "round", 1)
		if hold.get("gun", false):
			var a := Vector2(r.end.x + 20, r.end.y - 40)
			UI.icon(self, a + Vector2(12, 0), "gun", 34)
			UI.text(self, a + Vector2(36, 11), str(hold["load"]), 32, UI.PAPER, "round")
		elif it["cut"]:
			UI.text(self, Vector2(r.end.x + 18, r.end.y - 18), "%s  [%s]" % [me["form"], Prefs.hint("shape")], 15, UI.PALE, "bold")


# ------------------------------------------------------------- the middle of things

func _cross() -> void:
	var c := size * 0.5
	if Prefs.v["crosshair"]:
		var kind: String = aim.get("kind", "none")
		var col := UI.PAPER if kind != "person" else UI.BLOOM
		var s := 5.0 + spread * 9.0
		if hold.get("raised", false):
			for d in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				draw_line(c + d * s, c + d * (s + 7.0), UI.INK, 4.0)
				draw_line(c + d * s, c + d * (s + 7.0), col, 2.0)
		else:
			draw_circle(c, 4.2, Color(UI.INK, 0.7), true, -1, true)
			draw_circle(c, 2.4, col, true, -1, true)
			if kind == "block" and aim["verbs"].size() > 0 and dig < 0.0:
				UI.arc(self, c, 11.0, 0.0, TAU, 4.5, Color(UI.INK, 0.6))
				UI.arc(self, c, 11.0, 0.0, TAU, 2.0, UI.BRASS)
	if dig >= 0.0:
		UI.arc(self, c, 19, -PI * 0.5, PI * 1.5, 8.0, Color(UI.INK, 0.8))
		if dig > 0.01:
			UI.arc(self, c, 19, -PI * 0.5, -PI * 0.5 + TAU * dig, 5.0, UI.BRASS)
	if aim.get("name", "") != "" and aim["kind"] != "block" and not hold.get("raised", false):
		var y := c.y + 44.0
		if aim["kind"] == "person":
			# a name is worth a plate of its own
			var nw := UI.font("round").get_string_size(aim["name"], HORIZONTAL_ALIGNMENT_LEFT, -1, 17).x
			draw_style_box(UI.box(Color(0.07, 0.06, 0.05, 0.82), UI.BRASS.darkened(0.2), 1, 13), Rect2(c.x - nw * 0.5 - 14, y - 18, nw + 28, 26))
			UI.text(self, Vector2(c.x, y), aim["name"], 17, UI.PAPER, "round", 1)
			y += 5
		else:
			UI.text(self, Vector2(c.x, y), String(aim["name"]).capitalize(), 18, UI.PAPER, "round", 1)
		if aim["sub"] != "":
			y += 20
			UI.text(self, Vector2(c.x, y), aim["sub"], 14, UI.PALE, "text", 1)
		var verbs: PackedStringArray = aim["verbs"]
		var bits := []
		for i in mini(verbs.size(), 2):
			bits.append([Prefs.hint(["use", "other"][i]), verbs[i]])
		_keys(Vector2(c.x, y + 24), bits, 16)
	if mode != "":
		UI.text(self, c + Vector2(0, -34), mode, 15, UI.PALE, "text", 1)
	var it = me["belt"][_slot] if me.has("belt") and me["belt"].size() == 9 else null
	if it is Dictionary and it["name"] == "NPC collar" and dig < 0.0:
		var tips := []
		if me["chain"] != "":
			tips = [[Prefs.hint("attack"), "jerk it; hold to haul"], [Prefs.hint("alt"), "take the collar off"], [Prefs.hint("drop"), "let go of the end"]]
		elif it["locked"]:
			tips = [[Prefs.hint("drop"), "pick up the end of the chain"]]
		elif aim.get("kind", "") == "person":
			tips = [[Prefs.hint("alt"), "close it round their neck"]]
		_keys(Vector2(c.x, size.y - 150.0), tips, 14)


## Keys and what they do, in a row on a strip dark enough to read them on anything.
func _keys(c: Vector2, bits: Array, px: int) -> void:
	if bits.is_empty():
		return
	var gap := 22.0
	var w := -gap
	var wide := []
	for b in bits:
		var kw := maxf(UI.font("bold").get_string_size(b[0], HORIZONTAL_ALIGNMENT_LEFT, -1, px - 2).x + 12, 24.0)
		wide.append([kw, UI.font().get_string_size(b[1], HORIZONTAL_ALIGNMENT_LEFT, -1, px).x])
		w += kw + 8 + wide[-1][1] + gap
	draw_style_box(UI.box(Color(0.07, 0.06, 0.05, 0.58), Color(0, 0, 0, 0), 0, 15), Rect2(c.x - w * 0.5 - 10, c.y - 16, w + 24, 32))
	var x := c.x - w * 0.5
	for i in bits.size():
		var r := Rect2(x, c.y - 12, wide[i][0], 24)
		draw_style_box(UI.box(UI.PAPER, UI.INK, 2, 6, 2), r)
		draw_string(UI.font("bold"), r.position + Vector2(0, 17), bits[i][0], HORIZONTAL_ALIGNMENT_CENTER, wide[i][0], px - 2, UI.INK)
		UI.text(self, Vector2(x + wide[i][0] + 8, c.y + 6), bits[i][1], px)
		x += wide[i][0] + 8 + wide[i][1] + gap


## Speech over heads, and subtitles for what is meant for you.
func _words() -> void:
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var low := size.y - 190.0
	for l in lines:
		var at: Vector3 = world.head_of(l["who"])
		if at == Vector3.ZERO:
			at = l["at"]
		if at == Vector3.ZERO:
			continue
		var d := cam.global_position.distance_to(at)
		var a := clampf(l["t"] * 6.0, 0.0, 1.0) * clampf((l["secs"] + 0.6 - l["t"]) * 2.5, 0.0, 1.0)
		if l["to"] == 1 and Prefs.v["subtitles"]:
			var v := UI.wrap("%s: %s" % [l["name"], l["text"]], 20, 820)
			for i in v.size():
				UI.text(self, Vector2(size.x * 0.5, low - (v.size() - 1 - i) * 26), v[i], 20, Color(UI.PAPER, a), "text", 1)
			low -= v.size() * 26 + 6
			continue
		if d > 13.0 * maxf(l["loud"], 0.6) or cam.is_position_behind(at):
			continue
		var p := cam.unproject_position(at) / (get_viewport().get_visible_rect().size / size)
		if not Rect2(Vector2.ZERO, size).grow(400).has_point(p):
			continue
		var px := int(clampf(20.0 - d * 0.75, 11.0, 18.0))
		# words come one after another, as they are said
		var full: String = l["text"]
		var n := int(full.length() * clampf(l["t"] / maxf(l["secs"] * 0.7, 0.3), 0.0, 1.0))
		var v := UI.wrap(full, px, 250.0)
		var w := 0.0
		for s in v:
			w = maxf(w, UI.font().get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x)
		var h := v.size() * px * 1.28
		var r := Rect2(p - Vector2(w * 0.5 + 11, h + 26), Vector2(w + 22, h + 13))
		var fade := a * clampf((13.0 - d) / 4.0 + 0.4, 0.0, 1.0)
		draw_style_box(UI.box(Color(UI.PAPER, snappedf(0.94 * fade, 0.1)), Color(UI.INK, snappedf(fade, 0.1)), 2, 11), r)
		draw_colored_polygon([Vector2(p.x - 7, r.end.y - 2), Vector2(p.x + 7, r.end.y - 2), Vector2(p.x, r.end.y + 10)], Color(UI.PAPER, 0.94 * fade))
		var used := 0
		for i in v.size():
			var part := v[i].substr(0, maxi(n - used, 0))
			used += v[i].length() + 1
			draw_string(UI.font(), r.position + Vector2(11, 6 + (i + 0.78) * px * 1.28), part, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color(UI.INK, fade))


# ------------------------------------------------------------- round the edges

## The strip along the top: which way one faces, and what lies that way.
func _bar() -> void:
	var w := 460.0
	var r := Rect2((size.x - w) * 0.5, 12, w, 30)
	UI.pill(self, r, UI.DEEP)
	var names := ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
	for i in 24:
		var a := wrapf(i * TAU / 24.0 - compass, -PI, PI)
		if absf(a) > 1.25:
			continue
		var x := r.get_center().x + a / 1.25 * (w * 0.5 - 20)
		var f := 1.0 - pow(absf(a) / 1.25, 3.0)
		if i % 3 == 0:
			UI.text(self, Vector2(x, r.position.y + 22), names[i / 3], 17 if i % 6 == 0 else 13, Color(UI.SUN if i == 0 else UI.PAPER, f), "bold", 1)
		else:
			draw_line(Vector2(x, r.position.y + 11), Vector2(x, r.position.y + 19), Color(UI.PALE, 0.6 * f), 2.0)
	for m in game.marks():
		var d: Vector3 = m["at"] - game.player.global_position
		var a := wrapf(atan2(d.x, -d.z) - compass, -PI, PI)
		if absf(a) < 1.25:
			UI.icon(self, Vector2(r.get_center().x + a / 1.25 * (w * 0.5 - 20), r.end.y + 9), m["icon"], 22, m.get("tone", Color.WHITE))
	draw_colored_polygon([Vector2(size.x * 0.5 - 6, r.position.y - 5), Vector2(size.x * 0.5 + 6, r.position.y - 5), Vector2(size.x * 0.5, r.position.y + 5)], UI.BRASS)
	if _town_t > 0.0:
		var a := clampf((5.0 - _town_t) * 1.5, 0.0, 1.0) * clampf(_town_t, 0.0, 1.0)
		UI.text(self, Vector2(size.x * 0.5, 118), _town.capitalize() if _town == "the wild" else _town, 52, Color(UI.PAPER, a), "title", 1)


## How well one is hidden, while hiding.
func _side() -> void:
	if not me["crouch"]:
		return
	var c := Vector2(size.x * 0.5, size.y - 176)
	var s: float = me["seen"]
	UI.icon(self, c, "eye", 40, Color(1, 1, 1, 0.35).lerp(UI.BLOOD, s) if s > 0.05 else Color(1, 1, 1, 0.35))
	UI.tube(self, Rect2(c + Vector2(-60, 20), Vector2(120, 9)), 1.0 - me["lit"], UI.PALE)


func _notes() -> void:
	var y := 26.0
	for i in range(toasts.size() - 1, -1, -1):
		var t: Dictionary = toasts[i]
		var a := clampf(t["t"] * 5.0, 0.0, 1.0) * clampf((5.0 - t["t"]) * 1.5, 0.0, 1.0)
		var v := UI.wrap(t["text"], 16, 330)
		var w := 0.0
		for s in v:
			w = maxf(w, UI.font().get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, 16).x)
		var h := v.size() * 21.0 + 16
		var r := Rect2(size.x - w - 44 + (1.0 - a) * 40.0, y, w + 28, h)
		draw_style_box(UI.box(Color(UI.NIGHT, snappedf(0.86 * a, 0.1)), Color(UI.RUST, snappedf(a, 0.1)), 2, 10), r)
		for k in v.size():
			UI.text(self, r.position + Vector2(14, 24 + k * 21), v[k], 16, Color(UI.PAPER, a))
		y += (h + 8) * a
