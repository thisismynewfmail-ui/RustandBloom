extends Node
## Whoever has a pad in their hands, and no mouse. The left stick walks and the right one looks; whatever else a hand does is on the buttons, and each of them is the key that is bound to that,
## so that whatever a key does anywhere a button does as well. Where a window is open the left stick takes the pointer about, the lower button presses what it is on, the left-hand one is the
## other button of the mouse, the right-hand one puts the window away, the cross is the arrows, and the right stick rolls. (The pages of the works go from one thing to the next by themselves.)

const KEYS := {
	JOY_BUTTON_A: "jump", JOY_BUTTON_X: "use", JOY_BUTTON_Y: "other", JOY_BUTTON_B: "crouch", JOY_BUTTON_RIGHT_STICK: "drop", JOY_BUTTON_BACK: "bag", JOY_BUTTON_START: "menu",
	JOY_BUTTON_DPAD_UP: "map", JOY_BUTTON_DPAD_DOWN: "shape", JOY_BUTTON_DPAD_LEFT: "turn", JOY_BUTTON_DPAD_RIGHT: "stow",
}
const PULLS := {JOY_AXIS_TRIGGER_RIGHT: "attack", JOY_AXIS_TRIGGER_LEFT: "alt"}
const ARROWS := {JOY_BUTTON_DPAD_LEFT: KEY_LEFT, JOY_BUTTON_DPAD_RIGHT: KEY_RIGHT, JOY_BUTTON_DPAD_UP: KEY_UP, JOY_BUTTON_DPAD_DOWN: KEY_DOWN}
## Radians a second, with the stick right over.
const TURNS := 2.9
const DEAD := 0.16

var game: Node
var _walk := Vector2.ZERO
var _look := Vector2.ZERO
var _runs := false
var _down := {}  # what is held down just now, and which event that is over there
var _roll := 0.0
var _sent := -999


func _init(g: Node) -> void:
	game = g
	process_mode = Node.PROCESS_MODE_ALWAYS


func _input(e: InputEvent) -> void:
	if e is InputEventKey or e is InputEventMouseButton or e is InputEventMouseMotion and e.relative.length() > 3.0:
		# (what comes at once after a button is what the button has sent)
		Prefs.pad = Prefs.pad and Time.get_ticks_msec() - _sent < 120
		return
	if e is InputEventJoypadMotion:
		Prefs.pad = Prefs.pad or absf(e.axis_value) > 0.5
		match e.axis:
			JOY_AXIS_LEFT_X: _walk.x = e.axis_value
			JOY_AXIS_LEFT_Y: _walk.y = e.axis_value
			JOY_AXIS_RIGHT_X: _look.x = e.axis_value
			JOY_AXIS_RIGHT_Y: _look.y = e.axis_value
			_ when PULLS.has(e.axis):
				var on: bool = e.axis_value > (0.35 if _down.has(e.axis + 100) else 0.5)
				if on != _down.has(e.axis + 100):
					_does(e.axis + 100, PULLS[e.axis], on)
		return
	if not e is InputEventJoypadButton:
		return
	Prefs.pad = true
	if game.busy() and _by_itself() and not _down.has(e.button_index):
		return
	get_viewport().set_input_as_handled()
	if _down.has(e.button_index) and not e.pressed:
		_lets_go(e.button_index)
	elif not e.pressed:
		return
	elif game.busy():
		_presses(e.button_index)
	elif e.button_index == JOY_BUTTON_LEFT_STICK:
		_runs = true
	elif e.button_index in [JOY_BUTTON_LEFT_SHOULDER, JOY_BUTTON_RIGHT_SHOULDER]:
		# (by the number of the place, and not with the wheel: where no pointer can be caught, that is somebody pointing at something)
		var way := -1 if e.button_index == JOY_BUTTON_LEFT_SHOULDER else 1
		_does(e.button_index, "slot%d" % (posmod(int(game.hud.me.get("slot", 0)) + way, 9) + 1), true)
	elif KEYS.has(e.button_index):
		_does(e.button_index, KEYS[e.button_index], true)


## Does this page know what to do with a pad?
func _by_itself() -> bool:
	return game.screen.has_method("_by_stick")


## A button in a window.
func _presses(b: int) -> void:
	if ARROWS.has(b):
		_send(b, _key(ARROWS[b]))
	elif b == JOY_BUTTON_B:
		_does(b, "menu", true)
	elif b == JOY_BUTTON_A and game.screen.get("_by_keys") == true:
		_send(b, _key(KEY_ENTER))
	elif b in [JOY_BUTTON_A, JOY_BUTTON_X]:
		var m := InputEventMouseButton.new()
		m.button_index = MOUSE_BUTTON_LEFT if b == JOY_BUTTON_A else MOUSE_BUTTON_RIGHT
		m.position = _where()
		m.global_position = m.position
		_send(b, m)
	elif KEYS.has(b):
		_does(b, KEYS[b], true)


## The key, or the button of the mouse, that is bound to it, goes down or comes up.
func _does(b: int, command: String, down: bool) -> void:
	if not down:
		_lets_go(b)
		return
	var v := InputMap.action_get_events(command)
	if v.is_empty():
		return
	var e: InputEvent = v[0].duplicate()
	if e is InputEventMouse:
		e.position = _where() if game.busy() else get_viewport().get_visible_rect().size * 0.5
		e.global_position = e.position
	_send(b, e)


func _send(b: int, e: InputEvent) -> void:
	e.pressed = true
	_down[b] = e
	_sent = Time.get_ticks_msec()
	Input.parse_input_event(e)


func _lets_go(b: int) -> void:
	if not _down.has(b):
		return
	var e: InputEvent = _down[b].duplicate()
	_down.erase(b)
	e.pressed = false
	_sent = Time.get_ticks_msec()
	if e is InputEventMouse and game.busy():
		e.position = _where()
		e.global_position = e.position
	Input.parse_input_event(e)


static func _key(k: Key) -> InputEventKey:
	var e := InputEventKey.new()
	e.keycode = k
	e.physical_keycode = k
	return e


func _wheel(way: int) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_WHEEL_UP if way < 0 else MOUSE_BUTTON_WHEEL_DOWN
	e.position = _where() if game.busy() else get_viewport().get_visible_rect().size * 0.5
	e.global_position = e.position
	return e


## Where the pointer is, in a window.
func _where() -> Vector2:
	var s: Screen = game.screen
	return s.get_global_transform_with_canvas() * (s.pointer if s.pointer != Vector2.INF else s.get_local_mouse_position()) if s else Vector2.ZERO


static func _soft(v: Vector2) -> Vector2:
	var l := v.length()
	return Vector2.ZERO if l < DEAD else v / l * pow(minf((l - DEAD) / (0.95 - DEAD), 1.0), 1.7)


func _process(dt: float) -> void:
	var busy: bool = game.busy()
	# ---- one's feet
	var w := Vector2.ZERO if busy else _soft(_walk)
	for k: Array in [["left", -w.x], ["right", w.x], ["forward", -w.y], ["back", w.y]]:
		_leans(k[0], maxf(k[1], 0.0))
	_runs = _runs and w.length() > 0.4
	_leans("sprint", 1.0 if _runs else 0.0)
	var p: Player = game.player
	if busy:
		_points(dt)
	elif p and _look.length() > DEAD:
		# ---- and one's eyes. (Slower over somebody, and through a sight)
		var on: bool = p.aimed.get("kind", "") in ["person", "goods"] and p.aimed.get("dist", 9.0) < 5.0
		var q := _soft(_look) * TURNS * dt * float(Prefs.v["sensitivity"]) / 0.30 * (0.5 if on else 1.0) * (0.4 if p._raise > 0.5 else 1.0)
		p.yaw = wrapf(p.yaw - q.x, -PI, PI)
		p.pitch = clampf(p.pitch - q.y * 0.75 * (-1.0 if Prefs.v["invert"] else 1.0), -1.54, 1.54)


## So far a stick is over: as if a key were down that can be pressed a little.
func _leans(a: String, k: float) -> void:
	var was: bool = _down.has(a)
	if k > 0.0:
		_down[a] = true
		Input.action_press(a, k)
	elif was:
		_down.erase(a)
		Input.action_release(a)


## In a window the left stick takes the pointer about, and the right one rolls whatever that is on.
func _points(dt: float) -> void:
	var s: Screen = game.screen
	if _by_itself():
		_sent = Time.get_ticks_msec()
		return
	var v := _soft(_walk)
	if v != Vector2.ZERO:
		var from: Vector2 = s.pointer if s.pointer != Vector2.INF else s.get_local_mouse_position()
		var to: Vector2 = (from + v * 900.0 * dt).clamp(Vector2.ZERO, s.size)
		if DisplayServer.has_feature(DisplayServer.FEATURE_MOUSE):
			s.pointer = Vector2.INF
			s.get_viewport().warp_mouse(s.get_global_transform_with_canvas() * to)
		else:
			s.pointer = to
	_roll = _roll + _soft(_look).y * dt * 14.0 if _look.length() > DEAD else 0.0
	if absf(_roll) >= 1.0:
		var e := _wheel(-1 if _roll < 0.0 else 1)
		_roll = 0.0
		_send(999, e)
		_lets_go(999)
