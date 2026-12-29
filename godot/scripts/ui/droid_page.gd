class_name DroidPage
extends Screen
## What the pages about androids have in common: one of them behind glass, alive, and kept in the middle of it whether that is
## three metres of loader or only a head; a way through all that can be pressed for whoever uses the keys and not the mouse; a
## key that has to be pressed twice before something is done that cannot be undone; and one way of saying why not.

const LINE := Color("002e24")
const LINE_LOW := Color("00231b")
const LINE_DEAD := Color("001711")
const NAME := Color("2fe0ae")
const INK := Color("b4ffe8")
const SUB := Color("8fcdb8")
const PALE := Color("4b8674")
const LACK := Color("e8687e")
## The kinds, by the library's word for them, and their pictures.
const KINDS := {"basic": "droid", "fembot": "droid", "nandroid": "droid", "labor": "toolbox", "misc": "cog"}
const SURE := 3.0  # seconds in which a second press is still an answer to the first
const FOV := 32.0

var face: Mirror
var turn := 0.0
var _lamp := OmniLight3D.new()  # it falls on whoever that is and on nobody else, for it is dark in some of the places they stand in
var _room := AABB()  # how much of the world they take up, as of late
var _sitting := 0  # who is behind the glass
var _tall := 1.65
var _there := false  # near enough to be seen at all?
var _mid := Vector3.INF
var _word := ""  # why the last thing one tried was not done
var _word_t := 0.0
var _sure := ""  # what has been pressed once
var _sure_t := 0.0
var _by_keys := false  # is the pointer where the keys have taken it?


## Somebody behind the glass, so many units large.
func _glass_for(px: Vector2) -> void:
	face = Mirror.new(Vector2i(px * 2.0), false)
	# (three metres of somebody stand a good way back)
	face.cam.far = 18.0
	add_child(face)
	_lamp.light_cull_mask = 8
	_lamp.omni_range = 12.0
	_lamp.omni_attenuation = 0.5
	_lamp.light_color = Color(1.0, 0.97, 0.92)
	face.add_child(_lamp)


func _sit(i: int, tall: float) -> void:
	_tall = clampf(tall, 0.1, 4.0)
	if i == _sitting:
		return
	_sitting = i
	_room = AABB()
	_mid = Vector3.INF
	_there = false
	world.sitter(i)


## Everything that has to be put back. (Whoever overrides `finish` calls this.)
func finish() -> void:
	held = {}
	if _sitting != 0:
		world.sitter(0)
		_sitting = 0


func _process(dt: float) -> void:
	super(dt)
	_word_t -= dt
	_sure_t -= dt
	if _sure_t <= 0.0:
		_sure = ""
	if face:
		_watch(dt)


## Keep them in the middle of the glass, and as large as it is: whatever there is of them, from the treads or the soles to whatever stands up
## on top. (`droid_room` is how much of the world that is just now. It follows at leisure, so that nobody grows and shrinks who only lifts an arm.)
func _watch(dt: float) -> void:
	_there = false
	if _sitting == 0:
		return
	var h: Vector3 = world.face_of(_sitting)
	var b: AABB = world.droid_room(_sitting, _tall)
	if h == Vector3.ZERO:
		return
	_there = true
	# (of whoever is hardly more than a face there may be nothing to measure)
	b = b.expand(h + Vector3(0, 0.12, 0)) if b.has_volume() else AABB(h, Vector3.ZERO).grow(0.32)
	if not _room.has_volume() or _room.get_center().distance_to(b.get_center()) > 2.0:
		_room = b
	else:
		var k := 1.0 - exp(-dt * 5.0)
		_room = AABB(_room.position.lerp(b.position, k), _room.size.lerp(b.size, k))
	var mid := _room.get_center()
	# whichever of the two is the tighter: how high they are, or how broad, seen from anywhere round about
	var px := Vector2(face.size)
	var half := tan(deg_to_rad(FOV * 0.5))
	# (corner to corner; but a head is round, and so are those that go about under the furniture)
	var broad := Vector2(_room.size.x, _room.size.z).length() * (0.37 if _tall < 0.5 else 0.5)
	var far := maxf(_room.size.y * 0.5 / half, broad / (half * px.x / px.y)) * 1.08 + broad * 0.6
	_mid = mid if not _mid.is_finite() or _mid.distance_to(mid) > 2.0 else _mid.lerp(mid, 1.0 - exp(-dt * 8.0))
	face.face(_mid, world.yaw_of(_sitting), maxf(far, 0.9), 0.0, 0.34 + turn, FOV, dt)
	var c := face.cam.global_transform
	_lamp.global_position = c.origin + c.basis.x * -0.7 * far * 0.4 + c.basis.y * far * 0.35
	# (the less light there is out there, the more it takes)
	_lamp.light_energy = lerpf(2.4, 0.55, clampf(float(game.hud.me.get("lit", 1.0)) * 1.4, 0.0, 1.0))


## Where a point of the world is on that glass, which lies at `f`.
func _on_glass(f: Rect2, at: Vector3) -> Vector2:
	return f.position + face.cam.unproject_position(at) * f.size / Vector2(face.size)


## The figure on the blue of a screen; and if nobody can see it, why, in a word or two (or nothing, for whoever has something
## else to show). It is turned by dragging it.
func _behind_glass(f: Rect2, why: String) -> void:
	UI.ramp(self, f, Color("3f719c"), Color("234766"))
	if _there:
		draw_texture_rect(face.get_texture(), f, false)
	elif why != "":
		UI.emblem(self, f.get_center() - Vector2(0, 24), "droid", 84.0, 0.35)
		var v := UI.flow(why, 14, f.size.x - 24.0)
		for i in v.size():
			UI.text(self, f.get_center() + Vector2(0, 50 + i * 19), v[i], 14, Color("a9cbe6"), "text", 1)
	var y := f.position.y + 1.0
	while y < f.end.y:
		UI.hair(self, Rect2(f.position.x, y, f.size.x, 1.0), Color(0.0, 0.05, 0.12, 0.17))
		y += 3.0
	UI.frame(self, f, Color(0.02, 0.07, 0.10, 0.9), 1.0)
	_why_not(f)
	hot("spin", f, Callable(), "Drag to turn" if _there else "")
	if _down == "spin":
		turn += (mouse.x - _down_at.x) * 0.01
		_down_at = mouse


# ------------------------------------------------------------- lines and gauges

func _line(b: Rect2, on := true, hover := false) -> Rect2:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 4)))
	draw_rect(b, (Color("005c46") if hover else LINE) if on else (Color("00281f") if hover else LINE_DEAD))
	return b


## The black square at the left of a line, for a picture. Returns it.
func _cell(b: Rect2, bright := true) -> Rect2:
	var s := b.size.y - 9.4
	var q := UI.snap(Rect2(b.position + Vector2(4.7, 4.7), Vector2(s, s)))
	draw_rect(q, UI.BLACK)
	UI.frame(self, q, Color("0a4a3a") if bright else Color("05281f"), 1.0)
	return q


## A gauge with its picture, its name, how much of it there is, and what that means.
func _meter(b: Rect2, i: int, sign_name: String, name: String, v: float, kind: String, words: String) -> void:
	b = UI.snap(Rect2(b.position, b.size - Vector2(0, 2)))
	var m := b.get_center().y
	draw_rect(b, LINE if i % 2 == 0 else LINE_LOW)
	UI.sign_at(self, Vector2(b.position.x + 17, m), sign_name, 18.0)
	UI.text(self, Vector2(b.position.x + 34, m + 5), name, 14, NAME, "label", 0, 92.0)
	var x := clampf(v, 0.0, 1.0) * clampf((age - 0.05 - i * 0.02) / 0.35, 0.0, 1.0)
	var w := b.size.x * 0.27
	UI.bar(self, Rect2(b.position.x + 128, m - 7, w, 14), x, kind)
	UI.text(self, Vector2(b.position.x + 128 + w + 10, m + 5), words, 14, SUB, "text", 0, b.size.x - 146.0 - w)


## Six small squares for the six places, as good as each is; a dark one where there is nothing.
func _six(p: Vector2, grades: Array, px := 13.0) -> void:
	for i in 6:
		var g: int = grades[i]
		var b := UI.snap(Rect2(p + Vector2(i * (px + 3.0), 0), Vector2(px, px)))
		draw_rect(b, UI.WINE if g < 0 else UI.BLACK)
		if g < 0:
			UI.frame(self, b, Color(UI.RED, 0.7), 1.0)
		else:
			var tone: Color = _hue(g)
			UI.frame(self, b, tone, 1.0)
			UI.text(self, Vector2(b.get_center().x, b.end.y - 2.6), DroidCard.LETTER[g], int(px) - 3, tone, "head", 1)


## The colour a grade is shown in, broken first. (`droid::GRADE_HUE`)
static func _hue(g: int) -> Color:
	return [Color("8a7a78"), Color("b4452e"), Color("d08030"), Color("d8c04a"), Color("8ec06a"), Color("6ad0c8")][clampi(g, 0, 5)]


## The shelf of sprays: every colour there is, and before them the one it came in, which has a stroke through it.
func _swatches(r: Rect2, all: Array, at: int, fn: Callable) -> void:
	var n := all.size() + 1
	var cols := 9
	var w := (r.size.x - UI.GAP * 2.0 * cols) / cols
	var h := minf((r.size.y - 4.0) / ceilf(n / float(cols)) - 5.0, 30.0)
	for i in n:
		var b := UI.snap(Rect2(r.position + Vector2(2.0 + (i % cols) * (w + UI.GAP * 2.0), 2.0 + (i / cols) * (h + 5.0)), Vector2(w, h)))
		var k := "coat%d" % i
		var tone: Color = all[i - 1]["hue"] if i > 0 else Color("0a1a16")
		draw_rect(b.grow(1.0), Color("04110d"))
		UI.ramp(self, b, tone.lightened(0.12), tone.darkened(0.12))
		if i == 0:
			draw_line(b.position + Vector2(5, b.size.y - 5), Vector2(b.end.x - 5, b.position.y + 5), UI.DIM, 2.0, true)
		if i == at:
			UI.frame(self, b.grow(2.0), UI.GLOW, 2.0)
		elif warm(k) > 0.3:
			UI.frame(self, b.grow(1.0), UI.ICE, 1.0)
		hot(k, b, fn.bind(i), sentence(all[i - 1]["name"]) if i > 0 else "As it came")


## What one has to spend, in the jar it is kept in.
func _purse(c: Rect2, coins: float) -> void:
	UI.plate(self, "cell", c)
	UI.emblem(self, c.position + Vector2(22, 18), "jar%d" % (0 if coins < 1.0 else (1 if coins < 40.0 else (2 if coins < 250.0 else 3))), 26.0)
	UI.lit(self, Vector2(c.end.x - 12, c.position.y + 24.5), _coins(coins), 18, UI.AMBER, "label", 2, 122)


## One window of a house for another of the same.
func _swap(what: String, lot: Vector2i) -> void:
	var g := game
	close()
	g.open(what, {"lot": lot})


static func _coins(v: float) -> String:
	return "¤%.2f" % v if absf(v) < 100.0 else "¤%.0f" % v


static func long(hours: float) -> String:
	return "%d hours" % roundi(hours) if hours < 60.0 else "%d days" % roundi(hours / 24.0)


static func _hours(v: float) -> String:
	return "a few minutes" if v < 0.4 else ("an hour" if v < 1.4 else ("%d hours" % roundi(v)))


# ------------------------------------------------------------- done, and not done

## Why not, across the foot of the glass, where one is looking anyway; or the noise of its having been done. True if it was.
func _heard(word: String, noise: String) -> bool:
	_word = word
	_word_t = 2.5 + word.length() * 0.05
	game.sound(noise if word == "" else "click", 0.6)
	return word == ""


## What has just been said about that, as long as it takes to read it.
func _why_not(f: Rect2) -> void:
	if _word == "" or _word_t <= 0.0:
		return
	var v := UI.flow(_word, 14, f.size.x - 34.0)
	var a := clampf(_word_t / 0.4, 0.0, 1.0)
	var b := UI.snap(Rect2(f.position.x + 1.0, f.end.y - v.size() * 18.0 - 15.0, f.size.x - 2.0, v.size() * 18.0 + 14.0))
	draw_rect(b, Color(0.06, 0.04, 0.0, 0.88 * a))
	UI.hair(self, Rect2(b.position, Vector2(b.size.x, 2)), Color(UI.AMBER, a))
	UI.emblem(self, Vector2(b.position.x + 13, b.position.y + 16), "warn", 14.0, a)
	for i in v.size():
		UI.text(self, Vector2(b.position.x + 26, b.position.y + 20 + i * 18.0), v[i], 14, Color(UI.AMBER, a))


## A key for something that cannot be undone: the first press only asks. `sure` is what stands on it then.
func _twice_over(id: String, r: Rect2, label: String, sure: String, fn: Callable, o := {}) -> void:
	var asked := _sure == id
	var q := o.duplicate()
	if asked:
		q["tone"] = "red"
		q["on"] = false
	button(id, r, sure if asked else label, func():
		if _sure == id:
			_sure = ""
			fn.call()
		else:
			_sure = id
			_sure_t = SURE, q)
	if asked:
		UI.hair(self, Rect2(r.position.x + 6.0, r.end.y - 5.0, (r.size.x - 12.0) * clampf(_sure_t / SURE, 0.0, 1.0), 2.0), UI.RED)


# ------------------------------------------------------------- the keys instead of the mouse

## Arrows take the pointer from one thing that can be pressed to the next in that direction; Enter presses it, or does with a
## place for a thing whatever a double click does; the space bar takes a thing up, and puts it down. (The pointer is only said to
## be there: whoever moves the mouse has it back.)
func key(e: InputEventKey) -> bool:
	if typing():
		return false
	var ways := {KEY_LEFT: Vector2.LEFT, KEY_RIGHT: Vector2.RIGHT, KEY_UP: Vector2.UP, KEY_DOWN: Vector2.DOWN}
	if ways.has(e.keycode):
		_steer(ways[e.keycode])
		return true
	if not _by_keys or not e.keycode in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE]:
		return false
	for i in range(_hot.size() - 1, -1, -1):
		var h: Array = _hot[i]
		if h[0].has_point(pointer):
			if h[2].is_valid():
				var place := String(h[1]).contains("/")
				if place and e.keycode != KEY_SPACE and held.is_empty() and twice(h[1]):
					return true
				if not place:
					game.sound("click", 0.5)
				_carry_out(h[1], h[2])
			break
	return true


func _gui_input(e: InputEvent) -> void:
	if _by_keys and e is InputEventMouseMotion and e.relative.length() > 1.5:
		_by_keys = false
		pointer = Vector2.INF
	super(e)


func _steer(way: Vector2) -> void:
	var at := pointer if _by_keys else get_local_mouse_position()
	if not Rect2(Vector2.ZERO, size).has_point(at):
		at = size * 0.5
	var best := INF
	var to := at
	for h: Array in _hot:
		if not h[2].is_valid() or String(h[1]) == "drop:away" or h[0].has_point(at):
			continue
		var d: Vector2 = h[0].get_center() - at
		var on := d.dot(way)
		if on < 4.0:
			continue
		# (what lies straight ahead before what is nearer, and off to the side)
		var far := on + 2.6 * absf(d.dot(way.orthogonal()))
		if far < best:
			best = far
			to = h[0].get_center()
	_by_keys = true
	pointer = to
	game.sound("tick", 0.25)
