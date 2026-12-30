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
var _choir := {}
var _far := {}  # how far off a sound can be heard
var _later := []  # voices that were not ready when they were wanted
var _later_flat := []  # and whatever is not anywhere
var _song_due := false
var _wheels := {}  # which cart, which sound: its player, and how loud it means to be
var _wheel_t := 0.0
var _mute := {}  # who has no breath left for words, and until when
## everything weapons say, and whoever they are used on: `arms_noise.gd` has all of it, and is told of it by `blaze.gd`
var arms: Node3D = preload("res://scripts/arms_noise.gd").new()
## the band of the great works, that plays by what happens there: as long as it does nobody else plays
var band: Node3D = preload("res://scripts/works_band.gd").new()
## Whatever is heard from somewhere has its turn in this order among all that lives in the world: after everything else, and one right after the other (`Door`).
const TURN := 10000


## The engine has a hole in it, and this is what is put into it. How loud somebody is who is playing stands on a slip of paper. Whoever mixes takes the slip and copies it; whoever says that it is to be louder writes a
## new one, and the old one is thrown away two pictures later, whether that copy is finished or not (`audio_server.cpp`, `_mix_step` and `update`). It only wants a processor that has too much to do and holds up whoever
## mixes just then, and the game is gone without a word. So a new slip is only ever written while nobody mixes. We do that ourselves wherever we write one (`_so_loud`); but for whatever is heard from somewhere the engine
## writes one by itself, sixty times a second. So all of those come last, one after the other; right before them this shuts the door on whoever mixes, and right after them the other one opens it.
class Door extends Node:
	var _opens := false

	func _init(opens: bool) -> void:
		_opens = opens
		# (whether the world stands still or not: a door that only shuts would be the end of all sound)
		process_mode = Node.PROCESS_MODE_ALWAYS
		process_physics_priority = TURN + 1 if opens else TURN - 1

	func _physics_process(_dt: float) -> void:
		if _opens:
			AudioServer.unlock()
		else:
			AudioServer.lock()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	for i in 28:
		var p := AudioStreamPlayer3D.new()
		p.bus = "World"
		p.unit_size = 5.0
		p.max_distance = 70.0
		p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
		p.process_physics_priority = TURN
		add_child(p)
		_pool.append(p)
	for i in 8:
		var p := AudioStreamPlayer.new()
		add_child(p)
		_flat.append(p)
	for n in ["wind", "sand", "rain", "crickets", "murmur", "machine", "heart"]:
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
	_song.process_physics_priority = TURN
	add_child(_song)
	# (not on a Mac: whoever mixes there does not wait at a shut door but goes away, and that is a piece of silence each time. Nobody holds them up for as long as two pictures either.)
	if OS.get_name() != "macOS":
		add_child(Door.new(false))
		add_child(Door.new(true))
	arms.ears = self
	arms.game = game
	add_child(arms)
	band.game = game
	arms.mill.band = band
	add_child(band)


## Nothing, if it is still being made: ask again in a moment. (None is made here. A gust of wind takes as long as three pictures.)
func _get_sound(n: String) -> AudioStream:
	var made: AudioStream = arms.ready_made(n)
	if made:
		return made
	# three takes of each, so that no two steps are quite alike
	var k := "%s%d" % [n, randi() % 3]
	if not _cache.has(k):
		var s: Variant = BloomArt.noise(n, k.hash() & 0xFFFF)
		if s == null:
			return null
		_cache[k] = s
	return _cache[k]


func at(n: String, p: Vector3, loud := 1.0, pitch := 1.0, wait := 1.0) -> void:
	if arms.takes(n, p, loud, pitch):
		return
	# an animal is heard a good deal further than a door
	if not _far.has(n):
		var c := BloomArt.carry(n)
		_far[n] = c if c > 0.0 else 70.0
	var far: float = _far[n]
	var cam := get_viewport().get_camera_3d()
	if cam and cam.global_position.distance_to(p) > far * maxf(loud, 0.4):
		return
	var s := _get_sound(n)
	if s == null:
		if wait > 0.0:
			_later.append([n, p, loud, pitch, wait])
		return
	var a := _pool[_i]
	_i = (_i + 1) % _pool.size()
	a.stream = s
	a.max_distance = far
	a.unit_size = 5.0 * sqrt(far / 70.0) * far / 70.0 if far > 70.0 else 5.0
	a.global_position = p
	a.volume_db = linear_to_db(clampf(loud, 0.02, 1.5))
	# (somebody's own eight notes are as high as they are)
	a.pitch_scale = pitch * (1.0 if n.begins_with("own.") else randf_range(0.94, 1.06))
	a.bus = "World"
	a.play()


func flat(n: String, v := 1.0, wait := 0.5) -> void:
	if arms.takes(n, arms.ear(), v, 1.0, true):
		return
	var s := _get_sound(n)
	if s == null:
		if wait > 0.0:
			_later_flat.append([n, v, wait])
		return
	var a := _flat[_j]
	_j = (_j + 1) % _flat.size()
	a.stream = s
	_so_loud(a, linear_to_db(clampf(v, 0.02, 1.2) * 0.7))
	a.pitch_scale = randf_range(0.96, 1.04)
	a.play()


## Somebody is busy crying out: what they were saying is broken off, and what they were going to say has to wait.
func hush(who: int, secs: float) -> void:
	_mute[who] = _t + secs
	_speech = _speech.filter(func(s): return s["who"] != who or s["i"] == 0)
	for s in _speech:
		if s["who"] == who:
			s["t"] = maxf(s["t"], secs)


## Speech is babble with the right length, tune and mood.
func speak(e: Dictionary) -> void:
	# (nobody says two things at once)
	_speech = _speech.filter(func(s): return s["who"] != e["who"])
	# (a verse is sung: the band of the works sees to that)
	if e.get("sung", false):
		return
	# (and whoever is busy crying out has to get their breath back first)
	_speech.append({"who": e["who"], "text": e["text"], "i": 0, "t": maxf(_mute.get(e["who"], 0.0) - _t, 0.0), "at": e["at"], "loud": e["loud"], "pitch": e["pitch"] if e.has("pitch") else game.world.voice(e["who"]), "broken": float(e.get("broken", 0.0)), "dull": bool(e.get("dull", false))})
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
		var broken: float = s["broken"]
		if broken > 0.04 and v >= 0 and randf() < 0.30 * broken:
			# (a voice that is a box with a loudspeaker in it sticks, and does not always come to the end of what it was saying)
			var mouth: Vector3 = game.world.head_of(s["who"]) if game.world else Vector3.ZERO
			at("arm.iron.box", mouth if mouth != Vector3.ZERO else s["at"], clampf(s["loud"], 0.2, 1.2) * (0.35 + 0.5 * broken), s["pitch"])
			s["t"] = randf_range(0.08, 0.30)
			if randf() < 0.5:
				s["i"] = maxi(s["i"] - randi_range(1, 4), 0)
			continue
		if v >= 0:
			var a := _pool[_i]
			_i = (_i + 1) % _pool.size()
			var k := "syl%d%d" % [v, randi() % 4]
			if not _cache.has(k):
				_cache[k] = BloomArt.syllable(v, k.hash() & 0xFF)
			a.stream = _cache[k]
			# (whoever has been pressed into a cube speaks out of the middle of it)
			a.bus = "Walls" if s["dull"] else "Voices"
			# (whatever this one played last may have been heard a good deal further)
			a.unit_size = 5.0
			a.max_distance = 70.0
			var h: Vector3 = game.world.head_of(s["who"]) if game.world else Vector3.ZERO
			a.global_position = h if h != Vector3.ZERO else s["at"]
			a.volume_db = linear_to_db(clampf(s["loud"], 0.1, 1.4) * 0.8)
			var ask := 0.18 if text.ends_with("?") and s["i"] > text.length() - 12 else 0.0
			var off := 0.07 + 0.30 * broken
			a.pitch_scale = clampf(s["pitch"] * (1.0 + ask + randf_range(-off, off) + (0.12 if text.ends_with("!") else 0.0)), 0.4, 2.6)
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
	if _later.size() > 0:
		var v := _later
		_later = []
		for q: Array in v:
			at(q[0], q[1], q[2], q[3], q[4] - dt)
	if _later_flat.size() > 0:
		var v := _later_flat
		_later_flat = []
		for q: Array in v:
			flat(q[0], q[1], q[2] - dt)
	_air(dt)
	_rolling(dt)
	_score(dt)


func _bed(n: String, v: float, dt: float) -> void:
	if not _beds.has(n):
		if v <= 0.002:
			return
		var q := AudioStreamPlayer.new()
		q.bus = "World"
		q.volume_db = -60.0
		add_child(q)
		_beds[n] = q
	var p: AudioStreamPlayer = _beds[n]
	var now := db_to_linear(p.volume_db)
	v *= arms.dulls(n)
	now = move_toward(now, v, dt * 0.4)
	if now < 0.002 and v < 0.002:
		if p.playing:
			p.stop()
		_so_loud(p, -60.0)
		return
	if not p.playing:
		if not _cache.has(n):
			var s: Variant = BloomArt.noise(n, 1)
			if s == null:
				return
			_cache[n] = s
		p.stream = _cache[n]
		p.play(randf() * 3.0)
	_so_loud(p, linear_to_db(maxf(now, 0.001)))


## Only what has changed is said, and while nobody mixes: why, stands at `Door`.
static func _so_loud(p: AudioStreamPlayer, db: float) -> void:
	if absf(p.volume_db - db) > 0.0005:
		AudioServer.lock()
		p.volume_db = db
		AudioServer.unlock()


## Weather, insects, the hum of a crowd, and one's own heart.
func _air(dt: float) -> void:
	var a := {}
	if game.playing:
		a = game.world.air()
	var open: float = a.get("open", 0.0)
	arms.air(open)
	var mill: Dictionary = a.get("mill", {})
	mill["band"] = band.plays()
	arms.mill.place(mill)
	if game.playing:
		var m: Array = game.world.mill_heard()
		arms.mill.hear(m[0], m[1], m[2])
	_bed("wind", clampf(a.get("wind", 0.0) * 0.05, 0.0, 0.8) * (0.25 + 0.75 * open), dt)
	_bed("sand", clampf(a.get("dust", 0.0) * 1.1 - 0.1, 0.0, 0.9) * (0.2 + 0.8 * open), dt)
	_bed("rain", clampf(a.get("rain", 0.0) * 1.1, 0.0, 0.9) * (0.3 + 0.7 * open), dt)
	_bed("crickets", a.get("crickets", 0.0) * open * 0.5, dt)
	# whoever sings here at this hour; and those who sang where we were a moment ago fade
	var choir: Dictionary = a.get("choir", {})
	for n: String in choir:
		_choir[n] = true
	for n: String in _choir:
		_bed(n, choir.get(n, 0.0) * open, dt)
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
			# (somebody over the hill, whom one is not going to see)
			var off := Vector3(randf_range(-26, 26), randf_range(2, 9), randf_range(-26, 26)) if a.get("near", true) else Vector3(0, 6, randf_range(80, 150)).rotated(Vector3.UP, randf() * TAU)
			at(c, cam.global_position + off, randf_range(0.4, 0.9))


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
						if not _cache.has(s[0]):
							var made: Variant = BloomArt.noise(s[0], 1)
							if made == null:
								continue
							_cache[s[0]] = made
						var p := AudioStreamPlayer3D.new()
						p.bus = "World"
						p.unit_size = 5.0
						p.max_distance = 90.0
						p.attenuation_model = AudioStreamPlayer3D.ATTENUATION_INVERSE_SQUARE_DISTANCE
						p.doppler_tracking = AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED
						p.process_physics_priority = TURN
						p.volume_db = -60.0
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
	if band.plays():
		_want = ""
	if _want != _have:
		_so_loud(_music, move_toward(_music.volume_db, -50.0, dt * 22.0))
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
		_so_loud(_music, move_toward(_music.volume_db, -7.0 if not game.playing else -16.0, dt * 7.0))


func _begin(_w: String, s: AudioStream) -> void:
	_music.stream = s
	_so_loud(_music, -40.0)
	_music.play()
