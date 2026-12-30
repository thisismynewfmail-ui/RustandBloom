extends DroidPage
## What the pages of a scrap works have in common: the house they stand in, whoever is on them behind glass, one's eyes on the machine while the page lies beside it,
## one line at the foot that says what came of it, and a way through all of it for whoever has neither a mouse nor a keyboard in their hands.
##
## Nothing is decided on any of them. What can be had there, what it costs and why not is worked out in the library (`life/mill/own_hands.rs`, `desk.rs`, `shop.rs`,
## `wall.rs`), and whatever comes back as words is a whole sentence: no words, and it has been done.

const Iron := preload("res://scripts/ui/works_iron.gd")
const PEN := Color("22306e")  # the one that is on a chain

var lot := Vector2i.ZERO
var house := 0  # 0 the municipal one, 1 the black one
var d := {}
var said := ""  # what came of the last thing one did
var bad := false
var _said_t := 0.0
var _t := 0.0
var _close := false  # is it only their face that is wanted?
var _low := 0.0  # how far up or down they look, as far as the glass has followed that
var _stick := Vector2.ZERO
var _stick_t := 0.0
var _roller := 0.0  # how far over the other stick is


## So often is it asked anew, seconds.
const OFTEN := 0.3


func _process(dt: float) -> void:
	super(dt)
	_said_t += dt
	_t -= dt
	if _t <= 0.0:
		_t = OFTEN
		_look()
	_by_stick(dt)


## Override: ask the world how things stand.
func _look() -> void:
	pass


## What came of it: a sentence why not, or nothing and then `well`, with the noise it made. True if it was done.
func _came(word: String, noise: String, well := "") -> bool:
	bad = word != ""
	said = word if bad else well
	_said_t = 0.0
	game.sound("click" if bad else noise, 0.7)
	_look()
	return not bad


## Only the face, as large as the glass is; or all there is of them, as on the other pages.
func _watch(dt: float) -> void:
	if not _close:
		super(dt)
		return
	_there = false
	var h: Vector3 = world.face_of(_sitting) if _sitting != 0 else Vector3.ZERO
	if h == Vector3.ZERO:
		return
	_there = true
	# (it is the face that is wanted, wherever they have it, and not the way they stand: whoever hangs their head, or is only a head and goes round in a cup, is looked in the face all the same)
	var way: Vector3 = world.face_way(_sitting)
	var level := Vector2(way.x, way.z).length()
	face.face(h, atan2(-way.x, -way.z) if level > 0.2 else world.yaw_of(_sitting), 1.02, 0.02, 0.30 + turn, FOV, dt)
	_low = lerpf(_low, clampf(atan2(way.y, level), -1.0, 1.0), 1.0 - exp(-dt * 7.0))
	var mid := h + Vector3(0, 0.02, 0)
	var off := face.cam.global_position - mid
	off = off.rotated(off.cross(Vector3.UP).normalized(), _low)
	face.cam.global_transform = Transform3D(Basis.IDENTITY, mid + off).looking_at(mid, Vector3.UP)
	var c := face.cam.global_transform
	_lamp.global_position = c.origin + c.basis.x * -0.5 + c.basis.y * 0.45
	_lamp.light_energy = lerpf(1.9, 0.5, clampf(float(game.hud.me.get("lit", 1.0)) * 1.4, 0.0, 1.0))


func _iron() -> Dictionary:
	return Iron.of(house)


## The one line at the foot, as long as it takes to read it and then somewhat paler.
func _foot(r: Rect2, otherwise := "") -> void:
	var words := said if said != "" else otherwise
	if words == "":
		return
	var tone := (UI.AMBER if bad else UI.GLOW) if said != "" else UI.DIM
	var v := UI.flow(words, 15, r.size.x)
	for i in mini(v.size(), 2):
		UI.text(self, r.position + Vector2(0, 15.0 + i * 19.0), v[i], 15, Color(tone, 1.0 if _said_t < 6.0 or bad else 0.75))


## Turn round to something, so that it stands in the middle of what this page leaves of the picture: `left` units of it, from the left edge on.
func _face_it(at: Vector3, left: float, dt: float, quick := 5.0) -> void:
	# (or their eye is somewhere else: then it is not the body that turns)
	if at == Vector3.ZERO or game.player == null or game.player.hovering:
		return
	var cam: Camera3D = game.player.cam
	var v: Vector3 = at - cam.global_position
	if v.length() < 0.6 or v.length() > 30.0:
		return
	var p := cam.get_camera_projection()
	var off := atan((1.0 - left / size.x) / maxf(p.x.x, 0.05))
	var k := 1.0 - exp(-dt * quick)
	game.player.yaw = lerp_angle(game.player.yaw, atan2(-v.x, -v.z) - off, k)
	game.player.pitch = lerpf(game.player.pitch, clampf(atan2(v.y, Vector2(v.x, v.z).length()), -1.2, 1.2), k)


# ------------------------------------------------------------- without a mouse

## Whoever has a pad in their hands goes the same ways as whoever has only the arrows: the cross or the left stick from one thing to the next, the lower key presses
## it, the right-hand one puts the page away, the shoulders turn the pages, and the right stick rolls whatever list the pointer is on.
func _input(e: InputEvent) -> void:
	if not visible or not is_processing():
		return
	if e is InputEventJoypadButton and e.pressed:
		match e.button_index:
			JOY_BUTTON_DPAD_LEFT: _steer(Vector2.LEFT)
			JOY_BUTTON_DPAD_RIGHT: _steer(Vector2.RIGHT)
			JOY_BUTTON_DPAD_UP: _steer(Vector2.UP)
			JOY_BUTTON_DPAD_DOWN: _steer(Vector2.DOWN)
			JOY_BUTTON_A: _press_it()
			JOY_BUTTON_B: close()
			JOY_BUTTON_LEFT_SHOULDER: _leaf_by(-1)
			JOY_BUTTON_RIGHT_SHOULDER: _leaf_by(1)
			_: return
		get_viewport().set_input_as_handled()
	elif e is InputEventJoypadMotion:
		match e.axis:
			JOY_AXIS_LEFT_X: _stick.x = e.axis_value
			JOY_AXIS_LEFT_Y: _stick.y = e.axis_value
			JOY_AXIS_RIGHT_Y: _roller = e.axis_value


func _by_stick(dt: float) -> void:
	_stick_t -= dt
	if _stick.length() < 0.55 and absf(_roller) < 0.55:
		_stick_t = 0.0
		return
	if _stick_t > 0.0:
		return
	_stick_t = 0.24
	if absf(_roller) >= 0.55:
		_stick_t = 0.12
		var k := _list_at(_at())
		if k != "":
			_rolls[k] = clampi(int(_rolls.get(k, 0)) + int(signf(_roller)), 0, int(_ends[k][1]))
		return
	_steer(Vector2(signf(_stick.x), 0) if absf(_stick.x) > absf(_stick.y) else Vector2(0, signf(_stick.y)))


## Where the pointer is, whoever has put it there.
func _at() -> Vector2:
	return pointer if _by_keys and pointer != Vector2.INF else get_local_mouse_position()


## The list that lies under a point; nothing, if there is none.
func _list_at(p: Vector2) -> String:
	for i in range(_hot.size() - 1, -1, -1):
		if String(_hot[i][1]).begins_with("roll:") and _hot[i][0].has_point(p):
			return String(_hot[i][1]).substr(5)
	return ""


## From one thing to the next, as everywhere; and where there is no more to be seen of a list than that it rolls on, as long as there is more of it.
func _steer(way: Vector2) -> void:
	var at := _at()
	var k := _list_at(at)
	if k != "" and way.y != 0.0:
		var r: Rect2 = _hot.filter(func(h): return h[1] == "roll:" + k)[0][0]
		var on := func(h: Array) -> bool: return h[2].is_valid() and r.has_point(h[0].get_center()) and (h[0].get_center() - at).dot(way) > 4.0 and not h[0].has_point(at)
		var to: int = int(_ends[k][0]) + int(way.y)
		if not _hot.any(on) and to >= 0 and to <= int(_ends[k][1]):
			_by_keys = true
			pointer = at
			_rolls[k] = to
			game.sound("tick", 0.25)
			return
	super(way)


func _press_it() -> void:
	var e := InputEventKey.new()
	e.keycode = KEY_ENTER
	e.pressed = true
	_by_keys = true
	key(e)


## Override: the page before this one, or the one after it.
func _leaf_by(_i: int) -> void:
	pass
