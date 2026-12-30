extends ColorRect
## The eye of whoever stands at the master desk of a great works (`works_control.gd`). It leaves their head through the tube, and looks out of whoever runs the station that has been chosen. Between two of them it blinks, as eyes do, and nobody
## sees how it got from the one to the other. Some of them would rather not look: they turn aside after a moment, and have to be told.
##
## It always comes home. Whoever has sent it out calls `home` when their page is shut, however that comes about; and if it is taken away without a word it goes home by itself.

const SHUTS := 0.15  # so long until the lids have met, seconds
const DARK := 0.09  # and so long they stay so
const OPENS := 0.21
const ASIDE := 1.5  # so long whoever cannot bear it looks at it by themselves
const TOLD := 5.0  # and so long if one has told them to

var game: Node
var world: BloomWorld
var out := false  # is it anywhere but in one's own head?
var lens := {}  # whose eyes it is, just now (`BloomWorld.works_lens`)
var asks := ""  # what they say to it
var _then := Callable()  # what happens in the dark
var _t := -1.0  # how far into a blink it is; below nought: none
var _since := 0.0
var _told := -99.0
var _aside := 0.0
var _at := Vector3.ZERO
var _way := Vector3.FORWARD
var _to := Vector3.ZERO
var _fov := 72.0
var _free := true


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/works_eye.gdshader")
	material = m


## It belongs to that game from now on, and lies under every page.
func begin(g: Node) -> void:
	game = g
	world = g.world
	g.layer.add_child(self)
	g.layer.move_child(self, 0)


## So much of the picture there is a page before, from the right edge on.
func leaves(k: float) -> void:
	material.set_shader_parameter("right", clampf(1.0 - k, 0.1, 1.0))


## Out of the eyes of whoever runs that station: `q` as `works_lens` has it.
func through(q: Dictionary) -> void:
	if q.is_empty():
		return
	_blink(func() -> void:
		lens = q
		asks = q.get("words", "")
		_since = 0.0
		_told = -99.0
		_aside = 0.0
		_at = q["at"]
		_to = q["to"]
		_fov = 74.0
		_free = false
		_goes_out())


## Into the face of somebody, or on to something, from where one sees it best.
func onto(from: Vector3, to: Vector3) -> void:
	if from == Vector3.ZERO or to == Vector3.ZERO or from.distance_to(to) < 0.2:
		return
	_blink(func() -> void:
		lens = {}
		asks = ""
		_aside = 0.0
		_at = from
		_to = to
		_fov = 46.0
		_free = true
		_goes_out())


## The same, and it goes along with whatever moves: it is told where that is, over and over.
func along(from: Vector3, to: Vector3) -> void:
	if not out or not _free or from == Vector3.ZERO or to == Vector3.ZERO:
		return
	_at = _at.lerp(from, 0.22) if _at.distance_to(from) < 6.0 else from
	_to = _to.lerp(to, 0.35) if _to.distance_to(to) < 6.0 else to


## "Look at it."
func told() -> bool:
	if lens.is_empty() or not lens.get("looks_away", false):
		return false
	_told = _since
	return true


## Do they look at it just now?
func looks() -> bool:
	return _aside < 0.5


## Back into one's own head. At once, if there is no time for a blink.
func home(now := false) -> void:
	if not out:
		return
	if now or not is_inside_tree():
		_goes_home()
	else:
		_blink(_goes_home)


func _blink(then: Callable) -> void:
	# (the lids are shut already: then it is the last word that counts)
	if _t >= 0.0 and _t < SHUTS + DARK:
		_then = then
		return
	_then = then
	_t = 0.0
	if game:
		game.sound("tick", 0.35)


func _goes_out() -> void:
	out = true
	if game and game.player:
		game.player.hovering = true
	_sees(0.0)


func _goes_home() -> void:
	out = false
	lens = {}
	asks = ""
	if game and is_instance_valid(game.player):
		game.player.hovering = false


func _exit_tree() -> void:
	_goes_home()


func _process(dt: float) -> void:
	var shut := 0.0
	if _t >= 0.0:
		var was := _t
		_t += dt
		if was < SHUTS and _t >= SHUTS or was < SHUTS + DARK and _t >= SHUTS + DARK:
			if _then.is_valid():
				var f := _then
				_then = Callable()
				f.call()
		if _t < SHUTS:
			shut = _t / SHUTS
			shut *= shut
		elif _t < SHUTS + DARK:
			shut = 1.0
		else:
			shut = 1.0 - clampf((_t - SHUTS - DARK) / OPENS, 0.0, 1.0)
			shut = shut * shut * (3.0 - 2.0 * shut)
			if _t > SHUTS + DARK + OPENS:
				_t = -1.0
	material.set_shader_parameter("shut", shut)
	material.set_shader_parameter("edge", 1.0 if out and not lens.is_empty() else 0.0)
	visible = out or _t >= 0.0
	if out:
		_since += dt
		_sees(dt)


func _sees(dt: float) -> void:
	var cam: Camera3D = game.player.cam if game and is_instance_valid(game.player) else null
	if cam == null:
		return
	var at := _at
	var to := _to
	if not lens.is_empty():
		# ---- where their face is just now, if anybody can say, and which way it is turned: the eyes go as far as eyes go
		var who := int(lens.get("who", 0))
		var h: Vector3 = world.face_of(who) if who > 0 else Vector3.ZERO
		if h != Vector3.ZERO and h.distance_to(lens["at"]) < 5.0:
			var way: Vector3 = world.face_way(who)
			at = h + way * 0.16
			var there := (to - at).normalized()
			if way != Vector3.ZERO and way.angle_to(there) > 0.9:
				there = way.slerp(there, 0.9 / way.angle_to(there))
			to = at + there * 4.0
		if lens.get("looks_away", false):
			var must := _since < ASIDE or _since - _told < TOLD
			_aside = move_toward(_aside, 0.0 if must else 1.0, dt * (3.2 if must else 1.7))
		var k := _aside * _aside * (3.0 - 2.0 * _aside)
		var a := (to - at).normalized()
		var b: Vector3 = ((lens["away"] as Vector3) - at).normalized()
		if k > 0.0 and a.angle_to(b) > 0.01:
			a = a.slerp(b, k)
		# (nobody holds their head quite still)
		a = (a + Vector3(sin(_since * 0.9) * 0.010, sin(_since * 1.3 + 1.0) * 0.008, cos(_since * 0.7) * 0.010)).normalized()
		_way = a if dt == 0.0 else _way.slerp(a, 1.0 - exp(-dt * 9.0)) if _way.angle_to(a) > 0.0005 else a
		_at = at if dt == 0.0 or _at.distance_to(at) > 1.0 else _at.lerp(at, 1.0 - exp(-dt * 14.0))
		at = _at
	else:
		_way = (to - at).normalized()
	if _way.length() < 0.5 or absf(_way.y) > 0.999:
		return
	cam.global_transform = Transform3D(Basis.looking_at(_way, Vector3.UP), at)
	cam.fov = _fov
	# (whoever looks back at the cabin sees somebody standing in it)
	cam.cull_mask = 1 | 2 | 4
	world.face(_way)
