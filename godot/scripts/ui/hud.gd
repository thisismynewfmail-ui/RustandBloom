class_name Hud
extends Control
## What one knows without asking: needs round the dial on the left, the body on the
## right, the belt between them, and whatever is under the crosshair. All of it is set in
## metal (`UI`, `world/plate.rs`); nothing here decides anything.

const NEEDS := [["food", "food"], ["water", "drop"], ["sleep", "moon"], ["relief", "relief"], ["wash", "soap"], ["company", "chat"], ["fun", "joy"], ["comfort", "sofa"], ["safety", "shield"], ["purpose", "star"]]
const SEASONS := ["bloom", "sun", "leaf", "snow"]
const SEASON_TONES := [Color("ff8db4"), Color("ffd23e"), Color("ff9a3e"), Color("9adcf2")]
const DIAL := 101.0  # how big the dial is, from its middle to its corners
## The figure on the screen at the right, part by part, on a field 60 wide and 100 high: head,
## trunk, arms and legs, as `harm` counts them.
const FIGURE := [
	[[Vector2(-6, -46), Vector2(6, -46), Vector2(9, -43), Vector2(9, -34), Vector2(5, -29), Vector2(-5, -29), Vector2(-9, -34), Vector2(-9, -43)]],
	[[Vector2(-12, -26), Vector2(12, -26), Vector2(14, -21), Vector2(11, -6), Vector2(-11, -6), Vector2(-14, -21)], [Vector2(-10, -4), Vector2(10, -4), Vector2(12, 5), Vector2(-12, 5)]],
	[[Vector2(-15, -26), Vector2(-16, -20), Vector2(-17, -8), Vector2(-22, -8), Vector2(-21, -23)], [Vector2(-17, -6), Vector2(-16, 9), Vector2(-21, 9), Vector2(-22, -6)]],
	[[Vector2(15, -26), Vector2(21, -23), Vector2(22, -8), Vector2(17, -8), Vector2(16, -20)], [Vector2(17, -6), Vector2(22, -6), Vector2(21, 9), Vector2(16, 9)]],
	[[Vector2(-12, 7), Vector2(-1.5, 7), Vector2(-2, 24), Vector2(-10, 24)], [Vector2(-10, 26), Vector2(-2, 26), Vector2(-3, 45), Vector2(-9, 45)]],
	[[Vector2(1.5, 7), Vector2(12, 7), Vector2(10, 24), Vector2(2, 24)], [Vector2(2, 26), Vector2(10, 26), Vector2(9, 45), Vector2(3, 45)]],
]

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
## how much nearer things look through whatever one has one's eye to; 1 for nothing
var glass := 1.0
var glass_by := 2  # whose glass it is, as the gunsmiths are numbered
var glass_wound := 0.0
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
var _seen := Rect2()  # what is looked at, as it lies on the screen
var _mini_map: Texture2D
var _mini_at := Rect2()
var _mini_t := -9.0
var _mini_look := -9.0
var _mini_places := []
var _mini_life := []
var _mini_pins := []
var _mini_signs := {}
var _seen_t := 0.0
var _astray := 0.0  # where a shot may go just now, in units of the page round the crosshair
var _near := 0.0  # 1 when what is looked at is within reach of what is in the hand
var _lessons := {}  # which sorts of weapon one has been told the keys of, and how often


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED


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
		_lesson()
	for i in 9:
		_belt[i] = lerpf(_belt[i], 1.0 if i == _slot else 0.0, 1.0 - exp(-dt * 14.0))
	if me["town"] != _town:
		_town = me["town"]
		_town_t = 5.0
	jar.step(dt, me["creative"])
	_flower = move_toward(_flower, 1.0 if me["creative"] else 0.0, dt * 4.0)
	_look(dt)
	_steady(dt)
	_beat += dt * (1.1 + 1.6 * (1.0 - me["wind"]) + 1.2 * me["pain"] + (1.0 if me["foes"] > 0 else 0.0))
	queue_redraw()


## Follow what is under the crosshair with a frame round it.
func _look(dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	var on: bool = aim.has("box") and cam != null and aim.get("name", "") != "" and not hold.get("raised", false) and (aim["kind"] != "block" or aim["verbs"].size() > 0)
	_seen_t = move_toward(_seen_t, 1.0 if on else 0.0, dt * 9.0)
	if not on:
		return
	var b: AABB = aim["box"]
	# (what lies askew has corners of its own)
	var pts: PackedVector3Array = aim.get("corners", PackedVector3Array())
	for i in 8 if pts.is_empty() else 0:
		pts.append(b.get_endpoint(i))
	var lo := Vector2.INF
	var hi := -Vector2.INF
	var s: Vector2 = size / get_viewport().get_visible_rect().size
	for p in pts:
		if cam.is_position_behind(p):
			return
		var q := cam.unproject_position(p) * s
		lo = lo.min(q)
		hi = hi.max(q)
	var r := Rect2(lo, hi - lo).grow(7.0).intersection(Rect2(Vector2(20, 20), size - Vector2(40, 40)))
	if r.size.x < 1.0 or r.size.y < 1.0:
		return
	# it jumps to a new thing, and then keeps up with it
	var k := 1.0 - exp(-dt * (30.0 if _seen_t > 0.9 else 14.0))
	_seen = r.grow(26.0) if _seen_t < 0.12 else Rect2(_seen.position.lerp(r.position, k), _seen.size.lerp(r.size, k))


func _draw() -> void:
	if me.is_empty():
		return
	UI.tune(self)
	if glass > 1.0:
		Eyeglass.paint(self, size, glass, glass_by, _clock, Vector2(sin(_clock * 1.3), cos(_clock * 1.7)) * size.y * 0.0025, glass_wound)
	_words()
	_notes()
	if _quiet > 0.98 and not (game.busy() and game.screen.keeps_dials):
		return
	if _quiet < 0.1:
		if not scoped:
			_cross()
		_works()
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
	if Prefs.v["minimap"]:
		draw_set_transform(Vector2(dials, 0))
		_mini()
		draw_set_transform(Vector2.ZERO)


# ------------------------------------------------------------- left: who, when, how one does

func _dial(c: Vector2, alone := 0.0) -> void:
	# the clock is a bar that runs out of the side of the dial
	if alone < 0.5:
		_time(c)
	UI.vine(self, c + Vector2(50, -84), 1.0, 1.15)
	draw_circle(c + Vector2(3, 6), DIAL, Color(0, 0, 0, 0.32), true, -1, true)
	# the portrait, on a screen of its own
	var glass := DIAL * 0.60
	draw_circle(c, glass, Color("021a16"), true, -1, true)
	for i in 5:
		draw_line(c + Vector2(-glass, -36 + i * 18.0), c + Vector2(glass, -36 + i * 18.0), Color(UI.GLOW, 0.06), 1.0)
	if portrait:
		var pts := PackedVector2Array()
		var uvs := PackedVector2Array()
		for i in 48:
			var d := Vector2.from_angle(i * TAU / 48.0)
			pts.append(c + d * glass)
			uvs.append(Vector2(0.5, 0.5) + d * 0.5)
		draw_colored_polygon(pts, Color.WHITE, uvs, portrait)
	_tube(c, glass)
	if _flower > 0.0:
		_flowered(c, glass)
	UI.plate(self, "dial", Rect2(c - Vector2(DIAL, DIAL), Vector2(DIAL, DIAL) * 2.0))
	# ten sides, ten needs: each a bar of light with its sign outside it
	for i in NEEDS.size():
		var v: float = _shown.get(NEEDS[i][0], 0.0)
		var m := -PI * 0.5 + TAU * ((i + 0.5) / 10.0)
		var low := clampf((0.32 - v) / 0.25, 0.0, 1.0)
		var throb := 0.5 + 0.5 * sin(_clock * 7.0)
		_gauge(c, m, v, low * throb)
		var p := c + Vector2.from_angle(m) * (DIAL * 0.945)
		var px := 23.0 + 3.0 * low * throb
		var q := Rect2(p - Vector2(px, px) * 0.5, Vector2(px, px))
		draw_rect(Rect2(q.position + Vector2(1, 2), q.size), Color(0, 0, 0, 0.4))
		UI.plate(self, "mkey", q, 0.0, Color.WHITE, Vector2(23, 23))
		if low > 0.0:
			draw_rect(q.grow(-3.0), Color(UI.RED.darkened(0.45), low * (0.45 + 0.45 * throb)))
		UI.icon(self, p, NEEDS[i][1], 14.5 + 1.5 * low * throb, UI.SILVER.lerp(UI.mood(v), 0.75) if low < 0.5 else Color("ffd8de"))


## The glass of a round screen: lines, darkness towards the rim, and the light of a window on it.
func _tube(c: Vector2, r: float) -> void:
	var y := -r + 1.0
	while y < r:
		var w := sqrt(maxf(r * r - y * y, 0.0))
		UI.hair(self, Rect2(c.x - w, c.y + y, w * 2.0, 1.0), Color(0, 0.03, 0.02, 0.24))
		y += 3.0
	for i in 4:
		draw_arc(c, r - 1.5 - i * 3.0, 0, TAU, 48, Color(0, 0.05, 0.04, 0.34 - i * 0.08), 3.2, true)
	draw_arc(c, r * 0.86, PI * 1.12, PI * 1.45, 16, Color(0.8, 1, 0.95, 0.20), 3.0, true)


## The bar in one side of the dial, filling clockwise.
func _gauge(c: Vector2, m: float, v: float, alarm: float) -> void:
	# (where the slots are: `DIAL` in `plate.rs`)
	var at := c + Vector2.from_angle(m) * DIAL * 0.755
	var along := Vector2.from_angle(m + PI * 0.5)
	var out := Vector2.from_angle(m)
	var half := DIAL * 0.185 - 0.6
	var thick := DIAL * 0.052 - 0.6
	var col := UI.mood(v)
	if alarm > 0.0:
		var a := at - along * half
		draw_colored_polygon([a - out * thick, a + along * half * 2.0 - out * thick, a + along * half * 2.0 + out * thick, a + out * thick], Color(UI.RED, 0.30 * alarm))
	if v < 0.01:
		return
	var a0 := at - along * half
	var a1 := a0 + along * half * 2.0 * clampf(v, 0.0, 1.0)
	var dark := col.darkened(0.70)
	var end := col.darkened(0.16)
	for s in [-1.0, 1.0]:
		draw_polygon(PackedVector2Array([a0, a1, a1 + out * thick * s, a0 + out * thick * s]), PackedColorArray([col.lightened(0.12), end, dark, dark]))
	draw_line(a0, a1, col.lightened(0.62), 1.3, true)
	draw_line(a1 - out * thick, a1 + out * thick, Color(1, 1, 1, 0.55), 1.2, true)


func _time(c: Vector2) -> void:
	var p := Rect2(c + Vector2(66, 34), Vector2(228, 36))
	UI.shadow(self, p, 8)
	UI.plate(self, "strip", p)
	UI.scan(self, p.grow(-5.0))
	UI.lit(self, p.position + Vector2(42, 25), me["time"], 19, UI.GLOW, "label")
	draw_rect(Rect2(p.position + Vector2(104, 8), Vector2(1, 20)), UI.FAINT)
	var s: float = me["season"]
	var k := int(floor(s + 0.5)) % 4
	UI.beacon(self, p.position + Vector2(121, 18), SEASONS[k], 18, SEASON_TONES[k], 0.5)
	draw_rect(Rect2(p.position + Vector2(138, 8), Vector2(1, 20)), UI.FAINT)
	UI.icon(self, p.position + Vector2(155, 18), "coin", 18, UI.AMBER)
	UI.lit(self, p.position + Vector2(218, 24), "%.0f" % me["coins"], 17, UI.AMBER, "label", 2, 50)
	UI.over(self, p.position + Vector2(42, 53), me["date"], 14, UI.TEXT, "label")


## Creative mode: a flower where the face was, and the word for it.
func _flowered(c: Vector2, r: float) -> void:
	var a := _flower * _flower * (3.0 - 2.0 * _flower)
	draw_circle(c, r, Color(0.0, 0.07, 0.055, 0.72 * a), true, -1, true)
	for i in 36:
		var d := Vector2.from_angle(i * TAU / 36.0 + _clock * 0.12)
		draw_line(c + d * (r - 9.0), c + d * (r - (5.0 if i % 3 else 3.0)), Color(UI.ROSE, 0.8 * a), 1.6, true)
	UI.beacon(self, c + Vector2(0, -8), "bloom", (50.0 + 2.0 * sin(_clock * 1.7)) * a, UI.ROSE)
	UI.lit(self, c + Vector2(0, 38), "CREATIVE", 11, Color(UI.GLOW, a), "head", 1)
	UI.over(self, c + Vector2(0, 52), Prefs.hint("creative"), 11, Color(UI.TEXT, a), "label", 1)


# ------------------------------------------------------------- right: the state of the body

func _body(c: Vector2) -> void:
	var beat := pow(absf(sin(_beat * PI)), 6.0)
	var w := 82.0
	var bad := clampf(me["bleeding"] * 3.0 + _hurt * 0.6, 0.0, 0.9)
	draw_circle(c + Vector2(3, 6), w * 1.04, Color(0, 0, 0, 0.32), true, -1, true)
	# (the measures of the plate: `SCOPE` in `plate.rs`)
	var glass := Rect2(c - Vector2(w * 0.53, w * 0.76), Vector2(w * 1.06, w * 1.52))
	draw_rect(glass, Color("02120e").lerp(Color("3a0612"), bad))
	for i in 7:
		UI.hair(self, Rect2(glass.position.x, glass.position.y + 9 + i * 18.0, glass.size.x, 1), Color(UI.GLOW, 0.07))
	for i in 5:
		UI.hair(self, Rect2(glass.position.x + 7 + i * 18.0, glass.position.y, 1, glass.size.y), Color(UI.GLOW, 0.05))
	_figure(c + Vector2(0, 1), beat)
	# a line that goes down it, looking for trouble
	var sweep := fposmod(_clock * 0.42, 1.35)
	if sweep < 1.0:
		var y := glass.position.y + glass.size.y * sweep
		UI.hair(self, Rect2(glass.position.x, y, glass.size.x, 1.2), Color(UI.GLOW, 0.45))
		draw_rect(Rect2(glass.position.x, y - 9.0, glass.size.x, 9.0), Color(UI.GLOW, 0.05))
	UI.scan(self, glass)
	UI.plate(self, "scope", Rect2(c - Vector2(w, w), Vector2(w, w) * 2.0))
	# blood in the slot on the left, breath in the one on the right
	var blood: float = clampf((me["blood"] - 0.35) / 0.65, 0.0, 1.0)
	var slot := Vector2(w * 0.15, w * 0.84) - Vector2(1.2, 1.2)
	UI.column(self, Rect2(c + Vector2(-w * 0.74, 0) - slot * 0.5, slot), blood, UI.RED.lightened(0.14 * beat))
	UI.column(self, Rect2(c + Vector2(w * 0.74, 0) - slot * 0.5, slot), me["wind"], UI.ICE.darkened(0.1))
	UI.stamp(self, c + Vector2(-w * 0.70, -w * 0.535), "blood", 14 + 1.6 * beat, Color("ffb0bc"))
	UI.stamp(self, c + Vector2(w * 0.70, -w * 0.535), "wind", 14, Color("cdeeff"))
	# what is wrong, as keys up the edge of the screen
	var y := c.y - 112.0
	var gone := (Canister.PX + 58.0) * jar.shown()
	for b in _wrongs():
		var t: float = _badges.get(b[0], 0.0)
		t = minf(t + 0.06, 1.0)
		_badges[b[0]] = t
		var x: float = size.x - 34 - gone + (1.0 - t) * 60.0
		var col: Color = UI.AMBER.lerp(UI.RED, b[2])
		var px: float = 33.0 * (1.0 + 0.4 * sin(t * PI))
		var q := Rect2(Vector2(x, y) - Vector2(px, px) * 0.5, Vector2(px, px))
		var tw := UI.width(b[1], 14, "label")
		draw_rect(Rect2(q.position.x - tw - 22, y - 11, tw + 22, 22), Color(0.01, 0.03, 0.03, 0.72))
		draw_rect(Rect2(q.position.x - tw - 22, y - 11, 2, 22), col)
		UI.text(self, Vector2(q.position.x - 9, y + 5), b[1], 14, col.lightened(0.35), "label", 2)
		UI.plate(self, "mkey", q, 0.0, Color.WHITE, Vector2(33, 33))
		draw_rect(q.grow(-5.0), Color(col.darkened(0.72), 0.75 + 0.25 * sin(_clock * 6.0 + y) * b[2]))
		UI.beacon(self, q.get_center(), b[0], 19, col.lightened(0.12), 0.6 + 0.4 * sin(_clock * 6.0 + y) * b[2])
		y -= 43.0


## The body as the scanner sees it: green where it is whole, then amber, then red.
func _figure(c: Vector2, beat: float) -> void:
	var h: Array = me.get("harm", [0, 0, 0, 0, 0, 0])
	var up := Vector2(0, -0.8) if beat < 0.5 else Vector2.ZERO
	for i in FIGURE.size():
		var v := float(h[i])
		var col := UI.GLOW.lerp(UI.AMBER, clampf(v * 3.0, 0.0, 1.0)).lerp(UI.RED, clampf(v * 1.8 - 0.3, 0.0, 1.0))
		var blink := 1.0 if v < 0.55 else 0.65 + 0.35 * sin(_clock * 8.0)
		for q in FIGURE[i]:
			var p := PackedVector2Array()
			for a in q:
				p.append(c + a * 1.13 + (up if i < 4 else Vector2.ZERO))
			draw_colored_polygon(p, Color(col, (0.30 + 0.25 * clampf(v * 2.0, 0.0, 1.0)) * blink))
			p.append(p[0])
			draw_polyline(p, Color(col, 0.95 * blink), 1.3, true)
	# where the heart is
	draw_circle(c + Vector2(3.5, -19), 1.6 + 1.8 * beat, Color(UI.RED, 0.9), true, -1, true)


func _wrongs() -> Array:
	var v := []
	var add := func(icon: String, text: String, sev: float) -> void:
		if sev > 0.05:
			v.append([icon, text, clampf(sev, 0.0, 1.0)])
	add.call("blood", "bleeding", me["bleeding"] * 4.0)
	add.call("warn", "in pain", (me["pain"] - 0.15) * 1.6)
	add.call("skull", "poisoned", me["toxin"] * 1.6)
	add.call("syringe", "ill", (me["ill"] - 0.08) * 1.5)
	add.call("flask", "drunk", (me["drunk"] - 0.12) * 1.4)
	add.call("snow", "cold", (36.2 - me["heat"]) * 0.5)
	add.call("fire", "fever" if me["ill"] > 0.1 else "too hot", (me["heat"] - 37.9) * 0.6)
	add.call("moon", "worn out", (0.18 - me["needs"][2]) * 5.0)
	add.call("mind", "dazed", (0.75 - me["wits"]) * 1.8)
	add.call("cuffs", "wanted", me["wanted"] * 0.05)
	add.call("swords", "%d after you" % me["foes"], me["foes"] * 0.5)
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
	var r := Rect2(at - Vector2(18, 21), Vector2(w + 36, px + 34))
	UI.shadow(self, r.grow_individual(-4, -12, -4, -2), 12)
	UI.plate(self, "belt", r)
	UI.plate(self, "lamp", Rect2(r.position.x + 20, r.position.y + 4.2, 84, 3.4))
	UI.plate(self, "lamp", Rect2(r.end.x - 104, r.position.y + 4.2, 84, 3.4))
	var v: Array = me["belt"]
	for i in 9:
		var t: float = _belt[i]
		var pop := t * (1.0 + 0.18 * sin(minf(_name_t, 0.35) / 0.35 * PI) if i == _slot else 1.0)
		var q := Rect2(at + Vector2(i * (px + gap), -10.0 * pop), Vector2(px, px)).grow(3.0 * pop)
		if t > 0.05:
			draw_rect(Rect2(q.position + Vector2(2, 9), q.size), Color(0, 0, 0, 0.45))
			UI.plate(self, "slab", q.grow(5.0), 0.0, Color(1, 1, 1, t), Vector2(74, 74))
		UI.slot(self, q, i == _slot, false)
		UI.stack(self, q, v[i], world)
		UI.text(self, q.position + Vector2(5, 14), str(i + 1), 12, UI.GLOW if i == _slot else UI.DIM, "label")
	var it = v[_slot]
	if it is Dictionary:
		if _name_t > 0.0:
			_named(it, r.position.y - 20.0, clampf(_name_t * 2.0, 0.0, 1.0))
		if it.has("tone"):
			# (with the interface at its largest there is no room for a picture on this side of the body)
			var room := size.x - 198.0 - r.end.x
			var fed: bool = it["most"] > 0
			var broad := (268.0 if room > 280.0 else 124.0) if fed else (150.0 if room > 162.0 else 0.0)
			if broad > 0.0:
				_gun(Rect2(r.end.x + 12, r.end.y - 84, broad, 76), it)
		elif it["cut"]:
			UI.over(self, Vector2(r.end.x + 16, r.end.y - 18), "%s  [%s]" % [me["form"], Prefs.hint("shape")], 15, UI.TEXT, "label")


# ------------------------------------------------------------- the middle of things

func _cross() -> void:
	var c := size * 0.5
	if _seen_t > 0.02:
		var kind: String = aim.get("kind", "")
		UI.brackets(self, _seen.grow(1.0), Color(0, 0.05, 0.04, 0.55 * _seen_t), 15.0, 4.0)
		UI.brackets(self, _seen, Color(UI.ROSE if kind == "person" else UI.GLOW, 0.95 * _seen_t), 14.0, 2.0)
	if Prefs.v["crosshair"]:
		var kind: String = aim.get("kind", "none")
		var col := UI.GLOW if kind != "person" else UI.ROSE
		if hold.get("arm", false) and hold.get("cross", "hand") != "hand":
			_reticle(c, UI.ROSE if kind in ["person", "beast"] else UI.GLOW)
		else:
			# a small cross with a gap in it
			for d in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				draw_line(c + d * 3.0, c + d * 8.0, Color(0, 0.05, 0.04, 0.7), 3.4)
				draw_line(c + d * 3.5, c + d * 7.5, Color(col, 0.95), 1.4)
			if kind == "block" and aim["verbs"].size() > 0 and dig < 0.0:
				UI.brackets(self, Rect2(c - Vector2(13, 13), Vector2(26, 26)), UI.GLOW, 6.0, 1.6)
	if dig >= 0.0:
		var q := Rect2(c + Vector2(-34, 20), Vector2(68, 9))
		UI.inset(self, q)
		UI.column(self, Rect2(q.position, Vector2(maxf(q.size.x * dig, 0.5), q.size.y)), 1.0, UI.AMBER)
	var busy: bool = hold.get("raised", false)
	if not busy and not UI.arm(aim.get("item"), world).is_empty():
		# a weapon lying there: all there is to know of it, held against what is in the hand
		var mine = me["belt"][_slot] if me["belt"].size() == 9 else null
		var h := UI.arm_card(null, c, aim["item"], world, mine)
		UI.arm_card(self, Vector2(c.x + 96.0 + 40.0 * (1.0 - _seen_t), clampf(c.y - h * 0.5, 60.0, maxf(size.y - h - 130.0, 60.0))), aim["item"], world, mine)
		_keys(Vector2(c.x, c.y + 54.0), [[Prefs.hint("use"), aim["verbs"][0]]] if aim["verbs"].size() > 0 else [], 16)
	elif not busy and aim.get("name", "") != "" and aim["kind"] != "block":
		var y := c.y + 44.0
		if aim["kind"] == "person":
			# a name is worth a plate of its own
			var nw := UI.width(aim["name"], 16, "label")
			var q := Rect2(c.x - nw * 0.5 - 16, y - 19, nw + 32, 28)
			UI.plate(self, "strip", q)
			UI.lit(self, Vector2(c.x, y), aim["name"], 16, UI.GLOW, "label", 1)
			y += 6
		else:
			UI.over(self, Vector2(c.x, y), String(aim["name"]).capitalize(), 17, UI.GLOW, "label", 1)
		if aim["sub"] != "":
			y += 20
			UI.over(self, Vector2(c.x, y), aim["sub"], 14, UI.TEXT, "text", 1)
		var verbs: PackedStringArray = aim["verbs"]
		var bits := []
		for i in mini(verbs.size(), 3):
			bits.append([Prefs.hint(["use", "other", "other"][i]) if i < 2 else "Shift " + Prefs.hint("other"), verbs[i]])
		_keys(Vector2(c.x, y + 25), bits, 16)
	if mode != "":
		UI.over(self, c + Vector2(0, -34), mode, 15, UI.AMBER, "label", 1)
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
	elif it is Dictionary and aim.get("hand", "") != "" and dig < 0.0:
		# what the thing in the hand is good for, just here
		_keys(Vector2(c.x, size.y - 150.0), [[Prefs.hint("alt"), aim["hand"]]], 14)


## Keys and what they do, in a row on a strip dark enough to read them on anything.
func _keys(c: Vector2, bits: Array, px: int) -> void:
	if bits.is_empty():
		return
	var gap := 20.0
	var w := -gap
	var wide := []
	for b in bits:
		var kw := maxf(UI.width(b[0], px - 3, "label") + 14, 24.0)
		wide.append([kw, UI.width(b[1], px)])
		w += kw + 8 + wide[-1][1] + gap
	var strip := Rect2(c.x - w * 0.5 - 9, c.y - 16, w + 18, 32)
	draw_rect(strip, Color(0.01, 0.03, 0.03, 0.70))
	UI.hair(self, Rect2(strip.position, Vector2(strip.size.x, 1)), Color(UI.EDGE, 0.9))
	UI.hair(self, Rect2(strip.position.x, strip.end.y - 1, strip.size.x, 1), Color(UI.EDGE, 0.9))
	var x := c.x - w * 0.5
	for i in bits.size():
		cap(self, Rect2(x, c.y - 12, wide[i][0], 24), bits[i][0], px - 3)
		UI.text(self, Vector2(x + wide[i][0] + 8, c.y + 6), bits[i][1], px, UI.TEXT)
		x += wide[i][0] + 8 + wide[i][1] + gap


## One key of the keyboard.
static func cap(c: CanvasItem, r: Rect2, s: String, px := 13) -> void:
	UI.plate(c, "cap", r)
	UI.emboss(c, Vector2(r.get_center().x, r.get_center().y + px * 0.36), s, px, 1, -1.0, UI.SILVER, "label")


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
			var who := String(l["name"]) + ":  "
			var v := UI.flow(who + String(l["text"]), 20, 820)
			for i in v.size():
				var y: float = low - (v.size() - 1 - i) * 26
				var x: float = size.x * 0.5 - UI.width(v[i], 20) * 0.5
				if i == 0:
					# the name in front, brighter than what is said
					UI.over(self, Vector2(x, y), who, 20, Color(UI.GLOW, a))
					UI.over(self, Vector2(x + UI.width(who, 20), y), v[0].substr(who.length()), 20, Color(Color("d8fff2"), a))
				else:
					UI.over(self, Vector2(x, y), v[i], 20, Color(Color("d8fff2"), a))
			low -= v.size() * 26 + 6
			continue
		if not Prefs.v["bubbles"] or d > 13.0 * maxf(l["loud"], 0.6) or cam.is_position_behind(at):
			continue
		var p := cam.unproject_position(at) / (get_viewport().get_visible_rect().size / size)
		if not Rect2(Vector2.ZERO, size).grow(400).has_point(p):
			continue
		var px := int(clampf(20.0 - d * 0.75, 11.0, 18.0))
		# words come one after another, as they are said
		var full: String = l["text"]
		var n := int(full.length() * clampf(l["t"] / maxf(l["secs"] * 0.7, 0.3), 0.0, 1.0))
		var v := UI.flow(full, px, 250.0)
		var w := 0.0
		for s in v:
			w = maxf(w, UI.width(s, px))
		var h := v.size() * px * 1.28
		var fade := a * clampf((13.0 - d) / 4.0 + 0.4, 0.0, 1.0)
		_bubble(Rect2(p - Vector2(w * 0.5 + 12, h + 27), Vector2(w + 24, h + 14)), p, fade)
		var used := 0
		for i in v.size():
			var part := v[i].substr(0, maxi(n - used, 0))
			used += v[i].length() + 1
			draw_string(UI.font(), p + Vector2(-w * 0.5, -h - 20 + (i + 0.78) * px * 1.28), part, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color(Color("b4ffe8"), fade))


## A sheet of dark glass with its corners cut off, and a point towards whoever is speaking.
func _bubble(r: Rect2, p: Vector2, a: float) -> void:
	var c := 6.0
	var b := r.end.y
	var pts := PackedVector2Array([
		Vector2(r.position.x + c, r.position.y), Vector2(r.end.x - c, r.position.y), Vector2(r.end.x, r.position.y + c), Vector2(r.end.x, b - c), Vector2(r.end.x - c, b),
		Vector2(p.x + 7, b), Vector2(p.x, b + 10), Vector2(p.x - 7, b), Vector2(r.position.x + c, b), Vector2(r.position.x, b - c), Vector2(r.position.x, r.position.y + c),
	])
	draw_colored_polygon(pts, Color(0.0, 0.085, 0.065, 0.86 * a))
	pts.append(pts[0])
	draw_polyline(pts, Color(0, 0.03, 0.03, 0.5 * a), 3.4, true)
	draw_polyline(pts, Color(UI.EDGE.lightened(0.15), 0.95 * a), 1.4, true)


# ------------------------------------------------------------- round the edges

## The strip along the top: which way one faces, and what lies that way.
func _bar() -> void:
	var w := 460.0
	var r := Rect2((size.x - w) * 0.5, 12, w, 30)
	UI.shadow(self, r, 8)
	UI.plate(self, "strip", r)
	UI.scan(self, r.grow(-5.0))
	var names := ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]
	for i in 48:
		var a := wrapf(i * TAU / 48.0 - compass, -PI, PI)
		if absf(a) > 1.25:
			continue
		var x := r.get_center().x + a / 1.25 * (w * 0.5 - 22)
		var f := 1.0 - pow(absf(a) / 1.25, 3.0)
		if i % 6 == 0:
			var main := i % 12 == 0
			UI.lit(self, Vector2(x, r.position.y + (21 if main else 20)), names[i / 6], 15 if main else 11, Color(UI.AMBER if i == 0 else UI.GLOW, f), "label", 1)
		else:
			var tall := 9.0 if i % 2 == 0 else 5.0
			UI.hair(self, Rect2(x - 0.6, r.position.y + 15 - tall * 0.5, 1.2, tall), Color(UI.DIM, 0.9 * f))
	for m in game.marks():
		var d: Vector3 = m["at"] - game.player.global_position
		var a := wrapf(atan2(d.x, -d.z) - compass, -PI, PI)
		if absf(a) < 1.25:
			var p := Vector2(r.get_center().x + a / 1.25 * (w * 0.5 - 22), r.end.y + 13)
			draw_rect(Rect2(p - Vector2(12, 11), Vector2(24, 23)), Color(0, 0.03, 0.03, 0.6))
			UI.hair(self, Rect2(p.x - 0.7, r.end.y - 6, 1.4, 8), m.get("tone", UI.GLOW))
			UI.icon(self, p, m["icon"], 17, m.get("tone", UI.GLOW))
	var c := Vector2(size.x * 0.5, r.position.y)
	draw_colored_polygon([c + Vector2(-7, -5), c + Vector2(7, -5), c + Vector2(0, 7)], Color("0c0d10"))
	draw_colored_polygon([c + Vector2(-5, -4), c + Vector2(5, -4), c + Vector2(0, 5)], UI.AMBER)
	if _town_t > 0.0:
		var a := clampf((5.0 - _town_t) * 1.5, 0.0, 1.0) * clampf(_town_t, 0.0, 1.0)
		var s := (_town.capitalize() if _town == "the wild" else _town).to_upper()
		var tw := UI.width(s, 34, "head")
		var open := clampf((5.0 - _town_t) * 2.2, 0.0, 1.0)
		UI.over(self, Vector2(size.x * 0.5, 116), s, 34, Color(UI.GLOW, a), "head", 1)
		for side in [-1.0, 1.0]:
			UI.hair(self, Rect2(size.x * 0.5 + side * (tw * 0.5 + 18.0) - (110.0 * open if side < 0.0 else 0.0), 103, 110.0 * open, 1.5), Color(UI.GLOW, 0.6 * a))


## How well one is hidden, while hiding.
func _side() -> void:
	if not me["crouch"]:
		return
	var c := Vector2(size.x * 0.5, size.y - 178)
	var s: float = me["seen"]
	UI.beacon(self, c, "eye", 34, Color(UI.TEXT, 0.55).lerp(UI.RED, s) if s > 0.05 else Color(UI.TEXT, 0.45), 0.4)
	UI.bar(self, Rect2(c + Vector2(-60, 21), Vector2(120, 11)), 1.0 - me["lit"], "ice")


# ------------------------------------------------------------- the small map

const MINI := 92.0  # from its middle to its edge
const MINI_WIDE := 420.0  # metres across

## A window on the chart round one's feet: north is up, as it is on the large one.
func _mini() -> void:
	var c := Vector2(size.x - MINI - 26.0, MINI + 24.0)
	var me_at: Vector3 = game.player.cam.global_position
	var at := Vector2(me_at.x, me_at.z)
	var step := MINI_WIDE / (MINI * 2.0 * UI.k)
	var got: Dictionary = world.map_got(1)
	if not got.is_empty():
		_mini_map = got["image"]
		_mini_at = got["at"]
	# a piece a good deal larger than the glass, so that it need not be drawn again at every step
	if _clock - _mini_t > 0.5 and (_mini_map == null or _mini_at.get_center().distance_to(at) > MINI_WIDE * 0.22 or _clock - _mini_t > 30.0):
		_mini_t = _clock
		var w := MINI_WIDE * 1.6
		world.map_ask(1, at.x - w * 0.5, at.y - w * 0.5, step, roundi(w / step), roundi(w / step), 15)
	if _clock - _mini_look > 1.0:
		_mini_look = _clock
		_mini_places = world.map_places().filter(func(p): return Vector2(p["at"].x, p["at"].z).distance_to(at) < 5000.0)
		_mini_life = world.map_life().filter(func(p): return p["kind"] != "herd")
		_mini_pins = world.map_pins()
	var eight := PackedVector2Array()
	for i in 8:
		eight.append(c + Vector2.from_angle((i + 0.5) * TAU / 8.0) * MINI)
	var rim := PackedVector2Array()
	for i in 8:
		rim.append(c + Vector2.from_angle((i + 0.5) * TAU / 8.0) * (MINI + 7.0))
	draw_colored_polygon(rim, Color("17181e"))
	draw_colored_polygon(eight, Color("020b0b"))
	if _mini_map != null:
		var uv := PackedVector2Array()
		for p in eight:
			uv.append((at + (p - c) / (MINI * 2.0) * MINI_WIDE - _mini_at.position) / _mini_at.size)
		draw_colored_polygon(eight, Color(1, 1, 1, 0.94), uv, _mini_map)
	var k := MINI * 2.0 / MINI_WIDE
	var inside := func(p: Vector2, far: float) -> bool: return absf(p.x - c.x) < far and absf(p.y - c.y) < far and absf(p.x - c.x) + absf(p.y - c.y) < far * 1.42
	for p in _mini_life:
		var q: Vector2 = c + (Vector2(p["at"].x, p["at"].z) - at) * k
		if inside.call(q, MINI * 0.90):
			var icon: String = {"party": "party", "cart": "cart", "with": "person", "dear": "heart", "tame": "paw", "herd": "paw", "machine": "claw", "mine": "cart"}.get(p["kind"], "party")
			UI.icon(self, q, "ringback", 14.0, Color(0, 0.05, 0.05, 0.75))
			UI.icon(self, q, icon, 10.0, p["tone"])
	for p in _mini_places:
		var q: Vector2 = c + (Vector2(p["at"].x, p["at"].z) - at) * k
		if inside.call(q, MINI * 0.86):
			var key := "%d %d %d %d %s" % [p["sort"], p["size"], p["culture"], p["ken"], p["gone"]]
			if not _mini_signs.has(key):
				_mini_signs[key] = BloomArt.seal(p["sort"], p["size"], p["culture"], p["ken"], p["gone"], roundi(20.0 * UI.k))
			draw_texture_rect(_mini_signs[key], Rect2(q - Vector2(10, 10), Vector2(20, 20)), false)
	for p in _mini_pins:
		var d := (Vector2(p["at"]) - at) * k
		var q := c + d
		if not inside.call(q, MINI * 0.88):
			q = c + d.normalized() * MINI * 0.86
		UI.icon(self, q + Vector2(0, -6), "pin", 15.0, UI.AMBER)
	# oneself
	var d := Vector2(sin(compass), -cos(compass))
	var n := Vector2(-d.y, d.x)
	draw_colored_polygon([c + d * 11, c - d * 7.5 + n * 7.5, c - d * 3, c - d * 7.5 - n * 7.5], Color("200410"))
	draw_colored_polygon([c + d * 8.5, c - d * 5.5 + n * 5.2, c - d * 2, c - d * 5.5 - n * 5.2], UI.ROSE)
	eight.append(eight[0])
	rim.append(rim[0])
	draw_polyline(rim, Color("5b5e6b"), 1.6, true)
	draw_polyline(eight, Color(UI.GLOW, 0.75), 1.4, true)
	for i in 4:
		var a := i * TAU / 4.0
		var p := c + Vector2(sin(a), -cos(a)) * (MINI * 0.924 + 3.6)
		draw_rect(Rect2(p - Vector2(2.4, 2.4), Vector2(4.8, 4.8)), UI.AMBER if i == 0 else UI.GLOW)


## What has just happened, in small windows at the upper right.
func _notes() -> void:
	var y := 26.0 + (MINI * 2.0 + 18.0 if Prefs.v["minimap"] and _quiet < 0.5 else 0.0)
	for i in range(toasts.size() - 1, -1, -1):
		var t: Dictionary = toasts[i]
		var a := clampf(t["t"] * 5.0, 0.0, 1.0) * clampf((5.0 - t["t"]) * 1.5, 0.0, 1.0)
		var v := UI.flow(t["text"], 16, 330)
		var w := 0.0
		for s in v:
			w = maxf(w, UI.width(s, 16))
		var pic: String = t["icon"] if t["icon"] != "" else "signal"
		var h := v.size() * 20.0 + 15
		var r := Rect2(size.x - w - 74 + (1.0 - a) * 40.0, y, w + 58, h)
		draw_rect(r.grow(3.0), Color(0, 0, 0, 0.42 * a))
		draw_rect(r.grow(1.6), Color(Color("7c7f8d"), a))
		draw_rect(r.grow(0.6), Color(Color("24252c"), a))
		draw_rect(r, Color(UI.ROW_LOW, 0.96 * a))
		draw_rect(Rect2(r.position, Vector2(34, r.size.y)), Color(UI.CARD, a))
		UI.icon(self, r.position + Vector2(17, h * 0.5), pic, 19, Color(UI.GLOW, a))
		for k in v.size():
			UI.text(self, r.position + Vector2(45, 21 + k * 20), v[k], 16, Color(UI.TEXT, a))
		y += (h + 10) * a


# ------------------------------------------------------------- the weapon in the hand

## What has just been taken in hand, over the belt; and of a weapon, whose work it is, and what the keys do with it.
func _named(it: Dictionary, y: float, a: float) -> void:
	var c := size.x * 0.5
	if not it.has("tone"):
		UI.over(self, Vector2(c, y), String(it["name"]).capitalize(), 20, Color(UI.GLOW, a), "label", 1)
		return
	var arm := UI.arm(it, world)
	UI.over(self, Vector2(c, y - 20.0), UI.title(it["name"]), 21, Color(it["tone"], a), "label", 1)
	# (somebody who has no idea what they are holding ought to be told that first)
	var doubt := ""
	for m: Array in arm.get("mind", []):
		if m[1] and doubt == "":
			doubt = m[0]
	UI.over(self, Vector2(c, y), doubt if doubt != "" else arm.get("about", ""), 15, Color(UI.AMBER if doubt != "" else UI.TEXT, a), "text", 1)
	if _lessons.get(it["sign"], 9) <= 2 and a > 0.9:
		var shoots: bool = it["sign"] in ["gun", "bow"]
		var hums: bool = it["sign"] == "bolt"
		var v := [[Prefs.hint("attack"), "fire" if shoots else ("touch; hold to wind it up" if hums else "strike; hold to swing from further back")], [Prefs.hint("alt"), "aim" if shoots else ("hold it out in warning" if hums else "ward off")]]
		if it["most"] > 0:
			v.append([Prefs.hint("shape"), "load; hold to look it over"])
		else:
			v.append([Prefs.hint("shape"), "hold to look it over"])
		_keys(Vector2(c, y - 62.0), v, 14)


## The keys of a sort of weapon are shown the first few times one takes one in hand, and not for ever.
func _lesson() -> void:
	var b: Array = me.get("belt", [])
	var it = b[_slot] if b.size() == 9 else null
	if it is Dictionary and it.has("sign"):
		_lessons[it["sign"]] = _lessons.get(it["sign"], 0) + 1


## Its picture, what is in it, what there is to put in it, how hot it is and how far it is wound up.
func _gun(q: Rect2, it: Dictionary) -> void:
	var a := UI.arm(it, world)
	var hue: Color = a.get("hue", UI.AMBER)
	var fed: bool = it["most"] > 0
	UI.plate(self, "strip", q)
	var p := Rect2(q.position + Vector2(9, 8), Vector2(q.size.x - (132.0 if fed else 18.0), 60))
	if p.size.x > 40.0:
		UI.arm_picture(self, p, it, world)
		var signs: Array = a.get("signs", [])
		if not signs.is_empty():
			UI.beacon(self, p.position + Vector2(9, 11), signs[-1]["glyph"], 16, signs[-1]["hue"], 0.5)
	if not fed:
		return
	var out: bool = hold.get("arm", false)
	var left: int = hold["load"] if out else it["load"]
	var most: int = maxi(it["most"], 1)
	var spare: int = hold.get("spare", -1) if out else -1
	var stuck: bool = hold.get("jammed", false)
	var low := clampf(1.0 - 4.0 * left / float(most), 0.0, 1.0)
	var col := UI.AMBER.lerp(UI.RED, 1.0 if stuck else low * (0.6 + 0.4 * sin(_clock * 8.0)))
	if hold.get("loading", false):
		col = UI.ICE.darkened(0.25 + 0.25 * sin(_clock * 9.0))
	var x := q.end.x - 56.0
	UI.lit(self, Vector2(x, q.position.y + 38), "--" if stuck else str(left), 32 if left < 100 else 26, col, "label", 2)
	UI.text(self, Vector2(x + 6, q.position.y + 24), "/ %d" % most, 13, UI.DIM, "label")
	if spare >= 0:
		UI.text(self, Vector2(x + 6, q.position.y + 39), "+%d" % spare, 14, UI.TEXT if spare > 0 else UI.RED, "label")
	var bars := []
	if hold.get("hot", false):
		bars.append([hold["heat"], UI.AMBER.lerp(UI.RED, hold["heat"])])
	if hold.get("charge", 0.0) > 0.01 or it["sign"] == "bolt":
		bars.append([hold.get("charge", 0.0), hue])
	for i in bars.size():
		var b := Rect2(q.end.x - 116, q.position.y + 48 + i * 10, 104, 6)
		UI.inset(self, b)
		UI.column(self, Rect2(b.position, Vector2(maxf(b.size.x * clampf(bars[i][0], 0.0, 1.0), 0.5), b.size.y)), 1.0, bars[i][1])


## How far off the middle a shot may land, eased; and whether what one looks at is within reach.
func _steady(dt: float) -> void:
	var cam := get_viewport().get_camera_3d()
	var to := 0.0
	if cam != null and hold.has("astray"):
		to = tan(deg_to_rad(minf(hold["astray"], 40.0))) / tan(deg_to_rad(cam.fov) * 0.5) * size.y * 0.5
	_astray = lerpf(_astray, to, 1.0 - exp(-dt * (30.0 if to > _astray else 12.0)))
	var close: bool = aim.get("kind", "") in ["person", "beast"] and aim.get("dist", 99.0) < hold.get("reach", 0.0) + 0.5
	_near = move_toward(_near, 1.0 if close else 0.0, dt * 8.0)


## A crosshair that says what the weapon is like: how far it scatters, and what it wants pointing at.
func _reticle(c: Vector2, col: Color) -> void:
	var a := 1.0 if hold.get("raised", false) else 0.72
	var ink := Color(col, 0.95 * a)
	var dark := Color(0, 0.05, 0.04, 0.72 * a)
	var line := func(p: Vector2, q: Vector2, w := 1.8) -> void:
		draw_line(p, q, dark, w + 2.2)
		draw_line(p, q, ink, w)
	var bend := func(r: float, from: float, to: float, w := 1.8) -> void:
		UI.arc(self, c, r, from, to, w + 2.2, dark)
		UI.arc(self, c, r, from, to, w, ink)
	var dot := func(r: float) -> void:
		draw_rect(Rect2(c - Vector2(r, r) - Vector2.ONE, Vector2(r, r) * 2.0 + Vector2(2, 2)), dark)
		draw_rect(Rect2(c - Vector2(r, r), Vector2(r, r) * 2.0), ink)
	var s := clampf(_astray, 5.0, 220.0)
	match hold["cross"]:
		"ring":
			# all of it goes somewhere in here
			s = maxf(s, 11.0)
			for i in 4:
				bend.call(s, i * PI * 0.5 + 0.22, (i + 1) * PI * 0.5 - 0.22)
			dot.call(1.0)
		"dot":
			dot.call(1.5)
			for d in [Vector2.LEFT, Vector2.RIGHT, Vector2.DOWN]:
				line.call(c + d * (s + 6.0), c + d * (s + 12.0), 1.2)
		"prod":
			# two jaws, which close on what is near enough to be touched
			var w := 19.0 - 7.0 * _near
			for d in [-1.0, 1.0]:
				draw_polyline(PackedVector2Array([c + Vector2(d * (w - 6.0), -11), c + Vector2(d * w, -11), c + Vector2(d * w, 11), c + Vector2(d * (w - 6.0), 11)]), dark, 4.0)
				draw_polyline(PackedVector2Array([c + Vector2(d * (w - 6.0), -11), c + Vector2(d * w, -11), c + Vector2(d * w, 11), c + Vector2(d * (w - 6.0), 11)]), ink, 1.8)
			dot.call(1.0)
		"cone":
			s = maxf(s, 17.0)
			bend.call(s, -0.75, 0.75)
			bend.call(s, PI - 0.75, PI + 0.75)
			dot.call(1.0)
		"lob":
			for d in [Vector2.LEFT, Vector2.RIGHT]:
				line.call(c + d * s, c + d * (s + 9.0))
			# what it throws comes down again: marks for further and further off
			for i in 3:
				line.call(c + Vector2(-7.0 + i * 1.8, 12.0 + i * 11.0), c + Vector2(7.0 - i * 1.8, 12.0 + i * 11.0), 1.4)
			dot.call(1.0)
		_:
			for d in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
				line.call(c + d * s, c + d * (s + 8.0))
			dot.call(1.0)


## Round the middle of the view, through a sight as well: heat climbs on the left, a charge on the right, and a sign
## says when it has stuck.
func _works() -> void:
	if not hold.get("arm", false):
		return
	var c := size * 0.5
	var heat: float = hold.get("heat", 0.0) if hold.get("hot", false) else 0.0
	var charge: float = hold.get("charge", 0.0)
	var r := 38.0
	for g: Array in [[heat, PI * 0.75, PI * 0.5, UI.AMBER.lerp(UI.RED, heat)], [charge, PI * 0.25, -PI * 0.5, hold.get("hue", UI.ICE)]]:
		if g[0] > 0.02:
			UI.arc(self, c, r, g[1], g[1] + g[2], 6.0, Color(0, 0.05, 0.04, 0.45))
			UI.arc(self, c, r, g[1], g[1] + g[2] * minf(g[0], 1.0), 3.0, g[3])
			if g[0] > 0.98:
				# all there is
				UI.arc(self, c, r, g[1], g[1] + g[2], 7.0, Color(g[3], 0.25 + 0.2 * sin(_clock * 20.0)))
	if hold.get("jammed", false):
		UI.beacon(self, c + Vector2(0, -56), "warn", 22, UI.RED, 0.5 + 0.4 * sin(_clock * 9.0))
		_keys(c + Vector2(0, -88), [[Prefs.hint("shape"), "clear it"]], 14)
	elif hold.get("most", 0) > 0 and hold["load"] == 0 and not hold.get("loading", false):
		# empty: whether there is anything to be done about it
		_keys(c + Vector2(0, 92), [[Prefs.hint("shape"), "load"]] if hold.get("spare", 0) > 0 else [], 14)
