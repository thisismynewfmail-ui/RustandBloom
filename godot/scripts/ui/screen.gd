class_name Screen
extends Control
## A sheet of enamel with things to press on it. Screens paint themselves every frame
## and say, while painting, what can be pressed.

var _skins := []
var game: Node
var world: BloomWorld
var age := 0.0
var mouse := Vector2.ZERO
var over := ""
var held := {}  # box, i, n, item: what the cursor carries
var frees := true  # does it want the mouse
var stops := false  # does the world stand still for it
var keeps_hud := false
var keeps_dials := false  # the two round ones in the corners stay where they are

var _hot := []
var _warm := {}
var _down := ""
var _down_at := Vector2.ZERO
var _tip := ""
var _card = null
var _fields := {}
var _used := {}
var _rolls := {}
var _boxes := {}
var _fresh := 0.0


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_STOP
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS


## Override: draw everything.
func paint() -> void:
	pass


## Override: called once when opened, with whatever opened it.
func begin(_o: Dictionary) -> void:
	pass


## Override: called when closed for good.
func finish() -> void:
	pass


## Override to react to keys. Return true to swallow the event.
func key(_e: InputEventKey) -> bool:
	return false


func close() -> void:
	game.shut(self)


func _process(dt: float) -> void:
	age += dt
	_fresh -= dt
	for k in _warm.keys():
		var t := 1.0 if k == over else 0.0
		_warm[k] = move_toward(_warm[k], t, dt * 9.0)
		if _warm[k] <= 0.0 and t == 0.0:
			_warm.erase(k)
	queue_redraw()


func _draw() -> void:
	_hot.clear()
	_used.clear()
	_tip = ""
	_card = null
	mouse = get_local_mouse_position()
	paint()
	for k in _fields.keys():
		if not _used.has(k):
			_fields[k].queue_free()
			_fields.erase(k)
	# whatever is topmost under the mouse
	over = ""
	for i in range(_hot.size() - 1, -1, -1):
		if _hot[i][0].has_point(mouse):
			over = _hot[i][1]
			if _hot[i][4] != "":
				_tip = _hot[i][4]
			break
	if over != "" and not _warm.has(over):
		_warm[over] = 0.0
	if not held.is_empty():
		var r := Rect2(mouse - Vector2(27, 27), Vector2(54, 54))
		var s: Dictionary = held["item"].duplicate()
		s["n"] = held["n"]
		UI.stack(self, r, s, world)
	elif _card != null:
		UI.card(self, mouse, _card[0], _card[1])
	elif _tip != "":
		var w := UI.font().get_string_size(_tip, HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		var r := Rect2(mouse + Vector2(16, 18), Vector2(w + 22, 28))
		r.position = r.position.min(size - r.size - Vector2(8, 8))
		draw_style_box(UI.box(UI.NIGHT, UI.BRASS, 1, 9, 5), r)
		UI.text(self, r.position + Vector2(11, 19), _tip, 15)


## 0 cold .. 1 the mouse is on it.
func warm(id: String) -> float:
	var t: float = _warm.get(id, 0.0)
	return t * t * (3.0 - 2.0 * t)


func hot(id: String, r: Rect2, fn: Callable, tip := "", alt := Callable()) -> void:
	_hot.append([r, id, fn, alt, tip])


func button(id: String, r: Rect2, label: String, fn: Callable, o := {}) -> void:
	var off: bool = o.get("off", false)
	var on: bool = o.get("on", false)
	var w := snappedf(warm(id), 0.25) if not off else 0.0
	var tone: Color = UI.LEAF.darkened(0.25) if on else o.get("tone", UI.ENAMEL)
	if off:
		tone = Color("5c5b78")
	var q := r
	if _down == id:
		q.position.y += 1.5
	var k: int = o.get("radius", mini(int(r.size.y * 0.42), 14))
	draw_style_box(UI.box(UI.INK, UI.INK, 0, k + 3, 4), r.grow(3))
	draw_style_box(UI.box(tone.lerp(UI.PALE, w * 0.6), UI.BRASS if on or w > 0.0 else UI.RUST, 2, k), q)
	draw_style_box(UI.box(Color(1, 1, 1, 0.12 + 0.05 * w), Color.TRANSPARENT, 0, maxi(k - 4, 2)), Rect2(q.position + Vector2(5, 4), Vector2(q.size.x - 10, q.size.y * 0.36)))
	var fs: int = o.get("size", clampi(int(r.size.y * 0.44), 13, 26))
	var col := Color("b8b6c8") if off else UI.PAPER
	var icon: String = o.get("icon", "")
	var x := 12.0
	if icon != "":
		var px := minf(r.size.y * 0.72, 40.0)
		UI.icon(self, q.position + Vector2(8 + px * 0.5, r.size.y * 0.5) if label != "" else q.get_center(), icon, px, Color(1, 1, 1, 0.5 if off else 1.0))
		x = px + 14.0
	if label != "":
		var f := UI.font("round")
		var tw := f.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		while tw > r.size.x - x - 8.0 and fs > 11:
			fs -= 1
			tw = f.get_string_size(label, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		var px: float = x if o.get("left", icon != "") else (r.size.x - tw) * 0.5
		UI.text(self, q.position + Vector2(px, r.size.y * 0.5 + fs * 0.36), label, fs, col, "round")
	if not off:
		hot(id, r, fn, o.get("tip", ""), o.get("alt", Callable()))
	elif o.get("tip", "") != "":
		hot(id, r, Callable(), o["tip"])


func knob(id: String, p: Vector2, r: float, icon: String, fn: Callable, on := false, tip := "", tone := UI.ENAMEL) -> void:
	var w := warm(id)
	UI.button(self, p + Vector2(0, 1.5 if _down == id else 0.0), r * (1.0 + 0.06 * w), icon, on, w > 0.5, tone)
	hot(id, Rect2(p - Vector2(r, r), Vector2(r, r) * 2.0), fn, tip)


func slider(id: String, r: Rect2, v: float, lo: float, hi: float, fn: Callable, label := "", step := 0.0) -> void:
	var t := clampf((v - lo) / (hi - lo), 0.0, 1.0)
	var bar := Rect2(r.position + Vector2(0, r.size.y * 0.5 - 6), Vector2(r.size.x, 12))
	UI.tube(self, bar, t, UI.SKY)
	var p := Vector2(bar.position.x + bar.size.x * t, bar.get_center().y)
	draw_circle(p, 11.5, UI.INK, true, -1, true)
	draw_circle(p, 9.5, UI.BRASS.lerp(Color.WHITE, 0.4 * warm(id)), true, -1, true)
	draw_circle(p - Vector2(2, 3), 3.0, Color(1, 1, 1, 0.6), true, -1, true)
	if label != "":
		UI.text(self, r.position + Vector2(r.size.x + 14, r.size.y * 0.5 + 6), label, 16)
	hot(id, r.grow_individual(10, 4, 10, 4), Callable())
	if _down == id:
		var x := lo + (hi - lo) * clampf((mouse.x - bar.position.x) / bar.size.x, 0.0, 1.0)
		if step > 0.0:
			x = snappedf(x, step)
		if absf(x - v) > (hi - lo) * 0.0005:
			fn.call(x)


func toggle(id: String, r: Rect2, label: String, on: bool, fn: Callable, tip := "") -> void:
	var w := 46.0
	var bar := Rect2(r.position + Vector2(0, r.size.y * 0.5 - 12), Vector2(w, 24))
	draw_style_box(UI.box(UI.INK, UI.INK, 0, 14, 3), bar.grow(2))
	draw_style_box(UI.box(UI.LEAF.darkened(0.2) if on else UI.NIGHT, UI.RUST, 2, 12), bar)
	var p := bar.position + Vector2(w - 12 if on else 12.0, 12)
	draw_circle(p, 10.0, UI.INK, true, -1, true)
	draw_circle(p, 8.4, UI.PAPER.lerp(Color.WHITE, warm(id)), true, -1, true)
	UI.text(self, r.position + Vector2(w + 12, r.size.y * 0.5 + 6), label, 16)
	hot(id, r, fn.bind(not on), tip)


## Put the cursor in a field.
func write_in(id: String) -> void:
	if _fields.has(id):
		_fields[id].grab_focus()


## Is anybody typing?
func typing() -> bool:
	for k in _fields:
		if _fields[k].has_focus():
			return true
	return false


## Somewhere to type. `fn` gets the text whenever it changes; `enter` when it is meant.
## `look`: another `font`, `size` or `bare`, when whoever asks draws the frame themselves.
func field(id: String, r: Rect2, text: String, fn: Callable, hint := "", secret := false, enter := Callable(), look := {}) -> void:
	if not look.get("bare", false):
		UI.well(self, r, 8)
	_used[id] = true
	var e: LineEdit
	if _fields.has(id):
		e = _fields[id]
	else:
		e = LineEdit.new()
		e.text = text
		e.placeholder_text = hint
		e.secret = secret
		for k in ["normal", "focus", "read_only"]:
			e.add_theme_stylebox_override(k, StyleBoxEmpty.new())
		e.add_theme_font_override("font", look.get("font", UI.font()))
		e.add_theme_font_size_override("font_size", look.get("size", 17))
		e.add_theme_color_override("font_color", look.get("tone", UI.PAPER))
		e.add_theme_color_override("caret_color", UI.BRASS)
		e.add_theme_color_override("font_placeholder_color", look.get("faint", Color(UI.PALE, 0.45)))
		e.text_changed.connect(fn)
		if enter.is_valid():
			e.keep_editing_on_text_submit = true
			e.text_submitted.connect(func(_t): enter.call())
		add_child(e)
		_fields[id] = e
	if e.placeholder_text != hint:
		e.placeholder_text = hint
	if e.text != text and (not e.has_focus() or text == ""):
		e.text = text
	e.position = r.position + Vector2(9, 0)
	e.size = r.size - Vector2(18, 0)


## A scrolling list of whole rows. `row` gets the index and its place.
func rows(id: String, r: Rect2, n: int, h: float, row: Callable) -> void:
	var fit := maxi(int(r.size.y / h), 1)
	var top: int = clampi(_rolls.get(id, 0), 0, maxi(n - fit, 0))
	_rolls[id] = top
	_hot.append([r, "roll:" + id, Callable(), Callable(), ""])
	for i in range(top, mini(top + fit, n)):
		row.call(i, Rect2(r.position + Vector2(0, (i - top) * h), Vector2(r.size.x - (14 if n > fit else 0), h)))
	if n > fit:
		var t := Rect2(r.end.x - 8, r.position.y, 7, r.size.y)
		draw_style_box(UI.box(UI.NIGHT, UI.INK, 1, 3), t)
		var k := r.size.y * fit / n
		draw_style_box(UI.box(UI.BRASS, UI.INK, 1, 3), Rect2(t.position.x, t.position.y + (r.size.y - k) * top / (n - fit), 7, k))


func roll_to(id: String, i: int) -> void:
	_rolls[id] = i


# ------------------------------------------------------------- things in boxes

func things(b: Variant) -> Array:
	var k := str(b)
	if _fresh <= 0.0:
		_boxes.clear()
		_fresh = 0.15
	if not _boxes.has(k):
		_boxes[k] = world.slots(b)
	return _boxes[k]


func stale() -> void:
	_fresh = 0.0


## A grid of slots one can take from and put into. `send` is where shift-click goes.
func grid(b: Variant, at: Vector2, first: int, count: int, cols: int, px: float, send: Variant = null, mark := -1) -> void:
	var v := things(b)
	for i in count:
		var j := first + i
		if j >= v.size():
			break
		var r := Rect2(at + Vector2(i % cols, i / cols) * (px + 5), Vector2(px, px))
		var id := "%s/%d" % [b, j]
		UI.slot(self, r, j == mark, warm(id) > 0.3)
		var s = v[j]
		var mine: bool = not held.is_empty() and str(held["box"]) == str(b) and held["i"] == j
		UI.stack(self, r, s, world, mine and held["n"] >= held["item"]["n"])
		hot(id, r, _grab.bind(b, j, send, false), "", _grab.bind(b, j, send, true))
		if over == id and s is Dictionary and held.is_empty():
			_card = [s, ""]


func _grab(b: Variant, i: int, send: Variant, half: bool) -> void:
	var v := things(b)
	var s = v[i] if i < v.size() else null
	if held.is_empty():
		if not s is Dictionary:
			return
		if Input.is_key_pressed(KEY_SHIFT) and send != null:
			world.send_item(b, i, send)
			game.sound("pop", 0.5)
			stale()
			return
		held = {"box": b, "i": i, "n": ceili(s["n"] * 0.5) if half else s["n"], "item": s, "new": true}
		game.sound("tick", 0.4)
		return
	var n: int = 1 if half else held["n"]
	if world.move_item(held["box"], held["i"], b, i, n):
		game.sound("tick", 0.5)
		held["n"] -= n
		if held["n"] <= 0:
			held = {}
	else:
		held = {}
	stale()


func _gui_input(e: InputEvent) -> void:
	if e is InputEventMouseButton:
		mouse = e.position
		var hit = null
		for i in range(_hot.size() - 1, -1, -1):
			if _hot[i][0].has_point(mouse):
				hit = _hot[i]
				break
		if e.button_index == MOUSE_BUTTON_WHEEL_UP or e.button_index == MOUSE_BUTTON_WHEEL_DOWN:
			if e.pressed:
				var d := -1 if e.button_index == MOUSE_BUTTON_WHEEL_UP else 1
				for h in _hot:
					if String(h[1]).begins_with("roll:") and h[0].has_point(mouse):
						var k := String(h[1]).substr(5)
						_rolls[k] = _rolls.get(k, 0) + d * 2
				wheel(d)
			return
		if e.pressed:
			_down = hit[1] if hit else ""
			_down_at = mouse
			if hit == null:
				miss(e.button_index)
				return
			var alt: Callable = hit[3]
			if e.button_index == MOUSE_BUTTON_RIGHT and alt.is_valid():
				alt.call()
			elif e.button_index == MOUSE_BUTTON_LEFT and String(hit[1]).contains("/") and hit[2].is_valid():
				hit[2].call()
		else:
			var was := _down
			_down = ""
			if hit and hit[1] == was and e.button_index == MOUSE_BUTTON_LEFT and hit[2].is_valid() and not String(hit[1]).contains("/"):
				game.sound("click", 0.5)
				hit[2].call()
			elif not held.is_empty() and mouse.distance_to(_down_at) > 24.0 and hit and hit[2].is_valid() and String(hit[1]).contains("/"):
				# dragged across rather than clicked twice
				hit[2].call()
		accept_event()


## Clicked on nothing. Whatever the cursor carries is thrown out.
func miss(button: int) -> void:
	if not held.is_empty():
		if str(held["box"]) == "me" and world.has_method("throw_from"):
			world.throw_from(held["i"], held["n"] if button == MOUSE_BUTTON_LEFT else 1)
			game.sound("swish", 0.4)
			stale()
		held = {}


func wheel(_d: int) -> void:
	pass


# ------------------------------------------------------------- common furniture

## A framed sheet that swings in. Returns the space inside.
func sheet(r: Rect2, title: String, icon := "", tone := UI.ENAMEL) -> Rect2:
	var t := 1.0 - pow(1.0 - clampf(age / 0.22, 0.0, 1.0), 3.0)
	r.position.y += (1.0 - t) * 26.0
	modulate.a = clampf(age / 0.14, 0.0, 1.0)
	UI.panel(self, r, 20, tone)
	var bar := Rect2(r.position + Vector2(18, -18), Vector2(UI.font("title").get_string_size(title, HORIZONTAL_ALIGNMENT_LEFT, -1, 30).x + (92 if icon != "" else 44), 40))
	UI.pill(self, bar, UI.DEEP)
	if icon != "":
		UI.icon(self, bar.position + Vector2(30, 20), icon, 30)
	UI.text(self, bar.position + Vector2(56 if icon != "" else 20, 30), title, 30, UI.PAPER, "title")
	UI.sprig(self, r.position + Vector2(r.size.x - 74, 2), 1.0, 0.8)
	hot("sheet", r, Callable())
	knob("close", r.position + Vector2(r.size.x - 10, 10), 15, "cross", close, false, "Close", UI.RUST)
	return Rect2(r.position + Vector2(22, 34), r.size - Vector2(44, 54))


## Meters in two columns, as people like to read them.
func meters(at: Vector2, v: Array, w: float, cols := 2) -> float:
	var per := ceili(v.size() / float(cols))
	for i in v.size():
		var p := at + Vector2((i / per) * (w + 20.0), (i % per) * 30.0)
		UI.text(self, p + Vector2(0, 12), String(v[i]["name"]).capitalize(), 14, UI.PAPER, "bold")
		var x: float = v[i]["v"] * clampf((age - 0.1 - i * 0.02) / 0.35, 0.0, 1.0)
		UI.tube(self, Rect2(p + Vector2(w * 0.42, 1), Vector2(w * 0.58, 14)), x, v[i].get("tone", UI.mood(v[i]["v"])))
	return per * 30.0


func para(at: Vector2, s: String, width: float, px := 16, col := UI.PAPER, most := 99) -> float:
	var v := UI.wrap(s, px, width)
	for i in mini(v.size(), most):
		UI.text(self, at + Vector2(0, (i + 1) * px * 1.38), v[i], px, col)
	return mini(v.size(), most) * px * 1.38


## Cut into lines no wider than there is room for, in any typeface.
static func fold(s: String, f: Font, px: int, wide: float) -> PackedStringArray:
	var out := PackedStringArray()
	var line := ""
	for w in s.split(" "):
		var t := w if line == "" else line + " " + w
		if f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x > wide and line != "":
			out.append(line)
			line = w
		else:
			line = t
	out.append(line)
	return out


func dim(a := 0.55) -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.05, 0.03, 0.08, a * clampf(age / 0.2, 0.0, 1.0)))


## A shelf of player skins to put on somebody. Returns the height it took.
func skins(id: String, r: Rect2, who: int, done: Callable) -> float:
	var v: Array = _skins
	if v.is_empty():
		_skins = Skins.all()
		v = _skins
	var on: String = world.skin_of(who)
	var n := int(r.size.x / 46.0)
	for i in v.size():
		var b := Rect2(r.position + Vector2((i % n) * 46.0, (i / n) * 78.0), Vector2(42, 74))
		var k := "%s/%d" % [id, i]
		var worn: bool = on == v[i]["name"]
		UI.slot(self, b, worn, warm(k) > 0.3)
		var t := Skins.thumb(v[i]["path"])
		if t:
			draw_texture_rect(t, Rect2(b.position + Vector2(5, 5), Vector2(32, 64)), false)
		hot(k, b, func():
			if worn:
				world.drop_skin(who)
			else:
				var e := Skins.wear(world, who, v[i])
				if e != "":
					game.hud.toast(e)
			game.sound("leaves", 0.5)
			done.call(), "%s%s" % [String(v[i]["name"]).capitalize(), ": take it off" if worn else ""])
	var h := ceilf(v.size() / float(n)) * 78.0
	button(id + "/dir", Rect2(r.position.x, r.position.y + h + 2, r.size.x - 44, 30), "Add your own", Skins.open_folder, {"size": 14, "tip": "Any 64 by 64 skin put in this folder can be worn, slim or classic"})
	button(id + "/re", Rect2(r.end.x - 38, r.position.y + h + 2, 38, 30), "", func(): _skins = Skins.all(), {"icon": "swap", "tip": "Look again"})
	return h + 38.0
