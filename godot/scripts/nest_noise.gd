extends Node3D
## What one hears of a nest: the great room that breathes, those who count, the wall that is warm, the wheels, the rail, whoever's heart it is; and what they
## came in, when it is in the air. What there is, where, and how loud is said by whoever draws it (`nest_hears`, `bloom_godot/src/nest.rs`); how each of them is
## made stands in `sound/nest.rs`.

const MOST := 9

var game: Node
var _on := {}  # a key: its player, what it is called, how loud it is and is meant to be
var _made := {}
var _t := 0.0


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS


## Made on another thread; nothing, as long as it is not ready.
func _stream(n: String) -> AudioStream:
	if not _made.has(n):
		var w: Variant = BloomArt.noise(n, 0)
		if w == null:
			return null
		_made[n] = w
	return _made[n]


func _process(dt: float) -> void:
	var w = game.world if game else null
	if w == null or not is_instance_valid(w):
		_hush(dt)
		return
	_t -= dt
	if _t <= 0.0:
		_t = 0.12
		var h: Array = w.nest_hears()
		var ear: Vector3 = game.player.cam.global_position if game.player else Vector3.ZERO
		var there := {}
		var all: Array = h[0]
		all.sort_custom(func(a, b): return a[3] / (1.0 + ear.distance_to(a[2]) / a[5]) > b[3] / (1.0 + ear.distance_to(b[2]) / b[5]))
		for q: Array in all.slice(0, MOST):
			there[q[0]] = true
			_goes_on(q)
		for k in _on:
			if not there.has(k):
				_on[k]["to"] = 0.0
		for q: Array in h[1]:
			game.ears.at(q[0], q[1], q[2])
	_hush(dt)


func _goes_on(q: Array) -> void:
	var o: Dictionary = _on.get(q[0], {})
	if o.is_empty():
		var s := _stream(q[1])
		if s == null:
			return
		var p := AudioStreamPlayer3D.new()
		p.bus = "World"
		p.stream = s
		p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_DISTANCE
		p.volume_db = -60.0
		add_child(p)
		p.global_position = q[2]
		p.play(randf() * s.get_length())
		o = {"node": p, "now": 0.0, "to": 0.0}
		_on[q[0]] = o
	var p: AudioStreamPlayer3D = o["node"]
	p.global_position = q[2]
	p.unit_size = q[5] * 0.22
	p.max_distance = q[5] * 2.2
	p.pitch_scale = clampf(q[4], 0.4, 2.0)
	o["to"] = q[3]


func _hush(dt: float) -> void:
	for k in _on.keys():
		var o: Dictionary = _on[k]
		o["now"] = move_toward(o["now"], o["to"], dt * 0.7)
		o["node"].volume_db = linear_to_db(maxf(o["now"], 0.0001))
		if o["now"] <= 0.0 and o["to"] <= 0.0:
			o["node"].queue_free()
			_on.erase(k)
