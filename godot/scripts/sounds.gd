class_name Sounds
extends Node3D
## Ears: every noise in the world, voices, weather, and music.

var game: Node
var _cache := {}
var _pool: Array[AudioStreamPlayer3D] = []
var _flat: Array[AudioStreamPlayer] = []
var _i := 0
var _j := 0
var _beds := {}
var _speech := []
var _music := AudioStreamPlayer.new()
var _song := AudioStreamPlayer3D.new()
var _want := ""
var _have := ""
var _tunes := {}
var _t := 0.0
var _wild_t := 6.0
var _song_due := false
var _wheels := {}  # which cart, which sound: its player, and how loud it means to be
var _wheel_t := 0.0
var _mute := {}  # who has no breath left for words, and until when
## everything weapons say, and whoever they are used on
var arms: Node3D = preload("res://scripts/arms_noise.gd").new()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	for i in 28:
		var p := AudioStreamPlayer3D.new()
		p.bus = "World"
		p.unit_size = 5.0
		p.max_distance = 70.0
		p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
		add_child(p)
		_pool.append(p)
	for i in 8:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_flat.append(p)
	for n in ["wind", "rain", "crickets", "murmur", "machine", "heart"]:
		var p := AudioStreamPlayer.new()
		p.bus = "World"
		p.volume_db = -60.0
		add_child(p)
		_beds[n] = p
	_music.bus = "Music"
	add_child(_music)
	_song.bus = "Music"
	_song.unit_size = 8.0
	_song.max_distance = 60.0
	add_child(_song)
	arms.ears = self
	arms.game = game
	add_child(arms)


func _get_sound(n: String) -> AudioStream:
	var s: AudioStream = arms.ready_made(n)
	if s:
		return s
	# three takes of each, so that no two steps are quite alike
	var k := "%s%d" % [n, randi() % 3]
	if not _cache.has(k):
		_cache[k] = BloomArt.sound(n, k.hash() & 0xFFFF)
	return _cache[k]


func at(n: String, p: Vector3, loud := 1.0, pitch := 1.0) -> void:
	if arms.told(n, p):
		return
	if n.begins_with("arm.") or n.begins_with("cry."):
		arms.at(n, p, loud, pitch)
		return
	if n == "swish":
		arms.swung(p)
	var cam := get_viewport().get_camera_3d()
	if cam and cam.global_position.distance_to(p) > 70.0 * maxf(loud, 0.4):
		return
	var a := _pool[_i]
	_i = (_i + 1) % _pool.size()
	a.stream = _get_sound(n)
	a.global_position = p
	a.volume_db = linear_to_db(clampf(loud, 0.02, 1.5))
	a.pitch_scale = pitch * randf_range(0.94, 1.06)
	a.bus = "World"
	a.play()


func flat(n: String, v := 1.0) -> void:
	if n.begins_with("arm.") or n.begins_with("cry."):
		arms.at(n, arms.ear(), v)
		return
	var a := _flat[_j]
	_j = (_j + 1) % _flat.size()
	a.stream = _get_sound(n)
	a.volume_db = linear_to_db(clampf(v, 0.02, 1.2) * 0.7)
	a.pitch_scale = randf_range(0.96, 1.04)
	a.play()


# ------------------------------------------------------------- weapons (`arms_noise.gd` has all of it)

## A weapon goes off: what it is (`brief` in `arms.rs`), where the end of it is, whether it is one's own, and how far it had
## gathered itself.
func shot(weapon: Dictionary, p: Vector3, own: bool, charge := 0.0) -> void:
	arms.shot(weapon, p, own, charge)


## Something meets a wall: which harm, which block, how hard (0 to 1). With 19, a blast, it goes off there: then no block, and how large.
func hit(how: int, block_id: int, p: Vector3, force := 0.5) -> void:
	arms.hit(how, block_id, p, force)


## Something meets somebody.
func flesh(how: int, p: Vector3, force := 0.5, weapon := {}) -> void:
	arms.flesh(how, p, force, weapon)


## And they cry out: in their own voice, and as it is with that sort of harm.
func cry(who: int, how: int, force: float, p: Vector3) -> void:
	arms.cry(who, how, force, p)


## Hands at work: the name of a cue, and on which weapon, if one knows.
func works(n: String, weapon: Dictionary, p: Vector3) -> void:
	arms.works(n, weapon, p)


## Called every frame, or nearly, for as long as it lasts: `hum charge gather spin draw jet arc beam wave burn acid steam star wet stone pilot`.
func hum(id: int, kind: String, p: Vector3, level: float) -> void:
	arms.hum(id, kind, p, level)


## One goes past somewhere between these two points. Only what comes near one's head is heard.
func whizz(from: Vector3, to: Vector3, how := 4) -> void:
	arms.whizz(from, to, how)


## Something small comes down: `case hull mag cell bomb`; on which block, if one knows.
func fall(kind, p: Vector3, on := -1) -> void:
	arms.fall(kind, p, on)


## Something goes off where it has landed, so many metres across.
func burst(how: int, p: Vector3, size := 2.5) -> void:
	arms.burst(how, p, size)


## Somebody is busy crying out: what they were saying is broken off, and what they were going to say has to wait.
func hush(who: int, secs: float) -> void:
	_mute[who] = _t + secs
	_speech = _speech.filter(func(s): return s["who"] != who or s["i"] == 0)
	for s in _speech:
		if s["who"] == who:
			s["t"] = maxf(s["t"], secs)


## Speech is babble with the right length, tune and mood.
func speak(e: Dictionary) -> void:
	_speech.append({"who": e["who"], "text": e["text"], "i": 0, "t": maxf(_mute.get(e["who"], 0.0) - _t, 0.0), "at": e["at"], "loud": e["loud"], "pitch": e["pitch"] if e.has("pitch") else game.world.voice(e["who"])})
	if _speech.size() > 8:
		_speech.pop_front()


## Someone has sat down at an instrument.
func tune(n: String, p: Vector3) -> void:
	if n == "play":
		at("pop", p, 0.8)
		return
	_song.global_position = p
	_song.stop()
	BloomArt.compose("song", game.world.culture_here(), randi(), n)
	_song_due = true


func _play_song(s: AudioStream) -> void:
	_song.stream = s
	_song.play()
	get_tree().create_timer(28.0).timeout.connect(_song.stop)


## Which piece should be playing: a people's number, 9 for the title.
func music(c: int) -> void:
	_want = str(c)


func _process(dt: float) -> void:
	_t += dt
	for s in _speech:
		s["t"] -= dt
		if s["t"] > 0.0:
			continue
		var text: String = s["text"]
		var ch := text.substr(s["i"], 1).to_lower()
		s["i"] += 1
		var v := "aeiou".find(ch)
		if v >= 0:
			var a := _pool[_i]
			_i = (_i + 1) % _pool.size()
			var k := "syl%d%d" % [v, randi() % 4]
			if not _cache.has(k):
				_cache[k] = BloomArt.syllable(v, k.hash() & 0xFF)
			a.stream = _cache[k]
			a.bus = "Voices"
			var h: Vector3 = game.world.head_of(s["who"]) if game.world else Vector3.ZERO
			a.global_position = h if h != Vector3.ZERO else s["at"]
			a.volume_db = linear_to_db(clampf(s["loud"], 0.1, 1.4) * 0.8)
			var ask := 0.18 if text.ends_with("?") and s["i"] > text.length() - 12 else 0.0
			a.pitch_scale = clampf(s["pitch"] * (1.0 + ask + randf_range(-0.07, 0.07) + (0.12 if text.ends_with("!") else 0.0)), 0.4, 2.6)
			a.play()
			s["t"] = 0.085
		elif ch in [",", ";", ":"]:
			s["t"] = 0.16
		elif ch in [".", "!", "?"]:
			s["t"] = 0.24
		else:
			s["t"] = 0.018
	_speech = _speech.filter(func(s): return s["i"] < s["text"].length())
	if _song_due:
		var s = BloomArt.collect("song")
		if s:
			_song_due = false
			_play_song(s)
	_air(dt)
	_rolling(dt)
	_score(dt)


func _bed(n: String, v: float, dt: float) -> void:
	var p: AudioStreamPlayer = _beds[n]
	var now := db_to_linear(p.volume_db)
	# (after a shot one hears nothing small for a while)
	if n != "heart":
		v *= 1.0 - 0.8 * arms.deaf()
	now = move_toward(now, v, dt * 0.4)
	if now < 0.002 and v < 0.002:
		if p.playing:
			p.stop()
		p.volume_db = -60.0
		return
	if not p.playing:
		if not _cache.has(n):
			_cache[n] = BloomArt.sound(n, 1)
		p.stream = _cache[n]
		p.play(randf() * 3.0)
	p.volume_db = linear_to_db(maxf(now, 0.001))


## Weather, insects, the hum of a crowd, and one's own heart.
func _air(dt: float) -> void:
	var a := {}
	if game.playing:
		a = game.world.air()
	var open: float = a.get("open", 0.0)
	arms.air(open)
	_bed("wind", clampf(a.get("wind", 0.0) * 0.05, 0.0, 0.8) * (0.25 + 0.75 * open), dt)
	_bed("rain", clampf(a.get("rain", 0.0) * 1.1, 0.0, 0.9) * (0.3 + 0.7 * open), dt)
	_bed("crickets", a.get("crickets", 0.0) * open * 0.5, dt)
	_bed("murmur", clampf(a.get("crowd", 0.0) * 0.05, 0.0, 0.5), dt)
	_bed("machine", a.get("machine", 0.0), dt)
	var me: Dictionary = game.hud.me if game.playing else {}
	_bed("heart", clampf(me.get("pain", 0.0) + (1.0 - me.get("blood", 1.0)) * 1.4 + me.get("foes", 0) * 0.2 - 0.25, 0.0, 0.8) if me.size() > 0 else 0.0, dt)
	_wild_t -= dt
	if _wild_t <= 0.0 and game.playing:
		_wild_t = randf_range(3.0, 11.0)
		var c: String = a.get("call", "")
		if c != "":
			var cam := get_viewport().get_camera_3d()
			at(c, cam.global_position + Vector3(randf_range(-26, 26), randf_range(2, 9), randf_range(-26, 26)), randf_range(0.4, 0.9))


## Iron on stones, and a freewheel: each goes on for as long as the wheels do, and turns with them.
func _rolling(dt: float) -> void:
	_wheel_t -= dt
	var cam := get_viewport().get_camera_3d()
	if _wheel_t <= 0.0:
		_wheel_t = 0.05
		for k in _wheels:
			_wheels[k]["loud"] = 0.0
		if game.playing and cam and not (game.busy() and game.screen.stops):
			for m in game.world.rolling(cam.global_position):
				for s in m["sounds"]:
					var k := "%d %s" % [m["id"], s[0]]
					if not _wheels.has(k):
						if _wheels.size() >= 20 or s[2] < 0.02:
							continue
						var p := AudioStreamPlayer3D.new()
						p.bus = "World"
						p.unit_size = 5.0
						p.max_distance = 90.0
						p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
						p.doppler_tracking = AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED
						p.volume_db = -60.0
						if not _cache.has(s[0]):
							_cache[s[0]] = BloomArt.sound(s[0], 1)
						p.stream = _cache[s[0]]
						add_child(p)
						p.global_position = m["at"]
						p.pitch_scale = s[1]
						p.play(randf() * 1.5)
						_wheels[k] = {"node": p, "now": 0.0}
					var q: Dictionary = _wheels[k]
					q["at"] = m["at"]
					q["pitch"] = s[1]
					q["loud"] = s[2]
	for k in _wheels.keys():
		var q: Dictionary = _wheels[k]
		var p: AudioStreamPlayer3D = q["node"]
		q["now"] = lerpf(q["now"], q["loud"], 1.0 - exp(-dt * 9.0))
		if q["loud"] <= 0.0 and q["now"] < 0.01:
			p.queue_free()
			_wheels.erase(k)
			continue
		p.global_position = p.global_position.lerp(q["at"], 1.0 - exp(-dt * 14.0))
		p.pitch_scale = clampf(lerpf(p.pitch_scale, q["pitch"], 1.0 - exp(-dt * 10.0)), 0.2, 4.0)
		p.volume_db = linear_to_db(maxf(q["now"], 0.001))


func _score(dt: float) -> void:
	if not game.playing:
		_want = "9"
	elif game.world:
		_want = game.world.score()
	if _want != _have:
		_music.volume_db = move_toward(_music.volume_db, -50.0, dt * 22.0)
		if _music.volume_db > -45.0 and _music.playing:
			return
		_have = _want
		_music.stop()
		if _want == "":
			return
		if _tunes.has(_want):
			_begin(_want, _tunes[_want])
		else:
			BloomArt.compose("tune" + _want, int(_want), int(_want) * 77 + 5, "")
	elif not _tunes.has(_have) and _have != "":
		var s = BloomArt.collect("tune" + _have)
		if s:
			_tunes[_have] = s
			_begin(_have, s)
	elif _music.playing:
		_music.volume_db = move_toward(_music.volume_db, -7.0 if not game.playing else -16.0, dt * 7.0)


func _begin(_w: String, s: AudioStream) -> void:
	_music.stream = s
	_music.volume_db = -40.0
	_music.play()
